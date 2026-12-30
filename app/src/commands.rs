//! What the interface can ask for. The widget is always taken from the calling window,
//! so a page can never name a path or reach another widget.

use std::path::PathBuf;

use folderboard_core::{create, empty_board, parse, read, update, Board, Date, Edit, Metrics, BOARD_FILE};
use serde::Serialize;
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::config::COLORS;
use crate::error::AppError;
use crate::store::Store;
use crate::windows;

#[derive(Debug, Serialize)]
pub struct View {
    folder: Option<String>,
    color: String,
    today: Date,
    board: Option<Board>,
    metrics: Option<Metrics>,
}

fn folder(window: &WebviewWindow, store: &Store) -> Result<PathBuf, AppError> {
    store.get(windows::id_of(window)?)?.folder.ok_or(AppError::NoFolder)
}

fn view(window: &WebviewWindow, store: &Store) -> Result<View, AppError> {
    let widget = store.get(windows::id_of(window)?)?;
    let today = Date::today();
    let path = widget.folder.as_ref().map(|f| f.join(BOARD_FILE)).filter(|p| p.is_file());
    let board = path.map(|p| read(&p)).transpose()?.map(|src| parse(&src));
    let metrics = board.as_ref().map(|b| Metrics::of(b, today));
    let folder = widget.folder.map(|f| f.display().to_string());
    Ok(View { folder, color: widget.color, today, board, metrics })
}

#[tauri::command]
pub async fn state(window: WebviewWindow, store: State<'_, Store>) -> Result<View, AppError> {
    view(&window, &store)
}

#[tauri::command]
pub async fn toggle(
    window: WebviewWindow,
    store: State<'_, Store>,
    line: usize,
    text: String,
) -> Result<View, AppError> {
    update(&folder(&window, &store)?.join(BOARD_FILE), &[Edit::ToggleLine { line, text }])?;
    view(&window, &store)
}

#[tauri::command]
pub async fn choose_folder(app: AppHandle, window: WebviewWindow, store: State<'_, Store>) -> Result<View, AppError> {
    let id = windows::id_of(&window)?;
    let dialog = app.dialog().file();
    // Without an owner, Windows may open the dialog behind the window in use.
    #[cfg(windows)]
    let dialog = dialog.set_parent(&window);
    let picked = dialog.blocking_pick_folder().and_then(|p| p.into_path().ok());
    if let Some(path) = picked {
        store.edit(id, |w| w.folder = Some(path))?;
    }
    view(&window, &store)
}

#[tauri::command]
pub async fn create_board(window: WebviewWindow, store: State<'_, Store>) -> Result<View, AppError> {
    let dir = folder(&window, &store)?;
    let title = dir.file_name().map_or_else(|| "Board".into(), |n| n.to_string_lossy().into_owned());
    create(&dir, &empty_board(&title))?;
    view(&window, &store)
}

#[tauri::command]
pub async fn open_board(app: AppHandle, window: WebviewWindow, store: State<'_, Store>) -> Result<(), AppError> {
    let path = folder(&window, &store)?.join(BOARD_FILE);
    Ok(app.opener().open_path(path.to_string_lossy(), None::<&str>)?)
}

#[tauri::command]
pub async fn set_color(window: WebviewWindow, store: State<'_, Store>, color: String) -> Result<View, AppError> {
    if !COLORS.contains(&color.as_str()) {
        return Err(AppError::BadColor);
    }
    store.edit(windows::id_of(&window)?, |w| w.color = color)?;
    view(&window, &store)
}

#[tauri::command]
pub async fn add_widget(app: AppHandle) -> Result<(), AppError> {
    windows::add(&app)
}

/// Forgets the widget. The folder and its board are not touched.
#[tauri::command]
pub async fn remove_widget(window: WebviewWindow, store: State<'_, Store>) -> Result<(), AppError> {
    let id = windows::id_of(&window)?;
    store.update(|c| c.widgets.retain(|w| w.id != id))?;
    Ok(window.destroy()?)
}
