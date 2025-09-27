use tauri::{plugin, AppHandle};
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
pub fn tauri_dialog_open(app: tauri::AppHandle) -> String {
    let file_path = app.dialog().file().blocking_pick_file();
    match file_path {
        Some(ret) => ret.to_string(),
        None => String::from(""),
    }
}
