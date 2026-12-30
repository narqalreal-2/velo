use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::storage::data_dir;

const DOWNLOAD_EXTENSIONS: &[&str] = &[
    ".exe", ".msi", ".msix", ".zip", ".7z", ".rar", ".tar", ".gz", ".tgz", ".bz2", ".xz", ".iso",
    ".dmg", ".pkg", ".deb", ".rpm", ".appimage", ".apk", ".pdf", ".doc", ".docx", ".xls", ".xlsx",
    ".ppt", ".pptx", ".csv", ".mp3", ".wav", ".flac", ".ogg", ".mp4", ".mkv", ".webm", ".mov",
    ".avi", ".ttf", ".otf", ".woff2", ".bin", ".img", ".torrent",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DownloadStatus {
    Downloading,
    Completed,
    Cancelled,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadItem {
    pub id: u64,
    pub url: String,
    pub filename: String,
    pub file_path: String,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub progress: u8,
    pub speed_bps: u64,
    pub status: DownloadStatus,
    pub error_message: Option<String>,
    pub started_at: u64,
}

pub struct DownloadManager {
    next_id: AtomicU64,
    items: Arc<Mutex<Vec<DownloadItem>>>,
    cancel_flags: Arc<Mutex<HashMap<u64, Arc<AtomicBool>>>>,
    dirty: Arc<AtomicBool>,
    downloads_dir: PathBuf,
}

impl DownloadManager {
    pub fn new() -> Self {
        let downloads_dir = resolve_downloads_dir();
        let _ = fs::create_dir_all(&downloads_dir);

        let mut persisted: Vec<DownloadItem> = load_downloads_history();
        let mut max_id = 0u64;
        for item in &mut persisted {
            max_id = max_id.max(item.id);
            // Any download left in-progress from a previous abrupt exit becomes cancelled
            if item.status == DownloadStatus::Downloading {
                item.status = DownloadStatus::Cancelled;
                item.speed_bps = 0;
            }
        }

        Self {
            next_id: AtomicU64::new(max_id + 1),
            items: Arc::new(Mutex::new(persisted)),
            cancel_flags: Arc::new(Mutex::new(HashMap::new())),
            dirty: Arc::new(AtomicBool::new(false)),
            downloads_dir,
        }
    }

    pub fn downloads_dir(&self) -> &Path {
        &self.downloads_dir
    }

    /// Returns true if any download state changed since the last UI sync.
    pub fn take_dirty(&self) -> bool {
        self.dirty.swap(false, Ordering::AcqRel)
    }

    pub fn snapshot(&self) -> Vec<DownloadItem> {
        self.items
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    /// Checks whether a URL looks like a direct file download rather than a normal webpage.
    pub fn is_downloadable_url(raw_url: &str) -> bool {
        let Ok(parsed) = url::Url::parse(raw_url) else {
            return false;
        };
        let scheme = parsed.scheme();
        if scheme != "http" && scheme != "https" {
            return false;
        }
        let path_lower = parsed.path().to_ascii_lowercase();
        if path_lower.contains("/releases/download/") {
            return true;
        }
        if DOWNLOAD_EXTENSIONS.iter().any(|ext| path_lower.ends_with(ext)) {
            return true;
        }
        if let Some(q) = parsed.query() {
            let ql = q.to_ascii_lowercase();
            if ql.contains("download=1")
                || ql.contains("download=true")
                || ql.contains("response-content-disposition=attachment")
            {
                return true;
            }
        }
        false
    }

    pub fn start_download(&self, raw_url: String) -> u64 {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let initial_name = guess_filename_from_url(&raw_url);
        let dest_path = unique_dest_path(&self.downloads_dir, &initial_name);
        let final_name = dest_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or(initial_name);

        let item = DownloadItem {
            id,
            url: raw_url.clone(),
            filename: final_name,
            file_path: dest_path.to_string_lossy().to_string(),
            downloaded_bytes: 0,
            total_bytes: None,
            progress: 0,
            speed_bps: 0,
            status: DownloadStatus::Downloading,
            error_message: None,
            started_at: now_ms(),
        };

        if let Ok(mut list) = self.items.lock() {
            list.insert(0, item);
            if list.len() > 80 {
                list.truncate(80);
            }
        }

        let cancel_flag = Arc::new(AtomicBool::new(false));
        if let Ok(mut flags) = self.cancel_flags.lock() {
            flags.insert(id, cancel_flag.clone());
        }
        self.dirty.store(true, Ordering::Release);

        let items_arc = self.items.clone();
        let flags_arc = self.cancel_flags.clone();
        let dirty_arc = self.dirty.clone();
        let downloads_dir = self.downloads_dir.clone();

        println!("[Velo][Download] Starting #{id}: {raw_url}");

        thread::spawn(move || {
            let result = run_streaming_download(
                id,
                &raw_url,
                &downloads_dir,
                &dest_path,
                &cancel_flag,
                &items_arc,
                &dirty_arc,
            );

            if let Ok(mut list) = items_arc.lock() {
                if let Some(entry) = list.iter_mut().find(|d| d.id == id) {
                    entry.speed_bps = 0;
                    match result {
                        Ok(final_bytes) => {
                            entry.downloaded_bytes = final_bytes;
                            if entry.total_bytes.is_none() {
                                entry.total_bytes = Some(final_bytes);
                            }
                            entry.progress = 100;
                            entry.status = DownloadStatus::Completed;
                            println!(
                                "[Velo][Download] Completed #{id}: {} ({final_bytes} bytes)",
                                entry.file_path
                            );
                        }
                        Err(DownloadErr::Cancelled) => {
                            entry.status = DownloadStatus::Cancelled;
                            println!("[Velo][Download] Cancelled #{id}");
                        }
                        Err(DownloadErr::Failed(msg)) => {
                            entry.status = DownloadStatus::Error;
                            entry.error_message = Some(msg.clone());
                            println!("[Velo][Download] Error #{id}: {msg}");
                        }
                    }
                }
                save_downloads_history(&list);
            }

            if let Ok(mut flags) = flags_arc.lock() {
                flags.remove(&id);
            }
            dirty_arc.store(true, Ordering::Release);
        });

        id
    }

    pub fn cancel(&self, id: u64) {
        if let Ok(flags) = self.cancel_flags.lock() {
            if let Some(flag) = flags.get(&id) {
                flag.store(true, Ordering::Release);
            }
        }
        self.dirty.store(true, Ordering::Release);
    }

    pub fn clear_finished(&self) {
        if let Ok(mut list) = self.items.lock() {
            list.retain(|item| item.status == DownloadStatus::Downloading);
            save_downloads_history(&list);
        }
        self.dirty.store(true, Ordering::Release);
    }

    pub fn show_in_folder(&self, id: u64) {
        let path_opt = self
            .items
            .lock()
            .ok()
            .and_then(|list| list.iter().find(|d| d.id == id).map(|d| d.file_path.clone()));

        if let Some(file_path) = path_opt {
            #[cfg(windows)]
            {
                let p = Path::new(&file_path);
                if p.exists() {
                    let _ = Command::new("explorer.exe")
                        .arg(format!("/select,{}", file_path))
                        .spawn();
                } else {
                    let _ = Command::new("explorer.exe").arg(&self.downloads_dir).spawn();
                }
            }
            #[cfg(not(windows))]
            {
                let _ = file_path;
            }
        }
    }

    pub fn open_downloads_folder(&self) {
        #[cfg(windows)]
        {
            let _ = Command::new("explorer.exe").arg(&self.downloads_dir).spawn();
        }
    }
}

enum DownloadErr {
    Cancelled,
    Failed(String),
}

fn run_streaming_download(
    id: u64,
    raw_url: &str,
    downloads_dir: &Path,
    initial_dest: &Path,
    cancel_flag: &AtomicBool,
    items: &Arc<Mutex<Vec<DownloadItem>>>,
    dirty: &Arc<AtomicBool>,
) -> Result<u64, DownloadErr> {
    if cancel_flag.load(Ordering::Acquire) {
        return Err(DownloadErr::Cancelled);
    }

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(60))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Velo/0.2.2 Safari/537.36")
        .build();

    let response = agent
        .get(raw_url)
        .call()
        .map_err(|e| DownloadErr::Failed(format!("Bağlantı hatası: {e}")))?;

    let total_bytes: Option<u64> = response
        .header("Content-Length")
        .and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|&n| n > 0);

    // Refine filename if server sent Content-Disposition: attachment; filename="..."
    let mut final_dest = initial_dest.to_path_buf();
    if let Some(cd) = response.header("Content-Disposition") {
        if let Some(server_name) = parse_content_disposition_filename(cd) {
            let clean = sanitize_filename(&server_name);
            if !clean.is_empty() {
                final_dest = unique_dest_path(downloads_dir, &clean);
            }
        }
    }

    let final_name = final_dest
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "download.bin".to_string());

    if let Ok(mut list) = items.lock() {
        if let Some(entry) = list.iter_mut().find(|d| d.id == id) {
            entry.filename = final_name;
            entry.file_path = final_dest.to_string_lossy().to_string();
            entry.total_bytes = total_bytes;
        }
    }
    dirty.store(true, Ordering::Release);

    let part_path = PathBuf::from(format!("{}.velodownload", final_dest.display()));
    let mut out_file = File::create(&part_path)
        .map_err(|e| DownloadErr::Failed(format!("Dosya oluşturulamadı: {e}")))?;

    let mut reader = response.into_reader();
    let mut buf = [0u8; 32 * 1024];
    let mut downloaded: u64 = 0;
    let mut window_bytes: u64 = 0;
    let mut last_tick = Instant::now();

    loop {
        if cancel_flag.load(Ordering::Acquire) {
            drop(out_file);
            let _ = fs::remove_file(&part_path);
            return Err(DownloadErr::Cancelled);
        }

        let n = match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) => {
                drop(out_file);
                let _ = fs::remove_file(&part_path);
                return Err(DownloadErr::Failed(format!("Okuma hatası: {e}")));
            }
        };

        if let Err(e) = out_file.write_all(&buf[..n]) {
            drop(out_file);
            let _ = fs::remove_file(&part_path);
            return Err(DownloadErr::Failed(format!("Yazma hatası: {e}")));
        }

        downloaded += n as u64;
        window_bytes += n as u64;

        let elapsed = last_tick.elapsed();
        if elapsed >= Duration::from_millis(160) {
            let speed = ((window_bytes as f64) / elapsed.as_secs_f64().max(0.001)) as u64;
            let pct = total_bytes
                .map(|tot| ((downloaded.saturating_mul(100)) / tot.max(1)).min(100) as u8)
                .unwrap_or(0);

            if let Ok(mut list) = items.lock() {
                if let Some(entry) = list.iter_mut().find(|d| d.id == id) {
                    entry.downloaded_bytes = downloaded;
                    entry.progress = pct;
                    entry.speed_bps = speed;
                }
            }
            dirty.store(true, Ordering::Release);
            window_bytes = 0;
            last_tick = Instant::now();
        }
    }

    let _ = out_file.flush();
    drop(out_file);

    if cancel_flag.load(Ordering::Acquire) {
        let _ = fs::remove_file(&part_path);
        return Err(DownloadErr::Cancelled);
    }

    fs::rename(&part_path, &final_dest)
        .map_err(|e| DownloadErr::Failed(format!("Dosya kaydedilemedi: {e}")))?;

    Ok(downloaded)
}

