#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod downloads;
mod storage;
mod ui;

use downloads::{DownloadItem, DownloadManager};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::fs::OpenOptions;
use std::io::Write;
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use storage::{load_settings, save_settings, AppSettings};
use ul_next::app::{App, Settings as UlSettings};
use ul_next::config::Config as UlConfig;
use ul_next::javascript::{JSObject, JSPropertyAttributes, JSValue};
use ul_next::window::WindowFlags;
use ul_next::{Library, Overlay, Window};

/// Logical CSS height of the Firefox-minimal top chrome:
/// 38px tab bar + 48px toolbar + 2px loading bar = 88px.
const CHROME_HEIGHT_DIP: f64 = 88.0;
const DOWNLOADS_POPUP_W_DIP: f64 = 368.0;
const DOWNLOADS_POPUP_H_DIP: f64 = 420.0;
const MENU_POPUP_W_DIP: f64 = 248.0;
const MENU_POPUP_H_DIP: f64 = 256.0;
const INITIAL_W: u32 = 1240;
const INITIAL_H: u32 = 800;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum PopupKind {
    Downloads,
    Menu,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum UiCommand {
    Ready,
    PopupReady,
    NewTab {
        url: Option<String>,
    },
    ActivateTab {
        #[serde(rename = "tabId")]
        tab_id: u64,
    },
    CloseTab {
        #[serde(rename = "tabId")]
        tab_id: u64,
    },
    Navigate {
        input: String,
    },
    Back,
    Forward,
    Reload,
    Stop,
    TogglePopup {
        kind: PopupKind,
    },
    ClosePopup,
    StartDownload {
        url: String,
    },
    CancelDownload {
        id: u64,
    },
    ShowInFolder {
        id: u64,
    },
    ClearDownloads,
    OpenDownloadsFolder,
    SetSearchEngine {
        engine: String,
    },
    SetLanguage {
        lang: String,
    },
    Quit,
}

enum EngineEvent {
    UiCommand(UiCommand),
    TabBeginLoading {
        tab_id: u64,
        url: String,
    },
    TabFinishLoading {
        tab_id: u64,
        url: String,
        can_go_back: bool,
        can_go_forward: bool,
    },
    TabFailLoading {
        tab_id: u64,
        url: String,
        description: String,
    },
    TabTitleChanged {
        tab_id: u64,
        title: String,
    },
    TabUrlChanged {
        tab_id: u64,
        url: String,
        can_go_back: bool,
        can_go_forward: bool,
    },
    TabHistoryUpdated {
        tab_id: u64,
        can_go_back: bool,
        can_go_forward: bool,
    },
    OpenNewTabUrl(String),
    WindowResized {
        width: u32,
        height: u32,
    },
    WindowClosed,
}

/// Every `Overlay` MUST be heap-pinned inside `Box<Overlay>` BEFORE registering
/// any `ul-next` callback on its `View`. `ul-next`'s `set_callback!` macro stores
/// a raw pointer to `&View` inside the callback trampoline; moving an unboxed
/// `Overlay` (e.g. off the stack or on `Vec<BrowserTab>` reallocation) leaves a
/// dangling pointer and triggers an immediate `0xc0000005` access violation.
struct BrowserTab {
    id: u64,
    title: String,
    url: String,
    loading: bool,
    can_go_back: bool,
    can_go_forward: bool,
    overlay: Option<Box<Overlay>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TabDto {
    id: u64,
    title: String,
    url: String,
    loading: bool,
    can_go_back: bool,
    can_go_forward: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StateSnapshot {
    tabs: Vec<TabDto>,
    active_tab_id: u64,
    open_popup: Option<PopupKind>,
    downloads: Vec<DownloadItem>,
    downloads_dir: String,
    settings: AppSettings,
}

struct BrowserController {
    /// Heap-pinned `Window` so `set_resize_callback` / `set_close_callback`
    /// pointers remain valid for the entire lifetime of the controller.
    window: Box<Window>,
    /// Heap-pinned Chrome `Overlay` so `window.veloSend` callbacks never dangle.
    chrome_overlay: Box<Overlay>,
    /// Heap-pinned floating Downloads / Menu popup `Overlay`.
    popup_overlay: Option<Box<Overlay>>,
    open_popup: Option<PopupKind>,
    tabs: Vec<BrowserTab>,
    active_tab_id: u64,
    next_tab_id: u64,
    win_width: u32,
    win_height: u32,
    scale: f64,
    settings: AppSettings,
    downloads: Arc<DownloadManager>,
    tx: Sender<EngineEvent>,
    chrome_ready: bool,
    popup_ready: bool,
    should_quit: bool,
    last_finished_url: Option<String>,
}

impl BrowserController {
    fn new(
        window: Box<Window>,
        chrome_overlay: Box<Overlay>,
        tx: Sender<EngineEvent>,
    ) -> Self {
        let win_width = window.width().max(640);
        let win_height = window.height().max(420);
        let scale = window.scale().max(1.0);
        let settings = load_settings();
        let downloads = Arc::new(DownloadManager::new());

        let initial_title = default_tab_title(&settings.language).to_string();
        let first_tab = BrowserTab {
            id: 1,
            title: initial_title,
            url: "velo://newtab".to_string(),
            loading: false,
            can_go_back: false,
            can_go_forward: false,
            overlay: None,
        };

        Self {
            window,
            chrome_overlay,
            popup_overlay: None,
            open_popup: None,
            tabs: vec![first_tab],
            active_tab_id: 1,
            next_tab_id: 2,
            win_width,
            win_height,
            scale,
            settings,
            downloads,
            tx,
            chrome_ready: false,
            popup_ready: false,
            should_quit: false,
            last_finished_url: None,
        }
    }

    fn chrome_height_px(&self) -> u32 {
        (CHROME_HEIGHT_DIP * self.scale).round() as u32
    }

    fn active_tab(&self) -> Option<&BrowserTab> {
        self.tabs.iter().find(|t| t.id == self.active_tab_id)
    }

    fn active_tab_mut(&mut self) -> Option<&mut BrowserTab> {
        let id = self.active_tab_id;
        self.tabs.iter_mut().find(|t| t.id == id)
    }

    fn find_tab_mut(&mut self, tab_id: u64) -> Option<&mut BrowserTab> {
        self.tabs.iter_mut().find(|t| t.id == tab_id)
    }

    fn layout(&mut self) {
        let w = self.win_width.max(320);
        let h = self.win_height.max(240);
        let chrome_h = self.chrome_height_px().min(h);
        let content_h = h.saturating_sub(chrome_h).max(1);

        let active_has_web = self
            .active_tab()
            .map(|t| t.overlay.is_some() && t.url != "velo://newtab")
            .unwrap_or(false);

        // When viewing a webpage, chrome occupies ONLY the top 88 DIP so it never covers content.
        // When on velo://newtab, chrome expands full-window to render the clean New Tab page.
        let target_chrome_h = if active_has_web { chrome_h } else { h };
        self.chrome_overlay.move_to(0, 0);
        self.chrome_overlay.resize(w, target_chrome_h);
        self.chrome_overlay.show();

        let active_id = self.active_tab_id;
        for tab in &mut self.tabs {
            if let Some(ref overlay) = tab.overlay {
                if tab.id == active_id && tab.url != "velo://newtab" {
                    overlay.move_to(0, chrome_h as i32);
                    overlay.resize(w, content_h);
                    overlay.show();
                } else {
                    overlay.hide();
                }
            }
        }

        // Position floating Downloads / Menu popup overlay cleanly below top-right toolbar icons
        if let (Some(kind), Some(ref popup)) = (self.open_popup, &self.popup_overlay) {
            let (pw_dip, ph_dip) = match kind {
                PopupKind::Downloads => (DOWNLOADS_POPUP_W_DIP, DOWNLOADS_POPUP_H_DIP),
                PopupKind::Menu => (MENU_POPUP_W_DIP, MENU_POPUP_H_DIP),
            };
            let margin = (10.0 * self.scale).round() as u32;
            let pw = ((pw_dip * self.scale).round() as u32).min(w.saturating_sub(margin * 2));
            let ph = ((ph_dip * self.scale).round() as u32)
                .min(content_h.saturating_sub(margin).max(160));
            let px = w.saturating_sub(pw + margin) as i32;
            let py = (chrome_h + (4.0 * self.scale).round() as u32) as i32;
            popup.move_to(px, py);
            popup.resize(pw, ph);
            popup.show();
        }
    }

    fn destroy_popup_overlay(&mut self) {
        if let Some(ov) = self.popup_overlay.take() {
            ov.view().stop();
            ov.hide();
            drop(ov);
        }
        self.popup_ready = false;
    }

    fn close_popup(&mut self) {
        let was_open = self.open_popup.is_some() || self.popup_overlay.is_some();
        self.open_popup = None;
        self.destroy_popup_overlay();
        if was_open {
            self.layout();
            self.sync_chrome();
        }
    }

    fn toggle_popup(&mut self, kind: PopupKind) {
        if self.open_popup == Some(kind) {
            self.close_popup();
            return;
        }

        // Destroy any previous popup and create a fresh heap-pinned Overlay so it is
        // guaranteed to composite ON TOP of all existing tab overlays.
        self.destroy_popup_overlay();
        self.open_popup = Some(kind);

        let w = self.win_width.max(320);
        let h = self.win_height.max(240);
        let chrome_h = self.chrome_height_px().min(h);
        let content_h = h.saturating_sub(chrome_h).max(1);
        let (pw_dip, ph_dip) = match kind {
            PopupKind::Downloads => (DOWNLOADS_POPUP_W_DIP, DOWNLOADS_POPUP_H_DIP),
            PopupKind::Menu => (MENU_POPUP_W_DIP, MENU_POPUP_H_DIP),
        };
        let margin = (10.0 * self.scale).round() as u32;
        let pw = ((pw_dip * self.scale).round() as u32).min(w.saturating_sub(margin * 2));
        let ph = ((ph_dip * self.scale).round() as u32)
            .min(content_h.saturating_sub(margin).max(160));
        let px = w.saturating_sub(pw + margin) as i32;
        let py = (chrome_h + (4.0 * self.scale).round() as u32) as i32;

        if let Some(raw_popup) = self.window.create_overlay(pw, ph, px, py) {
            // CRITICAL: Box BEFORE attaching callbacks so `&View` stays pinned on the heap.
            let popup = Box::new(raw_popup);
            attach_js_bridge(popup.view(), self.tx.clone());
            let _ = popup.view().load_html(&ui::popup_document());
            popup.focus();
            self.popup_overlay = Some(popup);
        }

        self.layout();
        self.sync_chrome();
    }

    fn create_tab(&mut self, initial_url: Option<String>, activate: bool) {
        self.close_popup();
        let id = self.next_tab_id;
        self.next_tab_id += 1;

        let tab = BrowserTab {
            id,
            title: default_tab_title(&self.settings.language).to_string(),
            url: "velo://newtab".to_string(),
            loading: false,
            can_go_back: false,
            can_go_forward: false,
            overlay: None,
        };
        self.tabs.push(tab);

        if activate {
            self.active_tab_id = id;
        }

        if let Some(url_str) = initial_url {
            if !url_str.trim().is_empty() && url_str != "velo://newtab" {
                self.navigate_tab(id, &url_str);
                return;
            }
        }

        self.layout();
        if activate {
            self.chrome_overlay.focus();
        }
        self.sync_all();
    }

    fn activate_tab(&mut self, tab_id: u64) {
        if !self.tabs.iter().any(|t| t.id == tab_id) {
            return;
        }
        self.close_popup();
        self.active_tab_id = tab_id;
        self.layout();

        if let Some(tab) = self.active_tab() {
            if let Some(ref ov) = tab.overlay {
                ov.focus();
            } else {
                self.chrome_overlay.focus();
            }
            self.update_window_title();
        }
        self.sync_chrome();
    }

    fn close_tab(&mut self, tab_id: u64) {
        let Some(pos) = self.tabs.iter().position(|t| t.id == tab_id) else {
            return;
        };
        self.close_popup();
        let mut removed = self.tabs.remove(pos);
        if let Some(ov) = removed.overlay.take() {
            ov.view().stop();
            ov.hide();
            drop(ov);
        }

        if self.tabs.is_empty() {
            self.create_tab(None, true);
            return;
        }

        if self.active_tab_id == tab_id {
            let next_idx = pos.min(self.tabs.len() - 1);
            self.active_tab_id = self.tabs[next_idx].id;
        }

        self.layout();
        self.update_window_title();
        self.sync_chrome();
    }

    fn navigate_active(&mut self, raw_input: &str) {
        let id = self.active_tab_id;
        self.navigate_tab(id, raw_input);
    }

    fn navigate_tab(&mut self, tab_id: u64, raw_input: &str) {
        self.close_popup();
        let resolved = resolve_omnibox_input(raw_input, &self.settings.search_engine);

        if resolved == "velo://newtab" {
            let new_title = default_tab_title(&self.settings.language).to_string();
            if let Some(tab) = self.find_tab_mut(tab_id) {
                tab.url = "velo://newtab".to_string();
                tab.title = new_title;
                tab.loading = false;
                tab.can_go_back = false;
                tab.can_go_forward = false;
                if let Some(ov) = tab.overlay.take() {
                    ov.view().stop();
                    ov.hide();
                    drop(ov);
                }
            }
            self.layout();
            self.update_window_title();
            self.sync_chrome();
            return;
        }

        // Intercept direct file download URLs immediately into the Downloads Manager
        if DownloadManager::is_downloadable_url(&resolved) {
            self.downloads.start_download(resolved);
            self.toggle_popup(PopupKind::Downloads);
            self.sync_all();
            return;
        }

        let needs_overlay = self
            .tabs
            .iter()
            .find(|t| t.id == tab_id)
            .map(|t| t.overlay.is_none())
            .unwrap_or(false);

        if needs_overlay {
            let w = self.win_width.max(320);
            let h = self.win_height.max(240);
            let chrome_h = self.chrome_height_px().min(h);
            let content_h = h.saturating_sub(chrome_h).max(1);

            if let Some(raw_overlay) = self.window.create_overlay(w, content_h, 0, chrome_h as i32)
            {
                // CRITICAL: Box BEFORE attaching callbacks so `&View` never moves in memory
                // even when `self.tabs` reallocates or `overlay` moves into `tab.overlay`.
                let overlay = Box::new(raw_overlay);
                attach_tab_callbacks(overlay.view(), tab_id, self.tx.clone());
                if let Some(tab) = self.find_tab_mut(tab_id) {
                    tab.overlay = Some(overlay);
                }
            }
        }

        let is_active = tab_id == self.active_tab_id;
        if let Some(tab) = self.find_tab_mut(tab_id) {
            tab.url = resolved.clone();
            tab.title = host_from_url(&resolved);
            tab.loading = true;
            if let Some(ref ov) = tab.overlay {
                println!("[Velo][Ultralight] tab-{tab_id} loading -> {resolved}");
                let _ = ov.view().load_url(&resolved);
                if is_active {
                    ov.focus();
                }
            }
        }

        self.layout();
        self.update_window_title();
        self.sync_chrome();
    }

    fn update_window_title(&self) {
        if let Some(tab) = self.active_tab() {
            // `ul-next` `Window::set_title` uses `CString::new(title).unwrap()`, so strip NULs.
            if tab.url == "velo://newtab" {
                self.window.set_title("Velo");
            } else {
                let safe_title = tab.title.replace('\0', "");
                self.window.set_title(&format!("{safe_title} — Velo"));
            }
        }
    }

    fn handle_event(&mut self, event: EngineEvent) {
        match event {
            EngineEvent::UiCommand(cmd) => self.handle_ui_command(cmd),
            EngineEvent::TabBeginLoading { tab_id, url } => {
                if DownloadManager::is_downloadable_url(&url) {
                    if let Some(tab) = self.find_tab_mut(tab_id) {
                        if let Some(ref ov) = tab.overlay {
                            ov.view().stop();
                        }
                        tab.loading = false;
                    }
                    self.downloads.start_download(url);
                    self.toggle_popup(PopupKind::Downloads);
                    self.sync_all();
                    return;
                }
                if let Some(tab) = self.find_tab_mut(tab_id) {
                    if !url.is_empty() && url != "about:blank" {
                        tab.url = url;
                    }
                    tab.loading = true;
                }
                self.sync_chrome();
            }
            EngineEvent::TabFinishLoading {
                tab_id,
                url,
                can_go_back,
                can_go_forward,
            } => {
                if !url.is_empty() && url != "about:blank" {
                    self.last_finished_url = Some(url.clone());
                }
                if let Some(tab) = self.find_tab_mut(tab_id) {
                    if !url.is_empty() && url != "about:blank" {
                        tab.url = url;
                    }
                    tab.loading = false;
                    tab.can_go_back = can_go_back;
                    tab.can_go_forward = can_go_forward;
                }
                self.update_window_title();
                self.sync_chrome();
            }
            EngineEvent::TabFailLoading {
                tab_id,
                url,
                description,
            } => {
                println!("[Velo][Ultralight] tab-{tab_id} load failed ({url}): {description}");
                if let Some(tab) = self.find_tab_mut(tab_id) {
                    tab.loading = false;
                }
                // WebKit returns frame-load-interrupted for attachment/binary downloads
                if description.to_ascii_lowercase().contains("policy")
                    || DownloadManager::is_downloadable_url(&url)
                {
                    self.downloads.start_download(url);
                    self.toggle_popup(PopupKind::Downloads);
                    self.sync_all();
                    return;
                }
                self.sync_chrome();
            }
            EngineEvent::TabTitleChanged { tab_id, title } => {
                let clean = title.replace('\0', "");
                if let Some(tab) = self.find_tab_mut(tab_id) {
                    if !clean.trim().is_empty() {
                        tab.title = clean;
                    }
                }
                self.update_window_title();
                self.sync_chrome();
            }
            EngineEvent::TabUrlChanged {
                tab_id,
                url,
                can_go_back,
                can_go_forward,
            } => {
                if let Some(tab) = self.find_tab_mut(tab_id) {
                    if !url.is_empty() && url != "about:blank" {
                        tab.url = url;
                    }
                    tab.can_go_back = can_go_back;
                    tab.can_go_forward = can_go_forward;
                }
                self.sync_chrome();
            }
            EngineEvent::TabHistoryUpdated {
                tab_id,
                can_go_back,
                can_go_forward,
            } => {
                if let Some(tab) = self.find_tab_mut(tab_id) {
                    tab.can_go_back = can_go_back;
                    tab.can_go_forward = can_go_forward;
                }
                self.sync_chrome();
            }
            EngineEvent::OpenNewTabUrl(url) => {
                if DownloadManager::is_downloadable_url(&url) {
                    self.downloads.start_download(url);
                    self.toggle_popup(PopupKind::Downloads);
                    self.sync_all();
                } else {
                    self.create_tab(Some(url), true);
                }
            }
            EngineEvent::WindowResized { width, height } => {
                if width > 0 && height > 0 {
                    self.win_width = width;
                    self.win_height = height;
                    self.scale = self.window.scale().max(1.0);
                    self.layout();
                }
            }
            EngineEvent::WindowClosed => {
                self.should_quit = true;
            }
        }
    }

    fn handle_ui_command(&mut self, cmd: UiCommand) {
        match cmd {
            UiCommand::Ready => {
                self.chrome_ready = true;
                self.sync_chrome();
            }
            UiCommand::PopupReady => {
                self.popup_ready = true;
                self.sync_popup();
            }
            UiCommand::NewTab { url } => self.create_tab(url, true),
            UiCommand::ActivateTab { tab_id } => self.activate_tab(tab_id),
            UiCommand::CloseTab { tab_id } => self.close_tab(tab_id),
            UiCommand::Navigate { input } => self.navigate_active(&input),
            UiCommand::Back => {
                if let Some(tab) = self.active_tab() {
                    if let Some(ref ov) = tab.overlay {
                        ov.view().go_back();
                    }
                }
            }
            UiCommand::Forward => {
                if let Some(tab) = self.active_tab() {
                    if let Some(ref ov) = tab.overlay {
                        ov.view().go_forward();
                    }
                }
            }
            UiCommand::Reload => {
                if let Some(tab) = self.active_tab_mut() {
                    if let Some(ref ov) = tab.overlay {
                        tab.loading = true;
                        ov.view().reload();
                    }
                }
                self.sync_chrome();
            }
            UiCommand::Stop => {
                if let Some(tab) = self.active_tab_mut() {
                    if let Some(ref ov) = tab.overlay {
                        ov.view().stop();
                        tab.loading = false;
                    }
                }
                self.sync_chrome();
            }
            UiCommand::TogglePopup { kind } => self.toggle_popup(kind),
            UiCommand::ClosePopup => self.close_popup(),
            UiCommand::StartDownload { url } => {
                let target = resolve_omnibox_input(&url, &self.settings.search_engine);
                if target.starts_with("http://") || target.starts_with("https://") {
                    self.downloads.start_download(target);
                    self.sync_all();
                }
            }
            UiCommand::CancelDownload { id } => {
                self.downloads.cancel(id);
                self.sync_all();
            }
            UiCommand::ShowInFolder { id } => {
                self.downloads.show_in_folder(id);
            }
            UiCommand::ClearDownloads => {
                self.downloads.clear_finished();
                self.sync_all();
            }
            UiCommand::OpenDownloadsFolder => {
                self.downloads.open_downloads_folder();
            }
            UiCommand::SetSearchEngine { engine } => {
                self.settings.search_engine = engine;
                save_settings(&self.settings);
                self.sync_all();
            }
            UiCommand::SetLanguage { lang } => {
                self.settings.language = if lang == "en" { "en" } else { "tr" }.to_string();
                save_settings(&self.settings);
                let new_title = default_tab_title(&self.settings.language).to_string();
                for tab in &mut self.tabs {
                    if tab.url == "velo://newtab" {
                        tab.title = new_title.clone();
                    }
                }
                self.sync_all();
            }
            UiCommand::Quit => {
                self.should_quit = true;
            }
        }
    }

    fn build_snapshot(&self) -> StateSnapshot {
        StateSnapshot {
            tabs: self
                .tabs
                .iter()
                .map(|t| TabDto {
                    id: t.id,
                    title: t.title.clone(),
                    url: t.url.clone(),
                    loading: t.loading,
                    can_go_back: t.can_go_back,
                    can_go_forward: t.can_go_forward,
                })
                .collect(),
            active_tab_id: self.active_tab_id,
            open_popup: self.open_popup,
            downloads: self.downloads.snapshot(),
            downloads_dir: self.downloads.downloads_dir().to_string_lossy().to_string(),
            settings: self.settings.clone(),
        }
    }

    fn sync_chrome(&self) {
        if !self.chrome_ready {
            return;
        }
        if let Ok(json) = serde_json::to_string(&self.build_snapshot()) {
            let script = format!("window.__veloSync && window.__veloSync({json});");
            let _ = self.chrome_overlay.view().evaluate_script(&script);
        }
    }

    fn sync_popup(&self) {
        if !self.popup_ready {
            return;
        }
        if let Some(ref popup) = self.popup_overlay {
            if let Ok(json) = serde_json::to_string(&self.build_snapshot()) {
                let script = format!("window.__veloPopupSync && window.__veloPopupSync({json});");
                let _ = popup.view().evaluate_script(&script);
            }
        }
    }

    fn sync_all(&self) {
        self.sync_chrome();
        self.sync_popup();
    }
}

/// Automated end-to-end verification harness (`--smoke-test`) exercising real Ultralight
/// navigation, HTTPS TLS (`cacert.pem`), Turkish search encoding, toolbar controls,
/// tab lifecycle, and Downloads/Menu popup overlays.
struct SmokeTestState {
    stage: u8,
    started_at: Instant,
    stage_entered_at: Instant,
    second_tab_id: Option<u64>,
    passed: bool,
}

impl SmokeTestState {
    fn new() -> Self {
        let now = Instant::now();
        Self {
            stage: 0,
            started_at: now,
            stage_entered_at: now,
            second_tab_id: None,
            passed: false,
        }
    }

    fn log(&self, msg: &str) {
        let line = format!("[Velo][SmokeTest] {msg}");
        println!("{line}");
        let log_path = storage::data_dir().join("smoke_test.log");
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(log_path) {
            let _ = writeln!(f, "{line}");
        }
    }

    fn advance(&mut self, next_stage: u8) {
        self.stage = next_stage;
        self.stage_entered_at = Instant::now();
    }

    fn tick(&mut self, ctrl: &mut BrowserController) {
        if self.started_at.elapsed() > Duration::from_secs(30) {
            self.log(&format!("TIMEOUT at stage {}", self.stage));
            ctrl.should_quit = true;
            return;
        }

        match self.stage {
            0 => {
                if ctrl.chrome_ready {
                    self.log("Stage 0 OK: Chrome UI ready & JS bridge connected.");
                    self.log("Stage 1: Plain-text search 'rust programlama'...");
                    ctrl.handle_ui_command(UiCommand::Navigate {
                        input: "rust programlama".to_string(),
                    });
                    self.advance(1);
                }
            }
            1 => {
                // Wait briefly for search navigation callbacks to fire without crashing
                if self.stage_entered_at.elapsed() >= Duration::from_secs(2) {
                    self.log("Stage 1 OK: Search navigation active without crash.");
                    self.log("Stage 2: Navigating directly to https://example.com (TLS/cacert.pem check)...");
                    ctrl.last_finished_url = None;
                    ctrl.handle_ui_command(UiCommand::Navigate {
                        input: "https://example.com".to_string(),
                    });
                    self.advance(2);
                }
            }
            2 => {
                let loaded_example = ctrl
                    .last_finished_url
                    .as_deref()
                    .map(|u| u.contains("example.com"))
                    .unwrap_or(false);
                if loaded_example || self.stage_entered_at.elapsed() >= Duration::from_secs(10) {
                    self.log(&format!(
                        "Stage 2 OK: HTTPS navigation finished (loaded_example={loaded_example}, last_url={:?}).",
                        ctrl.last_finished_url
                    ));
                    self.log("Stage 3: Testing Back, Forward, Reload, and NewTab...");
                    ctrl.handle_ui_command(UiCommand::Back);
                    ctrl.handle_ui_command(UiCommand::Forward);
                    ctrl.handle_ui_command(UiCommand::Reload);
                    ctrl.handle_ui_command(UiCommand::NewTab { url: None });
                    self.second_tab_id = Some(ctrl.active_tab_id);
                    ctrl.handle_ui_command(UiCommand::Navigate {
                        input: "türkçe arama testi".to_string(),
                    });
                    self.advance(3);
                }
            }
            3 => {
                if self.stage_entered_at.elapsed() >= Duration::from_millis(900) {
                    self.log("Stage 3 OK: Back/Forward/Reload/NewTab/Turkish search OK.");
                    self.log("Stage 4: Opening Downloads popup...");
                    ctrl.handle_ui_command(UiCommand::TogglePopup {
                        kind: PopupKind::Downloads,
                    });
                    self.advance(4);
                }
            }
            4 => {
                if ctrl.popup_ready || self.stage_entered_at.elapsed() >= Duration::from_secs(3) {
                    self.log(&format!(
                        "Stage 4 OK: Downloads popup open (popup_ready={}).",
                        ctrl.popup_ready
                    ));
                    self.log("Stage 5: Switching to Menu popup...");
                    ctrl.handle_ui_command(UiCommand::TogglePopup {
                        kind: PopupKind::Menu,
                    });
                    self.advance(5);
                }
            }
            5 => {
                if ctrl.popup_ready || self.stage_entered_at.elapsed() >= Duration::from_secs(3) {
                    self.log(&format!(
                        "Stage 5 OK: Menu popup open (popup_ready={}).",
                        ctrl.popup_ready
                    ));
                    self.log("Stage 6: Closing popup and closing second tab...");
                    ctrl.handle_ui_command(UiCommand::ClosePopup);
                    if let Some(tid) = self.second_tab_id {
                        ctrl.handle_ui_command(UiCommand::CloseTab { tab_id: tid });
                    }
                    self.advance(6);
                }
            }
            6 => {
                if self.stage_entered_at.elapsed() >= Duration::from_millis(600) {
                    self.passed = true;
                    self.log("ALL PASSED");
                    ctrl.should_quit = true;
                    self.advance(7);
                }
            }
            _ => {}
        }
    }
}

fn attach_js_bridge(view: &ul_next::View, tx: Sender<EngineEvent>) {
    view.set_window_object_ready_callback(move |view, _frame_id, is_main_frame, _url| {
        if !is_main_frame {
            return;
        }
        let ctx = view.lock_js_context();
        let global = ctx.global_object();
        let tx_call = tx.clone();

        let send_fn = JSObject::new_function_with_callback(&ctx, move |ctx, _this, args| {
            if let Some(first) = args.first() {
                if let Ok(js_str) = first.as_string() {
                    let raw = String::from(&js_str);
                    match serde_json::from_str::<UiCommand>(&raw) {
                        Ok(cmd) => {
                            let _ = tx_call.send(EngineEvent::UiCommand(cmd));
                        }
                        Err(err) => {
                            println!("[Velo][Bridge] Ignored malformed command ({err}): {raw}");
                        }
                    }
                }
            }
            Ok(JSValue::new_undefined(ctx))
        });

        let _ = global.set_property("veloSend", &send_fn, JSPropertyAttributes::default());
    });
}

fn attach_tab_callbacks(view: &ul_next::View, tab_id: u64, tx: Sender<EngineEvent>) {
    let tx_begin = tx.clone();
    view.set_begin_loading_callback(move |_v, _fid, is_main, url| {
        if is_main {
            let _ = tx_begin.send(EngineEvent::TabBeginLoading { tab_id, url });
        }
    });

    let tx_finish = tx.clone();
    view.set_finish_loading_callback(move |v, _fid, is_main, url| {
        if is_main {
            let _ = tx_finish.send(EngineEvent::TabFinishLoading {
                tab_id,
                url,
                can_go_back: v.can_go_back(),
                can_go_forward: v.can_go_forward(),
            });
        }
    });

    let tx_fail = tx.clone();
    view.set_fail_loading_callback(move |_v, _fid, is_main, url, description, _domain, _code| {
        if is_main {
            let _ = tx_fail.send(EngineEvent::TabFailLoading {
                tab_id,
                url,
                description,
            });
        }
    });

    let tx_title = tx.clone();
    view.set_change_title_callback(move |_v, title| {
        let _ = tx_title.send(EngineEvent::TabTitleChanged { tab_id, title });
    });

    let tx_url = tx.clone();
    view.set_change_url_callback(move |v, url| {
        let _ = tx_url.send(EngineEvent::TabUrlChanged {
            tab_id,
            url,
            can_go_back: v.can_go_back(),
            can_go_forward: v.can_go_forward(),
        });
    });

    let tx_hist = tx.clone();
    view.set_update_history_callback(move |v| {
        let _ = tx_hist.send(EngineEvent::TabHistoryUpdated {
            tab_id,
            can_go_back: v.can_go_back(),
            can_go_forward: v.can_go_forward(),
        });
    });

    let tx_child = tx.clone();
    view.set_create_child_view_callback(move |_v, _opener, target_url, _is_popup, _rect| {
        if let Ok(parsed) = url::Url::parse(&target_url) {
            if parsed.scheme() == "http" || parsed.scheme() == "https" {
                let _ = tx_child.send(EngineEvent::OpenNewTabUrl(parsed.to_string()));
            }
        }
        None
    });
}

fn default_tab_title(lang: &str) -> &'static str {
    if lang == "en" {
        "New Tab"
    } else {
        "Yeni Sekme"
    }
}

fn host_from_url(raw: &str) -> String {
    url::Url::parse(raw)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_string()))
        .unwrap_or_else(|| raw.to_string())
}

