mod audio;
mod claude;
mod commands;
mod format;
mod history;
mod insight;
mod models;
mod progress;
mod queue;
mod settings;
mod store;
mod tray;
mod url;
mod whisper;
mod ytdlp;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_opener::init())
        .manage(crate::queue::QueueManager::new(3))
        .manage(crate::insight::InsightManager::new())
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            crate::tray::setup_tray(app.handle())?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::fetch_metadata,
            commands::start_download,
            commands::list_jobs,
            commands::list_history,
            commands::get_settings,
            commands::save_settings,
            commands::start_insight,
            commands::list_insights,
            commands::list_insight_entries,
            commands::delete_insight,
            commands::export_insight,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
