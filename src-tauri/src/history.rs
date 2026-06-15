use crate::store;
use serde::{Deserialize, Serialize};
use std::io;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub title: String,
    pub url: String,
    pub path: String,
    pub format: String,
    pub size_bytes: u64,
    /// ISO-8601 UTC, e.g. "2026-06-14T10:00:00Z".
    pub finished_at: String,
}

pub struct History {
    path: PathBuf,
}

impl History {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Newest-first list of entries.
    pub fn list(&self) -> io::Result<Vec<HistoryEntry>> {
        store::load_json::<Vec<HistoryEntry>>(&self.path)
    }

    /// Prepend an entry and persist.
    pub fn add(&self, entry: HistoryEntry) -> io::Result<()> {
        let mut entries = self.list()?;
        entries.insert(0, entry);
        store::save_json(&self.path, &entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str) -> HistoryEntry {
        HistoryEntry {
            id: id.into(),
            title: "Sample".into(),
            url: "https://youtube.com/watch?v=x".into(),
            path: "/tmp/sample.mp4".into(),
            format: "mp4 1080p".into(),
            size_bytes: 1234,
            finished_at: "2026-06-14T10:00:00Z".into(),
        }
    }

    #[test]
    fn add_then_list_newest_first() {
        let dir = tempfile::tempdir().unwrap();
        let h = History::new(dir.path().join("history.json"));
        h.add(entry("a")).unwrap();
        h.add(entry("b")).unwrap();
        let ids: Vec<String> = h.list().unwrap().into_iter().map(|e| e.id).collect();
        assert_eq!(ids, vec!["b".to_string(), "a".to_string()]);
    }

    #[test]
    fn persists_across_instances() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.json");
        History::new(path.clone()).add(entry("a")).unwrap();
        let reloaded = History::new(path).list().unwrap();
        assert_eq!(reloaded.len(), 1);
        assert_eq!(reloaded[0].id, "a");
    }
}
