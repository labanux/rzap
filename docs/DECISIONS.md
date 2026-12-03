# RZap decisions

RZap is a Rust rewrite of the ideas in [ZapZap](https://github.com/rafatosta/zapzap)
(PyQt6 + QtWebEngine): an unofficial WhatsApp Web desktop client.

| # | Topic | Decision | Notes |
|---|---|---|---|
| 1 | Name | **RZap**: package `rzap`, binary `rzap` | App ID `io.github.labanux.rzap` |
| 2 | License | **GPL-3.0-or-later** | Required if we reuse anything from ZapZap (JS, translations, code). |
| 3 | Engine | **Tauri v2 + system WebKitGTK** (`webkit2gtk-4.1`) | Option A. Fallback if the compatibility test fails: cxx-qt + QtWebEngine. |
| 4 | Target | **Linux Mint 22.3 / Ubuntu 24.04, amd64** | Built on Ubuntu 24.04 so glibc/WebKitGTK match. |
| 5 | Distribution | **`.deb` on GitHub Releases only** | No APT repo / PPA yet. Updates: in-app "new version" notice (later). |
| 6 | Accounts | **One account** | No multi-webview, no profile switcher. |
| 7 | Frontend | **Vanilla TypeScript + Vite** | Only for RZap's own windows (diagnostics now, settings later). |
| 8 | v1 scope | Tray, notifications, downloads, spell-check, theme | Custom CSS/JS and the rest come later. |
| 9 | Media deps | GStreamer extras in **`Recommends`** | `libwebkit2gtk-4.1-0` already *depends* on plugins-base and plugins-good. RZap checks at startup and tells the user what to `apt install`. |
| 10 | Logo | Provided by the project owner | Source: `assets/rzap-1024.png`; tray variants in `src-tauri/icons/tray/`. |

## Security model

* The WhatsApp window loads a **remote** origin and has **no Tauri capability**:
  it cannot call any RZap command. Integration (notifications, unread count,
  downloads, permissions) is done from the Rust side via WebKitGTK signals.
* Two small scripts are injected into the WhatsApp page: `links.js` sends
  external link clicks to the browser, and `files.js` hands over pasted and
  dropped files. They add no channel back to RZap. Only RZap calls into the page,
  and only after a Ctrl+V or a drop by the user.
* Tauri's opener plugin runs with its link-click script turned off (that script
  needs IPC, which the WhatsApp window does not have).
* The diagnostics window is local and may call only `diagnostics`
  (`src-tauri/capabilities/diagnostics.json`, enforced via the app manifest in `build.rs`).
* Permissions: notifications, microphone and camera are allowed; geolocation is denied;
  everything else falls back to WebKit's default.

## Out of scope (vs. ZapZap)

Multi-account, Windows/macOS, Flatpak/Snap/AppImage/RPM, Chromium/GPU flags,
the dictionary downloader (WebKitGTK uses system `hunspell-*` dictionaries),
and the "performance & experimental" settings.
