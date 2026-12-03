//! System tray icon (shown by Cinnamon via libayatana-appindicator).

use tauri::{
    image::Image,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    AppHandle, Manager,
};

const TRAY_ID: &str = "rzap";
const ICON: &[u8] = include_bytes!("../icons/tray/rzap.png");
const ICON_UNREAD: &[u8] = include_bytes!("../icons/tray/rzap-unread.png");

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Show RZap", true, None::<&str>)?;
    let reload = MenuItem::with_id(app, "reload", "Reload WhatsApp", true, None::<&str>)?;
    let diagnostics = MenuItem::with_id(app, "diagnostics", "Diagnostics…", true, None::<&str>)?;
    let inspector = MenuItem::with_id(app, "inspector", "Web Inspector…", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit RZap", true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&show, &reload, &diagnostics, &inspector, &sep, &quit])?;

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(Image::from_bytes(ICON)?)
        .tooltip("RZap")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => crate::show_main_window(app),
            "reload" => {
                if let Some(w) = app.get_webview_window(crate::MAIN_WINDOW) {
                    let _ = w.eval("location.reload()");
                }
            }
            "diagnostics" => crate::open_diagnostics(app),
            #[cfg(target_os = "linux")]
            "inspector" => {
                if let Some(w) = app.get_webview_window(crate::MAIN_WINDOW) {
                    crate::show_main_window(app);
                    crate::webkit::open_inspector(&w);
                }
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

pub fn set_unread(app: &AppHandle, count: u32) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else { return };
    let bytes = if count > 0 { ICON_UNREAD } else { ICON };
    if let Ok(icon) = Image::from_bytes(bytes) {
        let _ = tray.set_icon(Some(icon));
    }
    let tooltip = if count > 0 { format!("RZap: {count} unread") } else { "RZap".into() };
    let _ = tray.set_tooltip(Some(tooltip));
}
