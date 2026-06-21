/// Args for `whisper-cli` to transcribe `wav` to `<out_base>.txt` (Russian, plain text).
pub fn transcribe_args(model_path: &str, wav: &str, out_base: &str) -> Vec<String> {
    vec![
        "-m".into(), model_path.into(),
        "-f".into(), wav.into(),
        "-l".into(), "ru".into(),
        "-otxt".into(),
        "-of".into(), out_base.into(),
        "-np".into(),
    ]
}

/// Collapse whisper's line-wrapped txt output into a single trimmed paragraph.
pub fn clean_transcript(raw: &str) -> String {
    raw.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

use tauri::AppHandle;
use tauri_plugin_shell::ShellExt;

/// Run the bundled `whisper-cli` sidecar, returning the cleaned transcript.
/// Errors if the process fails or the transcript is empty (no speech).
pub async fn transcribe(app: &AppHandle, model_path: &str, wav: &str) -> Result<String, String> {
    let out_base = wav.trim_end_matches(".wav").to_string();
    let output = app
        .shell()
        .sidecar("whisper-cli")
        .map_err(|e| e.to_string())?
        .args(transcribe_args(model_path, wav, &out_base))
        .output()
        .await
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).to_string());
    }
    let txt_path = format!("{out_base}.txt");
    let txt = std::fs::read_to_string(&txt_path).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&txt_path);
    let cleaned = clean_transcript(&txt);
    if cleaned.is_empty() {
        return Err("В видео не нашлось распознаваемой речи".into());
    }
    Ok(cleaned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args_include_model_lang_and_txt_output() {
        let a = transcribe_args("/m/ggml-small.bin", "/tmp/a.wav", "/tmp/a");
        assert!(a.windows(2).any(|w| w[0] == "-m" && w[1] == "/m/ggml-small.bin"));
        assert!(a.windows(2).any(|w| w[0] == "-f" && w[1] == "/tmp/a.wav"));
        assert!(a.windows(2).any(|w| w[0] == "-l" && w[1] == "ru"));
        assert!(a.contains(&"-otxt".to_string()));
        assert!(a.windows(2).any(|w| w[0] == "-of" && w[1] == "/tmp/a"));
    }

    #[test]
    fn clean_trims_and_joins_lines() {
        let t = clean_transcript("  Привет.  \n\n  Это тест. \n");
        assert_eq!(t, "Привет. Это тест.");
    }

    #[test]
    fn empty_transcript_cleans_to_empty() {
        assert_eq!(clean_transcript("   \n  \n"), "");
    }
}
