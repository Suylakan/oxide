//! Embedded real VPN tunnel router & Token-Bucket Network Limiter for Oxide.
//!
//! Runs a lightweight local HTTP/HTTPS CONNECT proxy on `127.0.0.1:<ephemeral_port>`.
//! WebView2 routes all non-internal traffic through this local router via
//! `--proxy-server=http://127.0.0.1:<port>`.
//!
//! - When VPN is **OFF**, traffic connects directly to the destination at native speed.
//! - When VPN is **ON**, traffic is tunneled in real time (no browser restart!) through:
//!   1. A user-configured SOCKS5 (`socks5://[user:pass@]host:port`) or HTTP CONNECT
//!      (`http://[user:pass@]host:port`) VPN gateway (works with Cloudflare WARP, Mullvad,
//!      Proton, SSH `-D`, or any custom VPN/proxy), OR
//!   2. Live health-checked public HTTPS/SOCKS5 exit nodes discovered automatically for the
//!      selected region (`optimal`, `eu`, `us`, `asia`) with real `CONNECT` verification.
//! - When GX **Network Limiter** is ON, a real shared token-bucket throttles transfer speed
//!   to the configured Mbps cap.

#![allow(dead_code)]

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::{
    Arc, Mutex, RwLock,
    atomic::{AtomicBool, AtomicU64, Ordering},
};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpstreamKind {
    HttpConnect,
    Socks5,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpstreamServer {
    pub kind: UpstreamKind,
    pub host: String,
    pub port: u16,
    pub username: Option<String>,
    pub password: Option<String>,
    pub label: String,
}

impl UpstreamServer {
    pub fn addr_string(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VpnStatusDto {
    pub enabled: bool,
    pub state: String, // "disconnected" | "connecting" | "connected" | "error"
    pub region: String,
    pub exit_ip: String,
    pub exit_country: String,
    pub server_label: String,
    pub custom_proxy: String,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
    pub active_conns: u64,
    pub last_error: String,
    pub net_limiter_enabled: bool,
    pub net_limit_mbps: u32,
}

#[derive(Debug, Clone)]
struct VpnRuntimeConfig {
    enabled: bool,
    region: String,
    custom_proxy: String,
    active_upstream: Option<UpstreamServer>,
    state: String,
    exit_ip: String,
    exit_country: String,
    last_error: String,
}

/// Thread-safe shared Token Bucket for real bandwidth throttling (GX Network Limiter).
struct TokenBucket {
    bytes_per_sec: AtomicU64, // 0 = unlimited
    state: Mutex<(f64, Instant)>,
}

impl TokenBucket {
    fn new() -> Self {
        Self {
            bytes_per_sec: AtomicU64::new(0),
            state: Mutex::new((0.0, Instant::now())),
        }
    }

    fn set_limit_mbps(&self, enabled: bool, mbps: u32) {
        if !enabled || mbps == 0 {
            self.bytes_per_sec.store(0, Ordering::Relaxed);
        } else {
            // Convert megabits/sec to bytes/sec (1 Mbps = 125_000 B/s)
            let bps = (mbps as u64).saturating_mul(125_000).max(16_384);
            self.bytes_per_sec.store(bps, Ordering::Relaxed);
            if let Ok(mut g) = self.state.lock() {
                g.0 = bps as f64 * 0.25;
                g.1 = Instant::now();
            }
        }
    }

    fn consume(&self, bytes: usize) {
        let rate = self.bytes_per_sec.load(Ordering::Relaxed);
        if rate == 0 || bytes == 0 {
            return;
        }
        let rate_f = rate as f64;
        let need = bytes as f64;
        loop {
            let sleep_dur = {
                let Ok(mut g) = self.state.lock() else {
                    return;
                };
                let now = Instant::now();
                let elapsed = now.duration_since(g.1).as_secs_f64();
                g.1 = now;
                g.0 = (g.0 + elapsed * rate_f).min(rate_f * 0.5);
                if g.0 >= need {
                    g.0 -= need;
                    None
                } else {
                    let missing = need - g.0;
                    let secs = (missing / rate_f).clamp(0.002, 0.25);
                    Some(Duration::from_secs_f64(secs))
                }
            };
            if let Some(d) = sleep_dur {
                thread::sleep(d);
            } else {
                return;
            }
        }
    }
}

pub struct VpnEngine {
    port: u16,
    running: Arc<AtomicBool>,
    cfg: Arc<RwLock<VpnRuntimeConfig>>,
    bucket: Arc<TokenBucket>,
    rx_bytes: Arc<AtomicU64>,
    tx_bytes: Arc<AtomicU64>,
    active_conns: Arc<AtomicU64>,
    net_limiter_enabled: Arc<AtomicBool>,
    net_limit_mbps: Arc<AtomicU64>,
    connect_gen: Arc<AtomicU64>,
}

impl VpnEngine {
    pub fn start(
        initial_region: String,
        initial_custom_proxy: String,
        net_limiter_enabled: bool,
        net_limit_mbps: u32,
    ) -> io::Result<Arc<Self>> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let port = listener.local_addr()?.port();
        listener.set_nonblocking(false)?;

        let bucket = Arc::new(TokenBucket::new());
        bucket.set_limit_mbps(net_limiter_enabled, net_limit_mbps);

        let engine = Arc::new(Self {
            port,
            running: Arc::new(AtomicBool::new(true)),
            cfg: Arc::new(RwLock::new(VpnRuntimeConfig {
                enabled: false,
                region: normalize_region(&initial_region).to_string(),
                custom_proxy: initial_custom_proxy,
                active_upstream: None,
                state: "disconnected".to_string(),
                exit_ip: String::new(),
                exit_country: String::new(),
                last_error: String::new(),
            })),
            bucket,
            rx_bytes: Arc::new(AtomicU64::new(0)),
            tx_bytes: Arc::new(AtomicU64::new(0)),
            active_conns: Arc::new(AtomicU64::new(0)),
            net_limiter_enabled: Arc::new(AtomicBool::new(net_limiter_enabled)),
            net_limit_mbps: Arc::new(AtomicU64::new(net_limit_mbps as u64)),
            connect_gen: Arc::new(AtomicU64::new(0)),
        });

        let eng_bg = Arc::clone(&engine);
        thread::Builder::new()
            .name("oxide-vpn-router".into())
            .spawn(move || {
                for stream in listener.incoming() {
                    if !eng_bg.running.load(Ordering::Relaxed) {
                        break;
                    }
                    if let Ok(client) = stream {
                        let eng_conn = Arc::clone(&eng_bg);
                        thread::spawn(move || {
                            eng_conn.active_conns.fetch_add(1, Ordering::Relaxed);
                            let _ = handle_client(client, &eng_conn);
                            eng_conn.active_conns.fetch_sub(1, Ordering::Relaxed);
                        });
                    }
                }
            })?;

        Ok(engine)
    }

    pub fn proxy_arg(&self) -> String {
        format!(
            "--proxy-server=http://127.0.0.1:{} --proxy-bypass-list=<-loopback>;oxide.localhost;*.localhost;127.0.0.1;localhost",
            self.port
        )
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn set_network_limit(&self, enabled: bool, mbps: u32) {
        self.net_limiter_enabled.store(enabled, Ordering::Relaxed);
        self.net_limit_mbps.store(mbps as u64, Ordering::Relaxed);
        self.bucket.set_limit_mbps(enabled, mbps);
    }

    pub fn is_enabled(&self) -> bool {
        self.cfg.read().map(|c| c.enabled).unwrap_or(false)
    }

    pub fn status(&self) -> VpnStatusDto {
        let c = self.cfg.read().unwrap();
        VpnStatusDto {
            enabled: c.enabled,
            state: c.state.clone(),
            region: c.region.clone(),
            exit_ip: c.exit_ip.clone(),
            exit_country: c.exit_country.clone(),
            server_label: c
                .active_upstream
                .as_ref()
                .map(|u| u.label.clone())
                .unwrap_or_default(),
            custom_proxy: c.custom_proxy.clone(),
            rx_bytes: self.rx_bytes.load(Ordering::Relaxed),
            tx_bytes: self.tx_bytes.load(Ordering::Relaxed),
            active_conns: self.active_conns.load(Ordering::Relaxed),
            last_error: c.last_error.clone(),
            net_limiter_enabled: self.net_limiter_enabled.load(Ordering::Relaxed),
            net_limit_mbps: self.net_limit_mbps.load(Ordering::Relaxed) as u32,
        }
    }

    pub fn disconnect(&self) {
        self.connect_gen.fetch_add(1, Ordering::SeqCst);
        if let Ok(mut c) = self.cfg.write() {
            c.enabled = false;
            c.active_upstream = None;
            c.state = "disconnected".to_string();
            c.exit_ip.clear();
            c.exit_country.clear();
            c.last_error.clear();
        }
    }

    /// Asynchronously connects to either the user's custom VPN/proxy gateway or
    /// auto-discovers and verifies a live public HTTPS/SOCKS5 exit node for `region`.
    pub fn connect_async(
        self: &Arc<Self>,
        region: String,
        custom_proxy: String,
        on_update: impl Fn() + Send + 'static,
    ) {
        let gen_id = self.connect_gen.fetch_add(1, Ordering::SeqCst) + 1;
        let norm_region = normalize_region(&region).to_string();
        let trimmed_custom = custom_proxy.trim().to_string();

        if let Ok(mut c) = self.cfg.write() {
            c.enabled = true;
            c.region = norm_region.clone();
            c.custom_proxy = trimmed_custom.clone();
            c.state = "connecting".to_string();
            c.last_error.clear();
            c.exit_ip.clear();
            c.exit_country.clear();
            c.active_upstream = None;
        }
        on_update();

        let eng = Arc::clone(self);
        thread::spawn(move || {
            let result = if !trimmed_custom.is_empty() {
                match parse_upstream_url(&trimmed_custom) {
                    Some(srv) => {
                        if verify_upstream(&srv) {
                            let (ip, country) = query_exit_ip_via(&srv);
                            Ok((srv, ip, country))
                        } else {
                            Err(format!(
                                "Özel VPN/Proxy sunucusuna bağlanılamadı: {}",
                                srv.addr_string()
                            ))
                        }
                    }
                    None => Err("Geçersiz proxy/VPN adresi (örnek: socks5://127.0.0.1:40000 veya http://host:8080)".to_string()),
                }
            } else {
                discover_and_verify_node(&norm_region)
            };

            // Ignore stale connection attempts if user toggled/changed region meanwhile
            if eng.connect_gen.load(Ordering::SeqCst) != gen_id {
                return;
            }

            if let Ok(mut c) = eng.cfg.write() {
                match result {
                    Ok((srv, ip, country)) => {
                        c.enabled = true;
                        c.active_upstream = Some(srv);
                        c.state = "connected".to_string();
                        c.exit_ip = ip;
                        c.exit_country = country;
                        c.last_error.clear();
                    }
                    Err(msg) => {
                        c.enabled = false;
                        c.active_upstream = None;
                        c.state = "error".to_string();
                        c.last_error = msg;
                    }
                }
            }
            on_update();
        });
    }

    pub fn shutdown(&self) {
        self.running.store(false, Ordering::Relaxed);
        let _ = TcpStream::connect(("127.0.0.1", self.port));
    }
}

pub fn normalize_region(r: &str) -> &'static str {
    match r.trim().to_ascii_lowercase().as_str() {
        "eu" | "europe" | "avrupa" => "eu",
        "us" | "americas" | "amerika" => "us",
        "asia" | "asya" => "asia",
        _ => "optimal",
    }
}

/// Parses `socks5://[user:pass@]host:port`, `http://[user:pass@]host:port`, or bare `host:port`.
pub fn parse_upstream_url(raw: &str) -> Option<UpstreamServer> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    let (kind, rest) = if let Some(r) = s
        .strip_prefix("socks5://")
        .or_else(|| s.strip_prefix("socks5h://"))
    {
        (UpstreamKind::Socks5, r)
    } else if let Some(r) = s
        .strip_prefix("http://")
        .or_else(|| s.strip_prefix("https://"))
    {
        (UpstreamKind::HttpConnect, r)
    } else {
        (UpstreamKind::HttpConnect, s)
    };
    let rest = rest.trim_end_matches('/');
    let (creds, hostport) = match rest.rsplit_once('@') {
        Some((c, hp)) => (Some(c), hp),
        None => (None, rest),
    };
    let (username, password) = match creds {
        Some(c) => match c.split_once(':') {
            Some((u, p)) => (Some(u.to_string()), Some(p.to_string())),
            None => (Some(c.to_string()), Some(String::new())),
        },
        None => (None, None),
    };
    let (host, port_str) = hostport.rsplit_once(':')?;
    let host = host.trim().trim_matches('[').trim_matches(']');
    let port: u16 = port_str.trim().parse().ok()?;
    if host.is_empty() || port == 0 {
        return None;
    }
    let proto_name = match kind {
        UpstreamKind::Socks5 => "SOCKS5",
        UpstreamKind::HttpConnect => "HTTPS",
    };
    Some(UpstreamServer {
        kind,
        host: host.to_string(),
        port,
        username,
        password,
        label: format!("{proto_name} · {host}:{port}"),
    })
}

/// WebRTC local IP leak protection script injected when VPN is enabled.
pub fn webrtc_guard_script(enable: bool) -> &'static str {
    if enable {
        r#"(function(){
            if (window.__oxideWebRtcGuarded) return;
            window.__oxideWebRtcGuarded = true;
            var Orig = window.RTCPeerConnection || window.webkitRTCPeerConnection;
            if (!Orig) return;
            function GuardedRTC(cfg, constraints) {
                var safe = Object.assign({}, cfg || {}, { iceTransportPolicy: 'relay' });
                return new Orig(safe, constraints);
            }
            GuardedRTC.prototype = Orig.prototype;
            try { window.RTCPeerConnection = GuardedRTC; } catch (_) {}
            try { window.webkitRTCPeerConnection = GuardedRTC; } catch (_) {}
        })();"#
    } else {
        ""
    }
}

