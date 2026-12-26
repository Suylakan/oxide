//! System integration: default-browser registration, launch arguments, single-instance
//! forwarding, process memory stats, reading list / notes storage and crash recovery.
//!
//! `main.rs` must declare `mod system;`.
#![allow(dead_code)]

use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::storage::data_dir;

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Option<T> {
    serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
}

fn write_json<T: Serialize>(path: &Path, value: &T) {
    if let Ok(json) = serde_json::to_string_pretty(value) {
        let _ = fs::write(path, json);
    }
}

// ---------------------------------------------------------------------------
// Launch arguments
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LaunchArgs {
    pub incognito: bool,
    pub new_window: bool,
    /// `--register-default`: register as a browser candidate and exit.
    pub register_default: bool,
    /// `--unregister-default`: remove registration and exit.
    pub unregister_default: bool,
    /// `--profile <name>`: optional named profile (default when `None`).
    pub profile: Option<String>,
    /// URLs to open (local file paths are converted to `file:///` URLs).
    pub urls: Vec<String>,
}

fn percent_encode_path(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' | b':' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Converts an existing local file path into a `file:///` URL.
pub fn path_to_file_url(path: &str) -> String {
    let p = path.replace('\\', "/");
    let p = p.trim_start_matches('/');
    format!("file:///{}", percent_encode_path(p))
}

fn looks_like_url(arg: &str) -> bool {
    let l = arg.to_ascii_lowercase();
    ["http://", "https://", "oxide://", "file://", "about:", "view-source:", "ftp://"]
        .iter()
        .any(|p| l.starts_with(p))
}

/// Parses command-line arguments (without argv[0]).
pub fn parse_launch_args<I, S>(args: I) -> LaunchArgs
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut out = LaunchArgs::default();
    let mut only_positional = false;
    let mut expect_profile = false;
    for arg in args {
        let arg = arg.as_ref().trim().trim_matches('"');
        if arg.is_empty() {
            continue;
        }
        if expect_profile {
            expect_profile = false;
            let clean = sanitize_profile_name(arg);
            if !clean.is_empty() && !clean.eq_ignore_ascii_case("default") {
                out.profile = Some(clean);
            }
            continue;
        }
        if !only_positional {
            let lower = arg.to_ascii_lowercase();
            if let Some(rest) = lower
                .strip_prefix("--profile=")
                .or_else(|| lower.strip_prefix("-profile="))
                .or_else(|| lower.strip_prefix("/profile="))
            {
                let raw_val = &arg[arg.len() - rest.len()..];
                let clean = sanitize_profile_name(raw_val);
                if !clean.is_empty() && !clean.eq_ignore_ascii_case("default") {
                    out.profile = Some(clean);
                }
                continue;
            }
            match lower.as_str() {
                "--" => {
                    only_positional = true;
                    continue;
                }
                "--incognito" | "--private" | "-incognito" | "/incognito" => {
                    out.incognito = true;
                    continue;
                }
                "--new-window" | "-new-window" | "/new-window" => {
                    out.new_window = true;
                    continue;
                }
                "--profile" | "-profile" | "/profile" => {
                    expect_profile = true;
                    continue;
                }
                "--register-default" => {
                    out.register_default = true;
                    continue;
                }
                "--unregister-default" => {
                    out.unregister_default = true;
                    continue;
                }
                a if a.starts_with("--") || (a.starts_with('-') && a.len() > 1 && !a.contains('.')) => {
                    continue; // unknown flag
                }
                _ => {}
            }
        }
        if looks_like_url(arg) {
            out.urls.push(arg.to_string());
        } else if Path::new(arg).is_file() {
            let abs = fs::canonicalize(arg)
                .map(|p| p.to_string_lossy().trim_start_matches(r"\\?\").to_string())
                .unwrap_or_else(|_| arg.to_string());
            out.urls.push(path_to_file_url(&abs));
        } else if arg.contains('.') || arg.contains(':') {
            out.urls.push(arg.to_string()); // bare "example.com" – let normalize_input handle it
        }
    }
    out
}

impl LaunchArgs {
    pub fn from_env() -> Self {
        parse_launch_args(std::env::args().skip(1))
    }
}

// ---------------------------------------------------------------------------
// Named profiles
// ---------------------------------------------------------------------------

/// Sanitizes a profile name to `[A-Za-z0-9_-]` (max 48 chars).
pub fn sanitize_profile_name(name: &str) -> String {
    name.trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(48)
        .collect()
}

/// Returns the data directory for `profile` (`None` / `"default"` -> base `data_dir()`).
pub fn profile_dir_for(profile: Option<&str>) -> PathBuf {
    profile_dir_in(&data_dir(), profile)
}

pub fn profile_dir_in(base: &Path, profile: Option<&str>) -> PathBuf {
    match profile.map(sanitize_profile_name) {
        Some(clean) if !clean.is_empty() && !clean.eq_ignore_ascii_case("default") => {
            base.join("profiles").join(clean)
        }
        _ => base.to_path_buf(),
    }
}

/// Lists `"default"` followed by sorted named profiles.
pub fn list_profiles() -> Vec<String> {
    list_profiles_in(&data_dir())
}

pub fn list_profiles_in(base: &Path) -> Vec<String> {
    let mut names = Vec::new();
    if let Ok(entries) = fs::read_dir(base.join("profiles")) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                let name = entry.file_name().to_string_lossy().to_string();
                let clean = sanitize_profile_name(&name);
                if clean == name && !clean.is_empty() && !clean.eq_ignore_ascii_case("default") {
                    names.push(name);
                }
            }
        }
    }
    names.sort_by_key(|n| n.to_ascii_lowercase());
    let mut out = Vec::with_capacity(names.len() + 1);
    out.push("default".to_string());
    out.extend(names);
    out
}

