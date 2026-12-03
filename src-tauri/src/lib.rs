//! RZap: unofficial WhatsApp Web desktop client for Linux Mint.

mod diagnostics;
mod env;
#[cfg(target_os = "linux")]
mod files;
mod tray;
#[cfg(target_os = "linux")]
mod webkit;

use std::sync::atomic::{AtomicU32, Ordering};

use tauri::{
    webview::{DownloadEvent, NewWindowFeatures, PermissionKind, PermissionResponse},
    AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_opener::OpenerExt;

type NewWindowResponse = tauri::webview::NewWindowResponse<tauri::Wry>;

pub const WHATSAPP_URL: &str = "https://web.whatsapp.com/";
pub const MAIN_WINDOW: &str = "main";
pub const DIAGNOSTICS_WINDOW: &str = "diagnostics";
/// Icon name installed into the hicolor theme by the .deb.
pub const ICON_NAME: &str = "rzap";
/// Desktop entry name (without `.desktop`) installed by the .deb.
pub const DESKTOP_ENTRY: &str = "rzap";

/// WhatsApp Web only supports Chromium-class browsers, so we present a
/// current desktop Chrome user agent. Override with `RZAP_USER_AGENT`.
const DEFAULT_USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 \
     (KHTML, like Gecko) Chrome/143.0.0.0 Safari/537.36";

pub fn user_agent() -> String {
    std::env::var("RZAP_USER_AGENT").unwrap_or_else(|_| DEFAULT_USER_AGENT.into())
}

/// Unread count from WhatsApp's document title. The format varies
/// ("(3) WhatsApp", "WhatsApp (3)", localized variants), so like ZapZap we
/// take the digits in the title.
fn parse_unread(title: &str) -> u32 {
    let digits: String = title.chars().filter(char::is_ascii_digit).collect();
    digits.parse().unwrap_or(0)
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(MAIN_WINDOW) {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

pub fn open_diagnostics(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(DIAGNOSTICS_WINDOW) {
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let built = WebviewWindowBuilder::new(
        app,
        DIAGNOSTICS_WINDOW,
        WebviewUrl::App("index.html".into()),
    )
    .title("RZap Diagnostics")
    .inner_size(640.0, 720.0)
    .build();
    if let Err(e) = built {
        log::error!("could not open diagnostics window: {e}");
    }
}

pub(crate) fn desktop_notify(summary: &str, body: &str) {
    let (summary, body) = (summary.to_string(), body.to_string());
    std::thread::spawn(move || {
        let _ = notify_rust::Notification::new()
            .appname("RZap")
            .summary(&summary)
            .body(&body)
            .icon(ICON_NAME)
            .show();
    });
}

fn is_whatsapp_host(url: &tauri::Url) -> bool {
    url.host_str()
        .map(|h| h == "whatsapp.com" || h.ends_with(".whatsapp.com"))
        .unwrap_or(false)
}

/// A web link that belongs in the user's browser rather than in RZap.
fn is_external(url: &tauri::Url) -> bool {
    matches!(url.scheme(), "http" | "https") && !is_whatsapp_host(url)
}

fn open_in_browser(app: &AppHandle, url: &tauri::Url) {
    log::info!("opening external link in browser: {url}");
    if let Err(e) = app.opener().open_url(url.as_str(), None::<&str>) {
        log::warn!("could not open {url}: {e}");
    }
}

/// Sends WhatsApp's external link clicks through `window.open(url)`; see links.js.
const LINKS_JS: &str = include_str!("links.js");

/// Handles `window.open()` called without a URL, where the page sets the new
/// window's location afterwards. The popup starts hidden: an external
/// address goes to the browser and the popup closes; a WhatsApp page is shown.
fn popup_catcher(app: &AppHandle, features: NewWindowFeatures) -> NewWindowResponse {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let label = format!("popup-{}", NEXT.fetch_add(1, Ordering::Relaxed));
    let nav_app = app.clone();
    let nav_label = label.clone();
    let blank = "about:blank".parse().expect("valid URL");
    let built = WebviewWindowBuilder::new(app, &label, WebviewUrl::External(blank))
        .title("RZap")
        .visible(false)
        .window_features(features)
        .on_navigation(move |url| {
            log::info!("popup navigation: {url}");
            let Some(window) = nav_app.get_webview_window(&nav_label) else {
                return true;
            };
            if is_external(url) {
                open_in_browser(&nav_app, url);
                // Not from inside the navigation callback.
                let _ = nav_app.run_on_main_thread(move || {
                    let _ = window.destroy();
                });
                false
            } else {
                if url.scheme() != "about" {
                    let _ = window.show();
                }
                true
            }
        })
        .build();
    match built {
        Ok(window) => {
            // Nothing was ever loaded into it: don't leave it around hidden.
            let window2 = window.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(30));
                if !window2.is_visible().unwrap_or(true) {
                    let _ = window2.destroy();
                }
            });
            NewWindowResponse::Create { window }
        }
        Err(e) => {
            log::warn!("could not create popup window: {e}");
            NewWindowResponse::Deny
        }
    }
}

/// The page the main window loads. Debug builds accept `RZAP_URL` so link,
/// paste and drop handling can be tested against a local page.
fn start_url() -> tauri::Url {
    #[cfg(debug_assertions)]
    if let Some(url) = std::env::var("RZAP_URL").ok().and_then(|u| u.parse().ok()) {
        return url;
    }
    WHATSAPP_URL.parse().expect("valid URL")
}

fn create_main_window(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    let data_dir = app.path().app_data_dir()?.join("webview");
    let opener_app = app.clone();

    let window = WebviewWindowBuilder::new(app, MAIN_WINDOW, WebviewUrl::External(start_url()))
        .title("RZap")
        .inner_size(1100.0, 760.0)
        .min_inner_size(420.0, 500.0)
        .user_agent(&user_agent())
        .data_directory(data_dir)
        .initialization_script(LINKS_JS)
        .initialization_script(files::FILES_JS)
        // Tauri's own file-drop handler swallows drops on Linux, so WhatsApp never
        // saw dragged files. Let WebKit deliver them to the page as HTML5 drops.
        .disable_drag_drop_handler()
        .on_navigation(|url| {
            log::info!("navigation: {url}");
            true
        })
        .on_permission_request(|_, kind| {
            log::info!("permission request: {kind:?}");
            match kind {
                PermissionKind::Notifications
                | PermissionKind::Microphone
                | PermissionKind::Camera => PermissionResponse::Allow,
                PermissionKind::Geolocation => PermissionResponse::Deny,
                _ => PermissionResponse::Default,
            }
        })
        .on_new_window(move |url, features| {
            log::info!("new window request: {url}");
            if is_external(&url) {
                open_in_browser(&opener_app, &url);
                NewWindowResponse::Deny
            } else if url.as_str() == "about:blank" {
                // window.open() without a URL; the page sets its location afterwards.
                popup_catcher(&opener_app, features)
            } else {
                log::info!("allowing popup window: {url}");
                NewWindowResponse::Allow
            }
        })
        .on_document_title_changed(|window, title| {
            let unread = parse_unread(&title);
            log::info!("title changed: {title:?} -> unread {unread}");
            let label = if unread > 0 {
                format!("({unread}) RZap")
            } else {
                "RZap".into()
            };
            let _ = window.set_title(&label);
            tray::set_unread(window.app_handle(), unread);
        })
        .on_download(|_webview, event| {
            match event {
                DownloadEvent::Requested { url, destination } => {
                    log::info!("download {url} -> {}", destination.display());
                }
                DownloadEvent::Finished { url, path, success } => {
                    log::info!("download finished ({success}): {url}");
                    if success {
                        let name = path
                            .as_ref()
                            .and_then(|p| p.file_name())
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| "File".into());
                        desktop_notify("Download complete", &format!("{name} saved to Downloads"));
                    } else {
                        desktop_notify("Download failed", url.as_str());
                    }
                }
                _ => {}
            }
            true
        })
        .build()?;

    #[cfg(target_os = "linux")]
    webkit::setup(&window);

    Ok(window)
}

