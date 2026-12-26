// Public API surface is consumed incrementally by main.rs/pages.rs.
#![allow(dead_code)]

use std::collections::HashSet;
use std::sync::{
    Arc, RwLock,
    atomic::{AtomicBool, AtomicU64, Ordering},
};

fn normalize_whitelist_host(host: &str) -> String {
    let lower = host.trim().to_ascii_lowercase();
    let stripped = lower.strip_prefix("www.").unwrap_or(&lower);
    stripped.trim_end_matches('.').to_string()
}

/// Returns true if `page_host` (or one of its parent domains) is present in `whitelist`.
pub fn is_host_whitelisted(page_host: &str, whitelist: &HashSet<String>) -> bool {
    let norm = normalize_whitelist_host(page_host);
    if norm.is_empty() || whitelist.is_empty() {
        return false;
    }
    whitelist.iter().any(|entry| {
        let e = normalize_whitelist_host(entry);
        !e.is_empty()
            && (norm == e
                || (norm.len() > e.len()
                    && norm.ends_with(&e)
                    && norm.as_bytes()[norm.len() - e.len() - 1] == b'.'))
    })
}

/// Whitelist-aware ad/tracker check for a resource request initiated from `page_host`.
pub fn is_ad_or_tracker_for_page(
    request_url: &str,
    page_host: &str,
    whitelist: &HashSet<String>,
) -> bool {
    if !page_host.is_empty() && is_host_whitelisted(page_host, whitelist) {
        return false;
    }
    is_ad_or_tracker(request_url)
}

