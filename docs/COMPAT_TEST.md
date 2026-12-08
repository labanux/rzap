# WebKitGTK compatibility test (Linux Mint 22.3)

This test checks whether WhatsApp Web works well enough on WebKitGTK.
If it fails, we fall back to Qt WebEngine (see `DECISIONS.md`).

**Status (0.1.3):** the core works. Login, saved sessions, messaging,
sending media, notifications, the tray, downloads, user profiles, documents
crash recovery, paste / drag-and-drop and external links are confirmed on
real hardware.
Voice notes, video/GIF playback, spell-check, calls and the unread
indicator still need checking.

## Tested environment

| | |
|---|---|
| RZap | 0.1.0 – 0.1.3 |
| OS | Linux Mint 22.3, X11 / Cinnamon |
| WebKitGTK | 2.52.6 (Ubuntu 24.04 `noble-updates`) |
| GPU | AMD (the NVIDIA workaround is not active) |
| GStreamer plugins | All 8 present (installed via `Recommends`) |
| Spell-check | `en_US` (follows the system locale) |

## Install / upgrade

Download `rzap_<version>_amd64.deb` from a GitHub Release or a CI run
(artifact `rzap-deb`), then:

```bash
sudo apt install ./rzap_<version>_amd64.deb
```

- `apt` also installs the recommended media packages.
- Installing from `~/Downloads` prints
  `N: Download is performed unsandboxed as root…`. This is harmless.
- **An upgrade does not restart a running RZap.** Quit it from the tray, or
  run `pkill -x rzap`, then start it again. Check the version under
  **Diagnostics** in the tray menu.

## Checklist

Legend: ✅ works · ❌ fails · ⏳ not yet tested · — not reported.
Include **Diagnostics → Copy as text** (tray menu or `rzap --diagnostics`) with each report.

| # | Check | Result | Notes |
|---|---|---|---|
| 1 | App opens, WhatsApp shows the QR code (no "update your browser" page) | ✅ | Chrome user agent accepted |
| 2 | Link the phone; chats load; session survives quit + restart | ✅ | |
| 3 | Send/receive text, emoji, reactions | ✅ | |
| 4 | Send image, video, document (file picker opens) | ✅ | |
| 5 | Paste an image from the clipboard; drag-and-drop a file | ✅ | Failed in 0.1.2; fixed in 0.1.3 (see below) |
| 6 | Play a received **voice note** | ⏳ | |
| 7 | **Record and send** a voice note (microphone prompt, then audio sent) | ⏳ | Log should show `permission request: Microphone` |
| 8 | Play a received video and a GIF/sticker | ⏳ | |
| 9 | Desktop notification on new message (window hidden) | ✅ | |
| 10 | Clicking the notification opens RZap **on that chat** | ✅ | |
| 11 | Tray icon visible in the Cinnamon panel; menu works | ✅ | |
| 11b | Tray red dot with unread messages | ⏳ | Did not show in 0.1.0. Fix in 0.1.1 needs confirming; see below |
| 12 | Closing the window hides to tray; Quit from tray exits | ✅ | |
| 13 | Launching `rzap` again focuses the existing window (single instance) | ✅ | |
| 14 | Download a document; it lands in ~/Downloads with a "Download complete" notification | ✅ | |
| 14b | Open a document sent by someone else (in-app PDF viewer) | ✅ | Viewer loads from `webtp.whatsapp.net/pdf-viewer` |
| 15 | External links open in the default browser | ✅ | Failed in 0.1.2; fixed in 0.1.3 (see below) |
| 16 | Spell-check underlines typos (right-click suggestions) | ⏳ | |
| 17 | Window is not blank/white on your GPU | ✅ | AMD |
| 18 | CPU/RAM after 30 minutes idle (System Monitor) | ✅ | |
| 19 | Voice/video **calls**, if WhatsApp Web offers them in this browser | ⏳ | |
| 20 | Open a contact's profile by clicking their name or phone number | ✅ | |
| 21 | Recovers after the WebKit process is killed or crashes (0.1.2) | ✅ | Auto-reload confirmed on Mint |
| 22 | Open the **Status** tab; status updates load and can be viewed | ❌ | Reported on 0.1.3: only a loading spinner, never shows. Cause not found yet; needs a log (see below) |

### Status tab (22)

Nothing in RZap touches WhatsApp's Status. The spinner means WhatsApp Web's
own request or script for Status never finishes in WebKitGTK. To find out why,
run RZap from a terminal, open the **Status** tab, wait about 30 seconds, then
send `~/rzap.log` (see *Reporting a problem*). Also send what the **Console**
and **Network** tabs of **Web Inspector…** show (failed or pending requests).

