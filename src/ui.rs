pub const CHROME_BASE_HEIGHT: f64 = 84.0;
pub const BOOKMARKS_BAR_HEIGHT: f64 = 30.0;
pub const FIND_BAR_HEIGHT: f64 = 36.0;

#[allow(dead_code)]
pub fn chrome_height(show_bookmarks_bar: bool) -> f64 {
    chrome_height_full(show_bookmarks_bar, false, 0.0)
}

pub fn chrome_height_full(
    show_bookmarks_bar: bool,
    show_find_bar: bool,
    overlay_height: f64,
) -> f64 {
    let mut h = CHROME_BASE_HEIGHT;
    if show_bookmarks_bar {
        h += BOOKMARKS_BAR_HEIGHT;
    }
    if show_find_bar {
        h += FIND_BAR_HEIGHT;
    }
    if overlay_height > 0.0 {
        h += overlay_height;
    }
    h
}

pub const CHROME_HTML: &str = r##"<!DOCTYPE html>
<html lang="tr" data-theme="dark">
<head>
<meta charset="utf-8" />
<style>
  :root, [data-theme="dark"] {
    --bg-strip: #181a1f;
    --bg-toolbar: #23262e;
    --bg-bmbar: #1f222a;
    --bg-tab: #1f2229;
    --bg-tab-hover: #282c36;
    --bg-tab-active: #23262e;
    --bg-input: #14161a;
    --bg-popup: #1e2128;
    --bg-popup-hover: #2b303b;
    --border: #313540;
    --text: #e6e8ee;
    --text-muted: #9399a8;
    --hover-subtle: rgba(255, 255, 255, 0.09);
    --active-subtle: rgba(255, 255, 255, 0.14);
    --accent: #f97316;
    --accent-soft: rgba(249, 115, 22, 0.16);
    --green: #22c55e;
    --star: #facc15;
    --shadow: 0 8px 24px rgba(0, 0, 0, 0.45);
  }

  [data-theme="light"] {
    --bg-strip: #dee2ea;
    --bg-toolbar: #f6f7f9;
    --bg-bmbar: #eef0f4;
    --bg-tab: #e5e8ef;
    --bg-tab-hover: #edf0f5;
    --bg-tab-active: #f6f7f9;
    --bg-input: #ffffff;
    --bg-popup: #ffffff;
    --bg-popup-hover: #eef1f6;
    --border: #cfd5e0;
    --text: #1a1e26;
    --text-muted: #5b6374;
    --hover-subtle: rgba(0, 0, 0, 0.06);
    --active-subtle: rgba(0, 0, 0, 0.11);
    --accent: #ea580c;
    --accent-soft: rgba(234, 88, 12, 0.14);
    --green: #16a34a;
    --star: #eab308;
    --shadow: 0 8px 24px rgba(15, 23, 42, 0.16);
  }

  [data-theme="midnight"] {
    --bg-strip: #090b10;
    --bg-toolbar: #111520;
    --bg-bmbar: #0d1019;
    --bg-tab: #0f131d;
    --bg-tab-hover: #181e2d;
    --bg-tab-active: #111520;
    --bg-input: #07090e;
    --bg-popup: #10141f;
    --bg-popup-hover: #1a2133;
    --border: #1e2638;
    --text: #e8ecf6;
    --text-muted: #7f8ca8;
    --hover-subtle: rgba(255, 255, 255, 0.08);
    --active-subtle: rgba(255, 255, 255, 0.14);
    --accent: #fb923c;
    --accent-soft: rgba(251, 146, 60, 0.16);
    --green: #22c55e;
    --star: #facc15;
    --shadow: 0 8px 28px rgba(0, 0, 0, 0.65);
  }
  [data-theme="gx-crimson"] {
    --bg-strip: #0a0810;
    --bg-toolbar: #130f1c;
    --bg-bmbar: #0f0c16;
    --bg-tab: #110d18;
    --bg-tab-hover: #1d1526;
    --bg-tab-active: #130f1c;
    --bg-input: #08060c;
    --bg-popup: #14101d;
    --bg-popup-hover: #241930;
    --border: #3d182b;
    --text: #f3eff7;
    --text-muted: #a192b2;
    --hover-subtle: rgba(250, 30, 78, 0.14);
    --active-subtle: rgba(250, 30, 78, 0.24);
    --accent: #fa1e4e;
    --accent-soft: rgba(250, 30, 78, 0.20);
    --green: #22c55e;
    --star: #facc15;
    --shadow: 0 8px 28px rgba(250, 30, 78, 0.25);
  }
  [data-theme="gx-violet"] {
    --bg-strip: #0a0714;
    --bg-toolbar: #130e24;
    --bg-bmbar: #0f0b1c;
    --bg-tab: #110c20;
    --bg-tab-hover: #1e1636;
    --bg-tab-active: #130e24;
    --bg-input: #07050f;
    --bg-popup: #140f26;
    --bg-popup-hover: #231a40;
    --border: #392466;
    --text: #f1ecff;
    --text-muted: #9e8ec4;
    --hover-subtle: rgba(168, 85, 247, 0.14);
    --active-subtle: rgba(168, 85, 247, 0.24);
    --accent: #a855f7;
    --accent-soft: rgba(168, 85, 247, 0.20);
    --green: #22c55e;
    --star: #facc15;
    --shadow: 0 8px 28px rgba(168, 85, 247, 0.25);
  }
  [data-theme="gx-cyber"] {
    --bg-strip: #060d0a;
    --bg-toolbar: #0e1914;
    --bg-bmbar: #0b1410;
    --bg-tab: #0c1712;
    --bg-tab-hover: #152920;
    --bg-tab-active: #0e1914;
    --bg-input: #050a08;
    --bg-popup: #0f1c16;
    --bg-popup-hover: #193025;
    --border: #1d4a32;
    --text: #e9f7ef;
    --text-muted: #7fa890;
    --hover-subtle: rgba(34, 197, 94, 0.14);
    --active-subtle: rgba(34, 197, 94, 0.24);
    --accent: #22c55e;
    --accent-soft: rgba(34, 197, 94, 0.20);
    --green: #22c55e;
    --star: #facc15;
    --shadow: 0 8px 28px rgba(34, 197, 94, 0.22);
  }
  [data-theme="gx-subzero"] {
    --bg-strip: #060d14;
    --bg-toolbar: #0c1a24;
    --bg-bmbar: #09151e;
    --bg-tab: #0a1720;
    --bg-tab-hover: #132938;
    --bg-tab-active: #0c1a24;
    --bg-input: #040a10;
    --bg-popup: #0d1d29;
    --bg-popup-hover: #163042;
    --border: #1b4661;
    --text: #eaf6fc;
    --text-muted: #7fa6bd;
    --hover-subtle: rgba(6, 182, 212, 0.14);
    --active-subtle: rgba(6, 182, 212, 0.24);
    --accent: #06b6d4;
    --accent-soft: rgba(6, 182, 212, 0.20);
    --green: #22c55e;
    --star: #facc15;
    --shadow: 0 8px 28px rgba(6, 182, 212, 0.22);
  }
  [data-theme^="gx-"] .tab.active {
    box-shadow: inset 0 2px 0 var(--accent), 0 0 12px var(--accent-soft);
  }
  [data-theme^="gx-"] .url-wrap:focus-within {
    box-shadow: 0 0 0 1px var(--accent), 0 0 12px var(--accent-soft);
  }
  .pill-btn.vpn-on { border-color: rgba(34, 197, 94, 0.65); color: var(--green); background: rgba(34, 197, 94, 0.14); }
  .pill-btn.vpn-wait { border-color: rgba(251, 191, 36, 0.65); color: #fbbf24; }
  .pill-btn.vpn-err { border-color: rgba(239, 68, 68, 0.65); color: #f87171; }
  .nav-btn.hidden { display: none; }
  .nav-btn.media-playing { color: var(--accent); background: var(--accent-soft); }
  .star-btn.has-creds { color: var(--green); opacity: 1; }

  [data-incognito="true"] {
    --bg-strip: #181224;
    --bg-toolbar: #241c35;
    --bg-bmbar: #1f172e;
    --bg-tab: #201830;
    --bg-tab-hover: #2c2142;
    --bg-tab-active: #241c35;
    --bg-input: #140f1f;
    --bg-popup: #211932;
    --bg-popup-hover: #30244a;
    --border: #3a2d54;
    --accent: #a855f7;
    --accent-soft: rgba(168, 85, 247, 0.22);
  }

  * { box-sizing: border-box; margin: 0; padding: 0; user-select: none; }
  html, body {
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: var(--bg-strip);
    color: var(--text);
    font-family: "Segoe UI", system-ui, -apple-system, sans-serif;
    font-size: 13px;
  }
  .chrome {
    display: flex;
    flex-direction: column;
    height: 100%;
    width: 100%;
    position: relative;
  }

  /* Row 1: Frameless Integrated Tab Strip + Window Controls */
  .tab-strip {
    height: 38px;
    display: flex;
    align-items: stretch;
    background: var(--bg-strip);
    flex-shrink: 0;
  }
  .tabs-scroll {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: flex-end;
    padding: 5px 4px 0 8px;
    gap: 3px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .tabs-scroll::-webkit-scrollbar { display: none; }

  .drag-spacer {
    flex: 1 0 36px;
    height: 100%;
    min-width: 36px;
  }

  .tab {
    height: 33px;
    min-width: 96px;
    max-width: 215px;
    flex: 1 1 160px;
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 0 7px 0 10px;
    border-radius: 8px 8px 0 0;
    background: var(--bg-tab);
    color: var(--text-muted);
    cursor: pointer;
    transition: background 0.12s ease, color 0.12s ease, opacity 0.12s ease;
    position: relative;
    flex-shrink: 0;
  }
  .tab:hover { background: var(--bg-tab-hover); color: var(--text); }
  .tab.active {
    background: var(--bg-tab-active);
    color: var(--text);
    font-weight: 500;
  }
  .tab.active::before {
    content: "";
    position: absolute;
    top: 0; left: 8px; right: 8px;
    height: 2px;
    border-radius: 2px;
    background: var(--accent);
  }
  .tab.sleeping { opacity: 0.68; }
  .tab.dragging { opacity: 0.4; }
  .tab.drag-over { box-shadow: inset 2px 0 0 var(--accent); }

  .tab.pinned {
    flex: 0 0 38px;
    min-width: 38px;
    max-width: 38px;
    padding: 0;
    justify-content: center;
    gap: 0;
  }
  .tab-pin-badge {
    width: 20px;
    height: 20px;
    border-radius: 5px;
    background: var(--accent-soft);
    color: var(--accent);
    font-size: 11px;
    font-weight: 700;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .tab-pin-dot {
    position: absolute;
    bottom: 4px;
    right: 5px;
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--accent);
  }

  .tab-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--text-muted);
    flex-shrink: 0;
  }
  .tab.active .tab-dot { background: var(--accent); }
  .tab.sleeping .tab-dot { background: #60a5fa; }

  .tab-spinner {
    width: 11px;
    height: 11px;
    border: 2px solid var(--border);
    border-top-color: var(--accent);
    border-radius: 50%;
    flex-shrink: 0;
    animation: oxide-spin 0.7s linear infinite;
  }
  @keyframes oxide-spin {
    to { transform: rotate(360deg); }
  }

  .tab-title {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 12.5px;
  }
  .tab-sleep-tag { font-size: 10px; opacity: 0.85; flex-shrink: 0; color: #60a5fa; }
  .tab-close {
    width: 20px;
    height: 20px;
    border: none;
    border-radius: 50%;
    background: transparent;
    color: var(--text-muted);
    font-size: 14px;
    line-height: 1;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .tab-close:hover { background: var(--hover-subtle); color: var(--text); }

  .new-tab-btn {
    width: 28px;
    height: 28px;
    margin: 0 2px 3px 2px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: var(--text-muted);
    font-size: 18px;
    line-height: 1;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .new-tab-btn:hover { background: var(--bg-tab-hover); color: var(--text); }

  /* Native-style Windows Window Controls */
  .win-controls {
    display: flex;
    align-items: stretch;
    flex-shrink: 0;
    height: 100%;
  }
  .win-btn {
    width: 46px;
    height: 100%;
    border: none;
    background: transparent;
    color: var(--text);
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: background 0.1s ease, color 0.1s ease;
  }
  .win-btn:hover { background: var(--hover-subtle); }
  .win-btn:active { background: var(--active-subtle); }
  .win-btn.close:hover { background: #e81123; color: #ffffff; }
  .win-btn.close:active { background: #c50f1f; color: #ffffff; }
  .win-btn svg { width: 10px; height: 10px; stroke: currentColor; fill: none; stroke-width: 1.2; }

  /* Row 2: Navigation & Smart Address Bar */
  .toolbar {
    height: 46px;
    background: var(--bg-toolbar);
    border-bottom: 1px solid var(--border);
    display: flex;
    align-items: center;
    padding: 0 8px;
    gap: 4px;
    position: relative;
    flex-shrink: 0;
  }
  .loading-bar {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 2px;
    overflow: hidden;
    pointer-events: none;
    opacity: 0;
    transition: opacity 0.15s ease;
  }
  .loading-bar.active { opacity: 1; }
  .loading-bar-inner {
    width: 35%;
    height: 100%;
    background: linear-gradient(90deg, transparent, var(--accent), #fbbf24, var(--accent), transparent);
    animation: oxide-load 1.15s ease-in-out infinite;
  }
  @keyframes oxide-load {
    0% { transform: translateX(-110%); }
    100% { transform: translateX(320%); }
  }

  .nav-btn {
    width: 30px;
    height: 30px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: var(--text);
    font-size: 14px;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .nav-btn:hover { background: var(--hover-subtle); }
  .nav-btn:active { background: var(--active-subtle); }
  .nav-btn.active { color: var(--accent); background: var(--accent-soft); }

  .url-wrap {
    flex: 1;
    height: 32px;
    background: var(--bg-input);
    border: 1px solid var(--border);
    border-radius: 16px;
    display: flex;
    align-items: center;
    padding: 0 8px 0 12px;
    gap: 8px;
    transition: border-color 0.15s ease;
    min-width: 120px;
  }
  .url-wrap:focus-within { border-color: var(--accent); }
  .url-icon { font-size: 12px; color: var(--text-muted); flex-shrink: 0; }
  .url-icon.secure { color: var(--green); }
  #url-input {
    flex: 1;
    background: transparent;
    border: none;
    outline: none;
    color: var(--text);
    font-size: 13px;
    user-select: text;
    min-width: 0;
  }
  #url-input::placeholder { color: var(--text-muted); }

  .star-btn {
    width: 24px;
    height: 24px;
    border: none;
    border-radius: 50%;
    background: transparent;
    color: var(--text-muted);
    font-size: 15px;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .star-btn:hover { background: var(--hover-subtle); color: var(--text); }
  .star-btn.bookmarked { color: var(--star); }

  .pill-btn {
    height: 28px;
    padding: 0 9px;
    border: 1px solid var(--border);
    border-radius: 14px;
    background: var(--bg-input);
    color: var(--text-muted);
    font-size: 11.5px;
    cursor: pointer;
    display: flex;
    align-items: center;
    gap: 4px;
    flex-shrink: 0;
    transition: all 0.12s ease;
  }
  .pill-btn:hover { border-color: var(--text-muted); color: var(--text); }
  .pill-btn.on {
    border-color: rgba(249, 115, 22, 0.55);
    background: var(--accent-soft);
    color: var(--text);
  }
  .pill-btn.paused {
    border-color: rgba(250, 204, 21, 0.55);
    background: rgba(250, 204, 21, 0.12);
    color: var(--star);
  }
  .pill-btn.incognito {
    border-color: rgba(168, 85, 247, 0.65);
    background: rgba(168, 85, 247, 0.22);
    color: #e9d5ff;
    font-weight: 600;
    cursor: default;
  }
  .pill-btn.hidden { display: none; }

  /* Row 3: Collapsible Bookmarks Bar */
  .bookmarks-bar {
    height: 30px;
    background: var(--bg-bmbar);
    border-bottom: 1px solid var(--border);
    display: flex;
    align-items: center;
    padding: 0 10px;
    gap: 4px;
    overflow-x: auto;
    scrollbar-width: none;
    flex-shrink: 0;
  }
  .bookmarks-bar::-webkit-scrollbar { display: none; }
  .bookmarks-bar.hidden { display: none; }
  .bm-item {
    height: 22px;
    max-width: 155px;
    padding: 0 9px;
    border-radius: 5px;
    background: transparent;
    color: var(--text-muted);
    font-size: 12px;
    cursor: pointer;
    display: flex;
    align-items: center;
    gap: 5px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    flex-shrink: 0;
    border: none;
  }
  .bm-item:hover { background: var(--hover-subtle); color: var(--text); }
  .bm-empty { color: var(--text-muted); opacity: 0.7; font-size: 11.5px; padding-left: 4px; }

  /* Row 4: Inline Find-in-Page Bar */
  .find-bar {
    height: 36px;
    background: var(--bg-toolbar);
    border-bottom: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: flex-end;
    padding: 0 12px;
    gap: 6px;
    flex-shrink: 0;
  }
  .find-bar.hidden { display: none; }
  .find-wrap {
    display: flex;
    align-items: center;
    gap: 6px;
    background: var(--bg-input);
    border: 1px solid var(--border);
    border-radius: 8px;
    padding: 0 8px;
    height: 26px;
    width: 280px;
  }
  .find-wrap:focus-within { border-color: var(--accent); }
  #find-input {
    flex: 1;
    border: none;
    outline: none;
    background: transparent;
    color: var(--text);
    font-size: 12.5px;
    user-select: text;
    min-width: 0;
  }
  .find-btn {
    width: 24px;
    height: 24px;
    border: none;
    border-radius: 5px;
    background: transparent;
    color: var(--text);
    font-size: 11px;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .find-btn:hover { background: var(--hover-subtle); }

  /* Overlay area for Dropdowns & Context Menus */
  .overlay-backdrop {
    flex: 1;
    width: 100%;
    background: rgba(0, 0, 0, 0.22);
    display: none;
  }
  .overlay-backdrop.open { display: block; }

  .ac-dropdown {
    position: fixed;
    background: var(--bg-popup);
    border: 1px solid var(--border);
    border-radius: 10px;
    box-shadow: var(--shadow);
    padding: 4px;
    z-index: 100;
    overflow: hidden;
  }
  .ac-dropdown.hidden { display: none; }
  .ac-item {
    height: 34px;
    padding: 0 10px;
    border-radius: 6px;
    display: flex;
    align-items: center;
    gap: 8px;
    cursor: pointer;
    color: var(--text);
    font-size: 12.5px;
  }
  .ac-item:hover, .ac-item.selected { background: var(--bg-popup-hover); }
  .ac-item.calc { background: var(--accent-soft); border: 1px solid rgba(249, 115, 22, 0.35); }
  .ac-item.calc .ac-title { font-weight: 700; color: var(--accent); max-width: 65%; }
  .tab.split { box-shadow: inset 0 -2px 0 #38bdf8; }
  .split-ctrl {
    display: inline-flex; align-items: center; gap: 2px; height: 28px; padding: 0 4px;
    border: 1px solid rgba(56, 189, 248, 0.55); border-radius: 14px;
    background: rgba(56, 189, 248, 0.14); flex-shrink: 0;
  }
  .split-ctrl.hidden { display: none; }
  .pill-btn.profile { border-color: rgba(56, 189, 248, 0.45); color: var(--text); }
  .qr-box { display: flex; flex-direction: column; align-items: center; gap: 8px; padding: 8px; }
  .qr-canvas-wrap { background: #ffffff; padding: 10px; border-radius: 8px; display: flex; }
  .qr-url { width: 100%; font-size: 11px; color: var(--text-muted); text-align: center; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ac-kind { font-size: 12px; width: 16px; text-align: center; flex-shrink: 0; color: var(--accent); }
  .ac-title {
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 45%;
  }
  .ac-sep { color: var(--text-muted); opacity: 0.5; }
  .ac-url {
    flex: 1;
    color: var(--text-muted);
    font-size: 11.5px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .ctx-menu {
    position: fixed;
    min-width: 205px;
    background: var(--bg-popup);
    border: 1px solid var(--border);
    border-radius: 9px;
    box-shadow: var(--shadow);
    padding: 4px;
    z-index: 120;
  }
  .ctx-menu.hidden { display: none; }
  .ctx-item {
    width: 100%;
    height: 28px;
    padding: 0 10px;
    border: none;
    border-radius: 5px;
    background: transparent;
    color: var(--text);
    font-size: 12.5px;
    text-align: left;
    cursor: pointer;
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .ctx-item:hover { background: var(--bg-popup-hover); }
  .ctx-item:disabled { opacity: 0.4; cursor: default; }
  .ctx-item:disabled:hover { background: transparent; }
  .ctx-item.danger:hover { background: rgba(239, 68, 68, 0.16); color: #f87171; }
  .ctx-divider { height: 1px; background: var(--border); margin: 4px 6px; }

  /* ---- Wave 2 ---- */
  button:focus-visible, .tab:focus-visible, .ac-item:focus-visible, .ctx-item:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
  .tab { animation: oxide-tab-in 0.16s ease; }
  @keyframes oxide-tab-in { from { opacity: 0; transform: translateY(4px); } to { opacity: 1; transform: none; } }
  .popup { animation: oxide-pop 0.12s ease; }
  @keyframes oxide-pop { from { opacity: 0; transform: translateY(-4px); } to { opacity: 1; transform: none; } }
  @media (prefers-reduced-motion: reduce) { * { animation: none !important; transition: none !important; } }

  .tab-group-bar { position: absolute; left: 8px; right: 8px; bottom: 0; height: 3px; border-radius: 2px; }
  .tab-audio {
    width: 18px; height: 18px; border: none; border-radius: 50%;
    background: transparent; color: var(--text-muted); font-size: 11px; cursor: pointer;
    display: flex; align-items: center; justify-content: center; flex-shrink: 0;
  }
  .tab-audio:hover { background: var(--hover-subtle); color: var(--text); }
  .tab-audio.playing { color: var(--accent); }

  .hover-card {
    position: fixed; top: 40px; width: 270px; padding: 10px 12px;
    background: var(--bg-popup); border: 1px solid var(--border); border-radius: 10px;
    box-shadow: var(--shadow); z-index: 90; pointer-events: none;
  }
  .hover-card.hidden { display: none; }
  .hc-title { font-weight: 600; font-size: 12.5px; margin-bottom: 3px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .hc-url { font-size: 11px; color: var(--text-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .hc-meta { font-size: 10.5px; color: #60a5fa; margin-top: 4px; }

  .popup {
    position: fixed; background: var(--bg-popup); border: 1px solid var(--border);
    border-radius: 10px; box-shadow: var(--shadow); padding: 6px; z-index: 130;
    font-size: 12.5px;
  }
  .popup.hidden { display: none; }
  .popup h4 { font-size: 11px; font-weight: 600; color: var(--text-muted); text-transform: uppercase; letter-spacing: .04em; padding: 6px 8px 4px; }
  .popup input[type=text], .popup input[type=password] {
    width: 100%; height: 28px; border: 1px solid var(--border); border-radius: 6px;
    background: var(--bg-input); color: var(--text); padding: 0 8px; outline: none; user-select: text; margin-bottom: 6px;
  }
  .popup input[type=text]:focus, .popup input[type=password]:focus { border-color: var(--accent); }
  .popup-row { display: flex; gap: 6px; align-items: center; padding: 2px 4px; }
  .popup-btn {
    height: 28px; padding: 0 12px; border: 1px solid var(--border); border-radius: 6px;
    background: var(--bg-input); color: var(--text); cursor: pointer; font-size: 12px;
  }
  .popup-btn:hover { border-color: var(--text-muted); }
  .popup-btn.primary { background: var(--accent); border-color: var(--accent); color: #fff; }
  .popup-btn.danger:hover { color: #f87171; border-color: #f87171; }
  .zoom-row { display: flex; align-items: center; justify-content: space-between; padding: 4px 10px; }
  .zoom-row .popup-btn { width: 30px; padding: 0; }
  .ctx-item .kbd { margin-left: auto; color: var(--text-muted); font-size: 11px; }
  .tabsearch-list { max-height: 260px; overflow-y: auto; }
  .dl-bar { width: 100%; height: 4px; border-radius: 2px; background: var(--border); overflow: hidden; margin-top: 4px; }
  .dl-bar > div { height: 100%; background: var(--accent); }
  .site-row { display: flex; justify-content: space-between; align-items: center; padding: 6px 8px; }
  .badge-dl { position: relative; }
  .badge-dl .dl-prog { position: absolute; left: 5px; right: 5px; bottom: 2px; height: 2px; background: var(--border); border-radius: 1px; overflow: hidden; }
  .badge-dl .dl-prog > div { height: 100%; background: var(--accent); }
  .badge-dl.hidden-prog .dl-prog { display: none; }

  .resize-left { position: fixed; top: 6px; left: 0; width: 3px; bottom: 0; z-index: 200; cursor: ew-resize; }
  .resize-right { position: fixed; top: 6px; right: 0; width: 3px; bottom: 0; z-index: 200; cursor: ew-resize; }
  .pal-item { display: flex; gap: 8px; align-items: center; }
  .pal-tag { margin-left: auto; font-size: 10.5px; color: var(--text-muted); }
  .ctx-item.selected { background: var(--bg-popup-hover); }
  .sp-tabs { display: flex; gap: 4px; padding: 2px 2px 6px; }
  .sp-tabs .popup-btn.on { background: var(--accent-soft); border-color: var(--accent); }
  .sp-list { max-height: 340px; overflow-y: auto; }
  .resize-top { position: fixed; top: 0; left: 6px; right: 6px; height: 3px; z-index: 200; cursor: ns-resize; }
  .resize-tl { position: fixed; top: 0; left: 0; width: 6px; height: 6px; z-index: 201; cursor: nwse-resize; }
  .resize-tr { position: fixed; top: 0; right: 0; width: 6px; height: 6px; z-index: 201; cursor: nesw-resize; }

  .strip-arrow {
    width: 22px; margin-top: 6px; height: 30px; border: none; border-radius: 6px; background: transparent;
    color: var(--text-muted); font-size: 18px; cursor: pointer; flex-shrink: 0;
  }
  .strip-arrow:hover { background: var(--hover-subtle); color: var(--text); }
  .strip-arrow.hidden { display: none; }
  .tabs-scroll.drop-target { box-shadow: inset 0 -2px 0 var(--accent); }
  .kw-chip {
    font-size: 10.5px; padding: 2px 8px; border-radius: 10px; flex-shrink: 0;
    background: var(--accent-soft); color: var(--accent); white-space: nowrap;
  }
  .kw-chip.hidden { display: none; }

  /* Narrow-window responsive layout */
  @media (max-width: 980px) { #btn-sleep, #btn-incognito, #btn-history { display: none; } }
  @media (max-width: 760px) { #btn-shield, #btn-bmbar, #btn-downloads, #btn-home { display: none; } .tab { min-width: 70px; } }
  @media (max-width: 560px) { #btn-zoom, #btn-forward, #badge-incognito { display: none; } .win-btn { width: 38px; } }
</style>
</head>
<body>
  <div class="chrome">
    <div class="tab-strip" id="tab-strip">
      <button class="strip-arrow hidden" id="strip-left" aria-label="Sekmeleri sola kaydır">&#8249;</button>
      <div class="tabs-scroll" id="tabs-scroll"></div>
      <button class="strip-arrow hidden" id="strip-right" aria-label="Sekmeleri sağa kaydır">&#8250;</button>
      <div class="win-controls" id="win-controls">
        <button class="win-btn" id="btn-win-min" title="Simge Durumuna Küçült">
          <svg viewBox="0 0 10 10"><line x1="0" y1="5" x2="10" y2="5"/></svg>
        </button>
        <button class="win-btn" id="btn-win-max" title="Ekranı Kapla">
          <svg id="icon-win-max" viewBox="0 0 10 10"><rect x="0.8" y="0.8" width="8.4" height="8.4"/></svg>
        </button>
        <button class="win-btn close" id="btn-win-close" title="Kapat">
          <svg viewBox="0 0 10 10"><line x1="1" y1="1" x2="9" y2="9"/><line x1="9" y1="1" x2="1" y2="9"/></svg>
        </button>
      </div>
    </div>

    <div class="toolbar" id="toolbar">
      <button class="nav-btn" id="btn-back" title="Geri (Alt+Sol)">&#8592;</button>
      <button class="nav-btn" id="btn-forward" title="İleri (Alt+Sağ)">&#8594;</button>
      <button class="nav-btn" id="btn-reload" title="Yenile (Ctrl+R)">&#8635;</button>
      <button class="nav-btn" id="btn-home" title="Ana Sayfa">&#8962;</button>

      <form class="url-wrap" id="url-form" autocomplete="off">
        <span class="url-icon" id="url-icon">&#128274;</span>
        <input id="url-input" type="text" spellcheck="false" placeholder="Adres gir veya web'de ara..." />
        <span class="kw-chip hidden" id="kw-chip" aria-live="polite"></span>
        <button type="button" class="star-btn" id="btn-passwords" aria-label="Şifre Kasası ve Otomatik Doldurma" title="Şifre Kasası & Otomatik Doldurma">&#128273;</button>
        <button type="button" class="star-btn" id="btn-qr" aria-label="QR Kod ile Paylaş" title="QR Kod ile Paylaş">&#9635;</button>
        <button type="button" class="star-btn" id="btn-star" title="Yer İmlerine Ekle/Çıkar (Ctrl+D)">&#9734;</button>
      </form>

      <span class="pill-btn incognito hidden" id="badge-incognito" title="Gizli Pencere - Geçmiş ve oturum kaydedilmez">&#128373; Gizli</span>
      <button class="pill-btn profile hidden" id="badge-profile" title="Aktif Profil (Ayarlar)"></button>
      <button class="pill-btn hidden" id="btn-zoom" title="Yakınlaştırmayı sıfırla (Ctrl+0)">100%</button>
      <button class="pill-btn" id="btn-vpn" title="Gömülü VPN — Tıkla: Hızlı VPN paneli">
        <span>&#127760;</span><span id="vpn-label">VPN</span>
      </button>
      <button class="pill-btn on" id="btn-shield" title="Sol tık: Reklam kalkanını aç/kapat · Sağ tık: Bu sitede duraklat/devam et">
        <span>&#128737;</span><span id="shield-label">Kalkan</span>
      </button>
      <button class="pill-btn" id="btn-sleep" title="Sol tık: RAM'i temizle & arka planı dondur (yeniden yüklemesiz) · Sağ tık: Arka planı derin uyut">
        <span>&#129504;</span><span id="sleep-label">RAM</span>
      </button>
      <span class="split-ctrl hidden" id="split-controls">
        <button class="find-btn" id="btn-split-swap" aria-label="Bölünmüş sekmeleri değiştir" title="Bölünmüş Sekmeleri Değiştir">&#8644;</button>
        <button class="find-btn" id="btn-split-close" aria-label="Bölünmüş görünümü kapat" title="Bölünmüş Görünümü Kapat">&#215;</button>
      </span>
      <button class="nav-btn hidden" id="btn-media" aria-label="Global Medya Merkezi" title="Global Medya Merkezi — Çalan sekmeleri kontrol et">&#127925;</button>
      <button class="nav-btn" id="btn-split" aria-label="Bölünmüş Görünüm" title="Bölünmüş Görünüm (Ctrl+Shift+S)">&#9707;</button>
      <button class="nav-btn" id="btn-readlist" aria-label="Okuma listesine ekle" title="Okuma listesine ekle">&#128214;</button>
      <button class="nav-btn" id="btn-sidepanel" aria-label="Yan panel" title="Yan panel (Yer imleri / Geçmiş / Okuma listesi)">&#9638;</button>
      <button class="nav-btn" id="btn-downloads" title="İndirilenler (Ctrl+J)">&#11015;</button>
      <button class="nav-btn" id="btn-history" title="Geçmiş (Ctrl+H)">&#128339;</button>
      <button class="nav-btn" id="btn-bmbar" title="Yer İmleri Çubuğu (Ctrl+Shift+B)">&#9733;</button>
      <button class="nav-btn" id="btn-incognito" title="Yeni Gizli Pencere (Ctrl+Shift+N)">&#128373;</button>
      <button class="nav-btn badge-dl hidden-prog" id="btn-dlpill" aria-label="İndirme durumu" title="İndirmeler" style="display:none">&#11015;<span class="dl-prog"><div id="dl-prog-fill" style="width:0%"></div></span></button>
      <button class="nav-btn" id="btn-settings" aria-label="Ayarlar" title="Ayarlar">&#9881;</button>
      <button class="nav-btn" id="btn-menu" aria-label="Menü" aria-haspopup="true" title="Menü">&#8942;</button>

      <div class="loading-bar" id="loading-bar"><div class="loading-bar-inner"></div></div>
    </div>

    <div class="bookmarks-bar" id="bookmarks-bar"></div>

    <div class="find-bar hidden" id="find-bar">
      <div class="find-wrap">
        <span style="font-size:12px;opacity:.7">&#128269;</span>
        <input id="find-input" type="text" placeholder="Sayfada bul..." spellcheck="false" />
      </div>
      <button class="find-btn" id="btn-find-prev" title="Önceki (Shift+Enter)">&#9650;</button>
      <button class="find-btn" id="btn-find-next" title="Sonraki (Enter)">&#9660;</button>
      <button class="find-btn" id="btn-find-close" title="Kapat (Esc)">&#215;</button>
    </div>

    <div class="overlay-backdrop" id="overlay-backdrop"></div>
  </div>

  <div class="ac-dropdown hidden" id="ac-dropdown"></div>
  <div class="ctx-menu hidden" id="tab-ctx-menu" role="menu"></div>
  <div class="hover-card hidden" id="hover-card"><div class="hc-title"></div><div class="hc-url"></div><div class="hc-meta"></div></div>
  <div class="popup hidden" id="popup" role="dialog"></div>
  <div class="resize-top" id="rs-top"></div><div class="resize-left" id="rs-left"></div><div class="resize-right" id="rs-right"></div><div class="resize-tl" id="rs-tl"></div><div class="resize-tr" id="rs-tr"></div>

<script>
  const send = (msg) => window.ipc.postMessage(JSON.stringify(msg));

  const tabStrip = document.getElementById("tab-strip");
  const tabsScroll = document.getElementById("tabs-scroll");
  const iconWinMax = document.getElementById("icon-win-max");
  const btnReload = document.getElementById("btn-reload");
  const urlForm = document.getElementById("url-form");
  const urlInput = document.getElementById("url-input");
  const urlIcon = document.getElementById("url-icon");
  const btnStar = document.getElementById("btn-star");
  const badgeIncognito = document.getElementById("badge-incognito");
  const btnZoom = document.getElementById("btn-zoom");
  const btnShield = document.getElementById("btn-shield");
  const shieldLabel = document.getElementById("shield-label");
  const sleepLabel = document.getElementById("sleep-label");
  const btnBmBar = document.getElementById("btn-bmbar");
  const bookmarksBar = document.getElementById("bookmarks-bar");
  const loadingBar = document.getElementById("loading-bar");
  const findBar = document.getElementById("find-bar");
  const findInput = document.getElementById("find-input");
  const overlayBackdrop = document.getElementById("overlay-backdrop");
  const acDropdown = document.getElementById("ac-dropdown");
  const ctxMenu = document.getElementById("tab-ctx-menu");

  let lastState = null;
  let draggedTabId = null;
  let acItems = [];
  let acSelectedIndex = -1;
  let acDebounce = null;
  let overlayOpen = false;
  let overlaySourceEl = null;
  let overlayBox = null;
  let oxActs = [];
  let oxInps = [];
  let findBarOpen = false;

  // --- Floating Overlay WebView Bridge (Zero page-push, zero black band!) ---
  function serializeOverlay(el) {
    oxActs = [];
    oxInps = [];
    const clickables = el.querySelectorAll("button, .ac-item, [data-ox-clickable='1']");
    clickables.forEach((node) => {
      if (node.disabled) {
        node.removeAttribute("data-ox-act");
        return;
      }
      const id = oxActs.length;
      oxActs.push(() => {
        if (typeof node.onclick === "function") node.onclick(new MouseEvent("click"));
        else node.click();
      });
      node.setAttribute("data-ox-act", String(id));
    });
    const inputs = el.querySelectorAll("input");
    inputs.forEach((inp) => {
      const id = oxInps.length;
      oxInps.push(inp);
      inp.setAttribute("data-ox-inp", String(id));
      inp.setAttribute("value", inp.value || "");
    });
    // Snapshot any <canvas> (e.g. QR code) as <img> so the floating overlay renders it identically
    const clone = el.cloneNode(true);
    const origCanvases = el.querySelectorAll("canvas");
    const cloneCanvases = clone.querySelectorAll("canvas");
    origCanvases.forEach((c, idx) => {
      try {
        const img = document.createElement("img");
        img.src = c.toDataURL("image/png");
        img.width = c.width;
        img.height = c.height;
        img.style.display = "block";
        if (cloneCanvases[idx]) cloneCanvases[idx].replaceWith(img);
      } catch (_) {}
    });
    return clone.innerHTML;
  }

  function measureOverlayHeight(el, width, maxH) {
    const prevCss = el.style.cssText;
    el.classList.remove("hidden");
    el.style.position = "fixed";
    el.style.left = "-9999px";
    el.style.top = "0px";
    el.style.width = width + "px";
    el.style.maxHeight = maxH + "px";
    el.style.visibility = "hidden";
    el.style.display = "block";
    const h = Math.max(44, Math.min(maxH, Math.ceil(el.scrollHeight) + 14));
    el.style.cssText = prevCss;
    el.classList.add("hidden");
    return h;
  }

  function showFloatingOverlay(el, x, y, width, maxHeight, focusInput) {
    const w = Math.max(160, Math.min(width, window.innerWidth - 12));
    const clampedX = Math.max(6, Math.min(x, window.innerWidth - w - 6));
    const clampedY = Math.max(36, y);
    const realH = measureOverlayHeight(el, w, maxHeight);
    const html = serializeOverlay(el);
    overlaySourceEl = el;
    overlayBox = { x: clampedX, y: clampedY, width: w, maxHeight };
    overlayOpen = true;
    send({
      type: "show_overlay",
      x: clampedX,
      y: clampedY,
      width: w,
      height: realH,
      html,
      focus_input: Boolean(focusInput),
    });
  }

  function refreshFloatingOverlay(keepInpId, keepVal) {
    if (!overlayOpen || !overlaySourceEl || !overlayBox) return;
    const realH = measureOverlayHeight(overlaySourceEl, overlayBox.width, overlayBox.maxHeight);
    const html = serializeOverlay(overlaySourceEl);
    send({
      type: "update_overlay_html",
      html,
      height: realH,
      keep_inp_id: typeof keepInpId === "number" ? keepInpId : null,
      keep_val: typeof keepVal === "string" ? keepVal : null,
    });
  }

  window.__oxTriggerAct = (id) => {
    const fn = oxActs[id];
    if (!fn) return;
    fn();
    if (overlayOpen && overlaySourceEl) {
      refreshFloatingOverlay();
    }
  };

  window.__oxTriggerInput = (id, val, key) => {
    const inp = oxInps[id];
    if (!inp) return;
    inp.value = val;
    inp.dispatchEvent(new Event("input", { bubbles: true }));
    if (key === "Enter" || key === "ArrowDown" || key === "ArrowUp") {
      inp.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true }));
    }
    if (overlayOpen && overlaySourceEl) {
      refreshFloatingOverlay(id, val);
    }
  };

  window.__oxCloseOverlay = () => {
    closeAllPopups();
  };

  function closeAllPopups() {
    acDropdown.classList.add("hidden");
    acItems = [];
    acSelectedIndex = -1;
    ctxMenu.classList.add("hidden");
    document.getElementById("popup").classList.add("hidden");
    document.getElementById("hover-card").classList.add("hidden");
    overlaySourceEl = null;
    overlayBox = null;
    oxActs = [];
    oxInps = [];
    if (overlayOpen) {
      overlayOpen = false;
      send({ type: "close_overlay" });
    }
  }

  document.addEventListener("mousedown", (e) => {
    if (!overlayOpen) return;
    if (e.target.closest("#url-form")) return;
    if (e.target.closest("#btn-menu, #btn-vpn, #btn-media, #btn-passwords, #btn-dlpill, #btn-downloads, #btn-star, #url-icon, #btn-qr, #btn-sidepanel")) return;
    closeAllPopups();
  });

  // --- GX Web Audio UI & Mechanical Keyboard Sound Synthesizer ---
  let gxAudioCtx = null;
  function playGxSound(kind) {
    if (!lastState || !lastState.gx_sounds_enabled) return;
    try {
      const AC = window.AudioContext || window.webkitAudioContext;
      if (!AC) return;
      if (!gxAudioCtx) gxAudioCtx = new AC();
      if (gxAudioCtx.state === "suspended") gxAudioCtx.resume();
      const vol = Math.max(0.02, Math.min(1.0, (lastState.gx_sound_volume || 55) / 100)) * 0.14;
      const now = gxAudioCtx.currentTime;
      const osc = gxAudioCtx.createOscillator();
      const gain = gxAudioCtx.createGain();
      if (kind === "key") {
        osc.type = "triangle";
        osc.frequency.setValueAtTime(520 + Math.random() * 140, now);
        osc.frequency.exponentialRampToValueAtTime(140, now + 0.032);
        gain.gain.setValueAtTime(vol, now);
        gain.gain.exponentialRampToValueAtTime(0.0001, now + 0.035);
        osc.connect(gain); gain.connect(gxAudioCtx.destination);
        osc.start(now); osc.stop(now + 0.038);
      } else if (kind === "tab") {
        osc.type = "sine";
        osc.frequency.setValueAtTime(360, now);
        osc.frequency.exponentialRampToValueAtTime(640, now + 0.07);
        gain.gain.setValueAtTime(vol * 0.9, now);
        gain.gain.exponentialRampToValueAtTime(0.0001, now + 0.08);
        osc.connect(gain); gain.connect(gxAudioCtx.destination);
        osc.start(now); osc.stop(now + 0.085);
      } else {
        osc.type = "sine";
        osc.frequency.setValueAtTime(480, now);
        osc.frequency.exponentialRampToValueAtTime(240, now + 0.04);
        gain.gain.setValueAtTime(vol * 0.75, now);
        gain.gain.exponentialRampToValueAtTime(0.0001, now + 0.045);
        osc.connect(gain); gain.connect(gxAudioCtx.destination);
        osc.start(now); osc.stop(now + 0.05);
      }
    } catch (_) {}
  }
  document.addEventListener("click", (e) => {
    if (e.target.closest(".tab")) playGxSound("tab");
    else if (e.target.closest("button")) playGxSound("click");
  });
  urlInput.addEventListener("keydown", (e) => {
    if (e.key.length === 1 || e.key === "Backspace" || e.key === "Enter") playGxSound("key");
  });

  // --- Frameless Titlebar Drag & Window Controls ---
  tabStrip.addEventListener("mousedown", (e) => {
    if (e.button !== 0) return;
    if (e.target.closest(".tab, .new-tab-btn, .win-btn, .strip-arrow")) return;
    closeAllPopups();
    if (e.detail === 1) {
      send({ type: "drag_window" });
    }
  });
  tabStrip.addEventListener("dblclick", (e) => {
    if (e.target.closest(".tab, .new-tab-btn, .win-btn, .strip-arrow")) return;
    send({ type: "toggle_maximize" });
  });

  document.getElementById("btn-win-min").onclick = () => send({ type: "window_minimize" });
  document.getElementById("btn-win-max").onclick = () => send({ type: "toggle_maximize" });
  document.getElementById("btn-win-close").onclick = () => send({ type: "window_close" });

  // --- Toolbar Actions ---
  document.getElementById("btn-back").onclick = () => send({ type: "back" });
  document.getElementById("btn-forward").onclick = () => send({ type: "forward" });
  btnReload.onclick = () => send({ type: "reload" });
  document.getElementById("btn-home").onclick = () => send({ type: "navigate", url: "oxide://home" });
  btnZoom.onclick = () => send({ type: "zoom_reset" });
  btnShield.onclick = () => send({ type: "toggle_adblock" });
  btnShield.addEventListener("contextmenu", (e) => {
    e.preventDefault();
    send({ type: "toggle_site_whitelist", host: null });
  });
  const btnSleep = document.getElementById("btn-sleep");
  btnSleep.onclick = () => send({ type: "optimize_memory" });
  btnSleep.addEventListener("contextmenu", (e) => {
    e.preventDefault();
    send({ type: "hibernate_inactive" });
  });
  document.getElementById("btn-downloads").onclick = () => send({ type: "navigate", url: "oxide://downloads" });
  document.getElementById("btn-history").onclick = () => send({ type: "navigate", url: "oxide://history" });
  btnBmBar.onclick = () => send({ type: "toggle_bookmarks_bar" });
  document.getElementById("btn-incognito").onclick = () => send({ type: "new_incognito_window" });
  document.getElementById("btn-settings").onclick = () => send({ type: "navigate", url: "oxide://settings" });

  // --- Smart Address Bar & Autocomplete ---
  urlForm.addEventListener("submit", (e) => {
    e.preventDefault();
    if (acSelectedIndex >= 0 && acSelectedIndex < acItems.length) {
      const picked = acItems[acSelectedIndex];
      if (picked.kind === "calc") {
        try { navigator.clipboard.writeText(picked.url); } catch (_) {}
        urlInput.value = picked.url;
        closeAllPopups();
        return;
      }
      send({ type: "navigate", url: picked.url });
    } else {
      send({ type: "navigate", url: urlInput.value });
    }
    closeAllPopups();
    urlInput.blur();
  });

  urlInput.addEventListener("focus", () => {
    setTimeout(() => urlInput.select(), 0);
  });

  urlInput.addEventListener("input", () => {
    clearTimeout(acDebounce);
    const q = urlInput.value.trim();
    if (!q) {
      closeAllPopups();
      return;
    }
    acDebounce = setTimeout(() => {
      send({ type: "query_suggestions", query: q });
    }, 60);
  });

  urlInput.addEventListener("keydown", (e) => {
    if (!(overlayOpen && overlaySourceEl === acDropdown) || acItems.length === 0) {
      if (e.key === "Escape") {
        urlInput.blur();
      }
      return;
    }
    if (e.key === "ArrowDown") {
      e.preventDefault();
      acSelectedIndex = (acSelectedIndex + 1) % acItems.length;
      renderAutocompleteSelection();
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      acSelectedIndex = acSelectedIndex <= 0 ? acItems.length - 1 : acSelectedIndex - 1;
      renderAutocompleteSelection();
    } else if (e.key === "Escape") {
      e.preventDefault();
      closeAllPopups();
    }
  });

  urlInput.addEventListener("blur", () => {
    setTimeout(() => {
      if (document.activeElement !== urlInput) {
        if (overlayOpen && overlaySourceEl === acDropdown) {
          closeAllPopups();
        }
      }
    }, 150);
  });

  function renderAutocompleteSelection() {
    const nodes = acDropdown.querySelectorAll(".ac-item");
    nodes.forEach((n, idx) => {
      n.classList.toggle("selected", idx === acSelectedIndex);
    });
    if (overlayOpen && overlaySourceEl === acDropdown) {
      refreshFloatingOverlay();
    }
  }

  window.oxideSuggestions = (items) => {
    if (document.activeElement !== urlInput || !Array.isArray(items) || items.length === 0) {
      if (overlayOpen && overlaySourceEl === acDropdown) {
        closeAllPopups();
      }
      return;
    }
    ctxMenu.classList.add("hidden");
    acItems = items.slice(0, 7);
    acSelectedIndex = -1;
    acDropdown.innerHTML = "";

    acItems.forEach((item, idx) => {
      const isCalc = item.kind === "calc";
      const row = document.createElement("div");
      row.className = "ac-item" + (isCalc ? " calc" : "");

      const kind = document.createElement("span");
      kind.className = "ac-kind";
      kind.textContent = isCalc ? "🧮" : item.kind === "bookmark" ? "★" : item.kind === "history" ? "🕒" : "🔍";
      row.appendChild(kind);

      const title = document.createElement("span");
      title.className = "ac-title";
      title.textContent = item.title || item.url;
      row.appendChild(title);

      const sep = document.createElement("span");
      sep.className = "ac-sep";
      sep.textContent = "—";
      row.appendChild(sep);

      const url = document.createElement("span");
      url.className = "ac-url";
      url.textContent = isCalc ? "Panoya kopyalamak için tıkla" : item.url;
      row.appendChild(url);

      row.onclick = () => {
        if (isCalc) {
          try { navigator.clipboard.writeText(item.url); } catch (_) {}
          urlInput.value = item.url;
          closeAllPopups();
          return;
        }
        send({ type: "navigate", url: item.url });
        closeAllPopups();
        urlInput.blur();
      };

      acDropdown.appendChild(row);
    });

    const rect = urlForm.getBoundingClientRect();
    const neededH = Math.min(280, acItems.length * 36 + 16);
    showFloatingOverlay(acDropdown, rect.left, rect.bottom + 4, rect.width, neededH, false);
  };

  // --- Find in Page Bar ---
  function openFindBar() {
    closeAllPopups();
    findBarOpen = true;
    findBar.classList.remove("hidden");
    send({ type: "toggle_find_bar", open: true });
    setTimeout(() => {
      findInput.focus();
      findInput.select();
    }, 10);
  }

  function closeFindBar() {
    if (!findBarOpen) return;
    findBarOpen = false;
    findBar.classList.add("hidden");
    send({ type: "find_clear" });
    send({ type: "toggle_find_bar", open: false });
  }

  findInput.addEventListener("input", () => {
    const q = findInput.value;
    if (q) {
      send({ type: "find_in_page", query: q, backwards: false });
    } else {
      send({ type: "find_clear" });
    }
  });

  findInput.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      if (findInput.value) {
        send({ type: "find_in_page", query: findInput.value, backwards: e.shiftKey });
      }
    } else if (e.key === "Escape") {
      e.preventDefault();
      closeFindBar();
    }
  });

  document.getElementById("btn-find-prev").onclick = () => {
    if (findInput.value) send({ type: "find_in_page", query: findInput.value, backwards: true });
  };
  document.getElementById("btn-find-next").onclick = () => {
    if (findInput.value) send({ type: "find_in_page", query: findInput.value, backwards: false });
  };
  document.getElementById("btn-find-close").onclick = () => closeFindBar();

  // --- Tab Context Menu ---
  function openTabContextMenu(tab, clientX) {
    acDropdown.classList.add("hidden");
    ctxMenu.innerHTML = "";

    const isActive = lastState && tab.id === lastState.active_id;
    const items = [
      { label: "↻  Yenile", action: () => send({ type: "reload_tab", id: tab.id }) },
      { label: "⧉  Çoğalt", action: () => send({ type: "duplicate_tab", id: tab.id }) },
      { label: "◫  Yan Yana Aç", disabled: isActive, action: () => send({ type: "toggle_split_view", id: tab.id }) },
      { label: tab.pinned ? "📌  Sabitlemeyi Kaldır" : "📌  Sabitle", action: () => send({ type: "toggle_pin_tab", id: tab.id }) },
      { label: "🌙  Uyut", disabled: isActive || tab.sleeping, action: () => send({ type: "hibernate_tab", id: tab.id }) },
      { label: tab.muted ? "🔊  Sesi Aç" : "🔇  Sessize Al", action: () => send({ type: "toggle_mute_tab", id: tab.id }) },
      { label: tab.group_id ? "▭  Gruptan Çıkar" : "▭  Gruba Ekle (Mavi)", action: () => tab.group_id ? send({ type: "ungroup_tab", id: tab.id }) : send({ type: "group_tab", id: tab.id, color: "blue" }) },
      { label: "▭  Grup Rengi: Yeşil", action: () => send({ type: "group_tab", id: tab.id, color: "green" }) },
      { label: "▭  Grup Rengi: Kırmızı", action: () => send({ type: "group_tab", id: tab.id, color: "red" }) },
      { label: "▭  Grup Rengi: Sarı", action: () => send({ type: "group_tab", id: tab.id, color: "yellow" }) },
      { divider: true },
      { label: "Diğer Sekmeleri Kapat", action: () => send({ type: "close_other_tabs", id: tab.id }) },
      { label: "Sağdaki Sekmeleri Kapat", action: () => send({ type: "close_tabs_to_right", id: tab.id }) },
      { label: "×  Kapat", danger: true, action: () => send({ type: "close_tab", id: tab.id }) },
    ];

    items.forEach((it) => {
      if (it.divider) {
        const div = document.createElement("div");
        div.className = "ctx-divider";
        ctxMenu.appendChild(div);
        return;
      }
      const btn = document.createElement("button");
      btn.className = "ctx-item" + (it.danger ? " danger" : "");
      btn.textContent = it.label;
      if (it.disabled) btn.disabled = true;
      btn.onclick = () => {
        closeAllPopups();
        if (!it.disabled) it.action();
      };
      ctxMenu.appendChild(btn);
    });

    const left = Math.max(6, Math.min(clientX, window.innerWidth - 220));
    showFloatingOverlay(ctxMenu, left, 38, 215, 420, false);
  }

  // --- Global Keyboard Shortcuts (Chrome WebView) ---
  window.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      if (overlayOpen) { e.preventDefault(); closeAllPopups(); return; }
      if (findBarOpen) { e.preventDefault(); closeFindBar(); return; }
    }
    if (e.key === "F5") { e.preventDefault(); send({ type: "reload" }); return; }
    if (e.key === "F11") { e.preventDefault(); send({ type: "toggle_fullscreen" }); return; }
    if (e.key === "F12") { e.preventDefault(); send({ type: "open_devtools" }); return; }

    if (e.ctrlKey && !e.altKey) {
      const k = e.key.toLowerCase();
      if (k === "t" && e.shiftKey) { e.preventDefault(); send({ type: "reopen_closed_tab" }); }
      else if (k === "n" && e.shiftKey) { e.preventDefault(); send({ type: "new_incognito_window" }); }
      else if (k === "i" && e.shiftKey) { e.preventDefault(); send({ type: "open_devtools" }); }
      else if (k === "b" && e.shiftKey) { e.preventDefault(); send({ type: "toggle_bookmarks_bar" }); }
      else if (k === "t") { e.preventDefault(); send({ type: "new_tab", url: null }); }
      else if (k === "w") { e.preventDefault(); send({ type: "close_active_tab" }); }
      else if (k === "l") { e.preventDefault(); urlInput.focus(); urlInput.select(); }
      else if (k === "r") { e.preventDefault(); send({ type: "reload" }); }
      else if (k === "h") { e.preventDefault(); send({ type: "navigate", url: "oxide://history" }); }
      else if (k === "j") { e.preventDefault(); send({ type: "navigate", url: "oxide://downloads" }); }
      else if (k === "d") { e.preventDefault(); onStarClick(); }
      else if (k === "f") { e.preventDefault(); openFindBar(); }
      else if (k === "a" && e.shiftKey) { e.preventDefault(); openTabSearch(); }
      else if (e.code === "Space" && e.shiftKey) { e.preventDefault(); send({ type: "toggle_panic" }); }
      else if (k === "x" && e.shiftKey) { e.preventDefault(); send({ type: "toggle_gx_sidebar" }); }
      else if (k === "p" && !e.shiftKey) { e.preventDefault(); send({ type: "print_page" }); }
      else if (k === "=" || k === "+") { e.preventDefault(); send({ type: "zoom_in" }); }
      else if (k === "-") { e.preventDefault(); send({ type: "zoom_out" }); }
      else if (k === "0") { e.preventDefault(); send({ type: "zoom_reset" }); }
      else if (e.key === "Tab") {
        e.preventDefault();
        send({ type: e.shiftKey ? "prev_tab" : "next_tab" });
      } else if (k >= "1" && k <= "9") {
        e.preventDefault();
        send({ type: "select_tab_index", index: parseInt(k, 10) - 1 });
      }
    } else if (e.altKey && e.key === "ArrowLeft") {
      e.preventDefault(); send({ type: "back" });
    } else if (e.altKey && e.key === "ArrowRight") {
      e.preventDefault(); send({ type: "forward" });
    }
  });

  // --- Host-Callable Entry Points ---
  window.oxideFocusAddress = () => {
    urlInput.focus();
    urlInput.select();
  };

  window.oxideOpenFind = () => {
    openFindBar();
  };

  window.oxideUpdate = (state) => {
    lastState = state;

    // Theme & Incognito
    const theme = state.theme || "dark";
    document.documentElement.setAttribute("data-theme", theme);
    document.documentElement.setAttribute("data-incognito", state.incognito ? "true" : "false");
    badgeIncognito.classList.toggle("hidden", !state.incognito);

    // Maximize / Restore window control icon
    if (state.is_maximized) {
      iconWinMax.innerHTML = '<rect x="0.8" y="2.4" width="6.8" height="6.8"/><polyline points="2.6,2.4 2.6,0.8 9.2,0.8 9.2,7.4 7.6,7.4"/>';
      document.getElementById("btn-win-max").title = "Geri Yükle";
    } else {
      iconWinMax.innerHTML = '<rect x="0.8" y="0.8" width="8.4" height="8.4"/>';
      document.getElementById("btn-win-max").title = "Ekranı Kapla";
    }

    // Loading state
    const isLoading = Boolean(state.active_loading);
    loadingBar.classList.toggle("active", isLoading);
    btnReload.textContent = isLoading ? "✕" : "↻";
    btnReload.title = isLoading ? "Yenile / Durdur" : "Yenile (Ctrl+R)";

    // Sync find bar if host controls it
    if (typeof state.find_bar_open === "boolean" && state.find_bar_open !== findBarOpen) {
      findBarOpen = state.find_bar_open;
      findBar.classList.toggle("hidden", !findBarOpen);
    }

    // Tabs rendering
    tabsScroll.innerHTML = "";
    let awakeCount = 0;
    let sleepingCount = 0;

    state.tabs.forEach((tab) => {
      if (tab.sleeping) sleepingCount++; else awakeCount++;

      const el = document.createElement("div");
      el.className = "tab"
        + (tab.id === state.active_id ? " active" : "")
        + (state.split_tab_id && tab.id === state.split_tab_id ? " split" : "")
        + (tab.sleeping ? " sleeping" : "")
        + (tab.pinned ? " pinned" : "");
      el.draggable = true;
      el.title = (tab.title || "Yeni Sekme")
        + (tab.pinned ? " [Sabit]" : "")
        + (tab.sleeping ? " (Derin uyku - RAM serbest)" : tab.suspended ? " (Donduruldu - düşük RAM, yeniden yüklemesiz)" : "")
        + "\n" + tab.url;

      el.addEventListener("mousedown", (e) => {
        if (e.button === 1) {
          e.preventDefault();
          send({ type: "close_tab", id: tab.id });
        } else if (e.button === 0 && !e.target.classList.contains("tab-close")) {
          closeAllPopups();
          send({ type: "select_tab", id: tab.id });
        }
      });

      el.addEventListener("contextmenu", (e) => {
        e.preventDefault();
        showHoverCard(null);
        openTabContextMenu(tab, e.clientX);
      });
      el.setAttribute("role", "tab");
      el.setAttribute("aria-selected", tab.id === state.active_id ? "true" : "false");
      el.setAttribute("aria-label", tab.title || "Yeni Sekme");
      el.tabIndex = 0;
      el.addEventListener("mouseenter", () => showHoverCard(tab, el));
      el.addEventListener("mouseleave", () => showHoverCard(null));
      if (tab.group_id && tab.group_color) {
        const gb = document.createElement("span");
        gb.className = "tab-group-bar";
        gb.style.background = groupColor(tab.group_color);
        el.appendChild(gb);
      }

      // Drag-and-drop tab reordering
      el.addEventListener("dragstart", (e) => {
        draggedTabId = tab.id;
        e.dataTransfer.effectAllowed = "move";
        e.dataTransfer.setData("text/plain", String(tab.id));
        el.classList.add("dragging");
      });
      el.addEventListener("dragover", (e) => {
        if (draggedTabId !== null && draggedTabId !== tab.id) {
          e.preventDefault();
          e.dataTransfer.dropEffect = "move";
          el.classList.add("drag-over");
        }
      });
      el.addEventListener("dragleave", () => {
        el.classList.remove("drag-over");
      });
      el.addEventListener("drop", (e) => {
        e.preventDefault();
        el.classList.remove("drag-over");
        if (draggedTabId !== null && draggedTabId !== tab.id) {
          send({ type: "move_tab", from_id: draggedTabId, to_id: tab.id });
        }
        draggedTabId = null;
      });
      el.addEventListener("dragend", () => {
        draggedTabId = null;
        el.classList.remove("dragging");
      });

      if (tab.pinned) {
        const badge = document.createElement("span");
        badge.className = "tab-pin-badge";
        if (tab.is_loading) {
          const sp = document.createElement("span");
          sp.className = "tab-spinner";
          badge.appendChild(sp);
        } else {
          const ch = (tab.title || "O").trim().charAt(0).toUpperCase() || "O";
          badge.textContent = tab.url.startsWith("oxide://") ? "⚡" : ch;
        }
        el.appendChild(badge);

        const pinDot = document.createElement("span");
        pinDot.className = "tab-pin-dot";
        el.appendChild(pinDot);
      } else {
        if (tab.is_loading) {
          const sp = document.createElement("span");
          sp.className = "tab-spinner";
          el.appendChild(sp);
        } else {
          const dot = document.createElement("span");
          dot.className = "tab-dot";
          el.appendChild(dot);
        }

        const title = document.createElement("span");
        title.className = "tab-title";
        title.textContent = tab.title || "Yeni Sekme";
        el.appendChild(title);

        if (tab.playing_audio || tab.muted) {
          const au = document.createElement("button");
          au.className = "tab-audio" + (tab.playing_audio && !tab.muted ? " playing" : "");
          au.textContent = tab.muted ? "🔇" : "🔊";
          au.title = tab.muted ? "Sesi aç" : "Sessize al";
          au.setAttribute("aria-label", au.title);
          au.onclick = (e) => { e.stopPropagation(); send({ type: "toggle_mute_tab", id: tab.id }); };
          au.addEventListener("mousedown", (e) => e.stopPropagation());
          el.appendChild(au);
        }

        if (tab.sleeping) {
          const zzz = document.createElement("span");
          zzz.className = "tab-sleep-tag";
          zzz.textContent = "zzZ";
          el.appendChild(zzz);
        } else if (tab.suspended) {
          const frz = document.createElement("span");
          frz.className = "tab-sleep-tag";
          frz.textContent = "❄";
          frz.title = "Donduruldu (düşük RAM · yeniden yüklemesiz)";
          el.appendChild(frz);
        }

        const close = document.createElement("button");
        close.className = "tab-close";
        close.textContent = "×";
        close.title = "Sekmeyi kapat (Ctrl+W)";
        close.onclick = (e) => {
          e.stopPropagation();
          send({ type: "close_tab", id: tab.id });
        };
        el.appendChild(close);
      }

      tabsScroll.appendChild(el);
    });

    const addBtn = document.createElement("button");
    addBtn.className = "new-tab-btn";
    addBtn.textContent = "+";
    addBtn.title = "Yeni Sekme (Ctrl+T)";
    addBtn.onclick = () => send({ type: "new_tab", url: null });
    tabsScroll.appendChild(addBtn);

    const dragSpacer = document.createElement("div");
    dragSpacer.className = "drag-spacer";
    tabsScroll.appendChild(dragSpacer);

    // Address bar
    if (document.activeElement !== urlInput) {
      const displayUrl = state.active_url === "oxide://home" ? "" : state.active_url;
      urlInput.value = displayUrl;
    }

    if (state.active_url.startsWith("https://")) {
      urlIcon.textContent = "🔒";
      urlIcon.className = "url-icon secure";
    } else if (state.active_url.startsWith("oxide://")) {
      urlIcon.textContent = "⚡";
      urlIcon.className = "url-icon";
    } else {
      urlIcon.textContent = "🌐";
      urlIcon.className = "url-icon";
    }

    btnStar.className = "star-btn" + (state.active_bookmarked ? " bookmarked" : "");
    btnStar.textContent = state.active_bookmarked ? "★" : "☆";
    btnStar.style.visibility = state.active_url.startsWith("oxide://") ? "hidden" : "visible";

    // Zoom pill
    const zoomPct = Math.round(state.active_zoom * 100);
    if (zoomPct !== 100) {
      btnZoom.classList.remove("hidden");
      btnZoom.textContent = zoomPct + "%";
    } else {
      btnZoom.classList.add("hidden");
    }

    // Ad-Shield pill (with per-site pause state)
    if (!state.adblock_enabled) {
      btnShield.className = "pill-btn";
      shieldLabel.textContent = "Kapalı";
    } else if (state.site_whitelisted) {
      btnShield.className = "pill-btn paused";
      shieldLabel.textContent = "Duraklatıldı";
    } else {
      btnShield.className = "pill-btn on";
      shieldLabel.textContent = state.blocked_count > 0
        ? `Kalkan (${state.blocked_count})`
        : "Kalkan";
    }

    // Live RAM & Memory Optimizer pill
    const ramMb = state.ram_mb || 0;
    const ramText = ramMb >= 1024 ? (ramMb / 1024).toFixed(1) + " GB" : ramMb + " MB";
    sleepLabel.textContent = ramMb > 0
      ? (sleepingCount > 0 ? `${ramText} · ${sleepingCount}🌙` : ramText)
      : (sleepingCount > 0 ? `Uyut (${sleepingCount})` : `Uyut (${awakeCount})`);

    // Bookmarks bar
    btnBmBar.className = "nav-btn" + (state.show_bookmarks_bar ? " active" : "");
    bookmarksBar.className = "bookmarks-bar" + (state.show_bookmarks_bar ? "" : " hidden");
    bookmarksBar.innerHTML = "";
    if (state.bookmarks.length === 0) {
      const empty = document.createElement("span");
      empty.className = "bm-empty";
      empty.textContent = "Yer imi eklemek için adres çubuğundaki ☆ simgesine tıkla";
      bookmarksBar.appendChild(empty);
    } else {
      state.bookmarks.forEach((bm) => {
        const b = document.createElement("button");
        b.className = "bm-item";
        b.textContent = bm.title;
        b.title = bm.title + "\n" + bm.url + "\n(Orta tık: yeni sekme · Sağ tık: sil)";
        b.addEventListener("mousedown", (e) => {
          if (e.button === 1) {
            e.preventDefault();
            send({ type: "new_tab", url: bm.url });
          } else if (e.button === 0) {
            send({ type: "navigate", url: bm.url });
          }
        });
        b.addEventListener("contextmenu", (e) => {
          e.preventDefault();
          send({ type: "remove_bookmark", url: bm.url });
        });
        bookmarksBar.appendChild(b);
      });
    }
  };

  send({ type: "chrome_ready" });
</script>
<script>
  // ---- Wave 2 helpers ----
  const popupEl = document.getElementById("popup");
  const hoverCard = document.getElementById("hover-card");
  let hoverTimer = null;

  function groupColor(c) {
    return ({ blue: "#3b82f6", green: "#22c55e", red: "#ef4444", yellow: "#eab308", purple: "#a855f7", orange: "#f97316" })[c] || c;
  }

  function showHoverCard(tab, el) {
    clearTimeout(hoverTimer);
    hoverCard.classList.add("hidden");
    if (!tab || overlayOpen || draggedTabId !== null) return;
    hoverTimer = setTimeout(() => {
      hoverCard.children[0].textContent = tab.title || "Yeni Sekme";
      hoverCard.children[1].textContent = tab.url;
      hoverCard.children[2].textContent = (tab.sleeping ? "💤 Derin uyku · " : tab.suspended ? "❄ Donduruldu (düşük RAM) · " : "") + (tab.playing_audio ? "🔊 Ses çalıyor · " : "") + (tab.pinned ? "📌 Sabit" : "");
      const r = el.getBoundingClientRect();
      hoverCard.style.left = Math.max(6, Math.min(r.left, window.innerWidth - 280)) + "px";
      hoverCard.classList.remove("hidden");
    }, 450);
  }

  function openPopup(build, left, top, width, height) {
    closeAllPopups();
    popupEl.innerHTML = "";
    build(popupEl);
    const hasInput = Boolean(popupEl.querySelector("input"));
    showFloatingOverlay(popupEl, left, top, width, Math.max(height, 460), hasInput);
  }

  function menuItem(label, kbd, fn, cls) {
    const b = document.createElement("button");
    b.className = "ctx-item" + (cls ? " " + cls : "");
    b.setAttribute("role", "menuitem");
    b.textContent = label;
    if (kbd) { const k = document.createElement("span"); k.className = "kbd"; k.textContent = kbd; b.appendChild(k); }
    b.onclick = () => { closeAllPopups(); fn(); };
    return b;
  }
  const divider = () => { const d = document.createElement("div"); d.className = "ctx-divider"; return d; };
  const nav = (u) => () => send({ type: "navigate", url: u });

  // (4) Main menu
  document.getElementById("btn-menu").onclick = (e) => {
    e.stopPropagation();
    const st = lastState || {};
    const recent = (st.recent_closed || []).slice(0, 5);
    openPopup((p) => {
      p.appendChild(menuItem("Yeni Sekme", "Ctrl+T", () => send({ type: "new_tab", url: null })));
      p.appendChild(menuItem("Yeni Gizli Pencere", "Ctrl+Shift+N", () => send({ type: "new_incognito_window" })));
      p.appendChild(divider());
      const z = document.createElement("div"); z.className = "zoom-row";
      const zl = document.createElement("span"); zl.textContent = "Yakınlaştırma";
      const zm = document.createElement("button"); zm.className = "popup-btn"; zm.textContent = "−"; zm.setAttribute("aria-label", "Uzaklaştır"); zm.onclick = () => send({ type: "zoom_out" });
      const zv = document.createElement("button"); zv.className = "popup-btn"; zv.style.width = "54px"; zv.textContent = Math.round((st.active_zoom || 1) * 100) + "%"; zv.onclick = () => { send({ type: "zoom_reset" }); zv.textContent = "100%"; };
      const zp = document.createElement("button"); zp.className = "popup-btn"; zp.textContent = "+"; zp.setAttribute("aria-label", "Yakınlaştır"); zp.onclick = () => send({ type: "zoom_in" });
      z.append(zl, zm, zv, zp); p.appendChild(z);
      p.appendChild(divider());
      p.appendChild(menuItem("Geçmiş", "Ctrl+H", nav("oxide://history")));
      p.appendChild(menuItem("Yer İmleri", "", nav("oxide://bookmarks")));
      p.appendChild(menuItem("Şifre Kasası", "", nav("oxide://passwords")));
      p.appendChild(menuItem("İndirilenler", "Ctrl+J", nav("oxide://downloads")));
      p.appendChild(menuItem("Performans", "", nav("oxide://performance")));
      p.appendChild(menuItem("RAM'i Şimdi Boşalt (Trim + Dondur)", "", () => send({ type: "optimize_memory" })));
      p.appendChild(menuItem("Kısayollar", "", nav("oxide://shortcuts")));
      p.appendChild(menuItem("Ayarlar", "", nav("oxide://settings")));
      p.appendChild(divider());
      p.appendChild(menuItem("Sayfada Bul", "Ctrl+F", () => openFindBar()));
      p.appendChild(menuItem("Yazdır", "Ctrl+P", () => send({ type: "print_page" })));
      p.appendChild(menuItem("Tüm Sekmeleri Ara", "Ctrl+Shift+A", () => openTabSearch()));
      p.appendChild(menuItem("Geliştirici Araçları", "F12", () => send({ type: "open_devtools" })));
      p.appendChild(menuItem("Tam Ekran", "F11", () => send({ type: "toggle_fullscreen" })));
      p.appendChild(divider());
      p.appendChild(menuItem("Okuma Modu", "", () => send({ type: "toggle_reader_mode" })));
      p.appendChild(menuItem("Komut Paleti", "Ctrl+Shift+P", () => openPalette()));
      p.appendChild(menuItem("Resim içinde Resim (PiP)", "", () => send({ type: "toggle_pip" })));
      p.appendChild(menuItem("Sayfayı Çevir", "", () => translatePage()));
      p.appendChild(menuItem("Ekran Görüntüsü (Görünür Alan)", "", () => send({ type: "capture_page", full: false })));
      p.appendChild(menuItem("Ekran Görüntüsü (Tüm Sayfa)", "", () => send({ type: "capture_page", full: true })));
      p.appendChild(menuItem("Sayfayı Karart (Karanlık Mod)", "", () => send({ type: "toggle_page_dark" })));
      p.appendChild(menuItem("Sayfayı Kaydet", "Ctrl+S", () => send({ type: "save_page" })));
      p.appendChild(menuItem("Kaynağı Görüntüle", "Ctrl+U", () => send({ type: "view_source" })));
      p.appendChild(menuItem("Tarama Verilerini Temizle", "Ctrl+Shift+Del", () => send({ type: "open_clear_data" })));
      if (recent.length) {
        p.appendChild(divider());
        const h = document.createElement("h4"); h.textContent = "Son Kapatılan Sekmeler"; p.appendChild(h);
        recent.forEach((r) => p.appendChild(menuItem((r.title || r.url).slice(0, 34), "", () => send({ type: "new_tab", url: r.url }))));
      }
      p.appendChild(divider());
      p.appendChild(menuItem("Çıkış", "", () => send({ type: "window_close" }), "danger"));
    }, window.innerWidth - 318, 84, 310, 780);
  };

  // (3) Tab search / overview
  function openTabSearch() {
    const tabs = (lastState && lastState.tabs) || [];
    openPopup((p) => {
      const inp = document.createElement("input"); inp.type = "text"; inp.placeholder = "Sekmelerde ara..."; inp.setAttribute("aria-label", "Sekmelerde ara");
      const list = document.createElement("div"); list.className = "tabsearch-list";
      const render = () => {
        list.innerHTML = "";
        const q = inp.value.toLowerCase();
        tabs.filter((t) => !q || (t.title || "").toLowerCase().includes(q) || t.url.toLowerCase().includes(q)).forEach((t) => {
          const label = (t.sleeping ? "💤 " : t.pinned ? "📌 " : "") + (t.title || t.url);
          list.appendChild(menuItem(label.slice(0, 46), t.id === lastState.active_id ? "●" : "", () => send({ type: "select_tab", id: t.id })));
        });
      };
      inp.oninput = render;
      inp.onkeydown = (e) => {
        if (e.key === "Enter") { const b = list.querySelector(".ctx-item"); if (b) b.click(); }
        else if (e.key === "Escape") closeAllPopups();
      };
      p.append(inp, list); render();
      setTimeout(() => inp.focus(), 10);
    }, Math.max(6, window.innerWidth / 2 - 190), 44, 380, 330);
  }

  // (5) Bookmark star popup & (6) Site-info popup
  function onStarClick() {
    const st = lastState || {};
    if (!st.active_bookmarked) send({ type: "toggle_bookmark" });
    const r = btnStar.getBoundingClientRect();
    openPopup((p) => {
      const h = document.createElement("h4"); h.textContent = "Yer İmi"; p.appendChild(h);
      const t = document.createElement("input"); t.type = "text"; t.value = st.active_title || ""; t.setAttribute("aria-label", "Başlık");
      const f = document.createElement("input"); f.type = "text"; f.placeholder = "Klasör (isteğe bağlı)"; f.setAttribute("aria-label", "Klasör");
      const row = document.createElement("div"); row.className = "popup-row";
      const del = document.createElement("button"); del.className = "popup-btn danger"; del.textContent = "Kaldır";
      del.onclick = () => { send({ type: "remove_bookmark", url: st.active_url }); closeAllPopups(); };
      const ok = document.createElement("button"); ok.className = "popup-btn primary"; ok.textContent = "Bitti";
      ok.onclick = () => { send({ type: "edit_bookmark", url: st.active_url, title: t.value, folder: f.value }); closeAllPopups(); };
      t.onkeydown = f.onkeydown = (e) => { if (e.key === "Enter") ok.click(); };
      row.append(del, ok); row.style.justifyContent = "flex-end";
      p.append(t, f, row);
      setTimeout(() => { t.focus(); t.select(); }, 10);
    }, r.right - 300, 80, 300, 170);
  }
  btnStar.onclick = (e) => { e.stopPropagation(); onStarClick(); };

  urlIcon.style.cursor = "pointer";
  urlIcon.setAttribute("role", "button");
  urlIcon.setAttribute("aria-label", "Site bilgisi");
  urlIcon.onclick = (e) => {
    e.stopPropagation();
    const st = lastState || {};
    const r = urlForm.getBoundingClientRect();
    openPopup((p) => {
      const secure = (st.active_url || "").startsWith("https://");
      const h = document.createElement("h4"); h.textContent = st.site_host || "Site Bilgisi"; p.appendChild(h);
      const c = document.createElement("div"); c.className = "site-row";
      c.textContent = secure ? "🔒 Bağlantı güvenli (HTTPS)" : "⚠ Bağlantı güvenli değil / dahili sayfa"; p.appendChild(c);
      p.appendChild(divider());
      const h2 = document.createElement("h4"); h2.textContent = "İzinler"; p.appendChild(h2);
      [["camera", "📷 Kamera"], ["microphone", "🎤 Mikrofon"], ["geolocation", "📍 Konum"], ["notifications", "🔔 Bildirimler"]].forEach(([k, l]) => {
        const row = document.createElement("div"); row.className = "site-row";
        const s = document.createElement("span"); s.textContent = l;
        const v = (st.site_permissions && st.site_permissions[k]) || "ask";
        const b = document.createElement("button"); b.className = "popup-btn";
        b.textContent = v === "allow" ? "İzinli" : v === "block" ? "Engelli" : "Sor";
        b.onclick = () => { const nv = v === "ask" ? "allow" : v === "allow" ? "block" : "ask"; send({ type: "set_site_permission", permission: k, value: nv }); closeAllPopups(); };
        row.append(s, b); p.appendChild(row);
      });
      p.appendChild(divider());
      const sh = document.createElement("div"); sh.className = "site-row";
      const sl = document.createElement("span"); sl.textContent = "🛡 Bu sitede Kalkan: " + (st.site_whitelisted ? "Duraklatıldı" : "Aktif");
      const sb = document.createElement("button"); sb.className = "popup-btn"; sb.textContent = st.site_whitelisted ? "Devam" : "Duraklat";
      sb.onclick = () => { send({ type: "toggle_site_whitelist", host: null }); closeAllPopups(); };
      sh.append(sl, sb); p.appendChild(sh);
      const cl = document.createElement("div"); cl.className = "popup-row"; cl.style.justifyContent = "flex-end";
      const cb = document.createElement("button"); cb.className = "popup-btn danger"; cb.textContent = "Site verilerini temizle";
      cb.onclick = () => { send({ type: "clear_site_data" }); closeAllPopups(); };
      cl.appendChild(cb); p.appendChild(cl);
    }, r.left, 80, 330, 360);
  };

  // (7) Download pill & Embedded VPN quick popup
  const btnVpn = document.getElementById("btn-vpn");
  const vpnLabel = document.getElementById("vpn-label");
  function fmtB(b) {
    if (b >= 1048576) return (b / 1048576).toFixed(1) + " MB";
    if (b >= 1024) return (b / 1024).toFixed(1) + " KB";
    return (b || 0) + " B";
  }
  btnVpn.onclick = (e) => {
    e.stopPropagation();
    const st = lastState || {};
    const v = st.vpn || {};
    const r = btnVpn.getBoundingClientRect();
    openPopup((p) => {
      const h = document.createElement("h4"); h.textContent = "Gömülü VPN"; p.appendChild(h);
      const stRow = document.createElement("div"); stRow.className = "site-row";
      const stTxt = document.createElement("span");
      stTxt.textContent = v.state === "connected"
        ? "● Bağlı" + (v.exit_country ? " · " + v.exit_country : "")
        : v.state === "connecting" ? "◌ Bağlanıyor..."
        : v.state === "error" ? "✕ Bağlantı hatası"
        : "○ Kapalı";
      const tog = document.createElement("button");
      tog.className = "popup-btn " + (v.enabled ? "danger" : "primary");
      tog.textContent = v.enabled ? "Kapat" : "Aç";
      tog.onclick = () => { send({ type: "vpn_toggle", region: v.region || "optimal", custom_proxy: v.custom_proxy || "" }); closeAllPopups(); };
      stRow.append(stTxt, tog); p.appendChild(stRow);
      if (v.exit_ip) {
        const ipRow = document.createElement("div"); ipRow.className = "site-row";
        ipRow.style.fontSize = "11.5px"; ipRow.style.color = "var(--text-muted)";
        ipRow.textContent = "IP: " + v.exit_ip + "  ·  ↓ " + fmtB(v.rx_bytes) + "  ↑ " + fmtB(v.tx_bytes);
        p.appendChild(ipRow);
      } else if (v.last_error) {
        const er = document.createElement("div"); er.className = "site-row";
        er.style.fontSize = "11.5px"; er.style.color = "#f87171";
        er.textContent = v.last_error;
        p.appendChild(er);
      }
      p.appendChild(divider());
      const h2 = document.createElement("h4"); h2.textContent = "Bölge Seç"; p.appendChild(h2);
      const regRow = document.createElement("div"); regRow.className = "popup-row"; regRow.style.flexWrap = "wrap";
      [["optimal", "En Hızlı"], ["eu", "Avrupa"], ["us", "Amerika"], ["asia", "Asya"]].forEach(([code, lbl]) => {
        const b = document.createElement("button");
        b.className = "popup-btn" + ((v.region || "optimal") === code ? " primary" : "");
        b.textContent = lbl;
        b.onclick = () => { send({ type: "vpn_set_region", region: code }); closeAllPopups(); };
        regRow.appendChild(b);
      });
      p.appendChild(regRow);
      p.appendChild(divider());
      p.appendChild(menuItem("Oxide Core & Özel VPN Ayarları", "", nav("oxide://core")));
    }, r.right - 300, 82, 300, 320);
  };

  const dlPill = document.getElementById("btn-dlpill");
  dlPill.onclick = (e) => {
    e.stopPropagation();
    const st = lastState || {};
    const r = dlPill.getBoundingClientRect();
    openPopup((p) => {
      const h = document.createElement("h4"); h.textContent = "İndirmeler"; p.appendChild(h);
      const list = st.downloads_recent || [];
      if (!list.length) { const e2 = document.createElement("div"); e2.className = "site-row"; e2.textContent = "Aktif indirme yok"; p.appendChild(e2); }
      const dlStateLabel = (s) => s === "completed" ? "Tamamlandı" : s === "in_progress" ? "İndiriliyor..." : s === "failed" ? "Başarısız" : s === "cancelled" ? "İptal edildi" : s;
      list.slice(0, 5).forEach((d) => {
        const row = document.createElement("div"); row.className = "site-row"; row.style.display = "block"; row.style.cursor = "pointer";
        row.setAttribute("data-ox-clickable", "1");
        row.textContent = d.filename + " — " + dlStateLabel(d.state);
        row.onclick = () => { closeAllPopups(); send({ type: "navigate", url: "oxide://downloads" }); };
        if (typeof d.progress === "number" && d.progress >= 0) { const bar = document.createElement("div"); bar.className = "dl-bar"; const f = document.createElement("div"); f.style.width = Math.round(d.progress * 100) + "%"; bar.appendChild(f); row.appendChild(bar); }
        p.appendChild(row);
      });
      p.appendChild(divider());
      p.appendChild(menuItem("Tüm indirmeleri göster", "Ctrl+J", nav("oxide://downloads")));
    }, r.right - 280, 80, 280, 260);
  };

  // (9) Frameless resize edges
  [["rs-top", "top"], ["rs-left", "left"], ["rs-right", "right"], ["rs-tl", "top_left"], ["rs-tr", "top_right"]].forEach(([id, dir]) => {
    document.getElementById(id).addEventListener("mousedown", (e) => {
      if (e.button !== 0) return;
      e.preventDefault(); e.stopPropagation();
      send({ type: "resize_window", direction: dir });
    });
  });

  // ---- Wave 3 ----
  // (7) extra shortcuts in chrome webview
  window.addEventListener("keydown", (e) => {
    if (e.altKey && e.key === "Home") { e.preventDefault(); send({ type: "navigate", url: "oxide://home" }); return; }
    if (!e.ctrlKey || e.altKey) return;
    const k = e.key.toLowerCase();
    if (k === "p" && e.shiftKey) { e.preventDefault(); openPalette(); }
    else if (k === "k" || k === "e") { e.preventDefault(); urlInput.focus(); urlInput.select(); }
    else if (e.shiftKey && (e.key === "Delete" || e.key === "Del")) { e.preventDefault(); send({ type: "open_clear_data" }); }
    else if (k === "u") { e.preventDefault(); send({ type: "view_source" }); }
    else if (k === "s" && e.shiftKey) { e.preventDefault(); send({ type: "toggle_split_view", id: null }); }
    else if (k === "s") { e.preventDefault(); send({ type: "save_page" }); }
    else if (k === "m" && e.shiftKey) { e.preventDefault(); send({ type: "toggle_mute_active" }); }
  });

  // (4) tab strip overflow arrows + wheel scroll
  const stripL = document.getElementById("strip-left");
  const stripR = document.getElementById("strip-right");
  function updateStripArrows() {
    const over = tabsScroll.scrollWidth > tabsScroll.clientWidth + 2;
    stripL.classList.toggle("hidden", !over || tabsScroll.scrollLeft <= 1);
    stripR.classList.toggle("hidden", !over || tabsScroll.scrollLeft + tabsScroll.clientWidth >= tabsScroll.scrollWidth - 1);
  }
  stripL.onclick = () => tabsScroll.scrollBy({ left: -240, behavior: "smooth" });
  stripR.onclick = () => tabsScroll.scrollBy({ left: 240, behavior: "smooth" });
  tabsScroll.addEventListener("scroll", updateStripArrows);
  tabsScroll.addEventListener("wheel", (e) => { if (e.deltaY) { e.preventDefault(); tabsScroll.scrollLeft += e.deltaY; } }, { passive: false });
  window.addEventListener("resize", updateStripArrows);

  // (5) drop text / URL onto tab strip
  tabsScroll.addEventListener("dragover", (e) => {
    if (draggedTabId !== null) return;
    e.preventDefault(); tabsScroll.classList.add("drop-target");
  });
  tabsScroll.addEventListener("dragleave", () => tabsScroll.classList.remove("drop-target"));
  tabsScroll.addEventListener("drop", (e) => {
    tabsScroll.classList.remove("drop-target");
    if (draggedTabId !== null) return;
    e.preventDefault();
    const dt = e.dataTransfer;
    const txt = (dt.getData("text/uri-list") || dt.getData("text/plain") || "").split("\n")[0].trim();
    if (txt) send({ type: "new_tab", url: txt });
  });

  // (6) keyword hint chip + spellcheck for search-like input
  const kwChip = document.getElementById("kw-chip");
  function updateKwChip() {
    const v = urlInput.value.trim();
    const engine = (lastState && lastState.search_engine) || "Arama";
    const looksUrl = /^[a-z][a-z0-9+.-]*:\/\//i.test(v) || /^[^\s]+\.[a-z]{2,}(\/|$|:)/i.test(v) || /^localhost(:|\/|$)/i.test(v);
    const typing = document.activeElement === urlInput && v.length > 0;
    urlInput.spellcheck = typing && !looksUrl && v.includes(" ");
    if (!typing) { kwChip.classList.add("hidden"); return; }
    kwChip.textContent = looksUrl ? "\u21b5 Git" : "\u21b5 " + engine + " ile ara";
    kwChip.classList.remove("hidden");
  }
  urlInput.addEventListener("input", updateKwChip);
  urlInput.addEventListener("blur", updateKwChip);
  urlInput.addEventListener("focus", updateKwChip);

  window.oxideOpenTabSearch = () => openTabSearch();
  window.oxideOpenPalette = () => openPalette();

  // ---- Wave 3b ----
  function translatePage() {
    const u = (lastState && lastState.active_url) || "";
    if (!/^https?:\/\//i.test(u)) return;
    send({ type: "navigate", url: "https://translate.google.com/translate?sl=auto&tl=tr&u=" + encodeURIComponent(u) });
  }

  document.getElementById("btn-readlist").onclick = () => send({ type: "add_reading_list" });

  // (1) Command palette
  function openPalette() {
    const st = lastState || {};
    const cmds = [
      ["Yeni Sekme", "Eylem", () => send({ type: "new_tab", url: null })],
      ["Yeni Gizli Pencere", "Eylem", () => send({ type: "new_incognito_window" })],
      ["Kapatılan Sekmeyi Yeniden Aç", "Eylem", () => send({ type: "reopen_closed_tab" })],
      ["Sayfada Bul", "Eylem", () => openFindBar()],
      ["Yer İmleri Çubuğunu Aç/Kapat", "Eylem", () => send({ type: "toggle_bookmarks_bar" })],
      ["Yer İmi Ekle/Düzenle", "Eylem", () => onStarClick()],
      ["Okuma Listesine Ekle", "Eylem", () => send({ type: "add_reading_list" })],
      ["Okuma Modu", "Eylem", () => send({ type: "toggle_reader_mode" })],
      ["Sayfa Karanlık Mod", "Eylem", () => send({ type: "toggle_page_dark" })],
      ["Resim içinde Resim", "Eylem", () => send({ type: "toggle_pip" })],
      ["Sayfayı Çevir", "Eylem", () => translatePage()],
      ["Bölünmüş Görünüm", "Eylem", () => send({ type: "toggle_split_view", id: null })],
      ["QR Kod ile Paylaş", "Eylem", () => openQrModal()],
      ["Ekran Görüntüsü — Görünür Alan", "Eylem", () => send({ type: "capture_page", full: false })],
      ["Ekran Görüntüsü — Tüm Sayfa", "Eylem", () => send({ type: "capture_page", full: true })],
      ["Yazdır", "Eylem", () => send({ type: "print_page" })],
      ["Geliştirici Araçları", "Eylem", () => send({ type: "open_devtools" })],
      ["Tam Ekran", "Eylem", () => send({ type: "toggle_fullscreen" })],
      ["Reklam Kalkanını Aç/Kapat", "Eylem", () => send({ type: "toggle_adblock" })],
      ["RAM'i Şimdi Boşalt (Trim + Dondur)", "Eylem", () => send({ type: "optimize_memory" })],
      ["Arka Plan Sekmelerini Uyut", "Eylem", () => send({ type: "hibernate_inactive" })],
      ["Geçmiş", "Sayfa", nav("oxide://history")],
      ["Yer İmleri", "Sayfa", nav("oxide://bookmarks")],
      ["Şifre Kasası", "Sayfa", nav("oxide://passwords")],
      ["İndirilenler", "Sayfa", nav("oxide://downloads")],
      ["Ayarlar", "Sayfa", nav("oxide://settings")],
      ["Kısayollar", "Sayfa", nav("oxide://shortcuts")],
      ["Performans", "Sayfa", nav("oxide://performance")],
      ["Görev Yöneticisi", "Sayfa", nav("oxide://tasks")],
      ["Tarama Verilerini Temizle", "Sayfa", () => send({ type: "open_clear_data" })],
    ];
    (st.tabs || []).forEach((t) => cmds.push(["Sekme: " + (t.title || t.url), "Sekme", () => send({ type: "select_tab", id: t.id })]));
    (st.bookmarks || []).forEach((b) => cmds.push(["Yer İmi: " + b.title, "Yer İmi", () => send({ type: "navigate", url: b.url })]));
    const fuzzy = (q, s) => { q = q.toLowerCase(); s = s.toLowerCase(); let i = 0; for (const c of s) { if (c === q[i]) i++; if (i === q.length) return true; } return q.length === 0; };
    openPopup((p) => {
      const inp = document.createElement("input"); inp.type = "text"; inp.placeholder = "Komut, sekme veya yer imi ara..."; inp.setAttribute("aria-label", "Komut paleti");
      const list = document.createElement("div"); list.className = "tabsearch-list"; list.setAttribute("role", "listbox");
      let sel = 0, shown = [];
      const render = () => {
        list.innerHTML = "";
        shown = cmds.filter((c) => fuzzy(inp.value, c[0])).slice(0, 40);
        if (sel >= shown.length) sel = Math.max(0, shown.length - 1);
        shown.forEach((c, i) => {
          const b = document.createElement("button");
          b.className = "ctx-item pal-item" + (i === sel ? " selected" : "");
          b.setAttribute("role", "option");
          const l = document.createElement("span"); l.textContent = c[0].slice(0, 44);
          const t = document.createElement("span"); t.className = "pal-tag"; t.textContent = c[1];
          b.append(l, t);
          b.onclick = () => { closeAllPopups(); c[2](); };
          list.appendChild(b);
        });
        const s = list.children[sel]; if (s) s.scrollIntoView({ block: "nearest" });
      };
      inp.oninput = () => { sel = 0; render(); };
      inp.onkeydown = (e) => {
        if (e.key === "ArrowDown") { e.preventDefault(); sel = Math.min(shown.length - 1, sel + 1); render(); }
        else if (e.key === "ArrowUp") { e.preventDefault(); sel = Math.max(0, sel - 1); render(); }
        else if (e.key === "Enter") { e.preventDefault(); if (shown[sel]) { closeAllPopups(); shown[sel][2](); } }
        else if (e.key === "Escape") closeAllPopups();
      };
      p.append(inp, list); render();
      setTimeout(() => inp.focus(), 10);
    }, Math.max(6, window.innerWidth / 2 - 220), 44, 440, 340);
  }

  // (2) Side panel: bookmarks / history / reading list
  let spTab = "bookmarks";
  function openSidePanel() {
    const st = lastState || {};
    const data = {
      bookmarks: st.bookmarks || [],
      history: st.history_recent || [],
      reading: st.reading_list || [],
    };
    openPopup((p) => {
      const bar = document.createElement("div"); bar.className = "sp-tabs";
      const list = document.createElement("div"); list.className = "sp-list";
      const render = () => {
        bar.innerHTML = ""; list.innerHTML = "";
        [["bookmarks", "★ Yer İmleri"], ["history", "🕓 Geçmiş"], ["reading", "📖 Okuma Listesi"]].forEach(([k, l]) => {
          const b = document.createElement("button"); b.className = "popup-btn" + (spTab === k ? " on" : ""); b.textContent = l;
          b.onclick = () => { spTab = k; render(); };
          bar.appendChild(b);
        });
        const items = data[spTab];
        if (!items.length) { const e = document.createElement("div"); e.className = "site-row"; e.textContent = "Henüz bir şey yok"; list.appendChild(e); }
        items.slice(0, 60).forEach((it) => {
          const b = document.createElement("button"); b.className = "ctx-item"; b.title = it.url;
          b.textContent = (it.title || it.url).slice(0, 48);
          b.onmousedown = (ev) => { if (ev.button === 1) { ev.preventDefault(); send({ type: "new_tab", url: it.url }); } };
          b.onclick = () => { closeAllPopups(); send({ type: "navigate", url: it.url }); };
          list.appendChild(b);
        });
      };
      render(); p.append(bar, list);
    }, window.innerWidth - 380, 84, 370, 440);
  }
  document.getElementById("btn-sidepanel").onclick = (e) => { e.stopPropagation(); openSidePanel(); };

  // ---- Wave 5: Split View, Profile Badge, Offline QR Code Share ----
  const btnSplit = document.getElementById("btn-split");
  const splitControls = document.getElementById("split-controls");
  const badgeProfile = document.getElementById("badge-profile");
  const btnQr = document.getElementById("btn-qr");

  btnSplit.onclick = () => send({ type: "toggle_split_view", id: null });
  document.getElementById("btn-split-swap").onclick = () => send({ type: "swap_split_view" });
  document.getElementById("btn-split-close").onclick = () => send({ type: "close_split_view" });
  badgeProfile.onclick = () => send({ type: "navigate", url: "oxide://settings" });

  // Compact offline QR Code (Byte mode, EC Level L, Version 1..10, Mask 0)
  function makeQrMatrix(text) {
    const bytes = Array.from(new TextEncoder().encode(text));
    const caps = [0, 17, 32, 53, 78, 106, 134, 154, 192, 230, 271];
    const totalCw = [0, 26, 44, 70, 100, 134, 172, 196, 242, 292, 346];
    const ecPerBlk = [0, 7, 10, 15, 20, 26, 18, 20, 24, 30, 18];
    const blocks = [0, 1, 1, 1, 1, 1, 2, 2, 2, 2, 4];
    const alignPos = [[], [], [6, 18], [6, 22], [6, 26], [6, 30], [6, 34], [6, 22, 38], [6, 24, 42], [6, 26, 46], [6, 28, 50]];
    let ver = 1;
    while (ver < 10 && bytes.length > caps[ver]) ver++;
    const dataBytes = bytes.slice(0, caps[ver]);
    const nBlk = blocks[ver], ecLen = ecPerBlk[ver], dataCw = totalCw[ver] - nBlk * ecLen;

    const bits = [];
    const pushBits = (val, len) => { for (let i = len - 1; i >= 0; i--) bits.push((val >> i) & 1); };
    pushBits(4, 4); // byte mode
    pushBits(dataBytes.length, ver < 10 ? 8 : 16);
    dataBytes.forEach((b) => pushBits(b, 8));
    pushBits(0, Math.min(4, dataCw * 8 - bits.length));
    while (bits.length % 8) bits.push(0);
    const cw = [];
    for (let i = 0; i < bits.length; i += 8) {
      let v = 0; for (let j = 0; j < 8; j++) v = (v << 1) | bits[i + j];
      cw.push(v);
    }
    for (let pad = 0; cw.length < dataCw; pad++) cw.push(pad % 2 === 0 ? 0xec : 0x11);

    // GF(256) Reed-Solomon
    const exp = new Uint8Array(512), log = new Uint8Array(256);
    for (let x = 1, i = 0; i < 255; i++) { exp[i] = x; log[x] = i; x <<= 1; if (x & 256) x ^= 0x11d; }
    for (let i = 255; i < 512; i++) exp[i] = exp[i - 255];
    const gfMul = (a, b) => (a && b) ? exp[log[a] + log[b]] : 0;
    let gen = [1];
    for (let i = 0; i < ecLen; i++) {
      const next = new Array(gen.length + 1).fill(0);
      for (let j = 0; j < gen.length; j++) { next[j] ^= gen[j]; next[j + 1] ^= gfMul(gen[j], exp[i]); }
      gen = next;
    }
    const rsEc = (data) => {
      const rem = new Array(ecLen).fill(0);
      for (const d of data) {
        const factor = d ^ rem.shift(); rem.push(0);
        if (factor) for (let i = 0; i < ecLen; i++) rem[i] ^= gfMul(gen[i + 1], factor);
      }
      return rem;
    };

    const shortLen = Math.floor(dataCw / nBlk), longCnt = dataCw % nBlk, shortCnt = nBlk - longCnt;
    const dBlks = [], eBlks = [];
    for (let i = 0, off = 0; i < nBlk; i++) {
      const len = shortLen + (i >= shortCnt ? 1 : 0);
      const slice = cw.slice(off, off + len); off += len;
      dBlks.push(slice); eBlks.push(rsEc(slice));
    }
    const finalBits = [];
    for (let i = 0; i <= shortLen; i++) for (const b of dBlks) if (i < b.length) for (let k = 7; k >= 0; k--) finalBits.push((b[i] >> k) & 1);
    for (let i = 0; i < ecLen; i++) for (const b of eBlks) for (let k = 7; k >= 0; k--) finalBits.push((b[i] >> k) & 1);

    const sz = ver * 4 + 17;
    const mat = Array.from({ length: sz }, () => new Int8Array(sz).fill(-1));
    const res = Array.from({ length: sz }, () => new Uint8Array(sz));
    const setM = (r, c, v, isRes) => { if (r >= 0 && r < sz && c >= 0 && c < sz) { mat[r][c] = v ? 1 : 0; if (isRes) res[r][c] = 1; } };
    const finder = (r0, c0) => {
      for (let r = -1; r <= 7; r++) for (let c = -1; c <= 7; c++) {
        const inside = r >= 0 && r <= 6 && c >= 0 && c <= 6;
        const dark = inside && (r === 0 || r === 6 || c === 0 || c === 6 || (r >= 2 && r <= 4 && c >= 2 && c <= 4));
        setM(r0 + r, c0 + c, dark, true);
      }
    };
    finder(0, 0); finder(0, sz - 7); finder(sz - 7, 0);
    for (let i = 8; i < sz - 8; i++) { setM(6, i, i % 2 === 0, true); setM(i, 6, i % 2 === 0, true); }
    const ap = alignPos[ver];
    for (const r0 of ap) for (const c0 of ap) {
      if (res[r0][c0]) continue;
      for (let r = -2; r <= 2; r++) for (let c = -2; c <= 2; c++) {
        setM(r0 + r, c0 + c, Math.max(Math.abs(r), Math.abs(c)) !== 1, true);
      }
    }
    setM(sz - 8, 8, true, true);
    for (let i = 0; i < 9; i++) { res[8][i] = 1; res[i][8] = 1; }
    for (let i = 0; i < 8; i++) { res[8][sz - 1 - i] = 1; res[sz - 1 - i][8] = 1; }
    if (ver >= 7) {
      let vb = ver;
      for (let i = 0; i < 12; i++) vb = (vb << 1) ^ ((vb >> 11) ? 0x1f25 : 0);
      const vinfo = (ver << 12) | (vb & 0xfff);
      for (let i = 0; i < 18; i++) {
        const bit = (vinfo >> i) & 1;
        setM(Math.floor(i / 3), sz - 11 + (i % 3), bit, true);
        setM(sz - 11 + (i % 3), Math.floor(i / 3), bit, true);
      }
    }
    // Data placement with mask 0 ((r + c) % 2 === 0)
    let bi = 0;
    for (let col = sz - 1; col > 0; col -= 2) {
      if (col === 6) col--;
      const up = ((sz - 1 - col) >> 1) % 2 === 0;
      for (let step = 0; step < sz; step++) {
        const r = up ? sz - 1 - step : step;
        for (let dc = 0; dc < 2; dc++) {
          const c = col - dc;
          if (res[r][c]) continue;
          const b = bi < finalBits.length ? finalBits[bi++] : 0;
          mat[r][c] = ((r + c) % 2 === 0) ? (b ^ 1) : b;
        }
      }
    }
    // Format info for EC Level L (01) + Mask 0 (000) -> 0x77c4
    const fmt = 0x77c4;
    const f1 = [[8,0],[8,1],[8,2],[8,3],[8,4],[8,5],[8,7],[8,8],[7,8],[5,8],[4,8],[3,8],[2,8],[1,8],[0,8]];
    const f2 = [[sz-1,8],[sz-2,8],[sz-3,8],[sz-4,8],[sz-5,8],[sz-6,8],[sz-7,8],[8,sz-8],[8,sz-7],[8,sz-6],[8,sz-5],[8,sz-4],[8,sz-3],[8,sz-2],[8,sz-1]];
    for (let i = 0; i < 15; i++) {
      const b = (fmt >> i) & 1;
      mat[f1[i][0]][f1[i][1]] = b;
      mat[f2[i][0]][f2[i][1]] = b;
    }
    return mat;
  }

  function openQrModal() {
    const u = (lastState && lastState.active_url) || "";
    if (!u || u.startsWith("oxide://")) return;
    const r = btnQr.getBoundingClientRect();
    openPopup((p) => {
      const h = document.createElement("h4"); h.textContent = "QR Kod ile Paylaş"; p.appendChild(h);
      const box = document.createElement("div"); box.className = "qr-box";
      const wrap = document.createElement("div"); wrap.className = "qr-canvas-wrap";
      const cv = document.createElement("canvas");
      const mat = makeQrMatrix(u);
      const sz = mat.length, scale = Math.max(3, Math.floor(176 / sz));
      cv.width = cv.height = sz * scale;
      const ctx = cv.getContext("2d");
      ctx.fillStyle = "#ffffff"; ctx.fillRect(0, 0, cv.width, cv.height);
      ctx.fillStyle = "#111111";
      for (let r0 = 0; r0 < sz; r0++) for (let c0 = 0; c0 < sz; c0++) {
        if (mat[r0][c0] === 1) ctx.fillRect(c0 * scale, r0 * scale, scale, scale);
      }
      wrap.appendChild(cv);
      const urlEl = document.createElement("div"); urlEl.className = "qr-url"; urlEl.textContent = u; urlEl.title = u;
      const row = document.createElement("div"); row.className = "popup-row";
      const copyBtn = document.createElement("button"); copyBtn.className = "popup-btn primary"; copyBtn.textContent = "URL Kopyala";
      copyBtn.onclick = () => { try { navigator.clipboard.writeText(u); } catch (_) {} copyBtn.textContent = "Kopyalandı ✓"; setTimeout(() => closeAllPopups(), 500); };
      const closeBtn = document.createElement("button"); closeBtn.className = "popup-btn"; closeBtn.textContent = "Kapat";
      closeBtn.onclick = () => closeAllPopups();
      row.append(copyBtn, closeBtn);
      box.append(wrap, urlEl, row);
      p.appendChild(box);
    }, r.right - 250, 80, 250, 310);
  }
  btnQr.onclick = (e) => { e.stopPropagation(); openQrModal(); };

  // Global Media Hub Popup
  const btnMedia = document.getElementById("btn-media");
  btnMedia.onclick = (e) => {
    e.stopPropagation();
    const st = lastState || {};
    const list = st.media_tabs || [];
    const r = btnMedia.getBoundingClientRect();
    const wsNames = ["Genel", "İş / Kod", "Oyun / Medya"];
    openPopup((p) => {
      const h = document.createElement("h4"); h.textContent = "Global Medya Merkezi"; p.appendChild(h);
      if (!list.length) {
        const em = document.createElement("div"); em.className = "site-row";
        em.textContent = "Şu an ses veya medya çalan sekme yok";
        p.appendChild(em);
        return;
      }
      list.forEach((m, idx) => {
        if (idx > 0) p.appendChild(divider());
        const card = document.createElement("div"); card.className = "media-card";
        const head = document.createElement("div"); head.className = "media-head";
        const ttl = document.createElement("div"); ttl.className = "media-title";
        ttl.textContent = (m.muted ? "🔇 " : "🔊 ") + (m.title || m.host || "Medya Sekmesi");
        const sub = document.createElement("div"); sub.className = "media-sub";
        sub.textContent = (m.host || "Sekme") + " · " + (wsNames[m.workspace || 0] || "Genel");
        head.append(ttl, sub);
        const row = document.createElement("div"); row.className = "media-actions";
        const mkBtn = (txt, tip, fn) => {
          const b = document.createElement("button"); b.className = "popup-btn"; b.textContent = txt; b.title = tip;
          b.onclick = () => fn();
          return b;
        };
        row.append(
          mkBtn("⏪", "10 sn geri", () => send({ type: "media_control", tab_id: m.id, action: "prev" })),
          mkBtn("⏯", "Oynat / Duraklat", () => send({ type: "media_control", tab_id: m.id, action: "toggle_play" })),
          mkBtn("⏩", "10 sn ileri", () => send({ type: "media_control", tab_id: m.id, action: "next" })),
          mkBtn(m.muted ? "🔊" : "🔇", m.muted ? "Sesi Aç" : "Sessize Al", () => { send({ type: "media_control", tab_id: m.id, action: "mute" }); closeAllPopups(); }),
          mkBtn("📺", "Resim içinde Resim (PiP)", () => { send({ type: "media_control", tab_id: m.id, action: "pip" }); closeAllPopups(); }),
          mkBtn("↗", "Sekmeye Git", () => { send({ type: "select_tab", id: m.id }); closeAllPopups(); })
        );
        card.append(head, row);
        p.appendChild(card);
      });
    }, r.right - 330, 82, 330, 420);
  };

  // Password Vault & One-Click Autofill Popup
  const btnPasswords = document.getElementById("btn-passwords");
  btnPasswords.onclick = (e) => {
    e.stopPropagation();
    const st = lastState || {};
    const host = st.site_host || "";
    const creds = st.site_credentials || [];
    const r = btnPasswords.getBoundingClientRect();
    openPopup((p) => {
      const h = document.createElement("h4");
      h.textContent = host ? "Şifreler · " + host : "Şifre Kasası";
      p.appendChild(h);
      if (creds.length) {
        creds.forEach((c) => {
          const row = document.createElement("div"); row.className = "site-row";
          const lbl = document.createElement("span");
          lbl.style.overflow = "hidden"; lbl.style.textOverflow = "ellipsis"; lbl.style.whiteSpace = "nowrap";
          lbl.textContent = "👤 " + c.username;
          const fillBtn = document.createElement("button"); fillBtn.className = "popup-btn primary";
          fillBtn.textContent = "⚡ Doldur";
          fillBtn.onclick = () => { send({ type: "fill_password", id: c.id }); closeAllPopups(); };
          row.append(lbl, fillBtn);
          p.appendChild(row);
        });
        p.appendChild(divider());
      } else if (host) {
        const em = document.createElement("div"); em.className = "site-row";
        em.style.color = "var(--text-muted)"; em.textContent = "Bu site için kayıtlı giriş yok.";
        p.appendChild(em);
      }
      if (host) {
        const h2 = document.createElement("h4"); h2.textContent = "Bu Site İçin Kaydet"; p.appendChild(h2);
        const uInp = document.createElement("input"); uInp.type = "text"; uInp.placeholder = "Kullanıcı adı / E-posta";
        const pInp = document.createElement("input"); pInp.type = "password"; pInp.placeholder = "Şifre";
        const actRow = document.createElement("div"); actRow.className = "popup-row"; actRow.style.justifyContent = "flex-end";
        const saveBtn = document.createElement("button"); saveBtn.className = "popup-btn primary"; saveBtn.textContent = "Kasaya Kaydet";
        saveBtn.onclick = () => {
          if (!uInp.value.trim() || !pInp.value) return;
          send({ type: "save_password", host, username: uInp.value.trim(), password: pInp.value });
          closeAllPopups();
        };
        pInp.onkeydown = (ev) => { if (ev.key === "Enter") saveBtn.click(); };
        actRow.appendChild(saveBtn);
        p.append(uInp, pInp, actRow);
        p.appendChild(divider());
      }
      p.appendChild(menuItem("🔑 Tüm Şifreleri Yönet (Şifre Kasası)", "", nav("oxide://passwords")));
    }, r.right - 320, 82, 320, 380);
  };

  // Extend oxideUpdate with Wave 2 state
  const baseUpdate = window.oxideUpdate;
  window.oxideUpdate = (state) => {
    baseUpdate(state);
    const n = state.downloads_active || 0;
    const showDlPill = (n > 0 || state.show_download_pill);
    dlPill.style.display = showDlPill ? "flex" : "none";
    const btnDlMain = document.getElementById("btn-downloads");
    if (btnDlMain) btnDlMain.style.display = showDlPill ? "none" : "";
    const v = state.vpn || {};
    if (v.state === "connected") {
      btnVpn.className = "pill-btn vpn-on";
      vpnLabel.textContent = v.exit_country ? "VPN · " + v.exit_country.slice(0, 10) : "VPN";
      btnVpn.title = "VPN Bağlı (" + (v.exit_ip || "") + ")";
    } else if (v.state === "connecting") {
      btnVpn.className = "pill-btn vpn-wait";
      vpnLabel.textContent = "VPN...";
      btnVpn.title = "VPN tüneli kuruluyor...";
    } else if (v.state === "error") {
      btnVpn.className = "pill-btn vpn-err";
      vpnLabel.textContent = "VPN !";
      btnVpn.title = v.last_error || "VPN hatası";
    } else {
      btnVpn.className = "pill-btn";
      vpnLabel.textContent = "VPN";
      btnVpn.title = "Gömülü VPN (Kapalı) — Açmak için tıkla";
    }
    const prog = typeof state.download_progress === "number" && state.download_progress >= 0;
    dlPill.classList.toggle("hidden-prog", !prog);
    document.getElementById("dl-prog-fill").style.width = prog ? Math.round(state.download_progress * 100) + "%" : "0%";
    dlPill.title = n > 0 ? n + " indirme sürüyor" : "İndirmeler";
    btnZoom.title = "Bu site için yakınlaştırma" + (state.site_host ? " (" + state.site_host + ")" : "") + " — sıfırlamak için tıkla";
    document.getElementById("btn-readlist").style.color = state.active_in_reading_list ? "var(--accent)" : "";
    btnQr.style.visibility = state.active_url.startsWith("oxide://") ? "hidden" : "visible";
    const creds = state.site_credentials || [];
    btnPasswords.style.visibility = state.active_url.startsWith("oxide://") ? "hidden" : "visible";
    btnPasswords.classList.toggle("has-creds", creds.length > 0);
    btnPasswords.title = creds.length > 0
      ? creds.length + " kayıtlı şifre bulundu — tek tıkla doldurmak için tıkla"
      : "Şifre Kasası & Otomatik Doldurma";
    const mediaTabs = state.media_tabs || [];
    btnMedia.classList.toggle("hidden", mediaTabs.length === 0);
    btnMedia.classList.toggle("media-playing", mediaTabs.some((m) => m.playing_audio && !m.muted));
    btnMedia.title = mediaTabs.length > 0
      ? "Global Medya Merkezi (" + mediaTabs.length + " sekme)"
      : "Global Medya Merkezi";
    const hasSplit = Boolean(state.split_tab_id);
    btnSplit.classList.toggle("active", hasSplit);
    splitControls.classList.toggle("hidden", !hasSplit);
    const prof = (state.profile_name || "").trim();
    if (prof && prof.toLowerCase() !== "default") {
      badgeProfile.textContent = "👤 " + prof;
      badgeProfile.classList.remove("hidden");
    } else {
      badgeProfile.classList.add("hidden");
    }
    updateKwChip();
    requestAnimationFrame(() => {
      const act = tabsScroll.querySelector(".tab.active");
      if (act && act.dataset.seen !== String(state.active_id)) { act.scrollIntoView({ inline: "nearest", block: "nearest" }); }
      updateStripArrows();
    });
  };
</script>
</body>
</html>
"##;

/// Injected into every content tab so keyboard shortcuts work seamlessly when the page has focus.
pub const TAB_INIT_SCRIPT: &str = r##"
(function() {
  if (window.__oxideShortcutsInstalled) return;
  window.__oxideShortcutsInstalled = true;

  window.addEventListener("keydown", function(e) {
    if (!window.ipc) return;
    if (e.key === "F5") {
      e.preventDefault();
      window.ipc.postMessage(JSON.stringify({ type: "reload" }));
      return;
    }
    if (e.key === "F11") {
      e.preventDefault();
      window.ipc.postMessage(JSON.stringify({ type: "toggle_fullscreen" }));
      return;
    }
    if (e.key === "F12") {
      e.preventDefault();
      window.ipc.postMessage(JSON.stringify({ type: "open_devtools" }));
      return;
    }
    if (e.ctrlKey && !e.altKey) {
      const k = e.key.toLowerCase();
      if (k === "t" && e.shiftKey) {
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({ type: "reopen_closed_tab" }));
      } else if (k === "n" && e.shiftKey) {
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({ type: "new_incognito_window" }));
      } else if (k === "i" && e.shiftKey) {
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({ type: "open_devtools" }));
      } else if (k === "b" && e.shiftKey) {
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({ type: "toggle_bookmarks_bar" }));
      } else if (e.code === "Space" && e.shiftKey) {
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({ type: "toggle_panic" }));
      } else if (k === "x" && e.shiftKey) {
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({ type: "toggle_gx_sidebar" }));
      } else if (k === "t") {
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({ type: "new_tab", url: null }));
      } else if (k === "w") {
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({ type: "close_active_tab" }));
      } else if (k === "l") {
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({ type: "focus_address" }));
      } else if (k === "r") {
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({ type: "reload" }));
      } else if (k === "h") {
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({ type: "navigate", url: "oxide://history" }));
      } else if (k === "j") {
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({ type: "navigate", url: "oxide://downloads" }));
      } else if (k === "d") {
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({ type: "toggle_bookmark" }));
      } else if (k === "f") {
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({ type: "open_find_bar" }));
      } else if (k === "p" && !e.shiftKey) {
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({ type: "print_page" }));
      } else if (k === "=" || k === "+") {
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({ type: "zoom_in" }));
      } else if (k === "-") {
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({ type: "zoom_out" }));
      } else if (k === "0") {
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({ type: "zoom_reset" }));
      } else if (e.key === "Tab") {
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({ type: e.shiftKey ? "prev_tab" : "next_tab" }));
      } else if (k >= "1" && k <= "9") {
        e.preventDefault();
        window.ipc.postMessage(JSON.stringify({ type: "select_tab_index", index: parseInt(k, 10) - 1 }));
      }
    } else if (e.altKey && e.key === "ArrowLeft") {
      e.preventDefault();
      window.ipc.postMessage(JSON.stringify({ type: "back" }));
    } else if (e.altKey && e.key === "ArrowRight") {
      e.preventDefault();
      window.ipc.postMessage(JSON.stringify({ type: "forward" }));
    }
  }, true);
})();

