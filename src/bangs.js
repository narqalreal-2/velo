// Local !Bangs & Smart Omnibox Resolver (100% client-side, zero redirect latency)
window.VeloBangs = (() => {
  const BANGS = {
    "!g": {
      name: "Google",
      home: "https://www.google.com/",
      search: "https://www.google.com/search?q={q}",
      featured: true,
    },
    "!yt": {
      name: "YouTube",
      home: "https://www.youtube.com/",
      search: "https://www.youtube.com/results?search_query={q}",
      featured: true,
    },
    "!w": {
      name: "Wikipedia",
      home: "https://en.wikipedia.org/",
      search: "https://en.wikipedia.org/w/index.php?search={q}",
      featured: true,
    },
    "!wtr": {
      name: "Vikipedi",
      home: "https://tr.wikipedia.org/",
      search: "https://tr.wikipedia.org/w/index.php?search={q}",
      featured: true,
    },
    "!gh": {
      name: "GitHub",
      home: "https://github.com/",
      search: "https://github.com/search?q={q}",
      featured: true,
    },
    "!ddg": {
      name: "DuckDuckGo",
      home: "https://duckduckgo.com/",
      search: "https://duckduckgo.com/?q={q}",
      featured: true,
    },
    "!r": {
      name: "Reddit",
      home: "https://www.reddit.com/",
      search: "https://www.reddit.com/search/?q={q}",
      featured: true,
    },
    "!so": {
      name: "Stack Overflow",
      home: "https://stackoverflow.com/",
      search: "https://stackoverflow.com/search?q={q}",
      featured: true,
    },
    "!tr": {
      name: "Çeviri",
      home: "https://translate.google.com/",
      search: "https://translate.google.com/?sl=auto&tl=tr&text={q}",
      featured: false,
    },
    "!npm": {
      name: "npm",
      home: "https://www.npmjs.com/",
      search: "https://www.npmjs.com/search?q={q}",
      featured: false,
    },
    "!rs": {
      name: "crates.io",
      home: "https://crates.io/",
      search: "https://crates.io/search?q={q}",
      featured: false,
    },
    "!mdn": {
      name: "MDN",
      home: "https://developer.mozilla.org/",
      search: "https://developer.mozilla.org/en-US/search?q={q}",
      featured: false,
    },
    "!maps": {
      name: "Maps",
      home: "https://www.google.com/maps",
      search: "https://www.google.com/maps/search/{q}",
      featured: false,
    },
  };

  const SEARCH_ENGINES = {
    duckduckgo: "https://duckduckgo.com/?q={q}",
    brave: "https://search.brave.com/search?q={q}",
    startpage: "https://www.startpage.com/do/dsearch?query={q}",
    google: "https://www.google.com/search?q={q}",
  };

  function detectBang(raw) {
    const trimmed = raw.trim();
    if (!trimmed) return null;

    // Leading bang: "!yt lofi" or "!yt"
    const leading = trimmed.match(/^(![a-z0-9]+)(?:\s+(.*))?$/i);
    if (leading) {
      const key = leading[1].toLowerCase();
      if (BANGS[key]) {
        return { key, bang: BANGS[key], query: (leading[2] || "").trim() };
      }
    }

    // Trailing bang: "tauri v2 !gh"
    const trailing = trimmed.match(/^(.*?)\s+(![a-z0-9]+)$/i);
    if (trailing) {
      const key = trailing[2].toLowerCase();
      if (BANGS[key]) {
        return { key, bang: BANGS[key], query: trailing[1].trim() };
      }
    }

    return null;
  }

  function looksLikeUrl(input) {
    if (/\s/.test(input)) return false;
    if (/^https?:\/\//i.test(input)) return true;
    if (/^localhost(:\d+)?(\/.*)?$/i.test(input)) return true;
    if (/^\d{1,3}(\.\d{1,3}){3}(:\d+)?(\/.*)?$/.test(input)) return true;
    // Domain pattern: example.com, docs.rs/tauri
    return /^[a-z0-9-]+(\.[a-z0-9-]+)+([:/?#].*)?$/i.test(input);
  }

  function resolveInput(rawInput, defaultEngine = "duckduckgo") {
    const trimmed = (rawInput || "").trim();
    if (!trimmed || trimmed.toLowerCase() === "velo://newtab") {
      return { type: "newtab", url: "velo://newtab" };
    }

    // 1. Check local !Bangs
    const bangMatch = detectBang(trimmed);
    if (bangMatch) {
      const { bang, query } = bangMatch;
      const target = query
        ? bang.search.replace("{q}", encodeURIComponent(query))
        : bang.home;
      return { type: "url", url: target, bang: bangMatch.key };
    }

    // 2. Direct URL detection
    if (looksLikeUrl(trimmed)) {
      if (/^https?:\/\//i.test(trimmed)) {
        return { type: "url", url: trimmed };
      }
      const isLocal =
        /^localhost/i.test(trimmed) || /^\d{1,3}(\.\d{1,3}){3}/.test(trimmed);
      return {
        type: "url",
        url: `${isLocal ? "http" : "https"}://${trimmed}`,
      };
    }

    // 3. Fallback to selected default search engine
    const template = SEARCH_ENGINES[defaultEngine] || SEARCH_ENGINES.duckduckgo;
    return {
      type: "url",
      url: template.replace("{q}", encodeURIComponent(trimmed)),
    };
  }

  function getFeaturedBangs() {
    return Object.entries(BANGS)
      .filter(([, cfg]) => cfg.featured)
      .map(([key, cfg]) => ({ key, ...cfg }));
  }

  return {
    BANGS,
    detectBang,
    resolveInput,
    getFeaturedBangs,
  };
})();
