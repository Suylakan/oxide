use std::time::{SystemTime, UNIX_EPOCH};

use crate::storage::{
    Bookmark, DownloadEntry, HistoryEntry, PasswordEntry, Settings, StoredPasswordEntry,
};
use crate::vpn::VpnStatusDto;

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn normalize_theme(theme: &str) -> &'static str {
    match theme.trim().to_ascii_lowercase().as_str() {
        "light" => "light",
        "midnight" => "midnight",
        "gx-crimson" => "gx-crimson",
        "gx-violet" => "gx-violet",
        "gx-cyber" => "gx-cyber",
        "gx-subzero" => "gx-subzero",
        _ => "dark",
    }
}

fn format_relative_time(unix_secs: u64) -> String {
    if unix_secs == 0 {
        return String::new();
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let diff = now.saturating_sub(unix_secs);
    if diff < 60 {
        "Az önce".to_string()
    } else if diff < 3600 {
        format!("{} dk önce", diff / 60)
    } else if diff < 86_400 {
        format!("{} saat önce", diff / 3600)
    } else if diff < 172_800 {
        "Dün".to_string()
    } else {
        format!("{} gün önce", diff / 86_400)
    }
}

fn short_host(url: &str) -> String {
    let stripped = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url);
    let host = stripped.split('/').next().unwrap_or(stripped);
    host.strip_prefix("www.").unwrap_or(host).to_string()
}

fn badge_initial(title: &str, url: &str) -> String {
    let src = if title.trim().is_empty() {
        short_host(url)
    } else {
        title.trim().to_string()
    };
    src.chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "O".to_string())
}

const THEME_VARS_CSS: &str = r##"
  :root, [data-theme="dark"] {
    --bg: #14161c;
    --bg-grad-top: #232734;
    --surface: #1b1e26;
    --surface-2: #222632;
    --border: #282c36;
    --border-hover: #3c4254;
    --text: #e6e8ee;
    --text-muted: #8c93a4;
    --text-subtle: #6e7587;
    --accent: #f97316;
    --accent-hover: #ea580c;
    --accent-soft: rgba(249, 115, 22, 0.12);
    --danger: #dc2626;
    --danger-hover: #b91c1c;
    --success: #22c55e;
    --warning: #eab308;
    --shadow: rgba(0, 0, 0, 0.35);
    --kbd-bg: #232734;
    --kbd-border: #353b4b;
  }
  [data-theme="light"] {
    --bg: #f4f6f9;
    --bg-grad-top: #ffffff;
    --surface: #ffffff;
    --surface-2: #eef1f6;
    --border: #dde2eb;
    --border-hover: #b8c2d4;
    --text: #181c25;
    --text-muted: #5a6375;
    --text-subtle: #7e8799;
    --accent: #ea580c;
    --accent-hover: #c2410c;
    --accent-soft: rgba(234, 88, 12, 0.1);
    --danger: #dc2626;
    --danger-hover: #b91c1c;
    --success: #16a34a;
    --warning: #ca8a04;
    --shadow: rgba(15, 23, 42, 0.08);
    --kbd-bg: #eef1f6;
    --kbd-border: #cfd6e3;
  }
  [data-theme="midnight"] {
    --bg: #0b1020;
    --bg-grad-top: #15213d;
    --surface: #11182c;
    --surface-2: #18233f;
    --border: #1e2d4f;
    --border-hover: #30477a;
    --text: #e8eefc;
    --text-muted: #8ea1c7;
    --text-subtle: #64779e;
    --accent: #38bdf8;
    --accent-hover: #0ea5e9;
    --accent-soft: rgba(56, 189, 248, 0.14);
    --danger: #ef4444;
    --danger-hover: #dc2626;
    --success: #34d399;
    --warning: #fbbf24;
    --shadow: rgba(0, 0, 0, 0.5);
    --kbd-bg: #16203a;
    --kbd-border: #283a63;
  }
  [data-theme="gx-crimson"] {
    --bg: #0c0a12;
    --bg-grad-top: #1d1020;
    --surface: #14111c;
    --surface-2: #1d1728;
    --border: #3a1829;
    --border-hover: #fa1e4e;
    --text: #f3eff7;
    --text-muted: #a192b2;
    --text-subtle: #76678a;
    --accent: #fa1e4e;
    --accent-hover: #ff3360;
    --accent-soft: rgba(250, 30, 78, 0.16);
    --danger: #ef4444;
    --danger-hover: #dc2626;
    --success: #22c55e;
    --warning: #fbbf24;
    --shadow: rgba(250, 30, 78, 0.18);
    --kbd-bg: #1c1526;
    --kbd-border: #4a1c33;
  }
  [data-theme="gx-violet"] {
    --bg: #0c0916;
    --bg-grad-top: #1b1233;
    --surface: #141024;
    --surface-2: #1d1733;
    --border: #35235e;
    --border-hover: #a855f7;
    --text: #f1ecff;
    --text-muted: #9e8ec4;
    --text-subtle: #706099;
    --accent: #a855f7;
    --accent-hover: #c084fc;
    --accent-soft: rgba(168, 85, 247, 0.16);
    --danger: #ef4444;
    --danger-hover: #dc2626;
    --success: #22c55e;
    --warning: #fbbf24;
    --shadow: rgba(168, 85, 247, 0.2);
    --kbd-bg: #1a132e;
    --kbd-border: #462d7a;
  }
  [data-theme="gx-cyber"] {
    --bg: #080f0c;
    --bg-grad-top: #10241b;
    --surface: #0f1914;
    --surface-2: #16261e;
    --border: #1b422d;
    --border-hover: #22c55e;
    --text: #e9f7ef;
    --text-muted: #7fa890;
    --text-subtle: #557a65;
    --accent: #22c55e;
    --accent-hover: #4ade80;
    --accent-soft: rgba(34, 197, 94, 0.16);
    --danger: #ef4444;
    --danger-hover: #dc2626;
    --success: #22c55e;
    --warning: #facc15;
    --shadow: rgba(34, 197, 94, 0.18);
    --kbd-bg: #12211a;
    --kbd-border: #225439;
  }
  [data-theme="gx-subzero"] {
    --bg: #071017;
    --bg-grad-top: #0f2433;
    --surface: #0d1a24;
    --surface-2: #132533;
    --border: #194059;
    --border-hover: #06b6d4;
    --text: #eaf6fc;
    --text-muted: #7fa6bd;
    --text-subtle: #53788f;
    --accent: #06b6d4;
    --accent-hover: #22d3ee;
    --accent-soft: rgba(6, 182, 212, 0.16);
    --danger: #ef4444;
    --danger-hover: #dc2626;
    --success: #22c55e;
    --warning: #fbbf24;
    --shadow: rgba(6, 182, 212, 0.18);
    --kbd-bg: #10202e;
    --kbd-border: #1e4d6b;
  }
"##;

