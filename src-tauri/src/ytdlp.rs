use crate::format::{build_format_args, DownloadOptions};
use crate::progress::PROGRESS_TEMPLATE;
use tauri::AppHandle;
use tauri_plugin_shell::process::CommandEvent;
use tauri_plugin_shell::ShellExt;

/// Args to fetch metadata as a single JSON object (no playlist expansion).
pub fn metadata_args(url: &str) -> Vec<String> {
    vec![
        "--dump-single-json".into(),
        "--no-playlist".into(),
        url.into(),
    ]
}

/// Args to download `url` into `output_dir` using `opts` and `filename_template`.
pub fn download_args(
    url: &str,
    opts: &DownloadOptions,
    output_dir: &str,
    filename_template: &str,
) -> Vec<String> {
    let mut args = build_format_args(opts);
    args.push("--newline".into());
    args.push("--progress-template".into());
    args.push(PROGRESS_TEMPLATE.into());
    args.push("-P".into());
    args.push(output_dir.into());
    args.push("-o".into());
    args.push(filename_template.into());
    args.push("--exec".into());
    args.push("echo DONEFILE:{}".into());
    // Speed up fragmented (HLS/DASH) downloads by fetching fragments in parallel.
    args.push("--concurrent-fragments".into());
    args.push("4".into());
    args.push(url.into());
    args
}

/// Run `yt-dlp` to fetch metadata JSON. Returns raw stdout JSON string.
pub async fn fetch_metadata(app: &AppHandle, url: &str) -> Result<String, String> {
    let cmd = app
        .shell()
        .sidecar("yt-dlp")
        .map_err(|e| e.to_string())?
        .args(metadata_args(url));
    let output = cmd.output().await.map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

/// Stream a download, invoking `on_progress` for each parsed progress update.
/// Returns Ok(()) on success, Err(stderr-summary) on non-zero exit.
pub async fn run_download<F: Fn(crate::progress::Progress) + Send + 'static>(
    app: &AppHandle,
    args: Vec<String>,
    on_progress: F,
) -> Result<Option<String>, String> {
    // GUI apps don't inherit the shell PATH, so a bundled yt-dlp can't find a system
    // ffmpeg. Point it at the ffmpeg sidecar, which sits next to our executable (and
    // next to the yt-dlp sidecar) both under `tauri dev` and inside the bundled .app.
    let mut full_args: Vec<String> = Vec::with_capacity(args.len() + 2);
    if let Some(dir) = sidecar_dir() {
        full_args.push("--ffmpeg-location".into());
        full_args.push(dir);
    }
    full_args.extend(args);

    let (mut rx, _child) = app
        .shell()
        .sidecar("yt-dlp")
        .map_err(|e| e.to_string())?
        .args(full_args)
        .spawn()
        .map_err(|e| e.to_string())?;

    let mut stderr_tail = String::new();
    let mut final_path: Option<String> = None;
    while let Some(event) = rx.recv().await {
        match event {
            CommandEvent::Stdout(line) => {
                let text = String::from_utf8_lossy(&line);
                if let Some(path) = text.trim().strip_prefix("DONEFILE:") {
                    final_path = Some(path.to_string());
                } else if let Some(p) = crate::progress::parse_line(&text) {
                    on_progress(p);
                }
            }
            CommandEvent::Stderr(line) => {
                stderr_tail = String::from_utf8_lossy(&line).to_string();
            }
            CommandEvent::Terminated(payload) => {
                if payload.code != Some(0) {
                    return Err(if stderr_tail.is_empty() {
                        format!("yt-dlp exited with {:?}", payload.code)
                    } else {
                        stderr_tail
                    });
                }
            }
            _ => {}
        }
    }
    Ok(final_path)
}

/// Directory holding the bundled sidecars (ffmpeg/yt-dlp): the executable's own
/// directory, both under `tauri dev` (target/<profile>) and in the bundled .app
/// (Contents/MacOS). Returned as a string for yt-dlp's `--ffmpeg-location`.
pub fn sidecar_dir() -> Option<String> {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|p| p.to_string_lossy().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::{Mode, Quality};

    #[test]
    fn metadata_args_no_playlist() {
        let a = metadata_args("https://youtube.com/watch?v=x");
        assert!(a.contains(&"--no-playlist".to_string()));
        assert!(a.contains(&"--dump-single-json".to_string()));
        assert_eq!(a.last().unwrap(), "https://youtube.com/watch?v=x");
    }

    #[test]
    fn download_args_include_progress_template_and_output() {
        let opts = DownloadOptions {
            quality: Quality::P720,
            mode: Mode::Video { container: "mp4".into() },
        };
        let a = download_args("https://youtube.com/watch?v=x", &opts, "/tmp/dl", "%(title)s.%(ext)s");
        assert!(a.contains(&"--progress-template".to_string()));
        assert!(a.windows(2).any(|w| w[0] == "-P" && w[1] == "/tmp/dl"));
        assert!(a.windows(2).any(|w| w[0] == "-o" && w[1] == "%(title)s.%(ext)s"));
        assert_eq!(a.last().unwrap(), "https://youtube.com/watch?v=x");
    }
}