// ---- Wave 3: extra shortcuts, page context menu, reader mode, page dark mode ----
(function() {
  if (window.__oxideW3Installed) return;
  window.__oxideW3Installed = true;
  const send = (m) => { try { window.ipc.postMessage(JSON.stringify(m)); } catch (_) {} };

  window.addEventListener("keydown", function(e) {
    if (!window.ipc) return;
    if (e.altKey && e.key === "Home") { e.preventDefault(); send({ type: "navigate", url: "oxide://home" }); return; }
    if (!e.ctrlKey || e.altKey) return;
    const k = e.key.toLowerCase();
    if (k === "p" && e.shiftKey) { e.preventDefault(); send({ type: "open_command_palette" }); }
    else if (k === "k" || k === "e") { e.preventDefault(); send({ type: "focus_address" }); }
    else if (e.shiftKey && (e.key === "Delete" || e.key === "Del")) { e.preventDefault(); send({ type: "open_clear_data" }); }
    else if (k === "u") { e.preventDefault(); send({ type: "view_source" }); }
    else if (k === "s" && e.shiftKey) { e.preventDefault(); send({ type: "toggle_split_view", id: null }); }
    else if (k === "s") { e.preventDefault(); send({ type: "save_page" }); }
    else if (k === "m" && e.shiftKey) { e.preventDefault(); send({ type: "toggle_mute_active" }); }
    else if (k === "a" && e.shiftKey) { e.preventDefault(); send({ type: "open_tab_search" }); }
  }, true);

  // Picture-in-Picture (core calls window.__oxidePip())
  window.__oxidePip = async function() {
    try {
      if (document.pictureInPictureElement) { await document.exitPictureInPicture(); return false; }
      const vids = Array.from(document.querySelectorAll("video")).filter((v) => v.readyState > 0 && !v.disablePictureInPicture);
      vids.sort((a, b) => (!b.paused - !a.paused) || (b.videoWidth * b.videoHeight - a.videoWidth * a.videoHeight));
      if (!vids.length) return false;
      await vids[0].requestPictureInPicture();
      return true;
    } catch (_) { return false; }
  };

  // Page-dark-mode toggle (core calls window.__oxideToggleDark())
  window.__oxideToggleDark = function() {
    let st = document.getElementById("__oxide_dark");
    if (st) { st.remove(); return false; }
    st = document.createElement("style");
    st.id = "__oxide_dark";
    st.textContent = "html{filter:invert(1) hue-rotate(180deg)!important;background:#fff}img,video,canvas,picture,svg image,iframe{filter:invert(1) hue-rotate(180deg)!important}";
    (document.head || document.documentElement).appendChild(st);
    return true;
  };

  // Reader mode (core calls window.__oxideToggleReader())
  window.__oxideToggleReader = function() {
    const ex = document.getElementById("__oxide_reader");
    if (ex) { ex.remove(); document.documentElement.style.overflow = ""; return false; }
    let best = document.querySelector("article") || document.querySelector("main") || document.querySelector("[role=main]");
    if (!best) {
      let score = 0;
      document.querySelectorAll("div,section").forEach((n) => {
        const s = Array.from(n.children).filter((c) => c.tagName === "P").reduce((a, c) => a + c.textContent.length, 0);
        if (s > score) { score = s; best = n; }
      });
    }
    best = best || document.body;
    const wrap = document.createElement("div");
    wrap.id = "__oxide_reader";
    wrap.style.cssText = "position:fixed;inset:0;z-index:2147483647;overflow:auto;background:#faf7f0;color:#222;font:19px/1.75 Georgia,'Segoe UI',serif;";
    const box = document.createElement("div");
    box.style.cssText = "max-width:720px;margin:0 auto;padding:48px 24px 96px;";
    const h = document.createElement("h1");
    h.textContent = document.title;
    h.style.cssText = "font-size:32px;line-height:1.25;margin:0 0 24px;";
    box.appendChild(h);
    const body = document.createElement("div");
    best.querySelectorAll("h1,h2,h3,h4,p,ul,ol,blockquote,pre,img,figure").forEach((n) => {
      if (n.closest("nav,aside,footer,header,form,script,style") && !n.closest("article")) return;
      if (n.tagName === "IMG") { if (n.closest("figure")) return; const i = document.createElement("img"); i.src = n.currentSrc || n.src; i.style.cssText = "max-width:100%;height:auto;display:block;margin:16px auto;"; body.appendChild(i); return; }
      if (n.parentElement && n.parentElement.closest("ul,ol,blockquote,figure") && n.tagName !== "UL" && n.tagName !== "OL") return;
      const c = n.cloneNode(true);
      c.removeAttribute("style"); c.removeAttribute("class");
      c.querySelectorAll("script,style").forEach((x) => x.remove());
      c.querySelectorAll("img").forEach((x) => { x.style.cssText = "max-width:100%;height:auto;"; });
      c.style.margin = "0 0 1em";
      body.appendChild(c);
    });
    if (!body.children.length) body.textContent = best.innerText;
    box.appendChild(body);
    const close = document.createElement("button");
    close.textContent = "× Okuma modundan çık";
    close.style.cssText = "position:fixed;top:12px;right:16px;padding:6px 12px;border:1px solid #ccc;border-radius:6px;background:#fff;cursor:pointer;font:13px 'Segoe UI',sans-serif;";
    close.onclick = () => window.__oxideToggleReader();
    wrap.append(box, close);
    document.documentElement.appendChild(wrap);
    document.documentElement.style.overflow = "hidden";
    return true;
  };

  // Page context menu (rendered inside the page; actions go over IPC)
  let menuEl = null;
  function closeMenu() { if (menuEl) { menuEl.remove(); menuEl = null; } }
  window.addEventListener("mousedown", (e) => { if (menuEl && !menuEl.contains(e.target)) closeMenu(); }, true);
  window.addEventListener("scroll", closeMenu, true);
  window.addEventListener("blur", closeMenu);
  window.addEventListener("keydown", (e) => { if (e.key === "Escape") closeMenu(); }, true);

  window.addEventListener("contextmenu", function(e) {
    if (!window.ipc) return;
    const t = e.target;
    if (t && t.closest && t.closest("input,textarea,select,[contenteditable=''],[contenteditable='true']")) return;
    e.preventDefault();
    closeMenu();
    const a = t.closest ? t.closest("a[href]") : null;
    const img = t.tagName === "IMG" ? t : (t.closest ? t.closest("img") : null);
    const sel = String(window.getSelection ? window.getSelection() : "").trim();
    const copy = (s) => { try { navigator.clipboard.writeText(s); } catch (_) {} };
    const items = [];
    if (a) {
      items.push(["Bağlantıyı Yeni Sekmede Aç", () => send({ type: "new_tab", url: a.href })]);
      items.push(["Bağlantı Adresini Kopyala", () => copy(a.href)]);
      items.push(null);
    }
    if (img) {
      const src = img.currentSrc || img.src;
      items.push(["Resmi Yeni Sekmede Aç", () => send({ type: "new_tab", url: src })]);
      items.push(["Resim Adresini Kopyala", () => copy(src)]);
      items.push(null);
    }
    if (sel) { items.push(["Kopyala", () => document.execCommand("copy")]); items.push(null); }
    items.push(["Geri", () => send({ type: "back" })]);
    items.push(["İleri", () => send({ type: "forward" })]);
    items.push(["Yenile", () => send({ type: "reload" })]);
    items.push(null);
    items.push(["Farklı Kaydet...", () => send({ type: "save_page" })]);
    items.push(["Yazdır...", () => send({ type: "print_page" })]);
    items.push(["Okuma Modu", () => window.__oxideToggleReader()]);
    items.push(["Kaynak Görüntüle", () => send({ type: "view_source" })]);
    items.push(["İncele", () => send({ type: "open_devtools" })]);

    const m = document.createElement("div");
    m.style.cssText = "position:fixed;z-index:2147483647;min-width:210px;background:#1e2128;color:#e6e8ee;border:1px solid #313540;border-radius:9px;padding:4px;box-shadow:0 8px 24px rgba(0,0,0,.45);font:12.5px 'Segoe UI',sans-serif;user-select:none;";
    items.forEach((it) => {
      if (!it) { const d = document.createElement("div"); d.style.cssText = "height:1px;background:#313540;margin:4px 6px;"; m.appendChild(d); return; }
      const b = document.createElement("div");
      b.textContent = it[0];
      b.style.cssText = "padding:6px 10px;border-radius:5px;cursor:pointer;";
      b.onmouseenter = () => { b.style.background = "#2b303b"; };
      b.onmouseleave = () => { b.style.background = "transparent"; };
      b.onmousedown = (ev) => { ev.preventDefault(); ev.stopPropagation(); closeMenu(); it[1](); };
      m.appendChild(b);
    });
    document.documentElement.appendChild(m);
    menuEl = m;
    const w = m.offsetWidth, h = m.offsetHeight;
    m.style.left = Math.max(4, Math.min(e.clientX, window.innerWidth - w - 4)) + "px";
    m.style.top = Math.max(4, Math.min(e.clientY, window.innerHeight - h - 4)) + "px";
  }, true);

  // Selection Quick Action Bar (Copy / Search / Translate / Save to Notes / Read Aloud TTS)
  let selBar = null;
  let speaking = false;
  function closeSelBar() { if (selBar) { selBar.remove(); selBar = null; } }
  window.addEventListener("mousedown", (e) => { if (selBar && !selBar.contains(e.target)) closeSelBar(); }, true);
  window.addEventListener("scroll", closeSelBar, true);
  window.addEventListener("keydown", (e) => { if (e.key === "Escape") closeSelBar(); }, true);

  document.addEventListener("mouseup", (e) => {
    if (!window.ipc || location.hostname === "oxide.localhost") return;
    if (e.button !== 0) return;
    if (selBar && selBar.contains(e.target)) return;
    const t = e.target;
    if (t && t.closest && t.closest("input,textarea,select,[contenteditable=''],[contenteditable='true']")) {
      closeSelBar();
      return;
    }
    setTimeout(() => {
      const sel = window.getSelection ? window.getSelection() : null;
      const text = sel ? String(sel).trim() : "";
      if (!text || text.length < 2 || text.length > 4000 || !sel.rangeCount) {
        closeSelBar();
        return;
      }
      const rect = sel.getRangeAt(0).getBoundingClientRect();
      if (!rect || (rect.width === 0 && rect.height === 0)) {
        closeSelBar();
        return;
      }
      closeSelBar();
      const bar = document.createElement("div");
      bar.id = "__oxide_sel_bar";
      bar.style.cssText = "position:fixed;z-index:2147483646;display:flex;align-items:center;gap:3px;padding:4px 6px;background:#181b22;color:#e6e8ee;border:1px solid #353a47;border-radius:9px;box-shadow:0 8px 24px rgba(0,0,0,.48);font:12px 'Segoe UI',system-ui,sans-serif;user-select:none;";
      const mkBtn = (label, fn) => {
        const b = document.createElement("button");
        b.type = "button";
        b.textContent = label;
        b.style.cssText = "border:none;background:transparent;color:#e6e8ee;padding:4px 8px;border-radius:6px;cursor:pointer;font:12px 'Segoe UI',system-ui,sans-serif;white-space:nowrap;";
        b.onmouseenter = () => { b.style.background = "#2b303c"; };
        b.onmouseleave = () => { b.style.background = "transparent"; };
        b.onmousedown = (ev) => { ev.preventDefault(); ev.stopPropagation(); fn(b); };
        return b;
      };
      bar.appendChild(mkBtn("📋 Kopyala", (b) => {
        try { navigator.clipboard.writeText(text); } catch (_) { try { document.execCommand("copy"); } catch (__) {} }
        b.textContent = "✓ Kopyalandı";
        setTimeout(closeSelBar, 450);
      }));
      bar.appendChild(mkBtn("🔍 Ara", () => {
        closeSelBar();
        send({ type: "new_tab", url: text });
      }));
      bar.appendChild(mkBtn("🌐 Çevir", () => {
        closeSelBar();
        send({ type: "new_tab", url: "https://translate.google.com/?sl=auto&tl=tr&text=" + encodeURIComponent(text.slice(0, 1500)) + "&op=translate" });
      }));
      bar.appendChild(mkBtn("📝 Not Al", (b) => {
        send({ type: "quick_save_note", title: (document.title || location.hostname || "Alıntı").slice(0, 80), body: text + "\n\n— " + location.href });
        b.textContent = "✓ Notlara Eklendi";
        setTimeout(closeSelBar, 650);
      }));
      if (window.speechSynthesis) {
        bar.appendChild(mkBtn(speaking ? "⏹ Durdur" : "🔊 Oku", (b) => {
          if (speaking) {
            window.speechSynthesis.cancel();
            speaking = false;
            b.textContent = "🔊 Oku";
          } else {
            window.speechSynthesis.cancel();
            const u = new SpeechSynthesisUtterance(text.slice(0, 1200));
            u.onend = () => { speaking = false; };
            u.onerror = () => { speaking = false; };
            speaking = true;
            window.speechSynthesis.speak(u);
            b.textContent = "⏹ Durdur";
          }
        }));
      }
      document.documentElement.appendChild(bar);
      selBar = bar;
      const bw = bar.offsetWidth, bh = bar.offsetHeight;
      const left = Math.max(8, Math.min(rect.left + rect.width / 2 - bw / 2, window.innerWidth - bw - 8));
      const top = rect.top > bh + 12 ? rect.top - bh - 8 : Math.min(window.innerHeight - bh - 8, rect.bottom + 8);
      bar.style.left = left + "px";
      bar.style.top = top + "px";
    }, 25);
  }, true);
})();
"##;