fn handle_client(client: TcpStream, eng: &VpnEngine) -> io::Result<()> {
    let _ = client.set_nodelay(true);
    let _ = client.set_read_timeout(Some(Duration::from_secs(30)));
    let _ = client.set_write_timeout(Some(Duration::from_secs(30)));

    let mut reader = BufReader::new(client.try_clone()?);
    let mut first_line = String::new();
    if reader.read_line(&mut first_line)? == 0 {
        return Ok(());
    }
    let parts: Vec<&str> = first_line.trim().split_whitespace().collect();
    if parts.len() < 3 {
        return Ok(());
    }
    let method = parts[0];
    let target = parts[1];
    let version = parts[2];

    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        headers.push(line);
    }

    let upstream = eng.cfg.read().ok().and_then(|c| {
        if c.enabled {
            c.active_upstream.clone()
        } else {
            None
        }
    });

    if method.eq_ignore_ascii_case("CONNECT") {
        let (dest_host, dest_port) = split_host_port(target, 443);
        let remote = match connect_target(&dest_host, dest_port, upstream.as_ref()) {
            Ok(s) => s,
            Err(_) => {
                let mut c = client;
                let _ = c.write_all(b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\n\r\n");
                return Ok(());
            }
        };
        let mut client_w = client.try_clone()?;
        client_w.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")?;
        client_w.flush()?;

        // Flush any buffered bytes from BufReader before raw bidirectional tunnel
        let buffered = reader.buffer().to_vec();
        let mut remote_w = remote.try_clone()?;
        if !buffered.is_empty() {
            eng.bucket.consume(buffered.len());
            remote_w.write_all(&buffered)?;
            eng.tx_bytes
                .fetch_add(buffered.len() as u64, Ordering::Relaxed);
        }

        let client_r = reader.into_inner();
        tunnel_bidirectional(client_r, client_w, remote, remote_w, eng);
    } else {
        // Plain HTTP proxy request: `GET http://host:port/path HTTP/1.1`
        let (dest_host, dest_port, path) = parse_http_proxy_target(target, &headers);
        if dest_host.is_empty() {
            return Ok(());
        }
        let mut remote = match connect_target(&dest_host, dest_port, upstream.as_ref()) {
            Ok(s) => s,
            Err(_) => {
                let mut c = client;
                let _ = c.write_all(b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\n\r\n");
                return Ok(());
            }
        };

        let mut req_buf = format!("{method} {path} {version}\r\n");
        let mut has_host = false;
        for h in &headers {
            let low = h.to_ascii_lowercase();
            if low.starts_with("proxy-connection:") || low.starts_with("proxy-authorization:") {
                continue;
            }
            if low.starts_with("host:") {
                has_host = true;
            }
            req_buf.push_str(h);
        }
        if !has_host {
            req_buf.push_str(&format!("Host: {dest_host}\r\n"));
        }
        req_buf.push_str("Connection: close\r\n\r\n");

        eng.bucket.consume(req_buf.len());
        remote.write_all(req_buf.as_bytes())?;
        eng.tx_bytes
            .fetch_add(req_buf.len() as u64, Ordering::Relaxed);

        let buffered = reader.buffer().to_vec();
        if !buffered.is_empty() {
            eng.bucket.consume(buffered.len());
            remote.write_all(&buffered)?;
            eng.tx_bytes
                .fetch_add(buffered.len() as u64, Ordering::Relaxed);
        }

        let client_r = reader.into_inner();
        let client_w = client;
        let remote_w = remote.try_clone()?;
        tunnel_bidirectional(client_r, client_w, remote, remote_w, eng);
    }
    Ok(())
}

fn tunnel_bidirectional(
    mut client_r: TcpStream,
    mut client_w: TcpStream,
    mut remote_r: TcpStream,
    mut remote_w: TcpStream,
    eng: &VpnEngine,
) {
    let _ = client_r.set_read_timeout(Some(Duration::from_secs(60)));
    let _ = remote_r.set_read_timeout(Some(Duration::from_secs(60)));
    let bucket_tx = Arc::clone(&eng.bucket);
    let bucket_rx = Arc::clone(&eng.bucket);
    let tx_ctr = Arc::clone(&eng.tx_bytes);
    let rx_ctr = Arc::clone(&eng.rx_bytes);

    let t1 = thread::spawn(move || {
        let mut buf = [0u8; 16 * 1024];
        loop {
            match client_r.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    bucket_tx.consume(n);
                    if remote_w.write_all(&buf[..n]).is_err() {
                        break;
                    }
                    tx_ctr.fetch_add(n as u64, Ordering::Relaxed);
                }
            }
        }
        let _ = remote_w.shutdown(std::net::Shutdown::Write);
    });

    let mut buf = [0u8; 16 * 1024];
    loop {
        match remote_r.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                bucket_rx.consume(n);
                rx_ctr.fetch_add(n as u64, Ordering::Relaxed);
                if client_w.write_all(&buf[..n]).is_err() {
                    break;
                }
            }
        }
    }
    let _ = client_w.shutdown(std::net::Shutdown::Write);
    let _ = t1.join();
}