const BASE_CSS: &str = r##"
  * { box-sizing: border-box; margin: 0; padding: 0; }
  body {
    min-height: 100vh;
    background: var(--bg);
    color: var(--text);
    font-family: "Segoe UI", system-ui, -apple-system, sans-serif;
    padding: 32px 24px 48px;
    line-height: 1.45;
  }
  .container { max-width: 860px; margin: 0 auto; }
  .header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    margin-bottom: 24px;
    padding-bottom: 16px;
    border-bottom: 1px solid var(--border);
  }
  h1 { font-size: 24px; font-weight: 700; letter-spacing: -0.3px; }
  h1 span { color: var(--accent); }
  .nav-links {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .nav-links a {
    color: var(--text-muted);
    text-decoration: none;
    font-size: 13px;
    font-weight: 500;
    padding: 6px 12px;
    border-radius: 8px;
    background: var(--surface);
    border: 1px solid var(--border);
    transition: border-color 0.12s ease, color 0.12s ease, background 0.12s ease;
  }
  .nav-links a:hover { color: var(--text); border-color: var(--accent); }
  .nav-links a.active {
    color: var(--accent);
    border-color: var(--accent);
    background: var(--accent-soft);
  }
  .toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    margin-bottom: 18px;
  }
  .toolbar .filter { margin-bottom: 0; flex: 1; min-width: 220px; }
  .actions { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .btn {
    background: var(--accent);
    color: #fff;
    border: none;
    border-radius: 8px;
    padding: 8px 14px;
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
    transition: background 0.12s ease, transform 0.08s ease;
  }
  .btn:hover { background: var(--accent-hover); }
  .btn:active { transform: translateY(1px); }
  .btn-danger { background: var(--danger); }
  .btn-danger:hover { background: var(--danger-hover); }
  .btn-secondary {
    background: var(--surface-2);
    color: var(--text);
    border: 1px solid var(--border);
    border-radius: 8px;
    padding: 8px 14px;
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    transition: border-color 0.12s ease, color 0.12s ease;
  }
  .btn-secondary:hover { border-color: var(--accent); color: var(--accent); }
  .btn-ghost {
    background: transparent;
    color: var(--text-muted);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 5px 10px;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    flex-shrink: 0;
    transition: border-color 0.12s ease, color 0.12s ease;
  }
  .btn-ghost:hover { color: var(--text); border-color: var(--accent); }
  .btn-ghost.danger:hover { color: var(--danger); border-color: var(--danger); }
  .filter {
    width: 100%;
    padding: 10px 14px;
    margin-bottom: 18px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 10px;
    color: var(--text);
    font-size: 14px;
    outline: none;
    transition: border-color 0.12s ease;
  }
  .filter:focus { border-color: var(--accent); }
  .list { display: flex; flex-direction: column; gap: 8px; }
  .item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 12px 14px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 10px;
    transition: border-color 0.12s ease;
  }
  .item:hover { border-color: var(--border-hover); }
  .item-main { flex: 1; min-width: 0; text-decoration: none; color: inherit; }
  .item-title {
    font-size: 14px;
    font-weight: 600;
    color: var(--text);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .item-url {
    font-size: 12px;
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    margin-top: 2px;
  }
  .item-meta {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-shrink: 0;
  }
  .time-label {
    font-size: 12px;
    color: var(--text-subtle);
    white-space: nowrap;
  }
  .badge {
    font-size: 11px;
    font-weight: 600;
    padding: 3px 8px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: var(--surface-2);
    color: var(--text-muted);
    white-space: nowrap;
  }
  .badge-ok { color: var(--success); border-color: var(--success); }
  .badge-warn { color: var(--warning); border-color: var(--warning); }
  .badge-err { color: var(--danger); border-color: var(--danger); }
  .empty {
    color: var(--text-muted);
    text-align: center;
    padding: 48px 16px;
    font-size: 14px;
    background: var(--surface);
    border: 1px dashed var(--border);
    border-radius: 12px;
  }
  .toast {
    color: var(--success);
    font-size: 13px;
    font-weight: 500;
    opacity: 0;
    transition: opacity 0.2s ease;
  }
  .toast.show { opacity: 1; }
  kbd {
    display: inline-block;
    background: var(--kbd-bg);
    border: 1px solid var(--kbd-border);
    border-radius: 5px;
    padding: 2px 6px;
    color: var(--text);
    font-family: ui-monospace, "Cascadia Code", Consolas, monospace;
    font-size: 11px;
    font-weight: 600;
  }
"##;

const INTERNAL_NAV_JS: &str = r##"
  function sendIpc(payload) {
    if (window.ipc) {
      window.ipc.postMessage(JSON.stringify(payload));
      return true;
    }
    return false;
  }
  function goInternal(oxideUrl) {
    if (!sendIpc({ type: "navigate", url: oxideUrl })) {
      const page = oxideUrl.replace(/^oxide:\/\//, "") || "home";
      window.location.href = "http://oxide.localhost/" + page;
    }
  }
  document.addEventListener("click", (e) => {
    const a = e.target.closest("a[data-oxide]");
    if (!a) return;
    e.preventDefault();
    goInternal(a.getAttribute("data-oxide"));
  });
  document.querySelectorAll("[data-ts]").forEach((el) => {
    const ts = parseInt(el.getAttribute("data-ts") || "0", 10);
    if (ts > 0) {
      el.setAttribute("title", new Date(ts * 1000).toLocaleString("tr-TR"));
    }
  });
"##;

fn internal_link(page: &str, label: &str, active: bool) -> String {
    let cls = if active { r#" class="active""# } else { "" };
    format!(
        r#"<a href="http://oxide.localhost/{page}" data-oxide="oxide://{page}"{cls}>{label}</a>"#
    )
}

fn render_header(title: &str, active_page: &str) -> String {
    let links = [
        ("home", "Ana Sayfa"),
        ("core", "Oxide Core"),
        ("discover", "Keşfet"),
        ("bookmarks", "Yer İmleri"),
        ("history", "Geçmiş"),
        ("downloads", "İndirmeler"),
        ("performance", "Performans"),
        ("settings", "Ayarlar"),
    ]
    .iter()
    .map(|(page, label)| internal_link(page, label, *page == active_page))
    .collect::<Vec<_>>()
    .join("\n        ");

    format!(
        r#"<div class="header">
      <h1><span>Oxide</span> {title}</h1>
      <div class="nav-links">
        {links}
      </div>
    </div>"#
    )
}

pub fn render_home(bookmarks: &[Bookmark], search_engine: &str, theme: &str) -> String {
    let theme_attr = normalize_theme(theme);
    let placeholder = match search_engine {
        "duckduckgo" => "DuckDuckGo'da ara veya URL yaz...",
        "bing" => "Bing'de ara veya URL yaz...",
        "brave" => "Brave Search'te ara veya URL yaz...",
        _ => "Google'da ara veya URL yaz...",
    };

    let mut cards = String::new();
    for bm in bookmarks.iter().take(12) {
        let url = escape_html(&bm.url);
        let title = escape_html(&bm.title);
        let host = escape_html(&short_host(&bm.url));
        let initial = escape_html(&badge_initial(&bm.title, &bm.url));
        cards.push_str(&format!(
            r#"<a class="card" href="{url}" title="{title} — {url}">
              <div class="card-icon">{initial}</div>
              <div class="card-title">{title}</div>
              <div class="card-host">{host}</div>
            </a>"#
        ));
    }

    let bookmarks_section = if cards.is_empty() {
        String::new()
    } else {
        format!(r#"<div class="shortcuts">{cards}</div>"#)
    };

    format!(
        r##"<!DOCTYPE html>
<html lang="tr" data-theme="{theme_attr}">
<head>
<meta charset="utf-8" />
<title>Yeni Sekme — Oxide</title>
<style>
  {THEME_VARS_CSS}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    min-height: 100vh;
    background: radial-gradient(circle at top, var(--bg-grad-top) 0%, var(--bg) 65%);
    color: var(--text);
    font-family: "Segoe UI", system-ui, -apple-system, sans-serif;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 32px 24px;
  }}
  .brand {{ font-size: 48px; font-weight: 800; letter-spacing: -1.5px; margin-bottom: 6px; }}
  .brand span {{ color: var(--accent); }}
  .subtitle {{ color: var(--text-muted); font-size: 14px; margin-bottom: 28px; text-align: center; }}
  .search-box {{
    width: 100%; max-width: 600px;
    display: flex;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 28px;
    padding: 6px 8px 6px 20px;
    margin-bottom: 30px;
    box-shadow: 0 12px 32px var(--shadow);
    transition: border-color 0.15s ease;
  }}
  .search-box:focus-within {{ border-color: var(--accent); }}
  .search-box input {{
    flex: 1; background: transparent; border: none; outline: none;
    color: var(--text); font-size: 15px;
  }}
  .search-box button {{
    background: var(--accent); color: #fff; border: none; border-radius: 22px;
    padding: 10px 24px; font-weight: 600; font-size: 14px; cursor: pointer;
    transition: background 0.12s ease;
  }}
  .search-box button:hover {{ background: var(--accent-hover); }}
  .shortcuts {{
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(128px, 1fr));
    gap: 12px; width: 100%; max-width: 640px;
  }}
  .card {{
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 14px;
    padding: 14px 12px;
    text-align: center;
    text-decoration: none;
    color: var(--text);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    transition: transform 0.12s ease, border-color 0.12s ease, background 0.12s ease;
  }}
  .card:hover {{
    transform: translateY(-2px);
    border-color: var(--accent);
    background: var(--accent-soft);
  }}
  .card-icon {{
    width: 34px; height: 34px;
    border-radius: 10px;
    background: var(--accent-soft);
    color: var(--accent);
    display: flex; align-items: center; justify-content: center;
    font-weight: 700; font-size: 15px;
  }}
  .card-title {{
    font-size: 13px; font-weight: 600; width: 100%;
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  }}
  .card-host {{
    font-size: 11px; color: var(--text-subtle); width: 100%;
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  }}
  .quick-nav {{
    margin-top: 28px; display: flex; flex-wrap: wrap; justify-content: center; gap: 10px; font-size: 13px;
  }}
  .quick-nav a {{
    color: var(--text-muted); text-decoration: none; padding: 7px 14px;
    border-radius: 10px; background: var(--surface); border: 1px solid var(--border);
    font-weight: 500;
    transition: border-color 0.12s ease, color 0.12s ease;
  }}
  .quick-nav a:hover {{ color: var(--text); border-color: var(--accent); }}
  .tips {{
    margin-top: 26px; color: var(--text-subtle); font-size: 12px;
    text-align: center; line-height: 2; max-width: 660px;
  }}
  kbd {{
    display: inline-block;
    background: var(--kbd-bg); border: 1px solid var(--kbd-border); border-radius: 5px;
    padding: 1px 6px; color: var(--text);
    font-family: ui-monospace, "Cascadia Code", Consolas, monospace;
    font-size: 11px; font-weight: 600;
  }}
</style>
</head>
<body>
  <div class="brand"><span>Ox</span>ide</div>
  <div class="subtitle">Hızlı, hafif ve günlük kullanıma uygun Rust tarayıcı</div>

  <form class="search-box" id="home-search">
    <input id="q" type="text" placeholder="{placeholder}" autofocus />
    <button type="submit">Git</button>
  </form>

  {bookmarks_section}

  <div class="quick-nav">
    <a href="http://oxide.localhost/bookmarks" data-oxide="oxide://bookmarks">★ Yer İmleri</a>
    <a href="http://oxide.localhost/history" data-oxide="oxide://history">🕒 Geçmiş</a>
    <a href="http://oxide.localhost/downloads" data-oxide="oxide://downloads">⬇ İndirmeler</a>
    <a href="http://oxide.localhost/performance" data-oxide="oxide://performance">⚡ Performans</a>
    <a href="http://oxide.localhost/shortcuts" data-oxide="oxide://shortcuts">⌨ Kısayollar</a>
    <a href="http://oxide.localhost/settings" data-oxide="oxide://settings">⚙ Ayarlar</a>
  </div>

  <div class="tips">
    <kbd>Ctrl+T</kbd> Yeni Sekme &nbsp;·&nbsp;
    <kbd>Ctrl+Shift+T</kbd> Kapatılanı Aç &nbsp;·&nbsp;
    <kbd>Ctrl+Shift+N</kbd> Gizli Pencere &nbsp;·&nbsp;
    <kbd>Ctrl+D</kbd> Yer İmi &nbsp;·&nbsp;
    <kbd>Ctrl+F</kbd> Sayfada Bul &nbsp;·&nbsp;
    <kbd>Ctrl+H</kbd> Geçmiş &nbsp;·&nbsp;
    <kbd>Ctrl+J</kbd> İndirmeler
  </div>

<script>
  {INTERNAL_NAV_JS}
  document.getElementById("home-search").addEventListener("submit", (e) => {{
    e.preventDefault();
    const val = document.getElementById("q").value.trim();
    if (!val) return;
    sendIpc({{ type: "navigate", url: val }});
  }});
</script>
</body>
</html>"##
    )
}

pub fn render_history(history: &[HistoryEntry], theme: &str) -> String {
    let theme_attr = normalize_theme(theme);
    let header = render_header("Geçmiş", "history");

    let mut rows = String::new();
    if history.is_empty() {
        rows.push_str(r#"<div class="empty">Henüz tarama geçmişi yok.</div>"#);
    } else {
        for entry in history {
            let url = escape_html(&entry.url);
            let title = escape_html(&entry.title);
            let rel = escape_html(&format_relative_time(entry.visited_at));
            let ts = entry.visited_at;
            rows.push_str(&format!(
                r#"<div class="item" data-search="{title} {url}">
                    <a class="item-main" href="{url}">
                      <div class="item-title">{title}</div>
                      <div class="item-url">{url}</div>
                    </a>
                    <div class="item-meta">
                      <span class="time-label" data-ts="{ts}">{rel}</span>
                      <button class="btn-ghost danger btn-del-history" data-url="{url}" data-visited-at="{ts}">Sil</button>
                    </div>
                   </div>"#
            ));
        }
    }

    format!(
        r##"<!DOCTYPE html>
<html lang="tr" data-theme="{theme_attr}">
<head>
<meta charset="utf-8" />
<title>Geçmiş — Oxide</title>
<style>
  {THEME_VARS_CSS}
  {BASE_CSS}
</style>
</head>
<body>
  <div class="container">
    {header}
    <div class="toolbar">
      <input class="filter" id="filter" type="text" placeholder="Geçmişte başlık veya URL ara..." autofocus />
      <div class="actions">
        <button class="btn btn-danger" id="btn-clear">Geçmişi Temizle</button>
      </div>
    </div>
    <div class="list" id="list">{rows}</div>
  </div>
<script>
  {INTERNAL_NAV_JS}
  document.getElementById("filter").addEventListener("input", (e) => {{
    const q = e.target.value.toLowerCase();
    document.querySelectorAll(".item").forEach((el) => {{
      const txt = (el.getAttribute("data-search") || "").toLowerCase();
      el.style.display = txt.includes(q) ? "flex" : "none";
    }});
  }});
  document.getElementById("list").addEventListener("click", (e) => {{
    const btn = e.target.closest(".btn-del-history");
    if (!btn) return;
    const url = btn.getAttribute("data-url") || "";
    const visitedAt = parseInt(btn.getAttribute("data-visited-at") || "0", 10);
    sendIpc({{ type: "delete_history_item", url, visited_at: visitedAt }});
    const item = btn.closest(".item");
    if (item) item.remove();
    const list = document.getElementById("list");
    if (!list.querySelector(".item")) {{
      list.innerHTML = '<div class="empty">Tarama geçmişi boş.</div>';
    }}
  }});
  document.getElementById("btn-clear").onclick = () => {{
    if (sendIpc({{ type: "clear_history" }})) {{
      document.getElementById("list").innerHTML = '<div class="empty">Geçmiş temizlendi.</div>';
    }}
  }};
</script>
</body>
</html>"##
    )
}

#[allow(dead_code)]
pub fn render_bookmarks(bookmarks: &[Bookmark], theme: &str) -> String {
    render_bookmarks_with_folders(bookmarks, &std::collections::BTreeMap::new(), theme)
}

/// `folders` maps bookmark url -> folder name ("" = root), as stored in `Store::bookmark_folders`.
pub fn render_bookmarks_with_folders(
    bookmarks: &[Bookmark],
    folders: &std::collections::BTreeMap<String, String>,
    theme: &str,
) -> String {
    let theme_attr = normalize_theme(theme);
    let header = render_header("Yer İmleri", "bookmarks");

    let mut rows = String::new();
    if bookmarks.is_empty() {
        rows.push_str(
            r#"<div class="empty">Kayıtlı yer imi yok. Adres çubuğundaki ★ simgesine tıklayarak ekleyebilirsin.</div>"#,
        );
    } else {
        for bm in bookmarks {
            let url = escape_html(&bm.url);
            let title = escape_html(&bm.title);
            let folder_raw = folders.get(&bm.url).map(|s| s.as_str()).unwrap_or("");
            let folder = escape_html(folder_raw);
            let folder_badge = if folder_raw.is_empty() {
                String::new()
            } else {
                format!(r#"<span class="badge">📁 {folder}</span>"#)
            };
            rows.push_str(&format!(
                r#"<div class="item" data-search="{title} {url} {folder}" data-folder="{folder}">
                    <a class="item-main" href="{url}">
                      <div class="item-title">{title}</div>
                      <div class="item-url">{url}</div>
                    </a>
                    <div class="item-meta">
                      {folder_badge}
                      <button class="btn-ghost btn-folder" data-url="{url}" data-title="{title}" data-folder="{folder}">Klasör</button>
                      <a class="btn-ghost" href="{url}" style="text-decoration:none;">Aç</a>
                      <button class="btn-ghost danger btn-del-bm" data-url="{url}">Sil</button>
                    </div>
                   </div>"#
            ));
        }
    }

    format!(
        r##"<!DOCTYPE html>
<html lang="tr" data-theme="{theme_attr}">
<head>
<meta charset="utf-8" />
<title>Yer İmleri — Oxide</title>
<style>
  {THEME_VARS_CSS}
  {BASE_CSS}
</style>
</head>
<body>
  <div class="container">
    {header}
    <div class="toolbar">
      <input class="filter" id="filter" type="text" placeholder="Yer imlerinde ara..." autofocus />
      <div class="actions">
        <span class="toast" id="export-toast">✓ Yer imleri dışa aktarıldı</span>
        <button class="btn-secondary" id="btn-import">İçe Aktar (HTML/JSON)</button>
        <input type="file" id="import-file" accept=".html,.htm,.json" style="display:none" />
        <button class="btn-secondary" id="btn-export">HTML Olarak Dışa Aktar</button>
      </div>
    </div>
    <div class="list" id="list">{rows}</div>
  </div>
<script>
  {INTERNAL_NAV_JS}
  document.getElementById("filter").addEventListener("input", (e) => {{
    const q = e.target.value.toLowerCase();
    document.querySelectorAll(".item").forEach((el) => {{
      const txt = (el.getAttribute("data-search") || "").toLowerCase();
      el.style.display = txt.includes(q) ? "flex" : "none";
    }});
  }});
  document.getElementById("list").addEventListener("click", (e) => {{
    const btn = e.target.closest(".btn-del-bm");
    if (!btn) return;
    const url = btn.getAttribute("data-url") || "";
    sendIpc({{ type: "remove_bookmark", url }});
    const item = btn.closest(".item");
    if (item) item.remove();
    const list = document.getElementById("list");
    if (!list.querySelector(".item")) {{
      list.innerHTML = '<div class="empty">Kayıtlı yer imi kalmadı.</div>';
    }}
  }});
  document.getElementById("list").addEventListener("click", (e) => {{
    const btn = e.target.closest(".btn-folder");
    if (!btn) return;
    const cur = btn.getAttribute("data-folder") || "";
    const folder = window.prompt("Klasör adı (boş = ana dizin):", cur);
    if (folder === null) return;
    sendIpc({{ type: "edit_bookmark", url: btn.getAttribute("data-url") || "", title: btn.getAttribute("data-title") || "", folder: folder.trim() }});
    const item = btn.closest(".item");
    btn.setAttribute("data-folder", folder.trim());
    if (item) item.setAttribute("data-folder", folder.trim());
  }});
  document.getElementById("btn-import").onclick = () => document.getElementById("import-file").click();
  document.getElementById("import-file").addEventListener("change", (e) => {{
    const f = e.target.files && e.target.files[0];
    if (!f) return;
    const reader = new FileReader();
    reader.onload = () => {{
      const format = /\.json$/i.test(f.name) ? "json" : "html";
      if (sendIpc({{ type: "import_bookmarks", format, content: String(reader.result || "") }})) {{
        const toast = document.getElementById("export-toast");
        toast.textContent = "✓ İçe aktarıldı — sayfayı yenile";
        toast.classList.add("show");
        setTimeout(() => toast.classList.remove("show"), 3500);
      }}
    }};
    reader.readAsText(f);
  }});
  document.getElementById("btn-export").onclick = () => {{
    if (sendIpc({{ type: "export_bookmarks" }})) {{
      const toast = document.getElementById("export-toast");
      toast.classList.add("show");
      setTimeout(() => toast.classList.remove("show"), 2500);
    }}
  }};
</script>
</body>
</html>"##
    )
}

#[allow(dead_code)]
pub fn render_settings(s: &Settings) -> String {
    render_settings_full(s, &[], "default")
}

pub fn render_settings_full(s: &Settings, profiles: &[String], active_profile: &str) -> String {
    let theme_attr = normalize_theme(&s.theme);
    let header = render_header("Ayarlar", "settings");

    let sel_google = if s.search_engine == "google" { "selected" } else { "" };
    let sel_ddg = if s.search_engine == "duckduckgo" { "selected" } else { "" };
    let sel_brave = if s.search_engine == "brave" { "selected" } else { "" };
    let sel_bing = if s.search_engine == "bing" { "selected" } else { "" };

    let th_dark = if theme_attr == "dark" { "selected" } else { "" };
    let th_light = if theme_attr == "light" { "selected" } else { "" };
    let th_midnight = if theme_attr == "midnight" { "selected" } else { "" };
    let th_gxc = if theme_attr == "gx-crimson" { "selected" } else { "" };
    let th_gxv = if theme_attr == "gx-violet" { "selected" } else { "" };
    let th_gxg = if theme_attr == "gx-cyber" { "selected" } else { "" };
    let th_gxs = if theme_attr == "gx-subzero" { "selected" } else { "" };

    let hib_0 = if s.auto_hibernate_minutes == 0 { "selected" } else { "" };
    let hib_5 = if s.auto_hibernate_minutes == 5 { "selected" } else { "" };
    let hib_10 = if s.auto_hibernate_minutes == 10 { "selected" } else { "" };
    let hib_30 = if s.auto_hibernate_minutes == 30 { "selected" } else { "" };

    let chk_adblock = if s.adblock_enabled { "checked" } else { "" };
    let chk_restore = if s.restore_session { "checked" } else { "" };
    let chk_bmbar = if s.show_bookmarks_bar { "checked" } else { "" };

    let homepage = escape_html(if s.homepage.trim().is_empty() {
        "oxide://home"
    } else {
        &s.homepage
    });

    let whitelist_section = if s.adblock_whitelist.is_empty() {
        String::new()
    } else {
        let mut items = String::new();
        for host in &s.adblock_whitelist {
            let h = escape_html(host);
            items.push_str(&format!(
                r#"<div class="chip" data-host="{h}">
                     <span>{h}</span>
                     <button class="chip-rm" data-host="{h}" title="Kaldır">×</button>
                   </div>"#
            ));
        }
        format!(
            r#"<div class="row row-col">
              <div>
                <div class="label-title">Kalkan İstisnaları (Beyaz Liste)</div>
                <div class="label-desc">Bu sitelerde reklam ve izleyici kalkanı duraklatılır</div>
              </div>
              <div class="chips" id="whitelist-chips">{items}</div>
            </div>"#
        )
    };

    let chk_clear_exit = if s.clear_data_on_exit { "checked" } else { "" };
    let filters_text = escape_html(&s.custom_filters.join("\n"));
    let user_agent = escape_html(&s.user_agent);

    let mut profile_items = String::new();
    let mut prof_list: Vec<String> = if profiles.is_empty() {
        vec![active_profile.to_string()]
    } else {
        profiles.to_vec()
    };
    if !prof_list.iter().any(|p| p == active_profile) && !active_profile.is_empty() {
        prof_list.insert(0, active_profile.to_string());
    }
    for prof in &prof_list {
        let p = escape_html(prof);
        let is_active = prof == active_profile;
        let badge = if is_active {
            r#"<span class="badge badge-ok">Aktif</span>"#
        } else {
            ""
        };
        let open_btn = if is_active {
            String::new()
        } else {
            format!(
                r#"<button class="btn-ghost btn-launch-prof" data-name="{p}">Pencerede Aç</button>"#
            )
        };
        profile_items.push_str(&format!(
            r#"<div class="chip"><span>👤 <b>{p}</b></span> {badge} {open_btn}</div>"#
        ));
    }

    let mut engine_items = String::new();
    for e in &s.custom_search_engines {
        let n = escape_html(&e.name);
        let k = escape_html(&e.keyword);
        let u = escape_html(&e.url_template);
        engine_items.push_str(&format!(
            r#"<div class="chip"><span><b>{n}</b> ({k}) {u}</span><button class="chip-rm eng-rm" data-name="{n}" title="Kaldır">×</button></div>"#
        ));
    }

    let mut perm_items = String::new();
    let mut hosts: Vec<&String> = s.site_permissions.keys().collect();
    hosts.sort();
    for host in hosts {
        let perms = &s.site_permissions[host];
        if perms.is_empty() {
            continue;
        }
        let mut kinds: Vec<String> = perms
            .iter()
            .map(|(k, v)| format!("{}: {}", escape_html(k), escape_html(v)))
            .collect();
        kinds.sort();
        let h = escape_html(host);
        let kinds = kinds.join(", ");
        perm_items.push_str(&format!(
            r#"<div class="chip"><span><b>{h}</b> — {kinds}</span><button class="chip-rm perm-rm" data-host="{h}" title="Sıfırla">×</button></div>"#
        ));
    }
    let perm_section = if perm_items.is_empty() {
        String::new()
    } else {
        format!(
            r#"<div class="row row-col"><div><div class="label-title">Site İzinleri</div><div class="label-desc">Kamera, mikrofon, konum ve bildirim izinleri (× ile sıfırla)</div></div><div class="chips" id="perm-chips">{perm_items}</div></div>"#
        )
    };

    format!(
        r##"<!DOCTYPE html>
<html lang="tr" data-theme="{theme_attr}">
<head>
<meta charset="utf-8" />
<title>Ayarlar — Oxide</title>
<style>
  {THEME_VARS_CSS}
  {BASE_CSS}
  .card {{
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 14px;
    padding: 22px;
    display: flex;
    flex-direction: column;
    gap: 18px;
  }}
  .row {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding-bottom: 16px;
    border-bottom: 1px solid var(--border);
  }}
  .row-col {{
    flex-direction: column;
    align-items: stretch;
  }}
  .row:last-child {{ border-bottom: none; padding-bottom: 0; }}
  .label-title {{ font-size: 14px; font-weight: 600; color: var(--text); }}
  .label-desc {{ font-size: 12px; color: var(--text-muted); margin-top: 3px; }}
  select, input[type="text"] {{
    background: var(--bg);
    color: var(--text);
    border: 1px solid var(--border-hover);
    border-radius: 8px;
    padding: 8px 12px;
    font-size: 13px;
    outline: none;
  }}
  select:focus, input[type="text"]:focus {{ border-color: var(--accent); }}
  input[type="text"] {{ width: 260px; max-width: 100%; }}
  textarea {{
    width: 100%; background: var(--bg); color: var(--text);
    border: 1px solid var(--border-hover); border-radius: 8px; padding: 10px 12px;
    font-family: ui-monospace, "Cascadia Code", Consolas, monospace; font-size: 12px;
    outline: none; resize: vertical;
  }}
  textarea:focus {{ border-color: var(--accent); }}
  input[type="checkbox"] {{ width: 18px; height: 18px; accent-color: var(--accent); cursor: pointer; }}
  .chips {{ display: flex; flex-wrap: wrap; gap: 8px; }}
  .chip {{
    display: inline-flex; align-items: center; gap: 6px;
    padding: 4px 10px; border-radius: 999px;
    background: var(--surface-2); border: 1px solid var(--border);
    font-size: 12px; color: var(--text);
  }}
  .chip-rm {{
    background: none; border: none; color: var(--text-muted);
    cursor: pointer; font-size: 14px; line-height: 1; padding: 0 2px;
  }}
  .chip-rm:hover {{ color: var(--danger); }}
  .footer-bar {{
    display: flex; align-items: center; justify-content: flex-end; gap: 12px;
  }}
</style>
</head>
<body>
  <div class="container">
    {header}

    <div class="card">
      <div class="row">
        <div>
          <div class="label-title">Tema</div>
          <div class="label-desc">Tarayıcı arayüzü ve dahili sayfaların renk teması</div>
        </div>
        <select id="theme">
          <option value="dark" {th_dark}>Koyu</option>
          <option value="light" {th_light}>Açık</option>
          <option value="midnight" {th_midnight}>Gece Mavisi</option>
          <option value="gx-crimson" {th_gxc}>Oxide Kırmızı (Crimson)</option>
          <option value="gx-violet" {th_gxv}>Ultraviyole</option>
          <option value="gx-cyber" {th_gxg}>Matrix Yeşili</option>
          <option value="gx-subzero" {th_gxs}>Kutup Mavisi</option>
        </select>
      </div>

      <div class="row">
        <div>
          <div class="label-title">Varsayılan Arama Motoru</div>
          <div class="label-desc">Adres çubuğuna URL dışında bir ifade yazdığında kullanılır</div>
        </div>
        <select id="search_engine">
          <option value="google" {sel_google}>Google</option>
          <option value="duckduckgo" {sel_ddg}>DuckDuckGo</option>
          <option value="brave" {sel_brave}>Brave Search</option>
          <option value="bing" {sel_bing}>Bing</option>
        </select>
      </div>

      <div class="row">
        <div>
          <div class="label-title">Ana Sayfa URL</div>
          <div class="label-desc">Ana Sayfa düğmesine tıklandığında açılacak adres</div>
        </div>
        <input type="text" id="homepage" value="{homepage}" placeholder="oxide://home" />
      </div>

      <div class="row">
        <div>
          <div class="label-title">Otomatik Sekme Uyutma (RAM Tasarrufu)</div>
          <div class="label-desc">Arka planda belirtilen süre boyunca kullanılmayan sekmelerin belleği boşaltılır</div>
        </div>
        <select id="auto_hibernate_minutes">
          <option value="0" {hib_0}>Kapalı</option>
          <option value="5" {hib_5}>5 dakika</option>
          <option value="10" {hib_10}>10 dakika</option>
          <option value="30" {hib_30}>30 dakika</option>
        </select>
      </div>

      <div class="row">
        <div>
          <div class="label-title">Ağ Seviyesinde Reklam &amp; İzleyici Kalkanı</div>
          <div class="label-desc">Reklam ve izleyici isteklerini daha indirilmeden WebView2 katmanında keser</div>
        </div>
        <input type="checkbox" id="adblock_enabled" {chk_adblock} />
      </div>

      <div class="row">
        <div>
          <div class="label-title">Oturumu Kurtar (Hızlı Başlangıç)</div>
          <div class="label-desc">Son açık sekmeleri geri yükler; arka plan sekmeleri uyku modunda açılır (sıfır ekstra RAM)</div>
        </div>
        <input type="checkbox" id="restore_session" {chk_restore} />
      </div>

      <div class="row">
        <div>
          <div class="label-title">Yer İmleri Çubuğunu Göster</div>
          <div class="label-desc">Adres çubuğunun altında yer imlerine tek tıkla erişim (Ctrl+Shift+B)</div>
        </div>
        <input type="checkbox" id="show_bookmarks_bar" {chk_bmbar} />
      </div>

      {whitelist_section}

      {perm_section}

      <div class="row">
        <div>
          <div class="label-title">Çıkışta Tarama Verilerini Temizle</div>
          <div class="label-desc">Tarayıcı kapanırken seçili veriler silinir</div>
        </div>
        <input type="checkbox" id="clear_data_on_exit" {chk_clear_exit} />
      </div>

      <div class="row row-col">
        <div>
          <div class="label-title">Özel Reklam Filtreleri</div>
          <div class="label-desc">Her satıra bir kural: ||ornek.com^, @@||izinli.com^, $third-party</div>
        </div>
        <textarea id="custom_filters" rows="5" spellcheck="false">{filters_text}</textarea>
      </div>

      <div class="row row-col">
        <div>
          <div class="label-title">Özel Arama Motorları</div>
          <div class="label-desc">URL şablonunda %s sorgunun yerine geçer. Anahtar kelime ile adres çubuğunda kullan (örn. yt kediler)</div>
        </div>
        <div class="chips" id="engine-chips">{engine_items}</div>
        <div class="actions">
          <input type="text" id="eng_name" placeholder="Ad" style="width:110px" />
          <input type="text" id="eng_kw" placeholder="Anahtar" style="width:90px" />
          <input type="text" id="eng_url" placeholder="https://site.com/?q=%s" />
          <button class="btn-secondary" id="btn-add-engine">Ekle</button>
        </div>
      </div>

      <div class="row row-col">
        <div>
          <div class="label-title">Özel User-Agent</div>
          <div class="label-desc">Boş bırakıldığında varsayılan WebView2 User-Agent kullanılır</div>
        </div>
        <input type="text" id="user_agent" value="{user_agent}" placeholder="Varsayılan (boş)" style="width:100%" />
        <div class="actions" id="ua-presets">
          <button class="btn-ghost" type="button" data-ua="">Varsayılan</button>
          <button class="btn-ghost" type="button" data-ua="Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36">Chrome</button>
          <button class="btn-ghost" type="button" data-ua="Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:133.0) Gecko/20100101 Firefox/133.0">Firefox</button>
          <button class="btn-ghost" type="button" data-ua="Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36">Mobil</button>
        </div>
      </div>

      <div class="row row-col">
        <div>
          <div class="label-title">Profiller</div>
          <div class="label-desc">İş, kişisel veya test için ayrı tarayıcı profilleri oluştur ve ayrı pencerede aç</div>
        </div>
        <div class="chips" id="profile-chips">{profile_items}</div>
        <div class="actions">
          <input type="text" id="new_profile_name" placeholder="Profil adı (örn. is, kisisel)" style="width:200px" />
          <button class="btn-secondary" type="button" id="btn-create-profile">Profil Oluştur</button>
        </div>
      </div>

      <div class="footer-bar">
        <span class="toast" id="saved-msg">✓ Ayarlar kaydedildi</span>
        <button class="btn" id="btn-save">Kaydet</button>
      </div>
    </div>
  </div>

<script>
  {INTERNAL_NAV_JS}
  document.getElementById("theme").addEventListener("change", (e) => {{
    document.documentElement.setAttribute("data-theme", e.target.value);
  }});
  const chips = document.getElementById("whitelist-chips");
  if (chips) {{
    chips.addEventListener("click", (e) => {{
      const btn = e.target.closest(".chip-rm");
      if (!btn) return;
      const host = btn.getAttribute("data-host") || "";
      if (host) {{
        sendIpc({{ type: "toggle_site_whitelist", host }});
        const chip = btn.closest(".chip");
        if (chip) chip.remove();
      }}
    }});
  }}
  const permChips = document.getElementById("perm-chips");
  if (permChips) {{
    permChips.addEventListener("click", (e) => {{
      const btn = e.target.closest(".perm-rm");
      if (!btn) return;
      sendIpc({{ type: "clear_site_permissions", host: btn.getAttribute("data-host") || "" }});
      const chip = btn.closest(".chip");
      if (chip) chip.remove();
    }});
  }}
  document.getElementById("engine-chips").addEventListener("click", (e) => {{
    const btn = e.target.closest(".eng-rm");
    if (!btn) return;
    sendIpc({{ type: "remove_search_engine", name: btn.getAttribute("data-name") || "" }});
    const chip = btn.closest(".chip");
    if (chip) chip.remove();
  }});
  document.getElementById("btn-add-engine").onclick = () => {{
    const name = document.getElementById("eng_name").value.trim();
    const keyword = document.getElementById("eng_kw").value.trim();
    const url_template = document.getElementById("eng_url").value.trim();
    if (!name || !keyword || !url_template.includes("%s")) return;
    sendIpc({{ type: "add_search_engine", name, keyword, url_template }});
    const chip = document.createElement("div");
    chip.className = "chip";
    chip.textContent = name + " (" + keyword + ")";
    document.getElementById("engine-chips").appendChild(chip);
    ["eng_name", "eng_kw", "eng_url"].forEach((id) => (document.getElementById(id).value = ""));
  }};
  document.getElementById("ua-presets").addEventListener("click", (e) => {{
    const btn = e.target.closest("button[data-ua]");
    if (!btn) return;
    document.getElementById("user_agent").value = btn.getAttribute("data-ua") || "";
  }});
  document.getElementById("profile-chips").addEventListener("click", (e) => {{
    const btn = e.target.closest(".btn-launch-prof");
    if (!btn) return;
    const name = btn.getAttribute("data-name") || "";
    if (name) sendIpc({{ type: "launch_profile", name }});
  }});
  document.getElementById("btn-create-profile").onclick = () => {{
    const input = document.getElementById("new_profile_name");
    const name = input.value.trim();
    if (!name) return;
    if (sendIpc({{ type: "create_profile", name }})) {{
      const chip = document.createElement("div");
      chip.className = "chip";
      chip.innerHTML = '<span>👤 <b></b></span> <button class="btn-ghost btn-launch-prof">Pencerede Aç</button>';
      chip.querySelector("b").textContent = name;
      chip.querySelector(".btn-launch-prof").setAttribute("data-name", name);
      document.getElementById("profile-chips").appendChild(chip);
      input.value = "";
    }}
  }};
  document.getElementById("btn-save").onclick = () => {{
    sendIpc({{ type: "set_custom_filters", text: document.getElementById("custom_filters").value }});
    const homepageVal = document.getElementById("homepage").value.trim() || "oxide://home";
    const ok = sendIpc({{
      type: "update_settings",
      search_engine: document.getElementById("search_engine").value,
      theme: document.getElementById("theme").value,
      homepage: homepageVal,
      auto_hibernate_minutes: parseInt(document.getElementById("auto_hibernate_minutes").value, 10),
      adblock_enabled: document.getElementById("adblock_enabled").checked,
      restore_session: document.getElementById("restore_session").checked,
      show_bookmarks_bar: document.getElementById("show_bookmarks_bar").checked,
      clear_data_on_exit: document.getElementById("clear_data_on_exit").checked,
      user_agent: document.getElementById("user_agent").value.trim(),
    }});
    if (ok) {{
      const msg = document.getElementById("saved-msg");
      msg.classList.add("show");
      setTimeout(() => msg.classList.remove("show"), 2000);
    }}
  }};
</script>
</body>
</html>"##
    )
}

pub fn render_downloads(downloads: &[DownloadEntry], theme: &str) -> String {
    let theme_attr = normalize_theme(theme);
    let header = render_header("İndirmeler", "downloads");

    let mut rows = String::new();
    if downloads.is_empty() {
        rows.push_str(r#"<div class="empty">Henüz indirilen bir dosya yok.</div>"#);
    } else {
        for dl in downloads {
            let filename = escape_html(if dl.filename.trim().is_empty() {
                &dl.path
            } else {
                &dl.filename
            });
            let url = escape_html(&dl.url);
            let path = escape_html(&dl.path);
            let rel = escape_html(&format_relative_time(dl.started_at));
            let ts = dl.started_at;
            let (badge_cls, state_label) = match dl.state.as_str() {
                "completed" => ("badge badge-ok", "Tamamlandı"),
                "failed" | "cancelled" => ("badge badge-err", "Başarısız"),
                _ => ("badge badge-warn", "İndiriliyor..."),
            };

            let folder_btn = if dl.path.trim().is_empty() {
                String::new()
            } else {
                format!(
                    r#"<button class="btn-ghost btn-open-folder" data-path="{path}">Klasörde Göster</button>"#
                )
            };

            rows.push_str(&format!(
                r#"<div class="item" data-search="{filename} {url}">
                    <div class="item-main">
                      <div class="item-title">{filename}</div>
                      <div class="item-url">{url}</div>
                    </div>
                    <div class="item-meta">
                      <span class="time-label" data-ts="{ts}">{rel}</span>
                      <span class="{badge_cls}">{state_label}</span>
                      {folder_btn}
                    </div>
                   </div>"#
            ));
        }
    }

    format!(
        r##"<!DOCTYPE html>
<html lang="tr" data-theme="{theme_attr}">
<head>
<meta charset="utf-8" />
<title>İndirmeler — Oxide</title>
<style>
  {THEME_VARS_CSS}
  {BASE_CSS}
</style>
</head>
<body>
  <div class="container">
    {header}
    <div class="toolbar">
      <input class="filter" id="filter" type="text" placeholder="İndirmelerde dosya adı veya URL ara..." autofocus />
      <div class="actions">
        <button class="btn btn-danger" id="btn-clear-downloads">Listeyi Temizle</button>
      </div>
    </div>
    <div class="list" id="list">{rows}</div>
  </div>
<script>
  {INTERNAL_NAV_JS}
  document.getElementById("filter").addEventListener("input", (e) => {{
    const q = e.target.value.toLowerCase();
    document.querySelectorAll(".item").forEach((el) => {{
      const txt = (el.getAttribute("data-search") || "").toLowerCase();
      el.style.display = txt.includes(q) ? "flex" : "none";
    }});
  }});
  document.getElementById("list").addEventListener("click", (e) => {{
    const btn = e.target.closest(".btn-open-folder");
    if (!btn) return;
    const path = btn.getAttribute("data-path") || "";
    if (path) {{
      sendIpc({{ type: "open_download_folder", path }});
    }}
  }});
  document.getElementById("btn-clear-downloads").onclick = () => {{
    if (sendIpc({{ type: "clear_downloads" }})) {{
      document.getElementById("list").innerHTML = '<div class="empty">İndirme listesi temizlendi.</div>';
    }}
  }};
</script>
</body>
</html>"##
    )
}

pub fn render_shortcuts(theme: &str) -> String {
    let theme_attr = normalize_theme(theme);
    let header = render_header("Klavye Kısayolları", "shortcuts");

    let groups: &[(&str, &[(&str, &str)])] = &[
        (
            "Sekmeler & Pencereler",
            &[
                ("Ctrl + T", "Yeni sekme aç"),
                ("Ctrl + W", "Aktif sekmeyi kapat"),
                ("Ctrl + Shift + T", "Son kapatılan sekmeyi geri aç"),
                ("Ctrl + Shift + N", "Yeni gizli (Incognito) pencere aç"),
                ("Ctrl + Tab", "Sonraki sekmeye geç"),
                ("Ctrl + Shift + Tab", "Önceki sekmeye geç"),
                ("Ctrl + 1 .. 9", "Belirli sekmeye atla (9 son sekme)"),
                ("Orta Tık", "Sekmeyi kapat"),
            ],
        ),
        (
            "Gezinme",
            &[
                ("Ctrl + L", "Adres çubuğuna odaklan"),
                ("Ctrl + R / F5", "Sayfayı yenile"),
                ("Alt + ←", "Geri git"),
                ("Alt + →", "İleri git"),
                ("Esc", "Sayfada bul çubuğunu / menüleri kapat"),
            ],
        ),
        (
            "Sayfa & Görünüm",
            &[
                ("Ctrl + F", "Sayfada bul"),
                ("Ctrl + Shift + S", "Yan Yana Görünüm (Split View)"),
                ("Ctrl + Shift + P", "Komut Paleti"),
                ("Ctrl + + / =", "Yakınlaştır"),
                ("Ctrl + -", "Uzaklaştır"),
                ("Ctrl + 0", "Yakınlaştırmayı sıfırla (%100)"),
                ("F11", "Tam ekran aç / kapat"),
                ("Ctrl + P", "Sayfayı yazdır"),
            ],
        ),
        (
            "Yer İmleri, Geçmiş & Araçlar",
            &[
                ("Ctrl + D", "Sayfayı yer imlerine ekle / kaldır"),
                ("Ctrl + Shift + B", "Yer imleri çubuğunu göster / gizle"),
                ("Ctrl + H", "Geçmiş sayfasını aç"),
                ("Ctrl + J", "İndirmeler sayfasını aç"),
                ("F12 / Ctrl + Shift + I", "Geliştirici Araçlarını (DevTools) aç"),
            ],
        ),
    ];

    let mut sections = String::new();
    for (group_title, items) in groups {
        let mut rows = String::new();
        for (keys, desc) in *items {
            rows.push_str(&format!(
                r#"<div class="sc-row">
                     <span class="sc-desc">{desc}</span>
                     <kbd>{keys}</kbd>
                   </div>"#
            ));
        }
        sections.push_str(&format!(
            r#"<div class="sc-card">
                 <h2>{group_title}</h2>
                 <div class="sc-list">{rows}</div>
               </div>"#
        ));
    }

    format!(
        r##"<!DOCTYPE html>
<html lang="tr" data-theme="{theme_attr}">
<head>
<meta charset="utf-8" />
<title>Klavye Kısayolları — Oxide</title>
<style>
  {THEME_VARS_CSS}
  {BASE_CSS}
  .sc-grid {{
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(360px, 1fr));
    gap: 16px;
  }}
  .sc-card {{
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 14px;
    padding: 18px 20px;
  }}
  .sc-card h2 {{
    font-size: 15px;
    font-weight: 700;
    color: var(--accent);
    margin-bottom: 14px;
    padding-bottom: 10px;
    border-bottom: 1px solid var(--border);
  }}
  .sc-list {{ display: flex; flex-direction: column; gap: 10px; }}
  .sc-row {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    font-size: 13px;
  }}
  .sc-desc {{ color: var(--text); }}
</style>
</head>
<body>
  <div class="container">
    {header}
    <div class="sc-grid">{sections}</div>
  </div>
<script>
  {INTERNAL_NAV_JS}
</script>
</body>
</html>"##
    )
}

pub fn render_performance(
    awake_tabs: usize,
    sleeping_tabs: usize,
    blocked_count: u64,
    adblock_enabled: bool,
    auto_hibernate_minutes: u64,
    theme: &str,
) -> String {
    let theme_attr = normalize_theme(theme);
    let header = render_header("Performans & Bellek", "performance");
    let total_tabs = awake_tabs + sleeping_tabs;
    let shield_status = if adblock_enabled { "Aktif" } else { "Kapalı" };
    let shield_cls = if adblock_enabled { "badge badge-ok" } else { "badge badge-warn" };
    let hibernate_desc = if auto_hibernate_minutes == 0 {
        "Kapalı".to_string()
    } else {
        format!("{auto_hibernate_minutes} dakika")
    };

    format!(
        r##"<!DOCTYPE html>
<html lang="tr" data-theme="{theme_attr}">
<head>
<meta charset="utf-8" />
<title>Performans — Oxide</title>
<style>
  {THEME_VARS_CSS}
  {BASE_CSS}
  .stats-grid {{
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(185px, 1fr));
    gap: 14px;
    margin-bottom: 20px;
  }}
  .stat-card {{
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 14px;
    padding: 18px 20px;
  }}
  .stat-label {{ font-size: 12px; color: var(--text-muted); margin-bottom: 8px; }}
  .stat-value {{ font-size: 30px; font-weight: 800; color: var(--text); line-height: 1.1; }}
  .stat-value.accent {{ color: var(--accent); }}
  .stat-value.ok {{ color: var(--success); }}
  .panel {{
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 14px;
    padding: 20px;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
  }}
  .panel-info h2 {{ font-size: 16px; font-weight: 700; margin-bottom: 6px; }}
  .panel-info p {{ font-size: 13px; color: var(--text-muted); max-width: 520px; }}
  .meta-line {{
    margin-top: 10px;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
    font-size: 12px;
    color: var(--text-muted);
  }}
</style>
</head>
<body>
  <div class="container">
    {header}

    <div class="stats-grid">
      <div class="stat-card">
        <div class="stat-label">Toplam Sekme</div>
        <div class="stat-value">{total_tabs}</div>
      </div>
      <div class="stat-card">
        <div class="stat-label">Aktif (Uyanık) Sekme</div>
        <div class="stat-value accent">{awake_tabs}</div>
      </div>
      <div class="stat-card">
        <div class="stat-label">Uyuyan Sekme (0 RAM)</div>
        <div class="stat-value ok">{sleeping_tabs}</div>
      </div>
      <div class="stat-card">
        <div class="stat-label">Engellenen Reklam &amp; İzleyici</div>
        <div class="stat-value accent">{blocked_count}</div>
      </div>
    </div>

    <div class="panel">
      <div class="panel-info">
        <h2>Bellek Tasarrufu</h2>
        <p>Arka plandaki tüm sekmeleri tek tıkla uyku moduna alarak WebView2 bellek kullanımını anında düşürebilirsin. Uyuyan sekmeler tıklandığında kaldığı yerden açılır.</p>
        <div class="meta-line">
          <span>Reklam Kalkanı: <span class="{shield_cls}">{shield_status}</span></span>
          <span>Otomatik Uyutma: <strong>{hibernate_desc}</strong></span>
        </div>
      </div>
      <div class="actions">
        <span class="toast" id="hib-toast">✓ Arka plan sekmeleri uyutuldu</span>
        <button class="btn" id="btn-hibernate-all">Tüm Arka Plan Sekmelerini Uyut</button>
        <a class="btn-secondary" href="http://oxide.localhost/settings" data-oxide="oxide://settings" style="text-decoration:none;">Ayarları Düzenle</a>
      </div>
    </div>
  </div>
<script>
  {INTERNAL_NAV_JS}
  document.getElementById("btn-hibernate-all").onclick = () => {{
    if (sendIpc({{ type: "hibernate_inactive" }})) {{
      const toast = document.getElementById("hib-toast");
      toast.classList.add("show");
      setTimeout(() => toast.classList.remove("show"), 2500);
    }}
  }};
</script>
</body>
</html>"##
    )
}