fn resolve_downloads_dir() -> PathBuf {
    if let Some(dl) = dirs::download_dir() {
        return dl;
    }
    if let Some(home) = dirs::home_dir() {
        return home.join("Downloads");
    }
    std::env::temp_dir().join("VeloDownloads")
}

fn guess_filename_from_url(raw_url: &str) -> String {
    if let Ok(parsed) = url::Url::parse(raw_url) {
        if let Some(segments) = parsed.path_segments() {
            if let Some(last) = segments.last() {
                let clean = sanitize_filename(&percent_decode_basic(last));
                if !clean.is_empty() && clean != "/" {
                    return clean;
                }
            }
        }
    }
    format!("velo-download-{}.bin", now_ms() / 1000)
}

fn parse_content_disposition_filename(header: &str) -> Option<String> {
    for part in header.split(';') {
        let trimmed = part.trim();
        if let Some(rest) = trimmed
            .strip_prefix("filename*=")
            .or_else(|| trimmed.strip_prefix("FILENAME*="))
        {
            let val = rest.split("''").last().unwrap_or(rest).trim_matches('"');
            let decoded = percent_decode_basic(val);
            if !decoded.is_empty() {
                return Some(decoded);
            }
        } else if let Some(rest) = trimmed
            .strip_prefix("filename=")
            .or_else(|| trimmed.strip_prefix("FILENAME="))
        {
            let val = rest.trim_matches('"').trim();
            if !val.is_empty() {
                return Some(val.to_string());
            }
        }
    }
    None
}

fn percent_decode_basic(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((h << 4) | l);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            _ => c,
        })
        .collect();
    cleaned.trim().trim_matches('.').to_string()
}

fn unique_dest_path(dir: &Path, filename: &str) -> PathBuf {
    let candidate = dir.join(filename);
    if !candidate.exists() {
        return candidate;
    }
    let path = Path::new(filename);
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "download".to_string());
    let ext = path
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();

    for idx in 1..1000 {
        let next = dir.join(format!("{stem} ({idx}){ext}"));
        if !next.exists() {
            return next;
        }
    }
    dir.join(format!("{stem}-{}{ext}", now_ms()))
}

fn load_downloads_history() -> Vec<DownloadItem> {
    let path = data_dir().join("downloads.json");
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn save_downloads_history(items: &[DownloadItem]) {
    let path = data_dir().join("downloads.json");
    if let Ok(json) = serde_json::to_string_pretty(items) {
        let _ = fs::write(path, json);
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