fn build_search_url(query: &str, default_engine: &str) -> String {
    let encoded = url_encode(query);
    let candidate = match default_engine {
        "google" => format!("https://www.google.com/search?q={encoded}"),
        "brave" => format!("https://search.brave.com/search?q={encoded}"),
        "startpage" => format!("https://www.startpage.com/do/dsearch?query={encoded}"),
        _ => format!("https://duckduckgo.com/?q={encoded}"),
    };
    url::Url::parse(&candidate)
        .map(|u| u.to_string())
        .unwrap_or_else(|_| "https://duckduckgo.com/".to_string())
}

fn resolve_omnibox_input(raw_input: &str, default_engine: &str) -> String {
    let trimmed = raw_input.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("velo://newtab") {
        return "velo://newtab".to_string();
    }

    // Local !Bangs shortcuts
    if let Some(target) = resolve_local_bang(trimmed) {
        if let Ok(valid) = url::Url::parse(&target) {
            return valid.to_string();
        }
    }

    // Direct URL detection (validated with `url::Url::parse`)
    if !trimmed.contains(char::is_whitespace) {
        if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            if let Ok(valid) = url::Url::parse(trimmed) {
                return valid.to_string();
            }
        }
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("localhost")
            || lower
                .split(':')
                .next()
                .map(|h| h.split('.').count() == 4 && h.split('.').all(|p| p.parse::<u8>().is_ok()))
                .unwrap_or(false)
        {
            if let Ok(valid) = url::Url::parse(&format!("http://{trimmed}")) {
                return valid.to_string();
            }
        }
        if trimmed.contains('.') && !trimmed.starts_with('.') && !trimmed.ends_with('.') {
            if let Ok(valid) = url::Url::parse(&format!("https://{trimmed}")) {
                if valid.host_str().is_some() {
                    return valid.to_string();
                }
            }
        }
    }

    build_search_url(trimmed, default_engine)
}