pub fn render_about(theme: &str) -> String {
    let theme_attr = normalize_theme(theme);
    let header = render_header("Hakkında", "about");
    let version = env!("CARGO_PKG_VERSION");
    let features = [
        ("⚡", "Hızlı & Hafif", "Rust + WebView2 ile düşük bellek kullanımı"),
        ("🛡", "Reklam & İzleyici Kalkanı", "Ağ seviyesinde engelleme, site bazlı istisnalar"),
        ("💤", "Akıllı Sekme Uyutma", "Kullanılmayan sekmeler otomatik olarak uyutulur"),
        ("🕶", "Gizli Pencere", "Geçmiş ve oturum kaydı tutmayan Incognito modu"),
        ("🎨", "Temalar", "Koyu, Açık ve Gece Mavisi"),
        ("🔎", "Sayfada Bul & Yakınlaştırma", "Ctrl+F ve site bazlı yakınlaştırma"),
        ("◫", "Yan Yana Görünüm (Split View)", "Ctrl+Shift+S ile iki sekmeyi yan yana kullan"),
        ("📱", "QR Paylaşım", "Adres çubuğundan tek tıkla çevrimdışı QR kod oluştur"),
        ("👤", "Çoklu Profiller", "İş ve kişisel kullanım için izole tarayıcı profilleri"),
        ("🧮", "Adres Çubuğu Hesap Makinesi", "Adres çubuğunda anında matematik hesaplama"),
    ];
    let mut cards = String::new();
    for (icon, title, desc) in features {
        cards.push_str(&format!(
            r#"<div class="feat"><div class="feat-icon">{icon}</div><div><div class="item-title">{title}</div><div class="item-url" style="white-space:normal;">{desc}</div></div></div>"#
        ));
    }
    format!(
        r##"<!DOCTYPE html>
<html lang="tr" data-theme="{theme_attr}">
<head>
<meta charset="utf-8" />
<title>Hakkında — Oxide</title>
<style>
  {THEME_VARS_CSS}
  {BASE_CSS}
  @keyframes fadeUp {{ from {{ opacity: 0; transform: translateY(8px); }} to {{ opacity: 1; transform: none; }} }}
  .hero {{ text-align: center; margin: 12px 0 28px; animation: fadeUp 0.35s ease both; }}
  .hero .brand {{ font-size: 44px; font-weight: 800; letter-spacing: -1.5px; }}
  .hero .brand span {{ color: var(--accent); }}
  .hero .ver {{ color: var(--text-muted); font-size: 13px; margin-top: 4px; }}
  .feats {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap: 12px; }}
  .feat {{
    display: flex; gap: 12px; align-items: flex-start; padding: 14px 16px;
    background: var(--surface); border: 1px solid var(--border); border-radius: 12px;
    animation: fadeUp 0.4s ease both;
  }}
  .feat-icon {{ font-size: 22px; }}
</style>
</head>
<body>
  <div class="container">
    {header}
    <div class="hero">
      <div class="brand"><span>Ox</span>ide</div>
      <div class="ver">Sürüm {version} · Rust + tao + wry (WebView2)</div>
    </div>
    <div class="feats">{cards}</div>
  </div>
<script>
  {INTERNAL_NAV_JS}
</script>
</body>
</html>"##
    )
}

