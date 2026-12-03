//! Pasting and dropping files into WhatsApp.
//!
//! WebKitGTK does not hand the page the files of a paste (a pasted image
//! arrives as an empty clipboard) or of a drop from the desktop (only file
//! inputs get them). RZap reads them here and gives them to the page through
//! the helpers in `files.js`.

use std::{
    cell::RefCell,
    path::{Path, PathBuf},
};

use gtk::{gdk, gio, glib, prelude::*};
use serde_json::{json, Value};
use webkit2gtk::{WebView, WebViewExt};

/// Injected into the WhatsApp page; defines `window.__rzapFiles`.
pub const FILES_JS: &str = include_str!("files.js");

/// Files are passed to the page in memory, so keep a sane upper bound.
/// Larger files can still be sent with WhatsApp's attach button.
const MAX_TOTAL_BYTES: u64 = 100 * 1024 * 1024;

/// Clipboard image formats, in order of preference.
const IMAGE_TYPES: [&str; 4] = ["image/png", "image/jpeg", "image/gif", "image/webp"];

struct Drag {
    paths: Vec<PathBuf>,
    /// GTK sends drag-leave just before drag-drop, so a leave only counts
    /// once the main loop is idle again without a drop.
    leaving: bool,
}

thread_local! {
    static DRAG: RefCell<Option<Drag>> = const { RefCell::new(None) };
}

pub fn setup(webview: &WebView) {
    webview.connect_key_press_event(|webview, event| {
        if is_paste_key(event) && paste_files(webview) {
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });

    // WebKit asks for the drag data while the pointer moves over the window,
    // and again on drop. Signal handlers run before WebKit's own, which still
    // runs afterwards (the page then gets WebKit's file-less events, which
    // files.js swallows while it relays the real ones).
    webview.connect_drag_data_received(|webview, _ctx, _x, _y, data, _info, _time| {
        let paths = local_files(data.uris().iter().map(|u| u.as_str()));
        if paths.is_empty() {
            return;
        }
        let started = DRAG.with(|d| {
            let mut d = d.borrow_mut();
            let new = d.as_ref().map_or(true, |drag| drag.paths != paths);
            if new {
                *d = Some(Drag {
                    paths: paths.clone(),
                    leaving: false,
                });
            } else if let Some(drag) = d.as_mut() {
                drag.leaving = false;
            }
            new
        });
        if started {
            log::info!("file drag over the window: {} file(s)", paths.len());
            let meta: Vec<Value> = paths
                .iter()
                .map(|p| json!({ "name": file_name(p), "type": mime_type(p) }))
                .collect();
            run_js(
                webview,
                &format!("window.__rzapFiles.dragStart({})", Value::from(meta)),
            );
        }
    });

    webview.connect_drag_motion(|_, _, _, _, _| {
        DRAG.with(|d| {
            if let Some(drag) = d.borrow_mut().as_mut() {
                drag.leaving = false;
            }
        });
        false // let WebKit handle it
    });

    webview.connect_drag_leave(|webview, _, _| {
        let active = DRAG.with(|d| match d.borrow_mut().as_mut() {
            Some(drag) => {
                drag.leaving = true;
                true
            }
            None => false,
        });
        if !active {
            return;
        }
        let webview = webview.clone();
        glib::idle_add_local_once(move || {
            let cancelled = DRAG.with(|d| {
                let mut d = d.borrow_mut();
                if d.as_ref().is_some_and(|drag| drag.leaving) {
                    *d = None;
                    true
                } else {
                    false
                }
            });
            if cancelled {
                run_js(&webview, "window.__rzapFiles.dragCancel()");
            }
        });
    });

    webview.connect_drag_drop(|webview, _, _, _, _| {
        if let Some(drag) = DRAG.with(|d| d.borrow_mut().take()) {
            log::info!("files dropped: {}", drag.paths.len());
            match read_files(&drag.paths) {
                Ok(files) => run_js(webview, &format!("window.__rzapFiles.drop({files})")),
                Err(e) => {
                    run_js(webview, "window.__rzapFiles.dragCancel()");
                    too_large(&e);
                }
            }
        }
        false // let WebKit finish the drop (file inputs, drag feedback)
    });
}

fn run_js(webview: &WebView, script: &str) {
    webview.evaluate_javascript(script, None, None, None::<&gio::Cancellable>, |result| {
        if let Err(e) = result {
            log::warn!("page script failed: {e}");
        }
    });
}

/// Ctrl+V or Shift+Insert.
fn is_paste_key(event: &gdk::EventKey) -> bool {
    use gdk::keys::constants as key;
    let state = event.state();
    let ctrl = state.contains(gdk::ModifierType::CONTROL_MASK);
    let shift = state.contains(gdk::ModifierType::SHIFT_MASK);
    let alt = state.contains(gdk::ModifierType::MOD1_MASK);
    let k = event.keyval();
    (ctrl && !alt && (k == key::v || k == key::V)) || (shift && !ctrl && !alt && k == key::Insert)
}

/// Pastes the clipboard's files or image into the page. Returns false when
/// the clipboard holds neither, so WebKit pastes text as usual.
fn paste_files(webview: &WebView) -> bool {
    let clipboard = gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD);
    let Some(targets) = clipboard.wait_for_targets() else {
        return false;
    };
    let targets: Vec<String> = targets.iter().map(|a| a.name().to_string()).collect();
    let has = |t: &str| targets.iter().any(|x| x == t);

    // Files copied in a file manager (Nemo, Nautilus, ...).
    let paths = copied_files(&clipboard, &has);
    if !paths.is_empty() {
        log::info!("pasting {} file(s) from the clipboard", paths.len());
        match read_files(&paths) {
            Ok(files) => run_js(webview, &format!("window.__rzapFiles.paste({files}, null)")),
            Err(e) => too_large(&e),
        }
        return true;
    }

    // An image, e.g. a screenshot or "Copy image" in a browser.
    let Some((mime, bytes)) = clipboard_image(&clipboard, &has) else {
        return false;
    };
    log::info!(
        "pasting a {mime} image from the clipboard ({} bytes)",
        bytes.len()
    );
    let ext = mime.trim_start_matches("image/").replace("jpeg", "jpg");
    let file = json!({
        "name": format!("Pasted image.{ext}"),
        "type": mime,
        "data": glib::base64_encode(&bytes).as_str(),
    });
    // Spreadsheets and office apps put both a picture and the text on the
    // clipboard; pass both and let WhatsApp choose, like a browser does.
    let text = if has("UTF8_STRING") || has("text/plain;charset=utf-8") || has("text/plain") {
        clipboard.wait_for_text().map(|t| t.to_string())
    } else {
        None
    };
    run_js(
        webview,
        &format!("window.__rzapFiles.paste([{file}], {})", Value::from(text)),
    );
    true
}

