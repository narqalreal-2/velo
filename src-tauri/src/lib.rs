mod adblock;
mod storage;

use adblock::{AdBlocker, AdblockStats};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use storage::{Bookmark, HistoryEntry, Settings, Storage};
use tauri::{
    webview::{NewWindowResponse, PageLoadEvent, WebviewBuilder},
    window::Color,
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Rect, State, Webview, WebviewUrl,
    WindowBuilder, WindowEvent,
};
use url::Url;

const CHROME_HEIGHT: f64 = 78.0;
const INITIAL_WIDTH: f64 = 1280.0;
const INITIAL_HEIGHT: f64 = 820.0;
/// Subtle outer inset when unmaximized so Windows native frameless WM_NCHITTEST
/// resize borders work cleanly around child WebView2 HWNDs.
const RESIZE_INSET: f64 = 4.0;
const BG_DARK: Color = Color(13, 14, 17, 255);

#[derive(Clone, Copy)]
struct WindowMetrics {
    logical_w: f64,
    logical_h: f64,
    scale_factor: f64,
    maximized: bool,
}

struct BrowserState {
    metrics: Mutex<WindowMetrics>,
    active_tab: Mutex<Option<String>>,
    side_panel_width: Mutex<f64>,
    overlay_visible: Mutex<bool>,
    tab_urls: Mutex<HashMap<String, String>>,
    adblock: Arc<AdBlocker>,
    storage: Arc<Storage>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TabLoadPayload {
    tab_id: String,
    event: String,
    url: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TabTitlePayload {
    tab_id: String,
    title: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TabNavStatePayload {
    tab_id: String,
    url: String,
    can_go_back: bool,
    can_go_forward: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct NewWindowPayload {
    url: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AdblockHitPayload {
    tab_id: String,
    host: String,
    tab_blocked: u64,
    total_blocked: u64,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ShortcutPayload {
    action: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BookmarkToggleResult {
    bookmarked: bool,
    bookmarks: Vec<Bookmark>,
}

fn tab_label(tab_id: &str) -> String {
    format!("tab-{tab_id}")
}

fn emit_to_chrome<S: Serialize + Clone>(app: &AppHandle, event: &str, payload: S) {
    let _ = app.emit_to("chrome", event, payload);
}

fn compute_layout_rects(
    metrics: WindowMetrics,
    has_active_web_tab: bool,
    side_panel_w: f64,
    overlay_visible: bool,
) -> (Rect, Rect) {
    let inset = if metrics.maximized { 0.0 } else { RESIZE_INSET };
    let usable_w = (metrics.logical_w - inset * 2.0).max(0.0);
    let usable_h = (metrics.logical_h - inset * 2.0).max(0.0);

    let show_web_tab = has_active_web_tab && !overlay_visible;

    // Crucial: When a real web page tab is visible and the side panel is closed,
    // size `chrome` strictly to the top 78px so it NEVER overlaps or covers the content WebView2.
    let chrome_h = if show_web_tab && side_panel_w <= 0.0 {
        CHROME_HEIGHT.min(usable_h)
    } else {
        usable_h
    };

    let chrome_rect = Rect {
        position: LogicalPosition::new(inset, inset).into(),
        size: LogicalSize::new(usable_w, chrome_h).into(),
    };

    let content_w = (usable_w - side_panel_w).max(0.0);
    let content_h = (usable_h - CHROME_HEIGHT).max(0.0);
    let content_rect = Rect {
        position: LogicalPosition::new(inset, inset + CHROME_HEIGHT).into(),
        size: LogicalSize::new(content_w, content_h).into(),
    };

    (chrome_rect, content_rect)
}

/// Applies non-overlapping bounds to `chrome` and the active tab WebView2.
/// Safe to call from async commands or spawned tasks (never calls blocking window_getter!).
fn apply_layout(app: &AppHandle, state: &BrowserState) {
    let metrics = *state.metrics.lock().unwrap();
    let side_w = *state.side_panel_width.lock().unwrap();
    let overlay = *state.overlay_visible.lock().unwrap();
    let active_id = state.active_tab.lock().unwrap().clone();

    let active_wv = active_id
        .as_deref()
        .and_then(|id| app.get_webview(&tab_label(id)));
    let has_active_web_tab = active_wv.is_some();

    let (chrome_rect, content_rect) =
        compute_layout_rects(metrics, has_active_web_tab, side_w, overlay);

    if let Some(chrome) = app.get_webview("chrome") {
        let _ = chrome.set_bounds(chrome_rect);
    }

    if let Some(wv) = active_wv {
        if overlay {
            let _ = wv.hide();
        } else {
            let _ = wv.set_bounds(content_rect);
            let _ = wv.show();
        }
    }
}

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn GetKeyState(n_virt_key: i32) -> i16;
}

#[cfg(windows)]
fn is_key_down(vk: i32) -> bool {
    unsafe { (GetKeyState(vk) as u16 & 0x8000) != 0 }
}

/// Attaches native WebView2 AcceleratorKeyPressed shortcut interception to any WebView2
/// (both `chrome` and every `tab-*`), so Ctrl+T / Ctrl+W / Ctrl+L / Ctrl+R / F5 etc.
/// work instantaneously even when keyboard focus is inside a webpage.
#[cfg(windows)]
fn attach_accelerator_hook(
    controller: &webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Controller,
    app: AppHandle,
    source_label: String,
) {
    use webview2_com::AcceleratorKeyPressedEventHandler;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_KEY_EVENT_KIND, COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN,
        COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN,
    };

    const VK_CONTROL: i32 = 0x11;
    const VK_MENU: i32 = 0x12; // Alt
    const VK_SHIFT: i32 = 0x10;

    const VK_TAB: u32 = 0x09;
    const VK_LEFT: u32 = 0x25;
    const VK_RIGHT: u32 = 0x27;
    const VK_B: u32 = 0x42;
    const VK_D: u32 = 0x44;
    const VK_H: u32 = 0x48;
    const VK_L: u32 = 0x4C;
    const VK_R: u32 = 0x52;
    const VK_T: u32 = 0x54;
    const VK_W: u32 = 0x57;
    const VK_F5: u32 = 0x74;

    let mut token: i64 = 0;
    let handler = AcceleratorKeyPressedEventHandler::create(Box::new(move |_sender, args| {
        let Some(args) = args else {
            return Ok(());
        };
        unsafe {
            let mut kind = COREWEBVIEW2_KEY_EVENT_KIND(0);
            if args.KeyEventKind(&mut kind).is_err() {
                return Ok(());
            }
            if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                && kind != COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN
            {
                return Ok(());
            }

            let mut vk: u32 = 0;
            if args.VirtualKey(&mut vk).is_err() {
                return Ok(());
            }

            let ctrl = is_key_down(VK_CONTROL);
            let alt = is_key_down(VK_MENU);
            let shift = is_key_down(VK_SHIFT);

            let action: Option<(&'static str, bool)> = if ctrl && !alt {
                match vk {
                    VK_T => Some(("new-tab", true)),
                    VK_W => Some(("close-tab", false)),
                    VK_L => Some(("focus-omnibox", true)),
                    VK_R => Some(("reload", false)),
                    VK_D => Some(("toggle-bookmark", false)),
                    VK_B => Some(("toggle-bookmarks", false)),
                    VK_H => Some(("toggle-history", false)),
                    VK_TAB => Some((if shift { "prev-tab" } else { "next-tab" }, false)),
                    _ => None,
                }
            } else if alt && !ctrl {
                match vk {
                    VK_D => Some(("focus-omnibox", true)),
                    VK_LEFT => Some(("go-back", false)),
                    VK_RIGHT => Some(("go-forward", false)),
                    _ => None,
                }
            } else if !ctrl && !alt && vk == VK_F5 {
                Some(("reload", false))
            } else {
                None
            };

            if let Some((act, needs_chrome_focus)) = action {
                let _ = args.SetHandled(true);
                println!("[Velo] Shortcut '{act}' captured from '{source_label}'");
                let app_clone = app.clone();
                tauri::async_runtime::spawn(async move {
                    if needs_chrome_focus {
                        if let Some(chrome) = app_clone.get_webview("chrome") {
                            let _ = chrome.set_focus();
                        }
                    }
                    emit_to_chrome(
                        &app_clone,
                        "shortcut:action",
                        ShortcutPayload {
                            action: act.to_string(),
                        },
                    );
                });
            }
        }
        Ok(())
    }));

    unsafe {
        let _ = controller.add_AcceleratorKeyPressed(&handler, &mut token);
    }
}

#[cfg(windows)]
fn attach_chrome_hooks(wv: &Webview, app: AppHandle) {
    let _ = wv.with_webview(move |platform_wv| unsafe {
        let controller = platform_wv.controller();
        if let Ok(core) = controller.CoreWebView2() {
            if let Ok(settings) = core.Settings() {
                let _ = settings.SetIsStatusBarEnabled(false);
                let _ = settings.SetAreDefaultContextMenusEnabled(false);
            }
        }
        attach_accelerator_hook(&controller, app, "chrome".to_string());
    });
}

#[cfg(not(windows))]
fn attach_chrome_hooks(_wv: &Webview, _app: AppHandle) {}

#[cfg(windows)]
fn attach_tab_webview2_hooks(
    wv: &Webview,
    app: AppHandle,
    tab_id: String,
    adblock: Arc<AdBlocker>,
) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
    };
    use webview2_com::{
        take_pwstr, HistoryChangedEventHandler, WebResourceRequestedEventHandler,
    };
    use windows_core::{w, BOOL, PWSTR};

    let _ = wv.with_webview(move |platform_wv| unsafe {
        let controller = platform_wv.controller();
        let environment = platform_wv.environment();
        let Ok(core) = controller.CoreWebView2() else {
            println!("[Velo][ERR] CoreWebView2 unavailable for tab-{tab_id}");
            return;
        };

        if let Ok(settings) = core.Settings() {
            let _ = settings.SetIsStatusBarEnabled(false);
            let _ = settings.SetAreDefaultContextMenusEnabled(true);
            let _ = settings.SetAreDevToolsEnabled(true);
        }

        // 1) Native keyboard shortcut interceptor (works even when web page has focus)
        attach_accelerator_hook(&controller, app.clone(), tab_label(&tab_id));

        // 2) Lock-free Ad & Tracker network-level filter
        let _ = core.AddWebResourceRequestedFilter(
            w!("*"),
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
        );

        let adblock_clone = adblock.clone();
        let app_for_adblock = app.clone();
        let tab_for_adblock = tab_id.clone();
        let env_clone = environment.clone();
        let mut req_token: i64 = 0;

        let req_handler = WebResourceRequestedEventHandler::create(Box::new(
            move |_sender, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                let Ok(request) = args.Request() else {
                    return Ok(());
                };
                let mut uri_ptr = PWSTR::null();
                if request.Uri(&mut uri_ptr).is_ok() {
                    let uri = take_pwstr(uri_ptr);
                    if let Some(matched_host) = adblock_clone.check_url(&uri) {
                        if let Ok(resp) = env_clone.CreateWebResourceResponse(
                            None,
                            204,
                            w!("Blocked by Velo"),
                            w!("X-Blocked-By: Velo"),
                        ) {
                            let _ = args.SetResponse(&resp);
                            let (tab_blocked, total_blocked) =
                                adblock_clone.record_block(&tab_for_adblock, &matched_host);
                            println!(
                                "[Velo][AdBlock] Blocked '{matched_host}' on tab-{tab_for_adblock} (tab={tab_blocked}, total={total_blocked})"
                            );
                            emit_to_chrome(
                                &app_for_adblock,
                                "adblock:hit",
                                AdblockHitPayload {
                                    tab_id: tab_for_adblock.clone(),
                                    host: matched_host,
                                    tab_blocked,
                                    total_blocked,
                                },
                            );
                        }
                    }
                }
                Ok(())
            },
        ));
        let _ = core.add_WebResourceRequested(&req_handler, &mut req_token);

        // 3) HistoryChanged handler for SPA URL sync & Back/Forward state
        let app_for_hist = app.clone();
        let tab_for_hist = tab_id.clone();
        let mut hist_token: i64 = 0;

        let hist_handler = HistoryChangedEventHandler::create(Box::new(
            move |sender, _args| {
                let Some(webview) = sender else {
                    return Ok(());
                };
                let mut can_back = BOOL(0);
                let mut can_fwd = BOOL(0);
                let _ = webview.CanGoBack(&mut can_back);
                let _ = webview.CanGoForward(&mut can_fwd);

                let mut src_ptr = PWSTR::null();
                let current_url = if webview.Source(&mut src_ptr).is_ok() {
                    take_pwstr(src_ptr)
                } else {
                    String::new()
                };

                emit_to_chrome(
                    &app_for_hist,
                    "tab:nav_state",
                    TabNavStatePayload {
                        tab_id: tab_for_hist.clone(),
                        url: current_url,
                        can_go_back: can_back.as_bool(),
                        can_go_forward: can_fwd.as_bool(),
                    },
                );
                Ok(())
            },
        ));
        let _ = core.add_HistoryChanged(&hist_handler, &mut hist_token);
    });
}

#[cfg(not(windows))]
fn attach_tab_webview2_hooks(
    _wv: &Webview,
    _app: AppHandle,
    _tab_id: String,
    _adblock: Arc<AdBlocker>,
) {
}

fn ensure_tab_webview(
    app: &AppHandle,
    state: &BrowserState,
    tab_id: &str,
    target_url: Url,
) -> Result<Webview, String> {
    let label = tab_label(tab_id);
    if let Some(existing) = app.get_webview(&label) {
        return Ok(existing);
    }

    let window = app
        .get_window("main")
        .ok_or_else(|| "Main window not found".to_string())?;

    let metrics = *state.metrics.lock().unwrap();
    let side_w = *state.side_panel_width.lock().unwrap();
    let overlay = *state.overlay_visible.lock().unwrap();
    let (_, bounds) = compute_layout_rects(metrics, true, side_w, overlay);

    println!(
        "[Velo] Creating child WebView2 '{}' -> {} (logical bounds: {:?})",
        label, target_url, bounds
    );

    let app_for_load = app.clone();
    let tab_for_load = tab_id.to_string();
    let storage_for_load = state.storage.clone();
    let adblock_for_load = state.adblock.clone();

    let app_for_title = app.clone();
    let tab_for_title = tab_id.to_string();
    let storage_for_title = state.storage.clone();

    let app_for_new = app.clone();
    let adblock_for_nav = state.adblock.clone();
    let app_for_nav = app.clone();
    let tab_for_nav = tab_id.to_string();

    let builder = WebviewBuilder::new(&label, WebviewUrl::External(target_url))
        .background_color(BG_DARK)
        .on_navigation(move |nav_url| {
            let scheme = nav_url.scheme();
            if scheme != "http"
                && scheme != "https"
                && scheme != "about"
                && scheme != "data"
                && scheme != "blob"
            {
                println!("[Velo][Nav] Blocked unsupported scheme: {}", nav_url);
                return false;
            }
            if let Some(matched) = adblock_for_nav.check_url(nav_url.as_str()) {
                let (tab_blocked, total_blocked) =
                    adblock_for_nav.record_block(&tab_for_nav, &matched);
                println!("[Velo][Nav] Blocked ad domain '{matched}' ({nav_url})");
                emit_to_chrome(
                    &app_for_nav,
                    "adblock:hit",
                    AdblockHitPayload {
                        tab_id: tab_for_nav.clone(),
                        host: matched,
                        tab_blocked,
                        total_blocked,
                    },
                );
                return false;
            }
            println!("[Velo][Nav] tab-{tab_for_nav} -> {nav_url}");
            true
        })
        .on_page_load(move |_wv, payload| {
            let url_str = payload.url().to_string();
            let event_name = match payload.event() {
                PageLoadEvent::Started => {
                    println!("[Velo][Load] Started tab-{tab_for_load}: {url_str}");
                    adblock_for_load.reset_tab(&tab_for_load);
                    "started"
                }
                PageLoadEvent::Finished => {
                    println!("[Velo][Load] Finished tab-{tab_for_load}: {url_str}");
                    let storage_bg = storage_for_load.clone();
                    let url_bg = url_str.clone();
                    tauri::async_runtime::spawn(async move {
                        storage_bg.record_visit(&url_bg, None);
                    });
                    "finished"
                }
            };

            if let Some(browser_state) = app_for_load.try_state::<BrowserState>() {
                if let Ok(mut urls) = browser_state.tab_urls.try_lock() {
                    urls.insert(tab_for_load.clone(), url_str.clone());
                }
            }

            emit_to_chrome(
                &app_for_load,
                "tab:load",
                TabLoadPayload {
                    tab_id: tab_for_load.clone(),
                    event: event_name.to_string(),
                    url: url_str,
                },
            );
        })
        .on_document_title_changed(move |_wv, title| {
            let current_url = app_for_title
                .try_state::<BrowserState>()
                .and_then(|s| s.tab_urls.try_lock().ok().and_then(|m| m.get(&tab_for_title).cloned()));
            if let Some(url) = current_url {
                let storage_bg = storage_for_title.clone();
                let title_bg = title.clone();
                tauri::async_runtime::spawn(async move {
                    storage_bg.update_history_title(&url, &title_bg);
                });
            }
            emit_to_chrome(
                &app_for_title,
                "tab:title",
                TabTitlePayload {
                    tab_id: tab_for_title.clone(),
                    title,
                },
            );
        })
        .on_new_window(move |url, _features| {
            let url_str = url.to_string();
            println!("[Velo][Popup] Intercepted new window -> opening as tab: {url_str}");
            if url_str.starts_with("http://") || url_str.starts_with("https://") {
                emit_to_chrome(&app_for_new, "tab:new_window", NewWindowPayload { url: url_str });
            }
            NewWindowResponse::Deny
        });

    let wv = window
        .add_child(builder, bounds.position, bounds.size)
        .map_err(|e| {
            println!("[Velo][ERR] Failed to create webview '{label}': {e}");
            format!("Failed to create webview: {e}")
        })?;

    attach_tab_webview2_hooks(&wv, app.clone(), tab_id.to_string(), state.adblock.clone());
    Ok(wv)
}

// =========================================================================
// ASYNC TAURI COMMANDS (run on Tokio worker pool -> NEVER deadlock UI thread)
// =========================================================================

#[tauri::command]
async fn tab_navigate(
    app: AppHandle,
    state: State<'_, BrowserState>,
    tab_id: String,
    url: String,
) -> Result<(), String> {
    println!("[Velo][Cmd] tab_navigate(tab_id={tab_id}, url={url})");
    let parsed = Url::parse(&url).map_err(|e| {
        println!("[Velo][ERR] Invalid URL '{url}': {e}");
        format!("Invalid URL: {e}")
    })?;
    let label = tab_label(&tab_id);

    // Hide previously active tab if switching
    let prev_to_hide = {
        let mut active = state.active_tab.lock().unwrap();
        let prev = active.as_ref().filter(|p| *p != &tab_id).cloned();
        *active = Some(tab_id.clone());
        prev
    };
    if let Some(prev_id) = prev_to_hide {
        if let Some(prev_wv) = app.get_webview(&tab_label(&prev_id)) {
            let _ = prev_wv.hide();
        }
    }

    if let Some(existing) = app.get_webview(&label) {
        existing.navigate(parsed).map_err(|e| {
            println!("[Velo][ERR] Navigate failed on '{label}': {e}");
            format!("Navigate failed: {e}")
        })?;
    } else {
        ensure_tab_webview(&app, &state, &tab_id, parsed)?;
    }

    apply_layout(&app, &state);
    Ok(())
}

#[tauri::command]
async fn tab_activate(
    app: AppHandle,
    state: State<'_, BrowserState>,
    tab_id: Option<String>,
) -> Result<(), String> {
    println!("[Velo][Cmd] tab_activate(tab_id={:?})", tab_id);
    let prev = {
        let mut active = state.active_tab.lock().unwrap();
        let old = active.clone();
        *active = tab_id.clone();
        old
    };

    if let Some(prev_id) = prev {
        if tab_id.as_deref() != Some(prev_id.as_str()) {
            if let Some(prev_wv) = app.get_webview(&tab_label(&prev_id)) {
                let _ = prev_wv.hide();
            }
        }
    }

    apply_layout(&app, &state);
    Ok(())
}

#[tauri::command]
async fn tab_close(
    app: AppHandle,
    state: State<'_, BrowserState>,
    tab_id: String,
) -> Result<(), String> {
    println!("[Velo][Cmd] tab_close(tab_id={tab_id})");
    {
        let mut active = state.active_tab.lock().unwrap();
        if active.as_deref() == Some(tab_id.as_str()) {
            *active = None;
        }
    }
    if let Ok(mut urls) = state.tab_urls.lock() {
        urls.remove(&tab_id);
    }
    state.adblock.remove_tab(&tab_id);

    if let Some(wv) = app.get_webview(&tab_label(&tab_id)) {
        let _ = wv.close();
    }
    apply_layout(&app, &state);
    Ok(())
}

#[tauri::command]
async fn tab_go_back(app: AppHandle, tab_id: String) -> Result<(), String> {
    let Some(wv) = app.get_webview(&tab_label(&tab_id)) else {
        return Ok(());
    };
    #[cfg(windows)]
    {
        let _ = wv.with_webview(|platform_wv| unsafe {
            if let Ok(core) = platform_wv.controller().CoreWebView2() {
                let _ = core.GoBack();
            }
        });
    }
    #[cfg(not(windows))]
    {
        let _ = wv.eval("window.history.back()");
    }
    Ok(())
}

#[tauri::command]
async fn tab_go_forward(app: AppHandle, tab_id: String) -> Result<(), String> {
    let Some(wv) = app.get_webview(&tab_label(&tab_id)) else {
        return Ok(());
    };
    #[cfg(windows)]
    {
        let _ = wv.with_webview(|platform_wv| unsafe {
            if let Ok(core) = platform_wv.controller().CoreWebView2() {
                let _ = core.GoForward();
            }
        });
    }
    #[cfg(not(windows))]
    {
        let _ = wv.eval("window.history.forward()");
    }
    Ok(())
}

#[tauri::command]
async fn tab_reload(app: AppHandle, tab_id: String) -> Result<(), String> {
    let Some(wv) = app.get_webview(&tab_label(&tab_id)) else {
        return Ok(());
    };
    #[cfg(windows)]
    {
        let _ = wv.with_webview(|platform_wv| unsafe {
            if let Ok(core) = platform_wv.controller().CoreWebView2() {
                let _ = core.Reload();
            }
        });
    }
    #[cfg(not(windows))]
    {
        let _ = wv.eval("window.location.reload()");
    }
    Ok(())
}

#[tauri::command]
async fn tab_stop(app: AppHandle, tab_id: String) -> Result<(), String> {
    let Some(wv) = app.get_webview(&tab_label(&tab_id)) else {
        return Ok(());
    };
    #[cfg(windows)]
    {
        let _ = wv.with_webview(|platform_wv| unsafe {
            if let Ok(core) = platform_wv.controller().CoreWebView2() {
                let _ = core.Stop();
            }
        });
    }
    #[cfg(not(windows))]
    {
        let _ = wv.eval("window.stop()");
    }
    Ok(())
}

#[tauri::command]
async fn set_side_panel(
    app: AppHandle,
    state: State<'_, BrowserState>,
    width: f64,
) -> Result<(), String> {
    *state.side_panel_width.lock().unwrap() = width.max(0.0);
    apply_layout(&app, &state);
    Ok(())
}

#[tauri::command]
async fn set_overlay_visible(
    app: AppHandle,
    state: State<'_, BrowserState>,
    visible: bool,
) -> Result<(), String> {
    *state.overlay_visible.lock().unwrap() = visible;
    apply_layout(&app, &state);
    Ok(())
}

#[tauri::command]
async fn get_bookmarks(state: State<'_, BrowserState>) -> Result<Vec<Bookmark>, String> {
    Ok(state.storage.get_bookmarks())
}

#[tauri::command]
async fn toggle_bookmark(
    state: State<'_, BrowserState>,
    title: String,
    url: String,
) -> Result<BookmarkToggleResult, String> {
    let (bookmarked, bookmarks) = state.storage.toggle_bookmark(title, url);
    Ok(BookmarkToggleResult {
        bookmarked,
        bookmarks,
    })
}

#[tauri::command]
async fn remove_bookmark(
    state: State<'_, BrowserState>,
    url: String,
) -> Result<Vec<Bookmark>, String> {
    Ok(state.storage.remove_bookmark(&url))
}

#[tauri::command]
async fn get_history(state: State<'_, BrowserState>) -> Result<Vec<HistoryEntry>, String> {
    Ok(state.storage.get_history())
}

#[tauri::command]
async fn delete_history_item(
    state: State<'_, BrowserState>,
    url: String,
) -> Result<Vec<HistoryEntry>, String> {
    Ok(state.storage.delete_history_item(&url))
}

#[tauri::command]
async fn clear_history(state: State<'_, BrowserState>) -> Result<(), String> {
    state.storage.clear_history();
    Ok(())
}

#[tauri::command]
async fn get_settings(state: State<'_, BrowserState>) -> Result<Settings, String> {
    Ok(state.storage.get_settings())
}

#[tauri::command]
async fn update_settings(
    state: State<'_, BrowserState>,
    settings: Settings,
) -> Result<Settings, String> {
    state.adblock.set_enabled(settings.adblock_enabled);
    state.storage.save_settings(settings.clone());
    Ok(settings)
}

#[tauri::command]
async fn get_adblock_stats(
    state: State<'_, BrowserState>,
    tab_id: Option<String>,
) -> Result<AdblockStats, String> {
    Ok(state.adblock.stats(tab_id.as_deref()))
}

#[tauri::command]
async fn set_adblock_enabled(
    state: State<'_, BrowserState>,
    enabled: bool,
) -> Result<AdblockStats, String> {
    state.adblock.set_enabled(enabled);
    let mut settings = state.storage.get_settings();
    settings.adblock_enabled = enabled;
    state.storage.save_settings(settings);
    let active = state.active_tab.lock().unwrap().clone();
    Ok(state.adblock.stats(active.as_deref()))
}

#[tauri::command]
async fn add_custom_block_domain(
    state: State<'_, BrowserState>,
    domain: String,
) -> Result<AdblockStats, String> {
    let added = state
        .adblock
        .add_custom_domain(&domain)
        .ok_or_else(|| "Geçerli bir alan adı girin (ör. ads.example.com)".to_string())?;
    let mut settings = state.storage.get_settings();
    if !settings.custom_blocked_domains.contains(&added) {
        settings.custom_blocked_domains.push(added);
        settings.custom_blocked_domains.sort();
        state.storage.save_settings(settings);
    }
    let active = state.active_tab.lock().unwrap().clone();
    Ok(state.adblock.stats(active.as_deref()))
}

#[tauri::command]
async fn remove_custom_block_domain(
    state: State<'_, BrowserState>,
    domain: String,
) -> Result<AdblockStats, String> {
    state.adblock.remove_custom_domain(&domain);
    let mut settings = state.storage.get_settings();
    settings.custom_blocked_domains = state.adblock.custom_domains_vec();
    state.storage.save_settings(settings);
    let active = state.active_tab.lock().unwrap().clone();
    Ok(state.adblock.stats(active.as_deref()))
}

#[tauri::command]
async fn window_minimize(app: AppHandle) {
    println!("[Velo][Win] Minimize");
    if let Some(w) = app.get_window("main") {
        let _ = w.minimize();
    }
}

#[tauri::command]
async fn window_toggle_maximize(app: AppHandle, state: State<'_, BrowserState>) -> Result<bool, String> {
    if let Some(w) = app.get_window("main") {
        let is_max = w.is_maximized().unwrap_or(false);
        println!("[Velo][Win] Toggle maximize (was_maximized={is_max})");
        if is_max {
            let _ = w.unmaximize();
            state.metrics.lock().unwrap().maximized = false;
            return Ok(false);
        } else {
            let _ = w.maximize();
            state.metrics.lock().unwrap().maximized = true;
            return Ok(true);
        }
    }
    Ok(false)
}

#[tauri::command]
async fn window_close(app: AppHandle) {
    println!("[Velo][Win] Close");
    if let Some(w) = app.get_window("main") {
        let _ = w.close();
    }
}

#[tauri::command]
async fn window_start_drag(app: AppHandle) {
    if let Some(w) = app.get_window("main") {
        let _ = w.start_dragging();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            println!("[Velo] Starting Velo Browser...");
            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("velo-browser"));
            let storage = Arc::new(Storage::new(data_dir));
            let settings = storage.get_settings();
            let adblock = Arc::new(AdBlocker::new(
                settings.adblock_enabled,
                settings.custom_blocked_domains.clone(),
            ));

            let main_window = WindowBuilder::new(app, "main")
                .title("Velo")
                .inner_size(INITIAL_WIDTH, INITIAL_HEIGHT)
                .min_inner_size(640.0, 420.0)
                .decorations(false)
                .resizable(true)
                .background_color(BG_DARK)
                .center()
                .build()?;

            let scale = main_window.scale_factor().unwrap_or(1.0);
            let phys = main_window.inner_size().unwrap_or_default();
            let logical_w = if phys.width > 0 {
                phys.width as f64 / scale
            } else {
                INITIAL_WIDTH
            };
            let logical_h = if phys.height > 0 {
                phys.height as f64 / scale
            } else {
                INITIAL_HEIGHT
            };

            let initial_metrics = WindowMetrics {
                logical_w,
                logical_h,
                scale_factor: scale,
                maximized: false,
            };

            app.manage(BrowserState {
                metrics: Mutex::new(initial_metrics),
                active_tab: Mutex::new(None),
                side_panel_width: Mutex::new(0.0),
                overlay_visible: Mutex::new(false),
                tab_urls: Mutex::new(HashMap::new()),
                adblock,
                storage,
            });

            let (chrome_rect, _) = compute_layout_rects(initial_metrics, false, 0.0, false);
            let chrome_builder =
                WebviewBuilder::new("chrome", WebviewUrl::App("index.html".into()))
                    .background_color(BG_DARK);

            let chrome =
                main_window.add_child(chrome_builder, chrome_rect.position, chrome_rect.size)?;
            attach_chrome_hooks(&chrome, app.handle().clone());

            println!(
                "[Velo] Main window & chrome ready ({}x{}, scale={})",
                logical_w, logical_h, scale
            );

            // Handle WindowEvent::Resized / ScaleFactorChanged WITHOUT calling blocking window_getter!
            let app_handle = app.handle().clone();
            main_window.on_window_event(move |event| match event {
                WindowEvent::Resized(phys_size) => {
                    if phys_size.width == 0 || phys_size.height == 0 {
                        return;
                    }
                    let app_clone = app_handle.clone();
                    let w_phys = phys_size.width as f64;
                    let h_phys = phys_size.height as f64;
                    tauri::async_runtime::spawn(async move {
                        let is_max = app_clone
                            .get_window("main")
                            .and_then(|w| w.is_maximized().ok())
                            .unwrap_or(false);
                        if let Some(state) = app_clone.try_state::<BrowserState>() {
                            {
                                let mut m = state.metrics.lock().unwrap();
                                m.logical_w = w_phys / m.scale_factor;
                                m.logical_h = h_phys / m.scale_factor;
                                m.maximized = is_max;
                            }
                            apply_layout(&app_clone, &state);
                        }
                    });
                }
                WindowEvent::ScaleFactorChanged {
                    scale_factor,
                    new_inner_size,
                    ..
                } => {
                    let app_clone = app_handle.clone();
                    let sf = *scale_factor;
                    let w_phys = new_inner_size.width as f64;
                    let h_phys = new_inner_size.height as f64;
                    tauri::async_runtime::spawn(async move {
                        if let Some(state) = app_clone.try_state::<BrowserState>() {
                            {
                                let mut m = state.metrics.lock().unwrap();
                                m.scale_factor = sf;
                                m.logical_w = w_phys / sf;
                                m.logical_h = h_phys / sf;
                            }
                            apply_layout(&app_clone, &state);
                        }
                    });
                }
                _ => {}
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            tab_navigate,
            tab_activate,
            tab_close,
            tab_go_back,
            tab_go_forward,
            tab_reload,
            tab_stop,
            set_side_panel,
            set_overlay_visible,
            get_bookmarks,
            toggle_bookmark,
            remove_bookmark,
            get_history,
            delete_history_item,
            clear_history,
            get_settings,
            update_settings,
            get_adblock_stats,
            set_adblock_enabled,
            add_custom_block_domain,
            remove_custom_block_domain,
            window_minimize,
            window_toggle_maximize,
            window_close,
            window_start_drag,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Velo");
}