fn connect_with_timeout(host: &str, port: u16, timeout: Duration) -> io::Result<TcpStream> {
    let addrs: Vec<SocketAddr> = (host, port).to_socket_addrs()?.collect();
    let mut last_err = io::Error::new(io::ErrorKind::NotFound, "no address");
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, timeout) {
            Ok(s) => {
                let _ = s.set_nodelay(true);
                return Ok(s);
            }
            Err(e) => last_err = e,
        }
    }
    Err(last_err)
}

fn connect_target(
    dest_host: &str,
    dest_port: u16,
    upstream: Option<&UpstreamServer>,
) -> io::Result<TcpStream> {
    let Some(up) = upstream else {
        return connect_with_timeout(dest_host, dest_port, Duration::from_secs(10));
    };
    match up.kind {
        UpstreamKind::Socks5 => connect_via_socks5(up, dest_host, dest_port),
        UpstreamKind::HttpConnect => connect_via_http_proxy(up, dest_host, dest_port),
    }
}

fn connect_via_socks5(
    up: &UpstreamServer,
    dest_host: &str,
    dest_port: u16,
) -> io::Result<TcpStream> {
    let mut s = connect_with_timeout(&up.host, up.port, Duration::from_secs(6))?;
    s.set_read_timeout(Some(Duration::from_secs(8)))?;
    s.set_write_timeout(Some(Duration::from_secs(8)))?;

    let has_auth = up.username.as_deref().is_some_and(|u| !u.is_empty());
    if has_auth {
        s.write_all(&[0x05, 0x02, 0x00, 0x02])?;
    } else {
        s.write_all(&[0x05, 0x01, 0x00])?;
    }
    let mut greeting = [0u8; 2];
    s.read_exact(&mut greeting)?;
    if greeting[0] != 0x05 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "not socks5"));
    }
    if greeting[1] == 0x02 {
        let user = up.username.as_deref().unwrap_or("").as_bytes();
        let pass = up.password.as_deref().unwrap_or("").as_bytes();
        let mut auth = Vec::with_capacity(3 + user.len() + pass.len());
        auth.push(0x01);
        auth.push(user.len().min(255) as u8);
        auth.extend_from_slice(&user[..user.len().min(255)]);
        auth.push(pass.len().min(255) as u8);
        auth.extend_from_slice(&pass[..pass.len().min(255)]);
        s.write_all(&auth)?;
        let mut aresp = [0u8; 2];
        s.read_exact(&mut aresp)?;
        if aresp[1] != 0x00 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "socks5 auth rejected",
            ));
        }
    } else if greeting[1] != 0x00 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "socks5 auth method unsupported",
        ));
    }

    let hb = dest_host.as_bytes();
    if hb.len() > 255 {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "host too long"));
    }
    let mut req = Vec::with_capacity(7 + hb.len());
    req.extend_from_slice(&[0x05, 0x01, 0x00, 0x03, hb.len() as u8]);
    req.extend_from_slice(hb);
    req.extend_from_slice(&dest_port.to_be_bytes());
    s.write_all(&req)?;

    let mut hdr = [0u8; 4];
    s.read_exact(&mut hdr)?;
    if hdr[0] != 0x05 || hdr[1] != 0x00 {
        return Err(io::Error::new(
            io::ErrorKind::ConnectionRefused,
            "socks5 connect failed",
        ));
    }
    match hdr[3] {
        0x01 => {
            let mut b = [0u8; 6];
            s.read_exact(&mut b)?;
        }
        0x03 => {
            let mut len = [0u8; 1];
            s.read_exact(&mut len)?;
            let mut b = vec![0u8; len[0] as usize + 2];
            s.read_exact(&mut b)?;
        }
        0x04 => {
            let mut b = [0u8; 18];
            s.read_exact(&mut b)?;
        }
        _ => {}
    }
    Ok(s)
}