/// Creates a sanitized named profile directory. Returns `false` if invalid or `"default"`.
pub fn create_profile(name: &str) -> bool {
    create_profile_in(&data_dir(), name)
}

pub fn create_profile_in(base: &Path, name: &str) -> bool {
    let trimmed = name.trim();
    let clean = sanitize_profile_name(trimmed);
    if clean.is_empty() || clean != trimmed || clean.eq_ignore_ascii_case("default") {
        return false;
    }
    fs::create_dir_all(base.join("profiles").join(clean)).is_ok()
}

// ---------------------------------------------------------------------------
// Default browser registration (HKCU, no admin needed)
// ---------------------------------------------------------------------------

const PROG_ID: &str = "OxideHTML";
const CLIENT_KEY: &str = r"Software\Clients\StartMenuInternet\Oxide";

fn reg_add(key: &str, name: Option<&str>, value: &str) -> bool {
    let mut cmd = Command::new("reg");
    cmd.arg("add").arg(format!(r"HKCU\{key}"));
    match name {
        Some(n) => cmd.args(["/v", n]),
        None => cmd.arg("/ve"),
    };
    cmd.args(["/t", "REG_SZ", "/d", value, "/f"]);
    hide_window(&mut cmd);
    cmd.output().map(|o| o.status.success()).unwrap_or(false)
}

fn reg_delete(key: &str, name: Option<&str>) -> bool {
    let mut cmd = Command::new("reg");
    cmd.arg("delete").arg(format!(r"HKCU\{key}"));
    if let Some(n) = name {
        cmd.args(["/v", n]);
    }
    cmd.arg("/f");
    hide_window(&mut cmd);
    cmd.output().map(|o| o.status.success()).unwrap_or(false)
}

fn hide_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let _ = cmd;
}

/// Registry entries (key, value name, value) for registering `exe`; pure function for testing.
pub fn registration_entries(exe: &str) -> Vec<(String, Option<String>, String)> {
    let open_cmd = format!("\"{exe}\" \"%1\"");
    let e = |k: String, n: Option<&str>, v: &str| (k, n.map(|s| s.to_string()), v.to_string());
    let cap = format!(r"{CLIENT_KEY}\Capabilities");
    vec![
        e(format!(r"Software\Classes\{PROG_ID}"), None, "Oxide HTML Document"),
        e(format!(r"Software\Classes\{PROG_ID}"), Some("FriendlyTypeName"), "Oxide HTML Document"),
        e(format!(r"Software\Classes\{PROG_ID}\DefaultIcon"), None, &format!("{exe},0")),
        e(format!(r"Software\Classes\{PROG_ID}\shell\open\command"), None, &open_cmd),
        e(CLIENT_KEY.to_string(), None, "Oxide"),
        e(format!(r"{CLIENT_KEY}\DefaultIcon"), None, &format!("{exe},0")),
        e(format!(r"{CLIENT_KEY}\shell\open\command"), None, &format!("\"{exe}\"")),
        e(cap.clone(), Some("ApplicationName"), "Oxide"),
        e(cap.clone(), Some("ApplicationDescription"), "Oxide - fast, private, lightweight browser"),
        e(cap.clone(), Some("ApplicationIcon"), &format!("{exe},0")),
        e(format!(r"{cap}\URLAssociations"), Some("http"), PROG_ID),
        e(format!(r"{cap}\URLAssociations"), Some("https"), PROG_ID),
        e(format!(r"{cap}\FileAssociations"), Some(".htm"), PROG_ID),
        e(format!(r"{cap}\FileAssociations"), Some(".html"), PROG_ID),
        e(format!(r"{cap}\FileAssociations"), Some(".xhtml"), PROG_ID),
        e(r"Software\RegisteredApplications".to_string(), Some("Oxide"), &cap),
    ]
}

