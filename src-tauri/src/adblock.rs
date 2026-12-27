use serde::Serialize;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{OnceLock, RwLock};

/// Curated lightweight host/domain blocklist covering major ad networks,
/// trackers, analytics beacons, telemetry endpoints, and popunder networks.
const DEFAULT_BLOCKLIST: &[&str] = &[
    // Google Ads & Analytics
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "google-analytics.com",
    "googletagmanager.com",
    "googletagservices.com",
    "adservice.google.com",
    "adservice.google.com.tr",
    "pagead2.googlesyndication.com",
    "tpc.googlesyndication.com",
    "analytics.google.com",
    "fundingchoicesmessages.google.com",
    // Meta / Facebook / Instagram Trackers
    "connect.facebook.net",
    "pixel.facebook.com",
    "an.facebook.com",
    "graph.instagram.com",
    // Microsoft / Bing / LinkedIn Ads & Telemetry
    "bat.bing.com",
    "clarity.ms",
    "c.bing.com",
    "ads.linkedin.com",
    "px.ads.linkedin.com",
    "snap.licdn.com",
    "vortex.data.microsoft.com",
    "telemetry.microsoft.com",
    // X / Twitter / TikTok / Reddit / Snapchat Ads
    "ads-twitter.com",
    "ads-api.twitter.com",
    "static.ads-twitter.com",
    "analytics.twitter.com",
    "analytics.tiktok.com",
    "ads.tiktok.com",
    "business-api.tiktok.com",
    "events.reddit.com",
    "events.redditmedia.com",
    "tr.snapchat.com",
    "sc-static.net",
    "ct.pinterest.com",
    "trk.pinterest.com",
    // Amazon Ads
    "amazon-adsystem.com",
    "aax.amazon-adsystem.com",
    "fls-na.amazon.com",
    // Programmatic Ad Exchanges & SSPs / DSPs
    "adnxs.com",
    "criteo.com",
    "criteo.net",
    "taboola.com",
    "outbrain.com",
    "rubiconproject.com",
    "pubmatic.com",
    "openx.net",
    "casalemedia.com",
    "indexww.com",
    "smartadserver.com",
    "advertising.com",
    "adform.net",
    "adroll.com",
    "adsrvr.org",
    "bidswitch.net",
    "demdex.net",
    "bluekai.com",
    "krxd.net",
    "exelator.com",
    "rlcdn.com",
    "tapad.com",
    "mathtag.com",
    "mediamath.com",
    "turn.com",
    "sharethrough.com",
    "triplelift.com",
    "33across.com",
    "lijit.com",
    "sovrn.com",
    "spotxchange.com",
    "springserve.com",
    "teads.tv",
    "yieldmo.com",
    "zemanta.com",
    "revcontent.com",
    "mgid.com",
    "zedo.com",
    "media.net",
    "contextual.media.net",
    "gumgum.com",
    "kargo.com",
    "nativo.com",
    "undertone.com",
    "vungle.com",
    "applovin.com",
    "unityads.unity3d.com",
    "inmobi.com",
    "mopub.com",
    "chartboost.com",
    "flurry.com",
    "adcolony.com",
    "branch.io",
    "app.link",
    "adjust.com",
    "appsflyer.com",
    "kochava.com",
    // Popunder / Aggressive Ad Networks
    "popads.net",
    "popcash.net",
    "propellerads.com",
    "adsterra.com",
    "adcash.com",
    "exoclick.com",
    "juicyads.com",
    "trafficjunky.net",
    "hilltopads.net",
    "clickadu.com",
    "onclickads.net",
    "admaven.com",
    "pushame.com",
    // Analytics, Session Replay & Fingerprinting
    "scorecardresearch.com",
    "quantserve.com",
    "quantcount.com",
    "hotjar.com",
    "hotjar.io",
    "fullstory.com",
    "mouseflow.com",
    "crazyegg.com",
    "luckyorange.com",
    "inspectlet.com",
    "logrocket.com",
    "smartlook.com",
    "mixpanel.com",
    "mxpnl.com",
    "segment.io",
    "segment.com",
    "amplitude.com",
    "heapanalytics.com",
    "kissmetrics.com",
    "optimizely.com",
    "chartbeat.com",
    "chartbeat.net",
    "parsely.com",
    "newrelic.com",
    "nr-data.net",
    "bam.nr-data.net",
    "js-agent.newrelic.com",
    "bugsnag.com",
    "browser-intake-datadoghq.com",
    "rum.browser-intake-datadoghq.com",
    "omtrdc.net",
    "2o7.net",
    "everesttech.net",
    "adobedtm.com",
    "moatads.com",
    "doubleverify.com",
    "adsafeprotected.com",
    "iasds01.com",
    "imrworldwide.com",
    "dotomi.com",
    "serving-sys.com",
    "sizmek.com",
    "flashtalking.com",
    "innovid.com",
    "extreme-dm.com",
    "statcounter.com",
    "histats.com",
    "addthis.com",
    "sharethis.com",
    "mc.yandex.ru",
    "an.yandex.ru",
    "yandexadexchange.net",
    "ads.yahoo.com",
    "analytics.yahoo.com",
    "gemini.yahoo.com",
    "log.pinterest.com",
    "sentry.io",
    "ingest.sentry.io",
    "fpjs.io",
    "fingerprintjs.com",
    "permutive.com",
    "onesignal.com",
    "pushengage.com",
    // Regional / Turkish Ad & Tracker Hosts
    "reklamstore.com",
    "admatic.com.tr",
    "virgul.com",
    "gemius.pl",
    "hit.gemius.pl",
];