fn connect_via_http_proxy(
    up: &UpstreamServer,
    dest_host: &str,
    dest_port: u16,
) -> io::Result<TcpStream> {
    let mut s = connect_with_timeout(&up.host, up.port, Duration::from_secs(5))?;
    s.set_read_timeout(Some(Duration::from_secs(7)))?;
    s.set_write_timeout(Some(Duration::from_secs(7)))?;

    let mut req = format!(
        "CONNECT {dest_host}:{dest_port} HTTP/1.1\r\nHost: {dest_host}:{dest_port}\r\nProxy-Connection: Keep-Alive\r\n"
    );
    if let Some(u) = up.username.as_deref() {
        let p = up.password.as_deref().unwrap_or("");
        let b64 = base64_encode(format!("{u}:{p}").as_bytes());
        req.push_str(&format!("Proxy-Authorization: Basic {b64}\r\n"));
    }
    req.push_str("\r\n");
    s.write_all(req.as_bytes())?;

    let mut resp_bytes = Vec::new();
    let mut byte = [0u8; 1];
    while resp_bytes.len() < 4096 {
        s.read_exact(&mut byte)?;
        resp_bytes.push(byte[0]);
        if resp_bytes.ends_with(b"\r\n\r\n") {
            break;
        }
    }
    let status_line = String::from_utf8_lossy(&resp_bytes);
    let first = status_line.lines().next().unwrap_or("");
    if !first.contains(" 200") {
        return Err(io::Error::new(
            io::ErrorKind::ConnectionRefused,
            format!("upstream rejected CONNECT: {first}"),
        ));
    }
    Ok(s)
}