/// Registers Oxide as a browser candidate for the current user. Returns true if all keys were written.
/// Windows requires the user to confirm the default in Settings; see [`open_default_apps_settings`].
pub fn register_default_browser() -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    register_default_browser_for(&exe.to_string_lossy())
}

pub fn register_default_browser_for(exe: &str) -> bool {
    registration_entries(exe)
        .iter()
        .map(|(k, n, v)| reg_add(k, n.as_deref(), v))
        .fold(true, |a, b| a && b)
}

/// Removes all registry entries created by [`register_default_browser`].
pub fn unregister_default_browser() -> bool {
    let a = reg_delete(&format!(r"Software\Classes\{PROG_ID}"), None);
    let b = reg_delete(CLIENT_KEY, None);
    let c = reg_delete(r"Software\RegisteredApplications", Some("Oxide"));
    a || b || c
}

/// True if the Oxide ProgID is present in the registry.
pub fn is_registered() -> bool {
    let mut cmd = Command::new("reg");
    cmd.args(["query", &format!(r"HKCU\Software\Classes\{PROG_ID}")]);
    hide_window(&mut cmd);
    cmd.output().map(|o| o.status.success()).unwrap_or(false)
}

/// Opens Windows "Default apps" settings so the user can pick Oxide.
pub fn open_default_apps_settings() {
    let mut cmd = Command::new("cmd");
    cmd.args(["/C", "start", "", "ms-settings:defaultapps"]);
    hide_window(&mut cmd);
    let _ = cmd.spawn();
}

// ---------------------------------------------------------------------------
// Single instance forwarding (loopback TCP + token in a lock file)
// ---------------------------------------------------------------------------

const INSTANCE_FILE: &str = "instance.lock";
const MAX_MESSAGE: u64 = 64 * 1024;

fn make_token() -> String {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
    h.write_u32(std::process::id());
    format!("{:016x}", h.finish())
}

fn encode_message(token: &str, args: &LaunchArgs) -> String {
    let mut s = format!("OXIDE1\n{token}\n{}\n{}\n", args.incognito as u8, args.new_window as u8);
    for u in &args.urls {
        s.push_str(&u.replace(['\n', '\r'], ""));
        s.push('\n');
    }
    s
}

fn decode_message(msg: &str, token: &str) -> Option<LaunchArgs> {
    let mut lines = msg.lines();
    if lines.next()? != "OXIDE1" || lines.next()? != token {
        return None;
    }
    let incognito = lines.next()? == "1";
    let new_window = lines.next()? == "1";
    Some(LaunchArgs {
        incognito,
        new_window,
        register_default: false,
        unregister_default: false,
        profile: None,
        urls: lines.filter(|l| !l.is_empty()).map(|l| l.to_string()).collect(),
    })
}

/// Tries to hand `args` to an already running instance. Returns true if one accepted them
/// (the caller should then exit).
pub fn forward_to_running_instance(args: &LaunchArgs) -> bool {
    forward_in(&data_dir(), args)
}

pub fn forward_in(dir: &Path, args: &LaunchArgs) -> bool {
    let Ok(raw) = fs::read_to_string(dir.join(INSTANCE_FILE)) else { return false };
    let mut parts = raw.split_whitespace();
    let (Some(port), Some(token)) = (parts.next().and_then(|p| p.parse::<u16>().ok()), parts.next()) else {
        return false;
    };
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(500)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(1500)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(1500)));
    if stream.write_all(encode_message(token, args).as_bytes()).is_err() {
        return false;
    }
    let _ = stream.shutdown(std::net::Shutdown::Write);
    let mut resp = String::new();
    let _ = stream.read_to_string(&mut resp);
    resp.trim() == "OK"
}

/// Starts listening for forwarded launches. `on_launch` is called on a background thread; send
/// the args to the UI thread via an event-loop proxy. Writes the lock file on success.
pub fn start_instance_listener<F>(on_launch: F) -> std::io::Result<()>
where
    F: Fn(LaunchArgs) + Send + 'static,
{
    start_listener_in(&data_dir(), on_launch)
}

