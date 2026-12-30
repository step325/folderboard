use tauri::menu::{CheckMenuItem, Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;

use crate::error::AppError;
use crate::windows;

fn italian() -> bool {
    let vars = ["LC_ALL", "LC_MESSAGES", "LANG"];
    let set = vars.iter().filter_map(|v| std::env::var(v).ok()).find(|v| !v.is_empty());
    set.is_some_and(|v| v.starts_with("it"))
}

/// Tray icon: the only control that is always reachable, whatever covers the desktop.
pub fn build(app: &AppHandle) -> Result<(), AppError> {
    let text = |it: &'static str, en: &'static str| if italian() { it } else { en };
    let new = MenuItem::with_id(app, "new", text("Nuovo widget", "New widget"), true, None::<&str>)?;
    let on = app.autolaunch().is_enabled().unwrap_or(false);
    let auto_text = text("Avvia all'accesso", "Start at login");
    let auto = CheckMenuItem::with_id(app, "auto", auto_text, true, on, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", text("Esci", "Quit"), true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&new, &auto, &quit])?;
    let mut tray = TrayIconBuilder::with_id("tray").tooltip("Folderboard").menu(&menu);
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.on_menu_event(move |app, event| match event.id().as_ref() {
        "new" => windows::add_or_report(app),
        "auto" => toggle_autostart(app, &auto),
        "quit" => app.exit(0),
        _ => {}
    })
    .build(app)?;
    Ok(())
}

fn toggle_autostart(app: &AppHandle, item: &CheckMenuItem<tauri::Wry>) {
    let manager = app.autolaunch();
    let on = manager.is_enabled().unwrap_or(false);
    let result = if on { manager.disable() } else { manager.enable() };
    if let Err(e) = result {
        eprintln!("folderboard: {e}");
    }
    let _ = item.set_checked(manager.is_enabled().unwrap_or(on));
}
