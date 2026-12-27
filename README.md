# Velo

**Velo** — Lightweight, privacy- and performance-focused desktop web browser for Windows 10/11 (64-bit), built with **Tauri v2 (Rust + WebView2)** and vanilla HTML/CSS/JS.

🌐 **Website / Web Sitesi:** https://velo-browser.netlify.app  
📦 **Releases / Sürümler:** https://github.com/narqalreal-2/velo/releases  
💬 **Discord Community / Discord Topluluğu:** https://discord.gg/M9JgntZwrP

---

## 🇬🇧 English

### Highlights
- **Native WebView2 Multi-Tab Architecture:** Every tab runs in a real WebView2 view (full compatibility with modern web apps and Widevine/PlayReady DRM).
- **Network-Level Ad & Tracker Blocker:** Lock-free Rust host filtering on WebView2 `WebResourceRequested` (160+ domains + custom blocklist).
- **Local `!Bangs`:** Jump directly to search targets (`!g`, `!yt`, `!w`, `!wtr`, `!gh`, `!ddg`, `!r`, `!so`, `!npm`, `!rs`) with `< 1 ms` local resolution.
- **Minimal Dark UI & TR/EN Language Support:** Frameless window, compact tab bar, smart omnibox, thin loading progress bar, collapsible side panel (Bookmarks, History, Velo Shield), and instant `TR / EN` switching.
- **100% Local Data:** Bookmarks, history, and preferences stay locally in `%LOCALAPPDATA%\com.velo.browser\` (zero telemetry).
- **Native Shortcuts:** WebView2 `AcceleratorKeyPressed` capture ensures `Ctrl+T`, `Ctrl+W`, `Ctrl+L`, `Ctrl+R`, `F5`, `Alt+Left/Right` work even while a webpage is focused.

### Community
Join the official **Velo Community** on Discord for feedback, beta testing, bug reports, and updates (English & Turkish channels):  
👉 https://discord.gg/M9JgntZwrP

---

## 🇹🇷 Türkçe

### Öne Çıkan Özellikler
- **Yerel WebView2 Çoklu Sekme Mimarisi:** Her sekme gerçek bir WebView2 görünümüdür (`iframe` kısıtlaması olmadan tüm modern web siteleri ve DRM servisleri çalışır).
- **Ağ Düzeyinde Reklam & Takipçi Engelleyici:** WebView2 `WebResourceRequested` üzerinde kilitsiz çalışan yerel host filtresi (160+ alan adı + özel engelleme listesi).
- **Yerel `!Bangs`:** Adres çubuğunda `!g`, `!yt`, `!w`, `!wtr`, `!gh`, `!ddg`, `!r`, `!so`, `!npm`, `!rs` kısayollarıyla sıfır gecikmeli doğrudan arama.
- **Minimal Koyu Arayüz & TR/EN Dil Desteği:** Çerçevesiz (frameless) pencere, kompakt sekme çubuğu, akıllı adres çubuğu, ince yükleme ilerleme çubuğu, yan panel (Yer İmleri, Geçmiş, Velo Kalkan) ve tek tıkla `TR / EN` dil değişimi.
- **%100 Yerel Veri Saklama:** Yer imleri, geçmiş ve ayarlar yalnızca yerel `%LOCALAPPDATA%\com.velo.browser\` klasöründe JSON olarak saklanır (0 telemetri).
- **Native Kısayollar:** WebView2 `AcceleratorKeyPressed` yakalaması sayesinde web sayfaları odaktayken bile `Ctrl+T`, `Ctrl+W`, `Ctrl+L`, `Ctrl+R`, `F5`, `Alt+Sol/Sağ` anında çalışır.

### Topluluk
Geri bildirim, beta testleri, hata bildirimleri ve güncel duyurular için resmi **Velo Community** Discord sunucumuza katılın (Türkçe & İngilizce kanallar):  
👉 https://discord.gg/M9JgntZwrP

---

## Geliştirme ve Derleme / Build from Source

```powershell
npm install
npm run tauri dev     # Development mode / Geliştirme modu
npm run tauri build   # Release .exe & NSIS installer / Final derleme
```

## License / Lisans

MIT
