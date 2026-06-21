/// yt-dlp args to extract `url`'s audio as a 16 kHz mono WAV at `out_path`
/// (whisper.cpp requires 16 kHz mono PCM WAV).
pub fn audio_args(url: &str, out_path: &str) -> Vec<String> {
    vec![
        "-f".into(), "bestaudio".into(),
        "-x".into(),
        "--audio-format".into(), "wav".into(),
        "--postprocessor-args".into(), "ffmpeg:-ar 16000 -ac 1".into(),
        "-o".into(), out_path.into(),
        url.into(),
    ]
}

use tauri::AppHandle;
use tauri_plugin_shell::ShellExt;

/// Produce a 16 kHz mono WAV at `out_path`. Returns Ok(()) or stderr on failure.
pub async fn extract_audio(app: &AppHandle, url: &str, out_path: &str) -> Result<(), String> {
    let mut args: Vec<String> = Vec::new();
    if let Some(dir) = crate::ytdlp::sidecar_dir() {
        args.push("--ffmpeg-location".into());
        args.push(dir);
    }
    args.extend(audio_args(url, out_path));
    let output = app
        .shell()
        .sidecar("yt-dlp")
        .map_err(|e| e.to_string())?
        .args(args)
        .output()
        .await
        .map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args_extract_wav_16k_mono() {
        let a = audio_args("https://x", "/tmp/i-1.wav");
        assert!(a.windows(2).any(|w| w[0] == "-f" && w[1] == "bestaudio"));
        assert!(a.contains(&"-x".to_string()));
        assert!(a.windows(2).any(|w| w[0] == "--audio-format" && w[1] == "wav"));
        assert!(a.windows(2).any(|w| w[0] == "-o" && w[1] == "/tmp/i-1.wav"));
        assert!(a.iter().any(|s| s.contains("-ar 16000")));
        assert!(a.iter().any(|s| s.contains("-ac 1")));
        assert_eq!(a.last().unwrap(), "https://x");
    }
}
