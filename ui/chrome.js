(() => {
  function send(payload) {
    if (typeof window.veloSend === "function") {
      window.veloSend(JSON.stringify(payload));
    }
  }

  const I18N = {
    tr: {
      newTab: "Yeni Sekme",
      newTabTitle: "Yeni Sekme (Ctrl+T)",
      closeTab: "Sekmeyi Kapat",
      back: "Geri (Alt+Sol)",
      forward: "İleri (Alt+Sağ)",
      reload: "Yenile (Ctrl+R)",
      stop: "Durdur (Esc)",
      downloads: "İndirmeler (Ctrl+J)",
      menu: "Menü",
      omniboxPlaceholder: "Ara veya adres gir...",
      newtabPlaceholder: "Web'de ara veya bir adres yaz...",
    },
    en: {
      newTab: "New Tab",
      newTabTitle: "New Tab (Ctrl+T)",
      closeTab: "Close Tab",
      back: "Back (Alt+Left)",
      forward: "Forward (Alt+Right)",
      reload: "Reload (Ctrl+R)",
      stop: "Stop (Esc)",
      downloads: "Downloads (Ctrl+J)",
      menu: "Menu",
      omniboxPlaceholder: "Search or enter address...",
      newtabPlaceholder: "Search the web or type an address...",
    },
  };

  let state = {
    tabs: [],
    activeTabId: 1,
    openPopup: null,
    downloads: [],
    settings: { searchEngine: "duckduckgo", language: "tr" },
  };
  let progressTimer = null;
  let progressVal = 0;
  let hadCompletedUnseen = false;
  let lastCompletedCount = 0;

  const el = {
    tabsStrip: document.getElementById("tabs-strip"),
    btnNewTab: document.getElementById("btn-new-tab"),
    btnBack: document.getElementById("btn-back"),
    btnForward: document.getElementById("btn-forward"),
    btnReload: document.getElementById("btn-reload"),
    icoReload: document.getElementById("ico-reload"),
    icoStop: document.getElementById("ico-stop"),
    omniboxForm: document.getElementById("omnibox-form"),
    omniboxInput: document.getElementById("omnibox-input"),
    siteLock: document.getElementById("site-lock"),
    icoSearch: document.getElementById("ico-search"),
    icoLock: document.getElementById("ico-lock"),
    btnDownloads: document.getElementById("btn-downloads"),
    dlProgressTrack: document.getElementById("dl-progress-track"),
    dlProgressFill: document.getElementById("dl-progress-fill"),
    dlDot: document.getElementById("dl-dot"),
    btnMenu: document.getElementById("btn-menu"),
    loadBar: document.getElementById("load-bar"),
    newtab: document.getElementById("newtab"),
    newtabForm: document.getElementById("newtab-form"),
    newtabInput: document.getElementById("newtab-input"),
  };

  function tr(key) {
    const lang = state.settings?.language === "en" ? "en" : "tr";
    return (I18N[lang] && I18N[lang][key]) || I18N.tr[key] || key;
  }

  function activeTab() {
    return state.tabs.find((t) => t.id === state.activeTabId) || null;
  }

  function syncProgress(isLoading) {
    if (isLoading) {
      if (!progressTimer) {
        progressVal = 18;
        el.loadBar.classList.add("loading");
        el.loadBar.style.width = `${progressVal}%`;
        progressTimer = setInterval(() => {
          if (progressVal < 86) {
            progressVal = Math.min(86, progressVal + (88 - progressVal) * 0.18);
            el.loadBar.style.width = `${progressVal}%`;
          }
        }, 160);
      }
    } else if (progressTimer) {
      clearInterval(progressTimer);
      progressTimer = null;
      el.loadBar.style.width = "100%";
      setTimeout(() => {
        el.loadBar.classList.remove("loading");
        el.loadBar.style.width = "0%";
      }, 200);
    }
  }

  function render() {
    // Localization
    el.btnNewTab.title = tr("newTabTitle");
    el.btnBack.title = tr("back");
    el.btnForward.title = tr("forward");
    el.btnDownloads.title = tr("downloads");
    el.btnMenu.title = tr("menu");
    el.omniboxInput.placeholder = tr("omniboxPlaceholder");
    el.newtabInput.placeholder = tr("newtabPlaceholder");

    // Tabs
    el.tabsStrip.innerHTML = "";
    for (const tab of state.tabs) {
      const node = document.createElement("div");
      node.className = `tab${tab.id === state.activeTabId ? " active" : ""}`;
      node.title = tab.url === "velo://newtab" ? tr("newTab") : `${tab.title}\n${tab.url}`;

      const indicator = document.createElement("span");
      indicator.className = tab.loading ? "tab-spin" : "tab-dot";

      const title = document.createElement("span");
      title.className = "tab-title";
      title.textContent = tab.title || tr("newTab");

      const close = document.createElement("button");
      close.type = "button";
      close.className = "tab-close";
      close.title = tr("closeTab");
      close.textContent = "×";
      close.addEventListener("click", (e) => {
        e.stopPropagation();
        send({ type: "closeTab", tabId: tab.id });
      });

      node.addEventListener("click", () => {
        send({ type: "activateTab", tabId: tab.id });
      });

      node.append(indicator, title, close);
      el.tabsStrip.appendChild(node);
    }

    // Active tab toolbar state
    const cur = activeTab();
    const isNewtab = !cur || cur.url === "velo://newtab";
    el.newtab.classList.toggle("hidden", !isNewtab);

    if (cur) {
      el.btnBack.disabled = !cur.canGoBack;
      el.btnForward.disabled = !cur.canGoForward;
      el.btnReload.disabled = isNewtab;
      el.icoReload.classList.toggle("hidden", cur.loading);
      el.icoStop.classList.toggle("hidden", !cur.loading);
      el.btnReload.title = cur.loading ? tr("stop") : tr("reload");

      if (document.activeElement !== el.omniboxInput) {
        el.omniboxInput.value = isNewtab ? "" : cur.url;
      }

      const isHttps = cur.url.startsWith("https://");
      el.siteLock.classList.toggle("secure", isHttps);
      el.icoLock.classList.toggle("hidden", !isHttps);
      el.icoSearch.classList.toggle("hidden", isHttps);
      syncProgress(cur.loading);
    }

    // Downloads icon state & progress indicator
    const dls = state.downloads || [];
    const activeDls = dls.filter((d) => d.status === "downloading");
    const completedCount = dls.filter((d) => d.status === "completed").length;
    if (completedCount > lastCompletedCount && state.openPopup !== "downloads") {
      hadCompletedUnseen = true;
    }
    lastCompletedCount = completedCount;
    if (state.openPopup === "downloads") {
      hadCompletedUnseen = false;
    }

    el.btnDownloads.classList.toggle("active", state.openPopup === "downloads");
    el.btnDownloads.classList.toggle("downloading", activeDls.length > 0);
    el.btnMenu.classList.toggle("active", state.openPopup === "menu");

    if (activeDls.length > 0) {
      const avg = Math.round(
        activeDls.reduce((acc, d) => acc + (d.progress || 0), 0) / activeDls.length
      );
      el.dlProgressTrack.classList.remove("hidden");
      el.dlProgressFill.style.width = `${Math.max(10, avg)}%`;
      el.dlDot.classList.add("hidden");
    } else {
      el.dlProgressTrack.classList.add("hidden");
      el.dlDot.classList.toggle("hidden", !hadCompletedUnseen);
    }
  }

  window.__veloSync = (snapshot) => {
    state = snapshot;
    render();
  };

  // UI Events
  el.btnNewTab.addEventListener("click", () => send({ type: "newTab", url: null }));
  el.btnBack.addEventListener("click", () => send({ type: "back" }));
  el.btnForward.addEventListener("click", () => send({ type: "forward" }));
  el.btnReload.addEventListener("click", () => {
    const cur = activeTab();
    if (cur && cur.loading) {
      send({ type: "stop" });
    } else {
      send({ type: "reload" });
    }
  });

  el.btnDownloads.addEventListener("click", () => {
    hadCompletedUnseen = false;
    send({ type: "togglePopup", kind: "downloads" });
  });

  el.btnMenu.addEventListener("click", () => {
    send({ type: "togglePopup", kind: "menu" });
  });

  el.omniboxInput.addEventListener("focus", () => el.omniboxInput.select());
  el.omniboxForm.addEventListener("submit", (e) => {
    e.preventDefault();
    const val = el.omniboxInput.value;
    el.omniboxInput.blur();
    send({ type: "navigate", input: val });
  });

  el.newtabForm.addEventListener("submit", (e) => {
    e.preventDefault();
    const val = el.newtabInput.value.trim();
    if (!val) return;
    el.newtabInput.value = "";
    send({ type: "navigate", input: val });
  });

  // Keyboard shortcuts when chrome has focus
  window.addEventListener("keydown", (e) => {
    const ctrl = e.ctrlKey || e.metaKey;
    const k = e.key.toLowerCase();
    if (ctrl && k === "t") {
      e.preventDefault();
      send({ type: "newTab", url: null });
    } else if (ctrl && k === "w") {
      e.preventDefault();
      if (state.activeTabId) send({ type: "closeTab", tabId: state.activeTabId });
    } else if (ctrl && k === "l") {
      e.preventDefault();
      el.omniboxInput.focus();
      el.omniboxInput.select();
    } else if ((ctrl && k === "r") || e.key === "F5") {
      e.preventDefault();
      send({ type: "reload" });
    } else if (ctrl && k === "j") {
      e.preventDefault();
      send({ type: "togglePopup", kind: "downloads" });
    } else if (e.altKey && e.key === "ArrowLeft") {
      e.preventDefault();
      send({ type: "back" });
    } else if (e.altKey && e.key === "ArrowRight") {
      e.preventDefault();
      send({ type: "forward" });
    } else if (e.key === "Escape" && state.openPopup) {
      e.preventDefault();
      send({ type: "closePopup" });
    }
  });

  // Notify Rust that Chrome UI is mounted and ready for state sync
  send({ type: "ready" });
})();