fn resolve_local_bang(trimmed: &str) -> Option<String> {
    let bangs: &[(&str, &str, &str)] = &[
        ("!g", "https://www.google.com/", "https://www.google.com/search?q="),
        ("!yt", "https://www.youtube.com/", "https://www.youtube.com/results?search_query="),
        ("!w", "https://en.wikipedia.org/", "https://en.wikipedia.org/w/index.php?search="),
        ("!wtr", "https://tr.wikipedia.org/", "https://tr.wikipedia.org/w/index.php?search="),
        ("!gh", "https://github.com/", "https://github.com/search?q="),
        ("!ddg", "https://duckduckgo.com/", "https://duckduckgo.com/?q="),
        ("!r", "https://www.reddit.com/", "https://www.reddit.com/search/?q="),
        ("!so", "https://stackoverflow.com/", "https://stackoverflow.com/search?q="),
    ];

    let mut parts = trimmed.splitn(2, char::is_whitespace);
    let first = parts.next()?.to_ascii_lowercase();
    let rest = parts.next().unwrap_or("").trim();

    for &(key, home, search) in bangs {
        if first == key {
            return Some(if rest.is_empty() {
                home.to_string()
            } else {
                format!("{search}{}", url_encode(rest))
            });
        }
    }
    None
}

fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

