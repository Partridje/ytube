use serde::{Deserialize, Serialize};
use crate::progress::Progress;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Summary {
    pub tldr: String,
    pub key_points: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InsightStage {
    DownloadingModel,
    Audio,
    Transcribing,
    Summarizing,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum InsightStatus {
    Running,
    Done,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct InsightJob {
    pub id: String,
    pub url: String,
    pub title: Option<String>,
    pub status: InsightStatus,
    pub stage: Option<InsightStage>,
    pub progress: Option<Progress>,
    pub summary: Option<Summary>,
    pub message: Option<String>,
    pub created_at: String,
    pub duration_secs: Option<u64>,
}

impl InsightJob {
    pub fn new(id: String, url: String) -> Self {
        Self {
            id, url, title: None,
            status: InsightStatus::Running,
            stage: Some(InsightStage::Audio),
            progress: None, summary: None, message: None,
            created_at: now_iso8601(),
            duration_secs: None,
        }
    }
    pub fn set_stage(&mut self, stage: InsightStage) { self.stage = Some(stage); self.progress = None; }
    pub fn set_progress(&mut self, p: Progress) { self.progress = Some(p); }
    pub fn finish_ok(&mut self, summary: Summary, duration_secs: u64) {
        self.status = InsightStatus::Done;
        self.summary = Some(summary);
        self.stage = None;
        self.duration_secs = Some(duration_secs);
    }
    pub fn finish_err(&mut self, message: String) {
        self.status = InsightStatus::Error;
        self.message = Some(message);
        self.stage = None;
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InsightEntry {
    pub id: String,
    pub url: String,
    pub title: String,
    pub tldr: String,
    pub key_points: Vec<String>,
    pub model: String,
    pub created_at: String,
}

pub struct InsightStore { path: std::path::PathBuf }

impl InsightStore {
    pub fn new(path: std::path::PathBuf) -> Self { Self { path } }
    pub fn list(&self) -> std::io::Result<Vec<InsightEntry>> {
        crate::store::load_json::<Vec<InsightEntry>>(&self.path)
    }
    pub fn add(&self, entry: InsightEntry) -> std::io::Result<()> {
        let mut v = self.list()?;
        v.insert(0, entry);
        crate::store::save_json(&self.path, &v)
    }
    pub fn remove(&self, id: &str) -> std::io::Result<()> {
        let v: Vec<InsightEntry> = self.list()?.into_iter().filter(|e| e.id != id).collect();
        crate::store::save_json(&self.path, &v)
    }
}

use std::collections::HashMap;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct InsightManager {
    jobs: Arc<Mutex<HashMap<String, InsightJob>>>,
}

impl InsightManager {
    pub fn new() -> Self { Self { jobs: Arc::new(Mutex::new(HashMap::new())) } }

    pub async fn insert(&self, job: InsightJob) {
        self.jobs.lock().await.insert(job.id.clone(), job);
    }
    pub async fn snapshot(&self) -> Vec<InsightJob> {
        self.jobs.lock().await.values().cloned().collect()
    }
    pub async fn mutate<F: FnOnce(&mut InsightJob)>(&self, id: &str, f: F) {
        let mut g = self.jobs.lock().await;
        if let Some(j) = g.get_mut(id) { f(j); }
    }
    pub async fn forget(&self, id: &str) { self.jobs.lock().await.remove(id); }

    async fn set<F: FnOnce(&mut InsightJob)>(&self, app: &AppHandle, id: &str, f: F) {
        self.mutate(id, f).await;
        let _ = app.emit("insights://changed", self.snapshot().await);
    }

    /// Spawn the full pipeline for `id`/`url`.
    pub async fn start(
        &self,
        app: AppHandle,
        id: String,
        url: String,
        model: crate::settings::WhisperModel,
        claude_path: Option<String>,
    ) {
        self.insert(InsightJob::new(id.clone(), url.clone())).await;
        let _ = app.emit("insights://changed", self.snapshot().await);

        let this = self.clone();
        tauri::async_runtime::spawn(async move {
            let started = std::time::Instant::now();
            let data_dir = app.path().app_data_dir().expect("app data dir");

            // Best-effort: fetch the video title so the card shows it instead of the URL.
            if let Ok(json) = crate::ytdlp::fetch_metadata(&app, &url).await {
                if let Some(t) = serde_json::from_str::<serde_json::Value>(&json)
                    .ok()
                    .and_then(|v| v.get("title").and_then(|x| x.as_str()).map(|s| s.to_string()))
                {
                    this.set(&app, &id, move |j| j.title = Some(t)).await;
                }
            }

            if crate::models::needs_download(&data_dir, model) {
                this.set(&app, &id, |j| j.set_stage(InsightStage::DownloadingModel)).await;
                let (ap, tp, ip) = (app.clone(), this.clone(), id.clone());
                if let Err(e) = crate::models::download(&data_dir, model, move |p| {
                    let (app, this, id) = (ap.clone(), tp.clone(), ip.clone());
                    tauri::async_runtime::spawn(async move { this.set(&app, &id, move |j| j.set_progress(p)).await; });
                }).await {
                    this.set(&app, &id, |j| j.finish_err(e)).await; return;
                }
            }

            this.set(&app, &id, |j| j.set_stage(InsightStage::Audio)).await;
            let wav = data_dir.join("tmp").join(format!("{id}.wav"));
            let _ = std::fs::create_dir_all(wav.parent().unwrap());
            let wav_s = wav.to_string_lossy().to_string();
            if let Err(e) = crate::audio::extract_audio(&app, &url, &wav_s).await {
                this.set(&app, &id, |j| j.finish_err(e)).await; return;
            }

            this.set(&app, &id, |j| j.set_stage(InsightStage::Transcribing)).await;
            let model_path = crate::models::model_path(&data_dir, model).to_string_lossy().to_string();
            let transcript = match crate::whisper::transcribe(&app, &model_path, &wav_s).await {
                Ok(t) => t,
                Err(e) => { let _ = std::fs::remove_file(&wav); this.set(&app, &id, |j| j.finish_err(e)).await; return; }
            };
            let _ = std::fs::remove_file(&wav);

            this.set(&app, &id, |j| j.set_stage(InsightStage::Summarizing)).await;
            let summary = match crate::claude::summarize(&app, claude_path.as_deref(), &transcript).await {
                Ok(s) => s,
                Err(e) => { this.set(&app, &id, |j| j.finish_err(e)).await; return; }
            };

            let title = this.snapshot().await.into_iter().find(|j| j.id == id)
                .and_then(|j| j.title).unwrap_or_else(|| url.clone());
            let entry = InsightEntry {
                id: id.clone(), url: url.clone(), title,
                tldr: summary.tldr.clone(), key_points: summary.key_points.clone(),
                model: format!("{model:?}").to_lowercase(), created_at: now_iso8601(),
            };
            let _ = InsightStore::new(data_dir.join("insights.json")).add(entry);
            let secs = started.elapsed().as_secs();
            this.set(&app, &id, move |j| j.finish_ok(summary, secs)).await;
        });
    }
}

impl Default for InsightManager {
    fn default() -> Self { Self::new() }
}

fn now_iso8601() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    format!("@{secs}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn job_lifecycle() {
        let mut j = InsightJob::new("i-1".into(), "https://x".into());
        assert_eq!(j.status, InsightStatus::Running);
        assert_eq!(j.stage, Some(InsightStage::Audio));
        j.set_stage(InsightStage::Transcribing);
        assert_eq!(j.stage, Some(InsightStage::Transcribing));
        let s = Summary { tldr: "T".into(), key_points: vec!["a".into()] };
        j.finish_ok(s.clone(), 12);
        assert_eq!(j.status, InsightStatus::Done);
        assert_eq!(j.summary, Some(s));
        assert_eq!(j.stage, None);
        assert_eq!(j.duration_secs, Some(12));
    }

    #[test]
    fn job_error_carries_message() {
        let mut j = InsightJob::new("i-1".into(), "https://x".into());
        j.finish_err("boom".into());
        assert_eq!(j.status, InsightStatus::Error);
        assert_eq!(j.message, Some("boom".to_string()));
    }

    #[test]
    fn entry_persists_newest_first() {
        let dir = tempfile::tempdir().unwrap();
        let store = InsightStore::new(dir.path().join("insights.json"));
        store.add(entry("a")).unwrap();
        store.add(entry("b")).unwrap();
        let ids: Vec<String> = store.list().unwrap().into_iter().map(|e| e.id).collect();
        assert_eq!(ids, vec!["b".to_string(), "a".to_string()]);
        store.remove("b").unwrap();
        assert_eq!(store.list().unwrap().len(), 1);
    }

    fn entry(id: &str) -> InsightEntry {
        InsightEntry {
            id: id.into(), url: "https://x".into(), title: "T".into(),
            tldr: "tl".into(), key_points: vec!["k".into()],
            model: "small".into(), created_at: "2026-06-21T00:00:00Z".into(),
        }
    }

    #[tokio::test]
    async fn manager_tracks_and_removes_jobs() {
        let m = InsightManager::new();
        m.insert(InsightJob::new("i-1".into(), "https://x".into())).await;
        assert_eq!(m.snapshot().await.len(), 1);
        m.mutate("i-1", |j| j.finish_err("x".into())).await;
        assert_eq!(m.snapshot().await[0].status, InsightStatus::Error);
        m.forget("i-1").await;
        assert!(m.snapshot().await.is_empty());
    }
}
