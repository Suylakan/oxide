#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod adblock;
mod pages;
mod storage;
mod system;
mod ui;
mod url_util;
mod vpn;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::process::Command;
use std::sync::{
    Arc, Mutex, RwLock,
    atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Fullscreen, Icon, ResizeDirection, Window, WindowBuilder},
};
use wry::{
    NewWindowResponse, PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder,
    dpi::{LogicalPosition as WryLogicalPosition, LogicalSize as WryLogicalSize},
    http::{Response, header::CONTENT_TYPE},
};

use adblock::{FilterSet, should_block_request};
use pages::{NoteView, ProcessMemInfo, ReadingItemView, TaskTabInfo};
use storage::{Bookmark, PERMISSION_KINDS, SavedTab, SessionData, Store, data_dir};
use system::{LaunchArgs, Notes, ReadingList};
use ui::{CHROME_HTML, OVERLAY_HTML, SIDEBAR_HTML, SIDEBAR_WIDTH, TAB_INIT_SCRIPT, chrome_height_full};
use url_util::{extract_host, fallback_title, to_display_url, to_webview_url};
use vpn::{VpnEngine, VpnStatusDto};

const HIBERNATE_CHECK_INTERVAL: Duration = Duration::from_secs(15);
const ICON_32_RGBA: &[u8] = include_bytes!("../assets/icon_32.rgba");

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum IpcCommand {
    ChromeReady,
    DragWindow,
    ResizeWindow {
        direction: String,
    },
    WindowMinimize,
    ToggleMaximize,
    WindowClose,
    ToggleFullscreen,
    OpenDevtools,
    PrintPage,
    ToggleReaderMode,
    TogglePageDark,
    TogglePip,
    CapturePage {
        #[serde(default)]
        full: bool,
    },
    SavePage,
    ViewSource,
    OpenClearData,
    ToggleMuteActive,
    OpenTabSearch,
    OpenCommandPalette,
    NewIncognitoWindow,
    #[allow(dead_code)]
    SetDropdownOpen {
        open: bool,
        #[serde(default)]
        height: f64,
    },
    ResizeOverlay {
        height: f64,
    },
    ShowOverlay {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        html: String,
        #[serde(default)]
        focus_input: bool,
    },
    UpdateOverlayHtml {
        html: String,
        #[serde(default)]
        height: Option<f64>,
        #[serde(default)]
        keep_inp_id: Option<usize>,
        #[serde(default)]
        keep_val: Option<String>,
    },
    CloseOverlay,
    OverlayAct {
        id: usize,
    },
    OverlayInput {
        id: usize,
        value: String,
        #[serde(default)]
        key: String,
    },
    VpnToggle {
        #[serde(default)]
        region: String,
        #[serde(default)]
        custom_proxy: String,
    },
    VpnSetRegion {
        region: String,
    },
    UpdateGxSettings {
        gx_sidebar_enabled: bool,
        gx_sounds_enabled: bool,
        gx_sound_volume: u8,
        gx_ram_limiter_enabled: bool,
        gx_ram_limit_mb: u64,
        gx_ram_hard_limit: bool,
        gx_cpu_limiter_enabled: bool,
        gx_cpu_limit_pct: u8,
        gx_net_limiter_enabled: bool,
        gx_net_limit_mbps: u32,
        gx_force_dark_pages: bool,
        #[serde(default)]
        gx_panic_url: String,
        #[serde(default)]
        vpn_region: String,
        #[serde(default)]
        vpn_custom_proxy: String,
        #[serde(default)]
        memory_profile: String,
        #[serde(default)]
        auto_suspend_seconds: Option<u64>,
        #[serde(default)]
        trim_on_minimize: Option<bool>,
    },
    OptimizeMemory,
    SwitchWorkspace {
        workspace: u8,
    },
    ToggleGxSidebar,
    ToggleGxSounds,
    TogglePanic,
    NewTab {
        url: Option<String>,
    },
    SelectTab {
        id: u64,
    },
    SelectTabIndex {
        index: usize,
    },
    CloseTab {
        id: u64,
    },
    CloseActiveTab,
    ReopenClosedTab,
    NextTab,
    PrevTab,
    MoveTab {
        from_id: u64,
        to_id: u64,
    },
    ReloadTab {
        id: u64,
    },
    DuplicateTab {
        id: u64,
    },
    TogglePinTab {
        id: u64,
    },
    ToggleMuteTab {
        id: u64,
    },
    GroupTab {
        id: u64,
        color: String,
    },
    UngroupTab {
        id: u64,
    },
    ToggleSplitView {
        #[serde(default)]
        id: Option<u64>,
    },
    SwapSplitView,
    CloseSplitView,
    CreateProfile {
        name: String,
    },
    LaunchProfile {
        name: String,
    },
    HibernateTab {
        id: u64,
    },
    CloseOtherTabs {
        id: u64,
    },
    CloseTabsToRight {
        id: u64,
    },
    Navigate {
        url: String,
    },
    Back,
    Forward,
    Reload,
    FocusAddress,
    QuerySuggestions {
        query: String,
    },
    HibernateInactive,
    ToggleAdblock,
    ToggleSiteWhitelist {
        #[serde(default)]
        host: Option<String>,
    },
    SetCustomFilters {
        text: String,
    },
    AddSearchEngine {
        name: String,
        keyword: String,
        url_template: String,
    },
    RemoveSearchEngine {
        name: String,
    },
    ToggleBookmark,
    EditBookmark {
        url: String,
        title: String,
        #[serde(default)]
        folder: String,
    },
    RemoveBookmark {
        url: String,
    },
    ImportBookmarks {
        format: String,
        content: String,
    },
    ExportBookmarks,
    ToggleBookmarksBar,
    AddReadingList,
    AddReadingItem {
        url: String,
        title: String,
    },
    ToggleReadingItem {
        url: String,
    },
    RemoveReadingItem {
        url: String,
    },
    SaveNote {
        #[serde(default)]
        id: u64,
        title: String,
        body: String,
    },
    QuickSaveNote {
        title: String,
        body: String,
    },
    DeleteNote {
        id: u64,
    },
    MediaControl {
        tab_id: u64,
        action: String,
    },
    SavePassword {
        host: String,
        username: String,
        password: String,
    },
    DeletePassword {
        id: u64,
    },
    FillPassword {
        id: u64,
    },
    RestoreCrashSession,
    DismissCrashSession,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    OpenFindBar,
    ToggleFindBar {
        open: bool,
    },
    FindInPage {
        query: String,
        #[serde(default)]
        backwards: bool,
    },
    FindClear,
    SetSitePermission {
        permission: String,
        value: String,
        #[serde(default)]
        host: Option<String>,
    },
    ClearSitePermissions {
        host: String,
    },
    ClearSiteData {
        #[serde(default)]
        host: Option<String>,
    },
    DeleteHistoryItem {
        url: String,
        visited_at: u64,
    },
    ClearHistory,
    OpenDownloadFolder {
        path: String,
    },
    ClearDownloads,
    ClearBrowsingData {
        #[serde(default)]
        history: bool,
        #[serde(default)]
        downloads: bool,
        #[serde(default)]
        cookies: bool,
        #[serde(default)]
        cache: bool,
    },
    UpdateSettings {
        search_engine: String,
        #[serde(default)]
        theme: Option<String>,
        #[serde(default)]
        homepage: Option<String>,
        auto_hibernate_minutes: u64,
        adblock_enabled: bool,
        restore_session: bool,
        show_bookmarks_bar: bool,
        #[serde(default)]
        custom_filters: Option<String>,
        #[serde(default)]
        clear_data_on_exit: Option<bool>,
        #[serde(default)]
        user_agent: Option<String>,
    },
}

#[derive(Debug)]
enum UserEvent {
    Command(IpcCommand),
    TabTitleChanged { tab_id: u64, title: String },
    TabUrlChanged { tab_id: u64, url: String },
    TabLoadingChanged { tab_id: u64, loading: bool },
    TabAudioChanged { tab_id: u64, playing: bool },
    OpenUrlInNewTab { url: String },
    ExternalLaunch(LaunchArgs),
    BlockedHit,
    DownloadUpdated,
    ContentFocused,
    VpnUpdated,
    TabFullscreenChanged { tab_id: u64, fullscreen: bool },
}

#[derive(Serialize)]
struct TabStateDto {
    id: u64,
    title: String,
    url: String,
    sleeping: bool,
    suspended: bool,
    pinned: bool,
    is_loading: bool,
    muted: bool,
    playing_audio: bool,
    group_id: Option<u64>,
    group_color: Option<String>,
}

#[derive(Serialize)]
struct DownloadSummaryDto {
    filename: String,
    state: String,
    progress: f64,
}

#[derive(Serialize)]
struct MediaTabDto {
    id: u64,
    title: String,
    host: String,
    playing_audio: bool,
    muted: bool,
    workspace: u8,
}

#[derive(Serialize)]
struct SiteCredentialDto {
    id: u64,
    host: String,
    username: String,
}

#[derive(Serialize)]
struct ChromeStateDto {
    tabs: Vec<TabStateDto>,
    active_id: u64,
    split_tab_id: Option<u64>,
    profile_name: String,
    active_title: String,
    active_url: String,
    active_bookmarked: bool,
    active_in_reading_list: bool,
    active_zoom: f64,
    active_loading: bool,
    adblock_enabled: bool,
    blocked_count: u64,
    site_host: String,
    site_whitelisted: bool,
    site_permissions: HashMap<String, String>,
    show_bookmarks_bar: bool,
    bookmarks: Vec<Bookmark>,
    history_recent: Vec<SavedTab>,
    reading_list: Vec<SavedTab>,
    recent_closed: Vec<SavedTab>,
    downloads_active: u64,
    download_progress: f64,
    downloads_recent: Vec<DownloadSummaryDto>,
    show_download_pill: bool,
    search_engine: String,
    theme: String,
    incognito: bool,
    is_maximized: bool,
    find_bar_open: bool,
    vpn: VpnStatusDto,
    gx_sidebar_enabled: bool,
    gx_sounds_enabled: bool,
    gx_sound_volume: u8,
    active_workspace: u8,
    workspace_counts: [usize; 3],
    panic_active: bool,
    ram_mb: u64,
    media_tabs: Vec<MediaTabDto>,
    site_credentials: Vec<SiteCredentialDto>,
}

struct Tab {
    id: u64,
    title: String,
    url: String,
    zoom: f64,
    workspace: u8,
    pinned: bool,
    is_loading: bool,
    suspended: bool,
    muted: bool,
    playing_audio: bool,
    group_id: Option<u64>,
    group_color: Option<String>,
    webview: Option<WebView>,
    last_active: Instant,
}

struct BrowserState {
    tabs: Vec<Tab>,
    closed_tabs: Vec<SavedTab>,
    active_id: u64,
    split_tab_id: Option<u64>,
    active_workspace: u8,
    panic_active: bool,
    panic_tab_id: Option<u64>,
    panic_saved_active: Option<u64>,
    panic_saved_split: Option<u64>,
    panic_unmuted_tabs: Vec<u64>,
    next_tab_id: u64,
    next_group_id: u64,
    profile_name: String,
    profile_root: PathBuf,
    incognito: bool,
    incognito_dir: Option<PathBuf>,
    owns_instance_lock: bool,
    find_bar_open: bool,
    html_fullscreen: bool,
    fullscreen_before_html: bool,
    dropdown_height: f64,
    adblock_enabled: Arc<AtomicBool>,
    blocked_count: Arc<AtomicU64>,
    adblock_whitelist: Arc<RwLock<HashSet<String>>>,
    custom_filters: Arc<RwLock<FilterSet>>,
    awake_tabs_count: Arc<AtomicUsize>,
    sleeping_tabs_count: Arc<AtomicUsize>,
    tabs_snapshot: Arc<Mutex<Vec<TaskTabInfo>>>,
    crash_tabs: Arc<Mutex<Vec<SavedTab>>>,
    active_downloads: Arc<Mutex<HashMap<String, u64>>>,
    store: Arc<Mutex<Store>>,
    reading_list: Arc<Mutex<ReadingList>>,
    notes: Arc<Mutex<Notes>>,
    vpn: Arc<VpnEngine>,
    sidebar: Option<WebView>,
    web_context: WebContext,
}

fn downloads_dir() -> PathBuf {
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let dl = PathBuf::from(profile).join("Downloads");
        if dl.exists() || std::fs::create_dir_all(&dl).is_ok() {
            return dl;
        }
    }
    let fallback = data_dir().join("downloads");
    let _ = std::fs::create_dir_all(&fallback);
    fallback
}

fn unique_download_path(dir: &PathBuf, filename: &str) -> PathBuf {
    let clean = filename
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            _ => c,
        })
        .collect::<String>();
    let clean = if clean.trim().is_empty() {
        "download".to_string()
    } else {
        clean
    };
    let candidate = dir.join(&clean);
    if !candidate.exists() {
        return candidate;
    }
    let stem = candidate
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("download")
        .to_string();
    let ext = candidate
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{e}"))
        .unwrap_or_default();
    for i in 1..1000 {
        let next = dir.join(format!("{stem} ({i}){ext}"));
        if !next.exists() {
            return next;
        }
    }
    dir.join(format!("{stem}-{}{ext}", std::process::id()))
}

fn filename_from_url(url: &str) -> String {
    let without_query = url.split('?').next().unwrap_or(url);
    let without_frag = without_query.split('#').next().unwrap_or(without_query);
    let last = without_frag.rsplit('/').next().unwrap_or("");
    if last.is_empty() {
        "download".to_string()
    } else {
        last.to_string()
    }
}

fn chrome_rect(window: &Window, show_bm: bool, show_find: bool, overlay_h: f64) -> Rect {
    let scale = window.scale_factor();
    let size = window.inner_size().to_logical::<f64>(scale);
    let h = chrome_height_full(show_bm, show_find, overlay_h).min(size.height.max(1.0));
    Rect {
        position: WryLogicalPosition::new(0.0, 0.0).into(),
        size: WryLogicalSize::new(size.width.max(1.0), h).into(),
    }
}

fn sidebar_rect(window: &Window, show_bm: bool, show_find: bool) -> Rect {
    let scale = window.scale_factor();
    let size = window.inner_size().to_logical::<f64>(scale);
    let top = chrome_height_full(show_bm, show_find, 0.0);
    let h = (size.height - top).max(1.0);
    Rect {
        position: WryLogicalPosition::new(0.0, top).into(),
        size: WryLogicalSize::new(SIDEBAR_WIDTH, h).into(),
    }
}

fn content_rect_with_sidebar(
    window: &Window,
    show_bm: bool,
    show_find: bool,
    show_sidebar: bool,
) -> Rect {
    let scale = window.scale_factor();
    let size = window.inner_size().to_logical::<f64>(scale);
    let top = chrome_height_full(show_bm, show_find, 0.0);
    let left = if show_sidebar { SIDEBAR_WIDTH } else { 0.0 };
    let content_w = (size.width - left).max(1.0);
    let content_h = (size.height - top).max(1.0);
    Rect {
        position: WryLogicalPosition::new(left, top).into(),
        size: WryLogicalSize::new(content_w, content_h).into(),
    }
}

fn split_content_rects_with_sidebar(
    window: &Window,
    show_bm: bool,
    show_find: bool,
    show_sidebar: bool,
) -> (Rect, Rect) {
    let scale = window.scale_factor();
    let size = window.inner_size().to_logical::<f64>(scale);
    let top = chrome_height_full(show_bm, show_find, 0.0);
    let left = if show_sidebar { SIDEBAR_WIDTH } else { 0.0 };
    let content_h = (size.height - top).max(1.0);
    let total_w = (size.width - left).max(2.0);
    let left_w = (total_w / 2.0).floor().max(1.0);
    let right_w = (total_w - left_w - 1.0).max(1.0);
    (
        Rect {
            position: WryLogicalPosition::new(left, top).into(),
            size: WryLogicalSize::new(left_w, content_h).into(),
        },
        Rect {
            position: WryLogicalPosition::new(left + left_w + 1.0, top).into(),
            size: WryLogicalSize::new(right_w, content_h).into(),
        },
    )
}

#[allow(dead_code)]
fn content_rect(window: &Window, show_bm: bool, show_find: bool, overlay_h: f64) -> Rect {
    let scale = window.scale_factor();
    let size = window.inner_size().to_logical::<f64>(scale);
    let top = chrome_height_full(show_bm, show_find, overlay_h);
    let content_h = (size.height - top).max(1.0);
    Rect {
        position: WryLogicalPosition::new(0.0, top).into(),
        size: WryLogicalSize::new(size.width.max(1.0), content_h).into(),
    }
}

#[allow(dead_code)]
fn split_content_rects(
    window: &Window,
    show_bm: bool,
    show_find: bool,
    overlay_h: f64,
) -> (Rect, Rect) {
    let scale = window.scale_factor();
    let size = window.inner_size().to_logical::<f64>(scale);
    let top = chrome_height_full(show_bm, show_find, overlay_h);
    let content_h = (size.height - top).max(1.0);
    let total_w = size.width.max(2.0);
    let left_w = (total_w / 2.0).floor().max(1.0);
    let right_w = (total_w - left_w - 1.0).max(1.0);
    (
        Rect {
            position: WryLogicalPosition::new(0.0, top).into(),
            size: WryLogicalSize::new(left_w, content_h).into(),
        },
        Rect {
            position: WryLogicalPosition::new(left_w + 1.0, top).into(),
            size: WryLogicalSize::new(right_w, content_h).into(),
        },
    )
}

