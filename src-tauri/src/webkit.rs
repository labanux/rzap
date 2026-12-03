//! Direct WebKitGTK integration for things Tauri does not expose:
//! native notifications (with click-to-open-chat), spell-checking, crash
//! recovery, and pasting/dropping files (see `files.rs`).

use std::{
    cell::RefCell,
    collections::HashMap,
    time::{Duration, Instant},
};

use tauri::{AppHandle, Manager, WebviewWindow};
use webkit2gtk::{
    Notification, NotificationExt, SecurityOrigin, SettingsExt, WebContextExt, WebInspectorExt,
    WebViewExt,
};

thread_local! {
    /// Notifications currently on screen, by WebKit notification id.
    /// WebKit objects are not `Send`, so they live on the GTK main thread.
    static ACTIVE: RefCell<HashMap<u64, Notification>> = RefCell::new(HashMap::new());

    /// When the web process last died, to stop reloading in a crash loop.
    static CRASHES: RefCell<Vec<Instant>> = const { RefCell::new(Vec::new()) };
}

/// Auto-reloads allowed within `CRASH_WINDOW` before giving up.
const MAX_AUTO_RELOADS: usize = 3;
const CRASH_WINDOW: Duration = Duration::from_secs(60);

/// Spell-check languages: the user's locale plus en_US.
/// Dictionaries come from the system (hunspell-* packages via enchant).
pub fn spellcheck_languages() -> Vec<String> {
    let mut langs = Vec::new();
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(var) {
            let code = v.split(['.', '@']).next().unwrap_or_default();
            if !code.is_empty() && code != "C" && code != "POSIX" {
                langs.push(code.to_string());
                break;
            }
        }
    }
    if !langs.iter().any(|l| l == "en_US") {
        langs.push("en_US".into());
    }
    langs
}

pub fn setup(window: &WebviewWindow) {
    let app = window.app_handle().clone();
    let result = window.with_webview(move |platform| {
        let webview = platform.inner();

        // RZAP_JS_CONSOLE=1 copies WhatsApp's JavaScript console to stdout,
        // so errors can be shared from a terminal.
        if std::env::var("RZAP_JS_CONSOLE").is_ok_and(|v| v == "1") {
            if let Some(settings) = WebViewExt::settings(&webview) {
                settings.set_enable_write_console_messages_to_stdout(true);
            }
        }

        if let Some(ctx) = webview.context() {
            ctx.set_spell_checking_enabled(true);
            let langs = spellcheck_languages();
            let refs: Vec<&str> = langs.iter().map(String::as_str).collect();
            ctx.set_spell_checking_languages(&refs);

            // Pre-grant notifications so WhatsApp does not show its
            // "turn on notifications" banner on every start.
            let origin = SecurityOrigin::for_uri(crate::WHATSAPP_URL);
            ctx.initialize_notification_permissions(&[&origin], &[]);
        }

        // If the WebKit web process dies (crash, out of memory, or killed), the
        // window would stay blank. Reload it, like a browser's crashed tab.
        webview.connect_web_process_terminated(|webview, reason| {
            log::warn!("WhatsApp web process terminated: {reason:?}");
            let now = Instant::now();
            let recent = CRASHES.with(|c| {
                let mut c = c.borrow_mut();
                c.retain(|t| now.duration_since(*t) < CRASH_WINDOW);
                c.push(now);
                c.len()
            });
            if recent > MAX_AUTO_RELOADS {
                log::error!("web process keeps terminating; not reloading automatically");
                crate::desktop_notify(
                    "RZap: WhatsApp keeps crashing",
                    "Use the tray menu \u{2192} Reload WhatsApp, or restart RZap.",
                );
                return;
            }
            let webview = webview.clone();
            webkit2gtk::glib::timeout_add_local_once(Duration::from_millis(500), move || {
                log::info!("reloading WhatsApp after web process termination");
                webview.reload();
            });
        });

        crate::files::setup(&webview);

        webview.connect_show_notification(move |_webview, notification| {
            show_notification(&app, notification);
            true // handled: suppress WebKit's own notification
        });
    });
    if let Err(e) = result {
        log::error!("failed to set up WebKitGTK integration: {e}");
    }
}

/// Escapes text for the freedesktop notification body, which may be
/// interpreted as markup by the notification server.
fn escape_markup(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn show_notification(app: &AppHandle, notification: &Notification) {
    let id = notification.id();
    let title = notification.title().map(|s| s.to_string()).unwrap_or_default();
    let body = notification.body().map(|s| s.to_string()).unwrap_or_default();

    ACTIVE.with(|a| a.borrow_mut().insert(id, notification.clone()));
    notification.connect_closed(move |n| {
        ACTIVE.with(|a| a.borrow_mut().remove(&n.id()));
    });

    let app = app.clone();
    std::thread::spawn(move || {
        let shown = notify_rust::Notification::new()
            .appname("RZap")
            .summary(&title)
            .body(&escape_markup(&body))
            .icon(crate::ICON_NAME)
            .action("default", "Open")
            .hint(notify_rust::Hint::DesktopEntry(crate::DESKTOP_ENTRY.into()))
            .hint(notify_rust::Hint::Category("im.received".into()))
            .show();
        match shown {
            Ok(handle) => handle.wait_for_action(|action| {
                if action == "default" {
                    let app2 = app.clone();
                    let _ = app.run_on_main_thread(move || {
                        // Tells WhatsApp the notification was clicked, so it opens that chat.
                        if let Some(n) = ACTIVE.with(|a| a.borrow_mut().remove(&id)) {
                            n.clicked();
                        }
                        crate::show_main_window(&app2);
                    });
                }
            }),
            Err(e) => log::warn!("could not show notification: {e}"),
        }
    });
}

/// Opens the WebKit Web Inspector for the WhatsApp page (tray menu).
pub fn open_inspector(window: &WebviewWindow) {
    let result = window.with_webview(|platform| {
        let webview = platform.inner();
        if let Some(settings) = WebViewExt::settings(&webview) {
            settings.set_enable_developer_extras(true);
        }
        if let Some(inspector) = webview.inspector() {
            inspector.show();
        }
    });
    if let Err(e) = result {
        log::error!("could not open the Web Inspector: {e}");
    }
}
