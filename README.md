<p align="center"><img src="src-tauri/icons/128x128.png" width="96" alt="RZap logo"></p>

# RZap

An unofficial WhatsApp Web desktop client for **Linux Mint**, written in Rust
with [Tauri v2](https://v2.tauri.app/) and the system WebKitGTK.
It's a lightweight take on the ideas behind [ZapZap](https://github.com/rafatosta/zapzap).

> **Status: compatibility test build (0.1.3).** We are checking how well WhatsApp Web
> works on WebKitGTK. Results and open checks: [docs/COMPAT_TEST.md](docs/COMPAT_TEST.md).

RZap is not affiliated with, endorsed by, or sponsored by WhatsApp or Meta.

## Features (v0.1)

- WhatsApp Web in its own window, with a persistent session
- Native desktop notifications; clicking one opens the chat
- Tray icon with an unread indicator; closing the window hides it to the tray
- Paste images (Ctrl+V) and files copied in the file manager; drag and drop files into a chat
- Downloads saved to `~/Downloads`, with a notification when done
- Spell-checking with the system Hunspell dictionaries
- External links open in your default browser
- Reloads WhatsApp automatically if the WebKit web process crashes
- `rzap --diagnostics` shows WebKitGTK, GPU and media-plugin status

## Known Limitations

1. Only verified working on Linux Mint 22.3
2. Does not support multiple accounts
3. Paste and drag-and-drop take up to 100 MB at a time; use WhatsApp's attach button (📎) for larger files
4. Pasting files through the right-click menu doesn't work yet; use Ctrl+V
5. The **Status** tab shows only a loading spinner (reported on 0.1.3, cause under investigation)

## Install (Linux Mint 22.3 / Ubuntu 24.04)

Download the `.deb` from [Releases](https://github.com/labanux/rzap/releases), then:

```bash
sudo apt install ./rzap_0.1.3_amd64.deb
```

## Build from source

```bash
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev build-essential
```

```bash
npm ci
```

```bash
npx tauri build --bundles deb
```

The package is written to `src-tauri/target/release/bundle/deb/`.
For development, run `npx tauri dev`.

## Releasing

Bump `version` in `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` and `package.json`,
add a `<release>` entry to `packaging/io.github.labanux.rzap.metainfo.xml`,
then push a tag `vX.Y.Z`. CI builds the `.deb` and creates a draft GitHub Release.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