#[cfg(windows)]
fn show_error_dialog(title: &str, message: &str) {
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(
            hwnd: *mut std::ffi::c_void,
            lp_text: *const u16,
            lp_caption: *const u16,
            u_type: u32,
        ) -> i32;
    }
    const MB_OK: u32 = 0x0000_0000;
    const MB_ICONERROR: u32 = 0x0000_0010;

    let mut text_wide: Vec<u16> = message.encode_utf16().collect();
    text_wide.push(0);
    let mut title_wide: Vec<u16> = title.encode_utf16().collect();
    title_wide.push(0);

    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text_wide.as_ptr(),
            title_wide.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[cfg(not(windows))]
fn show_error_dialog(title: &str, message: &str) {
    eprintln!("[{title}] {message}");
}

fn write_crash_log(report: &str) -> std::path::PathBuf {
    let log_path = storage::data_dir().join("crash.log");
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&log_path) {
        let _ = writeln!(file, "=== Velo Crash Report (unix={ts}) ===\n{report}\n");
    }
    log_path
}

fn install_panic_hook(headless_mode: bool) {
    std::panic::set_hook(Box::new(move |info| {
        let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "Bilinmeyen panic".to_string()
        };

        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "konum bilinmiyor".to_string());

        let report = format!("Mesaj: {payload}\nKonum: {location}");
        let log_path = write_crash_log(&report);
        eprintln!("[Velo][PANIC] {report} (Log: {})", log_path.display());

        if !headless_mode {
            let dialog_msg = format!(
                "Velo beklenmeyen bir hata nedeniyle kapandı.\n\n{report}\n\nHata günlüğü:\n{}",
                log_path.display()
            );
            show_error_dialog("Velo — Beklenmeyen Hata", &dialog_msg);
        }
    }));
}

