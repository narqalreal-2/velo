(() => {
  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;
  const { detectBang, resolveInput, getFeaturedBangs } = window.VeloBangs;
  const i18n = window.VeloI18n;
  const t = (key, vars) => i18n.t(key, vars);

  // ==================== STATE ====================
  let nextTabSeq = 1;
  const state = {
    tabs: [],
    activeTabId: null,
    bookmarks: [],
    history: [],
    settings: {
      searchEngine: "duckduckgo",
      adblockEnabled: true,
      customBlockedDomains: [],
      language: i18n.getLang(),
    },
    adblock: {
      enabled: true,
      totalBlocked: 0,
      tabBlocked: 0,
      ruleCount: 0,
      recentBlocked: [],
      customDomains: [],
    },
    panelOpen: false,
    panelTab: "bookmarks",
    progressTimer: null,
    progressValue: 0,
  };

  // ==================== DOM REFS ====================
  const el = {
    tabsStrip: document.getElementById("tabs-strip"),
    btnNewTab: document.getElementById("btn-new-tab"),
    tabbarDrag: document.getElementById("tabbar-drag"),
    winMin: document.getElementById("win-min"),
    winMax: document.getElementById("win-max"),
    winClose: document.getElementById("win-close"),

    btnBack: document.getElementById("btn-back"),
    btnForward: document.getElementById("btn-forward"),
    btnReload: document.getElementById("btn-reload"),
    iconReload: document.getElementById("icon-reload"),
    iconStop: document.getElementById("icon-stop"),
    btnHome: document.getElementById("btn-home"),

    omniboxForm: document.getElementById("omnibox-form"),
    omniboxInput: document.getElementById("omnibox-input"),
    bangPill: document.getElementById("bang-pill"),
    siteBadge: document.getElementById("site-badge"),
    iconGlobe: document.getElementById("icon-globe"),
    iconLock: document.getElementById("icon-lock"),
    btnBookmark: document.getElementById("btn-bookmark"),

    btnShield: document.getElementById("btn-shield"),
    shieldCount: document.getElementById("shield-count"),
    btnPanel: document.getElementById("btn-panel"),
    progressBar: document.getElementById("progress-bar"),

    newtabView: document.getElementById("newtab-view"),
    newtabForm: document.getElementById("newtab-search-form"),
    newtabInput: document.getElementById("newtab-search-input"),
    newtabBangPill: document.getElementById("newtab-bang-pill"),
    quickBangs: document.getElementById("quick-bangs"),
    newtabBmWrap: document.getElementById("newtab-bookmarks-wrap"),
    newtabBmGrid: document.getElementById("newtab-bookmarks-grid"),
    footShieldDot: document.getElementById("foot-shield-dot"),
    footShieldText: document.getElementById("foot-shield-text"),

    sidePanel: document.getElementById("side-panel"),
    btnLangToggle: document.getElementById("btn-lang-toggle"),
    btnClosePanel: document.getElementById("btn-close-panel"),
    panelTabs: document.querySelectorAll(".panel-tab"),
    panelBookmarks: document.getElementById("panel-bookmarks"),
    panelHistory: document.getElementById("panel-history"),
    panelShield: document.getElementById("panel-shield"),

    bookmarksFilter: document.getElementById("bookmarks-filter"),
    bookmarksList: document.getElementById("bookmarks-list"),
    historyFilter: document.getElementById("history-filter"),
    historyList: document.getElementById("history-list"),
    btnClearHistory: document.getElementById("btn-clear-history"),

    shieldToggle: document.getElementById("shield-toggle"),
    shieldRuleInfo: document.getElementById("shield-rule-info"),
    metricTabBlocked: document.getElementById("metric-tab-blocked"),
    metricTotalBlocked: document.getElementById("metric-total-blocked"),
    searchEngineSelect: document.getElementById("search-engine-select"),
    customDomainForm: document.getElementById("custom-domain-form"),
    customDomainInput: document.getElementById("custom-domain-input"),
    customDomainsList: document.getElementById("custom-domains-list"),
    recentBlockedList: document.getElementById("recent-blocked-list"),
  };

  // ==================== HELPERS ====================
  function getActiveTab() {
    return state.tabs.find((t) => t.id === state.activeTabId) || null;
  }

  function getTab(id) {
    return state.tabs.find((t) => t.id === id) || null;
  }

  function hostFromUrl(url) {
    try {
      return new URL(url).hostname.replace(/^www\./, "");
    } catch {
      return url;
    }
  }

  function faviconUrl(url) {
    try {
      const u = new URL(url);
      if (u.protocol === "http:" || u.protocol === "https:") {
        return `${u.origin}/favicon.ico`;
      }
    } catch {
      // ignore
    }
    return null;
  }

  function formatTime(ms) {
    try {
      const d = new Date(ms);
      const locale = i18n.getLang() === "en" ? "en-US" : "tr-TR";
      return d.toLocaleTimeString(locale, { hour: "2-digit", minute: "2-digit" });
    } catch {
      return "";
    }
  }

  function applyLanguage(lang, persistSettings = false) {
    const activeLang = i18n.setLang(lang);
    state.settings.language = activeLang;

    if (el.btnLangToggle) {
      el.btnLangToggle.querySelectorAll("[data-lang-opt]").forEach((span) => {
        span.classList.toggle("active", span.dataset.langOpt === activeLang);
      });
    }

    // Update default title on any open newtab tabs
    for (const tab of state.tabs) {
      if (tab.url === "velo://newtab") {
        tab.title = t("newTab");
      }
    }

    renderTabs();
    syncToolbarToActiveTab();
    renderBookmarks();
    renderHistory();
    renderShieldPanel();

    if (persistSettings) {
      invoke("update_settings", { settings: state.settings }).catch((err) =>
        console.error("save language err:", err)
      );
    }
  }

  function isBookmarked(url) {
    if (!url || url === "velo://newtab") return false;
    return state.bookmarks.some((b) => b.url === url);
  }

  // ==================== PROGRESS BAR ====================
  function startProgress() {
    clearInterval(state.progressTimer);
    state.progressValue = 0.14;
    el.progressBar.classList.add("loading");
    el.progressBar.style.transform = `scaleX(${state.progressValue})`;

    state.progressTimer = setInterval(() => {
      if (state.progressValue < 0.86) {
        const step = (0.88 - state.progressValue) * 0.16;
        state.progressValue = Math.min(0.86, state.progressValue + step);
        el.progressBar.style.transform = `scaleX(${state.progressValue})`;
      }
    }, 180);
  }

  function finishProgress() {
    clearInterval(state.progressTimer);
    state.progressTimer = null;
    state.progressValue = 1;
    el.progressBar.style.transform = "scaleX(1)";
    setTimeout(() => {
      const tab = getActiveTab();
      if (!tab || !tab.loading) {
        el.progressBar.classList.remove("loading");
        el.progressBar.style.transform = "scaleX(0)";
      }
    }, 220);
  }

  function resetProgress() {
    clearInterval(state.progressTimer);
    state.progressTimer = null;
    el.progressBar.classList.remove("loading");
    el.progressBar.style.transform = "scaleX(0)";
  }

  // ==================== TAB MANAGEMENT ====================
  async function createTab(initialUrl = "velo://newtab", activate = true) {
    const id = String(nextTabSeq++);
    const tab = {
      id,
      title: t("newTab"),
      url: "velo://newtab",
      loading: false,
      canGoBack: false,
      canGoForward: false,
      blockedCount: 0,
      hasWebview: false,
    };
    state.tabs.push(tab);

    if (activate) {
      await activateTab(id);
    } else {
      renderTabs();
    }

    if (initialUrl && initialUrl !== "velo://newtab") {
      await navigateTab(id, initialUrl);
    } else if (activate) {
      el.newtabInput.value = "";
      el.newtabBangPill.classList.add("hidden");
      setTimeout(() => el.omniboxInput.focus(), 20);
    }
    return tab;
  }

  async function activateTab(id) {
    const tab = getTab(id);
    if (!tab) return;
    state.activeTabId = id;

    if (tab.hasWebview && tab.url !== "velo://newtab") {
      await invoke("tab_activate", { tabId: id });
    } else {
      await invoke("tab_activate", { tabId: null });
    }

    renderTabs();
    syncToolbarToActiveTab();
    if (tab.loading) {
      startProgress();
    } else {
      resetProgress();
    }
    refreshAdblockStats();
  }

  async function navigateTab(id, rawInput) {
    const tab = getTab(id);
    if (!tab) return;

    const resolved = resolveInput(rawInput, state.settings.searchEngine);
    if (resolved.type === "newtab") {
      tab.url = "velo://newtab";
      tab.title = t("newTab");
      tab.loading = false;
      tab.canGoBack = false;
      tab.canGoForward = false;
      tab.blockedCount = 0;
      if (tab.hasWebview) {
        await invoke("tab_close", { tabId: id });
        tab.hasWebview = false;
      }
      if (state.activeTabId === id) {
        await invoke("tab_activate", { tabId: null });
        resetProgress();
      }
      renderTabs();
      syncToolbarToActiveTab();
      return;
    }

    tab.url = resolved.url;
    tab.title = hostFromUrl(resolved.url);
    tab.loading = true;
    tab.blockedCount = 0;
    tab.hasWebview = true;

    if (state.activeTabId === id) {
      startProgress();
    }
    renderTabs();
    syncToolbarToActiveTab();

    try {
      await invoke("tab_navigate", { tabId: id, url: resolved.url });
    } catch (err) {
      console.error("Navigate error:", err);
      tab.loading = false;
      if (state.activeTabId === id) finishProgress();
      renderTabs();
      syncToolbarToActiveTab();
    }
  }

  async function closeTab(id) {
    const idx = state.tabs.findIndex((t) => t.id === id);
    if (idx === -1) return;

    const [removed] = state.tabs.splice(idx, 1);
    if (removed.hasWebview) {
      await invoke("tab_close", { tabId: id });
    }

    if (state.tabs.length === 0) {
      await createTab("velo://newtab", true);
      return;
    }

    if (state.activeTabId === id) {
      const nextIdx = Math.min(idx, state.tabs.length - 1);
      await activateTab(state.tabs[nextIdx].id);
    } else {
      renderTabs();
    }
  }

  // ==================== RENDERING ====================
  function renderTabs() {
    el.tabsStrip.innerHTML = "";
    for (const tab of state.tabs) {
      const btn = document.createElement("div");
      btn.className = `tab-item${tab.id === state.activeTabId ? " active" : ""}`;
      btn.role = "tab";
      btn.title = tab.url === "velo://newtab" ? t("newTab") : `${tab.title}\n${tab.url}`;

      const iconWrap = document.createElement("span");
      iconWrap.className = "tab-icon";
      if (tab.loading) {
        const sp = document.createElement("span");
        sp.className = "tab-spinner";
        iconWrap.appendChild(sp);
      } else {
        const fav = faviconUrl(tab.url);
        if (fav) {
          const img = document.createElement("img");
          img.className = "tab-favicon";
          img.src = fav;
          img.alt = "";
          img.onerror = () => {
            iconWrap.innerHTML = `<svg viewBox="0 0 16 16" width="13" height="13" fill="none"><circle cx="8" cy="8" r="5" stroke="currentColor" stroke-width="1.3"/></svg>`;
          };
          iconWrap.appendChild(img);
        } else {
          iconWrap.innerHTML = `<svg viewBox="0 0 16 16" width="13" height="13" fill="none"><path d="M4 5.2L8 12l4-6.8" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
        }
      }

      const titleSpan = document.createElement("span");
      titleSpan.className = "tab-title";
      titleSpan.textContent = tab.title || t("newTab");

      const closeBtn = document.createElement("button");
      closeBtn.className = "tab-close";
      closeBtn.title = t("closeTab");
      closeBtn.innerHTML = `<svg viewBox="0 0 12 12" width="9" height="9"><path d="M2.8 2.8l6.4 6.4M9.2 2.8l-6.4 6.4" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/></svg>`;
      closeBtn.addEventListener("click", (e) => {
        e.stopPropagation();
        closeTab(tab.id);
      });

      btn.addEventListener("click", () => activateTab(tab.id));
      btn.addEventListener("auxclick", (e) => {
        if (e.button === 1) {
          e.preventDefault();
          closeTab(tab.id);
        }
      });

      btn.append(iconWrap, titleSpan, closeBtn);
      el.tabsStrip.appendChild(btn);
    }
  }

  function syncToolbarToActiveTab() {
    const tab = getActiveTab();
    if (!tab) return;

    const isNewtab = tab.url === "velo://newtab";
    el.newtabView.classList.toggle("hidden", !isNewtab);

    // Only overwrite omnibox when user isn't actively typing
    if (document.activeElement !== el.omniboxInput) {
      el.omniboxInput.value = isNewtab ? "" : tab.url;
      updateBangPill(el.omniboxInput.value, el.bangPill);
    }

    el.btnBack.disabled = !tab.canGoBack;
    el.btnForward.disabled = !tab.canGoForward;
    el.btnReload.disabled = isNewtab;
    el.iconReload.classList.toggle("hidden", tab.loading);
    el.iconStop.classList.toggle("hidden", !tab.loading);
    el.btnReload.title = tab.loading ? t("stopTitle") : t("reloadTitle");

    const isHttps = tab.url.startsWith("https://");
    el.siteBadge.classList.toggle("secure", isHttps);
    el.iconLock.classList.toggle("hidden", !isHttps);
    el.iconGlobe.classList.toggle("hidden", isHttps);

    el.btnBookmark.classList.toggle("bookmarked", isBookmarked(tab.url));
    el.btnBookmark.disabled = isNewtab;

    updateShieldBadge(tab.blockedCount || 0);
  }

  function updateBangPill(text, pillEl) {
    const match = detectBang(text);
    if (match) {
      pillEl.textContent = match.bang.name;
      pillEl.classList.remove("hidden");
    } else {
      pillEl.classList.add("hidden");
    }
  }

  function updateShieldBadge(count) {
    const enabled = state.adblock.enabled;
    el.btnShield.classList.toggle("shield-off", !enabled);
    if (enabled && count > 0) {
      el.shieldCount.textContent = count > 99 ? "99+" : String(count);
      el.shieldCount.classList.remove("hidden");
    } else {
      el.shieldCount.classList.add("hidden");
    }

    el.footShieldDot.classList.toggle("off", !enabled);
    el.footShieldText.textContent = enabled
      ? t("shieldFootActive", { count: state.adblock.totalBlocked })
      : t("shieldFootOff");
  }

  function renderQuickBangs() {
    el.quickBangs.innerHTML = "";
    for (const b of getFeaturedBangs()) {
      const chip = document.createElement("button");
      chip.type = "button";
      chip.className = "bang-chip";
      chip.innerHTML = `<code>${b.key}</code><span>${b.name}</span>`;
      chip.addEventListener("click", () => {
        el.newtabInput.value = `${b.key} `;
        updateBangPill(el.newtabInput.value, el.newtabBangPill);
        el.newtabInput.focus();
      });
      el.quickBangs.appendChild(chip);
    }
  }

  function renderBookmarks() {
    // 1. Newtab quick grid (up to 8 bookmarks)
    if (state.bookmarks.length === 0) {
      el.newtabBmWrap.classList.add("hidden");
    } else {
      el.newtabBmWrap.classList.remove("hidden");
      el.newtabBmGrid.innerHTML = "";
      for (const bm of state.bookmarks.slice(0, 8)) {
        const card = document.createElement("button");
        card.type = "button";
        card.className = "bm-card";
        card.title = bm.url;
        card.innerHTML = `
          <div class="bm-card-title"></div>
          <div class="bm-card-host"></div>
        `;
        card.querySelector(".bm-card-title").textContent = bm.title;
        card.querySelector(".bm-card-host").textContent = hostFromUrl(bm.url);
        card.addEventListener("click", () => {
          const tab = getActiveTab();
          if (tab) navigateTab(tab.id, bm.url);
        });
        el.newtabBmGrid.appendChild(card);
      }
    }

    // 2. Side panel bookmarks list
    const q = (el.bookmarksFilter.value || "").trim().toLowerCase();
    const filtered = q
      ? state.bookmarks.filter(
          (b) =>
            b.title.toLowerCase().includes(q) || b.url.toLowerCase().includes(q)
        )
      : state.bookmarks;

    el.bookmarksList.innerHTML = "";
    if (filtered.length === 0) {
      el.bookmarksList.innerHTML = `<div class="empty-state">${t("bookmarksEmpty")}</div>`;
      return;
    }

    for (const bm of filtered) {
      const row = document.createElement("div");
      row.className = "list-row";
      row.innerHTML = `
        <div class="list-row-main">
          <div class="list-row-title"></div>
          <div class="list-row-sub"></div>
        </div>
        <button class="row-del" title="${t("deleteTitle")}">✕</button>
      `;
      row.querySelector(".list-row-title").textContent = bm.title;
      row.querySelector(".list-row-sub").textContent = hostFromUrl(bm.url);
      row.addEventListener("click", () => {
        const tab = getActiveTab();
        if (tab) navigateTab(tab.id, bm.url);
      });
      row.querySelector(".row-del").addEventListener("click", async (e) => {
        e.stopPropagation();
        state.bookmarks = await invoke("remove_bookmark", { url: bm.url });
        renderBookmarks();
        syncToolbarToActiveTab();
      });
      el.bookmarksList.appendChild(row);
    }
  }

  function renderHistory() {
    const q = (el.historyFilter.value || "").trim().toLowerCase();
    const filtered = q
      ? state.history.filter(
          (h) =>
            h.title.toLowerCase().includes(q) || h.url.toLowerCase().includes(q)
        )
      : state.history;

    el.historyList.innerHTML = "";
    if (filtered.length === 0) {
      el.historyList.innerHTML = `<div class="empty-state">${t("historyEmpty")}</div>`;
      return;
    }

    for (const item of filtered.slice(0, 150)) {
      const row = document.createElement("div");
      row.className = "list-row";
      row.innerHTML = `
        <div class="list-row-main">
          <div class="list-row-title"></div>
          <div class="list-row-sub"></div>
        </div>
        <button class="row-del" title="${t("deleteTitle")}">✕</button>
      `;
      row.querySelector(".list-row-title").textContent = item.title || hostFromUrl(item.url);
      row.querySelector(".list-row-sub").textContent = `${hostFromUrl(item.url)} · ${formatTime(item.visitedAt)}`;
      row.addEventListener("click", () => {
        const tab = getActiveTab();
        if (tab) navigateTab(tab.id, item.url);
      });
      row.querySelector(".row-del").addEventListener("click", async (e) => {
        e.stopPropagation();
        state.history = await invoke("delete_history_item", { url: item.url });
        renderHistory();
      });
      el.historyList.appendChild(row);
    }
  }

  function renderShieldPanel() {
    const s = state.adblock;
    el.shieldToggle.checked = s.enabled;
    el.shieldRuleInfo.textContent = t("shieldRuleCount", { count: s.ruleCount });
    el.metricTabBlocked.textContent = String(s.tabBlocked);
    el.metricTotalBlocked.textContent = String(s.totalBlocked);
    el.searchEngineSelect.value = state.settings.searchEngine || "duckduckgo";

    el.customDomainsList.innerHTML = "";
    for (const domain of s.customDomains || []) {
      const chip = document.createElement("span");
      chip.className = "domain-chip";
      chip.innerHTML = `<span></span><button type="button" title="${t("removeTitle")}">×</button>`;
      chip.querySelector("span").textContent = domain;
      chip.querySelector("button").addEventListener("click", async () => {
        state.adblock = await invoke("remove_custom_block_domain", { domain });
        renderShieldPanel();
      });
      el.customDomainsList.appendChild(chip);
    }

    el.recentBlockedList.innerHTML = "";
    if (!s.recentBlocked || s.recentBlocked.length === 0) {
      el.recentBlockedList.innerHTML = `<div class="empty-state">${t("recentBlockedEmpty")}</div>`;
    } else {
      for (const host of s.recentBlocked) {
        const row = document.createElement("div");
        row.className = "blocked-host";
        row.textContent = host;
        el.recentBlockedList.appendChild(row);
      }
    }
  }

  // ==================== SIDE PANEL ====================
  async function setPanelState(open, tabName = null) {
    if (tabName) state.panelTab = tabName;
    state.panelOpen = open;

    el.sidePanel.classList.toggle("hidden", !open);
    el.btnPanel.classList.toggle("active", open && state.panelTab !== "shield");
    el.btnShield.classList.toggle("active", open && state.panelTab === "shield");

    el.panelTabs.forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.panel === state.panelTab);
    });
    el.panelBookmarks.classList.toggle("hidden", state.panelTab !== "bookmarks");
    el.panelHistory.classList.toggle("hidden", state.panelTab !== "history");
    el.panelShield.classList.toggle("hidden", state.panelTab !== "shield");

    await invoke("set_side_panel", { width: open ? 320 : 0 });

    if (open) {
      if (state.panelTab === "bookmarks") {
        state.bookmarks = await invoke("get_bookmarks");
        renderBookmarks();
      } else if (state.panelTab === "history") {
        state.history = await invoke("get_history");
        renderHistory();
      } else if (state.panelTab === "shield") {
        await refreshAdblockStats();
      }
    }
  }

  async function refreshAdblockStats() {
    const tab = getActiveTab();
    state.adblock = await invoke("get_adblock_stats", {
      tabId: tab && tab.hasWebview ? tab.id : null,
    });
    if (tab) {
      tab.blockedCount = state.adblock.tabBlocked;
    }
    updateShieldBadge(tab ? tab.blockedCount : 0);
    if (state.panelOpen && state.panelTab === "shield") {
      renderShieldPanel();
    }
  }

  // ==================== EVENT WIRING ====================
  function bindEvents() {
    // Window dragging & controls
    document.querySelectorAll(".drag-region").forEach((region) => {
      region.addEventListener("mousedown", (e) => {
        if (e.target !== region && !region.contains(e.target)) return;
        if (e.button === 0 && e.detail === 1) {
          invoke("window_start_drag").catch((err) => console.error("drag err:", err));
        }
      });
      region.addEventListener("dblclick", (e) => {
        e.stopPropagation();
        invoke("window_toggle_maximize").catch((err) => console.error("max err:", err));
      });
    });

    el.winMin.addEventListener("click", (e) => {
      e.stopPropagation();
      invoke("window_minimize").catch((err) => console.error("minimize err:", err));
    });
    el.winMax.addEventListener("click", (e) => {
      e.stopPropagation();
      invoke("window_toggle_maximize").catch((err) => console.error("maximize err:", err));
    });
    el.winClose.addEventListener("click", (e) => {
      e.stopPropagation();
      invoke("window_close").catch((err) => console.error("close err:", err));
    });

    // Tab controls
    el.btnNewTab.addEventListener("click", () => createTab("velo://newtab", true));

    // Navigation buttons
    el.btnBack.addEventListener("click", () => {
      const tab = getActiveTab();
      if (tab && tab.hasWebview) invoke("tab_go_back", { tabId: tab.id });
    });

    el.btnForward.addEventListener("click", () => {
      const tab = getActiveTab();
      if (tab && tab.hasWebview) invoke("tab_go_forward", { tabId: tab.id });
    });

    el.btnReload.addEventListener("click", () => {
      const tab = getActiveTab();
      if (!tab || !tab.hasWebview) return;
      if (tab.loading) {
        invoke("tab_stop", { tabId: tab.id });
        tab.loading = false;
        finishProgress();
        renderTabs();
        syncToolbarToActiveTab();
      } else {
        tab.loading = true;
        startProgress();
        renderTabs();
        syncToolbarToActiveTab();
        invoke("tab_reload", { tabId: tab.id });
      }
    });

    el.btnHome.addEventListener("click", () => {
      const tab = getActiveTab();
      if (tab) navigateTab(tab.id, "velo://newtab");
    });

    // Omnibox
    el.omniboxInput.addEventListener("focus", () => {
      el.omniboxInput.select();
    });

    el.omniboxInput.addEventListener("input", () => {
      updateBangPill(el.omniboxInput.value, el.bangPill);
    });

    el.omniboxForm.addEventListener("submit", (e) => {
      e.preventDefault();
      const tab = getActiveTab();
      if (!tab) return;
      const val = el.omniboxInput.value;
      el.omniboxInput.blur();
      navigateTab(tab.id, val);
    });

    // New Tab search input
    el.newtabInput.addEventListener("input", () => {
      updateBangPill(el.newtabInput.value, el.newtabBangPill);
    });

    el.newtabForm.addEventListener("submit", (e) => {
      e.preventDefault();
      const tab = getActiveTab();
      if (!tab || !el.newtabInput.value.trim()) return;
      navigateTab(tab.id, el.newtabInput.value);
    });

    // Bookmark star
    el.btnBookmark.addEventListener("click", async () => {
      const tab = getActiveTab();
      if (!tab || tab.url === "velo://newtab") return;
      const res = await invoke("toggle_bookmark", {
        title: tab.title || hostFromUrl(tab.url),
        url: tab.url,
      });
      state.bookmarks = res.bookmarks;
      renderBookmarks();
      syncToolbarToActiveTab();
    });

    // Shield & Panel buttons
    el.btnShield.addEventListener("click", () => {
      if (state.panelOpen && state.panelTab === "shield") {
        setPanelState(false);
      } else {
        setPanelState(true, "shield");
      }
    });

    el.btnPanel.addEventListener("click", () => {
      if (state.panelOpen && state.panelTab !== "shield") {
        setPanelState(false);
      } else {
        setPanelState(true, state.panelTab === "shield" ? "bookmarks" : state.panelTab);
      }
    });

    el.btnClosePanel.addEventListener("click", () => setPanelState(false));

    if (el.btnLangToggle) {
      el.btnLangToggle.addEventListener("click", () => {
        const nextLang = i18n.getLang() === "tr" ? "en" : "tr";
        applyLanguage(nextLang, true);
      });
    }

    el.panelTabs.forEach((btn) => {
      btn.addEventListener("click", () => setPanelState(true, btn.dataset.panel));
    });

    el.bookmarksFilter.addEventListener("input", renderBookmarks);
    el.historyFilter.addEventListener("input", renderHistory);

    el.btnClearHistory.addEventListener("click", async () => {
      await invoke("clear_history");
      state.history = [];
      renderHistory();
    });

    el.shieldToggle.addEventListener("change", async () => {
      state.adblock = await invoke("set_adblock_enabled", {
        enabled: el.shieldToggle.checked,
      });
      state.settings.adblockEnabled = state.adblock.enabled;
      const tab = getActiveTab();
      updateShieldBadge(tab ? tab.blockedCount : 0);
      renderShieldPanel();
    });

    el.searchEngineSelect.addEventListener("change", async () => {
      state.settings.searchEngine = el.searchEngineSelect.value;
      state.settings = await invoke("update_settings", { settings: state.settings });
    });

    el.customDomainForm.addEventListener("submit", async (e) => {
      e.preventDefault();
      const domain = el.customDomainInput.value.trim();
      if (!domain) return;
      try {
        state.adblock = await invoke("add_custom_block_domain", { domain });
        el.customDomainInput.value = "";
        renderShieldPanel();
      } catch (err) {
        el.customDomainInput.placeholder = String(err);
      }
    });

    // Central shortcut dispatcher (used by both native WebView2 AcceleratorKeyPressed and JS keydown)
    let lastShortcutKey = "";
    let lastShortcutTs = 0;

    function runShortcut(action) {
      const now = Date.now();
      if (action === lastShortcutKey && now - lastShortcutTs < 80) {
        return;
      }
      lastShortcutKey = action;
      lastShortcutTs = now;

      switch (action) {
        case "new-tab":
          createTab("velo://newtab", true);
          break;
        case "close-tab":
          if (state.activeTabId) closeTab(state.activeTabId);
          break;
        case "focus-omnibox":
          setTimeout(() => {
            el.omniboxInput.focus();
            el.omniboxInput.select();
          }, 10);
          break;
        case "reload":
          el.btnReload.click();
          break;
        case "toggle-bookmark":
          el.btnBookmark.click();
          break;
        case "toggle-bookmarks":
          setPanelState(!(state.panelOpen && state.panelTab === "bookmarks"), "bookmarks");
          break;
        case "toggle-history":
          setPanelState(!(state.panelOpen && state.panelTab === "history"), "history");
          break;
        case "go-back":
          el.btnBack.click();
          break;
        case "go-forward":
          el.btnForward.click();
          break;
        case "next-tab":
        case "prev-tab":
          if (state.tabs.length > 1) {
            const idx = state.tabs.findIndex((t) => t.id === state.activeTabId);
            const next =
              action === "prev-tab"
                ? (idx - 1 + state.tabs.length) % state.tabs.length
                : (idx + 1) % state.tabs.length;
            activateTab(state.tabs[next].id);
          }
          break;
        default:
          break;
      }
    }

    window.__veloRunShortcut = runShortcut;

    // JS keydown fallback (Escape + non-Windows platforms)
    window.addEventListener("keydown", (e) => {
      const ctrl = e.ctrlKey || e.metaKey;
      const key = e.key.toLowerCase();

      if (ctrl && key === "t") {
        e.preventDefault();
        runShortcut("new-tab");
      } else if (ctrl && key === "w") {
        e.preventDefault();
        runShortcut("close-tab");
      } else if ((ctrl && key === "l") || (e.altKey && key === "d")) {
        e.preventDefault();
        runShortcut("focus-omnibox");
      } else if ((ctrl && key === "r") || e.key === "F5") {
        e.preventDefault();
        runShortcut("reload");
      } else if (ctrl && key === "d") {
        e.preventDefault();
        runShortcut("toggle-bookmark");
      } else if (ctrl && key === "b") {
        e.preventDefault();
        runShortcut("toggle-bookmarks");
      } else if (ctrl && key === "h") {
        e.preventDefault();
        runShortcut("toggle-history");
      } else if (e.altKey && e.key === "ArrowLeft") {
        e.preventDefault();
        runShortcut("go-back");
      } else if (e.altKey && e.key === "ArrowRight") {
        e.preventDefault();
        runShortcut("go-forward");
      } else if (e.key === "Escape") {
        if (state.panelOpen) {
          setPanelState(false);
        } else if (document.activeElement === el.omniboxInput) {
          el.omniboxInput.blur();
          syncToolbarToActiveTab();
        }
      } else if (ctrl && e.key === "Tab") {
        e.preventDefault();
        runShortcut(e.shiftKey ? "prev-tab" : "next-tab");
      }
    });
  }

  // ==================== BACKEND EVENTS ====================
  async function bindTauriEvents() {
    await listen("tab:load", ({ payload }) => {
      const tab = getTab(payload.tabId);
      if (!tab) return;
      if (payload.url) tab.url = payload.url;
      if (payload.event === "started") {
        tab.loading = true;
        tab.blockedCount = 0;
        if (tab.id === state.activeTabId) startProgress();
      } else if (payload.event === "finished") {
        tab.loading = false;
        if (tab.id === state.activeTabId) finishProgress();
        if (state.panelOpen && state.panelTab === "history") {
          invoke("get_history").then((h) => {
            state.history = h;
            renderHistory();
          });
        }
      }
      renderTabs();
      if (tab.id === state.activeTabId) syncToolbarToActiveTab();
    });

    await listen("tab:title", ({ payload }) => {
      const tab = getTab(payload.tabId);
      if (!tab) return;
      tab.title = payload.title || hostFromUrl(tab.url);
      renderTabs();
    });

    await listen("tab:nav_state", ({ payload }) => {
      const tab = getTab(payload.tabId);
      if (!tab) return;
      if (payload.url) tab.url = payload.url;
      tab.canGoBack = Boolean(payload.canGoBack);
      tab.canGoForward = Boolean(payload.canGoForward);
      if (tab.id === state.activeTabId) syncToolbarToActiveTab();
    });

    await listen("tab:new_window", ({ payload }) => {
      if (payload && payload.url) {
        createTab(payload.url, true);
      }
    });

    await listen("shortcut:action", ({ payload }) => {
      if (payload && payload.action && window.__veloRunShortcut) {
        window.__veloRunShortcut(payload.action);
      }
    });

    await listen("adblock:hit", ({ payload }) => {
      const tab = getTab(payload.tabId);
      if (tab) tab.blockedCount = payload.tabBlocked;
      state.adblock.totalBlocked = payload.totalBlocked;
      if (payload.tabId === state.activeTabId) {
        state.adblock.tabBlocked = payload.tabBlocked;
        updateShieldBadge(payload.tabBlocked);
      }
      if (state.panelOpen && state.panelTab === "shield") {
        refreshAdblockStats();
      }
    });
  }

  // ==================== BOOTSTRAP ====================
  async function init() {
    renderQuickBangs();
    bindEvents();
    await bindTauriEvents();

    const [bookmarks, history, settings, adblock] = await Promise.all([
      invoke("get_bookmarks"),
      invoke("get_history"),
      invoke("get_settings"),
      invoke("get_adblock_stats", { tabId: null }),
    ]);

    state.bookmarks = bookmarks || [];
    state.history = history || [];
    state.settings = { ...state.settings, ...(settings || {}) };
    state.adblock = adblock || state.adblock;

    const initialLang = state.settings.language || i18n.getLang() || "tr";
    applyLanguage(initialLang, false);

    await createTab("velo://newtab", true);
  }

  init();
})();