/// Lock-free immutable static HashSet for zero-contention WebResourceRequested lookups.
static STATIC_BLOCKSET: OnceLock<HashSet<&'static str>> = OnceLock::new();

fn default_blockset() -> &'static HashSet<&'static str> {
    STATIC_BLOCKSET.get_or_init(|| DEFAULT_BLOCKLIST.iter().copied().collect())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdblockStats {
    pub enabled: bool,
    pub total_blocked: u64,
    pub tab_blocked: u64,
    pub rule_count: usize,
    pub recent_blocked: Vec<String>,
    pub custom_domains: Vec<String>,
}

pub struct AdBlocker {
    enabled: AtomicBool,
    has_custom: AtomicBool,
    custom_domains: RwLock<HashSet<String>>,
    total_blocked: AtomicU64,
    tab_blocked: RwLock<HashMap<String, u64>>,
    recent_blocked: RwLock<VecDeque<String>>,
}

impl AdBlocker {
    pub fn new(enabled: bool, custom: Vec<String>) -> Self {
        let _ = default_blockset();
        let custom_set: HashSet<String> = custom
            .into_iter()
            .filter_map(|d| normalize_domain(&d))
            .collect();
        let has_custom = !custom_set.is_empty();

        Self {
            enabled: AtomicBool::new(enabled),
            has_custom: AtomicBool::new(has_custom),
            custom_domains: RwLock::new(custom_set),
            total_blocked: AtomicU64::new(0),
            tab_blocked: RwLock::new(HashMap::new()),
            recent_blocked: RwLock::new(VecDeque::with_capacity(24)),
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::Relaxed);
    }

    pub fn add_custom_domain(&self, raw: &str) -> Option<String> {
        let domain = normalize_domain(raw)?;
        if let Ok(mut guard) = self.custom_domains.write() {
            guard.insert(domain.clone());
            self.has_custom.store(!guard.is_empty(), Ordering::Relaxed);
        }
        Some(domain)
    }

    pub fn remove_custom_domain(&self, raw: &str) -> bool {
        let Some(domain) = normalize_domain(raw) else {
            return false;
        };
        if let Ok(mut guard) = self.custom_domains.write() {
            let removed = guard.remove(&domain);
            self.has_custom.store(!guard.is_empty(), Ordering::Relaxed);
            return removed;
        }
        false
    }

    pub fn custom_domains_vec(&self) -> Vec<String> {
        let mut list: Vec<String> = self
            .custom_domains
            .read()
            .map(|g| g.iter().cloned().collect())
            .unwrap_or_default();
        list.sort();
        list
    }

    /// Lock-free hot path for checking whether a URL's host matches any blocked domain.
    /// Acquires zero locks when no custom domains are configured; uses non-blocking try_read otherwise.
    pub fn check_url(&self, raw_url: &str) -> Option<String> {
        if !self.is_enabled() {
            return None;
        }

        // Fast string host extraction (avoids heavy allocations on every subresource)
        let host = extract_host_fast(raw_url)?;
        if host.is_empty() || host == "localhost" {
            return None;
        }

        let static_set = default_blockset();

        // 1) Completely lock-free check against static default blocklist
        let mut candidate = host.as_str();
        loop {
            if static_set.contains(candidate) {
                return Some(candidate.to_string());
            }
            match candidate.find('.') {
                Some(dot_idx) => {
                    let rest = &candidate[dot_idx + 1..];
                    if !rest.contains('.') {
                        break;
                    }
                    candidate = rest;
                }
                None => break,
            }
        }

        // 2) Only touch RwLock if user actually added custom domains, and never block UI thread
        if self.has_custom.load(Ordering::Relaxed) {
            if let Ok(custom) = self.custom_domains.try_read() {
                let mut candidate = host.as_str();
                loop {
                    if custom.contains(candidate) {
                        return Some(candidate.to_string());
                    }
                    match candidate.find('.') {
                        Some(dot_idx) => {
                            let rest = &candidate[dot_idx + 1..];
                            if !rest.contains('.') {
                                break;
                            }
                            candidate = rest;
                        }
                        None => break,
                    }
                }
            }
        }

        None
    }

    /// Records a block hit using non-blocking try_write to guarantee the WebView2 UI thread never stalls.
    pub fn record_block(&self, tab_id: &str, domain: &str) -> (u64, u64) {
        let total = self.total_blocked.fetch_add(1, Ordering::Relaxed) + 1;
        let tab_count = if let Ok(mut map) = self.tab_blocked.try_write() {
            let entry = map.entry(tab_id.to_string()).or_insert(0);
            *entry += 1;
            *entry
        } else {
            0
        };

        if let Ok(mut recent) = self.recent_blocked.try_write() {
            if recent.front().map(|s| s.as_str()) != Some(domain) {
                recent.push_front(domain.to_string());
                while recent.len() > 20 {
                    recent.pop_back();
                }
            }
        }

        (tab_count, total)
    }

    pub fn reset_tab(&self, tab_id: &str) {
        if let Ok(mut map) = self.tab_blocked.try_write() {
            map.insert(tab_id.to_string(), 0);
        }
    }

    pub fn remove_tab(&self, tab_id: &str) {
        if let Ok(mut map) = self.tab_blocked.write() {
            map.remove(tab_id);
        }
    }

    pub fn stats(&self, tab_id: Option<&str>) -> AdblockStats {
        let tab_blocked = tab_id
            .and_then(|id| self.tab_blocked.read().ok().and_then(|m| m.get(id).copied()))
            .unwrap_or(0);
        let custom_domains = self.custom_domains_vec();
        let rule_count = default_blockset().len() + custom_domains.len();
        let recent_blocked = self
            .recent_blocked
            .read()
            .map(|q| q.iter().cloned().collect())
            .unwrap_or_default();

        AdblockStats {
            enabled: self.is_enabled(),
            total_blocked: self.total_blocked.load(Ordering::Relaxed),
            tab_blocked,
            rule_count,
            recent_blocked,
            custom_domains,
        }
    }
}

fn extract_host_fast(raw_url: &str) -> Option<String> {
    let after_scheme = raw_url.split_once("://")?.1;
    let authority = after_scheme
        .split(&['/', '?', '#'][..])
        .next()
        .unwrap_or("");
    // Strip userinfo if present (user:pass@host)
    let host_port = authority.rsplit_once('@').map(|(_, h)| h).unwrap_or(authority);
    // Strip port (ignore IPv6 bracketed hosts for domain blocklist)
    if host_port.starts_with('[') {
        return None;
    }
    let host = host_port.split(':').next().unwrap_or("");
    let clean = host.trim_end_matches('.').to_ascii_lowercase();
    if clean.contains('.') {
        Some(clean)
    } else {
        None
    }
}

fn normalize_domain(raw: &str) -> Option<String> {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.is_empty() {
        return None;
    }
    let host = if trimmed.contains("://") {
        extract_host_fast(&trimmed)?
    } else {
        trimmed
            .split('/')
            .next()
            .unwrap_or("")
            .split(':')
            .next()
            .unwrap_or("")
            .trim_matches('.')
            .to_string()
    };
    if host.contains('.') && host.len() >= 4 {
        Some(host)
    } else {
        None
    }
}
