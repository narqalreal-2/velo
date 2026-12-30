// TR / EN dictionary for Velo-Web landing page
window.VeloWebI18n = (() => {
  const STORAGE_KEY = "velo_web_lang";

  const DICT = {
    tr: {
      pageTitle: "Velo — Dikkat dağıtmayan, hız ve gizlilik odaklı tarayıcı",
      pageDesc:
        "Velo, Rust ve Ultralight (WebKit) motoru üzerine kurulu, sade arayüzlü, yerleşik indirme yöneticili, gizlilik ve performans odaklı masaüstü web tarayıcısıdır.",

      navFeatures: "Özellikler",
      navBangs: "!Bangs",
      navFaq: "SSS",
      navGithub: "GitHub",
      navDiscord: "Discord",
      navDownload: "İndir (Setup)",

      heroEyebrow: "Windows 10 / 11 · Rust & Ultralight (WebKit) · v0.2.2",
      heroTitle: "Dikkat dağıtmayan, hız ve gizlilik odaklı tarayıcı",
      heroSubtitle:
        "Velo, reklamları ve takipçileri varsayılan olarak engeller; hafif Rust + Ultralight motoru ve sade arayüzüyle sadece içeriğe odaklanmanızı sağlar.",
      heroDownloadSetup: "İndir (Setup)",
      heroDownloadPortable: "Portable (.zip)",
      heroMetaPre: "Ücretsiz ve açık kaynak · Windows 64-bit (16.00 MB Setup · 21.43 MB Portable · ",
      heroMetaLink: "v0.2.2 Sürüm Notları",
      heroMetaPost: ") · 0 telemetri",

      mockTabStart: "Velo — Başlangıç",
      mockShieldPill: "14 engellendi",
      mockStartPrompt: "Web'de ara veya !g, !yt, !w, !gh kullan...",
      mockStat1: "Gönderilen telemetri",
      mockStat2: "Yerel !bang yanıtı",
      mockStat3: "Yerleşik filtre kuralı",

      featuresKicker: "Temel Özellikler",
      featuresTitle: "Yalnızca gerekli olan. Geri kalanı yok.",
      featuresDesc:
        "Gereksiz yapay zeka kenar çubukları, alışveriş bildirimleri veya arka plan servisleri olmadan saf tarama deneyimi.",

      feat1Title: "Gizlilik ve Kontrol",
      feat1Desc:
        "Reklamlar, takipçi komut dosyaları, çerez bildirimleri ve tarayıcı parmak izi denemeleri daha sayfa yüklenirken engellenir. Arka planda sıfır gereksiz ağ isteği yapılır.",
      tagBlocked: "204 Engellendi",

      feat2Title: "Sade ve Özelleştirilebilir",
      feat2Desc:
        "Kompakt tasarım, 4 farklı düzen seçeneği ve çerçevesiz (Frameless) odak modu. Çalışma şeklinize göre arayüzü saniyeler içinde uyarlayın.",
      layoutClassic: "Klasik",
      layoutDynamic: "Dinamik",
      layoutCompact: "Kompakt",
      layoutVertical: "Dikey",

      feat3Title: "İhtiyacın Olan Her Şey",
      feat3Desc:
        "Dikey sekmeler, bölünmüş ekran (split view), sekme grupları ve elinizi klavyeden kaldırmadan gezinebileceğiniz özelleştirilebilir kısayollar.",
      splitDoc: "Belge",
      splitPreview: "Önizleme",
      kbdNew: "Yeni",
      kbdAddr: "Adres",
      kbdClose: "Kapat",
      kbdBack: "Geri",

      feat4Title: "Göz Kırpmadan Daha Hızlı",
      feat4Desc:
        "Saf Rust çekirdeği ve hafif Ultralight (WebKit) motoru sayesinde çok düşük RAM tüketimi ve anında açılış. Yerleşik indirme yöneticisi ile tüm dosyalarınız tek tıkla elinizin altında.",
      perfVeloVal: "~140 MB · Uyuyan sekmeler aktif",
      perfOtherName: "Standart Chromium Tarayıcı",

      bangsKicker: "Yerel !Bangs",
      bangsTitle: "Arama motorunu atla. Doğrudan hedefe git.",
      bangsDesc:
        "Velo'nun yerleşik !bangs motoru tamamen cihazınızda çalışır. Adres çubuğuna kısa bir komut yazdığınızda hiçbir aracı sunucuya uğramadan doğrudan ilgili sitenin arama sonuçlarına ışınlanırsınız.",
      bangG: "Google'da ara",
      bangYt: "YouTube'da ara",
      bangW: "Wikipedia'da ara",
      bangGh: "GitHub'da ara",
      bangWtr: "Vikipedi TR",
      bangSo: "Stack Overflow",
      bangDemoLabel: "Canlı Önizleme",
      bangDemoLatency: "< 1 ms yerel çözümleme",
      bangOutputLabel: "Hedef URL",
      bangHint:
        "İpucu: Komutu cümlenin başında (!yt müzik) veya sonunda (müzik !yt) kullanabilirsiniz.",

      ossKicker: "Şeffaflık ve Açık Kaynak",
      ossTitle: "Güven sözle değil, okunabilir kodla kurulur.",
      ossDesc:
        "Velo'nun tüm Rust çekirdeği, WebView2 filtreleme mantığı ve arayüz kodları tamamen açıktır. Gizli telemetri modülü, kapalı bileşen veya bulut bağımlılığı yoktur; istediğiniz zaman inceleyebilir, derleyebilir ve geliştirebilirsiniz.",
      ossBtnCode: "Kaynak Kodu İncele",
      ossBtnNotes: "Sürüm Notları (v0.2.2)",
      discordCommunity: "Discord Topluluğu",
      fact1Title: "%100 Yerel",
      fact1Desc: "Ayarlar ve indirme geçmişi yalnızca bilgisayarınızda küçük JSON dosyalarında saklanır.",
      fact2Title: "Bağımsız Ultralight Motoru",
      fact2Desc: "Chromium veya WebView2 bağımlılığı olmadan saf Rust + Ultralight (WebKit) ile çalışır.",
      fact3Title: "Setup & Portable Seçeneği",
      fact3Desc: "16.00 MB Setup sihirbazı ile kurun veya 21.43 MB Portable (.zip) paketini çıkarıp anında çalıştırın.",

      compareKicker: "Canlı Karşılaştırma",
      compareTitle: "Gürültüyü kenara kaydırın.",
      compareDesc:
        "Aşağıdaki tutamacı sola veya sağa kaydırarak standart bir sayfa ile Velo'nun tertemiz görünümü arasındaki farkı görün.",
      cmpCleanBadge: "Velo · 47 reklam & izleyici engellendi",
      cmpClutterBadge: "Diğer Tarayıcı · 47 izleyici aktif",
      cmpKicker: "TEKNOLOJİ · 4 DK OKUMA",
      cmpArtTitle: "Modern Web Neden Tekrar Hafiflemeye İhtiyaç Duyuyor?",
      cmpArtP1:
        "Ortalama bir web sayfası bugün megabaytlarca reklam betiği, izleme pikseli ve açılır çerez penceresi yüklüyor. Oysa kullanıcının görmek istediği tek şey temiz, hızlı ve okunabilir içerik.",
      cmpArtP2:
        "Velo, sayfa isteği daha oluşturulurken bilinen reklam ve takipçi alan adlarını yerel olarak keser. Sonuç: daha hızlı açılan sayfalar, daha uzun pil ömrü ve sıfır görsel gürültü.",
      cmpCleanCallout:
        "Okuma Odaklı Deneyim: Açılır pencere yok, otomatik oynayan reklam videosu yok, arka plan takipçisi yok.",
      cmpTopAd: "REKLAM · FIRSATI KAÇIRMA! %80 İNDİRİM BUGÜN BİTİYOR",
      cmpArtShort:
        "Ortalama bir web sayfası bugün megabaytlarca reklam betiği, izleme pikseli ve açılır çerez penceresi yüklüyor...",
      cmpInlineTitle: "Sponsorlu İçerik",
      cmpInlineText: "Tek tıkla zengin olmanın 7 sırrı — Hemen Tıkla!",
      cmpSideTag: "REKLAM",
      cmpSideTitle: "Büyük Kampanya!",
      cmpSideText: "Kişiselleştirilmiş takip reklamı",
      cmpSideCta: "Şimdi İncele",
      cmpCookieTitle: "Çerez Tercihleriniz (412 İş Ortağı)",
      cmpCookieText:
        "Size hedefli reklamlar sunabilmek için konum, cihaz parmak izi ve gezinme geçmişinizi 412 reklam ortağımızla paylaşıyoruz.",
      cmpCookieAccept: "Tümünü Kabul Et",
      cmpCookieManage: "Ayarları Yönet (14 adım)",
      cmpCornerLeft: "Önce · Reklamlı",
      cmpCornerRight: "Sonra · Velo",

      faqKicker: "Sıkça Sorulan Sorular",
      faqTitle: "Merak edilenler",
      faq1Q: "Velo veri topluyor mu?",
      faq1A:
        "Hayır. Velo hiçbir kullanım istatistiği, çökme raporu, arama geçmişi veya cihaz kimliği toplamaz. Yer imleri, geçmiş ve özel engelleme listesi yalnızca bilgisayarınızda yerel olarak saklanır.",
      faq2Q: "Eklentileri destekliyor mu?",
      faq2A:
        "Velo, en çok ihtiyaç duyulan özellikleri (reklam/takipçi engelleme, yerel !bangs, sekme yönetimi) eklenti yüküne gerek kalmadan yerleşik olarak sunar. Gelişmiş kullanıcı betikleri ve hafif eklenti desteği yol haritasındadır.",
      faq3Q: "DRM (Netflix, Spotify) çalışıyor mu?",
      faq3A:
        "Evet. Velo, Windows'un güncel Microsoft Edge WebView2 çalışma zamanını kullandığı için Widevine / PlayReady DRM desteği sistem düzeyinde mevcuttur; Netflix, Spotify ve benzeri akış servisleri sorunsuz çalışır.",
      faq4Q: "Ücretsiz mi?",
      faq4A:
        "Tamamen ücretsiz ve açık kaynaklıdır. Abonelik, ücretli duvar, reklam ortaklığı veya gizli sponsorlu kısayollar içermez.",
      faq5Q: "Hangi motoru kullanıyor?",
      faq5A:
        "Velo v0.2.0 itibarıyla saf Rust çekirdeği ve hafif WebKit tabanlı Ultralight motorunu kullanır; WebView2 veya ağır Chromium bileşenleri gerektirmez, düşük RAM tüketimi sunar.",

      ctaTitle: "Hazır olduğunda başla",
      ctaDesc:
        "Daha sade, daha hızlı ve yalnızca size ait bir web deneyimi için Velo'yu dakikalar içinde kurun.",
      ctaNote: "v0.2.2 · Windows 10 / 11 (64-bit) · Setup (16.00 MB) & Portable ZIP (21.43 MB) · Rust & Ultralight",

      footerBrandDesc: "Hafif, gizlilik ve performans odaklı modern masaüstü web tarayıcısı.",
      footerResTitle: "Kaynaklar",
      footerResBangs: "!Bangs Rehberi",
      footerResCompare: "Karşılaştırma",
      footerResFaq: "Sıkça Sorulan Sorular",
      footerComTitle: "Topluluk",
      footerComReleases: "Sürümler (Releases)",
      footerComIssues: "Hata Bildir",
      footerLegTitle: "Yasal",
      footerLegPrivacy: "Gizlilik Politikası",
      footerLegLicense: "MIT Lisansı",
      footerLegSecurity: "Güvenlik",
      footerCopy: "© 2026 Velo Browser. Açık kaynak ve gizlilik odaklı.",
      footerMeta: "0 takipçi · 0 çerez · Saf HTML/CSS/JS",

      modalTitle: "Velo v0.2.2 İndirme Seçenekleri",
      modalDesc:
        "Windows 10 ve Windows 11 (64-bit) için kurulum sihirbazını (Setup) veya kurulumsuz Portable (.zip) paketini doğrudan GitHub Releases üzerinden indirin:",
      modalInstallerTitle: "İndir (Setup — Önerilen)",
      modalPortableTitle: "Portable (.zip — Kurulumsuz)",
      modalReleaseLink: "GitHub v0.2.2 Release Sayfası →",
      modalCloseBtn: "Kapat",
      copyBtn: "Kopyala",
      copiedBtn: "Kopyalandı",
      selectBtn: "Seçin",
    },
    en: {
      pageTitle: "Velo — Distraction-free browser built for speed and privacy",
      pageDesc:
        "Velo is a lightweight, privacy- and performance-focused desktop web browser powered by Rust and Ultralight (WebKit), with a clean UI and built-in Downloads Manager.",

      navFeatures: "Features",
      navBangs: "!Bangs",
      navFaq: "FAQ",
      navGithub: "GitHub",
      navDiscord: "Discord",
      navDownload: "Download (Setup)",

      heroEyebrow: "Windows 10 / 11 · Rust & Ultralight (WebKit) · v0.2.2",
      heroTitle: "Distraction-free browser built for speed and privacy",
      heroSubtitle:
        "Velo runs on a lightweight Rust + Ultralight engine with a clean, minimal interface and built-in Downloads Manager so your focus stays strictly on the web.",
      heroDownloadSetup: "Download (Setup)",
      heroDownloadPortable: "Portable (.zip)",
      heroMetaPre: "Free & open source · Windows 64-bit (16.00 MB Setup · 21.43 MB Portable · ",
      heroMetaLink: "v0.2.2 Release Notes",
      heroMetaPost: ") · 0 telemetry",

      mockTabStart: "Velo — Start",
      mockShieldPill: "14 blocked",
      mockStartPrompt: "Search the web or use !g, !yt, !w, !gh...",
      mockStat1: "Telemetry sent",
      mockStat2: "Local !bang latency",
      mockStat3: "Built-in filter rules",

      featuresKicker: "Core Features",
      featuresTitle: "Everything you need. Nothing you don't.",
      featuresDesc:
        "A pure browsing experience with zero bloated AI sidebars, shopping popups, or hidden background services.",

      feat1Title: "Privacy & Control",
      feat1Desc:
        "Ads, tracker scripts, cookie banners, and fingerprinting attempts are blocked as pages load. Zero unnecessary background network requests.",
      tagBlocked: "204 Blocked",

      feat2Title: "Minimal & Customizable",
      feat2Desc:
        "Compact design, 4 distinct layout options, and a frameless focus mode. Tailor the interface to your workflow in seconds.",
      layoutClassic: "Classic",
      layoutDynamic: "Dynamic",
      layoutCompact: "Compact",
      layoutVertical: "Vertical",

      feat3Title: "Power-User Essentials",
      feat3Desc:
        "Vertical tabs, split view, tab groups, and native keyboard shortcuts so you can navigate without ever lifting your hands from the keyboard.",
      splitDoc: "Docs",
      splitPreview: "Preview",
      kbdNew: "New",
      kbdAddr: "Address",
      kbdClose: "Close",
      kbdBack: "Back",

      feat4Title: "Faster Than a Blink",
      feat4Desc:
        "Low RAM usage and instant startup powered by a native Rust core and lightweight Ultralight (WebKit) engine, paired with a clean built-in Downloads Manager.",
      perfVeloVal: "~140 MB · Tab hibernation active",
      perfOtherName: "Standard Chromium Browser",

      bangsKicker: "Local !Bangs",
      bangsTitle: "Skip the search engine. Jump straight to the source.",
      bangsDesc:
        "Velo's built-in !bangs engine runs 100% locally on your device. Type a short command in the address bar and jump straight to the target site's search page with zero middleman redirects.",
      bangG: "Search Google",
      bangYt: "Search YouTube",
      bangW: "Search Wikipedia",
      bangGh: "Search GitHub",
      bangWtr: "Turkish Wikipedia",
      bangSo: "Stack Overflow",
      bangDemoLabel: "Live Preview",
      bangDemoLatency: "< 1 ms local resolution",
      bangOutputLabel: "Target URL",
      bangHint:
        "Tip: Place the bang at the start (!yt music) or at the end (music !yt) of your query.",

      ossKicker: "Transparency & Open Source",
      ossTitle: "Trust is built with readable code, not promises.",
      ossDesc:
        "Velo's entire Rust core, WebView2 filtering layer, and UI code are completely open. No hidden telemetry, closed blobs, or cloud lock-in—inspect, build, and extend it anytime.",
      ossBtnCode: "Inspect Source Code",
      ossBtnNotes: "Release Notes (v0.2.2)",
      discordCommunity: "Discord Community",
      fact1Title: "100% Local",
      fact1Desc: "Settings and download history stay exclusively in small JSON files on your machine.",
      fact2Title: "Standalone Ultralight Engine",
      fact2Desc: "Runs natively on Rust + Ultralight (WebKit) with zero WebView2 or Chromium overhead.",
      fact3Title: "Setup & Portable Builds",
      fact3Desc: "Install via the 16.00 MB Setup wizard or extract the 21.43 MB Portable (.zip) archive and run immediately.",

      compareKicker: "Live Comparison",
      compareTitle: "Slide the noise away.",
      compareDesc:
        "Drag the handle left or right to compare a typical ad-heavy webpage against Velo's clean, focused view.",
      cmpCleanBadge: "Velo · 47 ads & trackers blocked",
      cmpClutterBadge: "Other Browser · 47 trackers active",
      cmpKicker: "TECHNOLOGY · 4 MIN READ",
      cmpArtTitle: "Why Does the Modern Web Need to Feel Light Again?",
      cmpArtP1:
        "The average webpage today loads megabytes of ad scripts, tracking pixels, and intrusive cookie walls. Yet all you really want is clean, fast, readable content.",
      cmpArtP2:
        "Velo cuts off known ad and tracker hosts locally before requests ever complete. The result: faster page loads, longer battery life, and zero visual clutter.",
      cmpCleanCallout:
        "Focus-First Reading: No popups, no auto-playing ad videos, no background trackers.",
      cmpTopAd: "AD · DON'T MISS OUT! 80% OFF SALE ENDS TODAY",
      cmpArtShort:
        "The average webpage today loads megabytes of ad scripts, tracking pixels, and intrusive cookie walls...",
      cmpInlineTitle: "Sponsored Content",
      cmpInlineText: "7 Weird Tricks to Get Rich Overnight — Click Now!",
      cmpSideTag: "AD",
      cmpSideTitle: "Mega Promo!",
      cmpSideText: "Personalized cross-site tracking ad",
      cmpSideCta: "Check Now",
      cmpCookieTitle: "Your Cookie Preferences (412 Partners)",
      cmpCookieText:
        "We share your location, device fingerprint, and browsing history with 412 advertising partners to serve targeted ads.",
      cmpCookieAccept: "Accept All",
      cmpCookieManage: "Manage Settings (14 steps)",
      cmpCornerLeft: "Before · Cluttered",
      cmpCornerRight: "After · Velo",

      faqKicker: "Frequently Asked Questions",
      faqTitle: "Common questions",
      faq1Q: "Does Velo collect any data?",
      faq1A:
        "No. Velo collects zero usage analytics, crash reports, search history, or device identifiers. Bookmarks, history, and custom blocklists stay strictly local on your computer.",
      faq2Q: "Does it support extensions?",
      faq2A:
        "Velo ships with the essentials built right in (ad/tracker blocking, local !bangs, tab management) without extension overhead. Lightweight userscripts and extension support are on the roadmap.",
      faq3Q: "Does DRM (Netflix, Spotify) work?",
      faq3A:
        "Yes. Because Velo uses Windows' native up-to-date Microsoft Edge WebView2 runtime, Widevine / PlayReady DRM works out of the box for Netflix, Spotify, and similar streaming platforms.",
      faq4Q: "Is it free?",
      faq4A:
        "Completely free and open source. No subscriptions, paywalls, ad deals, or hidden sponsored shortcuts.",
      faq5Q: "What engine does it use?",
      faq5A:
        "Starting with v0.2.0, Velo runs natively on a Rust core and the lightweight WebKit-based Ultralight engine—no WebView2 or heavy Chromium runtime required.",

      ctaTitle: "Start whenever you're ready",
      ctaDesc:
        "Download Velo in seconds for a cleaner, faster web experience that belongs strictly to you.",
      ctaNote: "v0.2.2 · Windows 10 / 11 (64-bit) · Setup (16.00 MB) & Portable ZIP (21.43 MB) · Rust & Ultralight",

      footerBrandDesc: "Lightweight, privacy- and performance-focused desktop web browser.",
      footerResTitle: "Resources",
      footerResBangs: "!Bangs Guide",
      footerResCompare: "Comparison",
      footerResFaq: "FAQ",
      footerComTitle: "Community",
      footerComReleases: "Releases",
      footerComIssues: "Report an Issue",
      footerLegTitle: "Legal",
      footerLegPrivacy: "Privacy Policy",
      footerLegLicense: "MIT License",
      footerLegSecurity: "Security",
      footerCopy: "© 2026 Velo Browser. Open source & privacy first.",
      footerMeta: "0 trackers · 0 cookies · Vanilla HTML/CSS/JS",

      modalTitle: "Velo v0.2.2 Download Options",
      modalDesc:
        "Download the Windows 10 & 11 (64-bit) Setup wizard or Portable (.zip) archive directly from GitHub Releases:",
      modalInstallerTitle: "Download (Setup — Recommended)",
      modalPortableTitle: "Portable (.zip — No Install)",
      modalReleaseLink: "GitHub v0.2.2 Release Page →",
      modalCloseBtn: "Close",
      copyBtn: "Copy",
      copiedBtn: "Copied",
      selectBtn: "Select",
    },
  };

  function normalize(lang) {
    return lang === "en" ? "en" : "tr";
  }

  let currentLang = normalize(localStorage.getItem(STORAGE_KEY));

  function getLang() {
    return currentLang;
  }

  function t(key) {
    return (DICT[currentLang] && DICT[currentLang][key]) || DICT.tr[key] || key;
  }

  function setLang(lang) {
    currentLang = normalize(lang);
    try {
      localStorage.setItem(STORAGE_KEY, currentLang);
    } catch {
      // ignore
    }
    document.documentElement.lang = currentLang;
    document.title = t("pageTitle");
    const descMeta = document.querySelector('meta[name="description"]');
    if (descMeta) descMeta.setAttribute("content", t("pageDesc"));

    document.querySelectorAll("[data-i18n]").forEach((el) => {
      el.textContent = t(el.dataset.i18n);
    });

    document.querySelectorAll("[data-lang-btn]").forEach((btn) => {
      const active = btn.dataset.langBtn === currentLang;
      btn.classList.toggle("active", active);
      btn.setAttribute("aria-pressed", String(active));
    });

    return currentLang;
  }

  return {
    DICT,
    getLang,
    setLang,
    t,
  };
})();