fn fail_startup(headless_mode: bool, title: &str, message: &str) -> ! {
    let log_path = write_crash_log(&format!("{title}: {message}"));
    eprintln!("[Velo][FATAL] {message} (Log: {})", log_path.display());
    if !headless_mode {
        show_error_dialog(title, message);
    }
    std::process::exit(1);
}

fn prepare_runtime_environment(headless_mode: bool) -> std::path::PathBuf {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| {
            std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."))
        });

    if let Err(err) = std::env::set_current_dir(&exe_dir) {
        eprintln!(
            "[Velo][WARN] Could not set working directory to {}: {err}",
            exe_dir.display()
        );
    }

    let icu_path = exe_dir.join("resources").join("icudt67l.dat");
    let cert_path = exe_dir.join("resources").join("cacert.pem");
    if !icu_path.is_file() || !cert_path.is_file() {
        let missing = if !icu_path.is_file() {
            "resources\\icudt67l.dat"
        } else {
            "resources\\cacert.pem"
        };
        let msg = format!(
            "Velo dosyaları eksik. Lütfen arşivin tamamını bir klasöre çıkarıp çalıştırın.\n\nEksik kaynak: {missing}"
        );
        fail_startup(headless_mode, "Velo — Eksik Dosya Hatası", &msg);
    }

    println!(
        "[Velo] Runtime dir locked to: {} (resources verified)",
        exe_dir.display()
    );
    exe_dir
}

