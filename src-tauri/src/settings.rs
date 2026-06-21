use crate::format::Quality;
use crate::store;
use serde::{Deserialize, Serialize};
use std::io;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WhisperModel {
    Tiny,
    Small,
    Medium,
}

impl Default for WhisperModel {
    fn default() -> Self {
        WhisperModel::Small
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub download_dir: Option<String>,
    pub default_quality: Quality,
    pub filename_template: String,
    pub max_concurrent: u32,
    pub minimize_to_tray: bool,
    pub whisper_model: WhisperModel,
    pub claude_path: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            download_dir: None,
            default_quality: Quality::P1080,
            filename_template: "%(title)s [%(id)s].%(ext)s".into(),
            max_concurrent: 3,
            minimize_to_tray: true,
            whisper_model: WhisperModel::Small,
            claude_path: None,
        }
    }
}

pub fn load(path: &Path) -> io::Result<Settings> {
    store::load_json::<Settings>(path)
}

pub fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    store::save_json(path, settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_sane() {
        let s = Settings::default();
        assert_eq!(s.max_concurrent, 3);
        assert_eq!(s.default_quality, Quality::P1080);
        assert!(s.minimize_to_tray);
    }

    #[test]
    fn round_trips_changes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let s = Settings {
            max_concurrent: 5,
            download_dir: Some("/tmp/dl".into()),
            ..Default::default()
        };
        save(&path, &s).unwrap();
        assert_eq!(load(&path).unwrap(), s);
    }

    #[test]
    fn insight_defaults() {
        let s = Settings::default();
        assert_eq!(s.whisper_model, WhisperModel::Small);
        assert_eq!(s.claude_path, None);
    }
}
