# WebKitGTK compatibility test (Linux Mint 22.3)

This build checks whether WhatsApp Web works well enough on WebKitGTK.
If it fails, we fall back to Qt WebEngine (see `DECISIONS.md`).

## Install

Download `rzap_<version>_amd64.deb` from the GitHub Actions run (artifact
`rzap-deb`) or a release, then:

```bash
sudo apt install ./rzap_0.1.0_amd64.deb
```

`apt` installs the recommended media packages too. Also try a double-click
install once, and see whether `rzap --diagnostics` then reports missing packages.

Run from a terminal to see logs:

```bash
RUST_LOG=info rzap
```

## Checklist

Record ✅ / ❌ / notes. Include the output of **Diagnostics → Copy as text**
(tray menu, or `rzap --diagnostics`).

| # | Check | Result |
|---|---|---|
| 1 | App opens, WhatsApp shows the QR code (no "update your browser" page) | |
| 2 | Link the phone; chats load; session survives quit + restart | |
| 3 | Send/receive text, emoji, reactions | |
| 4 | Send image, video, document (file picker opens) | |
| 5 | Paste an image from the clipboard; drag-and-drop a file | |
| 6 | Play a received **voice note** | |
| 7 | **Record and send** a voice note (microphone prompt, then audio sent) | |
| 8 | Play a received video and a GIF/sticker | |
| 9 | Desktop notification on new message (window hidden) | |
| 10 | Clicking the notification opens RZap **on that chat** | |
| 11 | Tray icon visible in the Cinnamon panel; menu works; red dot with unread messages | |
| 12 | Closing the window hides to tray; Quit from tray exits | |
| 13 | Launching `rzap` again focuses the existing window (single instance) | |
| 14 | Download a document; it lands in ~/Downloads with a "Download complete" notification | |
| 15 | External links open in the default browser | |
| 16 | Spell-check underlines typos (right-click suggestions) | |
| 17 | Window is not blank/white on your GPU (note Intel / AMD / NVIDIA in diagnostics) | |
| 18 | CPU/RAM after 30 minutes idle (System Monitor) | |
| 19 | Voice/video **calls**, if WhatsApp Web offers them in this browser | |

## Troubleshooting switches

| Variable | Effect |
|---|---|
| `RZAP_DISABLE_DMABUF=1` / `0` | Force the NVIDIA blank-window workaround on/off (auto-enabled with the proprietary driver). |
| `RZAP_USER_AGENT="..."` | Try a different browser user agent. |
| `RZAP_JS_CONSOLE=1` | Also print WhatsApp's JavaScript console (errors) to the terminal. |
| `RUST_LOG=debug` | More logging. |

## Reporting a problem

1. Quit RZap from the tray, then run it from a terminal and reproduce the problem:

   ```bash
   RUST_LOG=info RZAP_JS_CONSOLE=1 rzap 2>&1 | tee ~/rzap.log
   ```

2. Send `~/rzap.log` (it shows navigations, pop-ups, downloads, permission
   requests, title changes and JavaScript errors).
3. For layout or click problems, tray menu → **Web Inspector…** → *Console* tab
   shows errors live, and *Elements* lets you inspect what was clicked.

To reset the WhatsApp session, quit RZap and delete
`~/.local/share/io.github.labanux.rzap/webview`.