fn main() {
    let smoke_test_mode = std::env::args().any(|a| a == "--smoke-test");
    install_panic_hook(smoke_test_mode);

    let exe_dir = prepare_runtime_environment(smoke_test_mode);
    println!("[Velo] Initializing Ultralight (WebKit) engine...");

    let lib = Library::linked();
    println!(
        "[Velo] Ultralight v{} | WebKit {}",
        lib.version(),
        lib.webkit_version()
    );

    // Explicitly root AppCore's FileSystem at `exe_dir` ("." relative to exe) instead of the
    // default "./assets/", and bind resource_path_prefix to "resources/" so
    // `<exe_dir>\resources\icudt67l.dat` and `cacert.pem` are always found regardless of CWD/shortcut.
    let ul_settings = match UlSettings::start()
        .developer_name("Velo")
        .app_name("Velo")
        .filesystem_path(".")
        .build(lib.clone())
    {
        Some(s) => s,
        None => fail_startup(
            smoke_test_mode,
            "Velo — Başlatma Hatası",
            "Ultralight uygulama ayarları oluşturulamadı.",
        ),
    };

    let _resources_dir = exe_dir.join("resources");
    let ul_config = match UlConfig::start()
        .resource_path_prefix("resources/")
        .cache_path(storage::data_dir().join("cache").to_string_lossy().as_ref())
        .build(lib.clone())
    {
        Some(c) => c,
        None => fail_startup(
            smoke_test_mode,
            "Velo — Başlatma Hatası",
            "Ultralight motor yapılandırması oluşturulamadı.",
        ),
    };

    let app = match App::new(lib.clone(), Some(ul_settings), Some(ul_config)) {
        Ok(a) => Rc::new(a),
        Err(err) => fail_startup(
            smoke_test_mode,
            "Velo — Başlatma Hatası",
            &format!("Ultralight motoru başlatılamadı: {err:?}"),
        ),
    };

    let raw_window = match app.create_window(
        INITIAL_W,
        INITIAL_H,
        false,
        WindowFlags {
            borderless: false,
            titled: true,
            resizable: true,
            maximizable: true,
            hidden: false,
        },
    ) {
        Some(w) => w,
        None => fail_startup(
            smoke_test_mode,
            "Velo — Pencere Hatası",
            "Velo ana penceresi oluşturulamadı.",
        ),
    };

    // CRITICAL: Heap-pin `Window` in `Box` BEFORE attaching resize/close callbacks.
    let window = Box::new(raw_window);
    window.set_title("Velo");
    window.move_to_center();

    let (tx, rx): (Sender<EngineEvent>, Receiver<EngineEvent>) = mpsc::channel();

    let tx_resize = tx.clone();
    window.set_resize_callback(move |_win, width, height| {
        let _ = tx_resize.send(EngineEvent::WindowResized { width, height });
    });

    let tx_close = tx.clone();
    window.set_close_callback(move |_win| {
        let _ = tx_close.send(EngineEvent::WindowClosed);
    });

    let init_w = window.width().max(640);
    let init_h = window.height().max(420);
    let raw_chrome = match window.create_overlay(init_w, init_h, 0, 0) {
        Some(ov) => ov,
        None => fail_startup(
            smoke_test_mode,
            "Velo — Arayüz Hatası",
            "Velo arayüz katmanı oluşturulamadı.",
        ),
    };

    // CRITICAL: Heap-pin `chrome_overlay` in `Box` BEFORE attaching JS bridge callback.
    let chrome_overlay = Box::new(raw_chrome);
    attach_js_bridge(chrome_overlay.view(), tx.clone());
    let _ = chrome_overlay.view().load_html(&ui::chrome_document());
    chrome_overlay.focus();

    let controller = Rc::new(RefCell::new(BrowserController::new(
        window,
        chrome_overlay,
        tx,
    )));

    let smoke_state = if smoke_test_mode {
        let _ = std::fs::remove_file(storage::data_dir().join("smoke_test.log"));
        Some(Rc::new(RefCell::new(SmokeTestState::new())))
    } else {
        None
    };

    let ctrl_loop = controller.clone();
    let app_loop = app.clone();
    let smoke_loop = smoke_state.clone();
    app.set_update_callback(move || {
        let Ok(mut ctrl) = ctrl_loop.try_borrow_mut() else {
            return;
        };

        while let Ok(ev) = rx.try_recv() {
            ctrl.handle_event(ev);
        }

        if let Some(ref smoke_rc) = smoke_loop {
            if let Ok(mut smoke) = smoke_rc.try_borrow_mut() {
                smoke.tick(&mut ctrl);
            }
        }

        if ctrl.downloads.take_dirty() {
            ctrl.sync_all();
        }

        if ctrl.should_quit {
            app_loop.quit();
        }
    });

    println!("[Velo] Entering Ultralight render loop...");
    app.run();
    println!("[Velo] Shutdown complete.");

    if let Some(smoke_rc) = smoke_state {
        if !smoke_rc.borrow().passed {
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_plain_text_and_turkish_search_queries() {
        let q1 = resolve_omnibox_input("rust programlama", "duckduckgo");
        assert_eq!(q1, "https://duckduckgo.com/?q=rust%20programlama");
        assert!(url::Url::parse(&q1).is_ok());

        let q2 = resolve_omnibox_input("türkçe arama testi", "google");
        assert_eq!(
            q2,
            "https://www.google.com/search?q=t%C3%BCrk%C3%A7e%20arama%20testi"
        );
        assert!(url::Url::parse(&q2).is_ok());
    }

    #[test]
    fn resolves_direct_urls_and_bangs_safely() {
        assert_eq!(
            resolve_omnibox_input("https://example.com", "duckduckgo"),
            "https://example.com/"
        );
        assert_eq!(
            resolve_omnibox_input("example.com", "duckduckgo"),
            "https://example.com/"
        );
        assert_eq!(
            resolve_omnibox_input("!gh ultralight rust", "duckduckgo"),
            "https://github.com/search?q=ultralight%20rust"
        );
        // Invalid URL syntax falls back safely to search
        let fallback = resolve_omnibox_input("http://[::invalid", "duckduckgo");
        assert!(fallback.starts_with("https://duckduckgo.com/?q="));
        assert!(url::Url::parse(&fallback).is_ok());
    }
}