fn parse_resize_direction(dir: &str) -> Option<ResizeDirection> {
    match dir.to_ascii_lowercase().as_str() {
        "top" | "north" | "n" => Some(ResizeDirection::North),
        "bottom" | "south" | "s" => Some(ResizeDirection::South),
        "left" | "west" | "w" => Some(ResizeDirection::West),
        "right" | "east" | "e" => Some(ResizeDirection::East),
        "top_left" | "northwest" | "nw" => Some(ResizeDirection::NorthWest),
        "top_right" | "northeast" | "ne" => Some(ResizeDirection::NorthEast),
        "bottom_left" | "southwest" | "sw" => Some(ResizeDirection::SouthWest),
        "bottom_right" | "southeast" | "se" => Some(ResizeDirection::SouthEast),
        _ => None,
    }
}

#[cfg(target_os = "windows")]
fn enum_child_hwnds(parent: isize) -> Vec<isize> {
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::UI::WindowsAndMessaging::EnumChildWindows;
    use windows::core::BOOL;

    unsafe extern "system" fn cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let list = unsafe { &mut *(lparam.0 as *mut Vec<isize>) };
        list.push(hwnd.0 as isize);
        BOOL(1)
    }

    let mut out: Vec<isize> = Vec::new();
    let ptr = &mut out as *mut Vec<isize> as isize;
    let _ = unsafe { EnumChildWindows(Some(HWND(parent as *mut _)), Some(cb), LPARAM(ptr)) };
    out
}

#[cfg(target_os = "windows")]
fn bring_hwnd_to_top(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        HWND_TOP, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos,
    };
    let _ = unsafe {
        SetWindowPos(
            HWND(hwnd as *mut _),
            Some(HWND_TOP),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )
    };
}

#[cfg(target_os = "windows")]
fn attach_webview2_native_hooks(
    webview: &WebView,
    tab_id: u64,
    store: Arc<Mutex<Store>>,
    proxy: EventLoopProxy<UserEvent>,
) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_PERMISSION_KIND_CAMERA, COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION,
        COREWEBVIEW2_PERMISSION_KIND_MICROPHONE, COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS,
        COREWEBVIEW2_PERMISSION_STATE_ALLOW, COREWEBVIEW2_PERMISSION_STATE_DEFAULT,
        COREWEBVIEW2_PERMISSION_STATE_DENY, ICoreWebView2, ICoreWebView2_8,
        ICoreWebView2PermissionRequestedEventArgs,
    };
    use webview2_com::{
        IsDocumentPlayingAudioChangedEventHandler, PermissionRequestedEventHandler,
    };
    use windows::core::{BOOL, Interface, PWSTR};
    use wry::WebViewExtWindows;

    let controller = webview.controller();
    let Ok(core) = (unsafe { controller.CoreWebView2() }) else {
        return;
    };

    // 1. Live audio playing state via ICoreWebView2_8
    if let Ok(core8) = core.cast::<ICoreWebView2_8>() {
        let proxy_audio = proxy.clone();
        let handler = IsDocumentPlayingAudioChangedEventHandler::create(Box::new(
            move |sender: Option<ICoreWebView2>, _args| {
                if let Some(wv) = sender.and_then(|c| c.cast::<ICoreWebView2_8>().ok()) {
                    let mut playing = BOOL(0);
                    if unsafe { wv.IsDocumentPlayingAudio(&mut playing) }.is_ok() {
                        let _ = proxy_audio.send_event(UserEvent::TabAudioChanged {
                            tab_id,
                            playing: playing.as_bool(),
                        });
                    }
                }
                Ok(())
            },
        ));
        let mut token = 0i64;
        let _ = unsafe { core8.add_IsDocumentPlayingAudioChanged(&handler, &mut token) };
    }

    // 2. Enforce stored site permissions via ICoreWebView2::add_PermissionRequested
    let perm_handler = PermissionRequestedEventHandler::create(Box::new(
        move |_sender: Option<ICoreWebView2>,
              args: Option<ICoreWebView2PermissionRequestedEventArgs>| {
            let Some(args) = args else {
                return Ok(());
            };
            let mut kind = Default::default();
            if unsafe { args.PermissionKind(&mut kind) }.is_err() {
                return Ok(());
            }
            let kind_str = if kind == COREWEBVIEW2_PERMISSION_KIND_CAMERA {
                "camera"
            } else if kind == COREWEBVIEW2_PERMISSION_KIND_MICROPHONE {
                "microphone"
            } else if kind == COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION {
                "geolocation"
            } else if kind == COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS {
                "notifications"
            } else {
                return Ok(());
            };

            let mut uri_ptr = PWSTR::null();
            if unsafe { args.Uri(&mut uri_ptr) }.is_err() || uri_ptr.is_null() {
                return Ok(());
            }
            let uri = unsafe { uri_ptr.to_string() }.unwrap_or_default();
            unsafe {
                windows::Win32::System::Com::CoTaskMemFree(Some(uri_ptr.as_ptr() as _));
            }
            let host = extract_host(&uri);
            if host.is_empty() {
                return Ok(());
            }

            let decision = store.lock().unwrap().get_permission(&host, kind_str);
            let state = match decision.as_str() {
                "allow" => COREWEBVIEW2_PERMISSION_STATE_ALLOW,
                "block" => COREWEBVIEW2_PERMISSION_STATE_DENY,
                _ => COREWEBVIEW2_PERMISSION_STATE_DEFAULT,
            };
            let _ = unsafe { args.SetState(state) };
            Ok(())
        },
    ));
    let mut perm_token = 0i64;
    let _ = unsafe { core.add_PermissionRequested(&perm_handler, &mut perm_token) };

    // 3. Auto-dismiss floating chrome overlay whenever user clicks into page content
    let proxy_focus = proxy.clone();
    let focus_handler = webview2_com::FocusChangedEventHandler::create(Box::new(
        move |_sender, _args| {
            let _ = proxy_focus.send_event(UserEvent::ContentFocused);
            Ok(())
        },
    ));
    let mut focus_token = 0i64;
    let _ = unsafe { controller.add_GotFocus(&focus_handler, &mut focus_token) };

    // 4. Native HTML5 video/element fullscreen (YouTube, Twitch, Netflix, etc.)
    let proxy_fs = proxy.clone();
    let fs_handler = webview2_com::ContainsFullScreenElementChangedEventHandler::create(Box::new(
        move |sender: Option<ICoreWebView2>, _args| {
            if let Some(wv) = sender {
                let mut is_fs = BOOL(0);
                if unsafe { wv.ContainsFullScreenElement(&mut is_fs) }.is_ok() {
                    let _ = proxy_fs.send_event(UserEvent::TabFullscreenChanged {
                        tab_id,
                        fullscreen: is_fs.as_bool(),
                    });
                }
            }
            Ok(())
        },
    ));
    let mut fs_token = 0i64;
    let _ = unsafe { core.add_ContainsFullScreenElementChanged(&fs_handler, &mut fs_token) };
}

