// Lightweight TR / EN i18n dictionary for Velo Browser
window.VeloI18n = (() => {
  const STORAGE_KEY = "velo_lang";

  const DICT = {
    tr: {
      tabsAria: "Sekmeler",
      newTab: "Yeni Sekme",
      newTabTitle: "Yeni Sekme (Ctrl+T)",
      closeTab: "Sekmeyi Kapat",
      minimizeTitle: "Simge Durumuna Küçült",
      maximizeTitle: "Ekranı Kapla",
      closeWinTitle: "Kapat",

      backTitle: "Geri (Alt+Sol)",
      forwardTitle: "İleri (Alt+Sağ)",
      reloadTitle: "Yenile (Ctrl+R)",
      stopTitle: "Durdur (Esc)",
      homeTitle: "Başlangıç Sayfası",
      siteStatusTitle: "Bağlantı Durumu",
      omniboxPlaceholder: "Adres yazın, arama yapın veya !g, !yt, !w, !gh kullanın...",
      omniboxAria: "Adres ve Arama Çubuğu",
      bookmarkTitle: "Yer İmlerine Ekle / Kaldır (Ctrl+D)",
      shieldTitle: "Velo Kalkan (Reklam & Takipçi Engelleyici)",
      panelTitle: "Yer İmleri & Geçmiş (Ctrl+B)",

      newtabSubtitle: "Hafif, hızlı ve gizlilik odaklı tarayıcı",
      newtabSearchPlaceholder: "Web'de ara veya adres gir... (ör. !yt lofi, !gh tauri)",
      goAria: "Git",
      bookmarksHeading: "Yer İmleri",
      shieldFootActive: "Velo Kalkan aktif · {count} takipçi/reklam engellendi",
      shieldFootOff: "Velo Kalkan devre dışı",

      panelBookmarks: "Yer İmleri",
      panelHistory: "Geçmiş",
      panelShield: "Kalkan",
      closePanelTitle: "Paneli Kapat (Esc)",
      langToggleTitle: "Dili değiştir (TR / EN)",

      bookmarksFilterPlaceholder: "Yer imlerinde ara...",
      bookmarksEmpty: "Henüz yer imi yok.",
      historyFilterPlaceholder: "Geçmişte ara...",
      historyClear: "Temizle",
      historyEmpty: "Geçmiş boş.",
      deleteTitle: "Sil",
      removeTitle: "Kaldır",

      shieldCardTitle: "Reklam & Takipçi Kalkanı",
      shieldRuleCount: "{count} alan adı kuralı aktif",
      metricTab: "Bu sekme",
      metricTotal: "Oturum toplamı",
      searchEngineHeading: "Varsayılan Arama Motoru",
      engineDuckDuckGo: "DuckDuckGo (Gizlilik)",
      engineBrave: "Brave Search",
      engineStartpage: "Startpage",
      engineGoogle: "Google",
      customDomainHeading: "Özel Alan Adı Engelle",
      customDomainPlaceholder: "ör. tracker.example.com",
      addBtn: "Ekle",
      recentBlockedHeading: "Son Engellenenler",
      recentBlockedEmpty: "Henüz engellenen istek yok.",
    },
    en: {
      tabsAria: "Tabs",
      newTab: "New Tab",
      newTabTitle: "New Tab (Ctrl+T)",
      closeTab: "Close Tab",
      minimizeTitle: "Minimize",
      maximizeTitle: "Maximize / Restore",
      closeWinTitle: "Close",

      backTitle: "Back (Alt+Left)",
      forwardTitle: "Forward (Alt+Right)",
      reloadTitle: "Reload (Ctrl+R)",
      stopTitle: "Stop (Esc)",
      homeTitle: "Start Page",
      siteStatusTitle: "Connection Security",
      omniboxPlaceholder: "Enter URL, search, or use !g, !yt, !w, !gh...",
      omniboxAria: "Address and Search Bar",
      bookmarkTitle: "Add / Remove Bookmark (Ctrl+D)",
      shieldTitle: "Velo Shield (Ad & Tracker Blocker)",
      panelTitle: "Bookmarks & History (Ctrl+B)",

      newtabSubtitle: "Lightweight, fast, and privacy-focused browser",
      newtabSearchPlaceholder: "Search the web or enter a URL... (e.g. !yt lofi, !gh tauri)",
      goAria: "Go",
      bookmarksHeading: "Bookmarks",
      shieldFootActive: "Velo Shield active · {count} trackers/ads blocked",
      shieldFootOff: "Velo Shield disabled",

      panelBookmarks: "Bookmarks",
      panelHistory: "History",
      panelShield: "Shield",
      closePanelTitle: "Close Panel (Esc)",
      langToggleTitle: "Switch language (TR / EN)",

      bookmarksFilterPlaceholder: "Search bookmarks...",
      bookmarksEmpty: "No bookmarks yet.",
      historyFilterPlaceholder: "Search history...",
      historyClear: "Clear",
      historyEmpty: "History is empty.",
      deleteTitle: "Delete",
      removeTitle: "Remove",

      shieldCardTitle: "Ad & Tracker Shield",
      shieldRuleCount: "{count} domain rules active",
      metricTab: "This tab",
      metricTotal: "Session total",
      searchEngineHeading: "Default Search Engine",
      engineDuckDuckGo: "DuckDuckGo (Privacy)",
      engineBrave: "Brave Search",
      engineStartpage: "Startpage",
      engineGoogle: "Google",
      customDomainHeading: "Block Custom Domain",
      customDomainPlaceholder: "e.g. tracker.example.com",
      addBtn: "Add",
      recentBlockedHeading: "Recently Blocked",
      recentBlockedEmpty: "No blocked requests yet.",
    },
  };

  let currentLang = normalize(localStorage.getItem(STORAGE_KEY));

  function normalize(lang) {
    return lang === "en" ? "en" : "tr";
  }

  function getLang() {
    return currentLang;
  }

  function setLang(lang) {
    currentLang = normalize(lang);
    try {
      localStorage.setItem(STORAGE_KEY, currentLang);
    } catch {
      // ignore storage errors
    }
    document.documentElement.lang = currentLang;
    applyDom();
    return currentLang;
  }

  function t(key, vars = null) {
    const table = DICT[currentLang] || DICT.tr;
    let str = table[key] ?? DICT.tr[key] ?? key;
    if (vars) {
      for (const [k, v] of Object.entries(vars)) {
        str = str.replace(`{${k}}`, String(v));
      }
    }
    return str;
  }

  function applyDom() {
    document.querySelectorAll("[data-i18n]").forEach((node) => {
      node.textContent = t(node.dataset.i18n);
    });
    document.querySelectorAll("[data-i18n-placeholder]").forEach((node) => {
      node.placeholder = t(node.dataset.i18nPlaceholder);
    });
    document.querySelectorAll("[data-i18n-title]").forEach((node) => {
      node.title = t(node.dataset.i18nTitle);
    });
    document.querySelectorAll("[data-i18n-aria]").forEach((node) => {
      node.setAttribute("aria-label", t(node.dataset.i18nAria));
    });
  }

  return {
    DICT,
    getLang,
    setLang,
    t,
    applyDom,
  };
})();