/// Fast domain & URL pattern matcher for major ad, tracker, telemetry, and popup networks.
pub fn is_ad_or_tracker(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    if lower.starts_with("oxide://")
        || lower.starts_with("http://oxide.localhost")
        || lower.starts_with("https://oxide.localhost")
    {
        return false;
    }

    let after_scheme = lower.split("://").nth(1).unwrap_or(&lower);
    let (host_port, path) = match after_scheme.find('/') {
        Some(idx) => (&after_scheme[..idx], &after_scheme[idx..]),
        None => (after_scheme, ""),
    };
    let host = host_port.split(':').next().unwrap_or("");

    const BLOCKED_DOMAINS: &[&str] = &[
        // Google Ads & Analytics
        "doubleclick.net",
        "googlesyndication.com",
        "googleadservices.com",
        "adservice.google.com",
        "google-analytics.com",
        "googletagmanager.com",
        "googletagservices.com",
        "pagead2.googlesyndication.com",
        "tpc.googlesyndication.com",
        "2mdn.net",
        "admeld.com",
        "admob.com",
        "app-measurement.com",
        "firebase-settings.crashlytics.com",
        // Major Ad Exchanges & Networks
        "adnxs.com",
        "adsrvr.org",
        "amazon-adsystem.com",
        "criteo.com",
        "criteo.net",
        "pubmatic.com",
        "rubiconproject.com",
        "openx.net",
        "casalemedia.com",
        "indexww.com",
        "smartadserver.com",
        "bidswitch.net",
        "sharethrough.com",
        "triplelift.com",
        "33across.com",
        "yieldmo.com",
        "lijit.com",
        "sovrn.com",
        "contextweb.com",
        "turn.com",
        "advertising.com",
        "adform.net",
        "adroll.com",
        "media.net",
        "mediavine.com",
        "adthrive.com",
        "ezoic.net",
        "teads.tv",
        "spotxchange.com",
        "spotx.tv",
        "springserve.com",
        "freewheel.tv",
        "fwmrm.net",
        "innovid.com",
        "flashtalking.com",
        "sizmek.com",
        "serving-sys.com",
        "adcolony.com",
        "applovin.com",
        "unityads.unity3d.com",
        "vungle.com",
        "inmobi.com",
        "mopub.com",
        "smaato.net",
        "gumgum.com",
        "kargo.com",
        "nativo.com",
        "rhythmone.com",
        "sonobi.com",
        "undertonenetworks.com",
        "undertone.com",
        "zemanta.com",
        // Native / Chumbox / Popups
        "taboola.com",
        "outbrain.com",
        "mgid.com",
        "revcontent.com",
        "zergnet.com",
        "popads.net",
        "popcash.net",
        "propellerads.com",
        "exoclick.com",
        "juicyads.com",
        "trafficjunky.net",
        "clickadu.com",
        "hilltopads.net",
        "adsterra.com",
        "adcash.com",
        "admaven.com",
        "pushwoosh.com",
        "onesignal.com",
        // Trackers, Session Replay & Telemetry
        "scorecardresearch.com",
        "quantserve.com",
        "hotjar.com",
        "hotjar.io",
        "clarity.ms",
        "mixpanel.com",
        "segment.io",
        "segment.com",
        "amplitude.com",
        "fullstory.com",
        "mouseflow.com",
        "crazyegg.com",
        "optimizely.com",
        "newrelic.com",
        "nr-data.net",
        "omtrdc.net",
        "demdex.net",
        "krxd.net",
        "bluekai.com",
        "exelator.com",
        "rlcdn.com",
        "tapad.com",
        "branch.io",
        "appsflyer.com",
        "adjust.com",
        "heap.io",
        "heapanalytics.com",
        "logrocket.com",
        "lr-ingest.io",
        "inspectlet.com",
        "luckyorange.com",
        "smartlook.com",
        "pendo.io",
        "chartbeat.com",
        "chartbeat.net",
        "parsely.com",
        "kissmetrics.com",
        "matomo.cloud",
        "hubspot.com",
        "hs-analytics.net",
        "hsadspixel.net",
        "marketo.net",
        "mktoresp.com",
        "pardot.com",
        "sentry-cdn.com",
        "bugsnag.com",
        "datadoghq-browser-agent.com",
        "ads.twitter.com",
        "ads-twitter.com",
        "analytics.twitter.com",
        "ads.linkedin.com",
        "snap.licdn.com",
        "px.ads.linkedin.com",
        "analytics.tiktok.com",
        "ads.tiktok.com",
        "ads.yahoo.com",
        "analytics.yahoo.com",
        "bat.bing.com",
        "ads.pinterest.com",
        "ct.pinterest.com",
        "tr.snapchat.com",
        "sc-static.net",
        "ads.reddit.com",
        "alb.reddit.com",
        "pixel.wp.com",
        "stats.wp.com",
        "mc.yandex.ru",
        "an.yandex.ru",
        "connect.facebook.net",
        "pixel.facebook.com",
        "an.facebook.com",
    ];

    for suffix in BLOCKED_DOMAINS {
        if host == *suffix
            || (host.len() > suffix.len()
                && host.ends_with(suffix)
                && host.as_bytes()[host.len() - suffix.len() - 1] == b'.')
        {
            return true;
        }
    }

    // Common ad-script & tracking pixel path signatures
    const BLOCKED_PATH_FRAGMENTS: &[&str] = &[
        "/pagead/",
        "/adsbygoogle.js",
        "/gpt/pubads_impl",
        "/prebid.js",
        "/prebid.",
        "/adserver/",
        "/adservice/",
        "/adsystem/",
        "/fbevents.js",
        "/gtag/js",
        "/gtm.js",
        "/analytics.js",
        "/ga.js",
        "/ads/ga-audiences",
        "/pagead/conversion",
        "/collect?v=",
        "/pixel.gif",
        "/tracking.js",
        "/popunder",
    ];

    BLOCKED_PATH_FRAGMENTS.iter().any(|p| path.contains(p))
}

// ---------------------------------------------------------------------------
// EasyList-style custom filters
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
struct FilterRule {
    pattern: String,
    /// `||` domain anchor
    domain_anchor: bool,
    /// `|` start anchor
    start_anchor: bool,
    /// trailing `|` end anchor
    end_anchor: bool,
    /// Some(true) = `$third-party`, Some(false) = `$~third-party`
    third_party: Option<bool>,
    /// `$domain=a.com|~b.com` (include, exclude)
    include_domains: Vec<String>,
    exclude_domains: Vec<String>,
}

/// A parsed set of EasyList-style rules (`||domain^`, `@@` exceptions, `*` wildcards, `^` separators,
/// `$third-party`, `$~third-party`, `$domain=`). Cosmetic (`##`) rules and comments are ignored.
#[derive(Debug, Clone, Default)]
pub struct FilterSet {
    blocks: Vec<FilterRule>,
    exceptions: Vec<FilterRule>,
}