#[cfg(target_os = "windows")]
fn apply_user_agent(webview: &WebView, ua: &str) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings2;
    use windows::core::{HSTRING, Interface};
    use wry::WebViewExtWindows;

    let trimmed = ua.trim();
    if trimmed.is_empty() {
        return;
    }
    let controller = webview.controller();
    if let Ok(core) = unsafe { controller.CoreWebView2() } {
        if let Ok(settings) = unsafe { core.Settings() } {
            if let Ok(s2) = settings.cast::<ICoreWebView2Settings2>() {
                let wide = HSTRING::from(trimmed);
                let _ = unsafe { s2.SetUserAgent(&wide) };
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn set_webview_muted(webview: &WebView, muted: bool) -> bool {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8;
    use windows::core::Interface;
    use wry::WebViewExtWindows;

    let controller = webview.controller();
    if let Ok(core) = unsafe { controller.CoreWebView2() } {
        if let Ok(core8) = core.cast::<ICoreWebView2_8>() {
            return unsafe { core8.SetIsMuted(muted) }.is_ok();
        }
    }
    false
}

/// Switches a WebView2 instance between `LOW` and `NORMAL` memory usage target level
/// (`ICoreWebView2_19::SetMemoryUsageTargetLevel`).
#[cfg(target_os = "windows")]
fn set_webview_memory_low(webview: &WebView, low: bool) -> bool {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL, ICoreWebView2_19,
    };
    use windows::core::Interface;
    use wry::WebViewExtWindows;

    let controller = webview.controller();
    if let Ok(core) = unsafe { controller.CoreWebView2() } {
        if let Ok(core19) = core.cast::<ICoreWebView2_19>() {
            let level = if low {
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
            } else {
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
            };
            return unsafe { core19.SetMemoryUsageTargetLevel(level) }.is_ok();
        }
    }
    false
}

/// Soft-suspends a hidden WebView2 tab (`ICoreWebView2_3::TrySuspend`), freezing JS/timers and
/// slashing RAM while keeping DOM, scroll position, and form state intact (zero-reload wake).
#[cfg(target_os = "windows")]
fn suspend_webview(webview: &WebView) -> bool {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
    use webview2_com::TrySuspendCompletedHandler;
    use windows::core::Interface;
    use wry::WebViewExtWindows;

    let controller = webview.controller();
    if let Ok(core) = unsafe { controller.CoreWebView2() } {
        if let Ok(core3) = core.cast::<ICoreWebView2_3>() {
            let handler = TrySuspendCompletedHandler::create(Box::new(|_res, _ok| Ok(())));
            return unsafe { core3.TrySuspend(&handler) }.is_ok();
        }
    }
    false
}

/// Resumes a soft-suspended WebView2 tab (`ICoreWebView2_3::Resume`) instantaneously.
#[cfg(target_os = "windows")]
fn resume_webview(webview: &WebView) -> bool {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
    use windows::core::Interface;
    use wry::WebViewExtWindows;

    let controller = webview.controller();
    if let Ok(core) = unsafe { controller.CoreWebView2() } {
        if let Ok(core3) = core.cast::<ICoreWebView2_3>() {
            return unsafe { core3.Resume() }.is_ok();
        }
    }
    false
}

#[cfg(not(target_os = "windows"))]
fn set_webview_memory_low(_webview: &WebView, _low: bool) -> bool {
    false
}
#[cfg(not(target_os = "windows"))]
fn suspend_webview(_webview: &WebView) -> bool {
    false
}
#[cfg(not(target_os = "windows"))]
fn resume_webview(_webview: &WebView) -> bool {
    false
}

#[cfg(target_os = "windows")]
fn capture_webview_png(
    webview: &WebView,
    store: Arc<Mutex<Store>>,
    proxy: EventLoopProxy<UserEvent>,
    incognito: bool,
) -> bool {
    use webview2_com::CapturePreviewCompletedHandler;
    use webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG;
    use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;
    use windows::Win32::System::Com::{STGM_CREATE, STGM_SHARE_DENY_NONE, STGM_WRITE};
    use windows::Win32::UI::Shell::SHCreateStreamOnFileEx;
    use windows::core::HSTRING;
    use wry::WebViewExtWindows;

    let controller = webview.controller();
    let Ok(core) = (unsafe { controller.CoreWebView2() }) else {
        return false;
    };

    let unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let filename = format!("oxide-screenshot-{unix}.png");
    let dest = unique_download_path(&downloads_dir(), &filename);
    let dest_str = dest.to_string_lossy().to_string();
    let final_name = dest
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(&filename)
        .to_string();

    let wide_path = HSTRING::from(&dest_str);
    let Ok(stream) = (unsafe {
        SHCreateStreamOnFileEx(
            &wide_path,
            (STGM_CREATE | STGM_WRITE | STGM_SHARE_DENY_NONE).0,
            FILE_ATTRIBUTE_NORMAL.0,
            true,
            None,
        )
    }) else {
        return false;
    };

    let handler = CapturePreviewCompletedHandler::create(Box::new(move |result| {
        if result.is_ok() {
            if !incognito {
                let mut st = store.lock().unwrap();
                let id = st.record_download("oxide://screenshot", &final_name, &dest_str);
                st.update_download_state(id, "completed");
            }
            let _ = proxy.send_event(UserEvent::DownloadUpdated);
            let _ = Command::new("explorer")
                .arg(format!("/select,{dest_str}"))
                .spawn();
        }
        Ok(())
    }));

    unsafe {
        core.CapturePreview(
            COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
            &stream,
            &handler,
        )
    }
    .is_ok()
}

struct InternalPageCtx {
    store: Arc<Mutex<Store>>,
    reading_list: Arc<Mutex<ReadingList>>,
    notes: Arc<Mutex<Notes>>,
    tabs_snapshot: Arc<Mutex<Vec<TaskTabInfo>>>,
    crash_tabs: Arc<Mutex<Vec<SavedTab>>>,
    awake_tabs: Arc<AtomicUsize>,
    sleeping_tabs: Arc<AtomicUsize>,
    blocked_count: Arc<AtomicU64>,
    adblock_enabled: Arc<AtomicBool>,
    vpn: Arc<VpnEngine>,
    profile_name: String,
}

fn render_internal_page(ctx: &InternalPageCtx, uri: &str) -> String {
    let st = ctx.store.lock().unwrap();
    let theme = st.settings.theme.clone();
    let lower = uri.to_ascii_lowercase();
    if lower.contains("/history") || lower.ends_with("history") {
        pages::render_history(&st.history, &theme)
    } else if lower.contains("/bookmarks") || lower.ends_with("bookmarks") {
        pages::render_bookmarks_with_folders(&st.bookmarks, &st.bookmark_folders, &theme)
    } else if lower.contains("/settings") || lower.ends_with("settings") {
        let profiles = system::list_profiles();
        pages::render_settings_full(&st.settings, &profiles, &ctx.profile_name)
    } else if lower.contains("/downloads") || lower.ends_with("downloads") {
        pages::render_downloads(&st.downloads, &theme)
    } else if lower.contains("/shortcuts") || lower.ends_with("shortcuts") {
        pages::render_shortcuts(&theme)
    } else if lower.contains("/performance") || lower.ends_with("performance") {
        pages::render_performance(
            ctx.awake_tabs.load(Ordering::Relaxed),
            ctx.sleeping_tabs.load(Ordering::Relaxed),
            ctx.blocked_count.load(Ordering::Relaxed),
            ctx.adblock_enabled.load(Ordering::Relaxed),
            st.settings.auto_hibernate_minutes,
            &theme,
        )
    } else if lower.contains("/about") || lower.ends_with("about") {
        pages::render_about(&theme)
    } else if lower.contains("/clear-data") || lower.ends_with("clear-data") {
        pages::render_clear_data(&theme)
    } else if lower.contains("/reading-list") || lower.ends_with("reading-list") {
        drop(st);
        let rl = ctx.reading_list.lock().unwrap();
        let views: Vec<ReadingItemView> = rl
            .items
            .iter()
            .map(|it| ReadingItemView {
                url: it.url.clone(),
                title: it.title.clone(),
                added_at: it.added_at,
                read: it.read,
            })
            .collect();
        pages::render_reading_list(&views, &theme)
    } else if lower.contains("/notes") || lower.ends_with("notes") {
        drop(st);
        let notes = ctx.notes.lock().unwrap();
        let views: Vec<NoteView> = notes
            .notes
            .iter()
            .map(|n| NoteView {
                id: n.id,
                title: n.title.clone(),
                body: n.body.clone(),
                updated_at: n.updated_at,
            })
            .collect();
        pages::render_notes(&views, &theme)
    } else if lower.contains("/tasks") || lower.ends_with("tasks") {
        drop(st);
        let tabs = ctx.tabs_snapshot.lock().unwrap().clone();
        let summary = system::memory_summary();
        let procs: Vec<ProcessMemInfo> = system::child_processes()
            .into_iter()
            .map(|p| ProcessMemInfo {
                pid: p.pid,
                name: p.name,
                memory_mb: p.working_set_bytes as f64 / (1024.0 * 1024.0),
            })
            .collect();
        let total_mb = summary.total_bytes as f64 / (1024.0 * 1024.0);
        pages::render_tasks(&tabs, &procs, total_mb, &theme)
    } else if lower.contains("/crash-restore") || lower.ends_with("crash-restore") {
        drop(st);
        let saved = ctx.crash_tabs.lock().unwrap().clone();
        pages::render_crash_restore(&saved, &theme)
    } else if lower.contains("/core") || lower.ends_with("core") || lower.contains("/gx-control") || lower.ends_with("gx-control") {
        let settings_clone = st.settings.clone();
        drop(st);
        let vpn_st = ctx.vpn.status();
        let tabs = ctx.tabs_snapshot.lock().unwrap().clone();
        let mem = system::memory_summary();
        pages::render_gx_control(&settings_clone, &vpn_st, &tabs, mem.total_bytes)
    } else if lower.contains("/discover") || lower.ends_with("discover") || lower.contains("/gx-corner") || lower.ends_with("gx-corner") {
        pages::render_gx_corner(&theme)
    } else if lower.contains("/passwords") || lower.ends_with("passwords") {
        pages::render_passwords(&st.passwords, &st.locked_passwords, &theme)
    } else {
        pages::render_home(&st.bookmarks, &st.settings.search_engine, &theme)
    }
}

impl BrowserState {
    fn new(
        profile_name: String,
        profile_root: PathBuf,
        incognito: bool,
        owns_instance_lock: bool,
    ) -> Self {
        let (profile, incognito_dir) = if incognito {
            let dir = std::env::temp_dir().join(format!("oxide-incognito-{}", std::process::id()));
            let _ = std::fs::create_dir_all(&dir);
            (dir.clone(), Some(dir))
        } else {
            let dir = profile_root.join("profile");
            let _ = std::fs::create_dir_all(&dir);
            (dir, None)
        };

        let loaded_store = Store::load_from(profile_root.clone());
        let vpn = VpnEngine::start(
            loaded_store.settings.vpn_region.clone(),
            loaded_store.settings.vpn_custom_proxy.clone(),
            loaded_store.settings.gx_net_limiter_enabled,
            loaded_store.settings.gx_net_limit_mbps,
        )
        .expect("Failed to start embedded VPN router");

        // Route all WebView2 traffic through Oxide's local VPN/Network-Limiter router
        // and apply startup Chromium memory-optimization flags based on memory_profile.
        #[cfg(target_os = "windows")]
        {
            let mem_flags = match loaded_store.settings.memory_profile.to_ascii_lowercase().as_str() {
                "eco" => "--disable-background-networking --disable-component-update --renderer-process-limit=4 --disk-cache-size=33554432 --enable-low-end-device-mode",
                "performance" => "",
                _ => "--disable-background-networking --disable-component-update --renderer-process-limit=8 --disk-cache-size=67108864",
            };
            let existing = std::env::var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").unwrap_or_default();
            let mut parts: Vec<String> = Vec::new();
            if !existing.trim().is_empty() {
                parts.push(existing.trim().to_string());
            }
            parts.push(vpn.proxy_arg());
            if !mem_flags.is_empty() {
                parts.push(mem_flags.to_string());
            }
            let combined = parts.join(" ");
            unsafe {
                std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", combined);
            }
        }
        system::apply_cpu_limiter(
            loaded_store.settings.gx_cpu_limiter_enabled,
            loaded_store.settings.gx_cpu_limit_pct,
        );

        let web_context = WebContext::new(Some(profile));
        let active_ws = loaded_store.settings.gx_active_workspace.min(2);
        let adblock_on = loaded_store.settings.adblock_enabled;
        let whitelist_set: HashSet<String> = loaded_store
            .settings
            .adblock_whitelist
            .iter()
            .map(|h| h.trim().to_ascii_lowercase())
            .filter(|h| !h.is_empty())
            .collect();
        let filter_set = FilterSet::parse(&loaded_store.settings.custom_filters);

        Self {
            tabs: Vec::new(),
            closed_tabs: Vec::new(),
            active_id: 0,
            split_tab_id: None,
            active_workspace: active_ws,
            panic_active: false,
            panic_tab_id: None,
            panic_saved_active: None,
            panic_saved_split: None,
            panic_unmuted_tabs: Vec::new(),
            next_tab_id: 1,
            next_group_id: 1,
            profile_name,
            incognito,
            incognito_dir,
            owns_instance_lock,
            find_bar_open: false,
            html_fullscreen: false,
            fullscreen_before_html: false,
            dropdown_height: 0.0,
            adblock_enabled: Arc::new(AtomicBool::new(adblock_on)),
            blocked_count: Arc::new(AtomicU64::new(0)),
            adblock_whitelist: Arc::new(RwLock::new(whitelist_set)),
            custom_filters: Arc::new(RwLock::new(filter_set)),
            awake_tabs_count: Arc::new(AtomicUsize::new(0)),
            sleeping_tabs_count: Arc::new(AtomicUsize::new(0)),
            tabs_snapshot: Arc::new(Mutex::new(Vec::new())),
            crash_tabs: Arc::new(Mutex::new(Vec::new())),
            active_downloads: Arc::new(Mutex::new(HashMap::new())),
            store: Arc::new(Mutex::new(loaded_store)),
            reading_list: Arc::new(Mutex::new(ReadingList::load_from(&profile_root))),
            notes: Arc::new(Mutex::new(Notes::load_from(&profile_root))),
            vpn,
            sidebar: None,
            profile_root,
            web_context,
        }
    }

    fn cleanup_on_exit(&self, chrome: &WebView) {
        self.vpn.shutdown();
        if !self.incognito {
            let should_clear_wv = self.store.lock().unwrap().clear_on_exit();
            if should_clear_wv {
                let _ = chrome.clear_all_browsing_data();
            }
            system::mark_clean_exit_in(&self.profile_root);
        }
        if self.owns_instance_lock {
            let _ = std::fs::remove_file(self.profile_root.join("instance.lock"));
        }
        if let Some(dir) = &self.incognito_dir {
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    fn show_bookmarks_bar(&self) -> bool {
        self.store.lock().unwrap().settings.show_bookmarks_bar
    }

    fn show_gx_sidebar(&self) -> bool {
        self.store.lock().unwrap().settings.gx_sidebar_enabled
    }

    fn homepage(&self) -> String {
        let hp = self.store.lock().unwrap().settings.homepage.clone();
        if hp.trim().is_empty() {
            "oxide://home".to_string()
        } else {
            hp
        }
    }

    fn sync_tab_counts(&self) {
        let awake = self.tabs.iter().filter(|t| t.webview.is_some()).count();
        let sleeping = self.tabs.len().saturating_sub(awake);
        self.awake_tabs_count.store(awake, Ordering::Relaxed);
        self.sleeping_tabs_count.store(sleeping, Ordering::Relaxed);
        let snap: Vec<TaskTabInfo> = self
            .tabs
            .iter()
            .map(|t| TaskTabInfo {
                id: t.id,
                title: t.title.clone(),
                url: to_display_url(&t.url),
                sleeping: t.webview.is_none(),
                pinned: t.pinned,
            })
            .collect();
        *self.tabs_snapshot.lock().unwrap() = snap;
    }

    fn build_tab_webview(
        &mut self,
        window: &Window,
        proxy: &EventLoopProxy<UserEvent>,
        tab_id: u64,
        url: &str,
        visible: bool,
    ) -> wry::Result<WebView> {
        let proxy_ipc = proxy.clone();
        let proxy_title = proxy.clone();
        let proxy_nav = proxy.clone();
        let proxy_load = proxy.clone();
        let proxy_new_win = proxy.clone();
        let proxy_net_block = proxy.clone();
        let proxy_dl_start = proxy.clone();
        let proxy_dl_done = proxy.clone();

        let adblock_nav = Arc::clone(&self.adblock_enabled);
        let adblock_popup = Arc::clone(&self.adblock_enabled);
        let adblock_net = Arc::clone(&self.adblock_enabled);

        let blocked_nav = Arc::clone(&self.blocked_count);
        let blocked_popup = Arc::clone(&self.blocked_count);
        let blocked_net = Arc::clone(&self.blocked_count);

        let wl_nav = Arc::clone(&self.adblock_whitelist);
        let wl_popup = Arc::clone(&self.adblock_whitelist);
        let wl_net = Arc::clone(&self.adblock_whitelist);

        let flt_nav = Arc::clone(&self.custom_filters);
        let flt_popup = Arc::clone(&self.custom_filters);
        let flt_net = Arc::clone(&self.custom_filters);

        let proto_ctx = InternalPageCtx {
            store: Arc::clone(&self.store),
            reading_list: Arc::clone(&self.reading_list),
            notes: Arc::clone(&self.notes),
            tabs_snapshot: Arc::clone(&self.tabs_snapshot),
            crash_tabs: Arc::clone(&self.crash_tabs),
            awake_tabs: Arc::clone(&self.awake_tabs_count),
            sleeping_tabs: Arc::clone(&self.sleeping_tabs_count),
            blocked_count: Arc::clone(&self.blocked_count),
            adblock_enabled: Arc::clone(&self.adblock_enabled),
            vpn: Arc::clone(&self.vpn),
            profile_name: self.profile_name.clone(),
        };

        let store_dl_start = Arc::clone(&self.store);
        let store_dl_done = Arc::clone(&self.store);
        let dl_map_start = Arc::clone(&self.active_downloads);
        let dl_map_done = Arc::clone(&self.active_downloads);
        let incognito = self.incognito;

        let show_bm = self.show_bookmarks_bar();
        let show_find = self.find_bar_open;
        let show_sb = self.show_gx_sidebar();
        let wv_url = to_webview_url(url);

        let webview = WebViewBuilder::new_with_web_context(&mut self.web_context)
            .with_bounds(content_rect_with_sidebar(window, show_bm, show_find, show_sb))
            .with_visible(visible)
            .with_devtools(true)
            .with_custom_protocol("oxide".into(), move |_id, req| {
                let html = render_internal_page(&proto_ctx, &req.uri().to_string());
                Response::builder()
                    .header(CONTENT_TYPE, "text/html; charset=utf-8")
                    .body(html.into_bytes().into())
                    .unwrap()
            })
            .with_initialization_script(TAB_INIT_SCRIPT)
            .with_ipc_handler(move |req| {
                if let Ok(cmd) = serde_json::from_str::<IpcCommand>(req.body()) {
                    let _ = proxy_ipc.send_event(UserEvent::Command(cmd));
                }
            })
            .with_document_title_changed_handler(move |title| {
                let _ = proxy_title.send_event(UserEvent::TabTitleChanged { tab_id, title });
            })
            .with_on_page_load_handler(move |ev, _url| {
                let loading = matches!(ev, PageLoadEvent::Started);
                let _ = proxy_load.send_event(UserEvent::TabLoadingChanged { tab_id, loading });
            })
            .with_navigation_handler(move |next_url| {
                if adblock_nav.load(Ordering::Relaxed) {
                    let host = extract_host(&next_url);
                    let blocked = wl_nav
                        .read()
                        .ok()
                        .zip(flt_nav.read().ok())
                        .is_some_and(|(wl, flt)| {
                            should_block_request(&next_url, &host, &wl, &flt)
                        });
                    if blocked {
                        blocked_nav.fetch_add(1, Ordering::Relaxed);
                        let _ = proxy_nav.send_event(UserEvent::BlockedHit);
                        return false;
                    }
                }
                let _ = proxy_nav.send_event(UserEvent::TabUrlChanged {
                    tab_id,
                    url: next_url,
                });
                true
            })
            .with_new_window_req_handler(move |target_url, _features| {
                if adblock_popup.load(Ordering::Relaxed) {
                    let host = extract_host(&target_url);
                    let blocked = wl_popup
                        .read()
                        .ok()
                        .zip(flt_popup.read().ok())
                        .is_some_and(|(wl, flt)| {
                            should_block_request(&target_url, &host, &wl, &flt)
                        });
                    if blocked {
                        blocked_popup.fetch_add(1, Ordering::Relaxed);
                        let _ = proxy_new_win.send_event(UserEvent::BlockedHit);
                        return NewWindowResponse::Deny;
                    }
                }
                let _ = proxy_new_win.send_event(UserEvent::OpenUrlInNewTab { url: target_url });
                NewWindowResponse::Deny
            })
            .with_download_started_handler(move |dl_url, dest_path| {
                let suggested = dest_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| filename_from_url(&dl_url));
                let target = unique_download_path(&downloads_dir(), &suggested);
                let target_str = target.to_string_lossy().to_string();
                let final_name = target
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(&suggested)
                    .to_string();
                *dest_path = target;

                if !incognito {
                    let id = store_dl_start.lock().unwrap().record_download(
                        &dl_url,
                        &final_name,
                        &target_str,
                    );
                    dl_map_start.lock().unwrap().insert(dl_url, id);
                    let _ = proxy_dl_start.send_event(UserEvent::DownloadUpdated);
                }
                true
            })
            .with_download_completed_handler(move |dl_url, _path, success| {
                if !incognito {
                    if let Some(id) = dl_map_done.lock().unwrap().remove(&dl_url) {
                        let state = if success { "completed" } else { "failed" };
                        store_dl_done
                            .lock()
                            .unwrap()
                            .update_download_state(id, state);
                        let _ = proxy_dl_done.send_event(UserEvent::DownloadUpdated);
                    }
                }
            })
            .with_url(&wv_url)
            .build_as_child(window)?;

        #[cfg(target_os = "windows")]
        {
            let ua = self.store.lock().unwrap().settings.user_agent.clone();
            apply_user_agent(&webview, &ua);
            adblock::attach_network_adblock_full(
                &webview,
                adblock_net,
                blocked_net,
                wl_net,
                flt_net,
                move || {
                    let _ = proxy_net_block.send_event(UserEvent::BlockedHit);
                },
            );
            attach_webview2_native_hooks(
                &webview,
                tab_id,
                Arc::clone(&self.store),
                proxy.clone(),
            );
        }

        Ok(webview)
    }

    fn restore_or_init_tabs(
        &mut self,
        window: &Window,
        proxy: &EventLoopProxy<UserEvent>,
        initial_urls: &[String],
        crashed_prev: bool,
    ) {
        if !self.incognito && crashed_prev && initial_urls.is_empty() {
            let saved = self.store.lock().unwrap().load_session();
            if let Some(session) = saved {
                if !session.tabs.is_empty() {
                    *self.crash_tabs.lock().unwrap() = session.tabs;
                    self.create_tab(window, proxy, Some("oxide://crash-restore".to_string()), true);
                    return;
                }
            }
        }

        if !self.incognito {
            let restore = self.store.lock().unwrap().settings.restore_session;
            let saved = if restore {
                self.store.lock().unwrap().load_session()
            } else {
                None
            };

            if let Some(session) = saved {
                if !session.tabs.is_empty() {
                    let active_idx = session.active_index.min(session.tabs.len() - 1);
                    let activate_restored = initial_urls.is_empty();
                    for (idx, st) in session.tabs.into_iter().enumerate() {
                        let id = self.next_tab_id;
                        self.next_tab_id += 1;
                        let is_active = activate_restored && idx == active_idx;
                        let clean_url = to_display_url(&st.url);
                        let host = extract_host(&clean_url);
                        let zoom = self
                            .store
                            .lock()
                            .unwrap()
                            .site_zoom(&host)
                            .unwrap_or(1.0);
                        let webview = if is_active {
                            let wv = self
                                .build_tab_webview(window, proxy, id, &clean_url, true)
                                .ok();
                            if let Some(w) = &wv {
                                if (zoom - 1.0).abs() > 0.01 {
                                    let _ = w.zoom(zoom);
                                }
                            }
                            wv
                        } else {
                            None
                        };
                        self.tabs.push(Tab {
                            id,
                            title: st.title,
                            url: clean_url,
                            zoom,
                            workspace: st.workspace.min(2),
                            pinned: false,
                            is_loading: is_active,
                            suspended: false,
                            muted: false,
                            playing_audio: false,
                            group_id: None,
                            group_color: None,
                            webview,
                            last_active: Instant::now(),
                        });
                        if is_active {
                            self.active_id = id;
                        }
                    }
                    self.sync_tab_counts();
                }
            }
        }

        if !initial_urls.is_empty() {
            for (idx, u) in initial_urls.iter().enumerate() {
                let activate = idx + 1 == initial_urls.len();
                self.create_tab(window, proxy, Some(u.clone()), activate);
            }
            return;
        }

        if self.tabs.is_empty() {
            let hp = self.homepage();
            self.create_tab(window, proxy, Some(hp), true);
        }
    }

    fn persist_session(&self) {
        if self.incognito {
            return;
        }
        let active_index = self
            .tabs
            .iter()
            .position(|t| t.id == self.active_id)
            .unwrap_or(0);
        let session = SessionData {
            tabs: self
                .tabs
                .iter()
                .map(|t| SavedTab {
                    url: to_display_url(&t.url),
                    title: t.title.clone(),
                    workspace: t.workspace,
                })
                .collect(),
            active_index,
        };
        self.store.lock().unwrap().save_session(&session);
    }

    fn create_tab(
        &mut self,
        window: &Window,
        proxy: &EventLoopProxy<UserEvent>,
        raw_url: Option<String>,
        activate: bool,
    ) {
        let id = self.next_tab_id;
        self.next_tab_id += 1;

        let url = match raw_url {
            Some(u) if !u.trim().is_empty() => self.store.lock().unwrap().normalize_input(&u),
            _ => "oxide://home".to_string(),
        };

        if activate {
            self.hide_active_tab();
        }

        let host = extract_host(&url);
        let zoom = self
            .store
            .lock()
            .unwrap()
            .site_zoom(&host)
            .unwrap_or(1.0);
        let title = fallback_title(&url);
        let webview = self
            .build_tab_webview(window, proxy, id, &url, activate)
            .ok();
        if let Some(wv) = &webview {
            if (zoom - 1.0).abs() > 0.01 {
                let _ = wv.zoom(zoom);
            }
        }

        self.tabs.push(Tab {
            id,
            title,
            url,
            zoom,
            workspace: self.active_workspace,
            pinned: false,
            is_loading: true,
            suspended: false,
            muted: false,
            playing_audio: false,
            group_id: None,
            group_color: None,
            webview,
            last_active: Instant::now(),
        });

        if activate {
            self.active_id = id;
        }
        self.sync_tab_counts();
        self.persist_session();
    }

    fn hide_active_tab(&mut self) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == self.active_id) {
            tab.last_active = Instant::now();
            if let Some(wv) = &tab.webview {
                let _ = wv.set_visible(false);
                if !tab.playing_audio {
                    let _ = set_webview_memory_low(wv, true);
                }
            }
        }
    }

    fn select_tab(&mut self, window: &Window, proxy: &EventLoopProxy<UserEvent>, id: u64) {
        if self.active_id == id || !self.tabs.iter().any(|t| t.id == id) {
            return;
        }

        if self.split_tab_id == Some(id) {
            let prev = self.active_id;
            self.active_id = id;
            self.split_tab_id = if prev != 0 && self.tabs.iter().any(|t| t.id == prev) {
                Some(prev)
            } else {
                None
            };
            self.persist_session();
            return;
        }

        self.hide_active_tab();
        self.active_id = id;
        if !self.panic_active {
            if let Some(ws) = self.tabs.iter().find(|t| t.id == id).map(|t| t.workspace) {
                self.active_workspace = ws.min(2);
            }
        }

        self.wake_tab_if_sleeping(window, proxy, id);
        self.sync_tab_counts();
        self.persist_session();
    }

    fn wake_tab_if_sleeping(
        &mut self,
        window: &Window,
        proxy: &EventLoopProxy<UserEvent>,
        id: u64,
    ) {
        let show_bm = self.show_bookmarks_bar();
        let show_find = self.find_bar_open;
        let overlay_h = self.dropdown_height;
        let needs_wake = self
            .tabs
            .iter()
            .find(|t| t.id == id)
            .map(|t| (t.webview.is_none(), t.url.clone(), t.zoom))
            .unwrap_or((false, String::new(), 1.0));

        if needs_wake.0 {
            let woken = self
                .build_tab_webview(window, proxy, id, &needs_wake.1, true)
                .ok();
            if let Some(wv) = &woken {
                if (needs_wake.2 - 1.0).abs() > 0.01 {
                    let _ = wv.zoom(needs_wake.2);
                }
            }
            if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
                tab.webview = woken;
                tab.is_loading = true;
                tab.suspended = false;
                tab.last_active = Instant::now();
            }
        } else if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            tab.last_active = Instant::now();
            if let Some(wv) = &tab.webview {
                if tab.suspended {
                    let _ = resume_webview(wv);
                    tab.suspended = false;
                }
                let _ = set_webview_memory_low(wv, false);
                let _ = wv.set_bounds(content_rect(window, show_bm, show_find, overlay_h));
                let _ = wv.set_visible(true);
            }
        }
    }

    fn toggle_split_view(
        &mut self,
        window: &Window,
        proxy: &EventLoopProxy<UserEvent>,
        target: Option<u64>,
    ) {
        match target {
            Some(id) => {
                if id == self.active_id || self.split_tab_id == Some(id) {
                    self.close_split_view();
                    return;
                }
                if !self.tabs.iter().any(|t| t.id == id) {
                    return;
                }
                if let Some(old_sid) = self.split_tab_id {
                    if let Some(old_tab) = self.tabs.iter().find(|t| t.id == old_sid) {
                        if let Some(wv) = &old_tab.webview {
                            let _ = wv.set_visible(false);
                        }
                    }
                }
                self.wake_tab_if_sleeping(window, proxy, id);
                self.split_tab_id = Some(id);
                self.sync_tab_counts();
            }
            None => {
                if self.split_tab_id.is_some() {
                    self.close_split_view();
                    return;
                }
                let other_id = if self.tabs.len() > 1 {
                    let pos = self
                        .tabs
                        .iter()
                        .position(|t| t.id == self.active_id)
                        .unwrap_or(0);
                    let next_idx = (pos + 1) % self.tabs.len();
                    self.tabs[next_idx].id
                } else {
                    self.create_tab(window, proxy, Some("oxide://home".to_string()), false);
                    self.tabs.last().map(|t| t.id).unwrap_or(self.active_id)
                };
                if other_id != self.active_id {
                    self.wake_tab_if_sleeping(window, proxy, other_id);
                    self.split_tab_id = Some(other_id);
                    self.sync_tab_counts();
                }
            }
        }
    }

    fn swap_split_view(&mut self) {
        if let Some(sid) = self.split_tab_id {
            if self.tabs.iter().any(|t| t.id == sid) && sid != self.active_id {
                let old_active = self.active_id;
                self.active_id = sid;
                self.split_tab_id = Some(old_active);
                self.persist_session();
            }
        }
    }

    fn close_split_view(&mut self) {
        if let Some(sid) = self.split_tab_id.take() {
            if sid != self.active_id {
                if let Some(tab) = self.tabs.iter().find(|t| t.id == sid) {
                    if let Some(wv) = &tab.webview {
                        let _ = wv.set_visible(false);
                    }
                }
            }
        }
    }

    /// Closes a tab. Returns `true` if no tabs remain and the browser should exit.
    fn close_tab(&mut self, window: &Window, proxy: &EventLoopProxy<UserEvent>, id: u64) -> bool {
        if self.panic_active && self.panic_tab_id == Some(id) {
            self.exit_panic(window, proxy);
            return false;
        }
        let Some(pos) = self.tabs.iter().position(|t| t.id == id) else {
            return false;
        };

        let was_active = self.active_id == id;
        if self.split_tab_id == Some(id) {
            self.split_tab_id = None;
        }
        let removed = self.tabs.remove(pos);
        let had_webview = removed.webview.is_some();
        if removed.url != "oxide://home" {
            self.closed_tabs.push(SavedTab {
                url: removed.url,
                title: removed.title,
                workspace: removed.workspace,
            });
            if self.closed_tabs.len() > 25 {
                self.closed_tabs.remove(0);
            }
        }
        drop(removed.webview);
        if had_webview {
            let _ = system::trim_all_working_sets();
        }

        if self.tabs.is_empty() {
            self.active_id = 0;
            self.split_tab_id = None;
            self.sync_tab_counts();
            self.persist_session();
            return true;
        }

        if was_active {
            let next_idx = pos.min(self.tabs.len() - 1);
            let next_id = self.tabs[next_idx].id;
            if self.split_tab_id == Some(next_id) {
                self.split_tab_id = None;
            }
            self.active_id = 0;
            self.select_tab(window, proxy, next_id);
        } else {
            self.sync_tab_counts();
            self.persist_session();
        }
        false
    }

    fn close_other_tabs(&mut self, window: &Window, proxy: &EventLoopProxy<UserEvent>, keep_id: u64) {
        if !self.tabs.iter().any(|t| t.id == keep_id) {
            return;
        }
        let mut kept = Vec::with_capacity(self.tabs.len());
        for tab in self.tabs.drain(..) {
            if tab.id == keep_id || tab.pinned {
                kept.push(tab);
            } else if tab.url != "oxide://home" {
                self.closed_tabs.push(SavedTab {
                    url: tab.url,
                    title: tab.title,
                    workspace: tab.workspace,
                });
                if self.closed_tabs.len() > 25 {
                    self.closed_tabs.remove(0);
                }
            }
        }
        self.tabs = kept;
        if !self.tabs.iter().any(|t| t.id == self.active_id) {
            self.active_id = 0;
            self.select_tab(window, proxy, keep_id);
        } else {
            self.sync_tab_counts();
            self.persist_session();
        }
    }

    fn close_tabs_to_right(&mut self, window: &Window, proxy: &EventLoopProxy<UserEvent>, id: u64) {
        let Some(pos) = self.tabs.iter().position(|t| t.id == id) else {
            return;
        };
        let mut kept = Vec::with_capacity(self.tabs.len());
        for (idx, tab) in self.tabs.drain(..).enumerate() {
            if idx <= pos || tab.pinned {
                kept.push(tab);
            } else if tab.url != "oxide://home" {
                self.closed_tabs.push(SavedTab {
                    url: tab.url,
                    title: tab.title,
                    workspace: tab.workspace,
                });
                if self.closed_tabs.len() > 25 {
                    self.closed_tabs.remove(0);
                }
            }
        }
        self.tabs = kept;
        if !self.tabs.iter().any(|t| t.id == self.active_id) {
            self.active_id = 0;
            self.select_tab(window, proxy, id);
        } else {
            self.sync_tab_counts();
            self.persist_session();
        }
    }

    fn move_tab(&mut self, from_id: u64, to_id: u64) {
        if from_id == to_id {
            return;
        }
        let Some(from_idx) = self.tabs.iter().position(|t| t.id == from_id) else {
            return;
        };
        let Some(to_idx) = self.tabs.iter().position(|t| t.id == to_id) else {
            return;
        };
        let tab = self.tabs.remove(from_idx);
        let insert_idx = to_idx.min(self.tabs.len());
        self.tabs.insert(insert_idx, tab);
        self.sync_tab_counts();
        self.persist_session();
    }

    fn duplicate_tab(&mut self, window: &Window, proxy: &EventLoopProxy<UserEvent>, id: u64) {
        if let Some(url) = self.tabs.iter().find(|t| t.id == id).map(|t| t.url.clone()) {
            self.create_tab(window, proxy, Some(url), true);
        }
    }

    fn toggle_pin_tab(&mut self, id: u64) {
        let Some(pos) = self.tabs.iter().position(|t| t.id == id) else {
            return;
        };
        let new_pinned = !self.tabs[pos].pinned;
        self.tabs[pos].pinned = new_pinned;
        let tab = self.tabs.remove(pos);
        let insert_at = self.tabs.iter().take_while(|t| t.pinned).count();
        self.tabs.insert(insert_at, tab);
        self.sync_tab_counts();
        self.persist_session();
    }

    fn toggle_mute_tab(&mut self, id: u64) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            tab.muted = !tab.muted;
            if let Some(wv) = &tab.webview {
                #[cfg(target_os = "windows")]
                let native_ok = set_webview_muted(wv, tab.muted);
                #[cfg(not(target_os = "windows"))]
                let native_ok = false;

                if !native_ok {
                    let muted_str = if tab.muted { "true" } else { "false" };
                    let _ = wv.evaluate_script(&format!(
                        "document.querySelectorAll('audio,video').forEach(function(m){{m.muted={muted_str};}});"
                    ));
                }
            }
        }
    }

    fn group_tab(&mut self, id: u64, color: String) {
        let norm_color = color.trim().to_ascii_lowercase();
        let gid = self
            .tabs
            .iter()
            .find_map(|t| {
                if t.group_color.as_deref() == Some(norm_color.as_str()) {
                    t.group_id
                } else {
                    None
                }
            })
            .unwrap_or_else(|| {
                let next = self.next_group_id;
                self.next_group_id += 1;
                next
            });
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            tab.group_id = Some(gid);
            tab.group_color = Some(norm_color);
        }
    }

    fn ungroup_tab(&mut self, id: u64) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            tab.group_id = None;
            tab.group_color = None;
        }
    }

    fn hibernate_tab(&mut self, id: u64) {
        if id == self.active_id {
            return;
        }
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            tab.webview = None;
            tab.is_loading = false;
            tab.suspended = false;
        }
        self.sync_tab_counts();
        let _ = system::trim_all_working_sets();
    }

    fn reload_tab(&mut self, window: &Window, proxy: &EventLoopProxy<UserEvent>, id: u64) {
        let is_sleeping = self
            .tabs
            .iter()
            .find(|t| t.id == id)
            .is_some_and(|t| t.webview.is_none());
        if is_sleeping {
            if let Some(url) = self.tabs.iter().find(|t| t.id == id).map(|t| t.url.clone()) {
                let visible = id == self.active_id;
                let wv = self
                    .build_tab_webview(window, proxy, id, &url, visible)
                    .ok();
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
                    tab.webview = wv;
                    tab.is_loading = true;
                }
                self.sync_tab_counts();
            }
        } else if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            if let Some(wv) = &tab.webview {
                tab.is_loading = true;
                let _ = wv.evaluate_script("window.location.reload();");
            }
        }
    }

    fn reopen_closed_tab(&mut self, window: &Window, proxy: &EventLoopProxy<UserEvent>) {
        if let Some(saved) = self.closed_tabs.pop() {
            self.create_tab(window, proxy, Some(saved.url), true);
        }
    }

    fn active_tab_mut(&mut self) -> Option<&mut Tab> {
        let active = self.active_id;
        self.tabs.iter_mut().find(|t| t.id == active)
    }

    fn navigate_active(&mut self, window: &Window, proxy: &EventLoopProxy<UserEvent>, raw: &str) {
        let url = self.store.lock().unwrap().normalize_input(raw);
        let wv_url = to_webview_url(&url);
        let active_id = self.active_id;

        let is_sleeping = self
            .tabs
            .iter()
            .find(|t| t.id == active_id)
            .is_some_and(|t| t.webview.is_none());

        if is_sleeping {
            let wv = self
                .build_tab_webview(window, proxy, active_id, &url, true)
                .ok();
            if let Some(tab) = self.active_tab_mut() {
                tab.url = url.clone();
                tab.title = fallback_title(&url);
                tab.is_loading = true;
                tab.webview = wv;
                tab.last_active = Instant::now();
            }
            self.sync_tab_counts();
        } else if let Some(tab) = self.active_tab_mut() {
            tab.url = url.clone();
            tab.title = fallback_title(&url);
            tab.is_loading = true;
            tab.last_active = Instant::now();
            if let Some(wv) = &tab.webview {
                let _ = wv.load_url(&wv_url);
            }
        }
        self.persist_session();
    }

    fn adjust_zoom(&mut self, delta: Option<f64>) {
        let mut host_and_zoom: Option<(String, f64)> = None;
        if let Some(tab) = self.active_tab_mut() {
            tab.zoom = match delta {
                Some(d) => (tab.zoom + d).clamp(0.5, 2.5),
                None => 1.0,
            };
            if let Some(wv) = &tab.webview {
                let _ = wv.zoom(tab.zoom);
            }
            let host = extract_host(&to_display_url(&tab.url));
            if !host.is_empty() {
                host_and_zoom = Some((host, tab.zoom));
            }
        }
        if !self.incognito {
            if let Some((host, zoom)) = host_and_zoom {
                self.store.lock().unwrap().set_site_zoom(&host, zoom);
            }
        }
    }

    fn hibernate_all_inactive(&mut self) {
        let active = self.active_id;
        for tab in &mut self.tabs {
            if tab.id != active && !tab.pinned && tab.webview.is_some() {
                tab.webview = None;
                tab.is_loading = false;
                tab.suspended = false;
            }
        }
        self.sync_tab_counts();
        let _ = system::trim_all_working_sets();
    }

    /// Native WebView2 zero-reload soft-suspend for inactive background tabs: freezes timers/JS
    /// and switches WebView2 memory target to LOW while keeping DOM, scroll, and inputs intact.
    fn suspend_stale_tabs(&mut self) -> bool {
        let secs = self.store.lock().unwrap().settings.auto_suspend_seconds;
        if secs == 0 {
            return false;
        }
        let threshold = Duration::from_secs(secs);
        let active = self.active_id;
        let split = self.split_tab_id;
        let now = Instant::now();
        let mut changed = false;
        for tab in &mut self.tabs {
            if tab.id != active
                && Some(tab.id) != split
                && !tab.playing_audio
                && !tab.suspended
                && tab.webview.is_some()
                && now.duration_since(tab.last_active) >= threshold
            {
                if let Some(wv) = &tab.webview {
                    let _ = set_webview_memory_low(wv, true);
                    if suspend_webview(wv) {
                        tab.suspended = true;
                        changed = true;
                    }
                }
            }
        }
        if changed {
            let _ = system::trim_all_working_sets();
        }
        changed
    }

    /// Full one-click RAM optimization without reloading any tab:
    /// 1) Soft-suspends every eligible background tab (`TrySuspend` + `LOW`),
    /// 2) Marks chrome/sidebar/popup UI WebViews as `LOW` memory target,
    /// 3) Trims OS working sets across Oxide and all `msedgewebview2.exe` child processes.
    fn optimize_memory(&mut self, chrome: &WebView, popup: &WebView) -> system::MemoryTrimReport {
        let active = self.active_id;
        let split = self.split_tab_id;
        for tab in &mut self.tabs {
            if tab.id != active && Some(tab.id) != split && !tab.playing_audio {
                if let Some(wv) = &tab.webview {
                    let _ = set_webview_memory_low(wv, true);
                    if !tab.suspended && suspend_webview(wv) {
                        tab.suspended = true;
                    }
                }
            }
        }
        let _ = set_webview_memory_low(chrome, true);
        let _ = set_webview_memory_low(popup, true);
        if let Some(sb) = &self.sidebar {
            let _ = set_webview_memory_low(sb, true);
        }
        system::trim_all_working_sets()
    }

    fn hibernate_stale_tabs(&mut self) -> bool {
        let mins = self.store.lock().unwrap().settings.auto_hibernate_minutes;
        if mins == 0 {
            return false;
        }
        let threshold = Duration::from_secs(mins * 60);
        let active = self.active_id;
        let mut changed = false;
        let now = Instant::now();
        for tab in &mut self.tabs {
            if tab.id != active
                && Some(tab.id) != self.split_tab_id
                && !tab.pinned
                && !tab.playing_audio
                && tab.webview.is_some()
                && now.duration_since(tab.last_active) >= threshold
            {
                tab.webview = None;
                tab.is_loading = false;
                tab.suspended = false;
                changed = true;
            }
        }
        if changed {
            self.sync_tab_counts();
            let _ = system::trim_all_working_sets();
        }
        changed
    }

    /// Real RAM Hard Limiter: if total Oxide + WebView2 Working Set exceeds the configured
    /// limit, first trims working sets + soft-suspends background tabs, then hibernates the
    /// oldest awake background tabs until under limit.
    fn enforce_ram_limiter(&mut self) -> bool {
        let (enabled, hard, limit_mb) = {
            let st = self.store.lock().unwrap();
            (
                st.settings.gx_ram_limiter_enabled,
                st.settings.gx_ram_hard_limit,
                st.settings.gx_ram_limit_mb,
            )
        };
        if !enabled || limit_mb == 0 {
            return false;
        }
        let limit_bytes = limit_mb.saturating_mul(1024 * 1024);
        if system::memory_summary().total_bytes <= limit_bytes {
            return false;
        }
        // Step 1: Trim working sets & soft-suspend background tabs first (zero data loss)
        let mut changed = false;
        for tab in &mut self.tabs {
            if tab.id != self.active_id
                && Some(tab.id) != self.split_tab_id
                && !tab.playing_audio
            {
                if let Some(wv) = &tab.webview {
                    let _ = set_webview_memory_low(wv, true);
                    if !tab.suspended && suspend_webview(wv) {
                        tab.suspended = true;
                        changed = true;
                    }
                }
            }
        }
        let report = system::trim_all_working_sets();
        if !hard || report.after_bytes <= limit_bytes {
            return changed;
        }
        // Step 2 (Hard Limit): hibernate oldest awake background tabs
        let mut candidates: Vec<(usize, Instant)> = self
            .tabs
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                t.id != self.active_id
                    && Some(t.id) != self.split_tab_id
                    && !t.pinned
                    && !t.playing_audio
                    && t.webview.is_some()
            })
            .map(|(i, t)| (i, t.last_active))
            .collect();
        candidates.sort_by_key(|(_, ts)| *ts);
        for (idx, _) in candidates.into_iter().take(3) {
            self.tabs[idx].webview = None;
            self.tabs[idx].is_loading = false;
            self.tabs[idx].suspended = false;
            changed = true;
        }
        if changed {
            self.sync_tab_counts();
            let _ = system::trim_all_working_sets();
        }
        changed
    }

    fn switch_workspace(
        &mut self,
        window: &Window,
        proxy: &EventLoopProxy<UserEvent>,
        ws: u8,
    ) {
        if self.panic_active {
            return;
        }
        let target = ws.min(2);
        self.active_workspace = target;
        {
            let mut st = self.store.lock().unwrap();
            st.settings.gx_active_workspace = target;
            st.save_settings();
        }
        if let Some(id) = self
            .tabs
            .iter()
            .rev()
            .find(|t| t.workspace == target)
            .map(|t| t.id)
        {
            self.select_tab(window, proxy, id);
        } else {
            let hp = self.homepage();
            self.create_tab(window, proxy, Some(hp), true);
        }
    }

    fn toggle_panic(&mut self, window: &Window, proxy: &EventLoopProxy<UserEvent>) {
        if !self.panic_active {
            if self.html_fullscreen {
                self.html_fullscreen = false;
                if !self.fullscreen_before_html {
                    window.set_fullscreen(None);
                }
                if let Some(tab) = self.tabs.iter().find(|t| t.id == self.active_id) {
                    if let Some(wv) = &tab.webview {
                        let _ = wv.evaluate_script(
                            "if(document.fullscreenElement){document.exitFullscreen().catch(function(){});}",
                        );
                    }
                }
            }
            self.panic_saved_active = Some(self.active_id);
            self.panic_saved_split = self.split_tab_id.take();
            self.panic_unmuted_tabs.clear();
            for t in &mut self.tabs {
                if let Some(wv) = &t.webview {
                    let _ = wv.set_visible(false);
                    let _ = wv.evaluate_script(
                        "document.querySelectorAll('video,audio').forEach(function(m){try{if(!m.paused){m.setAttribute('data-ox-panic-paused','1');m.pause();}}catch(_){}});",
                    );
                }
                if !t.muted {
                    t.muted = true;
                    self.panic_unmuted_tabs.push(t.id);
                    if let Some(wv) = &t.webview {
                        #[cfg(target_os = "windows")]
                        let _ = set_webview_muted(wv, true);
                    }
                }
            }
            self.panic_active = true;
            let safe_url = {
                let u = self.store.lock().unwrap().settings.gx_panic_url.clone();
                if u.trim().is_empty() {
                    "https://en.wikipedia.org/wiki/Rust_(programming_language)".to_string()
                } else {
                    u
                }
            };
            self.create_tab(window, proxy, Some(safe_url), true);
            self.panic_tab_id = Some(self.active_id);
        } else {
            self.exit_panic(window, proxy);
        }
    }

    fn exit_panic(&mut self, window: &Window, proxy: &EventLoopProxy<UserEvent>) {
        self.panic_active = false;
        let panic_id = self.panic_tab_id.take();
        let restore_id = self.panic_saved_active.take();
        let restore_split = self.panic_saved_split.take();
        let unmute_ids = std::mem::take(&mut self.panic_unmuted_tabs);

        if let Some(pid) = panic_id {
            if self.tabs.len() > 1 {
                if let Some(pos) = self.tabs.iter().position(|t| t.id == pid) {
                    let removed = self.tabs.remove(pos);
                    if let Some(wv) = &removed.webview {
                        let _ = wv.set_visible(false);
                    }
                }
            }
        }

        for t in &mut self.tabs {
            if unmute_ids.contains(&t.id) {
                t.muted = false;
                if let Some(wv) = &t.webview {
                    #[cfg(target_os = "windows")]
                    let _ = set_webview_muted(wv, false);
                }
            }
            if let Some(wv) = &t.webview {
                let _ = wv.evaluate_script(
                    "document.querySelectorAll('video[data-ox-panic-paused],audio[data-ox-panic-paused]').forEach(function(m){m.removeAttribute('data-ox-panic-paused');try{m.play();}catch(_){}});",
                );
            }
        }

        self.split_tab_id = restore_split.filter(|sid| self.tabs.iter().any(|t| t.id == *sid));
        let target_id = restore_id
            .filter(|rid| self.tabs.iter().any(|t| t.id == *rid))
            .or_else(|| {
                self.tabs
                    .iter()
                    .find(|t| t.workspace == self.active_workspace)
                    .or_else(|| self.tabs.first())
                    .map(|t| t.id)
            });
        if let Some(tid) = target_id {
            self.active_id = 0;
            self.select_tab(window, proxy, tid);
        }
        self.sync_tab_counts();
        self.persist_session();
    }

    fn media_control(&mut self, tab_id: u64, action: &str) {
        if action == "mute" {
            self.toggle_mute_tab(tab_id);
            return;
        }
        let Some(tab) = self.tabs.iter().find(|t| t.id == tab_id) else {
            return;
        };
        let Some(wv) = &tab.webview else {
            return;
        };
        match action {
            "toggle_play" => {
                let _ = wv.evaluate_script(
                    "(function(){var list=Array.from(document.querySelectorAll('video,audio')).filter(function(m){return m.readyState>0;});if(!list.length){var b=document.querySelector('.ytp-play-button,[aria-label*=\"Play\"],[aria-label*=\"Pause\"],[data-testid=\"control-button-playpause\"]');if(b)b.click();return;}list.sort(function(a,b){return (!b.paused-!a.paused)||((b.videoWidth||0)-(a.videoWidth||0));});var m=list[0];if(m.paused){m.play().catch(function(){});}else{m.pause();}})();",
                );
            }
            "prev" => {
                let _ = wv.evaluate_script(
                    "(function(){var m=document.querySelector('video,audio');if(m&&isFinite(m.currentTime)){m.currentTime=Math.max(0,m.currentTime-10);}})();",
                );
            }
            "next" => {
                let _ = wv.evaluate_script(
                    "(function(){var m=document.querySelector('video,audio');if(m&&isFinite(m.currentTime)){m.currentTime=Math.min(m.duration||m.currentTime+10,m.currentTime+10);}})();",
                );
            }
            "pip" => {
                let _ = wv.evaluate_script("if(window.__oxidePip)window.__oxidePip();");
            }
            _ => {}
        }
    }

    fn fill_password_active(&self, id: u64) {
        let cred = {
            let st = self.store.lock().unwrap();
            st.passwords.iter().find(|p| p.id == id).cloned()
        };
        let Some(cred) = cred else {
            return;
        };
        let Some(tab) = self.tabs.iter().find(|t| t.id == self.active_id) else {
            return;
        };
        let Some(wv) = &tab.webview else {
            return;
        };
        if let (Ok(uj), Ok(pj)) = (
            serde_json::to_string(&cred.username),
            serde_json::to_string(&cred.password),
        ) {
            let script = format!(
                r##"(function(u,p){{
  function setVal(el,val){{
    if(!el)return;
    var proto=Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value');
    if(proto&&proto.set){{proto.set.call(el,val);}}else{{el.value=val;}}
    el.dispatchEvent(new Event('input',{{bubbles:true}}));
    el.dispatchEvent(new Event('change',{{bubbles:true}}));
  }}
  var vis=function(el){{var r=el.getBoundingClientRect();return r.width>0&&r.height>0&&!el.disabled&&!el.readOnly;}};
  var pws=Array.from(document.querySelectorAll('input[type="password"]')).filter(vis);
  var pw=pws[0]||document.querySelector('input[type="password"]');
  var root=(pw&&pw.form)||document;
  var users=Array.from(root.querySelectorAll('input[type="email"],input[type="text"],input[type="tel"],input[autocomplete="username"],input[name*="user" i],input[name*="mail" i],input[name*="login" i],input[id*="user" i],input[id*="mail" i],input[id*="login" i]')).filter(vis);
  var usr=users.find(function(x){{return x!==pw;}})||null;
  if(usr)setVal(usr,u);
  if(pw){{setVal(pw,p);pw.focus();}}
}})({uj},{pj});"##
            );
            let _ = wv.evaluate_script(&script);
        }
    }

    fn reload_if_internal_page(&self, page_prefix: &str) {
        if let Some(tab) = self.tabs.iter().find(|t| t.id == self.active_id) {
            if to_display_url(&tab.url).eq_ignore_ascii_case(page_prefix) {
                if let Some(wv) = &tab.webview {
                    let _ = wv.evaluate_script("window.location.reload();");
                }
            }
        }
    }

    fn resize_layout(&self, chrome: &WebView, window: &Window) {
        if self.html_fullscreen {
            let scale = window.scale_factor();
            let size = window.inner_size().to_logical::<f64>(scale);
            let full_rect = Rect {
                position: WryLogicalPosition::new(0.0, 0.0).into(),
                size: WryLogicalSize::new(size.width.max(1.0), size.height.max(1.0)).into(),
            };
            let _ = chrome.set_visible(false);
            if let Some(sb) = &self.sidebar {
                let _ = sb.set_visible(false);
            }
            if let Some(sid) = self.split_tab_id {
                if let Some(st) = self.tabs.iter().find(|t| t.id == sid) {
                    if let Some(wv) = &st.webview {
                        let _ = wv.set_visible(false);
                    }
                }
            }
            if let Some(tab) = self.tabs.iter().find(|t| t.id == self.active_id) {
                if let Some(wv) = &tab.webview {
                    let _ = wv.set_bounds(full_rect);
                    let _ = wv.set_visible(true);
                }
            }
            return;
        }

        let show_bm = self.show_bookmarks_bar();
        let show_find = self.find_bar_open;
        let show_sb = self.show_gx_sidebar();
        let _ = chrome.set_visible(true);
        let _ = chrome.set_bounds(chrome_rect(window, show_bm, show_find, 0.0));

        if let Some(sb) = &self.sidebar {
            if show_sb {
                let _ = resume_webview(sb);
                let _ = sb.set_bounds(sidebar_rect(window, show_bm, show_find));
                let _ = sb.set_visible(true);
            } else {
                let _ = sb.set_visible(false);
                let _ = suspend_webview(sb);
            }
        }

        let valid_split = self
            .split_tab_id
            .filter(|&sid| sid != self.active_id && self.tabs.iter().any(|t| t.id == sid));

        if let Some(sid) = valid_split {
            let (left_rect, right_rect) =
                split_content_rects_with_sidebar(window, show_bm, show_find, show_sb);
            if let Some(tab) = self.tabs.iter().find(|t| t.id == self.active_id) {
                if let Some(wv) = &tab.webview {
                    let _ = wv.set_bounds(left_rect);
                    let _ = wv.set_visible(true);
                }
            }
            if let Some(tab) = self.tabs.iter().find(|t| t.id == sid) {
                if let Some(wv) = &tab.webview {
                    let _ = wv.set_bounds(right_rect);
                    let _ = wv.set_visible(true);
                }
            }
        } else {
            let rect = content_rect_with_sidebar(window, show_bm, show_find, show_sb);
            if let Some(tab) = self.tabs.iter().find(|t| t.id == self.active_id) {
                if let Some(wv) = &tab.webview {
                    let _ = wv.set_bounds(rect);
                    let _ = wv.set_visible(true);
                }
            }
        }
    }

    fn sync_chrome(&self, chrome: &WebView, window: &Window) {
        let active_tab = self.tabs.iter().find(|t| t.id == self.active_id);
        let active_url = active_tab
            .map(|t| to_display_url(&t.url))
            .unwrap_or_else(|| "oxide://home".to_string());
        let active_title = active_tab
            .map(|t| t.title.clone())
            .unwrap_or_else(|| "Oxide".to_string());
        let active_zoom = active_tab.map(|t| t.zoom).unwrap_or(1.0);
        let active_loading = active_tab.map(|t| t.is_loading).unwrap_or(false);
        let active_host = extract_host(&active_url);

        if let Some(tab) = active_tab {
            let trimmed = tab.title.trim();
            let already_branded = trimmed.eq_ignore_ascii_case("oxide")
                || trimmed.ends_with("— Oxide")
                || trimmed.ends_with("- Oxide");
            let full_title = if already_branded {
                if self.incognito && !trimmed.contains("(Gizli)") {
                    format!("{trimmed} (Gizli)")
                } else {
                    trimmed.to_string()
                }
            } else if self.incognito {
                format!("{trimmed} — Oxide (Gizli)")
            } else {
                format!("{trimmed} — Oxide")
            };
            window.set_title(&full_title);
        } else {
            window.set_title(if self.incognito {
                "Oxide (Gizli)"
            } else {
                "Oxide"
            });
        }

        let (
            active_bookmarked,
            show_bookmarks_bar,
            bookmarks,
            history_recent,
            search_engine,
            theme,
            site_whitelisted,
            site_permissions,
            downloads_recent,
        ) = {
            let st = self.store.lock().unwrap();
            let mut perms = HashMap::new();
            if !active_host.is_empty() {
                for kind in PERMISSION_KINDS {
                    perms.insert((*kind).to_string(), st.get_permission(&active_host, kind));
                }
            }
            let recent_dl: Vec<DownloadSummaryDto> = st
                .downloads
                .iter()
                .take(8)
                .map(|d| DownloadSummaryDto {
                    filename: d.filename.clone(),
                    state: d.state.clone(),
                    progress: if d.state == "completed" { 1.0 } else { -1.0 },
                })
                .collect();
            let recent_hist: Vec<SavedTab> = st
                .history
                .iter()
                .take(20)
                .map(|h| SavedTab {
                    url: h.url.clone(),
                    title: h.title.clone(),
                    workspace: 0,
                })
                .collect();
            (
                st.is_bookmarked(&active_url),
                st.settings.show_bookmarks_bar,
                st.bookmarks.clone(),
                recent_hist,
                st.settings.search_engine.clone(),
                st.settings.theme.clone(),
                !active_host.is_empty() && st.is_whitelisted(&active_host),
                perms,
                recent_dl,
            )
        };

        let (active_in_reading_list, reading_list_items) = {
            let rl = self.reading_list.lock().unwrap();
            let items: Vec<SavedTab> = rl
                .items
                .iter()
                .take(25)
                .map(|it| SavedTab {
                    url: it.url.clone(),
                    title: it.title.clone(),
                    workspace: 0,
                })
                .collect();
            (rl.contains(&active_url), items)
        };

        let downloads_active = self.active_downloads.lock().unwrap().len() as u64;
        let show_download_pill = downloads_active > 0 || !downloads_recent.is_empty();
        let download_progress = if downloads_active > 0 { 0.5 } else { -1.0 };
        let recent_closed: Vec<SavedTab> = if self.panic_active {
            Vec::new()
        } else {
            self.closed_tabs
                .iter()
                .rev()
                .take(10)
                .cloned()
                .collect()
        };

        let mut workspace_counts = [0usize; 3];
        if !self.panic_active {
            for t in &self.tabs {
                let idx = (t.workspace as usize).min(2);
                workspace_counts[idx] += 1;
            }
        }
        let media_tabs: Vec<MediaTabDto> = if self.panic_active {
            Vec::new()
        } else {
            self.tabs
                .iter()
                .filter(|t| t.webview.is_some() && (t.playing_audio || t.muted))
                .map(|t| {
                    let disp = to_display_url(&t.url);
                    MediaTabDto {
                        id: t.id,
                        title: t.title.clone(),
                        host: extract_host(&disp),
                        playing_audio: t.playing_audio,
                        muted: t.muted,
                        workspace: t.workspace,
                    }
                })
                .collect()
        };
        let site_credentials: Vec<SiteCredentialDto> = if self.panic_active || active_host.is_empty() {
            Vec::new()
        } else {
            self.store
                .lock()
                .unwrap()
                .passwords_for_host(&active_host)
                .into_iter()
                .map(|p| SiteCredentialDto {
                    id: p.id,
                    host: p.host,
                    username: p.username,
                })
                .collect()
        };
        let (gx_sidebar_enabled, gx_sounds_enabled, gx_sound_volume) = {
            let st = self.store.lock().unwrap();
            (
                st.settings.gx_sidebar_enabled,
                st.settings.gx_sounds_enabled,
                st.settings.gx_sound_volume,
            )
        };
        let vpn_status = self.vpn.status();

        let ram_mb = system::memory_summary().total_bytes / (1024 * 1024);

        let dto = ChromeStateDto {
            tabs: self
                .tabs
                .iter()
                .filter(|t| {
                    if self.panic_active {
                        Some(t.id) == self.panic_tab_id
                    } else {
                        t.workspace == self.active_workspace || t.id == self.active_id
                    }
                })
                .map(|t| TabStateDto {
                    id: t.id,
                    title: t.title.clone(),
                    url: to_display_url(&t.url),
                    sleeping: t.webview.is_none(),
                    suspended: t.suspended,
                    pinned: t.pinned,
                    is_loading: t.is_loading,
                    muted: t.muted,
                    playing_audio: t.playing_audio,
                    group_id: t.group_id,
                    group_color: t.group_color.clone(),
                })
                .collect(),
            active_id: self.active_id,
            split_tab_id: if self.panic_active {
                None
            } else {
                self.split_tab_id
                    .filter(|&sid| sid != self.active_id && self.tabs.iter().any(|t| t.id == sid))
            },
            profile_name: self.profile_name.clone(),
            active_title,
            active_url,
            active_bookmarked,
            active_in_reading_list,
            active_zoom,
            active_loading,
            adblock_enabled: self.adblock_enabled.load(Ordering::Relaxed),
            blocked_count: self.blocked_count.load(Ordering::Relaxed),
            site_host: active_host,
            site_whitelisted,
            site_permissions,
            show_bookmarks_bar,
            bookmarks,
            history_recent,
            reading_list: reading_list_items,
            recent_closed,
            downloads_active,
            download_progress,
            downloads_recent,
            show_download_pill,
            search_engine,
            theme,
            incognito: self.incognito,
            is_maximized: window.is_maximized(),
            find_bar_open: self.find_bar_open,
            vpn: vpn_status,
            gx_sidebar_enabled,
            gx_sounds_enabled,
            gx_sound_volume,
            active_workspace: self.active_workspace,
            workspace_counts,
            panic_active: self.panic_active,
            ram_mb,
            media_tabs,
            site_credentials,
        };

        if let Ok(json) = serde_json::to_string(&dto) {
            let _ = chrome.evaluate_script(&format!(
                "if (window.oxideUpdate) window.oxideUpdate({json});"
            ));
            if let Some(sb) = &self.sidebar {
                let _ = sb.evaluate_script(&format!(
                    "if (window.oxUpdateSidebar) window.oxUpdateSidebar({json});"
                ));
            }
        }
    }
}