fn warn_if_media_packages_missing() {
    let plugins = diagnostics::plugins();
    let missing = diagnostics::missing_packages(&plugins);
    if !missing.is_empty() {
        let cmd = format!("sudo apt install {}", missing.join(" "));
        log::warn!("missing GStreamer packages, media may not work: {cmd}");
        desktop_notify(
            "RZap: media packages missing",
            &format!("Voice notes or videos may not work. Install them with:\n{cmd}"),
        );
    }
}

/// `rzap --diagnostics` opens the diagnostics window (also in a running instance).
fn wants_diagnostics(args: &[String]) -> bool {
    args.iter().skip(1).any(|a| a == "--diagnostics")
}

#[tauri::command]
fn diagnostics(app: AppHandle) -> diagnostics::Diagnostics {
    let data_dir = app
        .path()
        .app_data_dir()
        .unwrap_or_default()
        .join("webview");
    diagnostics::collect(&data_dir)
}

pub fn run() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    env::apply_webkit_workarounds();

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if wants_diagnostics(&args) {
                open_diagnostics(app);
            } else {
                show_main_window(app);
            }
        }))
        // The plugin's default script intercepts target="_blank" clicks and asks
        // over IPC to open them, which the WhatsApp window may not do (it has no
        // capabilities), so links did nothing. RZap handles links itself.
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .invoke_handler(tauri::generate_handler![diagnostics])
        .setup(|app| {
            let handle = app.handle();
            create_main_window(handle)?;
            tray::create(handle)?;
            warn_if_media_packages_missing();
            if wants_diagnostics(&std::env::args().collect::<Vec<_>>()) {
                open_diagnostics(handle);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing the WhatsApp window hides it to the tray; quit from the tray menu.
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == MAIN_WINDOW {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running RZap");
}

#[cfg(test)]
mod tests {
    use super::parse_unread;

    #[test]
    fn unread_from_title() {
        assert_eq!(parse_unread("(3) WhatsApp"), 3);
        assert_eq!(parse_unread("(120) WhatsApp"), 120);
        assert_eq!(parse_unread("WhatsApp"), 0);
        assert_eq!(parse_unread("(x) WhatsApp"), 0);
        assert_eq!(parse_unread("WhatsApp (7)"), 7);
        assert_eq!(parse_unread("WhatsApp • 12"), 12);
        assert_eq!(parse_unread(""), 0);
    }
}
