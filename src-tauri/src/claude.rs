use crate::insight::Summary;
use std::path::PathBuf;
use tauri::AppHandle;
use tauri_plugin_shell::ShellExt;

/// Locate the `claude` binary: explicit override first, then candidate paths.
pub fn locate_in(override_path: Option<&str>, candidates: &[PathBuf]) -> Option<PathBuf> {
    if let Some(p) = override_path {
        let p = PathBuf::from(p);
        if p.exists() {
            return Some(p);
        }
    }
    candidates.iter().find(|p| p.exists()).cloned()
}

/// Default candidate locations (GUI apps don't inherit shell PATH).
pub fn default_candidates() -> Vec<PathBuf> {
    let home = std::env::var("HOME").unwrap_or_default();
    vec![
        PathBuf::from(format!("{home}/.claude/local/claude")),
        PathBuf::from("/opt/homebrew/bin/claude"),
        PathBuf::from("/usr/local/bin/claude"),
        PathBuf::from(format!("{home}/.npm-global/bin/claude")),
    ]
}

pub fn build_prompt(transcript: &str) -> String {
    format!(
        "Ты кратко излагаешь суть видео по его транскрипту. \
Верни СТРОГО JSON без markdown, формата {{\"tldr\": string, \"key_points\": string[]}}, на русском. \
tldr — 2–3 предложения о главной мысли. key_points — 3–5 коротких тезисов.\n\nТранскрипт:\n{transcript}"
    )
}

/// Parse `claude -p --output-format json` output into a `Summary`.
/// The wrapper carries the model text in `result`; we expect that to be inner JSON,
/// falling back to treating it as a plain TL;DR.
pub fn parse_response(raw: &str) -> Result<Summary, String> {
    let wrapper: serde_json::Value =
        serde_json::from_str(raw).map_err(|e| format!("claude output not JSON: {e}"))?;
    let result = wrapper
        .get("result")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "claude output missing `result`".to_string())?;
    match serde_json::from_str::<Summary>(result.trim()) {
        Ok(s) => Ok(s),
        Err(_) => Ok(Summary { tldr: result.trim().to_string(), key_points: vec![] }),
    }
}

/// Run `claude -p <prompt> --output-format json` and parse the summary.
pub async fn summarize(
    app: &AppHandle,
    claude_path_override: Option<&str>,
    transcript: &str,
) -> Result<Summary, String> {
    let bin = locate_in(claude_path_override, &default_candidates()).ok_or_else(|| {
        "Claude Code не найден — установите/залогиньтесь или укажите путь в настройках".to_string()
    })?;
    let prompt = build_prompt(transcript);
    let output = app
        .shell()
        .command(bin.to_string_lossy().to_string())
        .args(["-p".to_string(), prompt, "--output-format".into(), "json".into()])
        .output()
        .await
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).to_string());
    }
    parse_response(&String::from_utf8_lossy(&output.stdout))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locate_prefers_override() {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("claude");
        std::fs::write(&bin, b"#!/bin/sh\n").unwrap();
        assert_eq!(locate_in(Some(bin.to_str().unwrap()), &[]), Some(bin));
    }

    #[test]
    fn locate_scans_candidates() {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("claude");
        std::fs::write(&bin, b"x").unwrap();
        assert_eq!(locate_in(None, &[dir.path().join("claude")]), Some(bin));
    }

    #[test]
    fn locate_none_when_absent() {
        assert_eq!(locate_in(None, &[PathBuf::from("/no/such/claude")]), None);
    }

    #[test]
    fn prompt_contains_transcript_and_asks_for_json() {
        let p = build_prompt("ТРАНСКРИПТ ТУТ");
        assert!(p.contains("ТРАНСКРИПТ ТУТ"));
        assert!(p.contains("tldr"));
        assert!(p.contains("key_points"));
    }

    #[test]
    fn parse_reads_result_wrapper_then_inner_json() {
        let raw = r#"{"type":"result","result":"{\"tldr\":\"Кратко\",\"key_points\":[\"раз\",\"два\"]}"}"#;
        let s = parse_response(raw).unwrap();
        assert_eq!(s.tldr, "Кратко");
        assert_eq!(s.key_points, vec!["раз".to_string(), "два".to_string()]);
    }

    #[test]
    fn parse_falls_back_to_plain_text() {
        let raw = r#"{"type":"result","result":"просто текст без json"}"#;
        let s = parse_response(raw).unwrap();
        assert_eq!(s.tldr, "просто текст без json");
        assert!(s.key_points.is_empty());
    }
}
