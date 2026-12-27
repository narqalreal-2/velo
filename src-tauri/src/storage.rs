use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_HISTORY_ITEMS: usize = 800;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bookmark {
    pub title: String,
    pub url: String,
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub title: String,
    pub url: String,
    pub visited_at: u64,
    pub visit_count: u32,
}

fn default_language() -> String {
    "tr".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub search_engine: String,
    pub adblock_enabled: bool,
    pub custom_blocked_domains: Vec<String>,
    #[serde(default = "default_language")]
    pub language: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            search_engine: "duckduckgo".to_string(),
            adblock_enabled: true,
            custom_blocked_domains: Vec::new(),
            language: default_language(),
        }
    }
}

pub struct Storage {
    dir: PathBuf,
    bookmarks: Mutex<Vec<Bookmark>>,
    history: Mutex<Vec<HistoryEntry>>,
    settings: Mutex<Settings>,
}

impl Storage {
    pub fn new(dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&dir);
        let bookmarks: Vec<Bookmark> = read_json(&dir.join("bookmarks.json")).unwrap_or_default();
        let history: Vec<HistoryEntry> = read_json(&dir.join("history.json")).unwrap_or_default();
        let settings: Settings = read_json(&dir.join("settings.json")).unwrap_or_default();

        Self {
            dir,
            bookmarks: Mutex::new(bookmarks),
            history: Mutex::new(history),
            settings: Mutex::new(settings),
        }
    }

    pub fn get_bookmarks(&self) -> Vec<Bookmark> {
        self.bookmarks
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    /// Toggles a bookmark by URL. Returns `(is_now_bookmarked, updated_list)`.
    pub fn toggle_bookmark(&self, title: String, url: String) -> (bool, Vec<Bookmark>) {
        let mut guard = self.bookmarks.lock().unwrap();
        if let Some(pos) = guard.iter().position(|b| b.url == url) {
            guard.remove(pos);
            let snapshot = guard.clone();
            drop(guard);
            let _ = write_json(&self.dir.join("bookmarks.json"), &snapshot);
            return (false, snapshot);
        }

        let clean_title = if title.trim().is_empty() {
            url.clone()
        } else {
            title.trim().to_string()
        };

        guard.insert(
            0,
            Bookmark {
                title: clean_title,
                url,
                created_at: now_ms(),
            },
        );
        let snapshot = guard.clone();
        drop(guard);
        let _ = write_json(&self.dir.join("bookmarks.json"), &snapshot);
        (true, snapshot)
    }

    pub fn remove_bookmark(&self, url: &str) -> Vec<Bookmark> {
        let mut guard = self.bookmarks.lock().unwrap();
        guard.retain(|b| b.url != url);
        let snapshot = guard.clone();
        drop(guard);
        let _ = write_json(&self.dir.join("bookmarks.json"), &snapshot);
        snapshot
    }

    pub fn get_history(&self) -> Vec<HistoryEntry> {
        self.history.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn record_visit(&self, url: &str, title: Option<&str>) {
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return;
        }
        let mut guard = self.history.lock().unwrap();
        let now = now_ms();

        if let Some(pos) = guard.iter().position(|h| h.url == url) {
            let mut item = guard.remove(pos);
            item.visited_at = now;
            item.visit_count = item.visit_count.saturating_add(1);
            if let Some(t) = title {
                if !t.trim().is_empty() {
                    item.title = t.trim().to_string();
                }
            }
            guard.insert(0, item);
        } else {
            let clean_title = title
                .map(|t| t.trim())
                .filter(|t| !t.is_empty())
                .unwrap_or(url)
                .to_string();
            guard.insert(
                0,
                HistoryEntry {
                    title: clean_title,
                    url: url.to_string(),
                    visited_at: now,
                    visit_count: 1,
                },
            );
            if guard.len() > MAX_HISTORY_ITEMS {
                guard.truncate(MAX_HISTORY_ITEMS);
            }
        }

        let snapshot = guard.clone();
        drop(guard);
        let _ = write_json(&self.dir.join("history.json"), &snapshot);
    }

    pub fn update_history_title(&self, url: &str, title: &str) {
        if title.trim().is_empty() {
            return;
        }
        let mut guard = self.history.lock().unwrap();
        if let Some(item) = guard.iter_mut().find(|h| h.url == url) {
            if item.title != title.trim() {
                item.title = title.trim().to_string();
                let snapshot = guard.clone();
                drop(guard);
                let _ = write_json(&self.dir.join("history.json"), &snapshot);
            }
        }
    }

    pub fn delete_history_item(&self, url: &str) -> Vec<HistoryEntry> {
        let mut guard = self.history.lock().unwrap();
        guard.retain(|h| h.url != url);
        let snapshot = guard.clone();
        drop(guard);
        let _ = write_json(&self.dir.join("history.json"), &snapshot);
        snapshot
    }

    pub fn clear_history(&self) {
        let mut guard = self.history.lock().unwrap();
        guard.clear();
        drop(guard);
        let _ = write_json(&self.dir.join("history.json"), &Vec::<HistoryEntry>::new());
    }

    pub fn get_settings(&self) -> Settings {
        self.settings.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn save_settings(&self, settings: Settings) {
        if let Ok(mut guard) = self.settings.lock() {
            *guard = settings.clone();
        }
        let _ = write_json(&self.dir.join("settings.json"), &settings);
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &PathBuf) -> Option<T> {
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn write_json<T: Serialize>(path: &PathBuf, data: &T) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(data)?;
    fs::write(path, text)
}