fn copied_files(clipboard: &gtk::Clipboard, has: &dyn Fn(&str) -> bool) -> Vec<PathBuf> {
    if has("x-special/gnome-copied-files") {
        if let Some(data) =
            clipboard.wait_for_contents(&gdk::Atom::intern("x-special/gnome-copied-files"))
        {
            // "copy" or "cut", then one URI per line.
            let text = String::from_utf8_lossy(&data.data()).into_owned();
            let paths = local_files(text.lines().skip(1));
            if !paths.is_empty() {
                return paths;
            }
        }
    }
    if has("text/uri-list") {
        let uris = clipboard.wait_for_uris();
        return local_files(uris.iter().map(|u| u.as_str()));
    }
    Vec::new()
}

fn clipboard_image(
    clipboard: &gtk::Clipboard,
    has: &dyn Fn(&str) -> bool,
) -> Option<(String, Vec<u8>)> {
    for mime in IMAGE_TYPES.iter().filter(|m| has(m)) {
        if let Some(data) = clipboard.wait_for_contents(&gdk::Atom::intern(mime)) {
            let bytes = data.data();
            if !bytes.is_empty() {
                return Some((mime.to_string(), bytes));
            }
        }
    }
    // Other image formats: let GTK convert to PNG.
    if clipboard.wait_is_image_available() {
        let png = clipboard
            .wait_for_image()?
            .save_to_bufferv("png", &[])
            .ok()?;
        return Some(("image/png".into(), png));
    }
    None
}

/// Regular local files among `uris` (file:// only; folders and remote URIs are skipped).
fn local_files<'a>(uris: impl Iterator<Item = &'a str>) -> Vec<PathBuf> {
    uris.map(str::trim)
        .filter(|u| u.starts_with("file://"))
        .filter_map(|u| gio::File::for_uri(u).path())
        .filter(|p| p.is_file())
        .collect()
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".into())
}

fn mime_type(path: &Path) -> String {
    let (content_type, _) = gio::content_type_guess(Some(path), None);
    gio::content_type_get_mime_type(&content_type)
        .map(|m| m.to_string())
        .unwrap_or_else(|| "application/octet-stream".into())
}

/// The files as a JSON array of {name, type, data (base64)}.
fn read_files(paths: &[PathBuf]) -> Result<String, String> {
    let total: u64 = paths
        .iter()
        .filter_map(|p| std::fs::metadata(p).ok())
        .map(|m| m.len())
        .sum();
    if total > MAX_TOTAL_BYTES {
        return Err(format!("{} MB", total / (1024 * 1024)));
    }
    let mut files = Vec::with_capacity(paths.len());
    for path in paths {
        match std::fs::read(path) {
            Ok(bytes) => files.push(json!({
                "name": file_name(path),
                "type": mime_type(path),
                "data": glib::base64_encode(&bytes).as_str(),
            })),
            Err(e) => log::warn!("could not read {}: {e}", path.display()),
        }
    }
    Ok(Value::from(files).to_string())
}

fn too_large(size: &str) {
    log::warn!("files too large to paste or drop ({size})");
    crate::desktop_notify(
        "RZap: files too large",
        &format!(
            "These files are {size}. Paste and drag-and-drop work up to {} MB; \
             use WhatsApp's attach button (\u{1F4CE}) for larger files.",
            MAX_TOTAL_BYTES / (1024 * 1024)
        ),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_files_keeps_existing_file_uris_only() {
        let dir = std::env::temp_dir();
        let file = dir.join("rzap-files-test.txt");
        std::fs::write(&file, b"x").unwrap();
        let uri = glib::filename_to_uri(&file, None).unwrap();
        let input = [
            uri.as_str(),
            "https://example.com/a.png",
            "file:///does/not/exist.png",
            "",
        ];
        assert_eq!(local_files(input.into_iter()), vec![file.clone()]);
        let _ = std::fs::remove_file(file);
    }
}