pub fn start_listener_in<F>(dir: &Path, on_launch: F) -> std::io::Result<()>
where
    F: Fn(LaunchArgs) + Send + 'static,
{
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let port = listener.local_addr()?.port();
    let token = make_token();
    let _ = fs::create_dir_all(dir);
    fs::write(dir.join(INSTANCE_FILE), format!("{port} {token}"))?;
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let _ = stream.set_read_timeout(Some(Duration::from_millis(1500)));
            let mut buf = String::new();
            let _ = (&stream).take(MAX_MESSAGE).read_to_string(&mut buf);
            match decode_message(&buf, &token) {
                Some(args) => {
                    let _ = stream.write_all(b"OK\n");
                    on_launch(args);
                }
                None => {
                    let _ = stream.write_all(b"DENIED\n");
                }
            }
        }
    });
    Ok(())
}

/// Removes the instance lock file (call on clean exit).
pub fn release_instance_lock() {
    let _ = fs::remove_file(data_dir().join(INSTANCE_FILE));
}

// ---------------------------------------------------------------------------
// Process memory stats
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub working_set_bytes: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemorySummary {
    pub browser_bytes: u64,
    pub webview_bytes: u64,
    pub webview_count: usize,
    pub total_bytes: u64,
}

#[cfg(windows)]
mod win {
    use super::ProcessInfo;

    #[repr(C)]
    struct ProcessMemoryCounters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set: usize,
        working_set: usize,
        quota_peak_paged: usize,
        quota_paged: usize,
        quota_peak_nonpaged: usize,
        quota_nonpaged: usize,
        pagefile: usize,
        peak_pagefile: usize,
    }

    #[repr(C)]
    struct ProcessEntry32W {
        size: u32,
        usage: u32,
        pid: u32,
        heap_id: usize,
        module_id: u32,
        threads: u32,
        parent_pid: u32,
        pri_class_base: i32,
        flags: u32,
        exe_file: [u16; 260],
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn GetCurrentProcessId() -> u32;
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
        fn CloseHandle(h: isize) -> i32;
        fn K32GetProcessMemoryInfo(h: isize, c: *mut ProcessMemoryCounters, cb: u32) -> i32;
        fn K32EmptyWorkingSet(h: isize) -> i32;
        fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> isize;
        fn Process32FirstW(snap: isize, e: *mut ProcessEntry32W) -> i32;
        fn Process32NextW(snap: isize, e: *mut ProcessEntry32W) -> i32;
    }

    pub fn trim_current_process() -> bool {
        unsafe { K32EmptyWorkingSet(GetCurrentProcess()) != 0 }
    }

    pub fn trim_pid(pid: u32) -> bool {
        // PROCESS_SET_QUOTA (0x0100) | PROCESS_QUERY_LIMITED_INFORMATION (0x1000)
        let h = unsafe { OpenProcess(0x0100 | 0x1000, 0, pid) };
        if h == 0 {
            return false;
        }
        let ok = unsafe { K32EmptyWorkingSet(h) != 0 };
        unsafe { CloseHandle(h) };
        ok
    }

    fn working_set(h: isize) -> u64 {
        let mut c: ProcessMemoryCounters = unsafe { std::mem::zeroed() };
        c.cb = std::mem::size_of::<ProcessMemoryCounters>() as u32;
        if unsafe { K32GetProcessMemoryInfo(h, &mut c, c.cb) } != 0 {
            c.working_set as u64
        } else {
            0
        }
    }

    pub fn current_process_memory() -> u64 {
        working_set(unsafe { GetCurrentProcess() })
    }

    pub fn current_pid() -> u32 {
        unsafe { GetCurrentProcessId() }
    }

    pub fn memory_of_pid(pid: u32) -> u64 {
        // PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ
        let h = unsafe { OpenProcess(0x1000 | 0x0010, 0, pid) };
        if h == 0 {
            return 0;
        }
        let ws = working_set(h);
        unsafe { CloseHandle(h) };
        ws
    }

    /// (pid, parent pid, exe name) for all processes.
    pub fn snapshot() -> Vec<(u32, u32, String)> {
        let mut out = Vec::new();
        let snap = unsafe { CreateToolhelp32Snapshot(0x2, 0) }; // TH32CS_SNAPPROCESS
        if snap == -1 || snap == 0 {
            return out;
        }
        let mut e: ProcessEntry32W = unsafe { std::mem::zeroed() };
        e.size = std::mem::size_of::<ProcessEntry32W>() as u32;
        let mut ok = unsafe { Process32FirstW(snap, &mut e) } != 0;
        while ok {
            let len = e.exe_file.iter().position(|&c| c == 0).unwrap_or(260);
            out.push((e.pid, e.parent_pid, String::from_utf16_lossy(&e.exe_file[..len])));
            ok = unsafe { Process32NextW(snap, &mut e) } != 0;
        }
        unsafe { CloseHandle(snap) };
        out
    }

    pub fn descendants() -> Vec<ProcessInfo> {
        let all = snapshot();
        let me = current_pid();
        let mut family = vec![me];
        let mut found = Vec::new();
        let mut i = 0;
        while i < family.len() {
            let parent = family[i];
            for (pid, ppid, name) in &all {
                if *ppid == parent && !family.contains(pid) {
                    family.push(*pid);
                    found.push((*pid, name.clone()));
                }
            }
            i += 1;
        }
        found
            .into_iter()
            .map(|(pid, name)| ProcessInfo { pid, working_set_bytes: memory_of_pid(pid), name })
            .collect()
    }
}

