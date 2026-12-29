# Velo (Ultralight Edition)

**Velo** — Lightweight, privacy- and performance-focused desktop web browser for Windows 10/11 (64-bit), powered natively by **Rust + Ultralight (WebKit)**.

🌐 **Website / Web Sitesi:** https://velo-browser.netlify.app  
📦 **Releases / Sürümler:** https://github.com/narqalreal-2/velo/releases  
💬 **Discord Community / Discord Topluluğu:** https://discord.gg/M9JgntZwrP

## Highlights
- **Ultralight (WebKit) Engine:** Completely replaces WebView2 with native Ultralight (`ul-next` + `AppCore`) for lower RAM usage and zero Chromium/Edge runtime overhead.
- **Firefox-Minimal UI:** Soft rounded tabs, clean toolbar (`←`, `→`, `↻`, capsule omnibox, `↓` Downloads, `≡` Menu), and a distraction-free New Tab page with only the Velo mark and search box.
- **Built-in Downloads Manager:** Streams files directly to your Windows `Downloads` folder with live `%` progress, speed (`KB/s` / `MB/s`), **Cancel**, and **Show in Folder** (`explorer.exe /select`).
- **Local `!Bangs` & TR/EN Support:** `!g`, `!yt`, `!w`, `!wtr`, `!gh`, `!ddg`, `!r`, `!so` resolved locally + instant Turkish / English UI switching in the menu.

## Build & Run (Windows x64)

Prerequisites: **Rust (MSVC)** and **Visual Studio C++ Build Tools**.

```powershell
cargo run             # Debug build + auto-downloads Ultralight SDK & copies DLLs/resources
cargo build --release # Optimized release binary in target\release\velo.exe
```

> `build.rs` automatically copies `Ultralight.dll`, `UltralightCore.dll`, `WebCore.dll`, `AppCore.dll`, and `resources/` next to `velo.exe`.