fn verify_upstream(up: &UpstreamServer) -> bool {
    connect_target("example.com", 443, Some(up)).is_ok()
}

fn query_exit_ip_via(up: &UpstreamServer) -> (String, String) {
    let Ok(mut s) = connect_target("ip-api.com", 80, Some(up)) else {
        return (up.host.clone(), String::new());
    };
    let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
    let req = "GET /json/?fields=query,country HTTP/1.1\r\nHost: ip-api.com\r\nConnection: close\r\n\r\n";
    if s.write_all(req.as_bytes()).is_err() {
        return (up.host.clone(), String::new());
    }
    let mut raw = String::new();
    let _ = s.read_to_string(&mut raw);
    if let Some((_, body)) = raw.split_once("\r\n\r\n") {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(body.trim()) {
            let ip = v
                .get("query")
                .and_then(|x| x.as_str())
                .unwrap_or(&up.host)
                .to_string();
            let country = v
                .get("country")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            return (ip, country);
        }
    }
    (up.host.clone(), String::new())
}

/// Fetches a live list of free HTTPS/SOCKS5 exit nodes for the chosen region via plain HTTP API
/// and verifies candidates concurrently until the fastest working tunnel responds to `CONNECT`.
fn discover_and_verify_node(region: &str) -> Result<(UpstreamServer, String, String), String> {
    let country_param = match region {
        "eu" => "DE,NL,FR,GB,SE,FI,PL",
        "us" => "US,CA",
        "asia" => "SG,JP,KR,IN,HK",
        _ => "all",
    };

    let mut candidates: Vec<UpstreamServer> = Vec::new();
    // Try HTTP proxy list from ProxyScrape v2 plain HTTP endpoint
    let path = format!(
        "/v2/?request=displayproxies&protocol=http&timeout=3500&country={country_param}&ssl=yes&anonymity=elite,anonymous"
    );
    if let Some(body) = http_get_plain("api.proxyscrape.com", 80, &path) {
        for line in body.lines().take(24) {
            if let Some(srv) = parse_upstream_url(line) {
                candidates.push(srv);
            }
        }
    }
    // Also fetch SOCKS5 candidates as fallback
    let socks_path = format!(
        "/v2/?request=displayproxies&protocol=socks5&timeout=3500&country={country_param}"
    );
    if let Some(body) = http_get_plain("api.proxyscrape.com", 80, &socks_path) {
        for line in body.lines().take(20) {
            let prefixed = format!("socks5://{}", line.trim());
            if let Some(srv) = parse_upstream_url(&prefixed) {
                candidates.push(srv);
            }
        }
    }

    if candidates.is_empty() {
        return Err(
            "Ücretsiz VPN düğüm listesi alınamadı. Oxide Core'dan kendi SOCKS5/HTTP VPN adresini girebilirsin."
                .to_string(),
        );
    }

    // Race up to 16 candidates in parallel threads — first verified CONNECT wins!
    let found: Arc<Mutex<Option<UpstreamServer>>> = Arc::new(Mutex::new(None));
    let mut handles = Vec::new();
    for cand in candidates.into_iter().take(16) {
        let found_ref = Arc::clone(&found);
        handles.push(thread::spawn(move || {
            if found_ref.lock().unwrap().is_some() {
                return;
            }
            if verify_upstream(&cand) {
                let mut g = found_ref.lock().unwrap();
                if g.is_none() {
                    *g = Some(cand);
                }
            }
        }));
    }
    let deadline = Instant::now() + Duration::from_secs(7);
    while Instant::now() < deadline {
        if let Some(winner) = found.lock().unwrap().clone() {
            let (ip, country) = query_exit_ip_via(&winner);
            return Ok((winner, ip, country));
        }
        thread::sleep(Duration::from_millis(80));
    }
    if let Some(winner) = found.lock().unwrap().clone() {
        let (ip, country) = query_exit_ip_via(&winner);
        return Ok((winner, ip, country));
    }

    Err(
        "Seçilen bölgede canlı ücretsiz düğüm bulunamadı. Farklı bölge dene veya özel SOCKS5/HTTP VPN sunucusu gir."
            .to_string(),
    )
}

