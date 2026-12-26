// Public API surface is consumed incrementally by main.rs/pages.rs.
#![allow(dead_code)]

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

pub use crate::url_util::SearchEngine;

const MAX_HISTORY_ENTRIES: usize = 1000;
const MAX_DOWNLOAD_ENTRIES: usize = 500;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub url: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub url: String,
    pub title: String,
    pub visited_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadEntry {
    pub id: u64,
    pub url: String,
    pub filename: String,
    pub path: String,
    pub state: String,
    pub started_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Suggestion {
    pub url: String,
    pub title: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub search_engine: String,
    pub adblock_enabled: bool,
    pub auto_hibernate_minutes: u64,
    pub restore_session: bool,
    pub show_bookmarks_bar: bool,
    pub theme: String,
    pub adblock_whitelist: Vec<String>,
    pub homepage: String,
    /// Per-host zoom factor (1.0 = 100%).
    pub site_zoom: HashMap<String, f64>,
    /// User-editable EasyList-style filter rules.
    pub custom_filters: Vec<String>,
    /// Custom search engines with keyword shortcuts.
    pub custom_search_engines: Vec<SearchEngine>,
    /// host -> (permission kind -> "allow" | "block"). Absent means "ask".
    pub site_permissions: HashMap<String, HashMap<String, String>>,
    /// Clear history/downloads/cookies when the browser exits.
    pub clear_data_on_exit: bool,
    /// Custom User-Agent string (empty = WebView2 default).
    pub user_agent: String,
    /// Persisted main window inner logical width.
    pub window_width: u32,
    /// Persisted main window inner logical height.
    pub window_height: u32,
    /// Whether the main window was maximized on last exit.
    pub window_maximized: bool,
    /// Opera GX-style left sidebar visible.
    pub gx_sidebar_enabled: bool,
    /// Opera GX-style synthesized UI/keyboard sound effects.
    pub gx_sounds_enabled: bool,
    /// UI sound volume (0..=100).
    pub gx_sound_volume: u8,
    /// GX Control RAM limiter enabled.
    pub gx_ram_limiter_enabled: bool,
    /// GX Control RAM limit in MB.
    pub gx_ram_limit_mb: u64,
    /// Automatically hibernate background tabs when RAM exceeds limit.
    pub gx_ram_hard_limit: bool,
    /// GX Control CPU limiter enabled.
    pub gx_cpu_limiter_enabled: bool,
    /// GX Control CPU cap percentage (25, 50, 75, 100).
    pub gx_cpu_limit_pct: u8,
    /// GX Control Network limiter enabled.
    pub gx_net_limiter_enabled: bool,
    /// GX Control Network cap in Mbps.
    pub gx_net_limit_mbps: u32,
    /// Force dark mode on all websites automatically.
    pub gx_force_dark_pages: bool,
    /// Panic button safe destination URL.
    pub gx_panic_url: String,
    /// Active workspace index (0: Genel, 1: Kod/İş, 2: Oyun/Medya).
    pub gx_active_workspace: u8,
    /// Embedded VPN preferred region ("optimal", "eu", "us", "asia").
    pub vpn_region: String,
    /// Optional custom VPN/proxy gateway (`socks5://...` or `http://...`).
    pub vpn_custom_proxy: String,
    /// Memory optimization profile: `"eco"`, `"balanced"`, or `"performance"`.
    pub memory_profile: String,
    /// Auto soft-suspend inactive background tabs (zero reload) after N seconds (0 = off).
    pub auto_suspend_seconds: u64,
    /// Automatically trim working-set RAM & suspend background tabs when window is minimized.
    pub trim_on_minimize: bool,
}

/// Permission kinds tracked per site.
pub const PERMISSION_KINDS: &[&str] = &["camera", "microphone", "geolocation", "notifications"];

impl Default for Settings {
    fn default() -> Self {
        Self {
            search_engine: "google".to_string(),
            adblock_enabled: true,
            auto_hibernate_minutes: 10,
            restore_session: true,
            show_bookmarks_bar: true,
            theme: "dark".to_string(),
            adblock_whitelist: Vec::new(),
            homepage: "oxide://home".to_string(),
            site_zoom: HashMap::new(),
            custom_filters: Vec::new(),
            custom_search_engines: Vec::new(),
            site_permissions: HashMap::new(),
            clear_data_on_exit: false,
            user_agent: String::new(),
            window_width: 1280,
            window_height: 820,
            window_maximized: false,
            gx_sidebar_enabled: true,
            gx_sounds_enabled: false,
            gx_sound_volume: 55,
            gx_ram_limiter_enabled: false,
            gx_ram_limit_mb: 2048,
            gx_ram_hard_limit: false,
            gx_cpu_limiter_enabled: false,
            gx_cpu_limit_pct: 50,
            gx_net_limiter_enabled: false,
            gx_net_limit_mbps: 25,
            gx_force_dark_pages: false,
            gx_panic_url: "https://en.wikipedia.org/wiki/Rust_(programming_language)".to_string(),
            gx_active_workspace: 0,
            vpn_region: "optimal".to_string(),
            vpn_custom_proxy: String::new(),
            memory_profile: "balanced".to_string(),
            auto_suspend_seconds: 30,
            trim_on_minimize: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedTab {
    pub url: String,
    pub title: String,
    #[serde(default)]
    pub workspace: u8,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SessionData {
    pub tabs: Vec<SavedTab>,
    pub active_index: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordEntry {
    pub id: u64,
    pub host: String,
    pub username: String,
    pub password: String,
    pub updated_at: u64,
}

/// A vault record as it is on disk; `secret` is the encrypted password.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredPasswordEntry {
    pub id: u64,
    pub host: String,
    pub username: String,
    pub secret: String,
    pub updated_at: u64,
}

pub struct Store {
    dir: PathBuf,
    pub bookmarks: Vec<Bookmark>,
    pub history: Vec<HistoryEntry>,
    pub downloads: Vec<DownloadEntry>,
    pub settings: Settings,
    /// bookmark url -> folder name (bookmarks absent here are in the root).
    pub bookmark_folders: BTreeMap<String, String>,
    pub passwords: Vec<PasswordEntry>,
    /// Records that could not be decrypted (e.g. copied from another Windows account).
    /// Written back as they are until the user deletes them.
    pub locked_passwords: Vec<StoredPasswordEntry>,
    /// `passwords.json` exists but could not be read or parsed.
    vault_unreadable: bool,
}

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("oxide")
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn is_internal_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.is_empty()
        || lower.starts_with("oxide://")
        || lower.starts_with("http://oxide.localhost")
        || lower.starts_with("https://oxide.localhost")
        || lower.starts_with("about:")
}

fn normalize_host(host: &str) -> String {
    let trimmed = host.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let extracted = if trimmed.contains("://") || trimmed.contains('/') {
        crate::url_util::extract_host(trimmed)
    } else {
        trimmed
            .to_ascii_lowercase()
            .split(':')
            .next()
            .unwrap_or("")
            .trim_end_matches('.')
            .to_string()
    };
    extracted
        .strip_prefix("www.")
        .unwrap_or(&extracted)
        .to_string()
}

fn unescape_html(input: &str) -> String {
    input
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

fn extract_attr(attrs: &str, name: &str) -> Option<String> {
    let lower = attrs.to_ascii_lowercase();
    let key = format!("{name}=");
    let mut from = 0;
    while let Some(p) = lower[from..].find(&key) {
        let pos = from + p;
        let ok = pos == 0 || lower.as_bytes()[pos - 1].is_ascii_whitespace();
        if ok {
            let rest = &attrs[pos + key.len()..];
            let quote = rest.chars().next()?;
            if quote == '"' || quote == '\'' {
                let inner = &rest[1..];
                return inner.find(quote).map(|e| inner[..e].to_string());
            }
            return Some(rest.split_whitespace().next()?.to_string());
        }
        from = pos + key.len();
    }
    None
}

fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

impl Store {
    pub fn load() -> Self {
        Self::load_from(data_dir())
    }

    pub fn load_from(dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&dir);

        let bookmarks: Vec<Bookmark> = read_json(dir.join("bookmarks.json")).unwrap_or_else(|| {
            vec![
                Bookmark {
                    url: "https://www.google.com".into(),
                    title: "Google".into(),
                },
                Bookmark {
                    url: "https://www.youtube.com".into(),
                    title: "YouTube".into(),
                },
                Bookmark {
                    url: "https://github.com".into(),
                    title: "GitHub".into(),
                },
                Bookmark {
                    url: "https://tr.wikipedia.org".into(),
                    title: "Wikipedia".into(),
                },
            ]
        });

        let history: Vec<HistoryEntry> = read_json(dir.join("history.json")).unwrap_or_default();
        let downloads: Vec<DownloadEntry> =
            read_json(dir.join("downloads.json")).unwrap_or_default();
        let settings: Settings = read_json(dir.join("settings.json")).unwrap_or_default();
        let bookmark_folders: BTreeMap<String, String> =
            read_json(dir.join("bookmark_folders.json")).unwrap_or_default();
        let (stored_pws, vault_unreadable) = match fs::read(dir.join("passwords.json")) {
            Ok(raw) => match serde_json::from_slice::<Vec<StoredPasswordEntry>>(&raw) {
                Ok(stored) => (stored, false),
                Err(_) => (Vec::new(), true),
            },
            Err(e) => (Vec::new(), e.kind() != std::io::ErrorKind::NotFound),
        };
        let legacy_key = derive_legacy_vault_key(&dir);
        let mut passwords = Vec::new();
        let mut locked_passwords = Vec::new();
        for sp in stored_pws {
            match decode_secret(&sp.secret, &legacy_key) {
                Some(password) => passwords.push(PasswordEntry {
                    id: sp.id,
                    host: sp.host,
                    username: sp.username,
                    password,
                    updated_at: sp.updated_at,
                }),
                None => locked_passwords.push(sp),
            }
        }

        Self {
            dir,
            bookmarks,
            history,
            downloads,
            settings,
            bookmark_folders,
            passwords,
            locked_passwords,
            vault_unreadable,
        }
    }

    pub fn is_bookmarked(&self, url: &str) -> bool {
        self.bookmarks.iter().any(|b| b.url == url)
    }

    pub fn toggle_bookmark(&mut self, url: &str, title: &str) -> bool {
        if is_internal_url(url) {
            return false;
        }
        if let Some(pos) = self.bookmarks.iter().position(|b| b.url == url) {
            self.bookmarks.remove(pos);
            self.save_bookmarks();
            false
        } else {
            self.bookmarks.push(Bookmark {
                url: url.to_string(),
                title: if title.trim().is_empty() {
                    url.to_string()
                } else {
                    title.to_string()
                },
            });
            self.save_bookmarks();
            true
        }
    }

    pub fn remove_bookmark(&mut self, url: &str) {
        self.bookmarks.retain(|b| b.url != url);
        self.bookmark_folders.remove(url);
        self.save_bookmarks();
        self.save_bookmark_folders();
    }

    pub fn save_bookmark_folders(&self) {
        write_json(self.dir.join("bookmark_folders.json"), &self.bookmark_folders);
    }

    /// Moves a bookmark into `folder` (empty string = root). Returns false if not bookmarked.
    pub fn set_bookmark_folder(&mut self, url: &str, folder: &str) -> bool {
        if !self.is_bookmarked(url) {
            return false;
        }
        let folder = folder.trim();
        if folder.is_empty() {
            self.bookmark_folders.remove(url);
        } else {
            self.bookmark_folders.insert(url.to_string(), folder.to_string());
        }
        self.save_bookmark_folders();
        true
    }

    /// Folder of a bookmark (empty string for root).
    pub fn bookmark_folder(&self, url: &str) -> String {
        self.bookmark_folders.get(url).cloned().unwrap_or_default()
    }

    /// Sorted unique non-empty folder names.
    pub fn folder_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .bookmark_folders
            .iter()
            .filter(|(u, _)| self.is_bookmarked(u))
            .map(|(_, f)| f.clone())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        names.sort_by_key(|n| n.to_ascii_lowercase());
        names
    }

    /// Bookmarks in `folder` (empty string = root bookmarks).
    pub fn bookmarks_in_folder(&self, folder: &str) -> Vec<Bookmark> {
        self.bookmarks
            .iter()
            .filter(|b| self.bookmark_folder(&b.url) == folder)
            .cloned()
            .collect()
    }

    /// Imports bookmarks from a Netscape-style HTML export. Returns number added.
    pub fn import_bookmarks_html(&mut self, html: &str) -> usize {
        let lower = html.to_ascii_lowercase();
        let mut added = 0;
        let mut stack: Vec<String> = Vec::new();
        let mut pending: Option<String> = None;
        let mut i = 0;
        while let Some(rel) = lower[i..].find('<') {
            let start = i + rel;
            let Some(end_rel) = lower[start..].find('>') else { break };
            let end = start + end_rel;
            let tag = &lower[start + 1..end];
            if tag.starts_with("h3") {
                let close = lower[end..].find("</h3").map(|c| end + c).unwrap_or(html.len());
                pending = Some(unescape_html(html[end + 1..close].trim()));
                i = close;
                continue;
            } else if tag.starts_with("dl") {
                stack.push(pending.take().unwrap_or_else(|| stack.last().cloned().unwrap_or_default()));
            } else if tag.starts_with("/dl") {
                stack.pop();
            } else if tag.starts_with("a ") || tag == "a" {
                let close = lower[end..].find("</a").map(|c| end + c).unwrap_or(html.len());
                let attrs = &html[start + 1..end];
                let title = unescape_html(html[end + 1..close].trim());
                if let Some(url) = extract_attr(attrs, "href") {
                    let url = unescape_html(&url);
                    if self.add_imported(&url, &title, stack.last().map(|s| s.as_str()).unwrap_or("")) {
                        added += 1;
                    }
                }
                i = close;
                continue;
            }
            i = end + 1;
        }
        if added > 0 {
            self.save_bookmarks();
            self.save_bookmark_folders();
        }
        added
    }

    /// Imports bookmarks from JSON: either this browser's `[{url,title,folder?}]` array or a
    /// Chromium `Bookmarks` file (`roots` tree). Returns number added.
    pub fn import_bookmarks_json(&mut self, json: &str) -> usize {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(json) else {
            return 0;
        };
        let mut items: Vec<(String, String, String)> = Vec::new();
        fn walk(v: &serde_json::Value, folder: &str, out: &mut Vec<(String, String, String)>) {
            match v {
                serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, folder, out)),
                serde_json::Value::Object(o) => {
                    let s = |k: &str| o.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
                    if let Some(url) = o.get("url").and_then(|x| x.as_str()) {
                        let f = if folder.is_empty() { s("folder") } else { folder.to_string() };
                        let title = if o.contains_key("title") { s("title") } else { s("name") };
                        out.push((url.to_string(), title, f));
                    } else if o.get("type").and_then(|x| x.as_str()) == Some("folder") {
                        let name = s("name");
                        if let Some(c) = o.get("children") {
                            walk(c, &name, out);
                        }
                    } else {
                        for (k, child) in o {
                            if k == "roots" || child.is_object() || child.is_array() {
                                walk(child, folder, out);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        walk(&value, "", &mut items);
        let mut added = 0;
        for (url, title, folder) in items {
            if self.add_imported(&url, &title, &folder) {
                added += 1;
            }
        }
        if added > 0 {
            self.save_bookmarks();
            self.save_bookmark_folders();
        }
        added
    }

    fn add_imported(&mut self, url: &str, title: &str, folder: &str) -> bool {
        let lower = url.trim().to_ascii_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://")) || is_internal_url(url) {
            return false;
        }
        if self.is_bookmarked(url.trim()) {
            return false;
        }
        let url = url.trim().to_string();
        self.bookmarks.push(Bookmark {
            title: if title.trim().is_empty() { url.clone() } else { title.trim().to_string() },
            url: url.clone(),
        });
        let folder = folder.trim();
        if !folder.is_empty() && !folder.eq_ignore_ascii_case("bookmarks bar") {
            self.bookmark_folders.insert(url, folder.to_string());
        }
        true
    }

    // ---- Per-site zoom ----

    pub fn site_zoom(&self, host: &str) -> Option<f64> {
        self.settings.site_zoom.get(&normalize_host(host)).copied()
    }

    /// Stores zoom for a host; a factor of ~1.0 removes the entry.
    pub fn set_site_zoom(&mut self, host: &str, zoom: f64) {
        let h = normalize_host(host);
        if h.is_empty() || !zoom.is_finite() {
            return;
        }
        let zoom = zoom.clamp(0.25, 5.0);
        if (zoom - 1.0).abs() < 0.001 {
            self.settings.site_zoom.remove(&h);
        } else {
            self.settings.site_zoom.insert(h, zoom);
        }
        self.save_settings();
    }

    // ---- Site permissions ----

    /// Returns "allow", "block" or "ask".
    pub fn get_permission(&self, host: &str, kind: &str) -> String {
        self.settings
            .site_permissions
            .get(&normalize_host(host))
            .and_then(|m| m.get(kind))
            .cloned()
            .unwrap_or_else(|| "ask".to_string())
    }

    /// Sets "allow" / "block"; any other value (e.g. "ask") resets to default.
    pub fn set_permission(&mut self, host: &str, kind: &str, value: &str) -> bool {
        let h = normalize_host(host);
        if h.is_empty() || !PERMISSION_KINDS.contains(&kind) {
            return false;
        }
        if value == "allow" || value == "block" {
            self.settings
                .site_permissions
                .entry(h)
                .or_default()
                .insert(kind.to_string(), value.to_string());
        } else if let Some(m) = self.settings.site_permissions.get_mut(&h) {
            m.remove(kind);
            if m.is_empty() {
                self.settings.site_permissions.remove(&h);
            }
        }
        self.save_settings();
        true
    }

    pub fn clear_site_permissions(&mut self, host: &str) {
        self.settings.site_permissions.remove(&normalize_host(host));
        self.save_settings();
    }

    // ---- Custom filters / search engines ----

    pub fn set_custom_filters(&mut self, text: &str) {
        self.settings.custom_filters = text
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
        self.save_settings();
    }

    pub fn add_search_engine(&mut self, name: &str, keyword: &str, url_template: &str) -> bool {
        let (name, keyword, tpl) = (name.trim(), keyword.trim(), url_template.trim());
        if name.is_empty() || tpl.is_empty() || !(tpl.starts_with("http://") || tpl.starts_with("https://")) {
            return false;
        }
        self.settings
            .custom_search_engines
            .retain(|e| !e.name.eq_ignore_ascii_case(name));
        self.settings.custom_search_engines.push(SearchEngine {
            name: name.to_string(),
            keyword: keyword.to_string(),
            url_template: tpl.to_string(),
        });
        self.save_settings();
        true
    }

    pub fn remove_search_engine(&mut self, name: &str) {
        self.settings
            .custom_search_engines
            .retain(|e| !e.name.eq_ignore_ascii_case(name));
        self.save_settings();
    }

    /// Builtin engines followed by custom ones.
    pub fn all_search_engines(&self) -> Vec<SearchEngine> {
        let mut v = crate::url_util::builtin_search_engines();
        v.extend(self.settings.custom_search_engines.iter().cloned());
        v
    }

    /// Convenience wrapper around `url_util::normalize_input_with` using stored custom engines.
    pub fn normalize_input(&self, raw: &str) -> String {
        crate::url_util::normalize_input_with(
            raw,
            &self.settings.search_engine,
            &self.settings.custom_search_engines,
        )
    }

    // ---- Clearing data ----

    /// Clears selected data. Cookies/cache live in the WebView, so the `cookies` flag is returned
    /// for the caller (core) to act on via the WebView data-clearing API.
    pub fn clear_browsing_data(&mut self, history: bool, downloads: bool, cookies: bool) -> bool {
        if history {
            self.clear_history();
        }
        if downloads {
            self.clear_downloads();
        }
        cookies
    }

    /// Applies the `clear_data_on_exit` preference; returns true if cookies should be cleared too.
    pub fn clear_on_exit(&mut self) -> bool {
        if self.settings.clear_data_on_exit {
            self.clear_browsing_data(true, true, true)
        } else {
            false
        }
    }

    pub fn export_bookmarks_html(&self) -> String {
        let mut html = String::from(
            "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n\
             <!-- This is an automatically generated file. -->\n\
             <META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n\
             <TITLE>Oxide Bookmarks</TITLE>\n\
             <H1>Oxide Bookmarks</H1>\n\
             <DL><p>\n",
        );
        for bm in self.bookmarks_in_folder("") {
            let url = escape_html(&bm.url);
            let title = escape_html(&bm.title);
            html.push_str(&format!("    <DT><A HREF=\"{url}\">{title}</A>\n"));
        }
        for folder in self.folder_names() {
            html.push_str(&format!("    <DT><H3>{}</H3>\n    <DL><p>\n", escape_html(&folder)));
            for bm in self.bookmarks_in_folder(&folder) {
                let url = escape_html(&bm.url);
                let title = escape_html(&bm.title);
                html.push_str(&format!("        <DT><A HREF=\"{url}\">{title}</A>\n"));
            }
            html.push_str("    </DL><p>\n");
        }
        html.push_str("</DL><p>\n");
        html
    }

    pub fn record_history(&mut self, url: &str, title: &str) {
        if is_internal_url(url) {
            return;
        }
        let now = now_unix();
        // Avoid duplicating consecutive identical visits
        if let Some(first) = self.history.first_mut() {
            if first.url == url {
                if !title.trim().is_empty() {
                    first.title = title.to_string();
                }
                first.visited_at = now;
                self.save_history();
                return;
            }
        }
        self.history.insert(
            0,
            HistoryEntry {
                url: url.to_string(),
                title: if title.trim().is_empty() {
                    url.to_string()
                } else {
                    title.to_string()
                },
                visited_at: now,
            },
        );
        if self.history.len() > MAX_HISTORY_ENTRIES {
            self.history.truncate(MAX_HISTORY_ENTRIES);
        }
        self.save_history();
    }

    pub fn update_history_title(&mut self, url: &str, title: &str) {
        if title.trim().is_empty() || is_internal_url(url) {
            return;
        }
        if let Some(entry) = self.history.iter_mut().find(|h| h.url == url) {
            entry.title = title.to_string();
            self.save_history();
        }
    }

    pub fn remove_history_entry(&mut self, url: &str, visited_at: u64) {
        self.history
            .retain(|h| !(h.url == url && h.visited_at == visited_at));
        self.save_history();
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
        self.save_history();
    }

    /// Searches bookmarks first, then history, returning up to `limit` deduplicated suggestions.
    pub fn suggest(&self, query: &str, limit: usize) -> Vec<Suggestion> {
        if limit == 0 {
            return Vec::new();
        }
        let q = query.trim().to_ascii_lowercase();
        let mut results = Vec::with_capacity(limit.min(16));
        let mut seen = HashSet::new();

        if let Some(calc_result) = crate::url_util::eval_quick_calc(query)
            .or_else(|| crate::url_util::eval_unit_convert(query))
        {
            results.push(Suggestion {
                url: calc_result.clone(),
                title: format!("= {calc_result}"),
                kind: "calc".to_string(),
            });
            if results.len() >= limit {
                return results;
            }
        }

        for bm in &self.bookmarks {
            if results.len() >= limit {
                return results;
            }
            if q.is_empty()
                || bm.url.to_ascii_lowercase().contains(&q)
                || bm.title.to_ascii_lowercase().contains(&q)
            {
                if seen.insert(bm.url.clone()) {
                    results.push(Suggestion {
                        url: bm.url.clone(),
                        title: bm.title.clone(),
                        kind: "bookmark".to_string(),
                    });
                }
            }
        }

        for item in &self.history {
            if results.len() >= limit {
                return results;
            }
            if q.is_empty()
                || item.url.to_ascii_lowercase().contains(&q)
                || item.title.to_ascii_lowercase().contains(&q)
            {
                if seen.insert(item.url.clone()) {
                    results.push(Suggestion {
                        url: item.url.clone(),
                        title: item.title.clone(),
                        kind: "history".to_string(),
                    });
                }
            }
        }

        results
    }

    pub fn record_download(&mut self, url: &str, filename: &str, path: &str) -> u64 {
        let next_id = self.downloads.iter().map(|d| d.id).max().unwrap_or(0) + 1;
        let entry = DownloadEntry {
            id: next_id,
            url: url.to_string(),
            filename: filename.to_string(),
            path: path.to_string(),
            state: "in_progress".to_string(),
            started_at: now_unix(),
        };
        self.downloads.insert(0, entry);
        if self.downloads.len() > MAX_DOWNLOAD_ENTRIES {
            self.downloads.truncate(MAX_DOWNLOAD_ENTRIES);
        }
        self.save_downloads();
        next_id
    }

    pub fn update_download_state(&mut self, id: u64, state: &str) {
        if let Some(entry) = self.downloads.iter_mut().find(|d| d.id == id) {
            entry.state = state.to_string();
            self.save_downloads();
        }
    }

    pub fn clear_downloads(&mut self) {
        self.downloads.clear();
        self.save_downloads();
    }

    pub fn is_whitelisted(&self, host: &str) -> bool {
        let norm = normalize_host(host);
        if norm.is_empty() {
            return false;
        }
        self.settings.adblock_whitelist.iter().any(|entry| {
            let e = normalize_host(entry);
            !e.is_empty()
                && (norm == e
                    || (norm.len() > e.len()
                        && norm.ends_with(&e)
                        && norm.as_bytes()[norm.len() - e.len() - 1] == b'.'))
        })
    }

    pub fn toggle_whitelist(&mut self, host: &str) -> bool {
        let norm = normalize_host(host);
        if norm.is_empty() {
            return false;
        }
        if let Some(pos) = self
            .settings
            .adblock_whitelist
            .iter()
            .position(|entry| normalize_host(entry) == norm)
        {
            self.settings.adblock_whitelist.remove(pos);
            self.save_settings();
            false
        } else {
            self.settings.adblock_whitelist.push(norm);
            self.save_settings();
            true
        }
    }

    pub fn save_bookmarks(&self) {
        write_json(self.dir.join("bookmarks.json"), &self.bookmarks);
    }

    pub fn save_history(&self) {
        write_json(self.dir.join("history.json"), &self.history);
    }

    pub fn save_downloads(&self) {
        write_json(self.dir.join("downloads.json"), &self.downloads);
    }

    pub fn save_settings(&self) {
        write_json(self.dir.join("settings.json"), &self.settings);
    }

    pub fn save_window_geometry(&mut self, width: u32, height: u32, maximized: bool) {
        if !maximized {
            self.settings.window_width = width.clamp(560, 3840);
            self.settings.window_height = height.clamp(400, 2160);
        }
        self.settings.window_maximized = maximized;
        self.save_settings();
    }

    pub fn load_session(&self) -> Option<SessionData> {
        read_json(self.dir.join("session.json"))
    }

    pub fn save_session(&self, session: &SessionData) {
        write_json(self.dir.join("session.json"), session);
    }

    /// Writes the vault and, only if that worked, makes it the in-memory state. Every
    /// record is re-encrypted, which moves legacy `ox1:` records to `ox2:`; locked records
    /// are written back untouched. On failure both memory and file stay as they were.
    fn commit_vault(
        &mut self,
        passwords: Vec<PasswordEntry>,
        locked: Vec<StoredPasswordEntry>,
    ) -> bool {
        let Some(mut stored) = passwords
            .iter()
            .map(|p| {
                Some(StoredPasswordEntry {
                    id: p.id,
                    host: p.host.clone(),
                    username: p.username.clone(),
                    secret: encode_secret(&p.password)?,
                    updated_at: p.updated_at,
                })
            })
            .collect::<Option<Vec<_>>>()
        else {
            return false;
        };
        stored.extend(locked.iter().cloned());
        let Ok(json) = serde_json::to_string_pretty(&stored) else {
            return false;
        };

        let path = self.dir.join("passwords.json");
        if self.vault_unreadable {
            // We could not read what is in there, so keep it instead of overwriting it.
            let aside = self.dir.join(format!("passwords.unreadable-{}.json", now_unix()));
            if fs::rename(&path, aside).is_err() {
                return false;
            }
            self.vault_unreadable = false;
        }
        let tmp = self.dir.join("passwords.json.tmp");
        if fs::write(&tmp, json).and_then(|_| fs::rename(&tmp, &path)).is_err() {
            let _ = fs::remove_file(&tmp);
            return false;
        }
        self.passwords = passwords;
        self.locked_passwords = locked;
        true
    }

    /// Returns the record id, or 0 if the input is incomplete or could not be saved.
    pub fn save_password(&mut self, host: &str, username: &str, password: &str) -> u64 {
        let norm_host = normalize_host(host);
        let user = username.trim().to_string();
        if norm_host.is_empty() || user.is_empty() || password.is_empty() {
            return 0;
        }
        let now = now_unix();
        let mut passwords = self.passwords.clone();
        let id = if let Some(existing) = passwords
            .iter_mut()
            .find(|p| p.host == norm_host && p.username.eq_ignore_ascii_case(&user))
        {
            existing.password = password.to_string();
            existing.updated_at = now;
            existing.id
        } else {
            let used = passwords.iter().map(|p| p.id);
            let locked = self.locked_passwords.iter().map(|p| p.id);
            let next_id = used.chain(locked).max().unwrap_or(0) + 1;
            passwords.insert(
                0,
                PasswordEntry {
                    id: next_id,
                    host: norm_host,
                    username: user,
                    password: password.to_string(),
                    updated_at: now,
                },
            );
            next_id
        };
        if self.commit_vault(passwords, self.locked_passwords.clone()) { id } else { 0 }
    }

    pub fn delete_password(&mut self, id: u64) {
        let mut passwords = self.passwords.clone();
        let mut locked = self.locked_passwords.clone();
        passwords.retain(|p| p.id != id);
        locked.retain(|p| p.id != id);
        if passwords.len() != self.passwords.len() || locked.len() != self.locked_passwords.len() {
            self.commit_vault(passwords, locked);
        }
    }

    pub fn passwords_for_host(&self, host: &str) -> Vec<PasswordEntry> {
        let norm = normalize_host(host);
        if norm.is_empty() {
            return Vec::new();
        }
        self.passwords
            .iter()
            .filter(|p| {
                p.host == norm
                    || (norm.len() > p.host.len()
                        && norm.ends_with(&p.host)
                        && norm.as_bytes()[norm.len() - p.host.len() - 1] == b'.')
            })
            .cloned()
            .collect()
    }
}

const SECRET_PREFIX: &str = "ox2:";
const LEGACY_SECRET_PREFIX: &str = "ox1:";

/// Encrypts with Windows DPAPI in the current user's scope. `None` if Windows refuses.
fn encode_secret(plain: &str) -> Option<String> {
    let blob = dpapi(plain.as_bytes(), true)?;
    let mut out = String::with_capacity(SECRET_PREFIX.len() + blob.len() * 2);
    out.push_str(SECRET_PREFIX);
    for b in blob {
        out.push_str(&format!("{b:02x}"));
    }
    Some(out)
}

/// Reads both the DPAPI format and the legacy one. Empty results count as failures:
/// the vault never stores empty passwords.
fn decode_secret(encoded: &str, legacy_key: &[u8]) -> Option<String> {
    let bytes = if let Some(hex) = encoded.strip_prefix(SECRET_PREFIX) {
        dpapi(&decode_hex(hex)?, false)?
    } else {
        let hex = encoded.strip_prefix(LEGACY_SECRET_PREFIX)?;
        decode_hex(hex)?
            .iter()
            .enumerate()
            .map(|(idx, b)| b ^ legacy_key[idx % legacy_key.len()] ^ (idx as u8).wrapping_mul(31))
            .collect()
    };
    String::from_utf8(bytes).ok().filter(|p| !p.is_empty())
}

fn decode_hex(hex: &str) -> Option<Vec<u8>> {
    let digits: Vec<u8> = hex
        .chars()
        .map(|c| c.to_digit(16).map(|d| d as u8))
        .collect::<Option<_>>()?;
    (digits.len() % 2 == 0).then(|| digits.chunks(2).map(|p| p[0] << 4 | p[1]).collect())
}

/// Key of the legacy `ox1:` format, derived only from the profile path. It protects
/// nothing; kept solely to read old records until they are rewritten as `ox2:`.
fn derive_legacy_vault_key(dir: &std::path::Path) -> Vec<u8> {
    let seed = format!("oxide-vault-v1:{}", dir.to_string_lossy());
    let mut state: u64 = 0xcbf29ce484222325;
    let mut out = Vec::with_capacity(32);
    for i in 0..32u64 {
        for b in seed.as_bytes() {
            state ^= *b as u64;
            state = state.wrapping_mul(0x100000001b3);
        }
        state ^= i.wrapping_mul(0x9e3779b97f4a7c15);
        out.push(((state >> 24) ^ state) as u8);
    }
    out
}

/// Runs `input` through CryptProtectData (`protect`) or CryptUnprotectData.
fn dpapi(input: &[u8], protect: bool) -> Option<Vec<u8>> {
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    use windows::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    };
    use windows::core::PCWSTR;

    let data_in = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(input.len()).ok()?,
        pbData: input.as_ptr() as *mut u8,
    };
    let mut data_out = CRYPT_INTEGER_BLOB::default();
    let flags = CRYPTPROTECT_UI_FORBIDDEN;
    // SAFETY: `data_in` borrows `input`, which outlives the calls and is only read.
    // On success `data_out` is a LocalAlloc buffer of `cbData` bytes that we must free.
    unsafe {
        if protect {
            CryptProtectData(&data_in, PCWSTR::null(), None, None, None, flags, &mut data_out)
        } else {
            CryptUnprotectData(&data_in, None, None, None, None, flags, &mut data_out)
        }
        .ok()?;
        if data_out.pbData.is_null() {
            return None;
        }
        let out = std::slice::from_raw_parts(data_out.pbData, data_out.cbData as usize).to_vec();
        let _ = LocalFree(Some(HLOCAL(data_out.pbData as _)));
        Some(out)
    }
}

fn read_json<T: for<'de> Deserialize<'de>>(path: PathBuf) -> Option<T> {
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn write_json<T: Serialize>(path: PathBuf, value: &T) {
    if let Ok(json) = serde_json::to_string_pretty(value) {
        let _ = fs::write(path, json);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_store_dir() -> PathBuf {
        let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "oxide_store_test_{}_{}",
            std::process::id(),
            id
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn test_settings_default_and_backward_compat_deserialization() {
        let old_json = r#"{
            "search_engine": "duckduckgo",
            "adblock_enabled": false,
            "auto_hibernate_minutes": 15,
            "restore_session": false,
            "show_bookmarks_bar": false
        }"#;
        let parsed: Settings = serde_json::from_str(old_json).expect("old JSON must deserialize");
        assert_eq!(parsed.search_engine, "duckduckgo");
        assert!(!parsed.adblock_enabled);
        assert_eq!(parsed.auto_hibernate_minutes, 15);
        assert!(!parsed.restore_session);
        assert!(!parsed.show_bookmarks_bar);
        assert_eq!(parsed.theme, "dark");
        assert!(parsed.adblock_whitelist.is_empty());
        assert_eq!(parsed.homepage, "oxide://home");
    }

    #[test]
    fn test_bookmarks_toggle_and_export_html() {
        let dir = temp_store_dir();
        let mut store = Store::load_from(dir.clone());
        assert!(!store.toggle_bookmark("oxide://home", "Home"));
        assert!(!store.toggle_bookmark("http://oxide.localhost/settings", "Settings"));

        assert!(store.toggle_bookmark("https://rust-lang.org", "Rust <Lang> & Co"));
        assert!(store.is_bookmarked("https://rust-lang.org"));

        let html = store.export_bookmarks_html();
        assert!(html.contains("NETSCAPE-Bookmark-file-1"));
        assert!(html.contains("HREF=\"https://rust-lang.org\""));
        assert!(html.contains("Rust &lt;Lang&gt; &amp; Co"));

        assert!(!store.toggle_bookmark("https://rust-lang.org", "Rust"));
        assert!(!store.is_bookmarked("https://rust-lang.org"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_history_remove_and_suggest_order() {
        let dir = temp_store_dir();
        let mut store = Store::load_from(dir.clone());
        store.bookmarks.clear();
        store.bookmarks.push(Bookmark {
            url: "https://github.com/rust-lang".into(),
            title: "Rust GitHub".into(),
        });

        store.record_history("https://github.com/rust-lang", "Rust GitHub");
        store.record_history("https://docs.rs/rust", "Rust Docs");
        store.record_history("https://example.com", "Example");

        let suggestions = store.suggest("rust", 5);
        assert_eq!(suggestions.len(), 2);
        assert_eq!(suggestions[0].kind, "bookmark");
        assert_eq!(suggestions[0].url, "https://github.com/rust-lang");
        assert_eq!(suggestions[1].kind, "history");
        assert_eq!(suggestions[1].url, "https://docs.rs/rust");

        let ts = store.history[0].visited_at;
        let url = store.history[0].url.clone();
        store.remove_history_entry(&url, ts);
        assert!(store.history.iter().all(|h| !(h.url == url && h.visited_at == ts)));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_downloads_lifecycle_and_persistence() {
        let dir = temp_store_dir();
        let mut store = Store::load_from(dir.clone());
        let id = store.record_download(
            "https://example.com/file.zip",
            "file.zip",
            "C:\\Downloads\\file.zip",
        );
        assert_eq!(id, 1);
        assert_eq!(store.downloads.len(), 1);
        assert_eq!(store.downloads[0].state, "in_progress");

        store.update_download_state(id, "completed");
        assert_eq!(store.downloads[0].state, "completed");

        let reloaded = Store::load_from(dir.clone());
        assert_eq!(reloaded.downloads.len(), 1);
        assert_eq!(reloaded.downloads[0].state, "completed");

        store.clear_downloads();
        assert!(store.downloads.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_whitelist_toggle_and_matching() {
        let dir = temp_store_dir();
        let mut store = Store::load_from(dir.clone());
        assert!(!store.is_whitelisted("example.com"));
        assert!(store.toggle_whitelist("www.Example.com"));
        assert!(store.is_whitelisted("example.com"));
        assert!(store.is_whitelisted("www.example.com"));
        assert!(store.is_whitelisted("sub.example.com"));
        assert!(!store.is_whitelisted("notexample.com"));

        assert!(!store.toggle_whitelist("example.com"));
        assert!(!store.is_whitelisted("example.com"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_site_zoom_permissions_filters_engines() {
        let dir = temp_store_dir();
        let mut store = Store::load_from(dir.clone());
        assert_eq!(store.site_zoom("example.com"), None);
        store.set_site_zoom("www.example.com", 1.5);
        assert_eq!(store.site_zoom("example.com"), Some(1.5));
        assert_eq!(Store::load_from(dir.clone()).site_zoom("example.com"), Some(1.5));
        store.set_site_zoom("example.com", 1.0);
        assert_eq!(store.site_zoom("example.com"), None);

        assert_eq!(store.get_permission("a.com", "camera"), "ask");
        assert!(store.set_permission("a.com", "camera", "allow"));
        assert_eq!(store.get_permission("a.com", "camera"), "allow");
        assert!(!store.set_permission("a.com", "bogus", "allow"));
        store.set_permission("a.com", "camera", "ask");
        assert_eq!(store.get_permission("a.com", "camera"), "ask");
        assert!(store.settings.site_permissions.is_empty());

        store.set_custom_filters("||ads.example.com^\n\n  ! c \n");
        assert_eq!(store.settings.custom_filters.len(), 2);

        assert!(store.add_search_engine("Mine", "m", "https://x.org/?q=%s"));
        assert!(!store.add_search_engine("Bad", "b", "ftp://x"));
        assert_eq!(store.normalize_input("m hi there"), "https://x.org/?q=hi+there");
        assert!(store.all_search_engines().len() > 4);
        store.remove_search_engine("mine");
        assert!(store.settings.custom_search_engines.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_clear_browsing_data() {
        let dir = temp_store_dir();
        let mut store = Store::load_from(dir.clone());
        store.record_history("https://a.com", "A");
        store.record_download("https://a.com/f", "f", "C:\\f");
        assert!(!store.clear_browsing_data(true, false, false));
        assert!(store.history.is_empty());
        assert_eq!(store.downloads.len(), 1);
        assert!(store.clear_browsing_data(false, true, true));
        assert!(store.downloads.is_empty());
        assert!(!store.clear_on_exit());
        store.settings.clear_data_on_exit = true;
        assert!(store.clear_on_exit());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_bookmark_folders_and_import_export_roundtrip() {
        let dir = temp_store_dir();
        let mut store = Store::load_from(dir.clone());
        store.bookmarks.clear();
        assert!(store.toggle_bookmark("https://a.com", "A"));
        assert!(store.toggle_bookmark("https://b.com", "B & B"));
        assert!(store.set_bookmark_folder("https://b.com", "Work"));
        assert!(!store.set_bookmark_folder("https://nope.com", "Work"));
        assert_eq!(store.folder_names(), vec!["Work".to_string()]);
        assert_eq!(store.bookmarks_in_folder("").len(), 1);
        assert_eq!(store.bookmarks_in_folder("Work").len(), 1);

        let html = store.export_bookmarks_html();
        assert!(html.contains("<H3>Work</H3>"));

        let dir2 = temp_store_dir();
        let mut other = Store::load_from(dir2.clone());
        other.bookmarks.clear();
        assert_eq!(other.import_bookmarks_html(&html), 2);
        assert_eq!(other.bookmark_folder("https://b.com"), "Work");
        assert_eq!(other.bookmark_folder("https://a.com"), "");
        assert_eq!(other.bookmarks.iter().find(|b| b.url == "https://b.com").unwrap().title, "B & B");
        assert_eq!(other.import_bookmarks_html(&html), 0);

        let json = r#"{"roots":{"bookmark_bar":{"type":"folder","name":"Bookmarks bar","children":[
            {"type":"url","name":"Rust","url":"https://rust-lang.org"},
            {"type":"folder","name":"Dev","children":[{"type":"url","name":"Docs","url":"https://docs.rs"}]}]}}}"#;
        assert_eq!(other.import_bookmarks_json(json), 2);
        assert_eq!(other.bookmark_folder("https://docs.rs"), "Dev");
        assert_eq!(other.bookmark_folder("https://rust-lang.org"), "");
        assert_eq!(
            other.import_bookmarks_json(r#"[{"url":"https://x.io","title":"X","folder":"F"}]"#),
            1
        );
        assert_eq!(other.bookmark_folder("https://x.io"), "F");
        assert_eq!(other.import_bookmarks_json("not json"), 0);

        other.remove_bookmark("https://x.io");
        assert_eq!(other.bookmark_folder("https://x.io"), "");
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_dir_all(&dir2);
    }

    #[test]
    fn test_user_agent_default_and_calc_suggestion() {
        let parsed: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(parsed.user_agent, "");

        let dir = temp_store_dir();
        let store = Store::load_from(dir.clone());
        let suggestions = store.suggest("2 + 2 * 5", 5);
        assert!(!suggestions.is_empty());
        assert_eq!(suggestions[0].kind, "calc");
        assert_eq!(suggestions[0].title, "= 12");
        assert_eq!(suggestions[0].url, "12");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_window_geometry_persistence_and_defaults() {
        let parsed: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(parsed.window_width, 1280);
        assert_eq!(parsed.window_height, 820);
        assert!(!parsed.window_maximized);
        assert_eq!(parsed.memory_profile, "balanced");
        assert_eq!(parsed.auto_suspend_seconds, 30);
        assert!(parsed.trim_on_minimize);

        let dir = temp_store_dir();
        {
            let mut st = Store::load_from(dir.clone());
            st.save_window_geometry(1600, 960, false);
            st.save_window_geometry(1920, 1080, true);
        }
        let reloaded = Store::load_from(dir.clone());
        // Maximized save preserves the last normal (non-maximized) dimensions
        assert_eq!(reloaded.settings.window_width, 1600);
        assert_eq!(reloaded.settings.window_height, 960);
        assert!(reloaded.settings.window_maximized);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_password_vault_encryption_and_lookup() {
        let dir = temp_store_dir();
        {
            let mut st = Store::load_from(dir.clone());
            let id = st.save_password("https://www.GitHub.com/login", "harun", "S3cret!Pass#99");
            assert!(id > 0);
            let raw_file = fs::read_to_string(dir.join("passwords.json")).unwrap();
            assert!(!raw_file.contains("S3cret!Pass#99"), "password must not be stored in plaintext");
            assert!(raw_file.contains("ox2:"));
            assert!(!raw_file.contains("ox1:"));
        }
        let mut reloaded = Store::load_from(dir.clone());
        let matches = reloaded.passwords_for_host("gist.github.com");
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].username, "harun");
        assert_eq!(matches[0].password, "S3cret!Pass#99");
        let id = matches[0].id;
        reloaded.delete_password(id);
        assert!(reloaded.passwords_for_host("github.com").is_empty());

        let unit = reloaded.suggest("100 km to mi", 5);
        assert!(!unit.is_empty());
        assert_eq!(unit[0].kind, "calc");
        assert_eq!(unit[0].title, "= 62.1371 mi");
        let _ = fs::remove_dir_all(&dir);
    }

    /// Writes a secret the way versions before `ox2:` did.
    fn encode_legacy(plain: &str, dir: &std::path::Path) -> String {
        let key = derive_legacy_vault_key(dir);
        let mut out = String::from("ox1:");
        for (idx, b) in plain.bytes().enumerate() {
            out.push_str(&format!("{:02x}", b ^ key[idx % 32] ^ (idx as u8).wrapping_mul(31)));
        }
        out
    }

    fn write_vault(dir: &std::path::Path, records: &[(u64, &str, &str)]) -> String {
        let stored: Vec<StoredPasswordEntry> = records
            .iter()
            .map(|(id, host, secret)| StoredPasswordEntry {
                id: *id,
                host: host.to_string(),
                username: "harun".into(),
                secret: secret.to_string(),
                updated_at: 1_700_000_000,
            })
            .collect();
        write_json(dir.join("passwords.json"), &stored);
        read_vault(dir)
    }

    fn read_vault(dir: &std::path::Path) -> String {
        fs::read_to_string(dir.join("passwords.json")).unwrap()
    }

    #[test]
    fn test_secret_encryption_roundtrip_and_tampering() {
        let plain = "Şifre \"çok\" gizli 🔑";
        let secret = encode_secret(plain).unwrap();
        assert!(secret.starts_with("ox2:"));
        assert_eq!(decode_secret(&secret, &[0; 32]).as_deref(), Some(plain));
        assert_ne!(encode_secret(plain).unwrap(), secret, "same password must not repeat on disk");

        let last = if secret.ends_with('0') { '1' } else { '0' };
        let tampered = format!("{}{last}", &secret[..secret.len() - 1]);
        assert_eq!(decode_secret(&tampered, &[0; 32]), None);
    }

    #[test]
    fn test_legacy_format_is_still_readable() {
        // Computed outside this code base, so a change to the legacy key would show up here.
        let key = derive_legacy_vault_key(std::path::Path::new(r"C:\oxide-test\profile"));
        assert_eq!(
            decode_secret("ox1:a985703ced82fa81fcf25ddec1", &key).as_deref(),
            Some("Eski-Şifre#1")
        );
    }

    #[test]
    fn test_legacy_records_migrate_on_first_save() {
        let dir = temp_store_dir();
        let (old_a, old_b) = (encode_legacy("Eski-Şifre#1", &dir), encode_legacy("ikinci&Parola", &dir));
        let before = write_vault(&dir, &[(1, "a.example", &old_a), (2, "b.example", &old_b)]);

        let mut store = Store::load_from(dir.clone());
        assert_eq!(store.passwords_for_host("a.example")[0].password, "Eski-Şifre#1");
        assert_eq!(read_vault(&dir), before, "loading must not touch the file");

        assert_eq!(store.save_password("c.example", "harun", "Yeni*Parola3"), 3);
        let raw = read_vault(&dir);
        assert!(!raw.contains("ox1:"));
        assert_eq!(raw.matches("ox2:").count(), 3);
        for plain in ["Eski-Şifre#1", "ikinci&Parola", "Yeni*Parola3"] {
            let hex: String = plain.bytes().map(|b| format!("{b:02x}")).collect();
            assert!(!raw.contains(plain) && !raw.contains(&hex), "plaintext on disk");
            assert!(!raw.contains(&encode_legacy(plain, &dir)[4..]), "legacy ciphertext on disk");
        }

        let reloaded = Store::load_from(dir.clone());
        assert!(reloaded.locked_passwords.is_empty());
        for (host, plain) in
            [("a.example", "Eski-Şifre#1"), ("b.example", "ikinci&Parola"), ("c.example", "Yeni*Parola3")]
        {
            assert_eq!(reloaded.passwords_for_host(host)[0].password, plain);
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_undecodable_records_survive_until_deleted() {
        let dir = temp_store_dir();
        let bad = ["ox2:00112233", "ox1:abc", "ox1:aé1", "ox1:", "ox9:ff", ""];
        let records: Vec<(u64, &str, &str)> =
            bad.iter().enumerate().map(|(i, s)| (i as u64 + 1, "bad.example", *s)).collect();
        write_vault(&dir, &records);

        let mut store = Store::load_from(dir.clone());
        assert!(store.passwords.is_empty(), "must not surface as empty passwords");
        assert_eq!(store.locked_passwords.len(), bad.len());

        // Same site and user as the locked records: a new record, not an overwrite.
        assert_eq!(store.save_password("bad.example", "harun", "Yeni*Parola3"), 7);
        store.delete_password(1);

        let reloaded = Store::load_from(dir.clone());
        let kept: Vec<&str> = reloaded.locked_passwords.iter().map(|p| p.secret.as_str()).collect();
        assert_eq!(kept, bad[1..]);
        assert_eq!(reloaded.passwords.len(), 1);
        assert_eq!(reloaded.passwords[0].password, "Yeni*Parola3");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_unparsable_vault_file_is_set_aside() {
        let dir = temp_store_dir();
        let broken = r#"[{"id": 1, "host": "a.example", "secr"#;
        fs::write(dir.join("passwords.json"), broken).unwrap();

        let mut store = Store::load_from(dir.clone());
        assert_eq!(read_vault(&dir), broken);
        assert!(store.save_password("c.example", "harun", "Yeni*Parola3") > 0);
        assert!(store.save_password("d.example", "harun", "Yeni*Parola4") > 0);

        let aside: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with("passwords.unreadable-"))
            .map(|e| fs::read_to_string(e.path()).unwrap())
            .collect();
        assert_eq!(aside, [broken]);
        assert_eq!(Store::load_from(dir.clone()).passwords.len(), 2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_failed_vault_write_changes_nothing() {
        let dir = temp_store_dir();
        let mut store = Store::load_from(dir.clone());
        let id = store.save_password("a.example", "harun", "Parola*1");
        let before = read_vault(&dir);

        // A directory in the temp file's place makes the write fail.
        fs::create_dir(dir.join("passwords.json.tmp")).unwrap();
        assert_eq!(store.save_password("a.example", "harun", "Parola*2"), 0);
        assert_eq!(store.save_password("b.example", "harun", "Parola*3"), 0);
        store.delete_password(id);

        assert_eq!(read_vault(&dir), before);
        assert_eq!(store.passwords.len(), 1);
        assert_eq!(store.passwords[0].password, "Parola*1");
        let _ = fs::remove_dir_all(&dir);
    }
}
