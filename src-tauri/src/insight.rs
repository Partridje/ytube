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
}
