(() => {
  const i18n = window.VeloWebI18n;

  // ==================== 1. MOBILE NAVBAR ====================
  const navToggle = document.getElementById("nav-toggle");
  const navMenu = document.getElementById("nav-menu");

  if (navToggle && navMenu) {
    navToggle.addEventListener("click", () => {
      const open = navMenu.classList.toggle("open");
      navToggle.setAttribute("aria-expanded", String(open));
    });

    navMenu.querySelectorAll("a").forEach((link) => {
      link.addEventListener("click", () => {
        navMenu.classList.remove("open");
        navToggle.setAttribute("aria-expanded", "false");
      });
    });
  }

  // ==================== 2. 4-LAYOUT FEATURE SWITCHER ====================
  const layoutPreview = document.getElementById("layout-preview");
  document.querySelectorAll(".layout-pill").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll(".layout-pill").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      if (layoutPreview) {
        layoutPreview.dataset.mode = btn.dataset.layout;
      }
    });
  });

  // ==================== 3. INTERACTIVE LOCAL !BANGS DEMO ====================
  const BANGS = {
    "!g": { name: "Google", url: "https://www.google.com/search?q={q}", home: "https://www.google.com/" },
    "!yt": { name: "YouTube", url: "https://www.youtube.com/results?search_query={q}", home: "https://www.youtube.com/" },
    "!w": { name: "Wikipedia", url: "https://en.wikipedia.org/w/index.php?search={q}", home: "https://en.wikipedia.org/" },
    "!wtr": { name: "Vikipedi TR", url: "https://tr.wikipedia.org/w/index.php?search={q}", home: "https://tr.wikipedia.org/" },
    "!gh": { name: "GitHub", url: "https://github.com/search?q={q}", home: "https://github.com/" },
    "!so": { name: "Stack Overflow", url: "https://stackoverflow.com/search?q={q}", home: "https://stackoverflow.com/" },
    "!ddg": { name: "DuckDuckGo", url: "https://duckduckgo.com/?q={q}", home: "https://duckduckgo.com/" },
    "!r": { name: "Reddit", url: "https://www.reddit.com/search/?q={q}", home: "https://www.reddit.com/" },
  };

  const bangInput = document.getElementById("demo-bang-input");
  const bangBadge = document.getElementById("demo-bang-badge");
  const bangOutput = document.getElementById("demo-bang-output");
  const bangCmdButtons = document.querySelectorAll(".bang-cmd");

  function resolveBangDemo(raw) {
    const trimmed = (raw || "").trim();
    if (!trimmed) {
      return { label: "DuckDuckGo", url: "https://duckduckgo.com/" };
    }

    const leading = trimmed.match(/^(![a-z0-9]+)(?:\s+(.*))?$/i);
    if (leading && BANGS[leading[1].toLowerCase()]) {
      const cfg = BANGS[leading[1].toLowerCase()];
      const q = (leading[2] || "").trim();
      return {
        label: cfg.name,
        url: q ? cfg.url.replace("{q}", encodeURIComponent(q)) : cfg.home,
      };
    }

    const trailing = trimmed.match(/^(.*?)\s+(![a-z0-9]+)$/i);
    if (trailing && BANGS[trailing[2].toLowerCase()]) {
      const cfg = BANGS[trailing[2].toLowerCase()];
      const q = trailing[1].trim();
      return {
        label: cfg.name,
        url: q ? cfg.url.replace("{q}", encodeURIComponent(q)) : cfg.home,
      };
    }

    return {
      label: "DuckDuckGo",
      url: `https://duckduckgo.com/?q=${encodeURIComponent(trimmed)}`,
    };
  }

  function updateBangDemo(val) {
    const res = resolveBangDemo(val);
    if (bangBadge) bangBadge.textContent = res.label;
    if (bangOutput) bangOutput.textContent = res.url;
  }

  if (bangInput) {
    bangInput.addEventListener("input", () => {
      bangCmdButtons.forEach((b) => b.classList.remove("active"));
      updateBangDemo(bangInput.value);
    });
  }

  bangCmdButtons.forEach((btn) => {
    btn.addEventListener("click", () => {
      bangCmdButtons.forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      const lang = i18n ? i18n.getLang() : "tr";
      const cmd =
        (lang === "en" ? btn.dataset.cmdEn : btn.dataset.cmdTr) ||
        btn.dataset.cmd ||
        "";
      if (bangInput) {
        bangInput.value = cmd;
        updateBangDemo(cmd);
      }
    });
  });

  // ==================== 3B. TR / EN LANGUAGE SWITCH ====================
  function syncBangExampleLanguage(lang) {
    const activeBtn = document.querySelector(".bang-cmd.active");
    if (activeBtn && bangInput) {
      const cmd =
        (lang === "en" ? activeBtn.dataset.cmdEn : activeBtn.dataset.cmdTr) ||
        activeBtn.dataset.cmd ||
        "";
      bangInput.value = cmd;
      updateBangDemo(cmd);
    }
  }

  if (i18n) {
    document.querySelectorAll("[data-lang-btn]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const lang = i18n.setLang(btn.dataset.langBtn);
        syncBangExampleLanguage(lang);
      });
    });
    const initialLang = i18n.setLang(i18n.getLang());
    syncBangExampleLanguage(initialLang);
  }

  // ==================== 4. INTERACTIVE COMPARISON SLIDER ====================
  const stage = document.getElementById("compare-stage");
  const overlay = document.getElementById("compare-overlay");
  const divider = document.getElementById("compare-divider");
  let sliderPos = 50;
  let dragging = false;

  function setSlider(percent) {
    sliderPos = Math.max(4, Math.min(96, percent));
    if (overlay) {
      overlay.style.clipPath = `inset(0 ${100 - sliderPos}% 0 0)`;
    }
    if (divider) {
      divider.style.left = `${sliderPos}%`;
    }
    if (stage) {
      stage.setAttribute("aria-valuenow", String(Math.round(sliderPos)));
    }
  }

  function updateFromClientX(clientX) {
    if (!stage) return;
    const rect = stage.getBoundingClientRect();
    const pct = ((clientX - rect.left) / rect.width) * 100;
    setSlider(pct);
  }

  if (stage) {
    stage.addEventListener("pointerdown", (e) => {
      dragging = true;
      stage.setPointerCapture(e.pointerId);
      updateFromClientX(e.clientX);
    });

    stage.addEventListener("pointermove", (e) => {
      if (!dragging) return;
      updateFromClientX(e.clientX);
    });

    stage.addEventListener("pointerup", () => {
      dragging = false;
    });

    stage.addEventListener("pointercancel", () => {
      dragging = false;
    });

    stage.addEventListener("keydown", (e) => {
      if (e.key === "ArrowLeft") {
        e.preventDefault();
        setSlider(sliderPos - 5);
      } else if (e.key === "ArrowRight") {
        e.preventDefault();
        setSlider(sliderPos + 5);
      }
    });

    setSlider(50);
  }

  // ==================== 5. FAQ ACCORDION ====================
  document.querySelectorAll(".faq-trigger").forEach((trigger) => {
    trigger.addEventListener("click", () => {
      const item = trigger.closest(".faq-item");
      const isOpen = item.classList.contains("open");

      document.querySelectorAll(".faq-item").forEach((el) => {
        el.classList.remove("open");
        const btn = el.querySelector(".faq-trigger");
        if (btn) btn.setAttribute("aria-expanded", "false");
      });

      if (!isOpen) {
        item.classList.add("open");
        trigger.setAttribute("aria-expanded", "true");
      }
    });
  });

  // ==================== 6. DOWNLOAD MODAL & RELEASE LINKS ====================
  const VELO_RELEASE = {
    version: "v0.2.1",
    repoUrl: "https://github.com/narqalreal-2/velo",
    releaseUrl: "https://github.com/narqalreal-2/velo/releases/tag/v0.2.1",
    installerUrl:
      "https://github.com/narqalreal-2/velo/releases/download/v0.2.1/Velo-Setup-Windows-x64.exe",
    portableUrl:
      "https://github.com/narqalreal-2/velo/releases/download/v0.2.1/Velo-Portable-Windows-x64.zip",
  };

  const dlInstallerLink = document.getElementById("dl-installer-link");
  const dlPortableLink = document.getElementById("dl-portable-link");
  const dlReleaseLink = document.getElementById("dl-release-link");
  if (dlInstallerLink) dlInstallerLink.href = VELO_RELEASE.installerUrl;
  if (dlPortableLink) dlPortableLink.href = VELO_RELEASE.portableUrl;
  if (dlReleaseLink) dlReleaseLink.href = VELO_RELEASE.releaseUrl;

  const modal = document.getElementById("download-modal");
  const modalClose = document.getElementById("modal-close");
  const modalOk = document.getElementById("modal-ok");
  const copyCmd = document.getElementById("copy-cmd");
  const buildCmd = document.getElementById("build-cmd");

  function openModal() {
    if (modal) modal.classList.remove("hidden");
  }

  function closeModal() {
    if (modal) modal.classList.add("hidden");
  }

  document.querySelectorAll("[data-open-download]").forEach((btn) => {
    btn.addEventListener("click", openModal);
  });

  if (modalClose) modalClose.addEventListener("click", closeModal);
  if (modalOk) modalOk.addEventListener("click", closeModal);
  if (modal) {
    modal.addEventListener("click", (e) => {
      if (e.target === modal) closeModal();
    });
  }

  window.addEventListener("keydown", (e) => {
    if (e.key === "Escape") closeModal();
  });

  if (copyCmd && buildCmd) {
    copyCmd.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(buildCmd.textContent || "");
        copyCmd.textContent = i18n ? i18n.t("copiedBtn") : "Kopyalandı";
        setTimeout(() => {
          copyCmd.textContent = i18n ? i18n.t("copyBtn") : "Kopyala";
        }, 1600);
      } catch {
        copyCmd.textContent = i18n ? i18n.t("selectBtn") : "Seçin";
      }
    });
  }
})();
