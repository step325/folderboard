//! Folderboard desktop widgets: one small window per work folder.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod config;
mod error;
mod layout;
mod platform;
#[cfg(any(windows, test))]
mod show_desktop;
#[cfg(windows)]
mod stand_in;
mod store;
mod tray;
mod watch;
mod windows;

use tauri::{Manager, RunEvent};
use tauri_plugin_autostart::MacosLauncher;

fn main() {
    platform::prepare();
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| windows::add_or_report(app)))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, None))
        .invoke_handler(tauri::generate_handler![
            commands::state,
            commands::toggle,
            commands::choose_folder,
            commands::create_board,
            commands::open_board,
            commands::set_color,
            commands::add_widget,
            commands::remove_widget,
        ])
        .setup(|app| {
            app.manage(store::Store::load(app.path().app_config_dir()?)?);
            tray::build(app.handle())?;
            windows::open_all(app.handle())?;
            watch::start(app.handle().clone());
            #[cfg(windows)]
            show_desktop::start(app.handle().clone());
            Ok(())
        })
        .build(tauri::generate_context!());
    match app {
        Ok(app) => app.run(|app, event| match event {
            // Closing the last widget keeps the tray icon; only Quit ends the app.
            RunEvent::ExitRequested { api, code: None, .. } => api.prevent_exit(),
            RunEvent::Exit => app.state::<store::Store>().save_or_report(),
            _ => {}
        }),
        Err(e) => {
            eprintln!("folderboard: {e}");
            std::process::exit(1);
        }
    }
}
