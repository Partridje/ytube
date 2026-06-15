use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Quality {
    Best,
    P1080,
    P720,
    P480,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Mode {
    /// Download video; `container` is e.g. "mp4".
    Video { container: String },
    /// Audio only; `audio_format` is e.g. "mp3".
    AudioOnly { audio_format: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DownloadOptions {
    pub quality: Quality,
    pub mode: Mode,
}

/// Build the format-selection portion of the yt-dlp argument vector.
pub fn build_format_args(opts: &DownloadOptions) -> Vec<String> {
    match &opts.mode {
        Mode::AudioOnly { audio_format } => vec![
            "-x".into(),
            "--audio-format".into(),
            audio_format.clone(),
            "--audio-quality".into(),
            "0".into(),
        ],
        Mode::Video { container } => {
            let height = match opts.quality {
                Quality::Best => "",
                Quality::P1080 => "[height<=1080]",
                Quality::P720 => "[height<=720]",
                Quality::P480 => "[height<=480]",
            };
            // An mp4 must not carry Opus audio: Apple's AVFoundation (QuickTime, and
            // downstream consumers such as transcribers) cannot decode Opus inside an
            // mp4 container, so the audio track reads as silent. Prefer AAC (m4a) and
            // fall back only when it is unavailable. Other containers (e.g. mkv) keep
            // yt-dlp's default best audio.
            let selector = if container == "mp4" {
                format!("bv*{h}+ba[acodec^=mp4a]/bv*{h}+ba/b{h}", h = height)
            } else {
                format!("bv*{h}+ba/b{h}", h = height)
            };
            vec![
                "-f".into(),
                selector,
                "--merge-output-format".into(),
                container.clone(),
            ]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(args: &[&str]) -> Vec<String> {
        args.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn best_video_mp4() {
        let opts = DownloadOptions {
            quality: Quality::Best,
            mode: Mode::Video { container: "mp4".into() },
        };
        assert_eq!(
            build_format_args(&opts),
            v(&[
                "-f",
                "bv*+ba[acodec^=mp4a]/bv*+ba/b",
                "--merge-output-format",
                "mp4"
            ])
        );
    }

    #[test]
    fn capped_1080_mp4() {
        let opts = DownloadOptions {
            quality: Quality::P1080,
            mode: Mode::Video { container: "mp4".into() },
        };
        assert_eq!(
            build_format_args(&opts),
            v(&[
                "-f",
                "bv*[height<=1080]+ba[acodec^=mp4a]/bv*[height<=1080]+ba/b[height<=1080]",
                "--merge-output-format",
                "mp4"
            ])
        );
    }

    #[test]
    fn best_video_mkv_keeps_default_audio() {
        let opts = DownloadOptions {
            quality: Quality::Best,
            mode: Mode::Video { container: "mkv".into() },
        };
        assert_eq!(
            build_format_args(&opts),
            v(&["-f", "bv*+ba/b", "--merge-output-format", "mkv"])
        );
    }

    #[test]
    fn audio_only_mp3() {
        let opts = DownloadOptions {
            quality: Quality::Best,
            mode: Mode::AudioOnly { audio_format: "mp3".into() },
        };
        assert_eq!(
            build_format_args(&opts),
            v(&["-x", "--audio-format", "mp3", "--audio-quality", "0"])
        );
    }
}