#[allow(dead_code)]
pub fn render_error(url: &str, reason: &str, theme: &str) -> String {
    let theme_attr = normalize_theme(theme);
    let url_h = escape_html(url);
    let reason_h = escape_html(reason);
    let url_js = serde_json::to_string(url)
        .unwrap_or_else(|_| "\"\"".into())
        .replace('<', "\\u003c");
    format!(
        r##"<!DOCTYPE html>
<html lang="tr" data-theme="{theme_attr}">
<head>
<meta charset="utf-8" />
<title>Sayfa yüklenemedi — Oxide</title>
<style>
  {THEME_VARS_CSS}
  {BASE_CSS}
  body {{ display: flex; align-items: center; justify-content: center; }}
  .err {{
    max-width: 520px; text-align: center; padding: 36px 32px;
    background: var(--surface); border: 1px solid var(--border); border-radius: 16px;
    box-shadow: 0 12px 32px var(--shadow);
  }}
  .err .icon {{ font-size: 46px; margin-bottom: 10px; }}
  .err h2 {{ font-size: 20px; margin-bottom: 8px; }}
  .err p {{ color: var(--text-muted); font-size: 13px; margin-bottom: 6px; word-break: break-all; }}
  .err .actions {{ justify-content: center; margin-top: 20px; }}
</style>
</head>
<body>
  <div class="err">
    <div class="icon">🌐</div>
    <h2>Bu sayfaya ulaşılamıyor</h2>
    <p><strong>{url_h}</strong></p>
    <p>{reason_h}</p>
    <div class="actions">
      <button class="btn" id="btn-retry">Tekrar Dene</button>
      <a class="btn-secondary" href="http://oxide.localhost/home" data-oxide="oxide://home" style="text-decoration:none;">Ana Sayfa</a>
    </div>
  </div>
<script>
  {INTERNAL_NAV_JS}
  document.getElementById("btn-retry").onclick = () => {{
    if (!sendIpc({{ type: "navigate", url: {url_js} }})) {{ location.reload(); }}
  }};
</script>
</body>
</html>"##
    )
}