fn parse_rule(line: &str) -> Option<FilterRule> {
    let mut rule = line.trim().to_ascii_lowercase();
    let (mut third_party, mut include, mut exclude) = (None, Vec::new(), Vec::new());
    if let Some(idx) = rule.rfind('$') {
        let opts = rule[idx + 1..].to_string();
        // only treat as options if they look like options
        if !opts.contains('/') {
            rule.truncate(idx);
            for opt in opts.split(',') {
                match opt {
                    "third-party" | "3p" => third_party = Some(true),
                    "~third-party" | "~3p" | "first-party" | "1p" => third_party = Some(false),
                    o if o.starts_with("domain=") => {
                        for d in o[7..].split('|') {
                            if let Some(x) = d.strip_prefix('~') {
                                exclude.push(x.to_string());
                            } else if !d.is_empty() {
                                include.push(d.to_string());
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    let mut domain_anchor = false;
    let mut start_anchor = false;
    let mut end_anchor = false;
    if let Some(r) = rule.strip_prefix("||") {
        domain_anchor = true;
        rule = r.to_string();
    } else if let Some(r) = rule.strip_prefix('|') {
        start_anchor = true;
        rule = r.to_string();
    }
    if let Some(r) = rule.strip_suffix('|') {
        end_anchor = true;
        rule = r.to_string();
    }
    if rule.is_empty() || rule == "*" {
        return None;
    }
    Some(FilterRule {
        pattern: rule,
        domain_anchor,
        start_anchor,
        end_anchor,
        third_party,
        include_domains: include,
        exclude_domains: exclude,
    })
}

fn is_sep(b: u8) -> bool {
    !(b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'.' || b == b'%')
}

/// Matches `pat` (with `*` and `^`) at the exact start of `text`; `end` requires consuming all text.
fn match_here(pat: &[u8], text: &[u8], end: bool) -> bool {
    match pat.first() {
        None => !end || text.is_empty(),
        Some(b'*') => (0..=text.len()).any(|i| match_here(&pat[1..], &text[i..], end)),
        Some(b'^') => {
            if text.is_empty() {
                // `^` matches end of address
                match_here(&pat[1..], text, end)
            } else if is_sep(text[0]) {
                match_here(&pat[1..], &text[1..], end)
            } else {
                false
            }
        }
        Some(&c) => !text.is_empty() && text[0] == c && match_here(&pat[1..], &text[1..], end),
    }
}

fn registrable_domain(host: &str) -> String {
    let labels: Vec<&str> = host.split('.').filter(|l| !l.is_empty()).collect();
    if labels.len() <= 2 {
        return host.to_string();
    }
    const SECOND_LEVEL: &[&str] = &["co", "com", "org", "net", "gov", "edu", "ac"];
    let n = labels.len();
    let take = if labels[n - 1].len() == 2 && SECOND_LEVEL.contains(&labels[n - 2]) { 3 } else { 2 };
    labels[n - take..].join(".")
}

/// True if the request host and the page host belong to different registrable domains.
pub fn is_third_party(request_host: &str, page_host: &str) -> bool {
    if request_host.is_empty() || page_host.is_empty() {
        return false;
    }
    registrable_domain(&request_host.to_ascii_lowercase())
        != registrable_domain(&page_host.to_ascii_lowercase())
}

fn host_matches(host: &str, domain: &str) -> bool {
    host == domain || (host.len() > domain.len() && host.ends_with(domain) && host.as_bytes()[host.len() - domain.len() - 1] == b'.')
}

impl FilterRule {
    fn matches(&self, url_lower: &str, req_host: &str, page_host: &str) -> bool {
        if let Some(tp) = self.third_party {
            if is_third_party(req_host, page_host) != tp {
                return false;
            }
        }
        if !self.include_domains.is_empty()
            && !self.include_domains.iter().any(|d| host_matches(page_host, d))
        {
            return false;
        }
        if self.exclude_domains.iter().any(|d| host_matches(page_host, d)) {
            return false;
        }
        let pat = self.pattern.as_bytes();
        let url_b = url_lower.as_bytes();
        let scheme_end = url_lower.find("://").map(|i| i + 3).unwrap_or(0);
        if self.domain_anchor {
            // match at start of host or after any `.` inside the host
            let host_end = url_lower[scheme_end..]
                .find(|c| c == '/' || c == '?' || c == ':' || c == '#')
                .map(|i| scheme_end + i)
                .unwrap_or(url_lower.len());
            let mut pos = scheme_end;
            loop {
                if match_here(pat, &url_b[pos..], self.end_anchor) {
                    return true;
                }
                match url_lower[pos..host_end].find('.') {
                    Some(i) => pos += i + 1,
                    None => return false,
                }
            }
        } else if self.start_anchor {
            match_here(pat, url_b, self.end_anchor)
        } else {
            (0..=url_b.len()).any(|i| match_here(pat, &url_b[i..], self.end_anchor))
        }
    }
}

impl FilterSet {
    /// Parses rules, one per line. Invalid/cosmetic/comment lines are skipped.
    pub fn parse<S: AsRef<str>>(lines: &[S]) -> Self {
        let mut set = FilterSet::default();
        for line in lines {
            let line = line.as_ref().trim();
            if line.is_empty() || line.starts_with('!') || line.starts_with('[') || line.contains("##") || line.contains("#@#") || line.contains("#?#") {
                continue;
            }
            if let Some(rest) = line.strip_prefix("@@") {
                if let Some(r) = parse_rule(rest) {
                    set.exceptions.push(r);
                }
            } else if let Some(r) = parse_rule(line) {
                set.blocks.push(r);
            }
        }
        set
    }

    pub fn parse_text(text: &str) -> Self {
        let lines: Vec<&str> = text.lines().collect();
        Self::parse(&lines)
    }

    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty() && self.exceptions.is_empty()
    }

    pub fn len(&self) -> usize {
        self.blocks.len() + self.exceptions.len()
    }

    fn prep(url: &str) -> Option<(String, String)> {
        let lower = url.to_ascii_lowercase();
        if lower.starts_with("oxide://") || lower.contains("oxide.localhost") {
            return None;
        }
        let host = crate::url_util::extract_host(&lower);
        Some((lower, host))
    }

    /// True if an `@@` exception matches the request.
    pub fn is_excepted(&self, request_url: &str, page_host: &str) -> bool {
        let Some((lower, host)) = Self::prep(request_url) else { return false };
        let page = page_host.to_ascii_lowercase();
        self.exceptions.iter().any(|r| r.matches(&lower, &host, &page))
    }

    /// True if a block rule matches and no exception does.
    pub fn should_block(&self, request_url: &str, page_host: &str) -> bool {
        let Some((lower, host)) = Self::prep(request_url) else { return false };
        let page = page_host.to_ascii_lowercase();
        self.blocks.iter().any(|r| r.matches(&lower, &host, &page))
            && !self.exceptions.iter().any(|r| r.matches(&lower, &host, &page))
    }
}

/// Full decision: page whitelist, then `@@` exceptions, then builtin lists, then custom block rules.
pub fn should_block_request(
    request_url: &str,
    page_host: &str,
    whitelist: &HashSet<String>,
    filters: &FilterSet,
) -> bool {
    if !page_host.is_empty() && is_host_whitelisted(page_host, whitelist) {
        return false;
    }
    if filters.is_excepted(request_url, page_host) {
        return false;
    }
    is_ad_or_tracker(request_url) || filters.should_block(request_url, page_host)
}

#[cfg(target_os = "windows")]
pub fn attach_network_adblock<F>(
    webview: &wry::WebView,
    enabled: Arc<AtomicBool>,
    blocked_count: Arc<AtomicU64>,
    on_blocked: F,
) where
    F: Fn() + Send + Sync + 'static,
{
    let empty_whitelist = Arc::new(RwLock::new(HashSet::new()));
    attach_network_adblock_with_whitelist(
        webview,
        enabled,
        blocked_count,
        empty_whitelist,
        on_blocked,
    );
}

#[cfg(target_os = "windows")]
pub fn attach_network_adblock_with_whitelist<F>(
    webview: &wry::WebView,
    enabled: Arc<AtomicBool>,
    blocked_count: Arc<AtomicU64>,
    whitelist: Arc<RwLock<HashSet<String>>>,
    on_blocked: F,
) where
    F: Fn() + Send + Sync + 'static,
{
    attach_network_adblock_full(
        webview,
        enabled,
        blocked_count,
        whitelist,
        Arc::new(RwLock::new(FilterSet::default())),
        on_blocked,
    );
}

/// Full-featured variant: shared whitelist plus shared custom `FilterSet` (swap its contents
/// via `*filters.write().unwrap() = FilterSet::parse(...)` when settings change).
#[cfg(target_os = "windows")]
pub fn attach_network_adblock_full<F>(
    webview: &wry::WebView,
    enabled: Arc<AtomicBool>,
    blocked_count: Arc<AtomicU64>,
    whitelist: Arc<RwLock<HashSet<String>>>,
    filters: Arc<RwLock<FilterSet>>,
    on_blocked: F,
) where
    F: Fn() + Send + Sync + 'static,
{
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL, ICoreWebView2, ICoreWebView2_2,
        ICoreWebView2WebResourceRequestedEventArgs,
    };
    use webview2_com::WebResourceRequestedEventHandler;
    use windows::core::{Interface, PWSTR, w};
    use wry::WebViewExtWindows;

    let controller = webview.controller();
    let Ok(core) = (unsafe { controller.CoreWebView2() }) else {
        return;
    };

    let env = core
        .cast::<ICoreWebView2_2>()
        .ok()
        .and_then(|c2| unsafe { c2.Environment().ok() });

    let Some(env) = env else {
        return;
    };

    unsafe {
        if core
            .AddWebResourceRequestedFilter(w!("*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)
            .is_err()
        {
            return;
        }

        let handler = WebResourceRequestedEventHandler::create(Box::new(
            move |sender: Option<ICoreWebView2>,
                  args: Option<ICoreWebView2WebResourceRequestedEventArgs>| {
                if !enabled.load(Ordering::Relaxed) {
                    return Ok(());
                }
                let Some(args) = args else {
                    return Ok(());
                };
                let Ok(request) = args.Request() else {
                    return Ok(());
                };
                let mut uri_ptr = PWSTR::null();
                if request.Uri(&mut uri_ptr).is_err() || uri_ptr.is_null() {
                    return Ok(());
                }
                let uri = uri_ptr.to_string().unwrap_or_default();
                windows::Win32::System::Com::CoTaskMemFree(Some(uri_ptr.as_ptr() as _));

                let mut page_host = String::new();
                if let Some(wv) = sender {
                    let mut src_ptr = PWSTR::null();
                    if wv.Source(&mut src_ptr).is_ok() && !src_ptr.is_null() {
                        let page_uri = src_ptr.to_string().unwrap_or_default();
                        windows::Win32::System::Com::CoTaskMemFree(Some(src_ptr.as_ptr() as _));
                        page_host = crate::url_util::extract_host(&page_uri);
                    }
                }

                let should_block = match (whitelist.read(), filters.read()) {
                    (Ok(wl), Ok(fs)) => should_block_request(&uri, &page_host, &wl, &fs),
                    _ => is_ad_or_tracker(&uri),
                };

                if should_block {
                    if let Ok(resp) = env.CreateWebResourceResponse(
                        None,
                        403,
                        w!("Blocked"),
                        w!("Content-Type: text/plain"),
                    ) {
                        let _ = args.SetResponse(&resp);
                        blocked_count.fetch_add(1, Ordering::Relaxed);
                        on_blocked();
                    }
                }
                Ok(())
            },
        ));

        let mut token = 0i64;
        let _ = core.add_WebResourceRequested(&handler, &mut token);
    }
}

/// JavaScript snippet that injects or removes Oxide's lightweight cosmetic ad-hiding stylesheet.
/// Hides leftover empty ad containers on pages where network adblocking is active and the host
/// is not whitelisted.
pub fn cosmetic_adblock_script(enable: bool) -> &'static str {
    if enable {
        r#"(function(){
            var id = 'oxide-cosmetic-adblock';
            if (document.getElementById(id)) return;
            var s = document.createElement('style');
            s.id = id;
            s.textContent = [
                'ins.adsbygoogle',
                '.adsbygoogle',
                '[id^="google_ads_iframe"]',
                '[id^="div-gpt-ad"]',
                'iframe[src*="doubleclick.net"]',
                'iframe[src*="googlesyndication.com"]',
                'ytd-ad-slot-renderer',
                'ytd-promoted-sparkles-web-renderer',
                'ytd-display-ad-renderer',
                '#masthead-ad',
                '.ytp-ad-overlay-container',
                '[id*="taboola-"]',
                '.trc_rbox_container',
                '.OUTBRAIN',
                '[data-widget-id^="outbrain"]'
            ].join(',') + '{ display: none !important; }';
            (document.head || document.documentElement).appendChild(s);
        })();"#
    } else {
        r#"(function(){
            var el = document.getElementById('oxide-cosmetic-adblock');
            if (el) el.remove();
        })();"#
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_internal_urls_never_blocked() {
        assert!(!is_ad_or_tracker("oxide://home"));
        assert!(!is_ad_or_tracker("http://oxide.localhost/settings"));
        assert!(!is_ad_or_tracker("https://oxide.localhost/pagead/test"));
    }

    #[test]
    fn test_blocked_domains_and_subdomains() {
        assert!(is_ad_or_tracker("https://doubleclick.net/pixel"));
        assert!(is_ad_or_tracker("https://ad.doubleclick.net/ddm/trackimp"));
        assert!(is_ad_or_tracker("https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js"));
        assert!(is_ad_or_tracker("https://static.hotjar.com/c/hotjar-123.js"));
        assert!(is_ad_or_tracker("https://connect.facebook.net/en_US/fbevents.js"));
        assert!(is_ad_or_tracker("https://cdn.taboola.com/libtrc/loader.js"));
        assert!(!is_ad_or_tracker("https://notdoubleclick.net/script.js"));
        assert!(!is_ad_or_tracker("https://github.com/rust-lang/rust"));
    }

    #[test]
    fn test_blocked_path_fragments() {
        assert!(is_ad_or_tracker("https://example.com/static/prebid.js"));
        assert!(is_ad_or_tracker("https://example.com/gtag/js?id=G-123"));
        assert!(is_ad_or_tracker("https://example.com/adserver/banner.js"));
        assert!(!is_ad_or_tracker("https://example.com/assets/app.js"));
    }

    #[test]
    fn test_whitelist_for_page() {
        let mut wl = HashSet::new();
        wl.insert("example.com".to_string());

        let ad_url = "https://doubleclick.net/ad.js";
        assert!(!is_ad_or_tracker_for_page(ad_url, "example.com", &wl));
        assert!(!is_ad_or_tracker_for_page(ad_url, "www.example.com", &wl));
        assert!(!is_ad_or_tracker_for_page(ad_url, "news.example.com", &wl));
        assert!(is_ad_or_tracker_for_page(ad_url, "other-site.com", &wl));
        assert!(is_ad_or_tracker_for_page(ad_url, "", &wl));
    }

    #[test]
    fn test_custom_filters() {
        let f = FilterSet::parse(&[
            "! comment",
            "[Adblock Plus 2.0]",
            "example.com##.banner",
            "||ads.example.com^",
            "||tracker.net^$third-party",
            "/banner/*/img^",
            "@@||ads.example.com/allowed^",
            "|https://exact.com/x|",
            "||only.com^$domain=a.com|~b.a.com",
        ]);
        assert_eq!(f.len(), 6);
        let w = "site.org";
        assert!(f.should_block("https://ads.example.com/x.js", w));
        assert!(f.should_block("https://sub.ads.example.com/x.js", w));
        assert!(!f.should_block("https://notads.example.com/x.js", w));
        assert!(!f.should_block("https://ads.example.com/allowed/x.js", w));
        assert!(f.should_block("https://tracker.net/p.gif", w));
        assert!(!f.should_block("https://tracker.net/p.gif", "tracker.net"));
        assert!(f.should_block("https://cdn.com/banner/300/img?x=1", w));
        assert!(f.should_block("https://exact.com/x", w));
        assert!(!f.should_block("https://exact.com/xy", w));
        assert!(f.should_block("https://only.com/a", "a.com"));
        assert!(!f.should_block("https://only.com/a", "other.com"));
        assert!(!f.should_block("https://only.com/a", "b.a.com"));
        assert!(!f.should_block("oxide://home", w));
        assert!(FilterSet::parse_text("\n! x\n").is_empty());
    }

    #[test]
    fn test_should_block_request_combined() {
        let f = FilterSet::parse(&["||blockme.io^", "@@||doubleclick.net^$domain=friendly.com"]);
        let mut wl = HashSet::new();
        wl.insert("trusted.com".to_string());
        assert!(should_block_request("https://blockme.io/a", "x.com", &wl, &f));
        assert!(!should_block_request("https://blockme.io/a", "trusted.com", &wl, &f));
        assert!(should_block_request("https://doubleclick.net/a", "x.com", &wl, &f));
        assert!(!should_block_request("https://doubleclick.net/a", "friendly.com", &wl, &f));
    }

    #[test]
    fn test_third_party() {
        assert!(is_third_party("cdn.other.com", "site.org"));
        assert!(!is_third_party("cdn.site.org", "www.site.org"));
        assert!(!is_third_party("a.example.co.uk", "b.example.co.uk"));
        assert!(is_third_party("a.example.co.uk", "b.other.co.uk"));
    }

    #[test]
    fn test_cosmetic_adblock_script() {
        let on = cosmetic_adblock_script(true);
        assert!(on.contains("oxide-cosmetic-adblock"));
        assert!(on.contains("display: none !important"));
        let off = cosmetic_adblock_script(false);
        assert!(off.contains("oxide-cosmetic-adblock"));
        assert!(off.contains("el.remove()"));
    }
}
