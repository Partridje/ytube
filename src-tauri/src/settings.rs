use crate::format::Quality;
use crate::store;
use serde::{Deserialize, Serialize};
use std::io;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub download_dir: Option<String>,
    pub default_quality: Quality,
    pub filename_template: String,
    pub max_concurrent: u32,
    pub minimize_to_tray: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            download_dir: None,
            default_quality: Quality::P1080,
            filename_template: "%(title)s [%(id)s].%(ext)s".into(),
            max_concurrent: 3,
            minimize_to_tray: true,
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
}
