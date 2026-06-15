use crate::format::DownloadOptions;
use crate::progress::Progress;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum JobStatus {
    Queued,
    Running,
    Done,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct Job {
    pub id: String,
    pub url: String,
    pub title: Option<String>,
    pub options: DownloadOptions,
    pub status: JobStatus,
    pub message: Option<String>,
    pub progress: Option<Progress>,
}

impl Job {
    pub fn new(id: String, url: String, options: DownloadOptions) -> Self {
        Self { id, url, title: None, options, status: JobStatus::Queued, message: None, progress: None }
    }

    pub fn start(&mut self) {
        self.status = JobStatus::Running;
    }

    pub fn update_progress(&mut self, p: Progress) {
        self.progress = Some(p);
    }

    pub fn finish_ok(&mut self) {
        self.status = JobStatus::Done;
    }

    pub fn finish_err(&mut self, message: String) {
        self.status = JobStatus::Error;
        self.message = Some(message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::{Mode, Quality};

    fn opts() -> DownloadOptions {
        DownloadOptions { quality: Quality::Best, mode: Mode::Video { container: "mp4".into() } }
    }

    #[test]
    fn lifecycle_transitions() {
        let mut j = Job::new("1".into(), "https://x".into(), opts());
        assert_eq!(j.status, JobStatus::Queued);
        j.start();
        assert_eq!(j.status, JobStatus::Running);
        j.finish_ok();
        assert_eq!(j.status, JobStatus::Done);
    }

    #[test]
    fn error_carries_message() {
        let mut j = Job::new("1".into(), "https://x".into(), opts());
        j.finish_err("boom".into());
        assert_eq!(j.status, JobStatus::Error);
        assert_eq!(j.message, Some("boom".to_string()));
    }
}

use std::collections::HashMap;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::{Mutex, Semaphore};

/// Shared queue state registered as Tauri managed state.
#[derive(Clone)]
pub struct QueueManager {
    jobs: Arc<Mutex<HashMap<String, Job>>>,
    permits: Arc<Semaphore>,
}

impl QueueManager {
    pub fn new(max_concurrent: usize) -> Self {
        Self {
            jobs: Arc::new(Mutex::new(HashMap::new())),
            permits: Arc::new(Semaphore::new(max_concurrent.max(1))),
        }
    }

    /// Enqueue a job and spawn its download. Emits `queue://changed` on every change.
    pub async fn enqueue(
        &self,
        app: AppHandle,
        job: Job,
        download_dir: String,
        filename_template: String,
    ) {
        let id = job.id.clone();
        self.jobs.lock().await.insert(id.clone(), job.clone());
        self.emit(&app).await;

        let this = self.clone();
        tauri::async_runtime::spawn(async move {
            let _permit = this.permits.acquire().await.expect("semaphore closed");
            this.set_status(&app, &id, |j| j.start()).await;

            // Best-effort: fetch the video title so the queue/history show it instead of the URL.
            let mut title = job.title.clone();
            if let Ok(json) = crate::ytdlp::fetch_metadata(&app, &job.url).await {
                if let Some(t) = serde_json::from_str::<serde_json::Value>(&json)
                    .ok()
                    .and_then(|v| v.get("title").and_then(|x| x.as_str()).map(|s| s.to_string()))
                {
                    title = Some(t.clone());
                    this.set_status(&app, &id, move |j| j.title = Some(t)).await;
                }
            }

            let args = crate::ytdlp::download_args(
                &job.url,
                &job.options,
                &download_dir,
                &filename_template,
            );

            // Progress events are best-effort and unordered: each update is emitted from a
            // detached task, so a late progress emit may follow the terminal status. UI treats
            // them as advisory; status fields remain correct.
            let app_for_progress = app.clone();
            let this_for_progress = this.clone();
            let id_for_progress = id.clone();
            let result = crate::ytdlp::run_download(&app, args, move |p| {
                let app = app_for_progress.clone();
                let this = this_for_progress.clone();
                let id = id_for_progress.clone();
                tauri::async_runtime::spawn(async move {
                    this.set_status(&app, &id, move |j| j.update_progress(p.clone())).await;
                });
            })
            .await;

            match result {
                Ok(final_path) => {
                    this.set_status(&app, &id, |j| j.finish_ok()).await;
                    if let Some(path) = final_path {
                        let entry = crate::history::HistoryEntry {
                            id: id.clone(),
                            title: title.clone().unwrap_or_else(|| job.url.clone()),
                            url: job.url.clone(),
                            path: path.clone(),
                            format: format!("{:?}", job.options.quality),
                            size_bytes: std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0),
                            finished_at: now_iso8601(),
                        };
                        let hist_path = app
                            .path()
                            .app_data_dir()
                            .expect("app data dir")
                            .join("history.json");
                        let _ = crate::history::History::new(hist_path).add(entry);
                        let _ = app.emit("history://changed", ());
                    }
                }
                Err(e) => this.set_status(&app, &id, |j| j.finish_err(e.clone())).await,
            }
        });
    }

    pub async fn snapshot(&self) -> Vec<Job> {
        self.jobs.lock().await.values().cloned().collect()
    }

    async fn set_status<F: FnOnce(&mut Job)>(&self, app: &AppHandle, id: &str, f: F) {
        {
            let mut jobs = self.jobs.lock().await;
            if let Some(job) = jobs.get_mut(id) {
                f(job);
            }
        }
        self.emit(app).await;
    }

    async fn emit(&self, app: &AppHandle) {
        let snapshot = self.snapshot().await;
        let _ = app.emit("queue://changed", snapshot);
    }
}

fn now_iso8601() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    // Compact placeholder timestamp (no chrono dep); fine for sorting/display.
    format!("@{secs}")
}
