use crate::settings::WhisperModel;
use std::path::{Path, PathBuf};

pub fn model_filename(model: WhisperModel) -> &'static str {
    match model {
        WhisperModel::Tiny => "ggml-tiny.bin",
        WhisperModel::Small => "ggml-small.bin",
        WhisperModel::Medium => "ggml-medium.bin",
    }
}

pub fn download_url(model: WhisperModel) -> String {
    format!(
        "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/{}",
        model_filename(model)
    )
}

/// `<data_dir>/models/ggml-<size>.bin`
pub fn model_path(data_dir: &Path, model: WhisperModel) -> PathBuf {
    data_dir.join("models").join(model_filename(model))
}

pub fn needs_download(data_dir: &Path, model: WhisperModel) -> bool {
    !model_path(data_dir, model).exists()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filename_per_model() {
        assert_eq!(model_filename(WhisperModel::Tiny), "ggml-tiny.bin");
        assert_eq!(model_filename(WhisperModel::Small), "ggml-small.bin");
        assert_eq!(model_filename(WhisperModel::Medium), "ggml-medium.bin");
    }

    #[test]
    fn url_points_at_whisper_cpp_repo() {
        let url = download_url(WhisperModel::Small);
        assert!(url.ends_with("ggml-small.bin"), "got {url}");
        assert!(url.starts_with("https://huggingface.co/ggerganov/whisper.cpp/"));
    }

    #[test]
    fn model_path_joins_models_dir() {
        let p = model_path(Path::new("/data"), WhisperModel::Tiny);
        assert_eq!(p, PathBuf::from("/data/models/ggml-tiny.bin"));
    }

    #[test]
    fn needs_download_when_missing() {
        let dir = tempfile::tempdir().unwrap();
        assert!(needs_download(dir.path(), WhisperModel::Tiny));
        let mp = model_path(dir.path(), WhisperModel::Tiny);
        std::fs::create_dir_all(mp.parent().unwrap()).unwrap();
        std::fs::write(&mp, b"x").unwrap();
        assert!(!needs_download(dir.path(), WhisperModel::Tiny));
    }
}
