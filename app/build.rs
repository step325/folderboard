fn main() {
    const COMMANDS: &[&str] =
        &["state", "toggle", "choose_folder", "create_board", "open_board", "set_color", "add_widget", "remove_widget"];
    let manifest = tauri_build::AppManifest::new().commands(COMMANDS);
    if let Err(e) = tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest)) {
        println!("cargo::error={e:#}");
    }
}
