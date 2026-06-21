use crate::format::DownloadOptions;
use crate::history::{History, HistoryEntry};
use crate::queue::{Job, QueueManager};
use crate::settings::{self, Settings};
use crate::url::validate_url;
use tauri::{AppHandle, Manager, State};

fn data_path(app: &AppHandle, file: &str) -> std::path::PathBuf {
    app.path()
        .app_data_dir()
        .expect("app data dir")
        .join(file)
}

pub fn resolved_download_dir(app: &AppHandle) -> Option<String> {
    let configured = settings::load(&data_path(app, "settings.json"))
        .ok()
        .and_then(|s| s.download_dir);
    configured.or_else(|| {
        app.path()
            .download_dir()
            .ok()
            .map(|p| p.to_string_lossy().to_string())
    })
}

#[tauri::command]
pub async fn fetch_metadata(app: AppHandle, url: String) -> Result<String, String> {
    let url = validate_url(&url).map_err(|e| format!("{e:?}"))?;
    crate::ytdlp::fetch_metadata(&app, &url).await
}

#[tauri::command]
pub async fn start_download(
    app: AppHandle,
    queue: State<'_, QueueManager>,
    url: String,
    options: DownloadOptions,
) -> Result<(), String> {
    let url = validate_url(&url).map_err(|e| format!("{e:?}"))?;
    let settings = settings::load(&data_path(&app, "settings.json")).map_err(|e| e.to_string())?;
    let dir = settings
        .download_dir
        .clone()
        .or_else(|| app.path().download_dir().ok().map(|p| p.to_string_lossy().to_string()))
        .ok_or_else(|| "no download dir".to_string())?;
    let id = unique_id();
    let job = Job::new(id, url, options);
    queue
        .enqueue(app.clone(), job, dir, settings.filename_template)
        .await;
    Ok(())
}

#[tauri::command]
pub async fn list_jobs(queue: State<'_, QueueManager>) -> Result<Vec<Job>, String> {
    Ok(queue.snapshot().await)
}

#[tauri::command]
pub fn list_history(app: AppHandle) -> Result<Vec<HistoryEntry>, String> {
    History::new(data_path(&app, "history.json"))
        .list()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_settings(app: AppHandle) -> Result<Settings, String> {
    settings::load(&data_path(&app, "settings.json")).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_settings(app: AppHandle, new: Settings) -> Result<(), String> {
    settings::save(&data_path(&app, "settings.json"), &new).map_err(|e| e.to_string())
}

fn unique_id() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("job-{nanos}")
}

use crate::insight::{InsightEntry, InsightJob, InsightManager, InsightStore};

#[tauri::command]
pub async fn start_insight(
    app: AppHandle,
    insights: State<'_, InsightManager>,
    url: String,
) -> Result<(), String> {
    let url = validate_url(&url).map_err(|e| format!("{e:?}"))?;
    let settings = settings::load(&data_path(&app, "settings.json")).map_err(|e| e.to_string())?;
    let id = unique_insight_id();
    insights.start(app.clone(), id, url, settings.whisper_model, settings.claude_path).await;
    Ok(())
}

#[tauri::command]
pub async fn list_insights(insights: State<'_, InsightManager>) -> Result<Vec<InsightJob>, String> {
    Ok(insights.snapshot().await)
}

#[tauri::command]
pub fn list_insight_entries(app: AppHandle) -> Result<Vec<InsightEntry>, String> {
    InsightStore::new(data_path(&app, "insights.json")).list().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn delete_insight(
    app: AppHandle,
    insights: State<'_, InsightManager>,
    id: String,
) -> Result<(), String> {
    insights.forget(&id).await;
    InsightStore::new(data_path(&app, "insights.json")).remove(&id).map_err(|e| e.to_string())?;
    let _ = tauri::Emitter::emit(&app, "insights://changed", insights.snapshot().await);
    Ok(())
}

#[tauri::command]
pub fn export_insight(app: AppHandle, id: String) -> Result<String, String> {
    let entries = InsightStore::new(data_path(&app, "insights.json")).list().map_err(|e| e.to_string())?;
    let e = entries.into_iter().find(|e| e.id == id).ok_or_else(|| format!("insight {id} not found"))?;
    let dir = resolved_download_dir(&app).ok_or("no download dir")?;
    let safe: String = e.title.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).take(60).collect();
    let path = std::path::Path::new(&dir).join(format!("{safe}.md"));
    let mut md = format!("# {}\n\n{}\n\n## Ключевое\n", e.title, e.tldr);
    for p in &e.key_points { md.push_str(&format!("- {p}\n")); }
    std::fs::write(&path, md).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().to_string())
}

fn unique_insight_id() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    format!("ins-{}", SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos())
}