fn main() -> wry::Result<()> {
    let launch_args = LaunchArgs::from_env();

    if launch_args.register_default {
        let ok = system::register_default_browser();
        std::process::exit(if ok { 0 } else { 1 });
    }
    if launch_args.unregister_default {
        let ok = system::unregister_default_browser();
        std::process::exit(if ok { 0 } else { 1 });
    }

    let profile_name = launch_args
        .profile
        .as_deref()
        .map(system::sanitize_profile_name)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "default".to_string());
    let profile_root = system::profile_dir_for(launch_args.profile.as_deref());

    if !launch_args.incognito
        && !launch_args.new_window
        && system::forward_in(&profile_root, &launch_args)
    {
        return Ok(());
    }

    let incognito = launch_args.incognito;
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let owns_instance_lock = if !incognito && !launch_args.new_window {
        let proxy_inst = proxy.clone();
        system::start_listener_in(&profile_root, move |incoming| {
            let _ = proxy_inst.send_event(UserEvent::ExternalLaunch(incoming));
        })
        .is_ok()
    } else {
        false
    };

    let crashed_prev = if !incognito {
        system::begin_session_in(&profile_root)
    } else {
        false
    };

    let window_icon = Icon::from_rgba(ICON_32_RGBA.to_vec(), 32, 32).ok();

    let mut state = BrowserState::new(profile_name, profile_root, incognito, owns_instance_lock);
    let (init_w, init_h, init_max) = {
        let st = state.store.lock().unwrap();
        (
            st.settings.window_width.clamp(560, 3840) as f64,
            st.settings.window_height.clamp(400, 2160) as f64,
            st.settings.window_maximized,
        )
    };

    let window = WindowBuilder::new()
        .with_title(if incognito { "Oxide (Gizli)" } else { "Oxide" })
        .with_window_icon(window_icon)
        .with_decorations(false)
        .with_resizable(true)
        .with_inner_size(LogicalSize::new(init_w, init_h))
        .with_min_inner_size(LogicalSize::new(560.0, 400.0))
        .with_maximized(init_max)
        .build(&event_loop)
        .expect("Failed to create main window");

    let initial_bm = state.show_bookmarks_bar();
    let initial_sb = state.show_gx_sidebar();

    let chrome_proxy = proxy.clone();
    let chrome_webview = WebViewBuilder::new_with_web_context(&mut state.web_context)
        .with_bounds(chrome_rect(&window, initial_bm, false, 0.0))
        .with_html(CHROME_HTML)
        .with_ipc_handler(move |req| {
            if let Ok(cmd) = serde_json::from_str::<IpcCommand>(req.body()) {
                let _ = chrome_proxy.send_event(UserEvent::Command(cmd));
            }
        })
        .build_as_child(&window)?;

    let sidebar_proxy = proxy.clone();
    let sidebar_webview = WebViewBuilder::new_with_web_context(&mut state.web_context)
        .with_bounds(sidebar_rect(&window, initial_bm, false))
        .with_visible(initial_sb)
        .with_html(SIDEBAR_HTML)
        .with_ipc_handler(move |req| {
            if let Ok(cmd) = serde_json::from_str::<IpcCommand>(req.body()) {
                let _ = sidebar_proxy.send_event(UserEvent::Command(cmd));
            }
        })
        .build_as_child(&window)?;
    state.sidebar = Some(sidebar_webview);

    #[cfg(target_os = "windows")]
    let main_hwnd: isize = {
        use tao::platform::windows::WindowExtWindows;
        window.hwnd()
    };
    #[cfg(target_os = "windows")]
    let children_before_popup = enum_child_hwnds(main_hwnd);

    let popup_proxy = proxy.clone();
    let popup_webview = WebViewBuilder::new_with_web_context(&mut state.web_context)
        .with_bounds(Rect {
            position: WryLogicalPosition::new(0.0, 0.0).into(),
            size: WryLogicalSize::new(1.0, 1.0).into(),
        })
        .with_visible(false)
        .with_html(OVERLAY_HTML)
        .with_ipc_handler(move |req| {
            if let Ok(cmd) = serde_json::from_str::<IpcCommand>(req.body()) {
                let _ = popup_proxy.send_event(UserEvent::Command(cmd));
            }
        })
        .build_as_child(&window)?;

    #[cfg(target_os = "windows")]
    let popup_hwnd: isize = {
        let after = enum_child_hwnds(main_hwnd);
        after
            .into_iter()
            .find(|h| !children_before_popup.contains(h))
            .unwrap_or(0)
    };
    let mut popup_rect_state: Option<(f64, f64, f64, f64)> = None;
    let mut popup_visible = false;
    let mut was_minimized = false;

    // Keep internal chrome/sidebar/popup WebViews in LOW memory target mode permanently
    let _ = set_webview_memory_low(&chrome_webview, true);
    let _ = set_webview_memory_low(&popup_webview, true);
    if let Some(sb) = &state.sidebar {
        let _ = set_webview_memory_low(sb, true);
    }

    state.restore_or_init_tabs(&window, &proxy, &launch_args.urls, crashed_prev);

    let mut next_hibernate_check = Instant::now() + HIBERNATE_CHECK_INTERVAL;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::WaitUntil(next_hibernate_check);

        match event {
            Event::NewEvents(_) => {
                let now = Instant::now();
                if now >= next_hibernate_check {
                    next_hibernate_check = now + HIBERNATE_CHECK_INTERVAL;
                    let s1 = state.suspend_stale_tabs();
                    let h1 = state.hibernate_stale_tabs();
                    let h2 = state.enforce_ram_limiter();
                    if s1 || h1 || h2 || !was_minimized {
                        state.sync_chrome(&chrome_webview, &window);
                    }
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if !state.incognito {
                    let scale = window.scale_factor();
                    let sz = window.inner_size().to_logical::<f64>(scale);
                    state.store.lock().unwrap().save_window_geometry(
                        sz.width.round() as u32,
                        sz.height.round() as u32,
                        window.is_maximized(),
                    );
                }
                state.persist_session();
                state.cleanup_on_exit(&chrome_webview);
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. },
                ..
            } => {
                if popup_visible {
                    popup_visible = false;
                    popup_rect_state = None;
                    let _ = popup_webview.set_visible(false);
                    let _ = chrome_webview.evaluate_script("if(window.__oxCloseOverlay)window.__oxCloseOverlay();");
                }
                let is_min = window.is_minimized();
                if is_min && !was_minimized {
                    was_minimized = true;
                    let trim_min = state.store.lock().unwrap().settings.trim_on_minimize;
                    if trim_min {
                        // Also lower active tab target while minimized (unless playing audio)
                        if let Some(tab) = state.tabs.iter().find(|t| t.id == state.active_id) {
                            if !tab.playing_audio {
                                if let Some(wv) = &tab.webview {
                                    let _ = set_webview_memory_low(wv, true);
                                }
                            }
                        }
                        let _ = state.optimize_memory(&chrome_webview, &popup_webview);
                    }
                    return;
                } else if !is_min && was_minimized {
                    was_minimized = false;
                    if let Some(tab) = state.tabs.iter().find(|t| t.id == state.active_id) {
                        if let Some(wv) = &tab.webview {
                            let _ = set_webview_memory_low(wv, false);
                        }
                    }
                }
                state.resize_layout(&chrome_webview, &window);
                state.sync_chrome(&chrome_webview, &window);
            }
            Event::WindowEvent {
                event: WindowEvent::Focused(false),
                ..
            } => {
                if popup_visible {
                    popup_visible = false;
                    popup_rect_state = None;
                    let _ = popup_webview.set_visible(false);
                    let _ = chrome_webview.evaluate_script("if(window.__oxCloseOverlay)window.__oxCloseOverlay();");
                }
            }
            Event::UserEvent(user_event) => match user_event {
                UserEvent::ExternalLaunch(args) => {
                    window.set_minimized(false);
                    window.set_focus();
                    for u in args.urls {
                        state.create_tab(&window, &proxy, Some(u), true);
                    }
                    state.sync_chrome(&chrome_webview, &window);
                }
                UserEvent::Command(cmd) => match cmd {
                    IpcCommand::ChromeReady => {
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::DragWindow => {
                        let _ = window.drag_window();
                    }
                    IpcCommand::ResizeWindow { direction } => {
                        if let Some(dir) = parse_resize_direction(&direction) {
                            let _ = window.drag_resize_window(dir);
                        }
                    }
                    IpcCommand::WindowMinimize => {
                        window.set_minimized(true);
                    }
                    IpcCommand::ToggleMaximize => {
                        window.set_maximized(!window.is_maximized());
                        state.resize_layout(&chrome_webview, &window);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::WindowClose => {
                        if !state.incognito {
                            let scale = window.scale_factor();
                            let sz = window.inner_size().to_logical::<f64>(scale);
                            state.store.lock().unwrap().save_window_geometry(
                                sz.width.round() as u32,
                                sz.height.round() as u32,
                                window.is_maximized(),
                            );
                        }
                        state.persist_session();
                        state.cleanup_on_exit(&chrome_webview);
                        *control_flow = ControlFlow::Exit;
                    }
                    IpcCommand::ToggleFullscreen => {
                        if window.fullscreen().is_some() {
                            window.set_fullscreen(None);
                        } else {
                            window.set_fullscreen(Some(Fullscreen::Borderless(None)));
                        }
                        state.resize_layout(&chrome_webview, &window);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::OpenDevtools => {
                        if let Some(tab) = state.tabs.iter().find(|t| t.id == state.active_id) {
                            if let Some(wv) = &tab.webview {
                                wv.open_devtools();
                            }
                        }
                    }
                    IpcCommand::PrintPage | IpcCommand::SavePage => {
                        if let Some(tab) = state.tabs.iter().find(|t| t.id == state.active_id) {
                            if let Some(wv) = &tab.webview {
                                let _ = wv.evaluate_script("window.print();");
                            }
                        }
                    }
                    IpcCommand::CapturePage { full } => {
                        if let Some(tab) = state.tabs.iter().find(|t| t.id == state.active_id) {
                            if let Some(wv) = &tab.webview {
                                if full {
                                    let _ = wv.evaluate_script("window.scrollTo(0, 0);");
                                }
                                #[cfg(target_os = "windows")]
                                let ok = capture_webview_png(
                                    wv,
                                    Arc::clone(&state.store),
                                    proxy.clone(),
                                    state.incognito,
                                );
                                #[cfg(not(target_os = "windows"))]
                                let ok = false;

                                if !ok {
                                    let _ = wv.evaluate_script("window.print();");
                                }
                            }
                        }
                    }
                    IpcCommand::ToggleReaderMode => {
                        if let Some(tab) = state.tabs.iter().find(|t| t.id == state.active_id) {
                            if let Some(wv) = &tab.webview {
                                let _ = wv.evaluate_script(
                                    "if (window.__oxideToggleReader) window.__oxideToggleReader();",
                                );
                            }
                        }
                    }
                    IpcCommand::TogglePageDark => {
                        if let Some(tab) = state.tabs.iter().find(|t| t.id == state.active_id) {
                            if let Some(wv) = &tab.webview {
                                let _ = wv.evaluate_script(
                                    "if (window.__oxideToggleDark) window.__oxideToggleDark();",
                                );
                            }
                        }
                    }
                    IpcCommand::TogglePip => {
                        if let Some(tab) = state.tabs.iter().find(|t| t.id == state.active_id) {
                            if let Some(wv) = &tab.webview {
                                let _ = wv.evaluate_script(
                                    "if (window.__oxidePip) window.__oxidePip();",
                                );
                            }
                        }
                    }
                    IpcCommand::ViewSource => {
                        if let Some(tab) = state.tabs.iter().find(|t| t.id == state.active_id) {
                            let url = to_display_url(&tab.url);
                            if url.starts_with("http://") || url.starts_with("https://") {
                                let src_url = format!("view-source:{url}");
                                state.create_tab(&window, &proxy, Some(src_url), true);
                                state.sync_chrome(&chrome_webview, &window);
                            } else if let Some(wv) = &tab.webview {
                                wv.open_devtools();
                            }
                        }
                    }
                    IpcCommand::OpenClearData => {
                        state.create_tab(&window, &proxy, Some("oxide://clear-data".to_string()), true);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::ToggleMuteActive => {
                        let id = state.active_id;
                        state.toggle_mute_tab(id);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::OpenTabSearch => {
                        let _ = chrome_webview.focus();
                        let _ = chrome_webview.evaluate_script(
                            "if (window.oxideOpenTabSearch) window.oxideOpenTabSearch();",
                        );
                    }
                    IpcCommand::OpenCommandPalette => {
                        let _ = chrome_webview.focus();
                        let _ = chrome_webview.evaluate_script(
                            "if (window.oxideOpenPalette) window.oxideOpenPalette();",
                        );
                    }
                    IpcCommand::NewIncognitoWindow => {
                        if let Ok(exe) = std::env::current_exe() {
                            let _ = Command::new(exe).arg("--incognito").spawn();
                        }
                    }
                    IpcCommand::SetDropdownOpen { .. } => {
                        // Popups now float in `popup_webview` without ever pushing page content down.
                        state.dropdown_height = 0.0;
                    }
                    IpcCommand::ResizeOverlay { height } => {
                        if popup_visible {
                            if let Some((cx, cy, w, prev_h)) = popup_rect_state {
                                let scale = window.scale_factor();
                                let sz = window.inner_size().to_logical::<f64>(scale);
                                let nh = height.clamp(40.0, (sz.height - cy - 12.0).max(60.0));
                                if (nh - prev_h).abs() > 1.0 {
                                    popup_rect_state = Some((cx, cy, w, nh));
                                    let _ = popup_webview.set_bounds(Rect {
                                        position: WryLogicalPosition::new(cx, cy).into(),
                                        size: WryLogicalSize::new(w, nh).into(),
                                    });
                                }
                            }
                        }
                    }
                    IpcCommand::ShowOverlay {
                        x,
                        y,
                        width,
                        height,
                        html,
                        focus_input,
                    } => {
                        let scale = window.scale_factor();
                        let sz = window.inner_size().to_logical::<f64>(scale);
                        let w = width.clamp(120.0, (sz.width - 12.0).max(120.0));
                        let h = height.clamp(40.0, (sz.height - y - 12.0).max(60.0));
                        let cx = x.clamp(6.0, (sz.width - w - 6.0).max(6.0));
                        let cy = y.clamp(32.0, (sz.height - h - 6.0).max(32.0));
                        popup_rect_state = Some((cx, cy, w, h));
                        let _ = popup_webview.set_bounds(Rect {
                            position: WryLogicalPosition::new(cx, cy).into(),
                            size: WryLogicalSize::new(w, h).into(),
                        });
                        #[cfg(target_os = "windows")]
                        bring_hwnd_to_top(popup_hwnd);
                        let theme = state.store.lock().unwrap().settings.theme.clone();
                        let payload = serde_json::json!({
                            "theme": theme,
                            "incognito": state.incognito,
                            "html": html,
                            "focus_input": focus_input,
                        });
                        if let Ok(js) = serde_json::to_string(&payload) {
                            let _ = popup_webview.evaluate_script(&format!(
                                "if(window.oxRenderOverlay)window.oxRenderOverlay({js});"
                            ));
                        }
                        let _ = popup_webview.set_visible(true);
                        popup_visible = true;
                        if focus_input {
                            let _ = popup_webview.focus();
                        }
                    }
                    IpcCommand::UpdateOverlayHtml {
                        html,
                        height,
                        keep_inp_id,
                        keep_val,
                    } => {
                        if popup_visible {
                            if let (Some(nh), Some((cx, cy, w, _))) = (height, popup_rect_state) {
                                let scale = window.scale_factor();
                                let sz = window.inner_size().to_logical::<f64>(scale);
                                let h = nh.clamp(40.0, (sz.height - cy - 12.0).max(60.0));
                                popup_rect_state = Some((cx, cy, w, h));
                                let _ = popup_webview.set_bounds(Rect {
                                    position: WryLogicalPosition::new(cx, cy).into(),
                                    size: WryLogicalSize::new(w, h).into(),
                                });
                            }
                            let theme = state.store.lock().unwrap().settings.theme.clone();
                            let payload = serde_json::json!({
                                "theme": theme,
                                "incognito": state.incognito,
                                "html": html,
                                "keep_inp_id": keep_inp_id,
                                "keep_val": keep_val,
                            });
                            if let Ok(js) = serde_json::to_string(&payload) {
                                let _ = popup_webview.evaluate_script(&format!(
                                    "if(window.oxRenderOverlay)window.oxRenderOverlay({js});"
                                ));
                            }
                        }
                    }
                    IpcCommand::CloseOverlay => {
                        if popup_visible {
                            popup_visible = false;
                            popup_rect_state = None;
                            let _ = popup_webview.set_visible(false);
                        }
                    }
                    IpcCommand::OverlayAct { id } => {
                        let _ = chrome_webview.evaluate_script(&format!(
                            "if(window.__oxTriggerAct)window.__oxTriggerAct({id});"
                        ));
                    }
                    IpcCommand::OverlayInput { id, value, key } => {
                        if let (Ok(vj), Ok(kj)) =
                            (serde_json::to_string(&value), serde_json::to_string(&key))
                        {
                            let _ = chrome_webview.evaluate_script(&format!(
                                "if(window.__oxTriggerInput)window.__oxTriggerInput({id},{vj},{kj});"
                            ));
                        }
                    }
                    IpcCommand::VpnToggle {
                        region,
                        custom_proxy,
                    } => {
                        if state.vpn.is_enabled() {
                            state.vpn.disconnect();
                            state.reload_if_internal_page("oxide://core");
state.reload_if_internal_page("oxide://gx-control");
                            state.sync_chrome(&chrome_webview, &window);
                        } else {
                            let (reg, cproxy) = {
                                let mut st = state.store.lock().unwrap();
                                if !region.trim().is_empty() {
                                    st.settings.vpn_region =
                                        vpn::normalize_region(&region).to_string();
                                }
                                if !custom_proxy.trim().is_empty() {
                                    st.settings.vpn_custom_proxy = custom_proxy.trim().to_string();
                                }
                                st.save_settings();
                                (
                                    st.settings.vpn_region.clone(),
                                    st.settings.vpn_custom_proxy.clone(),
                                )
                            };
                            let proxy_vpn = proxy.clone();
                            state.vpn.connect_async(reg, cproxy, move || {
                                let _ = proxy_vpn.send_event(UserEvent::VpnUpdated);
                            });
                            state.sync_chrome(&chrome_webview, &window);
                        }
                    }
                    IpcCommand::VpnSetRegion { region } => {
                        let norm = vpn::normalize_region(&region).to_string();
                        let cproxy = {
                            let mut st = state.store.lock().unwrap();
                            st.settings.vpn_region = norm.clone();
                            st.save_settings();
                            st.settings.vpn_custom_proxy.clone()
                        };
                        if state.vpn.is_enabled() {
                            let proxy_vpn = proxy.clone();
                            state.vpn.connect_async(norm, cproxy, move || {
                                let _ = proxy_vpn.send_event(UserEvent::VpnUpdated);
                            });
                        }
                        state.reload_if_internal_page("oxide://core");
state.reload_if_internal_page("oxide://gx-control");
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::UpdateGxSettings {
                        gx_sidebar_enabled,
                        gx_sounds_enabled,
                        gx_sound_volume,
                        gx_ram_limiter_enabled,
                        gx_ram_limit_mb,
                        gx_ram_hard_limit,
                        gx_cpu_limiter_enabled,
                        gx_cpu_limit_pct,
                        gx_net_limiter_enabled,
                        gx_net_limit_mbps,
                        gx_force_dark_pages,
                        gx_panic_url,
                        vpn_region,
                        vpn_custom_proxy,
                        memory_profile,
                        auto_suspend_seconds,
                        trim_on_minimize,
                    } => {
                        {
                            let mut st = state.store.lock().unwrap();
                            st.settings.gx_sidebar_enabled = gx_sidebar_enabled;
                            st.settings.gx_sounds_enabled = gx_sounds_enabled;
                            st.settings.gx_sound_volume = gx_sound_volume.clamp(5, 100);
                            st.settings.gx_ram_limiter_enabled = gx_ram_limiter_enabled;
                            st.settings.gx_ram_limit_mb = gx_ram_limit_mb.clamp(256, 16384);
                            st.settings.gx_ram_hard_limit = gx_ram_hard_limit;
                            st.settings.gx_cpu_limiter_enabled = gx_cpu_limiter_enabled;
                            st.settings.gx_cpu_limit_pct = gx_cpu_limit_pct.clamp(25, 100);
                            st.settings.gx_net_limiter_enabled = gx_net_limiter_enabled;
                            st.settings.gx_net_limit_mbps = gx_net_limit_mbps.clamp(1, 500);
                            st.settings.gx_force_dark_pages = gx_force_dark_pages;
                            if !gx_panic_url.trim().is_empty() {
                                st.settings.gx_panic_url = gx_panic_url.trim().to_string();
                            }
                            if !vpn_region.trim().is_empty() {
                                st.settings.vpn_region =
                                    vpn::normalize_region(&vpn_region).to_string();
                            }
                            st.settings.vpn_custom_proxy = vpn_custom_proxy.trim().to_string();
                            let mp = memory_profile.trim().to_ascii_lowercase();
                            if matches!(mp.as_str(), "eco" | "balanced" | "performance") {
                                st.settings.memory_profile = mp;
                            }
                            if let Some(secs) = auto_suspend_seconds {
                                st.settings.auto_suspend_seconds = secs.min(600);
                            }
                            if let Some(tm) = trim_on_minimize {
                                st.settings.trim_on_minimize = tm;
                            }
                            st.save_settings();
                        }
                        state
                            .vpn
                            .set_network_limit(gx_net_limiter_enabled, gx_net_limit_mbps);
                        system::apply_cpu_limiter(gx_cpu_limiter_enabled, gx_cpu_limit_pct);
                        let _ = state.enforce_ram_limiter();
                        state.resize_layout(&chrome_webview, &window);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::OptimizeMemory => {
                        let _ = state.optimize_memory(&chrome_webview, &popup_webview);
                        state.sync_chrome(&chrome_webview, &window);
                        state.reload_if_internal_page("oxide://core");
                        state.reload_if_internal_page("oxide://gx-control");
                        state.reload_if_internal_page("oxide://performance");
                        state.reload_if_internal_page("oxide://tasks");
                    }
                    IpcCommand::SwitchWorkspace { workspace } => {
                        state.switch_workspace(&window, &proxy, workspace);
                        state.resize_layout(&chrome_webview, &window);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::ToggleGxSidebar => {
                        {
                            let mut st = state.store.lock().unwrap();
                            st.settings.gx_sidebar_enabled = !st.settings.gx_sidebar_enabled;
                            st.save_settings();
                        }
                        state.resize_layout(&chrome_webview, &window);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::ToggleGxSounds => {
                        {
                            let mut st = state.store.lock().unwrap();
                            st.settings.gx_sounds_enabled = !st.settings.gx_sounds_enabled;
                            st.save_settings();
                        }
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::TogglePanic => {
                        state.toggle_panic(&window, &proxy);
                        state.resize_layout(&chrome_webview, &window);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::NewTab { url } => {
                        let focus_addr = url.is_none();
                        state.create_tab(&window, &proxy, url, true);
                        state.sync_chrome(&chrome_webview, &window);
                        if focus_addr {
                            let _ = chrome_webview.focus();
                            let _ = chrome_webview.evaluate_script(
                                "if (window.oxideFocusAddress) window.oxideFocusAddress();",
                            );
                        }
                    }
                    IpcCommand::SelectTab { id } => {
                        state.select_tab(&window, &proxy, id);
                        state.resize_layout(&chrome_webview, &window);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::SelectTabIndex { index } => {
                        if let Some(tab) = state.tabs.get(index) {
                            let id = tab.id;
                            state.select_tab(&window, &proxy, id);
                            state.resize_layout(&chrome_webview, &window);
                            state.sync_chrome(&chrome_webview, &window);
                        }
                    }
                    IpcCommand::CloseTab { id } => {
                        if state.close_tab(&window, &proxy, id) {
                            state.cleanup_on_exit(&chrome_webview);
                            *control_flow = ControlFlow::Exit;
                        } else {
                            state.resize_layout(&chrome_webview, &window);
                            state.sync_chrome(&chrome_webview, &window);
                            state.reload_if_internal_page("oxide://tasks");
                        }
                    }
                    IpcCommand::CloseActiveTab => {
                        let id = state.active_id;
                        if state.close_tab(&window, &proxy, id) {
                            state.cleanup_on_exit(&chrome_webview);
                            *control_flow = ControlFlow::Exit;
                        } else {
                            state.resize_layout(&chrome_webview, &window);
                            state.sync_chrome(&chrome_webview, &window);
                        }
                    }
                    IpcCommand::ReopenClosedTab => {
                        state.reopen_closed_tab(&window, &proxy);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::NextTab => {
                        if state.tabs.len() > 1 {
                            if let Some(pos) =
                                state.tabs.iter().position(|t| t.id == state.active_id)
                            {
                                let next_id = state.tabs[(pos + 1) % state.tabs.len()].id;
                                state.select_tab(&window, &proxy, next_id);
                                state.sync_chrome(&chrome_webview, &window);
                            }
                        }
                    }
                    IpcCommand::PrevTab => {
                        if state.tabs.len() > 1 {
                            if let Some(pos) =
                                state.tabs.iter().position(|t| t.id == state.active_id)
                            {
                                let prev_idx = if pos == 0 {
                                    state.tabs.len() - 1
                                } else {
                                    pos - 1
                                };
                                let prev_id = state.tabs[prev_idx].id;
                                state.select_tab(&window, &proxy, prev_id);
                                state.sync_chrome(&chrome_webview, &window);
                            }
                        }
                    }
                    IpcCommand::MoveTab { from_id, to_id } => {
                        state.move_tab(from_id, to_id);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::ReloadTab { id } => {
                        state.reload_tab(&window, &proxy, id);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::DuplicateTab { id } => {
                        state.duplicate_tab(&window, &proxy, id);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::TogglePinTab { id } => {
                        state.toggle_pin_tab(id);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::ToggleMuteTab { id } => {
                        state.toggle_mute_tab(id);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::GroupTab { id, color } => {
                        state.group_tab(id, color);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::UngroupTab { id } => {
                        state.ungroup_tab(id);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::ToggleSplitView { id } => {
                        state.toggle_split_view(&window, &proxy, id);
                        state.resize_layout(&chrome_webview, &window);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::SwapSplitView => {
                        state.swap_split_view();
                        state.resize_layout(&chrome_webview, &window);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::CloseSplitView => {
                        state.close_split_view();
                        state.resize_layout(&chrome_webview, &window);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::CreateProfile { name } => {
                        if system::create_profile(&name) {
                            state.reload_if_internal_page("oxide://settings");
                        }
                    }
                    IpcCommand::LaunchProfile { name } => {
                        if let Ok(exe) = std::env::current_exe() {
                            let clean = system::sanitize_profile_name(&name);
                            let mut cmd = Command::new(exe);
                            if !clean.is_empty() && !clean.eq_ignore_ascii_case("default") {
                                cmd.arg("--profile").arg(&clean);
                            }
                            if clean.eq_ignore_ascii_case(&state.profile_name)
                                || (clean.is_empty() && state.profile_name == "default")
                            {
                                cmd.arg("--new-window");
                            }
                            let _ = cmd.spawn();
                        }
                    }
                    IpcCommand::HibernateTab { id } => {
                        state.hibernate_tab(id);
                        state.sync_chrome(&chrome_webview, &window);
                        state.reload_if_internal_page("oxide://tasks");
                    }
                    IpcCommand::CloseOtherTabs { id } => {
                        state.close_other_tabs(&window, &proxy, id);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::CloseTabsToRight { id } => {
                        state.close_tabs_to_right(&window, &proxy, id);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::Navigate { url } => {
                        state.dropdown_height = 0.0;
                        state.resize_layout(&chrome_webview, &window);
                        state.navigate_active(&window, &proxy, &url);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::Back => {
                        if let Some(tab) = state.active_tab_mut() {
                            if let Some(wv) = &tab.webview {
                                let _ = wv.evaluate_script("window.history.back();");
                            }
                        }
                    }
                    IpcCommand::Forward => {
                        if let Some(tab) = state.active_tab_mut() {
                            if let Some(wv) = &tab.webview {
                                let _ = wv.evaluate_script("window.history.forward();");
                            }
                        }
                    }
                    IpcCommand::Reload => {
                        let id = state.active_id;
                        state.reload_tab(&window, &proxy, id);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::FocusAddress => {
                        let _ = chrome_webview.focus();
                        let _ = chrome_webview.evaluate_script(
                            "if (window.oxideFocusAddress) window.oxideFocusAddress();",
                        );
                    }
                    IpcCommand::QuerySuggestions { query } => {
                        let items = state.store.lock().unwrap().suggest(&query, 8);
                        if let Ok(json) = serde_json::to_string(&items) {
                            let _ = chrome_webview.evaluate_script(&format!(
                                "if (window.oxideSuggestions) window.oxideSuggestions({json});"
                            ));
                        }
                    }
                    IpcCommand::HibernateInactive => {
                        state.hibernate_all_inactive();
                        state.sync_chrome(&chrome_webview, &window);
                        state.reload_if_internal_page("oxide://core");
                        state.reload_if_internal_page("oxide://gx-control");
                        state.reload_if_internal_page("oxide://performance");
                        state.reload_if_internal_page("oxide://tasks");
                    }
                    IpcCommand::ToggleAdblock => {
                        let next = !state.adblock_enabled.load(Ordering::Relaxed);
                        state.adblock_enabled.store(next, Ordering::Relaxed);
                        {
                            let mut st = state.store.lock().unwrap();
                            st.settings.adblock_enabled = next;
                            st.save_settings();
                        }
                        if let Some(tab) = state.tabs.iter().find(|t| t.id == state.active_id) {
                            let disp = to_display_url(&tab.url);
                            if !disp.starts_with("oxide://") {
                                let host = extract_host(&disp);
                                let whitelisted = state
                                    .adblock_whitelist
                                    .read()
                                    .map(|wl| wl.contains(&host))
                                    .unwrap_or(false);
                                if let Some(wv) = &tab.webview {
                                    let _ = wv.evaluate_script(adblock::cosmetic_adblock_script(
                                        next && !whitelisted,
                                    ));
                                }
                            }
                        }
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::ToggleSiteWhitelist { host } => {
                        let target_host = host
                            .filter(|h| !h.trim().is_empty())
                            .unwrap_or_else(|| {
                                state
                                    .tabs
                                    .iter()
                                    .find(|t| t.id == state.active_id)
                                    .map(|t| extract_host(&to_display_url(&t.url)))
                                    .unwrap_or_default()
                            });
                        if !target_host.is_empty() {
                            let added = state.store.lock().unwrap().toggle_whitelist(&target_host);
                            if let Ok(mut wl) = state.adblock_whitelist.write() {
                                let normalized = target_host.trim().to_ascii_lowercase();
                                if added {
                                    wl.insert(normalized);
                                } else {
                                    wl.remove(&normalized);
                                }
                            }
                            state.sync_chrome(&chrome_webview, &window);
                            state.reload_if_internal_page("oxide://settings");
                        }
                    }
                    IpcCommand::SetCustomFilters { text } => {
                        let parsed = {
                            let mut st = state.store.lock().unwrap();
                            st.set_custom_filters(&text);
                            FilterSet::parse(&st.settings.custom_filters)
                        };
                        if let Ok(mut flt) = state.custom_filters.write() {
                            *flt = parsed;
                        }
                    }
                    IpcCommand::AddSearchEngine {
                        name,
                        keyword,
                        url_template,
                    } => {
                        state
                            .store
                            .lock()
                            .unwrap()
                            .add_search_engine(&name, &keyword, &url_template);
                        state.reload_if_internal_page("oxide://settings");
                    }
                    IpcCommand::RemoveSearchEngine { name } => {
                        state.store.lock().unwrap().remove_search_engine(&name);
                        state.reload_if_internal_page("oxide://settings");
                    }
                    IpcCommand::ToggleBookmark => {
                        if let Some(tab) = state.tabs.iter().find(|t| t.id == state.active_id) {
                            let url = to_display_url(&tab.url);
                            let title = tab.title.clone();
                            state.store.lock().unwrap().toggle_bookmark(&url, &title);
                            state.sync_chrome(&chrome_webview, &window);
                        }
                    }
                    IpcCommand::EditBookmark { url, title, folder } => {
                        let clean = to_display_url(&url);
                        {
                            let mut st = state.store.lock().unwrap();
                            if let Some(bm) = st.bookmarks.iter_mut().find(|b| b.url == clean) {
                                if !title.trim().is_empty() {
                                    bm.title = title.trim().to_string();
                                }
                                st.save_bookmarks();
                            } else {
                                st.toggle_bookmark(&clean, &title);
                            }
                            st.set_bookmark_folder(&clean, &folder);
                        }
                        state.sync_chrome(&chrome_webview, &window);
                        state.reload_if_internal_page("oxide://bookmarks");
                    }
                    IpcCommand::RemoveBookmark { url } => {
                        state.store.lock().unwrap().remove_bookmark(&url);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::ImportBookmarks { format, content } => {
                        {
                            let mut st = state.store.lock().unwrap();
                            if format.eq_ignore_ascii_case("json") {
                                st.import_bookmarks_json(&content);
                            } else {
                                st.import_bookmarks_html(&content);
                            }
                        }
                        state.sync_chrome(&chrome_webview, &window);
                        state.reload_if_internal_page("oxide://bookmarks");
                    }
                    IpcCommand::ExportBookmarks => {
                        let html = state.store.lock().unwrap().export_bookmarks_html();
                        let dest = unique_download_path(&downloads_dir(), "oxide-bookmarks.html");
                        if std::fs::write(&dest, html).is_ok() {
                            let _ = Command::new("explorer")
                                .arg(format!("/select,{}", dest.to_string_lossy()))
                                .spawn();
                        }
                    }
                    IpcCommand::ToggleBookmarksBar => {
                        {
                            let mut st = state.store.lock().unwrap();
                            st.settings.show_bookmarks_bar = !st.settings.show_bookmarks_bar;
                            st.save_settings();
                        }
                        state.resize_layout(&chrome_webview, &window);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::AddReadingList => {
                        if let Some(tab) = state.tabs.iter().find(|t| t.id == state.active_id) {
                            let url = to_display_url(&tab.url);
                            let title = tab.title.clone();
                            state.reading_list.lock().unwrap().toggle(&url, &title);
                            state.sync_chrome(&chrome_webview, &window);
                            state.reload_if_internal_page("oxide://reading-list");
                        }
                    }
                    IpcCommand::AddReadingItem { url, title } => {
                        state.reading_list.lock().unwrap().add(&url, &title);
                        state.sync_chrome(&chrome_webview, &window);
                        state.reload_if_internal_page("oxide://reading-list");
                    }
                    IpcCommand::ToggleReadingItem { url } => {
                        {
                            let mut rl = state.reading_list.lock().unwrap();
                            let current = rl
                                .items
                                .iter()
                                .find(|it| it.url == url)
                                .map(|it| it.read)
                                .unwrap_or(false);
                            rl.set_read(&url, !current);
                        }
                        state.sync_chrome(&chrome_webview, &window);
                        state.reload_if_internal_page("oxide://reading-list");
                    }
                    IpcCommand::RemoveReadingItem { url } => {
                        state.reading_list.lock().unwrap().remove(&url);
                        state.sync_chrome(&chrome_webview, &window);
                        state.reload_if_internal_page("oxide://reading-list");
                    }
                    IpcCommand::SaveNote { id, title, body } => {
                        {
                            let mut notes = state.notes.lock().unwrap();
                            if id == 0 {
                                notes.add(&title, &body);
                            } else {
                                notes.update(id, &title, &body);
                            }
                        }
                        state.reload_if_internal_page("oxide://notes");
                    }
                    IpcCommand::QuickSaveNote { title, body } => {
                        state.notes.lock().unwrap().add(&title, &body);
                        state.reload_if_internal_page("oxide://notes");
                    }
                    IpcCommand::DeleteNote { id } => {
                        state.notes.lock().unwrap().delete(id);
                        state.reload_if_internal_page("oxide://notes");
                    }
                    IpcCommand::MediaControl { tab_id, action } => {
                        state.media_control(tab_id, &action);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::SavePassword {
                        host,
                        username,
                        password,
                    } => {
                        state
                            .store
                            .lock()
                            .unwrap()
                            .save_password(&host, &username, &password);
                        state.reload_if_internal_page("oxide://passwords");
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::DeletePassword { id } => {
                        state.store.lock().unwrap().delete_password(id);
                        state.reload_if_internal_page("oxide://passwords");
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::FillPassword { id } => {
                        state.fill_password_active(id);
                    }
                    IpcCommand::RestoreCrashSession => {
                        let saved = std::mem::take(&mut *state.crash_tabs.lock().unwrap());
                        if !saved.is_empty() {
                            let old_active = state.active_id;
                            for (idx, st) in saved.into_iter().enumerate() {
                                state.create_tab(&window, &proxy, Some(st.url), idx == 0);
                            }
                            let _ = state.close_tab(&window, &proxy, old_active);
                            state.sync_chrome(&chrome_webview, &window);
                        }
                    }
                    IpcCommand::DismissCrashSession => {
                        state.crash_tabs.lock().unwrap().clear();
                        let hp = state.homepage();
                        state.navigate_active(&window, &proxy, &hp);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::ZoomIn => {
                        state.adjust_zoom(Some(0.1));
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::ZoomOut => {
                        state.adjust_zoom(Some(-0.1));
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::ZoomReset => {
                        state.adjust_zoom(None);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::OpenFindBar => {
                        state.find_bar_open = true;
                        state.resize_layout(&chrome_webview, &window);
                        state.sync_chrome(&chrome_webview, &window);
                        let _ = chrome_webview.focus();
                        let _ = chrome_webview.evaluate_script(
                            "if (window.oxideOpenFind) window.oxideOpenFind();",
                        );
                    }
                    IpcCommand::ToggleFindBar { open } => {
                        state.find_bar_open = open;
                        state.resize_layout(&chrome_webview, &window);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::FindInPage { query, backwards } => {
                        if let Some(tab) = state.tabs.iter().find(|t| t.id == state.active_id) {
                            if let Some(wv) = &tab.webview {
                                if let Ok(q) = serde_json::to_string(&query) {
                                    let back = if backwards { "true" } else { "false" };
                                    let _ = wv.evaluate_script(&format!(
                                        "window.find({q}, false, {back}, true);"
                                    ));
                                }
                            }
                        }
                    }
                    IpcCommand::FindClear => {
                        if let Some(tab) = state.tabs.iter().find(|t| t.id == state.active_id) {
                            if let Some(wv) = &tab.webview {
                                let _ = wv.evaluate_script(
                                    "if (window.getSelection) window.getSelection().removeAllRanges();",
                                );
                            }
                        }
                    }
                    IpcCommand::SetSitePermission {
                        permission,
                        value,
                        host,
                    } => {
                        let target_host = host
                            .filter(|h| !h.trim().is_empty())
                            .unwrap_or_else(|| {
                                state
                                    .tabs
                                    .iter()
                                    .find(|t| t.id == state.active_id)
                                    .map(|t| extract_host(&to_display_url(&t.url)))
                                    .unwrap_or_default()
                            });
                        if !target_host.is_empty() {
                            state
                                .store
                                .lock()
                                .unwrap()
                                .set_permission(&target_host, &permission, &value);
                            state.sync_chrome(&chrome_webview, &window);
                        }
                    }
                    IpcCommand::ClearSitePermissions { host } => {
                        state.store.lock().unwrap().clear_site_permissions(&host);
                        state.sync_chrome(&chrome_webview, &window);
                        state.reload_if_internal_page("oxide://settings");
                    }
                    IpcCommand::ClearSiteData { host } => {
                        let target_host = host
                            .filter(|h| !h.trim().is_empty())
                            .unwrap_or_else(|| {
                                state
                                    .tabs
                                    .iter()
                                    .find(|t| t.id == state.active_id)
                                    .map(|t| extract_host(&to_display_url(&t.url)))
                                    .unwrap_or_default()
                            });
                        if !target_host.is_empty() {
                            state
                                .store
                                .lock()
                                .unwrap()
                                .clear_site_permissions(&target_host);
                        }
                        if let Some(tab) = state.tabs.iter().find(|t| t.id == state.active_id) {
                            if let Some(wv) = &tab.webview {
                                let _ = wv.clear_all_browsing_data();
                            }
                        }
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::DeleteHistoryItem { url, visited_at } => {
                        state
                            .store
                            .lock()
                            .unwrap()
                            .remove_history_entry(&url, visited_at);
                    }
                    IpcCommand::ClearHistory => {
                        state.store.lock().unwrap().clear_history();
                    }
                    IpcCommand::OpenDownloadFolder { path } => {
                        let _ = Command::new("explorer")
                            .arg(format!("/select,{path}"))
                            .spawn();
                    }
                    IpcCommand::ClearDownloads => {
                        state.store.lock().unwrap().clear_downloads();
                        state.reload_if_internal_page("oxide://downloads");
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::ClearBrowsingData {
                        history,
                        downloads,
                        cookies,
                        cache,
                    } => {
                        let clear_wv = state
                            .store
                            .lock()
                            .unwrap()
                            .clear_browsing_data(history, downloads, cookies)
                            || cache;
                        if clear_wv {
                            let _ = chrome_webview.clear_all_browsing_data();
                        }
                        state.sync_chrome(&chrome_webview, &window);
                    }
                    IpcCommand::UpdateSettings {
                        search_engine,
                        theme,
                        homepage,
                        auto_hibernate_minutes,
                        adblock_enabled,
                        restore_session,
                        show_bookmarks_bar,
                        custom_filters,
                        clear_data_on_exit,
                        user_agent,
                    } => {
                        state.adblock_enabled.store(adblock_enabled, Ordering::Relaxed);
                        let updated_ua = user_agent.clone();
                        {
                            let mut st = state.store.lock().unwrap();
                            st.settings.search_engine = search_engine;
                            if let Some(t) = theme {
                                if !t.trim().is_empty() {
                                    st.settings.theme = t;
                                }
                            }
                            if let Some(hp) = homepage {
                                if !hp.trim().is_empty() {
                                    st.settings.homepage = hp;
                                }
                            }
                            if let Some(clear_exit) = clear_data_on_exit {
                                st.settings.clear_data_on_exit = clear_exit;
                            }
                            if let Some(ua) = user_agent {
                                st.settings.user_agent = ua.trim().to_string();
                            }
                            st.settings.auto_hibernate_minutes = auto_hibernate_minutes;
                            st.settings.adblock_enabled = adblock_enabled;
                            st.settings.restore_session = restore_session;
                            st.settings.show_bookmarks_bar = show_bookmarks_bar;
                            if let Some(cf) = custom_filters {
                                st.set_custom_filters(&cf);
                                if let Ok(mut flt) = state.custom_filters.write() {
                                    *flt = FilterSet::parse(&st.settings.custom_filters);
                                }
                            } else {
                                st.save_settings();
                            }
                        }
                        #[cfg(target_os = "windows")]
                        if let Some(ua) = updated_ua {
                            for tab in &state.tabs {
                                if let Some(wv) = &tab.webview {
                                    apply_user_agent(wv, &ua);
                                }
                            }
                        }
                        state.resize_layout(&chrome_webview, &window);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                },
                UserEvent::TabTitleChanged { tab_id, title } => {
                    if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == tab_id) {
                        if !title.trim().is_empty() {
                            tab.title = title.clone();
                            if !state.incognito {
                                let url = to_display_url(&tab.url);
                                state
                                    .store
                                    .lock()
                                    .unwrap()
                                    .update_history_title(&url, &title);
                            }
                            state.sync_tab_counts();
                            state.persist_session();
                            state.sync_chrome(&chrome_webview, &window);
                        }
                    }
                }
                UserEvent::TabUrlChanged { tab_id, url } => {
                    let clean = to_display_url(&url);
                    let host = extract_host(&clean);
                    let saved_zoom = state.store.lock().unwrap().site_zoom(&host);
                    if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.url = clean.clone();
                        if let Some(z) = saved_zoom {
                            if (tab.zoom - z).abs() > 0.01 {
                                tab.zoom = z;
                                if let Some(wv) = &tab.webview {
                                    let _ = wv.zoom(z);
                                }
                            }
                        }
                        if !state.incognito {
                            let title = tab.title.clone();
                            state.store.lock().unwrap().record_history(&clean, &title);
                        }
                        state.sync_tab_counts();
                        state.persist_session();
                        state.sync_chrome(&chrome_webview, &window);
                    }
                }
                UserEvent::TabLoadingChanged { tab_id, loading } => {
                    let adblock_on = state.adblock_enabled.load(Ordering::Relaxed);
                    let vpn_on = state.vpn.is_enabled();
                    let force_dark = state.store.lock().unwrap().settings.gx_force_dark_pages;
                    if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == tab_id) {
                        tab.is_loading = loading;
                        if !loading {
                            let disp = to_display_url(&tab.url);
                            if !disp.starts_with("oxide://") {
                                if let Some(wv) = &tab.webview {
                                    if adblock_on {
                                        let host = extract_host(&disp);
                                        let whitelisted = state
                                            .adblock_whitelist
                                            .read()
                                            .map(|wl| wl.contains(&host))
                                            .unwrap_or(false);
                                        if !whitelisted {
                                            let _ = wv.evaluate_script(
                                                adblock::cosmetic_adblock_script(true),
                                            );
                                        }
                                    }
                                    if vpn_on {
                                        let _ = wv.evaluate_script(vpn::webrtc_guard_script(true));
                                    }
                                    if force_dark {
                                        let _ = wv.evaluate_script(
                                            "(function(){if(!document.getElementById('oxide-dark-style')&&window.__oxideToggleDark)window.__oxideToggleDark();})();",
                                        );
                                    }
                                }
                            }
                        }
                        state.sync_chrome(&chrome_webview, &window);
                    }
                }
                UserEvent::TabAudioChanged { tab_id, playing } => {
                    if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == tab_id) {
                        if tab.playing_audio != playing {
                            tab.playing_audio = playing;
                            state.sync_chrome(&chrome_webview, &window);
                        }
                    }
                }
                UserEvent::OpenUrlInNewTab { url } => {
                    state.create_tab(&window, &proxy, Some(url), true);
                    state.sync_chrome(&chrome_webview, &window);
                }
                UserEvent::BlockedHit => {
                    state.sync_chrome(&chrome_webview, &window);
                }
                UserEvent::DownloadUpdated => {
                    state.reload_if_internal_page("oxide://downloads");
                    state.sync_chrome(&chrome_webview, &window);
                }
                UserEvent::ContentFocused => {
                    if popup_visible {
                        popup_visible = false;
                        popup_rect_state = None;
                        let _ = popup_webview.set_visible(false);
                        let _ = chrome_webview.evaluate_script(
                            "if(window.__oxCloseOverlay)window.__oxCloseOverlay();",
                        );
                    }
                }
                UserEvent::VpnUpdated => {
                    state.reload_if_internal_page("oxide://core");
                    state.reload_if_internal_page("oxide://gx-control");
                    state.sync_chrome(&chrome_webview, &window);
                }
                UserEvent::TabFullscreenChanged { tab_id, fullscreen } => {
                    if fullscreen {
                        if tab_id == state.active_id {
                            if !state.html_fullscreen {
                                state.fullscreen_before_html = window.fullscreen().is_some();
                            }
                            state.html_fullscreen = true;
                            if popup_visible {
                                popup_visible = false;
                                popup_rect_state = None;
                                let _ = popup_webview.set_visible(false);
                                let _ = chrome_webview.evaluate_script(
                                    "if(window.__oxCloseOverlay)window.__oxCloseOverlay();",
                                );
                            }
                            window.set_fullscreen(Some(Fullscreen::Borderless(None)));
                            state.resize_layout(&chrome_webview, &window);
                        }
                    } else if state.html_fullscreen {
                        state.html_fullscreen = false;
                        if !state.fullscreen_before_html {
                            window.set_fullscreen(None);
                        }
                        state.resize_layout(&chrome_webview, &window);
                        state.sync_chrome(&chrome_webview, &window);
                    }
                }
            },
            _ => {}
        }
    });
}