fn http_get_plain(host: &str, port: u16, path: &str) -> Option<String> {
    let mut s = connect_with_timeout(host, port, Duration::from_secs(5)).ok()?;
    let _ = s.set_read_timeout(Some(Duration::from_secs(6)));
    let req = format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nUser-Agent: Oxide/0.2\r\nConnection: close\r\n\r\n");
    s.write_all(req.as_bytes()).ok()?;
    let mut raw = String::new();
    s.read_to_string(&mut raw).ok()?;
    let (_, body) = raw.split_once("\r\n\r\n")?;
    Some(body.to_string())
}

fn split_host_port(target: &str, default_port: u16) -> (String, u16) {
    if let Some((h, p)) = target.rsplit_once(':') {
        if let Ok(port) = p.parse::<u16>() {
            return (h.trim_matches('[').trim_matches(']').to_string(), port);
        }
    }
    (target.to_string(), default_port)
}

fn parse_http_proxy_target(target: &str, headers: &[String]) -> (String, u16, String) {
    if let Some(rest) = target.strip_prefix("http://") {
        let (hostport, path) = match rest.find('/') {
            Some(i) => (&rest[..i], &rest[i..]),
            None => (rest, "/"),
        };
        let (h, p) = split_host_port(hostport, 80);
        return (h, p, path.to_string());
    }
    for h in headers {
        if let Some(v) = h
            .strip_prefix("Host:")
            .or_else(|| h.strip_prefix("host:"))
        {
            let (host, port) = split_host_port(v.trim(), 80);
            return (host, port, target.to_string());
        }
    }
    (String::new(), 80, target.to_string())
}

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_socks5_and_http_upstreams() {
        let s1 = parse_upstream_url("socks5://user:secret@127.0.0.1:40000").unwrap();
        assert_eq!(s1.kind, UpstreamKind::Socks5);
        assert_eq!(s1.host, "127.0.0.1");
        assert_eq!(s1.port, 40000);
        assert_eq!(s1.username.as_deref(), Some("user"));
        assert_eq!(s1.password.as_deref(), Some("secret"));

        let s2 = parse_upstream_url("http://proxy.local:8080/").unwrap();
        assert_eq!(s2.kind, UpstreamKind::HttpConnect);
        assert_eq!(s2.host, "proxy.local");
        assert_eq!(s2.port, 8080);
        assert!(s2.username.is_none());

        let s3 = parse_upstream_url("10.0.0.5:3128").unwrap();
        assert_eq!(s3.kind, UpstreamKind::HttpConnect);
        assert_eq!(s3.port, 3128);
        assert!(parse_upstream_url("invalid-no-port").is_none());
    }

    #[test]
    fn local_vpn_router_tunnels_direct_connect_and_tracks_bytes() {
        // Spin up a tiny loopback echo server
        let echo_listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let echo_port = echo_listener.local_addr().unwrap().port();
        thread::spawn(move || {
            if let Ok((mut s, _)) = echo_listener.accept() {
                let mut buf = [0u8; 64];
                if let Ok(n) = s.read(&mut buf) {
                    let _ = s.write_all(&buf[..n]);
                }
            }
        });

        let eng = VpnEngine::start("optimal".into(), String::new(), false, 25).unwrap();
        let mut client = TcpStream::connect(("127.0.0.1", eng.port())).unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        let req = format!(
            "CONNECT 127.0.0.1:{echo_port} HTTP/1.1\r\nHost: 127.0.0.1:{echo_port}\r\n\r\n"
        );
        client.write_all(req.as_bytes()).unwrap();

        let mut resp = [0u8; 64];
        let n = client.read(&mut resp).unwrap();
        let hdr = String::from_utf8_lossy(&resp[..n]);
        assert!(hdr.starts_with("HTTP/1.1 200"));

        client.write_all(b"hello-oxide-vpn").unwrap();
        let mut echo = [0u8; 32];
        let en = client.read(&mut echo).unwrap();
        assert_eq!(&echo[..en], b"hello-oxide-vpn");

        let st = eng.status();
        assert!(st.tx_bytes >= 15);
        assert!(st.rx_bytes >= 15);
        eng.shutdown();
    }
}