pub fn render_clear_data(theme: &str) -> String {
    let theme_attr = normalize_theme(theme);
    let header = render_header("Tarama Verilerini Temizle", "clear-data");
    format!(
        r##"<!DOCTYPE html>
<html lang="tr" data-theme="{theme_attr}">
<head>
<meta charset="utf-8" />
<title>Tarama Verilerini Temizle — Oxide</title>
<style>
  {THEME_VARS_CSS}
  {BASE_CSS}
  .opts {{ display: flex; flex-direction: column; gap: 10px; margin-bottom: 20px; }}
  .opt {{
    display: flex; align-items: center; gap: 12px; padding: 14px 16px; cursor: pointer;
    background: var(--surface); border: 1px solid var(--border); border-radius: 10px;
  }}
  .opt:hover {{ border-color: var(--border-hover); }}
  .opt input {{ width: 18px; height: 18px; accent-color: var(--accent); }}
</style>
</head>
<body>
  <div class="container">
    {header}
    <div class="opts">
      <label class="opt"><input type="checkbox" id="c_history" checked /><div><div class="item-title">Tarama geçmişi</div><div class="item-url">Ziyaret edilen sayfaların listesi</div></div></label>
      <label class="opt"><input type="checkbox" id="c_downloads" /><div><div class="item-title">İndirme listesi</div><div class="item-url">Dosyalar silinmez, yalnızca kayıtlar</div></div></label>
      <label class="opt"><input type="checkbox" id="c_cookies" /><div><div class="item-title">Çerezler ve site verileri</div><div class="item-url">Oturumlar kapanabilir</div></div></label>
      <label class="opt"><input type="checkbox" id="c_cache" /><div><div class="item-title">Önbellek</div><div class="item-url">Önbelleğe alınmış görseller ve dosyalar</div></div></label>
    </div>
    <div class="actions">
      <button class="btn btn-danger" id="btn-clear-data">Verileri Temizle</button>
      <span class="toast" id="done-msg">✓ Veriler temizlendi</span>
    </div>
  </div>
<script>
  {INTERNAL_NAV_JS}
  document.getElementById("btn-clear-data").onclick = () => {{
    const ok = sendIpc({{
      type: "clear_browsing_data",
      history: document.getElementById("c_history").checked,
      downloads: document.getElementById("c_downloads").checked,
      cookies: document.getElementById("c_cookies").checked,
      cache: document.getElementById("c_cache").checked,
    }});
    if (ok) {{
      const m = document.getElementById("done-msg");
      m.classList.add("show");
      setTimeout(() => m.classList.remove("show"), 2500);
    }}
  }};
</script>
</body>
</html>"##
    )
}

#[derive(Debug, Clone)]
pub struct ReadingItemView {
    pub url: String,
    pub title: String,
    pub added_at: u64,
    pub read: bool,
}

#[derive(Debug, Clone)]
pub struct NoteView {
    pub id: u64,
    pub title: String,
    pub body: String,
    pub updated_at: u64,
}

#[derive(Debug, Clone)]
pub struct TaskTabInfo {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub sleeping: bool,
    pub pinned: bool,
}

#[derive(Debug, Clone)]
pub struct ProcessMemInfo {
    pub pid: u32,
    pub name: String,
    pub memory_mb: f64,
}

pub fn render_reading_list(items: &[ReadingItemView], theme: &str) -> String {
    let theme_attr = normalize_theme(theme);
    let header = render_header("Okuma Listesi", "reading-list");

    let mut rows = String::new();
    if items.is_empty() {
        rows.push_str(
            r#"<div class="empty">Okuma listen boş. Daha sonra okumak istediğin sayfaları buraya ekleyebilirsin.</div>"#,
        );
    } else {
        for it in items {
            let url = escape_html(&it.url);
            let title = escape_html(if it.title.trim().is_empty() {
                &it.url
            } else {
                &it.title
            });
            let rel = escape_html(&format_relative_time(it.added_at));
            let ts = it.added_at;
            let state = if it.read { "read" } else { "unread" };
            let badge = if it.read {
                r#"<span class="badge badge-ok">Okundu</span>"#
            } else {
                r#"<span class="badge badge-warn">Okunmadı</span>"#
            };
            let toggle_label = if it.read { "Okunmadı" } else { "Okundu" };
            rows.push_str(&format!(
                r#"<div class="item" data-search="{title} {url}" data-state="{state}">
                    <a class="item-main" href="{url}">
                      <div class="item-title">{title}</div>
                      <div class="item-url">{url}</div>
                    </a>
                    <div class="item-meta">
                      <span class="time-label" data-ts="{ts}">{rel}</span>
                      {badge}
                      <button class="btn-ghost btn-toggle-read" data-url="{url}">{toggle_label}</button>
                      <button class="btn-ghost danger btn-rm-read" data-url="{url}">Sil</button>
                    </div>
                   </div>"#
            ));
        }
    }

    format!(
        r##"<!DOCTYPE html>
<html lang="tr" data-theme="{theme_attr}">
<head>
<meta charset="utf-8" />
<title>Okuma Listesi — Oxide</title>
<style>
  {THEME_VARS_CSS}
  {BASE_CSS}
  .add-form {{
    display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 18px;
    padding: 14px; background: var(--surface); border: 1px solid var(--border); border-radius: 12px;
  }}
  .add-form input {{
    flex: 1; min-width: 180px; background: var(--bg); color: var(--text);
    border: 1px solid var(--border-hover); border-radius: 8px; padding: 8px 12px; font-size: 13px; outline: none;
  }}
  .add-form input:focus {{ border-color: var(--accent); }}
  .tabs-filter {{ display: flex; gap: 6px; }}
  .tabs-filter button.active {{ border-color: var(--accent); color: var(--accent); background: var(--accent-soft); }}
</style>
</head>
<body>
  <div class="container">
    {header}
    <form class="add-form" id="add-reading-form">
      <input type="text" id="rl-url" placeholder="https://ornek.com/makale" required />
      <input type="text" id="rl-title" placeholder="Başlık (isteğe bağlı)" />
      <button class="btn" type="submit">Listeye Ekle</button>
    </form>
    <div class="toolbar">
      <input class="filter" id="filter" type="text" placeholder="Okuma listesinde ara..." />
      <div class="tabs-filter" id="state-tabs">
        <button class="btn-secondary active" data-filter="all">Tümü</button>
        <button class="btn-secondary" data-filter="unread">Okunmadı</button>
        <button class="btn-secondary" data-filter="read">Okundu</button>
      </div>
    </div>
    <div class="list" id="list">{rows}</div>
  </div>
<script>
  {INTERNAL_NAV_JS}
  let curFilter = "all";
  function applyFilter() {{
    const q = document.getElementById("filter").value.toLowerCase();
    document.querySelectorAll("#list .item").forEach((el) => {{
      const txt = (el.getAttribute("data-search") || "").toLowerCase();
      const st = el.getAttribute("data-state") || "unread";
      const ok = txt.includes(q) && (curFilter === "all" || st === curFilter);
      el.style.display = ok ? "flex" : "none";
    }});
  }}
  document.getElementById("filter").addEventListener("input", applyFilter);
  document.getElementById("state-tabs").addEventListener("click", (e) => {{
    const btn = e.target.closest("button[data-filter]");
    if (!btn) return;
    curFilter = btn.getAttribute("data-filter") || "all";
    document.querySelectorAll("#state-tabs button").forEach((b) => b.classList.remove("active"));
    btn.classList.add("active");
    applyFilter();
  }});
  document.getElementById("add-reading-form").addEventListener("submit", (e) => {{
    e.preventDefault();
    const url = document.getElementById("rl-url").value.trim();
    const title = document.getElementById("rl-title").value.trim() || url;
    if (!url) return;
    if (sendIpc({{ type: "add_reading_item", url, title }})) {{
      goInternal("oxide://reading-list");
    }}
  }});
  document.getElementById("list").addEventListener("click", (e) => {{
    const tog = e.target.closest(".btn-toggle-read");
    if (tog) {{
      sendIpc({{ type: "toggle_reading_item", url: tog.getAttribute("data-url") || "" }});
      goInternal("oxide://reading-list");
      return;
    }}
    const rm = e.target.closest(".btn-rm-read");
    if (rm) {{
      sendIpc({{ type: "remove_reading_item", url: rm.getAttribute("data-url") || "" }});
      const item = rm.closest(".item");
      if (item) item.remove();
    }}
  }});
</script>
</body>
</html>"##
    )
}

