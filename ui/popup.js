(() => {
  function send(payload) {
    if (typeof window.veloSend === "function") {
      window.veloSend(JSON.stringify(payload));
    }
  }

  const I18N = {
    tr: {
      downloads: "İndirmeler",
      openFolder: "Klasörü Aç",
      clear: "Temizle",
      urlPlaceholder: "Doğrudan dosya URL'si yapıştır...",
      downloadBtn: "İndir",
      empty: "Henüz indirme yok.",
      downloading: "İndiriliyor",
      completed: "Tamamlandı",
      cancelled: "İptal edildi",
      error: "Hata",
      showInFolder: "Klasörde Göster",
      cancel: "İptal",
      newTab: "Yeni Sekme",
      searchEngine: "Arama Motoru",
      language: "Dil",
      quit: "Çıkış",
    },
    en: {
      downloads: "Downloads",
      openFolder: "Open Folder",
      clear: "Clear",
      urlPlaceholder: "Paste direct file URL...",
      downloadBtn: "Download",
      empty: "No downloads yet.",
      downloading: "Downloading",
      completed: "Completed",
      cancelled: "Cancelled",
      error: "Error",
      showInFolder: "Show in Folder",
      cancel: "Cancel",
      newTab: "New Tab",
      searchEngine: "Search Engine",
      language: "Language",
      quit: "Quit",
    },
  };

  let state = {
    openPopup: "downloads",
    downloads: [],
    downloadsDir: "",
    settings: { searchEngine: "duckduckgo", language: "tr" },
  };

  const el = {
    viewDownloads: document.getElementById("view-downloads"),
    viewMenu: document.getElementById("view-menu"),
    dlHeading: document.getElementById("dl-heading"),
    btnOpenDir: document.getElementById("btn-open-dir"),
    btnClearDl: document.getElementById("btn-clear-dl"),
    btnCloseDl: document.getElementById("btn-close-dl"),
    directDlForm: document.getElementById("direct-dl-form"),
    directDlInput: document.getElementById("direct-dl-input"),
    btnStartDl: document.getElementById("btn-start-dl"),
    dlList: document.getElementById("dl-list"),
    dlDirLabel: document.getElementById("dl-dir-label"),

    btnCloseMenu: document.getElementById("btn-close-menu"),
    mNewtab: document.getElementById("m-newtab"),
    mNewtabLbl: document.getElementById("m-newtab-lbl"),
    mDownloads: document.getElementById("m-downloads"),
    mDlLbl: document.getElementById("m-dl-lbl"),
    mEngineLbl: document.getElementById("m-engine-lbl"),
    mEngine: document.getElementById("m-engine"),
    mLangLbl: document.getElementById("m-lang-lbl"),
    mQuit: document.getElementById("m-quit"),
    mQuitLbl: document.getElementById("m-quit-lbl"),
  };

  function tr(key) {
    const lang = state.settings?.language === "en" ? "en" : "tr";
    return (I18N[lang] && I18N[lang][key]) || I18N.tr[key] || key;
  }

  function formatBytes(bytes) {
    if (!bytes || bytes <= 0) return "0 B";
    const units = ["B", "KB", "MB", "GB"];
    let idx = 0;
    let val = bytes;
    while (val >= 1024 && idx < units.length - 1) {
      val /= 1024;
      idx++;
    }
    return `${val.toFixed(idx === 0 ? 0 : 1)} ${units[idx]}`;
  }

  function renderDownloads() {
    el.dlHeading.textContent = tr("downloads");
    el.btnOpenDir.textContent = tr("openFolder");
    el.btnClearDl.textContent = tr("clear");
    el.directDlInput.placeholder = tr("urlPlaceholder");
    el.btnStartDl.textContent = tr("downloadBtn");
    el.dlDirLabel.textContent = state.downloadsDir || "";

    const items = state.downloads || [];
    el.dlList.innerHTML = "";
    if (items.length === 0) {
      const empty = document.createElement("div");
      empty.className = "dl-empty";
      empty.textContent = tr("empty");
      el.dlList.appendChild(empty);
      return;
    }

    for (const item of items) {
      const card = document.createElement("div");
      card.className = "dl-card";

      const top = document.createElement("div");
      top.className = "dl-top";

      const name = document.createElement("span");
      name.className = "dl-name";
      name.textContent = item.filename;
      name.title = item.filePath || item.filename;

      const pct = document.createElement("span");
      pct.className = "dl-pct";
      pct.textContent =
        item.status === "completed"
          ? "100%"
          : item.status === "downloading" && item.totalBytes
          ? `${item.progress}%`
          : "";

      top.append(name, pct);

      const track = document.createElement("div");
      track.className = "dl-bar-track";
      const fill = document.createElement("div");
      fill.className = `dl-bar-fill ${item.status}`;
      fill.style.width =
        item.status === "completed"
          ? "100%"
          : item.status === "downloading"
          ? `${item.totalBytes ? item.progress : 35}%`
          : `${item.progress || 0}%`;
      track.appendChild(fill);

      const meta = document.createElement("div");
      meta.className = "dl-meta";

      const sizeSpan = document.createElement("span");
      sizeSpan.textContent = item.totalBytes
        ? `${formatBytes(item.downloadedBytes)} / ${formatBytes(item.totalBytes)}`
        : formatBytes(item.downloadedBytes);

      const statusSpan = document.createElement("span");
      if (item.status === "downloading") {
        const speedText = item.speedBps > 0 ? `${formatBytes(item.speedBps)}/s · ` : "";
        statusSpan.textContent = `${speedText}${tr("downloading")}`;
      } else if (item.status === "completed") {
        statusSpan.className = "dl-status-done";
        statusSpan.textContent = tr("completed");
      } else if (item.status === "cancelled") {
        statusSpan.className = "dl-status-err";
        statusSpan.textContent = tr("cancelled");
      } else {
        statusSpan.className = "dl-status-err";
        statusSpan.textContent = tr("error");
        if (item.errorMessage) statusSpan.title = item.errorMessage;
      }

      meta.append(sizeSpan, statusSpan);
      card.append(top, track, meta);

      const actions = document.createElement("div");
      actions.className = "dl-actions";
      if (item.status === "downloading") {
        const cancelBtn = document.createElement("button");
        cancelBtn.type = "button";
        cancelBtn.className = "dl-action-btn cancel";
        cancelBtn.textContent = tr("cancel");
        cancelBtn.addEventListener("click", () => {
          send({ type: "cancelDownload", id: item.id });
        });
        actions.appendChild(cancelBtn);
        card.appendChild(actions);
      } else if (item.status === "completed") {
        const showBtn = document.createElement("button");
        showBtn.type = "button";
        showBtn.className = "dl-action-btn";
        showBtn.textContent = tr("showInFolder");
        showBtn.addEventListener("click", () => {
          send({ type: "showInFolder", id: item.id });
        });
        actions.appendChild(showBtn);
        card.appendChild(actions);
      }

      el.dlList.appendChild(card);
    }
  }

  function renderMenu() {
    el.mNewtabLbl.textContent = tr("newTab");
    el.mDlLbl.textContent = tr("downloads");
    el.mEngineLbl.textContent = tr("searchEngine");
    el.mLangLbl.textContent = tr("language");
    el.mQuitLbl.textContent = tr("quit");
    el.mEngine.value = state.settings?.searchEngine || "duckduckgo";

    const curLang = state.settings?.language === "en" ? "en" : "tr";
    document.querySelectorAll(".lang-pill").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.lang === curLang);
    });
  }

  function render() {
    const isMenu = state.openPopup === "menu";
    el.viewDownloads.classList.toggle("hidden", isMenu);
    el.viewMenu.classList.toggle("hidden", !isMenu);
    if (isMenu) {
      renderMenu();
    } else {
      renderDownloads();
    }
  }

  window.__veloPopupSync = (snapshot) => {
    state = snapshot;
    render();
  };

  // Downloads actions
  el.btnOpenDir.addEventListener("click", () => send({ type: "openDownloadsFolder" }));
  el.btnClearDl.addEventListener("click", () => send({ type: "clearDownloads" }));
  el.btnCloseDl.addEventListener("click", () => send({ type: "closePopup" }));
  el.directDlForm.addEventListener("submit", (e) => {
    e.preventDefault();
    const url = el.directDlInput.value.trim();
    if (!url) return;
    el.directDlInput.value = "";
    send({ type: "startDownload", url });
  });

  // Menu actions
  el.btnCloseMenu.addEventListener("click", () => send({ type: "closePopup" }));
  el.mNewtab.addEventListener("click", () => send({ type: "newTab", url: null }));
  el.mDownloads.addEventListener("click", () => send({ type: "togglePopup", kind: "downloads" }));
  el.mEngine.addEventListener("change", () =>
    send({ type: "setSearchEngine", engine: el.mEngine.value })
  );
  document.querySelectorAll(".lang-pill").forEach((btn) => {
    btn.addEventListener("click", () =>
      send({ type: "setLanguage", lang: btn.dataset.lang })
    );
  });
  el.mQuit.addEventListener("click", () => send({ type: "quit" }));

  window.addEventListener("keydown", (e) => {
    if (e.key === "Escape") send({ type: "closePopup" });
  });

  send({ type: "popupReady" });
})();