/// Working-set memory of the Oxide process itself, in bytes (0 on failure).
pub fn current_process_memory() -> u64 {
    #[cfg(windows)]
    {
        win::current_process_memory()
    }
    #[cfg(not(windows))]
    {
        0
    }
}

/// All child processes (recursively) spawned by Oxide – i.e. `msedgewebview2.exe` renderers, GPU,
/// utility processes – with their working sets. Sorted by memory, descending.
pub fn child_processes() -> Vec<ProcessInfo> {
    #[cfg(windows)]
    {
        let mut v = win::descendants();
        v.sort_by(|a, b| b.working_set_bytes.cmp(&a.working_set_bytes));
        v
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

pub fn memory_summary() -> MemorySummary {
    let browser = current_process_memory();
    let children = child_processes();
    let webview: u64 = children.iter().map(|p| p.working_set_bytes).sum();
    MemorySummary {
        browser_bytes: browser,
        webview_bytes: webview,
        webview_count: children.len(),
        total_bytes: browser + webview,
    }
}

#[derive(Debug, Clone, Default)]
pub struct MemoryTrimReport {
    pub before_bytes: u64,
    pub after_bytes: u64,
    pub freed_bytes: u64,
    pub processes_trimmed: usize,
}

/// Trims unused working-set pages from Oxide and every descendant `msedgewebview2.exe` process
/// back to the OS via `K32EmptyWorkingSet`.
pub fn trim_all_working_sets() -> MemoryTrimReport {
    #[cfg(windows)]
    {
        let before = memory_summary().total_bytes;
        let mut trimmed = 0usize;
        if win::trim_current_process() {
            trimmed += 1;
        }
        let self_pid = std::process::id();
        for p in child_processes() {
            if p.pid != self_pid && win::trim_pid(p.pid) {
                trimmed += 1;
            }
        }
        let after = memory_summary().total_bytes;
        MemoryTrimReport {
            before_bytes: before,
            after_bytes: after,
            freed_bytes: before.saturating_sub(after),
            processes_trimmed: trimmed,
        }
    }
    #[cfg(not(windows))]
    {
        MemoryTrimReport::default()
    }
}

/// "123.4 MB" style formatting.
pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    let b = bytes as f64;
    if b >= KB * KB * KB {
        format!("{:.2} GB", b / (KB * KB * KB))
    } else if b >= KB * KB {
        format!("{:.1} MB", b / (KB * KB))
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

// ---------------------------------------------------------------------------
// Reading list
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadingItem {
    pub url: String,
    pub title: String,
    #[serde(default)]
    pub added_at: u64,
    #[serde(default)]
    pub read: bool,
}

pub struct ReadingList {
    path: PathBuf,
    pub items: Vec<ReadingItem>,
}

impl ReadingList {
    pub fn load() -> Self {
        Self::load_from(&data_dir())
    }

    pub fn load_from(dir: &Path) -> Self {
        let _ = fs::create_dir_all(dir);
        let path = dir.join("reading_list.json");
        let items = read_json(&path).unwrap_or_default();
        Self { path, items }
    }

    pub fn save(&self) {
        write_json(&self.path, &self.items);
    }

    pub fn contains(&self, url: &str) -> bool {
        self.items.iter().any(|i| i.url == url)
    }

    /// Adds a page (newest first). Returns false for internal/empty/duplicate URLs.
    pub fn add(&mut self, url: &str, title: &str) -> bool {
        let lower = url.trim().to_ascii_lowercase();
        if lower.is_empty()
            || lower.starts_with("oxide://")
            || lower.starts_with("http://oxide.localhost")
            || lower.starts_with("about:")
            || self.contains(url)
        {
            return false;
        }
        self.items.insert(
            0,
            ReadingItem {
                url: url.to_string(),
                title: if title.trim().is_empty() { url.to_string() } else { title.trim().to_string() },
                added_at: now_unix(),
                read: false,
            },
        );
        self.save();
        true
    }

    /// Toggles membership; returns true if the page is now in the list.
    pub fn toggle(&mut self, url: &str, title: &str) -> bool {
        if self.contains(url) {
            self.remove(url);
            false
        } else {
            self.add(url, title)
        }
    }

    pub fn remove(&mut self, url: &str) {
        self.items.retain(|i| i.url != url);
        self.save();
    }

    pub fn set_read(&mut self, url: &str, read: bool) {
        if let Some(i) = self.items.iter_mut().find(|i| i.url == url) {
            i.read = read;
            self.save();
        }
    }

    pub fn unread_count(&self) -> usize {
        self.items.iter().filter(|i| !i.read).count()
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.save();
    }

    pub fn clear_read(&mut self) {
        self.items.retain(|i| !i.read);
        self.save();
    }
}

// ---------------------------------------------------------------------------
// Notes
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub id: u64,
    pub title: String,
    pub body: String,
    #[serde(default)]
    pub updated_at: u64,
}

pub struct Notes {
    path: PathBuf,
    pub notes: Vec<Note>,
}

impl Notes {
    pub fn load() -> Self {
        Self::load_from(&data_dir())
    }

    pub fn load_from(dir: &Path) -> Self {
        let _ = fs::create_dir_all(dir);
        let path = dir.join("notes.json");
        let notes = read_json(&path).unwrap_or_default();
        Self { path, notes }
    }

    pub fn save(&self) {
        write_json(&self.path, &self.notes);
    }

    pub fn add(&mut self, title: &str, body: &str) -> u64 {
        let id = self.notes.iter().map(|n| n.id).max().unwrap_or(0) + 1;
        self.notes.insert(
            0,
            Note { id, title: title.trim().to_string(), body: body.to_string(), updated_at: now_unix() },
        );
        self.save();
        id
    }

    /// Updates a note and moves it to the top. Returns false if the id is unknown.
    pub fn update(&mut self, id: u64, title: &str, body: &str) -> bool {
        let Some(pos) = self.notes.iter().position(|n| n.id == id) else { return false };
        let mut n = self.notes.remove(pos);
        n.title = title.trim().to_string();
        n.body = body.to_string();
        n.updated_at = now_unix();
        self.notes.insert(0, n);
        self.save();
        true
    }

    pub fn delete(&mut self, id: u64) -> bool {
        let before = self.notes.len();
        self.notes.retain(|n| n.id != id);
        let removed = self.notes.len() != before;
        if removed {
            self.save();
        }
        removed
    }

    pub fn get(&self, id: u64) -> Option<&Note> {
        self.notes.iter().find(|n| n.id == id)
    }

    pub fn search(&self, query: &str) -> Vec<&Note> {
        let q = query.trim().to_ascii_lowercase();
        self.notes
            .iter()
            .filter(|n| {
                q.is_empty() || n.title.to_ascii_lowercase().contains(&q) || n.body.to_ascii_lowercase().contains(&q)
            })
            .collect()
    }
}

// ---------------------------------------------------------------------------
// Crash recovery
// ---------------------------------------------------------------------------

const RUNNING_MARKER: &str = "session.running";

/// Call once at startup (not in incognito). Returns true if the previous run did NOT exit
/// cleanly (so the UI can offer a "restore tabs" page). Creates the running marker.
pub fn begin_session() -> bool {
    begin_session_in(&data_dir())
}

pub fn begin_session_in(dir: &Path) -> bool {
    let _ = fs::create_dir_all(dir);
    let marker = dir.join(RUNNING_MARKER);
    let crashed = marker.exists();
    let _ = fs::write(&marker, now_unix().to_string());
    crashed
}

/// Call on every clean exit path (last tab closed, window closed).
pub fn mark_clean_exit() {
    mark_clean_exit_in(&data_dir());
}

pub fn mark_clean_exit_in(dir: &Path) {
    let _ = fs::remove_file(dir.join(RUNNING_MARKER));
}

/// Groups child processes by exe name (name -> (count, total bytes)); handy for the task manager.
pub fn group_by_name(procs: &[ProcessInfo]) -> HashMap<String, (usize, u64)> {
    let mut m: HashMap<String, (usize, u64)> = HashMap::new();
    for p in procs {
        let e = m.entry(p.name.to_ascii_lowercase()).or_default();
        e.0 += 1;
        e.1 += p.working_set_bytes;
    }
    m
}

/// Applies real OS-level CPU scheduling priority limits to Oxide and its WebView2 child processes
/// (Opera GX CPU Limiter).
#[cfg(target_os = "windows")]
pub fn apply_cpu_limiter(enabled: bool, limit_pct: u8) {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        BELOW_NORMAL_PRIORITY_CLASS, GetCurrentProcess, IDLE_PRIORITY_CLASS,
        NORMAL_PRIORITY_CLASS, OpenProcess, PROCESS_SET_INFORMATION, SetPriorityClass,
    };

    let prio = if !enabled || limit_pct >= 90 {
        NORMAL_PRIORITY_CLASS
    } else if limit_pct <= 25 {
        IDLE_PRIORITY_CLASS
    } else {
        BELOW_NORMAL_PRIORITY_CLASS
    };

    unsafe {
        let _ = SetPriorityClass(GetCurrentProcess(), prio);
    }

    let self_pid = std::process::id();
    for p in child_processes() {
        if p.pid == self_pid {
            continue;
        }
        unsafe {
            if let Ok(h) = OpenProcess(PROCESS_SET_INFORMATION, false, p.pid) {
                let _ = SetPriorityClass(h, prio);
                let _ = CloseHandle(h);
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn apply_cpu_limiter(_enabled: bool, _limit_pct: u8) {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::mpsc;

    static CTR: AtomicU64 = AtomicU64::new(0);

    fn tmp() -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "oxide_sys_test_{}_{}",
            std::process::id(),
            CTR.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn parses_flags_and_urls() {
        let a = parse_launch_args(["--incognito", "--new-window", "https://example.com", "example.org", "--bogus"]);
        assert!(a.incognito && a.new_window);
        assert_eq!(a.urls, vec!["https://example.com", "example.org"]);
        let b = parse_launch_args(["--register-default"]);
        assert!(b.register_default && b.urls.is_empty());
        let c = parse_launch_args(["--", "--incognito"]);
        assert!(!c.incognito);
        assert!(parse_launch_args(Vec::<String>::new()).urls.is_empty());
        assert_eq!(parse_launch_args(["\"oxide://settings\""]).urls, vec!["oxide://settings"]);
    }

    #[test]
    fn local_files_become_file_urls() {
        let d = tmp();
        let f = d.join("a b.html");
        fs::write(&f, "<html></html>").unwrap();
        let a = parse_launch_args([f.to_string_lossy().to_string()]);
        assert_eq!(a.urls.len(), 1);
        assert!(a.urls[0].starts_with("file:///"), "{}", a.urls[0]);
        assert!(a.urls[0].ends_with("a%20b.html"), "{}", a.urls[0]);
        assert_eq!(path_to_file_url(r"C:\x y\z.html"), "file:///C:/x%20y/z.html");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn registration_entries_are_complete() {
        let e = registration_entries(r"C:\Oxide\oxide.exe");
        let has = |needle: &str| e.iter().any(|(k, n, v)| k.contains(needle) || n.as_deref() == Some(needle) || v == needle);
        assert!(has("URLAssociations") && has("FileAssociations") && has("RegisteredApplications"));
        assert!(e.iter().any(|(_, _, v)| v == "\"C:\\Oxide\\oxide.exe\" \"%1\""));
        assert!(e.iter().any(|(_, n, v)| n.as_deref() == Some("https") && v == "OxideHTML"));
    }

    #[test]
    fn single_instance_roundtrip_and_token_check() {
        let d = tmp();
        assert!(!forward_in(&d, &LaunchArgs::default())); // nothing running
        let (tx, rx) = mpsc::channel();
        let tx = std::sync::Mutex::new(tx);
        start_listener_in(&d, move |a| {
            let _ = tx.lock().unwrap().send(a);
        })
        .unwrap();
        let args = LaunchArgs {
            incognito: true,
            new_window: false,
            urls: vec!["https://a.com".into(), "oxide://history".into()],
            ..Default::default()
        };
        assert!(forward_in(&d, &args));
        let got = rx.recv_timeout(Duration::from_secs(3)).unwrap();
        assert_eq!(got, args);

        // wrong token is rejected
        let raw = fs::read_to_string(d.join(INSTANCE_FILE)).unwrap();
        let port: u16 = raw.split_whitespace().next().unwrap().parse().unwrap();
        let mut s = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        s.write_all(encode_message("badtoken", &args).as_bytes()).unwrap();
        s.shutdown(std::net::Shutdown::Write).unwrap();
        let mut r = String::new();
        s.read_to_string(&mut r).unwrap();
        assert_eq!(r.trim(), "DENIED");
        assert!(rx.recv_timeout(Duration::from_millis(300)).is_err());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn memory_stats_work() {
        assert!(current_process_memory() > 0);
        let s = memory_summary();
        assert!(s.total_bytes >= s.browser_bytes);
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(2048), "2 KB");
        assert_eq!(format_bytes(5 * 1024 * 1024), "5.0 MB");
        let g = group_by_name(&[
            ProcessInfo { pid: 1, name: "A.exe".into(), working_set_bytes: 10 },
            ProcessInfo { pid: 2, name: "a.exe".into(), working_set_bytes: 5 },
        ]);
        assert_eq!(g["a.exe"], (2, 15));
        let trim = trim_all_working_sets();
        assert!(trim.processes_trimmed >= 1);
    }

    #[test]
    fn reading_list_lifecycle() {
        let d = tmp();
        let mut r = ReadingList::load_from(&d);
        assert!(r.add("https://a.com", "A"));
        assert!(!r.add("https://a.com", "A"));
        assert!(!r.add("oxide://home", "x"));
        assert!(r.add("https://b.com", ""));
        assert_eq!(r.items[0].url, "https://b.com");
        assert_eq!(r.items[0].title, "https://b.com");
        r.set_read("https://a.com", true);
        assert_eq!(r.unread_count(), 1);
        assert_eq!(ReadingList::load_from(&d).items.len(), 2);
        assert!(!r.toggle("https://a.com", "A"));
        assert!(r.toggle("https://a.com", "A"));
        r.set_read("https://a.com", true);
        r.clear_read();
        assert_eq!(r.items.len(), 1);
        r.clear();
        assert!(ReadingList::load_from(&d).items.is_empty());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn notes_lifecycle() {
        let d = tmp();
        let mut n = Notes::load_from(&d);
        let a = n.add("Todo", "buy milk");
        let b = n.add("Ideas", "rust browser");
        assert_eq!((a, b), (1, 2));
        assert!(n.update(a, "Todo!", "buy oat milk"));
        assert_eq!(n.notes[0].id, a);
        assert!(!n.update(99, "x", "y"));
        assert_eq!(n.search("OAT").len(), 1);
        assert_eq!(n.search("").len(), 2);
        assert_eq!(Notes::load_from(&d).notes.len(), 2);
        assert!(n.delete(b));
        assert!(!n.delete(b));
        assert_eq!(n.get(a).unwrap().title, "Todo!");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn crash_marker() {
        let d = tmp();
        assert!(!begin_session_in(&d));
        assert!(begin_session_in(&d)); // previous run never marked clean exit
        mark_clean_exit_in(&d);
        assert!(!begin_session_in(&d));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn profiles_parsing_and_management() {
        let a = parse_launch_args(["--profile", "Work_1", "https://example.com"]);
        assert_eq!(a.profile.as_deref(), Some("Work_1"));
        assert_eq!(a.urls, vec!["https://example.com"]);

        let b = parse_launch_args(["--profile=dev-2"]);
        assert_eq!(b.profile.as_deref(), Some("dev-2"));

        let c = parse_launch_args(["--profile", "default"]);
        assert_eq!(c.profile, None);

        let d = tmp();
        assert_eq!(profile_dir_in(&d, None), d);
        assert_eq!(profile_dir_in(&d, Some("default")), d);
        assert_eq!(profile_dir_in(&d, Some("work-1")), d.join("profiles").join("work-1"));
        assert_eq!(list_profiles_in(&d), vec!["default"]);

        assert!(!create_profile_in(&d, ""));
        assert!(!create_profile_in(&d, "default"));
        assert!(!create_profile_in(&d, "../evil"));
        assert!(create_profile_in(&d, "Work_1"));
        assert!(create_profile_in(&d, "alpha-2"));
        assert_eq!(list_profiles_in(&d), vec!["default", "alpha-2", "Work_1"]);
        let _ = fs::remove_dir_all(&d);
    }
}
