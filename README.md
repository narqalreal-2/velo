# Velo

**Velo** — Windows 10/11 (64-bit) için **Tauri v2 (Rust + WebView2)** ve saf HTML/CSS/JS ile geliştirilmiş hafif, gizlilik ve performans odaklı masaüstü web tarayıcısı.

🌐 **Tanıtım Sitesi:** https://velo-browser.netlify.app

## Özellikler

- **Yerel WebView2 Çoklu Sekme Mimarisi:** Her sekme gerçek bir WebView2 görünümüdür (`iframe` kısıtlaması olmadan tüm modern web siteleri ve DRM servisleri çalışır).
- **Ağ Düzeyinde Reklam & Takipçi Engelleyici:** WebView2 `WebResourceRequested` üzerinde kilitsiz çalışan yerel host filtresi + kullanıcı tanımlı özel alan adı engelleme.
- **Yerel `!Bangs`:** Adres çubuğunda `!g`, `!yt`, `!w`, `!wtr`, `!gh`, `!ddg`, `!r`, `!so`, `!npm`, `!rs` gibi kısayollarla sıfır gecikmeli doğrudan arama.
- **Minimal Koyu Arayüz:** Çerçevesiz (frameless) pencere, kompakt sekme çubuğu, akıllı adres çubuğu, ince yükleme ilerleme çubuğu ve açılır sağ yan panel (Yer İmleri, Geçmiş, Velo Kalkan).
- **Yerel Veri Saklama:** Yer imleri, geçmiş ve ayarlar yalnızca yerel `%LOCALAPPDATA%\com.velo.browser\` klasöründe JSON olarak tutulur (0 telemetri).
- **Native Kısayollar:** WebView2 `AcceleratorKeyPressed` yakalaması sayesinde web sayfaları odaktayken bile `Ctrl+T`, `Ctrl+W`, `Ctrl+L`, `Ctrl+R`, `F5`, `Alt+Sol/Sağ` anında çalışır.

## Geliştirme ve Derleme

```powershell
npm install
npm run tauri dev     # Geliştirme modu
npm run tauri build   # Optimize edilmiş .exe ve NSIS kurulum paketi
```

## Lisans

MIT