pub const OVERLAY_HTML: &str = r##"<!DOCTYPE html>
<html lang="tr" data-theme="dark">
<head>
<meta charset="UTF-8" />
<style>
  :root {
    --bg-input: #14161c;
    --bg-popup: #1e2128;
    --bg-popup-hover: #2b303b;
    --border: #313540;
    --text: #e6e8ee;
    --text-muted: #8b91a0;
    --accent: #f97316;
    --accent-soft: rgba(249, 115, 22, 0.18);
    --green: #22c55e;
    --star: #facc15;
  }
  [data-theme="light"] {
    --bg-input: #ffffff;
    --bg-popup: #ffffff;
    --bg-popup-hover: #eef1f6;
    --border: #cfd5e0;
    --text: #1a1e26;
    --text-muted: #5b6374;
    --accent: #ea580c;
    --accent-soft: rgba(234, 88, 12, 0.14);
    --green: #16a34a;
    --star: #eab308;
  }
  [data-theme="midnight"] {
    --bg-input: #07090e;
    --bg-popup: #10141f;
    --bg-popup-hover: #1a2133;
    --border: #1e2638;
    --text: #e8ecf6;
    --text-muted: #7f8ca8;
    --accent: #fb923c;
    --accent-soft: rgba(251, 146, 60, 0.16);
    --green: #22c55e;
    --star: #facc15;
  }
  [data-theme="gx-crimson"] {
    --bg-input: #08060c; --bg-popup: #14101d; --bg-popup-hover: #241930; --border: #3d182b;
    --text: #f3eff7; --text-muted: #a192b2; --accent: #fa1e4e; --accent-soft: rgba(250, 30, 78, 0.20);
    --green: #22c55e; --star: #facc15;
  }
  [data-theme="gx-violet"] {
    --bg-input: #07050f; --bg-popup: #140f26; --bg-popup-hover: #231a40; --border: #392466;
    --text: #f1ecff; --text-muted: #9e8ec4; --accent: #a855f7; --accent-soft: rgba(168, 85, 247, 0.20);
    --green: #22c55e; --star: #facc15;
  }
  [data-theme="gx-cyber"] {
    --bg-input: #050a08; --bg-popup: #0f1c16; --bg-popup-hover: #193025; --border: #1d4a32;
    --text: #e9f7ef; --text-muted: #7fa890; --accent: #22c55e; --accent-soft: rgba(34, 197, 94, 0.20);
    --green: #22c55e; --star: #facc15;
  }
  [data-theme="gx-subzero"] {
    --bg-input: #040a10; --bg-popup: #0d1d29; --bg-popup-hover: #163042; --border: #1b4661;
    --text: #eaf6fc; --text-muted: #7fa6bd; --accent: #06b6d4; --accent-soft: rgba(6, 182, 212, 0.20);
    --green: #22c55e; --star: #facc15;
  }
  [data-incognito="true"] {
    --bg-input: #140f1f;
    --bg-popup: #211932;
    --bg-popup-hover: #30244a;
    --border: #3a2d54;
    --accent: #a855f7;
    --accent-soft: rgba(168, 85, 247, 0.22);
  }
  * { box-sizing: border-box; margin: 0; padding: 0; user-select: none; }
  html, body {
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: var(--bg-popup);
    color: var(--text);
    font-family: "Segoe UI", system-ui, -apple-system, sans-serif;
    font-size: 12.5px;
    border: 1px solid var(--border);
  }
  #overlay-root {
    width: 100%;
    height: 100%;
    padding: 6px;
    overflow-y: auto;
    overflow-x: hidden;
  }
  #overlay-root::-webkit-scrollbar { width: 6px; }
  #overlay-root::-webkit-scrollbar-thumb { background: var(--border); border-radius: 3px; }
  h4 { font-size: 11px; font-weight: 600; color: var(--text-muted); text-transform: uppercase; letter-spacing: .04em; padding: 6px 8px 4px; }
  input[type=text], input[type=password], input:not([type]) {
    width: 100%; height: 28px; border: 1px solid var(--border); border-radius: 6px;
    background: var(--bg-input); color: var(--text); padding: 0 8px; outline: none; user-select: text; margin-bottom: 6px;
    font-size: 12.5px;
  }
  .media-card { padding: 6px 4px; display: flex; flex-direction: column; gap: 6px; }
  .media-head { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .media-title { font-weight: 600; font-size: 12.5px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .media-sub { font-size: 11px; color: var(--text-muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .media-actions { display: flex; gap: 4px; align-items: center; }
  .media-actions .popup-btn { flex: 1; padding: 0 6px; height: 26px; font-size: 12px; }
  input:focus { border-color: var(--accent); }
  .ctx-item {
    width: 100%; height: 27px; padding: 0 10px; border: none; border-radius: 5px;
    background: transparent; color: var(--text); font-size: 12.5px; text-align: left;
    cursor: pointer; display: flex; align-items: center; gap: 8px;
    white-space: nowrap; flex-shrink: 0;
  }
  .ctx-item:hover, .ctx-item.selected { background: var(--bg-popup-hover); }
  .ctx-item:disabled { opacity: 0.4; cursor: default; }
  .ctx-item:disabled:hover { background: transparent; }
  .ctx-item.danger:hover { background: rgba(239, 68, 68, 0.16); color: #f87171; }
  .ctx-item .kbd { margin-left: auto; color: var(--text-muted); font-size: 11px; }
  .ctx-divider { height: 1px; background: var(--border); margin: 4px 6px; }
  .popup-row { display: flex; gap: 6px; align-items: center; padding: 2px 4px; }
  .popup-btn {
    height: 28px; padding: 0 12px; border: 1px solid var(--border); border-radius: 6px;
    background: var(--bg-input); color: var(--text); cursor: pointer; font-size: 12px;
  }
  .popup-btn:hover { border-color: var(--text-muted); }
  .popup-btn.primary { background: var(--accent); border-color: var(--accent); color: #fff; }
  .popup-btn.danger:hover { color: #f87171; border-color: #f87171; }
  .zoom-row { display: flex; align-items: center; justify-content: space-between; padding: 4px 10px; }
  .zoom-row .popup-btn { width: 30px; padding: 0; }
  .site-row { display: flex; justify-content: space-between; align-items: center; padding: 6px 8px; border-radius: 6px; }
  .site-row[data-ox-act]:hover { background: var(--bg-popup-hover); }
  .dl-bar { width: 100%; height: 4px; border-radius: 2px; background: var(--border); overflow: hidden; margin-top: 5px; }
  .dl-bar > div { height: 100%; background: var(--accent); }
  .tabsearch-list { max-height: 260px; overflow-y: auto; }
  .pal-item { display: flex; gap: 8px; align-items: center; }
  .pal-tag { margin-left: auto; font-size: 10.5px; color: var(--text-muted); }
  .sp-tabs { display: flex; gap: 4px; padding: 2px 2px 6px; }
  .sp-tabs .popup-btn.on { background: var(--accent-soft); border-color: var(--accent); }
  .sp-list { max-height: 340px; overflow-y: auto; }
  .qr-box { display: flex; flex-direction: column; align-items: center; gap: 8px; padding: 8px; }
  .qr-canvas-wrap { background: #ffffff; padding: 10px; border-radius: 8px; display: flex; }
  .qr-url { width: 100%; font-size: 11px; color: var(--text-muted); text-align: center; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ac-item {
    height: 34px; padding: 0 10px; border-radius: 6px; display: flex; align-items: center; gap: 8px;
    cursor: pointer; color: var(--text); font-size: 12.5px;
  }
  .ac-item:hover, .ac-item.selected { background: var(--bg-popup-hover); }
  .ac-item.calc { background: var(--accent-soft); border: 1px solid rgba(249, 115, 22, 0.35); }
  .ac-item.calc .ac-title { font-weight: 700; color: var(--accent); max-width: 65%; }
  .ac-kind { font-size: 12px; width: 16px; text-align: center; flex-shrink: 0; color: var(--accent); }
  .ac-title { font-weight: 500; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 45%; }
  .ac-sep { color: var(--text-muted); opacity: 0.5; }
  .ac-url { flex: 1; color: var(--text-muted); font-size: 11.5px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
</style>
</head>
<body>
  <div id="overlay-root"></div>
<script>
(() => {
  const root = document.getElementById("overlay-root");
  function send(msg) {
    if (window.ipc && typeof window.ipc.postMessage === "function") {
      window.ipc.postMessage(JSON.stringify(msg));
    }
  }
  window.oxRenderOverlay = (payload) => {
    document.documentElement.setAttribute("data-theme", payload.theme || "dark");
    document.documentElement.setAttribute("data-incognito", payload.incognito ? "true" : "false");
    const keepId = payload.keep_inp_id;
    const keepVal = payload.keep_val;
    root.innerHTML = payload.html || "";
    if (typeof keepId === "number") {
      const inp = root.querySelector('[data-ox-inp="' + keepId + '"]');
      if (inp) {
        if (typeof keepVal === "string") inp.value = keepVal;
        inp.focus();
        try { inp.setSelectionRange(inp.value.length, inp.value.length); } catch (_) {}
      }
    } else if (payload.focus_input) {
      const inp = root.querySelector("input");
      if (inp) { inp.focus(); try { inp.select(); } catch (_) {} }
    }
    requestAnimationFrame(() => {
      const exactH = Math.ceil(root.scrollHeight) + 2;
      if (exactH > 20) {
        send({ type: "resize_overlay", height: exactH });
      }
    });
  };
  root.addEventListener("mousedown", (e) => {
    const act = e.target.closest("[data-ox-act]");
    if (act) {
      e.preventDefault();
      e.stopPropagation();
      send({ type: "overlay_act", id: Number(act.getAttribute("data-ox-act")) });
    }
  });
  root.addEventListener("input", (e) => {
    const inp = e.target.closest("[data-ox-inp]");
    if (inp) {
      send({ type: "overlay_input", id: Number(inp.getAttribute("data-ox-inp")), value: inp.value, key: "" });
    }
  });
  root.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      e.preventDefault();
      send({ type: "close_overlay" });
      return;
    }
    const inp = e.target.closest("[data-ox-inp]");
    if (inp && (e.key === "Enter" || e.key === "ArrowDown" || e.key === "ArrowUp")) {
      e.preventDefault();
      send({ type: "overlay_input", id: Number(inp.getAttribute("data-ox-inp")), value: inp.value, key: e.key });
    }
  });
})();
</script>
</body>
</html>
"##;

pub const SIDEBAR_WIDTH: f64 = 44.0;

pub const SIDEBAR_HTML: &str = r##"<!DOCTYPE html>
<html lang="tr" data-theme="dark">
<head>
<meta charset="UTF-8" />
<style>
  :root {
    --bg: #12141a; --border: #272b36; --text: #d6dae4; --muted: #8b91a0;
    --hover: rgba(255,255,255,0.09); --accent: #f97316; --accent-soft: rgba(249,115,22,0.20);
    --green: #22c55e; --red: #ef4444;
  }
  [data-theme="light"] {
    --bg: #ebedf2; --border: #cfd5e0; --text: #1a1e26; --muted: #5b6374;
    --hover: rgba(0,0,0,0.07); --accent: #ea580c; --accent-soft: rgba(234,88,12,0.16);
  }
  [data-theme="midnight"] {
    --bg: #0b0e17; --border: #1e2638; --text: #e8ecf6; --muted: #7f8ca8;
    --hover: rgba(255,255,255,0.08); --accent: #38bdf8; --accent-soft: rgba(56,189,248,0.18);
  }
  [data-theme="gx-crimson"] {
    --bg: #0c0914; --border: #3d182b; --text: #f3eff7; --muted: #a192b2;
    --hover: rgba(250,30,78,0.16); --accent: #fa1e4e; --accent-soft: rgba(250,30,78,0.24);
  }
  [data-theme="gx-violet"] {
    --bg: #0c0818; --border: #392466; --text: #f1ecff; --muted: #9e8ec4;
    --hover: rgba(168,85,247,0.16); --accent: #a855f7; --accent-soft: rgba(168,85,247,0.24);
  }
  [data-theme="gx-cyber"] {
    --bg: #07100c; --border: #1d4a32; --text: #e9f7ef; --muted: #7fa890;
    --hover: rgba(34,197,94,0.16); --accent: #22c55e; --accent-soft: rgba(34,197,94,0.24);
  }
  [data-theme="gx-subzero"] {
    --bg: #071018; --border: #1b4661; --text: #eaf6fc; --muted: #7fa6bd;
    --hover: rgba(6,182,212,0.16); --accent: #06b6d4; --accent-soft: rgba(6,182,212,0.24);
  }
  [data-incognito="true"] {
    --bg: #181224; --border: #3a2d54; --accent: #a855f7; --accent-soft: rgba(168,85,247,0.24);
  }
  * { box-sizing: border-box; margin: 0; padding: 0; user-select: none; }
  html, body {
    width: 100%; height: 100%; overflow: hidden;
    background: var(--bg); color: var(--text);
    border-right: 1px solid var(--border);
    font-family: "Segoe UI", system-ui, sans-serif;
  }
  .rail {
    height: 100%; display: flex; flex-direction: column; align-items: center;
    padding: 6px 0; gap: 3px; overflow-y: auto; overflow-x: hidden;
  }
  .rail::-webkit-scrollbar { width: 0; }
  .sb-btn {
    width: 34px; height: 34px; border: none; border-radius: 9px;
    background: transparent; color: var(--muted); font-size: 15px;
    cursor: pointer; display: flex; align-items: center; justify-content: center;
    position: relative; flex-shrink: 0; transition: background .12s, color .12s;
  }
  .sb-btn:hover { background: var(--hover); color: var(--text); }
  .sb-btn.active {
    background: var(--accent-soft); color: var(--accent);
    box-shadow: inset 2px 0 0 var(--accent);
  }
  .sb-btn.vpn-on { color: var(--green); background: rgba(34,197,94,0.15); }
  .sb-btn.panic-on { color: #fff; background: var(--red); animation: pulse 1.2s infinite; }
  @keyframes pulse { 0%,100%{opacity:1} 50%{opacity:.65} }
  .sep { width: 22px; height: 1px; background: var(--border); margin: 4px 0; flex-shrink: 0; }
  .spacer { flex: 1; }
  .ws-dot {
    position: absolute; right: 3px; bottom: 3px; width: 6px; height: 6px;
    border-radius: 50%; background: var(--accent); display: none;
  }
  .sb-btn.has-tabs .ws-dot { display: block; }
</style>
</head>
<body>
  <div class="rail">
    <button class="sb-btn" id="ws-0" title="Çalışma Alanı 1: Genel" onclick="send({type:'switch_workspace',workspace:0})">&#127760;<span class="ws-dot"></span></button>
    <button class="sb-btn" id="ws-1" title="Çalışma Alanı 2: İş / Kod" onclick="send({type:'switch_workspace',workspace:1})">&#128187;<span class="ws-dot"></span></button>
    <button class="sb-btn" id="ws-2" title="Çalışma Alanı 3: Oyun / Medya" onclick="send({type:'switch_workspace',workspace:2})">&#127918;<span class="ws-dot"></span></button>
    <div class="sep"></div>
    <button class="sb-btn" id="sb-gxctl" title="Oxide Core (RAM / CPU / Ağ Limiter & VPN)" onclick="send({type:'navigate',url:'oxide://core'})">&#127899;</button>
    <button class="sb-btn" id="sb-vpn" title="Gömülü VPN Aç / Kapat" onclick="send({type:'vpn_toggle',region:'',custom_proxy:''})">&#128737;</button>
    <button class="sb-btn" id="sb-corner" title="Keşfet (Oyunlar, Fırsatlar & Gündem)" onclick="send({type:'navigate',url:'oxide://discover'})">&#127922;</button>
    <button class="sb-btn" id="sb-clean" title="Temizleyici (Veri & Önbellek Temizle)" onclick="send({type:'navigate',url:'oxide://clear-data'})">&#129529;</button>
    <div class="sep"></div>
    <button class="sb-btn" title="WhatsApp Web" onclick="send({type:'new_tab',url:'https://web.whatsapp.com/'})">&#128172;</button>
    <button class="sb-btn" title="Discord" onclick="send({type:'new_tab',url:'https://discord.com/app'})">&#127911;</button>
    <button class="sb-btn" title="Spotify Web" onclick="send({type:'new_tab',url:'https://open.spotify.com/'})">&#127925;</button>
    <button class="sb-btn" title="Twitch" onclick="send({type:'new_tab',url:'https://www.twitch.tv/'})">&#128250;</button>
    <button class="sb-btn" title="ChatGPT" onclick="send({type:'new_tab',url:'https://chatgpt.com/'})">&#129302;</button>
    <div class="spacer"></div>
    <button class="sb-btn" id="sb-sound" title="Arayüz & Klavye Sesleri Aç / Kapat" onclick="send({type:'toggle_gx_sounds'})">&#128264;</button>
    <button class="sb-btn" id="sb-panic" title="Panik Tuşu (Ctrl+Shift+Space): Sekmeleri Gizle, Medyayı Duraklat & Güvenli Sayfaya Geç" onclick="send({type:'toggle_panic'})">&#128680;</button>
    <button class="sb-btn" id="sb-pass" title="Şifre Kasası" onclick="send({type:'navigate',url:'oxide://passwords'})">&#128273;</button>
    <button class="sb-btn" title="Notlar" onclick="send({type:'navigate',url:'oxide://notes'})">&#128221;</button>
    <button class="sb-btn" title="Ayarlar" onclick="send({type:'navigate',url:'oxide://settings'})">&#9881;</button>
  </div>
<script>
  function send(msg) {
    if (window.ipc && typeof window.ipc.postMessage === "function") {
      window.ipc.postMessage(JSON.stringify(msg));
    }
  }
  window.oxUpdateSidebar = (st) => {
    document.documentElement.setAttribute("data-theme", st.theme || "dark");
    document.documentElement.setAttribute("data-incognito", st.incognito ? "true" : "false");
    const ws = st.active_workspace || 0;
    const counts = st.workspace_counts || [0, 0, 0];
    for (let i = 0; i < 3; i++) {
      const el = document.getElementById("ws-" + i);
      if (el) {
        el.classList.toggle("active", i === ws);
        el.classList.toggle("has-tabs", (counts[i] || 0) > 0);
      }
    }
    const vpnBtn = document.getElementById("sb-vpn");
    if (vpnBtn) {
      const on = Boolean(st.vpn && st.vpn.state === "connected");
      vpnBtn.classList.toggle("vpn-on", on);
      vpnBtn.title = on ? "VPN Bağlı (" + (st.vpn.exit_ip || "") + ") — Kapatmak için tıkla" : "Gömülü VPN Kapalı — Açmak için tıkla";
    }
    const sndBtn = document.getElementById("sb-sound");
    if (sndBtn) {
      sndBtn.textContent = st.gx_sounds_enabled ? "🔊" : "🔇";
      sndBtn.classList.toggle("active", Boolean(st.gx_sounds_enabled));
    }
    const pBtn = document.getElementById("sb-panic");
    if (pBtn) pBtn.classList.toggle("panic-on", Boolean(st.panic_active));
    const gBtn = document.getElementById("sb-gxctl");
    if (gBtn) gBtn.classList.toggle("active", st.active_url === "oxide://core" || st.active_url === "oxide://gx-control");
    const cBtn = document.getElementById("sb-corner");
    if (cBtn) cBtn.classList.toggle("active", st.active_url === "oxide://discover" || st.active_url === "oxide://gx-corner");
    const pwBtn = document.getElementById("sb-pass");
    if (pwBtn) pwBtn.classList.toggle("active", st.active_url === "oxide://passwords");
  };
</script>
</body>
</html>
"##;