pub fn render_notes(notes: &[NoteView], theme: &str) -> String {
    let theme_attr = normalize_theme(theme);
    let header = render_header("Notlar", "notes");

    let mut cards = String::new();
    if notes.is_empty() {
        cards.push_str(r#"<div class="empty">Henüz kayıtlı not yok. Yukarıdan hızlıca yeni bir not ekleyebilirsin.</div>"#);
    } else {
        for n in notes {
            let title = escape_html(&n.title);
            let body = escape_html(&n.body);
            let rel = escape_html(&format_relative_time(n.updated_at));
            let ts = n.updated_at;
            let id = n.id;
            cards.push_str(&format!(
                r#"<div class="note-card" data-id="{id}" data-search="{title} {body}">
                    <div class="note-head">
                      <input class="note-title-in" type="text" value="{title}" placeholder="Başlık..." />
                      <span class="time-label" data-ts="{ts}">{rel}</span>
                    </div>
                    <textarea class="note-body-in" rows="4" placeholder="Not içeriği...">{body}</textarea>
                    <div class="note-actions">
                      <button class="btn btn-save-note" data-id="{id}">Kaydet</button>
                      <button class="btn-ghost danger btn-del-note" data-id="{id}">Sil</button>
                    </div>
                   </div>"#
            ));
        }
    }

    format!(
        r##"<!DOCTYPE html>
<html lang="tr" data-theme="{theme_attr}">
<head>
<meta charset="utf-8" />
<title>Notlar — Oxide</title>
<style>
  {THEME_VARS_CSS}
  {BASE_CSS}
  .new-note {{
    background: var(--surface); border: 1px solid var(--border); border-radius: 14px;
    padding: 16px; margin-bottom: 20px; display: flex; flex-direction: column; gap: 10px;
  }}
  .new-note input, .new-note textarea, .note-title-in, .note-body-in {{
    width: 100%; background: var(--bg); color: var(--text);
    border: 1px solid var(--border-hover); border-radius: 8px; padding: 9px 12px;
    font-family: inherit; font-size: 13px; outline: none;
  }}
  .new-note input:focus, .new-note textarea:focus, .note-title-in:focus, .note-body-in:focus {{
    border-color: var(--accent);
  }}
  .notes-grid {{
    display: grid; grid-template-columns: repeat(auto-fill, minmax(340px, 1fr)); gap: 14px;
  }}
  .note-card {{
    background: var(--surface); border: 1px solid var(--border); border-radius: 14px;
    padding: 16px; display: flex; flex-direction: column; gap: 10px;
  }}
  .note-head {{ display: flex; align-items: center; gap: 10px; }}
  .note-title-in {{ font-weight: 600; }}
  .note-actions {{ display: flex; align-items: center; justify-content: flex-end; gap: 8px; }}
</style>
</head>
<body>
  <div class="container">
    {header}
    <form class="new-note" id="new-note-form">
      <input type="text" id="new-title" placeholder="Yeni not başlığı..." />
      <textarea id="new-body" rows="3" placeholder="Notunu buraya yaz..."></textarea>
      <div class="note-actions">
        <span class="toast" id="note-toast">✓ Kaydedildi</span>
        <button class="btn" type="submit">Not Ekle</button>
      </div>
    </form>
    <input class="filter" id="filter" type="text" placeholder="Notlarda ara..." />
    <div class="notes-grid" id="notes-grid">{cards}</div>
  </div>
<script>
  {INTERNAL_NAV_JS}
  document.getElementById("filter").addEventListener("input", (e) => {{
    const q = e.target.value.toLowerCase();
    document.querySelectorAll(".note-card").forEach((el) => {{
      const txt = (el.getAttribute("data-search") || "").toLowerCase();
      el.style.display = txt.includes(q) ? "flex" : "none";
    }});
  }});
  document.getElementById("new-note-form").addEventListener("submit", (e) => {{
    e.preventDefault();
    const title = document.getElementById("new-title").value.trim() || "Başlıksız Not";
    const body = document.getElementById("new-body").value.trim();
    if (!body && !title) return;
    if (sendIpc({{ type: "save_note", id: 0, title, body }})) {{
      goInternal("oxide://notes");
    }}
  }});
  document.getElementById("notes-grid").addEventListener("click", (e) => {{
    const saveBtn = e.target.closest(".btn-save-note");
    if (saveBtn) {{
      const card = saveBtn.closest(".note-card");
      const id = parseInt(saveBtn.getAttribute("data-id") || "0", 10);
      const title = card.querySelector(".note-title-in").value.trim() || "Başlıksız Not";
      const body = card.querySelector(".note-body-in").value;
      if (sendIpc({{ type: "save_note", id, title, body }})) {{
        const t = document.getElementById("note-toast");
        t.classList.add("show");
        setTimeout(() => t.classList.remove("show"), 2000);
      }}
      return;
    }}
    const delBtn = e.target.closest(".btn-del-note");
    if (delBtn) {{
      const id = parseInt(delBtn.getAttribute("data-id") || "0", 10);
      sendIpc({{ type: "delete_note", id }});
      const card = delBtn.closest(".note-card");
      if (card) card.remove();
    }}
  }});
</script>
</body>
</html>"##
    )
}

pub fn render_tasks(
    tabs: &[TaskTabInfo],
    processes: &[ProcessMemInfo],
    total_memory_mb: f64,
    theme: &str,
) -> String {
    let theme_attr = normalize_theme(theme);
    let header = render_header("Görev Yöneticisi", "tasks");
    let awake_count = tabs.iter().filter(|t| !t.sleeping).count();
    let sleeping_count = tabs.len().saturating_sub(awake_count);

    let mut tab_rows = String::new();
    for t in tabs {
        let title = escape_html(if t.title.trim().is_empty() {
            &t.url
        } else {
            &t.title
        });
        let url = escape_html(&t.url);
        let id = t.id;
        let status_badge = if t.sleeping {
            r#"<span class="badge badge-ok">Uyuyor</span>"#
        } else {
            r#"<span class="badge badge-warn">Uyanık</span>"#
        };
        let pin_badge = if t.pinned {
            r#"<span class="badge">📌 Sabit</span>"#
        } else {
            ""
        };
        let sleep_btn = if t.sleeping {
            String::new()
        } else {
            format!(r#"<button class="btn-ghost btn-sleep-tab" data-id="{id}">Uyut</button>"#)
        };
        tab_rows.push_str(&format!(
            r#"<div class="item">
                <div class="item-main">
                  <div class="item-title">{title}</div>
                  <div class="item-url">{url}</div>
                </div>
                <div class="item-meta">
                  {pin_badge}
                  {status_badge}
                  {sleep_btn}
                  <button class="btn-ghost danger btn-close-tab" data-id="{id}">Kapat</button>
                </div>
               </div>"#
        ));
    }
    if tab_rows.is_empty() {
        tab_rows.push_str(r#"<div class="empty">Açık sekme yok.</div>"#);
    }

    let mut proc_rows = String::new();
    for p in processes {
        let name = escape_html(&p.name);
        let pid = p.pid;
        let mem = format!("{:.1} MB", p.memory_mb);
        proc_rows.push_str(&format!(
            r#"<div class="item">
                <div class="item-main">
                  <div class="item-title">{name}</div>
                  <div class="item-url">PID: {pid}</div>
                </div>
                <div class="item-meta">
                  <span class="badge">{mem}</span>
                </div>
               </div>"#
        ));
    }
    if proc_rows.is_empty() {
        proc_rows.push_str(r#"<div class="empty">Süreç bellek bilgisi alınamadı.</div>"#);
    }

    let mem_display = format!("{total_memory_mb:.1} MB");

    format!(
        r##"<!DOCTYPE html>
<html lang="tr" data-theme="{theme_attr}">
<head>
<meta charset="utf-8" />
<title>Görev Yöneticisi — Oxide</title>
<style>
  {THEME_VARS_CSS}
  {BASE_CSS}
  .stats-grid {{
    display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
    gap: 12px; margin-bottom: 22px;
  }}
  .stat-card {{
    background: var(--surface); border: 1px solid var(--border); border-radius: 14px; padding: 16px 18px;
  }}
  .stat-label {{ font-size: 12px; color: var(--text-muted); margin-bottom: 6px; }}
  .stat-value {{ font-size: 26px; font-weight: 800; color: var(--text); }}
  .stat-value.accent {{ color: var(--accent); }}
  .stat-value.ok {{ color: var(--success); }}
  .sec-head {{
    display: flex; align-items: center; justify-content: space-between;
    margin: 22px 0 12px;
  }}
  .sec-head h2 {{ font-size: 16px; font-weight: 700; }}
</style>
</head>
<body>
  <div class="container">
    {header}
    <div class="stats-grid">
      <div class="stat-card"><div class="stat-label">Toplam Bellek</div><div class="stat-value accent">{mem_display}</div></div>
      <div class="stat-card"><div class="stat-label">Uyanık Sekme</div><div class="stat-value">{awake_count}</div></div>
      <div class="stat-card"><div class="stat-label">Uyuyan Sekme</div><div class="stat-value ok">{sleeping_count}</div></div>
      <div class="stat-card"><div class="stat-label">İşlem Sayısı</div><div class="stat-value">{proc_count}</div></div>
    </div>

    <div class="sec-head">
      <h2>Açık Sekmeler</h2>
      <div class="actions">
        <button class="btn-secondary" id="btn-refresh">Yenile</button>
        <button class="btn" id="btn-hib-all">Arka Planları Uyut</button>
      </div>
    </div>
    <div class="list" id="tab-list">{tab_rows}</div>

    <div class="sec-head">
      <h2>Tarayıcı &amp; WebView2 İşlemleri</h2>
    </div>
    <div class="list">{proc_rows}</div>
  </div>
<script>
  {INTERNAL_NAV_JS}
  document.getElementById("btn-refresh").onclick = () => goInternal("oxide://tasks");
  document.getElementById("btn-hib-all").onclick = () => {{
    sendIpc({{ type: "hibernate_inactive" }});
    setTimeout(() => goInternal("oxide://tasks"), 150);
  }};
  document.getElementById("tab-list").addEventListener("click", (e) => {{
    const sleepBtn = e.target.closest(".btn-sleep-tab");
    if (sleepBtn) {{
      const id = parseInt(sleepBtn.getAttribute("data-id") || "0", 10);
      sendIpc({{ type: "hibernate_tab", id }});
      setTimeout(() => goInternal("oxide://tasks"), 150);
      return;
    }}
    const closeBtn = e.target.closest(".btn-close-tab");
    if (closeBtn) {{
      const id = parseInt(closeBtn.getAttribute("data-id") || "0", 10);
      sendIpc({{ type: "close_tab", id }});
      const item = closeBtn.closest(".item");
      if (item) item.remove();
    }}
  }});
</script>
</body>
</html>"##,
        proc_count = processes.len()
    )
}

pub fn render_crash_restore(tabs: &[crate::storage::SavedTab], theme: &str) -> String {
    let theme_attr = normalize_theme(theme);
    let mut rows = String::new();
    for t in tabs {
        let title = escape_html(if t.title.trim().is_empty() {
            &t.url
        } else {
            &t.title
        });
        let url = escape_html(&t.url);
        rows.push_str(&format!(
            r#"<div class="item">
                <a class="item-main" href="{url}">
                  <div class="item-title">{title}</div>
                  <div class="item-url">{url}</div>
                </a>
               </div>"#
        ));
    }
    if rows.is_empty() {
        rows.push_str(r#"<div class="empty">Kurtarılacak önceki sekme bulunamadı.</div>"#);
    }

    format!(
        r##"<!DOCTYPE html>
<html lang="tr" data-theme="{theme_attr}">
<head>
<meta charset="utf-8" />
<title>Oturumu Geri Yükle — Oxide</title>
<style>
  {THEME_VARS_CSS}
  {BASE_CSS}
  .banner {{
    background: var(--surface); border: 1px solid var(--border); border-radius: 16px;
    padding: 28px 24px; margin-bottom: 22px;
  }}
  .banner h1 {{ margin-bottom: 8px; }}
  .banner p {{ color: var(--text-muted); font-size: 14px; margin-bottom: 18px; }}
</style>
</head>
<body>
  <div class="container">
    <div class="banner">
      <h1><span>Oxide</span> beklenmedik şekilde kapandı</h1>
      <p>Önceki oturumundaki sekmeleri tek tıkla geri yükleyebilir veya temiz bir oturumla devam edebilirsin.</p>
      <div class="actions">
        <button class="btn" id="btn-restore">Oturumu Geri Yükle ({count} sekme)</button>
        <a class="btn-secondary" href="http://oxide.localhost/home" data-oxide="oxide://home" id="btn-dismiss" style="text-decoration:none;">Yeni Oturum Başlat</a>
      </div>
    </div>
    <div class="list">{rows}</div>
  </div>
<script>
  {INTERNAL_NAV_JS}
  document.getElementById("btn-restore").onclick = () => {{
    sendIpc({{ type: "restore_crash_session" }});
  }};
  document.getElementById("btn-dismiss").onclick = (e) => {{
    e.preventDefault();
    sendIpc({{ type: "dismiss_crash_session" }});
    goInternal("oxide://home");
  }};
</script>
</body>
</html>"##,
        count = tabs.len()
    )
}

fn fmt_bytes_short(b: u64) -> String {
    if b >= 1024 * 1024 * 1024 {
        format!("{:.2} GB", b as f64 / (1024.0 * 1024.0 * 1024.0))
    } else if b >= 1024 * 1024 {
        format!("{:.1} MB", b as f64 / (1024.0 * 1024.0))
    } else if b >= 1024 {
        format!("{:.1} KB", b as f64 / 1024.0)
    } else {
        format!("{b} B")
    }
}

pub fn render_gx_control(
    s: &Settings,
    vpn: &VpnStatusDto,
    tabs: &[TaskTabInfo],
    total_ram_bytes: u64,
) -> String {
    let theme_attr = normalize_theme(&s.theme);
    let header = render_header("Core & VPN", "core");
    let ram_mb = total_ram_bytes / (1024 * 1024);
    let ram_pct = if s.gx_ram_limit_mb > 0 {
        ((ram_mb as f64 / s.gx_ram_limit_mb as f64) * 100.0).min(100.0) as u32
    } else {
        0
    };

    let vpn_badge = match vpn.state.as_str() {
        "connected" => format!(
            r#"<span class="pill ok">● Bağlı · {} {}</span>"#,
            escape_html(&vpn.exit_ip),
            if vpn.exit_country.is_empty() {
                String::new()
            } else {
                format!("({})", escape_html(&vpn.exit_country))
            }
        ),
        "connecting" => r#"<span class="pill warn">◌ Tünel kuruluyor ve doğrulanıyor...</span>"#.to_string(),
        "error" => format!(
            r#"<span class="pill err">✕ Hata: {}</span>"#,
            escape_html(&vpn.last_error)
        ),
        _ => r#"<span class="pill off">○ Kapalı (Doğrudan bağlantı)</span>"#.to_string(),
    };
    let vpn_btn_label = if vpn.enabled { "VPN'i Kapat" } else { "VPN'i Aç" };
    let vpn_btn_cls = if vpn.enabled { "btn-danger" } else { "btn" };
    let r_opt = if s.vpn_region == "optimal" { "selected" } else { "" };
    let r_eu = if s.vpn_region == "eu" { "selected" } else { "" };
    let r_us = if s.vpn_region == "us" { "selected" } else { "" };
    let r_asia = if s.vpn_region == "asia" { "selected" } else { "" };
    let custom_proxy = escape_html(&s.vpn_custom_proxy);
    let rx_str = fmt_bytes_short(vpn.rx_bytes);
    let tx_str = fmt_bytes_short(vpn.tx_bytes);
    let srv_lbl = if vpn.server_label.is_empty() {
        "Yok".to_string()
    } else {
        escape_html(&vpn.server_label)
    };

    let chk_ram = if s.gx_ram_limiter_enabled { "checked" } else { "" };
    let chk_ram_hard = if s.gx_ram_hard_limit { "checked" } else { "" };
    let chk_trim_min = if s.trim_on_minimize { "checked" } else { "" };
    let mp_eco = if s.memory_profile == "eco" { "selected" } else { "" };
    let mp_bal = if s.memory_profile != "eco" && s.memory_profile != "performance" { "selected" } else { "" };
    let mp_perf = if s.memory_profile == "performance" { "selected" } else { "" };
    let sus_0 = if s.auto_suspend_seconds == 0 { "selected" } else { "" };
    let sus_15 = if s.auto_suspend_seconds > 0 && s.auto_suspend_seconds <= 15 { "selected" } else { "" };
    let sus_30 = if s.auto_suspend_seconds > 15 && s.auto_suspend_seconds <= 30 { "selected" } else { "" };
    let sus_60 = if s.auto_suspend_seconds > 30 && s.auto_suspend_seconds <= 60 { "selected" } else { "" };
    let sus_120 = if s.auto_suspend_seconds > 60 { "selected" } else { "" };
    let chk_cpu = if s.gx_cpu_limiter_enabled { "checked" } else { "" };
    let chk_net = if s.gx_net_limiter_enabled { "checked" } else { "" };
    let chk_snd = if s.gx_sounds_enabled { "checked" } else { "" };
    let chk_dark = if s.gx_force_dark_pages { "checked" } else { "" };
    let chk_side = if s.gx_sidebar_enabled { "checked" } else { "" };
    let panic_url = escape_html(&s.gx_panic_url);
    let cpu_25 = if s.gx_cpu_limit_pct <= 25 { "selected" } else { "" };
    let cpu_50 = if s.gx_cpu_limit_pct > 25 && s.gx_cpu_limit_pct <= 50 { "selected" } else { "" };
    let cpu_75 = if s.gx_cpu_limit_pct > 50 && s.gx_cpu_limit_pct <= 75 { "selected" } else { "" };
    let cpu_100 = if s.gx_cpu_limit_pct > 75 { "selected" } else { "" };

    let mut hot_rows = String::new();
    for t in tabs {
        let title = escape_html(if t.title.is_empty() { &t.url } else { &t.title });
        let url = escape_html(&t.url);
        let status = if t.pinned {
            r#"<span class="tag ok">Sabit</span>"#
        } else if t.sleeping {
            r#"<span class="tag">Uyuyor 🌙</span>"#
        } else {
            r#"<span class="tag warn">Uyanık</span>"#
        };
        let sleep_dis = if t.pinned || t.sleeping { "disabled" } else { "" };
        hot_rows.push_str(&format!(
            r#"<div class="tab-row">
              <div class="tab-meta">
                <div class="tab-title">{title} {status}</div>
                <div class="tab-url">{url}</div>
              </div>
              <div class="tab-actions">
                <button class="btn-secondary sm" {sleep_dis} onclick="sendIpc({{type:'hibernate_tab',id:{id}}})">Uyut</button>
                <button class="btn-danger sm" onclick="sendIpc({{type:'close_tab',id:{id}}})">Kapat</button>
              </div>
            </div>"#,
            id = t.id
        ));
    }

    format!(
        r##"<!DOCTYPE html>
<html lang="tr" data-theme="{theme_attr}">
<head>
<meta charset="UTF-8" />
<title>Oxide Core &amp; VPN — Oxide</title>
<style>
  {THEME_VARS_CSS}
  {BASE_CSS}
  .grid-2 {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(360px, 1fr)); gap: 16px; margin-bottom: 16px; }}
  .gx-card {{
    background: var(--surface); border: 1px solid var(--border); border-radius: 12px; padding: 18px;
    box-shadow: 0 4px 18px var(--shadow);
  }}
  .gx-card h2 {{ font-size: 16px; margin-bottom: 6px; display: flex; align-items: center; justify-content: space-between; gap: 8px; }}
  .gx-sub {{ font-size: 12.5px; color: var(--text-muted); margin-bottom: 14px; }}
  .row {{ display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 8px 0; border-top: 1px solid var(--border); }}
  .row:first-of-type {{ border-top: none; }}
  .pill {{ display: inline-block; padding: 4px 10px; border-radius: 999px; font-size: 12px; font-weight: 600; }}
  .pill.ok {{ background: rgba(34,197,94,.16); color: var(--success); }}
  .pill.warn {{ background: rgba(251,191,36,.16); color: var(--warning); }}
  .pill.err {{ background: rgba(239,68,68,.16); color: var(--danger); }}
  .pill.off {{ background: var(--surface-2); color: var(--text-muted); }}
  .meter {{ width: 100%; height: 8px; border-radius: 999px; background: var(--surface-2); overflow: hidden; margin: 8px 0 12px; }}
  .meter > div {{ height: 100%; background: var(--accent); transition: width .2s; }}
  input[type=text], select {{
    background: var(--surface-2); color: var(--text); border: 1px solid var(--border);
    border-radius: 8px; padding: 7px 10px; font-size: 13px; outline: none;
  }}
  input[type=text]:focus, select:focus {{ border-color: var(--accent); }}
  input[type=range] {{ accent-color: var(--accent); width: 170px; }}
  .stats-line {{ display: flex; gap: 14px; flex-wrap: wrap; font-size: 12px; color: var(--text-muted); margin-top: 8px; }}
  .tab-row {{ display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 9px 0; border-top: 1px solid var(--border); }}
  .tab-meta {{ min-width: 0; flex: 1; }}
  .tab-title {{ font-size: 13px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }}
  .tab-url {{ font-size: 11.5px; color: var(--text-muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }}
  .tab-actions {{ display: flex; gap: 6px; flex-shrink: 0; }}
  .sm {{ padding: 5px 10px !important; font-size: 12px !important; }}
  .tag {{ font-size: 11px; padding: 2px 7px; border-radius: 999px; background: var(--surface-2); color: var(--text-muted); margin-left: 6px; }}
  .tag.ok {{ color: var(--success); }}
  .tag.warn {{ color: var(--warning); }}
</style>
</head>
<body>
  <div class="container">
    {header}

    <div class="gx-card" style="margin-bottom:16px;">
      <h2><span>🛡 Gömülü VPN (Gerçek TCP / HTTP CONNECT / SOCKS5 Tüneli)</span> {vpn_badge}</h2>
      <div class="gx-sub">Tarayıcıyı yeniden başlatmadan tüm trafiği şifreli proxy/VPN geçidi üzerinden yönlendirir + WebRTC yerel IP sızıntı koruması uygular.</div>
      <div class="row">
        <div>
          <div style="font-weight:600;">Bölge / Otomatik Çıkış Düğümü</div>
          <div style="font-size:12px;color:var(--text-muted);">Özel sunucu boş bırakılırsa seçilen bölgeden canlı doğrulanmış ücretsiz düğüm bulunur</div>
        </div>
        <select id="vpn_region">
          <option value="optimal" {r_opt}>En Hızlı (Optimal)</option>
          <option value="eu" {r_eu}>Avrupa (DE/NL/FR/GB)</option>
          <option value="us" {r_us}>Amerika (US/CA)</option>
          <option value="asia" {r_asia}>Asya (SG/JP/KR)</option>
        </select>
      </div>
      <div class="row">
        <div style="flex:1;">
          <div style="font-weight:600;">Özel VPN / Proxy Geçidi (İsteğe bağlı)</div>
          <div style="font-size:12px;color:var(--text-muted);">Cloudflare WARP (<code>socks5://127.0.0.1:40000</code>), SSH <code>-D</code>, Mullvad/Proton veya <code>http://user:pass@host:port</code></div>
        </div>
        <input type="text" id="vpn_custom" style="width:290px;" value="{custom_proxy}" placeholder="socks5://127.0.0.1:40000 (boş = otomatik)" />
      </div>
      <div class="row">
        <div class="stats-line">
          <span>Aktif Düğüm: <b>{srv_lbl}</b></span>
          <span>↓ İndirilen: <b>{rx_str}</b></span>
          <span>↑ Gönderilen: <b>{tx_str}</b></span>
          <span>Bağlantı: <b>{conns}</b></span>
        </div>
        <div style="display:flex;gap:8px;">
          <button class="btn-secondary" id="btn-vpn-save">Ayarları Kaydet</button>
          <button class="{vpn_btn_cls}" id="btn-vpn-toggle">{vpn_btn_label}</button>
        </div>
      </div>
    </div>

    <div class="grid-2">
      <div class="gx-card">
        <h2><span>🧠 RAM Limiter &amp; Optimizasyon</span> <span style="font-size:13px;color:var(--accent);">{ram_mb} MB / {ram_limit} MB</span></h2>
        <div class="gx-sub">WebView2 düşük bellek modu, sıfır yeniden yüklemeli sekme dondurma (TrySuspend) ve gerçek Windows Working Set temizleme.</div>
        <div class="meter"><div style="width:{ram_pct}%"></div></div>
        <div class="row">
          <div>
            <div>Bellek Profili <span style="font-size:11px;color:var(--text-muted);">(başlangıçta uygulanır)</span></div>
          </div>
          <select id="mem_profile">
            <option value="eco" {mp_eco}>Eko (Ultra Düşük RAM · max 4 işlem)</option>
            <option value="balanced" {mp_bal}>Dengeli (Önerilen · max 8 işlem)</option>
            <option value="performance" {mp_perf}>Performans (Sınırsız işlem)</option>
          </select>
        </div>
        <div class="row">
          <span>Otomatik Sekme Dondurma (Yeniden yüklemesiz)</span>
          <select id="auto_suspend">
            <option value="0" {sus_0}>Kapalı</option>
            <option value="15" {sus_15}>15 saniye sonra</option>
            <option value="30" {sus_30}>30 saniye sonra</option>
            <option value="60" {sus_60}>1 dakika sonra</option>
            <option value="120" {sus_120}>2 dakika sonra</option>
          </select>
        </div>
        <div class="row">
          <span>Pencere Küçültülünce RAM'i Otomatik Boşalt</span>
          <input type="checkbox" id="trim_min" {chk_trim_min} />
        </div>
        <div class="row">
          <span>RAM Limiter Aktif</span>
          <input type="checkbox" id="ram_on" {chk_ram} />
        </div>
        <div class="row">
          <span>Limit: <b id="ram_val">{ram_limit} MB</b></span>
          <input type="range" id="ram_mb" min="512" max="8192" step="256" value="{ram_limit}" />
        </div>
        <div class="row">
          <span>Hard Limit (Sınır aşılınca otomatik uyut)</span>
          <input type="checkbox" id="ram_hard" {chk_ram_hard} />
        </div>
        <div class="row" style="gap:8px;justify-content:flex-end;">
          <button class="btn sm" onclick="sendIpc({{type:'optimize_memory'}})">🧹 RAM'i Şimdi Boşalt</button>
          <button class="btn-secondary sm" onclick="sendIpc({{type:'hibernate_inactive'}})">🌙 Derin Uyut</button>
        </div>
      </div>

      <div class="gx-card">
        <h2><span>⚡ CPU &amp; Ağ Limiter</span></h2>
        <div class="gx-sub">CPU Limiter gerçek Windows proses önceliğini (SetPriorityClass), Ağ Limiter ise gerçek token-bucket bant genişliğini sınırlar.</div>
        <div class="row">
          <span>CPU Limiter (OS Proses Önceliği)</span>
          <input type="checkbox" id="cpu_on" {chk_cpu} />
        </div>
        <div class="row">
          <span>CPU Öncelik Seviyesi</span>
          <select id="cpu_pct">
            <option value="25" {cpu_25}>%25 — Çok Düşük (IDLE)</option>
            <option value="50" {cpu_50}>%50 — Normalin Altı</option>
            <option value="75" {cpu_75}>%75 — Dengeli</option>
            <option value="100" {cpu_100}>%100 — Sınırsız (Normal)</option>
          </select>
        </div>
        <div class="row">
          <span>Ağ Limiter (Gerçek Hız Kısıtlama)</span>
          <input type="checkbox" id="net_on" {chk_net} />
        </div>
        <div class="row">
          <span>Hız Sınırı: <b id="net_val">{net_mbps} Mbps</b></span>
          <input type="range" id="net_mbps" min="1" max="100" step="1" value="{net_mbps}" />
        </div>
      </div>
    </div>

    <div class="gx-card" style="margin-bottom:16px;">
      <h2><span>🎮 Modlar, Sesler &amp; Panik Tuşu</span></h2>
      <div class="row">
        <span>Sol Kenar Çubuğu (Çalışma Alanları + Hızlı Uygulamalar)</span>
        <input type="checkbox" id="gx_sidebar" {chk_side} />
      </div>
      <div class="row">
        <span>Arayüz &amp; Mekanik Klavye Ses Efektleri (Web Audio)</span>
        <input type="checkbox" id="gx_sounds" {chk_snd} />
      </div>
      <div class="row">
        <span>Ses Seviyesi: <b id="snd_val">{snd_vol}%</b></span>
        <input type="range" id="gx_vol" min="10" max="100" step="5" value="{snd_vol}" />
      </div>
      <div class="row">
        <span>Tüm Sitelerde Zorunlu Karanlık Mod</span>
        <input type="checkbox" id="gx_dark" {chk_dark} />
      </div>
      <div class="row">
        <div>
          <div style="font-weight:600;">🚨 Panik Tuşu Hedefi (Ctrl+Shift+Space)</div>
          <div style="font-size:12px;color:var(--text-muted);">Tüm sekmeleri anında susturup gizler ve bu güvenli sayfayı açar</div>
        </div>
        <div style="display:flex;gap:8px;align-items:center;">
          <input type="text" id="gx_panic" style="width:260px;" value="{panic_url}" />
          <button class="btn-danger sm" onclick="sendIpc({{type:'toggle_panic'}})">Test Et</button>
        </div>
      </div>
      <div class="row">
        <span id="save-msg" style="font-size:12px;color:var(--success);"></span>
        <button class="btn" id="btn-gx-save">Tüm Ayarları Uygula</button>
      </div>
    </div>

    <div class="gx-card">
      <h2><span>🔥 Sekme Yöneticisi ({tab_count} Sekme)</span></h2>
      <div class="gx-sub">Bellek tüketen sekmeleri tek tıkla uyut veya kapat.</div>
      {hot_rows}
    </div>
  </div>
<script>
  {INTERNAL_NAV_JS}
  const ramSlider = document.getElementById("ram_mb");
  ramSlider.oninput = () => document.getElementById("ram_val").textContent = ramSlider.value + " MB";
  const netSlider = document.getElementById("net_mbps");
  netSlider.oninput = () => document.getElementById("net_val").textContent = netSlider.value + " Mbps";
  const volSlider = document.getElementById("gx_vol");
  volSlider.oninput = () => document.getElementById("snd_val").textContent = volSlider.value + "%";

  function collectGx() {{
    return {{
      type: "update_gx_settings",
      gx_sidebar_enabled: document.getElementById("gx_sidebar").checked,
      gx_sounds_enabled: document.getElementById("gx_sounds").checked,
      gx_sound_volume: parseInt(volSlider.value, 10) || 55,
      gx_ram_limiter_enabled: document.getElementById("ram_on").checked,
      gx_ram_limit_mb: parseInt(ramSlider.value, 10) || 2048,
      gx_ram_hard_limit: document.getElementById("ram_hard").checked,
      gx_cpu_limiter_enabled: document.getElementById("cpu_on").checked,
      gx_cpu_limit_pct: parseInt(document.getElementById("cpu_pct").value, 10) || 50,
      gx_net_limiter_enabled: document.getElementById("net_on").checked,
      gx_net_limit_mbps: parseInt(netSlider.value, 10) || 25,
      gx_force_dark_pages: document.getElementById("gx_dark").checked,
      gx_panic_url: document.getElementById("gx_panic").value.trim(),
      vpn_region: document.getElementById("vpn_region").value,
      vpn_custom_proxy: document.getElementById("vpn_custom").value.trim(),
      memory_profile: document.getElementById("mem_profile").value,
      auto_suspend_seconds: parseInt(document.getElementById("auto_suspend").value, 10) || 0,
      trim_on_minimize: document.getElementById("trim_min").checked
    }};
  }}
  document.getElementById("btn-gx-save").onclick = () => {{
    sendIpc(collectGx());
    document.getElementById("save-msg").textContent = "✓ Oxide Core ayarları uygulandı";
  }};
  document.getElementById("btn-vpn-save").onclick = () => {{
    sendIpc(collectGx());
    document.getElementById("save-msg").textContent = "✓ VPN ayarları kaydedildi";
  }};
  document.getElementById("btn-vpn-toggle").onclick = () => {{
    sendIpc(collectGx());
    sendIpc({{
      type: "vpn_toggle",
      region: document.getElementById("vpn_region").value,
      custom_proxy: document.getElementById("vpn_custom").value.trim()
    }});
  }};
</script>
</body>
</html>"##,
        ram_limit = s.gx_ram_limit_mb,
        net_mbps = s.gx_net_limit_mbps,
        snd_vol = s.gx_sound_volume,
        conns = vpn.active_conns,
        tab_count = tabs.len()
    )
}

pub fn render_gx_corner(theme: &str) -> String {
    let theme_attr = normalize_theme(theme);
    let header = render_header("Keşfet", "discover");
    let portals = [
        ("Epic Games — Ücretsiz Oyunlar", "Her hafta ücretsiz PC oyunları", "https://store.epicgames.com/tr/free-games", "🎁"),
        ("Steam — Özel Fırsatlar", "Güncel PC oyun indirimleri", "https://store.steampowered.com/specials", "🎮"),
        ("SteamDB — Fiyat & Oyuncu Takibi", "Anlık oyuncu sayıları ve en düşük fiyatlar", "https://steamdb.info/", "📊"),
        ("Twitch — Canlı Yayınlar", "Oyun ve espor canlı yayınları", "https://www.twitch.tv/", "📺"),
        ("itch.io — Bağımsız Oyunlar", "Ücretsiz ve indie oyun keşfi", "https://itch.io/games/free", "🕹"),
        ("PCGamingWiki", "Oyun performans düzeltmeleri ve rehberler", "https://www.pcgamingwiki.com/", "🔧"),
        ("ProtonDB", "Linux/Steam Deck uyumluluk raporları", "https://www.protondb.com/", "🐧"),
        ("IsThereAnyDeal", "Tüm mağazalarda fiyat karşılaştırma", "https://isthereanydeal.com/", "🏷"),
        ("GitHub Trending", "Günün popüler açık kaynak projeleri", "https://github.com/trending", "⚡"),
        ("Hacker News", "Teknoloji ve yazılım gündemi", "https://news.ycombinator.com/", "📰"),
    ];
    let mut cards = String::new();
    for (title, desc, url, icon) in portals {
        cards.push_str(&format!(
            r#"<a class="portal-card" href="{url}">
              <div class="p-ico">{icon}</div>
              <div>
                <div class="p-title">{title}</div>
                <div class="p-desc">{desc}</div>
              </div>
            </a>"#
        ));
    }
    format!(
        r##"<!DOCTYPE html>
<html lang="tr" data-theme="{theme_attr}">
<head>
<meta charset="UTF-8" />
<title>Keşfet — Oxide</title>
<style>
  {THEME_VARS_CSS}
  {BASE_CSS}
  .portal-grid {{ display: grid; grid-template-columns: repeat(auto-fill, minmax(260px, 1fr)); gap: 12px; }}
  .portal-card {{
    display: flex; align-items: center; gap: 14px; padding: 16px; border-radius: 12px;
    background: var(--surface); border: 1px solid var(--border); text-decoration: none; color: var(--text);
    transition: border-color .15s, transform .15s;
  }}
  .portal-card:hover {{ border-color: var(--accent); transform: translateY(-2px); }}
  .p-ico {{ font-size: 24px; width: 42px; height: 42px; border-radius: 10px; background: var(--accent-soft); display: flex; align-items: center; justify-content: center; flex-shrink: 0; }}
  .p-title {{ font-weight: 600; font-size: 13.5px; margin-bottom: 3px; }}
  .p-desc {{ font-size: 12px; color: var(--text-muted); }}
</style>
</head>
<body>
  <div class="container">
    {header}
    <p style="color:var(--text-muted);margin-bottom:18px;">Oyun indirimleri, ücretsiz oyunlar, yayınlar ve geliştirici gündemi — tek merkezde.</p>
    <div class="portal-grid">{cards}</div>
  </div>
<script>{INTERNAL_NAV_JS}</script>
</body>
</html>"##
    )
}


pub fn render_passwords(
    entries: &[PasswordEntry],
    locked: &[StoredPasswordEntry],
    theme: &str,
) -> String {
    let theme_attr = normalize_theme(theme);
    let header = render_header("Şifre Kasası", "passwords");

    let mut rows = String::new();
    if entries.is_empty() && locked.is_empty() {
        rows.push_str(
            r#"<div class="empty">Henüz kayıtlı şifre yok. Yukarıdaki formdan veya adres çubuğundaki 🔑 simgesinden şifre ekleyebilirsin.</div>"#,
        );
    } else {
        for e in entries {
            let host = escape_html(&e.host);
            let user = escape_html(&e.username);
            let pw = escape_html(&e.password);
            let rel = escape_html(&format_relative_time(e.updated_at));
            let id = e.id;
            rows.push_str(&format!(
                r#"<div class="item" data-search="{host} {user}">
                    <div class="item-main">
                      <div class="item-title">🔑 {host}</div>
                      <div class="item-url">{user} · <span class="pw-val" data-pw="{pw}" data-shown="0">••••••••••••</span></div>
                    </div>
                    <div class="item-meta">
                      <span class="time-label">{rel}</span>
                      <button class="btn-ghost btn-pw-toggle" type="button">👁 Göster</button>
                      <button class="btn-ghost btn-pw-copy" type="button" data-pw="{pw}">📋 Kopyala</button>
                      <button class="btn-ghost danger btn-pw-del" type="button" data-id="{id}">Sil</button>
                    </div>
                  </div>"#
            ));
        }
    }
    for e in locked {
        let host = escape_html(&e.host);
        let user = escape_html(&e.username);
        let id = e.id;
        rows.push_str(&format!(
            r#"<div class="item" data-search="{host} {user}">
                <div class="item-main">
                  <div class="item-title">⚠️ {host}</div>
                  <div class="item-url">{user} · Bu Windows hesabıyla çözülemedi; sen silene kadar dosyada korunur.</div>
                </div>
                <div class="item-meta">
                  <button class="btn-ghost danger btn-pw-del" type="button" data-id="{id}">Sil</button>
                </div>
              </div>"#
        ));
    }

    format!(
        r##"<!DOCTYPE html>
<html lang="tr" data-theme="{theme_attr}">
<head>
<meta charset="utf-8" />
<title>Şifre Kasası — Oxide</title>
<style>
  {THEME_VARS_CSS}
  {BASE_CSS}
  .vault-note {{
    font-size: 12px; color: var(--text-muted); margin-bottom: 14px;
    padding: 10px 14px; background: var(--surface); border: 1px solid var(--border); border-radius: 10px;
  }}
  .add-form {{
    display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 16px;
    padding: 14px; background: var(--surface); border: 1px solid var(--border); border-radius: 12px;
  }}
  .add-form input {{
    flex: 1; min-width: 170px; background: var(--bg); color: var(--text);
    border: 1px solid var(--border-hover); border-radius: 8px; padding: 8px 12px; font-size: 13px; outline: none;
  }}
  .add-form input:focus {{ border-color: var(--accent); }}
  .pw-val {{ font-family: Consolas, monospace; letter-spacing: 0.04em; color: var(--text); }}
</style>
</head>
<body>
  <div class="container">
    {header}
    <div class="vault-note">🔒 Şifreler Windows hesabına bağlı olarak (DPAPI) şifrelenir ve hiçbir sunucuya gönderilmez. Eski sürümden kalan kayıtlar, kasadaki ilk değişiklikte bu biçime geçer. Kayıtlı sitelerde adres çubuğundaki <strong>🔑</strong> simgesiyle tek tıkla doldurabilirsin.</div>
    <form class="add-form" id="add-pw-form">
      <input type="text" id="pw-host" placeholder="Site (ör. github.com)" required />
      <input type="text" id="pw-user" placeholder="Kullanıcı adı veya e-posta" required />
      <input type="text" id="pw-pass" placeholder="Şifre" required />
      <button class="btn-secondary" type="button" id="btn-gen-pw">🎲 Güçlü Şifre Üret</button>
      <button class="btn" type="submit">Kaydet</button>
    </form>
    <div class="toolbar">
      <input class="filter" id="filter" type="text" placeholder="Site veya kullanıcı adı ara..." />
      <span class="toast" id="pw-toast">✓ Kopyalandı</span>
    </div>
    <div class="list" id="list">{rows}</div>
  </div>
<script>
  {INTERNAL_NAV_JS}
  function genStrongPw(len) {{
    const chars = "ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789!@#$%&*_-+";
    const arr = new Uint32Array(len);
    crypto.getRandomValues(arr);
    let out = "";
    for (let i = 0; i < len; i++) out += chars[arr[i] % chars.length];
    return out;
  }}
  function showToast(msg) {{
    const t = document.getElementById("pw-toast");
    t.textContent = msg;
    t.classList.add("show");
    setTimeout(() => t.classList.remove("show"), 1800);
  }}
  document.getElementById("btn-gen-pw").onclick = () => {{
    const inp = document.getElementById("pw-pass");
    inp.value = genStrongPw(18);
    inp.select();
  }};
  document.getElementById("add-pw-form").addEventListener("submit", (e) => {{
    e.preventDefault();
    const host = document.getElementById("pw-host").value.trim();
    const username = document.getElementById("pw-user").value.trim();
    const password = document.getElementById("pw-pass").value;
    if (!host || !username || !password) return;
    if (sendIpc({{ type: "save_password", host, username, password }})) {{
      goInternal("oxide://passwords");
    }}
  }});
  document.getElementById("filter").addEventListener("input", (e) => {{
    const q = e.target.value.toLowerCase();
    document.querySelectorAll("#list .item").forEach((el) => {{
      const txt = (el.getAttribute("data-search") || "").toLowerCase();
      el.style.display = txt.includes(q) ? "flex" : "none";
    }});
  }});
  document.getElementById("list").addEventListener("click", (e) => {{
    const tog = e.target.closest(".btn-pw-toggle");
    if (tog) {{
      const span = tog.closest(".item").querySelector(".pw-val");
      const shown = span.getAttribute("data-shown") === "1";
      span.setAttribute("data-shown", shown ? "0" : "1");
      span.textContent = shown ? "••••••••••••" : span.getAttribute("data-pw");
      tog.textContent = shown ? "👁 Göster" : "🙈 Gizle";
      return;
    }}
    const cp = e.target.closest(".btn-pw-copy");
    if (cp) {{
      try {{ navigator.clipboard.writeText(cp.getAttribute("data-pw") || ""); }} catch (_) {{}}
      showToast("✓ Şifre panoya kopyalandı");
      return;
    }}
    const del = e.target.closest(".btn-pw-del");
    if (del) {{
      const id = Number(del.getAttribute("data-id") || 0);
      sendIpc({{ type: "delete_password", id }});
      const item = del.closest(".item");
      if (item) item.remove();
    }}
  }});
</script>
</body>
</html>"##
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wave3_pages_render() {
        let reading = vec![ReadingItemView {
            url: "https://example.com/article".into(),
            title: "Makale".into(),
            added_at: 1_700_000_000,
            read: false,
        }];
        let notes = vec![NoteView {
            id: 1,
            title: "Not 1".into(),
            body: "İçerik <script>".into(),
            updated_at: 1_700_000_000,
        }];
        let tabs = vec![TaskTabInfo {
            id: 1,
            title: "Google".into(),
            url: "https://google.com".into(),
            sleeping: false,
            pinned: true,
        }];
        let procs = vec![ProcessMemInfo {
            pid: 1234,
            name: "oxide.exe".into(),
            memory_mb: 42.5,
        }];
        let saved = vec![crate::storage::SavedTab {
            url: "https://rust-lang.org".into(),
            title: "Rust".into(),
            workspace: 0,
        }];

        for html in [
            render_reading_list(&reading, "dark"),
            render_notes(&notes, "light"),
            render_tasks(&tabs, &procs, 42.5, "midnight"),
            render_crash_restore(&saved, "dark"),
        ] {
            assert!(!html.contains(r#"href="oxide://"#));
            assert!(html.contains("http://oxide.localhost/"));
            assert!(html.contains("data-oxide=\"oxide://"));
        }
        assert!(!render_notes(&notes, "dark").contains("İçerik <script>"));
    }

    #[test]
    fn wave5_settings_and_pages_render() {
        let mut s = sample_settings();
        s.user_agent = "CustomAgent/1.0".into();
        let profiles = vec!["default".into(), "work".into()];
        let html = render_settings_full(&s, &profiles, "default");
        assert!(html.contains("CustomAgent/1.0"));
        assert!(html.contains("work"));
        assert!(html.contains("launch_profile"));
        assert!(html.contains("create_profile"));
        assert!(html.contains("user_agent"));
        assert!(!html.contains(r#"href="oxide://"#));

        let sc = render_shortcuts("dark");
        assert!(sc.contains("Ctrl + Shift + S"));
        let about = render_about("dark");
        assert!(about.contains("Split View"));
        assert!(about.contains("QR Paylaşım"));
        assert!(about.contains("Profiller"));
        assert!(about.contains("Hesap Makinesi"));
    }

    #[test]
    fn wave2_pages_render() {
        for html in [
            render_about("dark"),
            render_error("https://x.test/?a=<b>", "DNS hatası", "light"),
            render_clear_data("midnight"),
        ] {
            assert!(!html.contains(r#"href="oxide://"#));
            assert!(html.contains("data-oxide=\"oxide://"));
        }
        assert!(!render_error("<script>", "r", "dark").contains("<script>alert"));
    }

    fn sample_settings() -> Settings {
        Settings::default()
    }

    #[test]
    fn no_raw_oxide_scheme_hrefs_in_any_page() {
        let bm = vec![Bookmark {
            url: "https://example.com".into(),
            title: "Example".into(),
        }];
        let hist = vec![HistoryEntry {
            url: "https://rust-lang.org".into(),
            title: "Rust".into(),
            visited_at: 1_700_000_000,
        }];
        let dls = vec![DownloadEntry {
            id: 1,
            url: "https://example.com/file.zip".into(),
            filename: "file.zip".into(),
            path: r"C:\Users\Test\Downloads\file.zip".into(),
            state: "completed".into(),
            started_at: 1_700_000_000,
        }];
        let s = sample_settings();

        let pages = [
            render_home(&bm, "google", "dark"),
            render_history(&hist, "light"),
            render_bookmarks(&bm, "midnight"),
            render_settings(&s),
            render_downloads(&dls, "dark"),
            render_shortcuts("dark"),
            render_performance(2, 5, 42, true, 10, "dark"),
        ];

        for html in pages {
            assert!(
                !html.contains(r#"href="oxide://"#),
                "Found raw href=\"oxide://\" which breaks WebView2 navigation"
            );
            assert!(html.contains("http://oxide.localhost/"));
            assert!(html.contains("data-oxide=\"oxide://"));
        }
    }

    #[test]
    fn escapes_html_in_user_content() {
        let bm = vec![Bookmark {
            url: "https://example.com/?q=<script>".into(),
            title: "<img src=x onerror=alert(1)>".into(),
        }];
        let html = render_bookmarks(&bm, "dark");
        assert!(!html.contains("<img src=x"));
        assert!(html.contains("&lt;img src=x onerror=alert(1)&gt;"));
    }

    #[test]
    fn normalizes_themes() {
        assert_eq!(normalize_theme("dark"), "dark");
        assert_eq!(normalize_theme("LIGHT"), "light");
        assert_eq!(normalize_theme("midnight"), "midnight");
        assert_eq!(normalize_theme("gx-crimson"), "gx-crimson");
        assert_eq!(normalize_theme("gx-violet"), "gx-violet");
        assert_eq!(normalize_theme("gx-cyber"), "gx-cyber");
        assert_eq!(normalize_theme("gx-subzero"), "gx-subzero");
        assert_eq!(normalize_theme("unknown"), "dark");
    }

    #[test]
    fn gx_pages_render() {
        let s = sample_settings();
        let vpn = VpnStatusDto {
            enabled: true,
            state: "connected".into(),
            region: "eu".into(),
            exit_ip: "1.2.3.4".into(),
            exit_country: "Germany".into(),
            server_label: "SOCKS5 · 1.2.3.4:1080".into(),
            custom_proxy: String::new(),
            rx_bytes: 2048,
            tx_bytes: 512,
            active_conns: 2,
            last_error: String::new(),
            net_limiter_enabled: true,
            net_limit_mbps: 25,
        };
        let html = render_gx_control(&s, &vpn, &[], 256 * 1024 * 1024);
        assert!(html.contains("Gömülü VPN") && html.contains("1.2.3.4") && html.contains("RAM Limiter"));
        assert!(!html.contains(r#"href="oxide://"#));
        let corner = render_gx_corner("gx-crimson");
        assert!(corner.contains("Keşfet") && corner.contains("gx-crimson"));
        assert!(!corner.contains(r#"href="oxide://"#));
    }

    #[test]
    fn passwords_page_renders_and_escapes() {
        let entries = vec![PasswordEntry {
            id: 1,
            host: "github.com".into(),
            username: "harun<script>".into(),
            password: "p@ss\"word".into(),
            updated_at: 1_700_000_000,
        }];
        let locked = vec![StoredPasswordEntry {
            id: 7,
            host: "locked.example".into(),
            username: "eski<b>".into(),
            secret: "ox2:gizli".into(),
            updated_at: 1_700_000_000,
        }];
        let html = render_passwords(&entries, &locked, "dark");
        assert!(html.contains("Şifre Kasası"));
        assert!(html.contains("github.com"));
        assert!(!html.contains("harun<script>"));
        assert!(!html.contains(r#"href="oxide://"#));
        assert!(html.contains("locked.example") && html.contains(r#"data-id="7""#));
        assert!(!html.contains("eski<b>"));
        assert!(!html.contains("ox2:gizli"));
    }
}