### Red dot (11b)

The unread count comes from WhatsApp's page title. With the window hidden and
an unread message, the log should show a line like:

```
title changed: "(1) WhatsApp" -> unread 1
```

If the title stays `"WhatsApp"` even with unread messages, WhatsApp no longer
puts the count in the title. RZap would then need to read it from the page instead.

### Paste and drag-and-drop (5), 0.1.3

Try each of these in a chat's message box. Each should open WhatsApp's
preview with the file, ready to send:

- Take a screenshot to the clipboard (e.g. **Shift+PrtSc**, or right-click an image in a browser → *Copy Image*), then **Ctrl+V**.
- Copy a file in Nemo (**Ctrl+C**), then **Ctrl+V** in RZap.
- Drag a file from Nemo or the desktop onto the chat.
- Copying and pasting plain text must still work as before.

The log shows `pasting a image/png image from the clipboard`, `pasting 1 file(s)`
or `files dropped: 1`. Up to 100 MB at a time. For larger files, use the
attach button (📎). Pasting through the right-click menu is not covered yet;
use **Ctrl+V**.

### External links (15), 0.1.3

Click a link in a message (for example `https://example.com`). It should open
in your default browser, and RZap should stay on WhatsApp. The log shows
`opening external link in browser: …`.

## Issues found and fixed

| Version | Issue | Fix |
|---|---|---|
| 0.1.0 → 0.1.1 | Tray red dot never showed | The unread count is read from any digits in the title (the format varies), like ZapZap does. *Awaiting confirmation.* |
| 0.1.1 → 0.1.2 | After killing the `WebKitWebProcess`, RZap showed a blank window, including on relaunch (single instance re-focused the dead window) | Automatic reload when the web process dies (max 3 per minute, then a notification asks you to use **Tray → Reload WhatsApp**) |
| 0.1.0 | Documents and user profiles seemed not to open | Not reproducible after restarting. Probably the dead-web-process state above |
| 0.1.2 → 0.1.3 | Links in messages did nothing (#15). Tauri's opener plugin took over `target="_blank"` clicks and asked over IPC to open them, but the WhatsApp window has no IPC permissions, so the request was rejected | Plugin link handling turned off. External link clicks go through RZap's new-window handler to the default browser. Same-tab links and `window.open()` popups to other sites go there too, instead of replacing WhatsApp or opening a bare window. Confirmed on Mint. |
| 0.1.2 → 0.1.3 | Paste an image / drag-and-drop a file did nothing (#5). Tauri's drop handler swallowed file drops. WebKitGTK also gives the page no files for a pasted image or a dropped file | Tauri's drop handler disabled. RZap reads pasted images, files copied in a file manager, and dropped files itself, then hands them to WhatsApp the way Chrome would. Confirmed on Mint. |

## Known harmless console messages

These show up with `RZAP_JS_CONSOLE=1`. They need no action unless something looks broken:

- `Invalid value for <circle> attribute r="calc(...)"` / `<rect> width/height="calc(...)"`:
  WebKit doesn't accept `calc()` in some SVG attributes. At worst a few round
  progress or status rings draw slightly off.
- `AES-CBC and AES-CTR do not provide authentication…`, `Unrecognized
  Content-Security-Policy directive 'manifest-src'`, `preloaded but not used`,
  `ErrorUtils caught an error`: WhatsApp's own warnings.

## Troubleshooting switches

| Variable | Effect |
|---|---|
| `RZAP_DISABLE_DMABUF=1` / `0` | Force the NVIDIA blank-window workaround on/off (auto-enabled with the proprietary driver). |
| `RZAP_USER_AGENT="..."` | Try a different browser user agent. |
| `RZAP_JS_CONSOLE=1` | Also print WhatsApp's JavaScript console (errors) to the terminal. |
| `RUST_LOG=debug` | More logging. |

## Reporting a problem

1. Quit RZap from the tray (or `pkill -x rzap`), then run it from a terminal and reproduce the problem:

   ```bash
   RUST_LOG=info RZAP_JS_CONSOLE=1 rzap 2>&1 | tee ~/rzap.log
   ```

2. Send `~/rzap.log`. It shows navigations, pop-ups, downloads, permission
   requests, title changes, web-process crashes and JavaScript errors.
3. For layout or click problems, open **Web Inspector…** from the tray menu.
   The *Console* tab shows errors live, and *Elements* lets you inspect what was clicked.

If the window goes blank, use **Tray → Reload WhatsApp**. If that doesn't help, run `pkill -x rzap` and restart.

To reset the WhatsApp session, quit RZap and delete
`~/.local/share/io.github.labanux.rzap/webview`.
