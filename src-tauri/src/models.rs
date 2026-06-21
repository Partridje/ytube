use crate::progress::Progress;
use crate::settings::WhisperModel;
use futures_util::StreamExt;
use std::io::Write;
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

/// Download `model` into `<data_dir>/models/`, invoking `on_progress` with byte progress.
/// Writes to a `.part` file and renames on success so partial files never look complete.
pub async fn download<F: Fn(Progress) + Send + 'static>(
    data_dir: &Path,
    model: WhisperModel,
    on_progress: F,
) -> Result<(), String> {
    let dest = model_path(data_dir, model);
    std::fs::create_dir_all(dest.parent().unwrap()).map_err(|e| e.to_string())?;
    let part = dest.with_extension("part");

    let resp = reqwest::get(download_url(model)).await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("download failed: HTTP {}", resp.status()));
    }
    let total = resp.content_length();
    let mut file = std::fs::File::create(&part).map_err(|e| e.to_string())?;
    let mut downloaded: u64 = 0;
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| e.to_string())?;
        file.write_all(&chunk).map_err(|e| e.to_string())?;
        downloaded += chunk.len() as u64;
        on_progress(Progress {
            downloaded_bytes: downloaded,
            total_bytes: total,
            speed_bps: None,
            eta_secs: None,
            percent: total.map(|t| if t == 0 { 0.0 } else { (downloaded as f64 / t as f64 * 100.0).min(100.0) }),
        });
    }
    file.flush().map_err(|e| e.to_string())?;
    std::fs::rename(&part, &dest).map_err(|e| e.to_string())?;
    Ok(())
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
