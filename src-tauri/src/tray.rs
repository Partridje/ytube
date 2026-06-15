use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager};

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Показать окно", true, None::<&str>)?;
    let clipboard = MenuItem::with_id(app, "clipboard", "Скачать из буфера", true, None::<&str>)?;
    let folder = MenuItem::with_id(app, "folder", "Открыть папку загрузок", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Выход", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &clipboard, &folder, &quit])?;

    TrayIconBuilder::new()
        .icon(tauri::image::Image::from_bytes(include_bytes!(
            "../icons/tray-yt.png"
        ))?)
        .icon_as_template(false)
        .menu(&menu)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.show();
                    let _ = win.set_focus();
                }
            }
            "clipboard" => {
                let _ = app.emit_to("main", "tray://download-clipboard", ());
            }
            "folder" => {
                if let Some(dir) = crate::commands::resolved_download_dir(app) {
                    use tauri_plugin_opener::OpenerExt;
                    let _ = app.opener().open_path(dir, None::<&str>);
                }
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}
