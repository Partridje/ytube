# Video Insight Extraction — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a separate "Извлечь суть" action that turns a video URL into a TL;DR + key points via a local pipeline: yt-dlp audio → whisper.cpp transcript → Claude Code CLI summary.

**Architecture:** Mirror the existing backend modules. New pure modules (`models`, `whisper`, `claude`, `audio`) hold arg-builders/parsers (fully unit-tested). A new `insight::InsightManager` orchestrates stages exactly like `queue::QueueManager`, emitting `insights://changed`. Results persist via the existing `store` JSON helpers (like `history`). Frontend adds an `insights` store + `InsightList`/`InsightItem` components and a settings panel.

**Tech Stack:** Rust (Tauri 2, tokio, serde, tauri-plugin-shell sidecars, reqwest), Svelte 5, TypeScript, vitest. Whisper via bundled `whisper-cli` sidecar + downloaded ggml model. LLM via the user's `claude` CLI (`claude -p ... --output-format json`).

**Spec:** `docs/superpowers/specs/2026-06-21-ytube-insight-extraction-design.md`

**Build note:** Rust builds require `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable` (machine default is pinned to an older rustc). Prefix `cargo`/`tauri` commands accordingly.

---

## File Structure

**Backend (`src-tauri/src/`)**
- `settings.rs` — MODIFY: add `whisper_model`, `claude_path` fields.
- `models.rs` — CREATE: model file path/URL resolver, presence check, downloader.
- `whisper.rs` — CREATE: arg builder + transcript parser + sidecar runner.
- `claude.rs` — CREATE: binary locator + prompt builder + response parser + runner.
- `audio.rs` — CREATE: yt-dlp+ffmpeg arg builder to produce 16 kHz mono WAV.
- `insight.rs` — CREATE: `Summary`, `InsightStage`, `InsightStatus`, `InsightJob`, `InsightManager`, `InsightEntry`/`InsightStore`.
- `commands.rs` — MODIFY: add `start_insight`, `list_insights`, `list_insight_entries`, `delete_insight`, `export_insight`.
- `lib.rs` — MODIFY: declare modules, register state + commands.

**Frontend (`src/`)**
- `lib/ipc.ts` — MODIFY: add insight types + api methods.
- `lib/insights.ts` — CREATE: `insights` store + `initInsights()`.
- `lib/components/InsightItem.svelte` — CREATE: one insight card (running/done/error).
- `lib/components/InsightList.svelte` — CREATE: "Суть" section.
- `lib/components/SettingsPanel.svelte` — CREATE: gear panel (model + claude path).
- `routes/+page.svelte` — MODIFY: "✦ Суть" button, render `InsightList`, gear → `SettingsPanel`.

**Config**
- `src-tauri/tauri.conf.json` — MODIFY: add `binaries/whisper-cli` to `externalBin`.
- `src-tauri/binaries/` — ADD: `whisper-cli-aarch64-apple-darwin` sidecar binary.

---

## Task 1: Extend Settings with whisper model + claude path

**Files:**
- Modify: `src-tauri/src/settings.rs`

- [ ] **Step 1: Write the failing test**

Add to the `tests` module in `src-tauri/src/settings.rs`:

```rust
#[test]
fn insight_defaults() {
    let s = Settings::default();
    assert_eq!(s.whisper_model, WhisperModel::Small);
    assert_eq!(s.claude_path, None);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable cargo test -p ytube settings:: --manifest-path src-tauri/Cargo.toml`
Expected: FAIL — `WhisperModel` and `whisper_model`/`claude_path` do not exist.

- [ ] **Step 3: Write minimal implementation**

In `src-tauri/src/settings.rs`, add the enum above the `Settings` struct and two fields:

```rust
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
```

Add these two fields to the `Settings` struct:

```rust
    pub whisper_model: WhisperModel,
    pub claude_path: Option<String>,
```

Add to `Default for Settings`:

```rust
            whisper_model: WhisperModel::Small,
            claude_path: None,
```

- [ ] **Step 4: Run test to verify it passes**

Run: `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable cargo test -p ytube settings:: --manifest-path src-tauri/Cargo.toml`
Expected: PASS (existing `round_trips_changes` still passes because `#[serde(default)]` tolerates old files).

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/settings.rs
git commit -m "Add whisper_model and claude_path to settings"
```

---

## Task 2: models module — model file path + download URL

**Files:**
- Create: `src-tauri/src/models.rs`
- Modify: `src-tauri/src/lib.rs` (add `mod models;`)

- [ ] **Step 1: Write the failing test**

Create `src-tauri/src/models.rs`:

```rust
use crate::settings::WhisperModel;
use std::path::{Path, PathBuf};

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
```

- [ ] **Step 2: Run test to verify it fails**

Add `mod models;` to `src-tauri/src/lib.rs` (near the other `mod` lines).
Run: `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable cargo test -p ytube models:: --manifest-path src-tauri/Cargo.toml`
Expected: FAIL — functions not defined.

- [ ] **Step 3: Write minimal implementation**

Add above the `tests` module in `src-tauri/src/models.rs`:

```rust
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
```

- [ ] **Step 4: Run test to verify it passes**

Run: `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable cargo test -p ytube models:: --manifest-path src-tauri/Cargo.toml`
Expected: PASS (4 tests).

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/models.rs src-tauri/src/lib.rs
git commit -m "Add models module: whisper model path and download URL"
```

---

## Task 3: models module — streaming downloader with progress

**Files:**
- Modify: `src-tauri/src/models.rs`
- Modify: `src-tauri/Cargo.toml` (add `reqwest`, `futures-util`)

> The downloader is integration code (network), verified by build + the end-to-end run in Task 15, not a unit test. Its progress math reuses the `Progress` shape from `progress.rs`.

- [ ] **Step 1: Add dependencies**

In `src-tauri/Cargo.toml` under `[dependencies]`:

```toml
reqwest = { version = "0.12", features = ["stream"] }
futures-util = "0.3"
```

- [ ] **Step 2: Implement the downloader**

Add to `src-tauri/src/models.rs`:

```rust
use crate::progress::Progress;
use futures_util::StreamExt;
use std::io::Write;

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
```

- [ ] **Step 3: Verify it compiles**

Run: `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable cargo build --manifest-path src-tauri/Cargo.toml`
Expected: builds clean.

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/models.rs src-tauri/Cargo.toml src-tauri/Cargo.lock
git commit -m "Add whisper model downloader with progress"
```

---

## Task 4: whisper module — args + transcript parsing + runner

**Files:**
- Create: `src-tauri/src/whisper.rs`
- Modify: `src-tauri/src/lib.rs` (add `mod whisper;`)

> `whisper-cli -otxt -of <base>` writes `<base>.txt` (plain text). The pure pieces are the arg builder and the txt cleaner; the sidecar run mirrors `ytdlp::fetch_metadata`.

- [ ] **Step 1: Write the failing test**

Create `src-tauri/src/whisper.rs`:

```rust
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
```

- [ ] **Step 2: Run test to verify it fails**

Add `mod whisper;` to `src-tauri/src/lib.rs`.
Run: `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable cargo test -p ytube whisper:: --manifest-path src-tauri/Cargo.toml`
Expected: FAIL — `transcribe_args`/`clean_transcript` not defined.

- [ ] **Step 3: Write minimal implementation**

Add above the `tests` module:

```rust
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
```

- [ ] **Step 4: Run test to verify it passes**

Run: `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable cargo test -p ytube whisper:: --manifest-path src-tauri/Cargo.toml`
Expected: PASS (3 tests).

- [ ] **Step 5: Add the sidecar runner**

Append to `src-tauri/src/whisper.rs`:

```rust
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
```

- [ ] **Step 6: Verify build, then commit**

Run: `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable cargo build --manifest-path src-tauri/Cargo.toml`
Expected: builds clean.

```bash
git add src-tauri/src/whisper.rs src-tauri/src/lib.rs
git commit -m "Add whisper module: transcribe args, parser, sidecar runner"
```

---

## Task 5: insight types — Summary, stages, job, persistence

> Done BEFORE `claude.rs` because `claude::parse_response` returns `insight::Summary`.

**Files:**
- Create: `src-tauri/src/insight.rs`
- Modify: `src-tauri/src/lib.rs` (add `mod insight;`)

- [ ] **Step 1: Write the failing test**

Create `src-tauri/src/insight.rs`:

```rust
use serde::{Deserialize, Serialize};
use crate::progress::Progress;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn job_lifecycle() {
        let mut j = InsightJob::new("i-1".into(), "https://x".into());
        assert_eq!(j.status, InsightStatus::Running);
        assert_eq!(j.stage, Some(InsightStage::Audio));
        j.set_stage(InsightStage::Transcribing);
        assert_eq!(j.stage, Some(InsightStage::Transcribing));
        let s = Summary { tldr: "T".into(), key_points: vec!["a".into()] };
        j.finish_ok(s.clone(), 12);
        assert_eq!(j.status, InsightStatus::Done);
        assert_eq!(j.summary, Some(s));
        assert_eq!(j.stage, None);
        assert_eq!(j.duration_secs, Some(12));
    }

    #[test]
    fn job_error_carries_message() {
        let mut j = InsightJob::new("i-1".into(), "https://x".into());
        j.finish_err("boom".into());
        assert_eq!(j.status, InsightStatus::Error);
        assert_eq!(j.message, Some("boom".to_string()));
    }

    #[test]
    fn entry_persists_newest_first() {
        let dir = tempfile::tempdir().unwrap();
        let store = InsightStore::new(dir.path().join("insights.json"));
        store.add(entry("a")).unwrap();
        store.add(entry("b")).unwrap();
        let ids: Vec<String> = store.list().unwrap().into_iter().map(|e| e.id).collect();
        assert_eq!(ids, vec!["b".to_string(), "a".to_string()]);
        store.remove("b").unwrap();
        assert_eq!(store.list().unwrap().len(), 1);
    }

    fn entry(id: &str) -> InsightEntry {
        InsightEntry {
            id: id.into(), url: "https://x".into(), title: "T".into(),
            tldr: "tl".into(), key_points: vec!["k".into()],
            model: "small".into(), created_at: "2026-06-21T00:00:00Z".into(),
        }
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Add `mod insight;` to `src-tauri/src/lib.rs`.
Run: `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable cargo test -p ytube insight:: --manifest-path src-tauri/Cargo.toml`
Expected: FAIL — types not defined.

- [ ] **Step 3: Write minimal implementation**

Add above the `tests` module:

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Summary {
    pub tldr: String,
    pub key_points: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InsightStage {
    DownloadingModel,
    Audio,
    Transcribing,
    Summarizing,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum InsightStatus {
    Running,
    Done,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct InsightJob {
    pub id: String,
    pub url: String,
    pub title: Option<String>,
    pub status: InsightStatus,
    pub stage: Option<InsightStage>,
    pub progress: Option<Progress>,
    pub summary: Option<Summary>,
    pub message: Option<String>,
    pub created_at: String,
    pub duration_secs: Option<u64>,
}

impl InsightJob {
    pub fn new(id: String, url: String) -> Self {
        Self {
            id, url, title: None,
            status: InsightStatus::Running,
            stage: Some(InsightStage::Audio),
            progress: None, summary: None, message: None,
            created_at: now_iso8601(),
            duration_secs: None,
        }
    }
    pub fn set_stage(&mut self, stage: InsightStage) { self.stage = Some(stage); self.progress = None; }
    pub fn set_progress(&mut self, p: Progress) { self.progress = Some(p); }
    pub fn finish_ok(&mut self, summary: Summary, duration_secs: u64) {
        self.status = InsightStatus::Done;
        self.summary = Some(summary);
        self.stage = None;
        self.duration_secs = Some(duration_secs);
    }
    pub fn finish_err(&mut self, message: String) {
        self.status = InsightStatus::Error;
        self.message = Some(message);
        self.stage = None;
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InsightEntry {
    pub id: String,
    pub url: String,
    pub title: String,
    pub tldr: String,
    pub key_points: Vec<String>,
    pub model: String,
    pub created_at: String,
}

pub struct InsightStore { path: std::path::PathBuf }

impl InsightStore {
    pub fn new(path: std::path::PathBuf) -> Self { Self { path } }
    pub fn list(&self) -> std::io::Result<Vec<InsightEntry>> {
        crate::store::load_json::<Vec<InsightEntry>>(&self.path)
    }
    pub fn add(&self, entry: InsightEntry) -> std::io::Result<()> {
        let mut v = self.list()?;
        v.insert(0, entry);
        crate::store::save_json(&self.path, &v)
    }
    pub fn remove(&self, id: &str) -> std::io::Result<()> {
        let v: Vec<InsightEntry> = self.list()?.into_iter().filter(|e| e.id != id).collect();
        crate::store::save_json(&self.path, &v)
    }
}

fn now_iso8601() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    format!("@{secs}")
}
```

- [ ] **Step 4: Run test to verify it passes**

Run: `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable cargo test -p ytube insight:: --manifest-path src-tauri/Cargo.toml`
Expected: PASS (3 tests).

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/insight.rs src-tauri/src/lib.rs
git commit -m "Add insight types: Summary, stages, job lifecycle, store"
```

---

## Task 6: claude module — locate, prompt, parse, runner

**Files:**
- Create: `src-tauri/src/claude.rs`
- Modify: `src-tauri/src/lib.rs` (add `mod claude;`)

- [ ] **Step 1: Write the failing test**

Create `src-tauri/src/claude.rs`:

```rust
use crate::insight::Summary;
use std::path::PathBuf;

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
```

- [ ] **Step 2: Run test to verify it fails**

Add `mod claude;` to `src-tauri/src/lib.rs`.
Run: `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable cargo test -p ytube claude:: --manifest-path src-tauri/Cargo.toml`
Expected: FAIL — functions not defined.

- [ ] **Step 3: Write minimal implementation (pure + runner together)**

Add above the `tests` module:

```rust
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
```

- [ ] **Step 4: Run test to verify it passes**

Run: `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable cargo test -p ytube claude:: --manifest-path src-tauri/Cargo.toml`
Expected: PASS (6 tests). Then `cargo build` clean.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/claude.rs src-tauri/src/lib.rs
git commit -m "Add claude module: locate binary, prompt, parse, runner"
```

---

## Task 7: audio stage — yt-dlp args for 16 kHz mono WAV

**Files:**
- Create: `src-tauri/src/audio.rs`
- Modify: `src-tauri/src/lib.rs` (add `mod audio;`); `src-tauri/src/ytdlp.rs` (`sidecar_dir` → `pub`)

- [ ] **Step 1: Write the failing test**

Create `src-tauri/src/audio.rs`:

```rust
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
```

- [ ] **Step 2: Run test to verify it fails**

Add `mod audio;` to `src-tauri/src/lib.rs`.
Run: `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable cargo test -p ytube audio:: --manifest-path src-tauri/Cargo.toml`
Expected: FAIL — `audio_args` not defined.

- [ ] **Step 3: Write minimal implementation**

Add above the `tests` module:

```rust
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
```

- [ ] **Step 4: Run test to verify it passes**

Run: `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable cargo test -p ytube audio:: --manifest-path src-tauri/Cargo.toml`
Expected: PASS.

- [ ] **Step 5: Make `sidecar_dir` public + add the runner**

In `src-tauri/src/ytdlp.rs`, change `fn sidecar_dir()` to `pub fn sidecar_dir()`.
Append to `src-tauri/src/audio.rs`:

```rust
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
```

- [ ] **Step 6: Verify build, then commit**

Run: `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable cargo build --manifest-path src-tauri/Cargo.toml`
Expected: builds clean.

```bash
git add src-tauri/src/audio.rs src-tauri/src/ytdlp.rs src-tauri/src/lib.rs
git commit -m "Add audio stage: yt-dlp args + extractor for 16kHz mono WAV"
```

---

## Task 8: InsightManager — orchestrator

**Files:**
- Modify: `src-tauri/src/insight.rs`
- Modify: `src-tauri/Cargo.toml` (`tokio` in `[dev-dependencies]` for the async test)

> Mirrors `queue::QueueManager`: `Arc<Mutex<HashMap>>`, `start` spawns a task walking the stages and emitting `insights://changed` after each change. Stage fns (`models::download`, `audio::extract_audio`, `whisper::transcribe`, `claude::summarize`) are individually covered by Tasks 3–7. The manager's own state logic is unit-tested below without sidecars.

- [ ] **Step 1: Write the failing test**

Add to the `tests` module in `src-tauri/src/insight.rs`:

```rust
#[tokio::test]
async fn manager_tracks_and_removes_jobs() {
    let m = InsightManager::new();
    m.insert(InsightJob::new("i-1".into(), "https://x".into())).await;
    assert_eq!(m.snapshot().await.len(), 1);
    m.mutate("i-1", |j| j.finish_err("x".into())).await;
    assert_eq!(m.snapshot().await[0].status, InsightStatus::Error);
    m.forget("i-1").await;
    assert!(m.snapshot().await.is_empty());
}
```

Ensure `[dev-dependencies]` in `src-tauri/Cargo.toml` has: `tokio = { version = "1", features = ["macros", "rt"] }`.

- [ ] **Step 2: Run test to verify it fails**

Run: `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable cargo test -p ytube insight::tests::manager --manifest-path src-tauri/Cargo.toml`
Expected: FAIL — `InsightManager` not defined.

- [ ] **Step 3: Write the manager**

Append to `src-tauri/src/insight.rs`:

```rust
use std::collections::HashMap;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct InsightManager {
    jobs: Arc<Mutex<HashMap<String, InsightJob>>>,
}

impl InsightManager {
    pub fn new() -> Self { Self { jobs: Arc::new(Mutex::new(HashMap::new())) } }

    pub async fn insert(&self, job: InsightJob) {
        self.jobs.lock().await.insert(job.id.clone(), job);
    }
    pub async fn snapshot(&self) -> Vec<InsightJob> {
        self.jobs.lock().await.values().cloned().collect()
    }
    pub async fn mutate<F: FnOnce(&mut InsightJob)>(&self, id: &str, f: F) {
        let mut g = self.jobs.lock().await;
        if let Some(j) = g.get_mut(id) { f(j); }
    }
    pub async fn forget(&self, id: &str) { self.jobs.lock().await.remove(id); }

    async fn set<F: FnOnce(&mut InsightJob)>(&self, app: &AppHandle, id: &str, f: F) {
        self.mutate(id, f).await;
        let _ = app.emit("insights://changed", self.snapshot().await);
    }

    /// Spawn the full pipeline for `id`/`url`.
    pub async fn start(
        &self,
        app: AppHandle,
        id: String,
        url: String,
        model: crate::settings::WhisperModel,
        claude_path: Option<String>,
    ) {
        self.insert(InsightJob::new(id.clone(), url.clone())).await;
        let _ = app.emit("insights://changed", self.snapshot().await);

        let this = self.clone();
        tauri::async_runtime::spawn(async move {
            let started = std::time::Instant::now();
            let data_dir = app.path().app_data_dir().expect("app data dir");

            if crate::models::needs_download(&data_dir, model) {
                this.set(&app, &id, |j| j.set_stage(InsightStage::DownloadingModel)).await;
                let (ap, tp, ip) = (app.clone(), this.clone(), id.clone());
                if let Err(e) = crate::models::download(&data_dir, model, move |p| {
                    let (app, this, id) = (ap.clone(), tp.clone(), ip.clone());
                    tauri::async_runtime::spawn(async move { this.set(&app, &id, move |j| j.set_progress(p)).await; });
                }).await {
                    this.set(&app, &id, |j| j.finish_err(e)).await; return;
                }
            }

            this.set(&app, &id, |j| j.set_stage(InsightStage::Audio)).await;
            let wav = data_dir.join("tmp").join(format!("{id}.wav"));
            let _ = std::fs::create_dir_all(wav.parent().unwrap());
            let wav_s = wav.to_string_lossy().to_string();
            if let Err(e) = crate::audio::extract_audio(&app, &url, &wav_s).await {
                this.set(&app, &id, |j| j.finish_err(e)).await; return;
            }

            this.set(&app, &id, |j| j.set_stage(InsightStage::Transcribing)).await;
            let model_path = crate::models::model_path(&data_dir, model).to_string_lossy().to_string();
            let transcript = match crate::whisper::transcribe(&app, &model_path, &wav_s).await {
                Ok(t) => t,
                Err(e) => { let _ = std::fs::remove_file(&wav); this.set(&app, &id, |j| j.finish_err(e)).await; return; }
            };
            let _ = std::fs::remove_file(&wav);

            this.set(&app, &id, |j| j.set_stage(InsightStage::Summarizing)).await;
            let summary = match crate::claude::summarize(&app, claude_path.as_deref(), &transcript).await {
                Ok(s) => s,
                Err(e) => { this.set(&app, &id, |j| j.finish_err(e)).await; return; }
            };

            let title = this.snapshot().await.into_iter().find(|j| j.id == id)
                .and_then(|j| j.title).unwrap_or_else(|| url.clone());
            let entry = InsightEntry {
                id: id.clone(), url: url.clone(), title,
                tldr: summary.tldr.clone(), key_points: summary.key_points.clone(),
                model: format!("{model:?}").to_lowercase(), created_at: now_iso8601(),
            };
            let _ = InsightStore::new(data_dir.join("insights.json")).add(entry);
            let secs = started.elapsed().as_secs();
            this.set(&app, &id, move |j| j.finish_ok(summary, secs)).await;
        });
    }
}

impl Default for InsightManager {
    fn default() -> Self { Self::new() }
}
```

- [ ] **Step 4: Run the unit test + build**

Run: `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable cargo test -p ytube insight:: --manifest-path src-tauri/Cargo.toml`
Expected: PASS (4 tests). Then `cargo build` clean.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/insight.rs src-tauri/Cargo.toml
git commit -m "Add InsightManager orchestrating audio→text→summary pipeline"
```

---

## Task 9: commands + state registration

**Files:**
- Modify: `src-tauri/src/commands.rs`, `src-tauri/src/lib.rs`

- [ ] **Step 1: Add commands**

Append to `src-tauri/src/commands.rs`:

```rust
use crate::insight::{InsightEntry, InsightJob, InsightManager, InsightStore};

#[tauri::command]
pub async fn start_insight(
    app: AppHandle,
    insights: State<'_, InsightManager>,
    url: String,
) -> Result<(), String> {
    let url = validate_url(&url).map_err(|e| format!("{e:?}"))?;
    let settings = settings::load(&data_path(&app, "settings.json")).map_err(|e| e.to_string())?;
    let id = unique_insight_id();
    insights.start(app.clone(), id, url, settings.whisper_model, settings.claude_path).await;
    Ok(())
}

#[tauri::command]
pub async fn list_insights(insights: State<'_, InsightManager>) -> Result<Vec<InsightJob>, String> {
    Ok(insights.snapshot().await)
}

#[tauri::command]
pub fn list_insight_entries(app: AppHandle) -> Result<Vec<InsightEntry>, String> {
    InsightStore::new(data_path(&app, "insights.json")).list().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn delete_insight(
    app: AppHandle,
    insights: State<'_, InsightManager>,
    id: String,
) -> Result<(), String> {
    insights.forget(&id).await;
    InsightStore::new(data_path(&app, "insights.json")).remove(&id).map_err(|e| e.to_string())?;
    let _ = tauri::Emitter::emit(&app, "insights://changed", insights.snapshot().await);
    Ok(())
}

#[tauri::command]
pub fn export_insight(app: AppHandle, id: String) -> Result<String, String> {
    let entries = InsightStore::new(data_path(&app, "insights.json")).list().map_err(|e| e.to_string())?;
    let e = entries.into_iter().find(|e| e.id == id).ok_or("not found")?;
    let dir = resolved_download_dir(&app).ok_or("no download dir")?;
    let safe: String = e.title.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).take(60).collect();
    let path = std::path::Path::new(&dir).join(format!("{safe}.md"));
    let mut md = format!("# {}\n\n{}\n\n## Ключевое\n", e.title, e.tldr);
    for p in &e.key_points { md.push_str(&format!("- {p}\n")); }
    std::fs::write(&path, md).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().to_string())
}

fn unique_insight_id() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    format!("ins-{}", SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos())
}
```

- [ ] **Step 2: Register state + commands in lib.rs**

Add `.manage(crate::insight::InsightManager::new())` after the existing `.manage(...)`, and add to `generate_handler!`:

```rust
            commands::start_insight,
            commands::list_insights,
            commands::list_insight_entries,
            commands::delete_insight,
            commands::export_insight,
```

- [ ] **Step 3: Build to verify**

Run: `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable cargo build --manifest-path src-tauri/Cargo.toml`
Expected: builds clean.

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/commands.rs src-tauri/src/lib.rs
git commit -m "Wire insight commands and InsightManager state"
```

---

## Task 10: bundle the whisper-cli sidecar

**Files:**
- Modify: `src-tauri/tauri.conf.json`; Add: `src-tauri/binaries/whisper-cli-aarch64-apple-darwin`

- [ ] **Step 1: Obtain the binary**

Build or download a `whisper-cli` for `aarch64-apple-darwin` (whisper.cpp release, Metal) → place at `src-tauri/binaries/whisper-cli-aarch64-apple-darwin` (Tauri target-triple sidecar naming, matching the existing `yt-dlp`/`ffmpeg`). `chmod +x`.

- [ ] **Step 2: Register the sidecar**

In `src-tauri/tauri.conf.json`, set:

```json
    "externalBin": ["binaries/yt-dlp", "binaries/ffmpeg", "binaries/whisper-cli"],
```

- [ ] **Step 3: Verify the sidecar resolves (dev)**

Run: `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable npm run tauri dev`, trigger one insight; confirm the transcribe stage runs (or fails with a whisper error, not "sidecar not found").

- [ ] **Step 4: Commit**

```bash
git add src-tauri/tauri.conf.json src-tauri/binaries/whisper-cli-aarch64-apple-darwin
git commit -m "Bundle whisper-cli sidecar"
```

---

## Task 11: frontend IPC + insights store

**Files:**
- Modify: `src/lib/ipc.ts`; Create: `src/lib/insights.ts`

- [ ] **Step 1: Add IPC types + methods**

Append to `src/lib/ipc.ts`:

```ts
export type InsightStage = "downloading_model" | "audio" | "transcribing" | "summarizing";
export type InsightStatus = "running" | "done" | "error";

export interface Summary { tldr: string; key_points: string[]; }

export interface InsightJob {
  id: string;
  url: string;
  title: string | null;
  status: InsightStatus;
  stage: InsightStage | null;
  progress: { percent: number | null } | null;
  summary: Summary | null;
  message: string | null;
  created_at: string;
  duration_secs: number | null;
}

export interface InsightEntry {
  id: string; url: string; title: string;
  tldr: string; key_points: string[]; model: string; created_at: string;
}
```

Add to the `api` object:

```ts
  startInsight: (url: string) => invoke<void>("start_insight", { url }),
  listInsights: () => invoke<InsightJob[]>("list_insights"),
  listInsightEntries: () => invoke<InsightEntry[]>("list_insight_entries"),
  deleteInsight: (id: string) => invoke<void>("delete_insight", { id }),
  exportInsight: (id: string) => invoke<string>("export_insight", { id }),
  onInsightsChanged: (cb: (jobs: InsightJob[]) => void) =>
    listen<InsightJob[]>("insights://changed", (e) => cb(e.payload)),
```

- [ ] **Step 2: Create the store**

Create `src/lib/insights.ts`:

```ts
import { writable } from "svelte/store";
import { api, type InsightJob, type InsightEntry } from "./ipc";

export const insights = writable<InsightJob[]>([]);

function entryToJob(e: InsightEntry): InsightJob {
  return {
    id: e.id, url: e.url, title: e.title, status: "done", stage: null,
    progress: null, summary: { tldr: e.tldr, key_points: e.key_points },
    message: null, created_at: e.created_at, duration_secs: null,
  };
}

function merge(active: InsightJob[], persisted: InsightJob[]): InsightJob[] {
  const byId = new Map<string, InsightJob>();
  for (const j of persisted) byId.set(j.id, j);
  for (const j of active) byId.set(j.id, j); // active wins
  const all = [...byId.values()];
  const rank = (j: InsightJob) => (j.status === "running" ? 0 : 1);
  return all.sort((a, b) => rank(a) - rank(b) || b.created_at.localeCompare(a.created_at));
}

export async function initInsights(): Promise<void> {
  const [active, entries] = await Promise.all([api.listInsights(), api.listInsightEntries()]);
  const persisted = entries.map(entryToJob);
  insights.set(merge(active, persisted));
  await api.onInsightsChanged((next) => {
    insights.update((cur) => merge(next, cur.filter((j) => j.status === "done")));
  });
}
```

- [ ] **Step 3: Type-check**

Run: `npm run check`
Expected: 0 errors.

- [ ] **Step 4: Commit**

```bash
git add src/lib/ipc.ts src/lib/insights.ts
git commit -m "Add insight IPC types and store"
```

---

## Task 12: InsightItem component (states) + test

**Files:**
- Create: `src/lib/components/InsightItem.svelte`, `src/lib/components/InsightItem.test.ts`
- Modify: `vite.config.ts` (jsdom env), `package.json` (test deps)

> Reuse the approved mockup `.superpowers/brainstorm/86689-1782061468/content/sut-card-v3.html` as the visual reference (stepper, badges, TL;DR + Ключевое + actions). Style with design tokens (`--fs-*`, `--sp-*`, `--accent`, `--r`, etc.).

- [ ] **Step 1: Add test deps + jsdom env**

`npm i -D @testing-library/svelte @testing-library/jest-dom jsdom`. In `vite.config.ts`, add to the `test` block: `environment: "jsdom"`.

- [ ] **Step 2: Write the failing test**

Create `src/lib/components/InsightItem.test.ts`:

```ts
import { render } from "@testing-library/svelte";
import { describe, it, expect } from "vitest";
import InsightItem from "./InsightItem.svelte";
import type { InsightJob } from "../ipc";

const base: InsightJob = {
  id: "i-1", url: "https://x", title: "Видео", status: "running",
  stage: "transcribing", progress: { percent: 40 }, summary: null,
  message: null, created_at: "@1", duration_secs: null,
};

describe("InsightItem", () => {
  it("shows the stage stepper while running", () => {
    const { getByText } = render(InsightItem, { job: base });
    expect(getByText("Текст")).toBeTruthy();
  });
  it("shows TL;DR and key points when done", () => {
    const job: InsightJob = { ...base, status: "done", stage: null,
      summary: { tldr: "Кратко", key_points: ["раз", "два"] } };
    const { getByText } = render(InsightItem, { job });
    expect(getByText("Кратко")).toBeTruthy();
    expect(getByText("раз")).toBeTruthy();
  });
});
```

- [ ] **Step 3: Run to fail**

Run: `npm run test`
Expected: FAIL — `InsightItem.svelte` does not exist.

- [ ] **Step 4: Implement the component**

Create `src/lib/components/InsightItem.svelte` with three states:
- **running**: stepper from `const STAGES = [["audio","Аудио"],["transcribing","Текст"],["summarizing","Суть"]] as const`, marking each as done/now/upcoming by comparing its index to the index of `job.stage` (treat `downloading_model` as before `audio`, with status text "Загрузка модели"); progress row uses `job.progress?.percent`.
- **done**: `job.summary.tldr` under a "TL;DR" label, `job.summary.key_points` as bullets under "Ключевое", action buttons calling `api.exportInsight(job.id)` (then `pushToast("Сохранено: " + path, "success")`), `api.deleteInsight(job.id)`, and open-url (`@tauri-apps/plugin-opener` `openUrl(job.url)`), plus copy via `navigator.clipboard.writeText`.
- **error**: `job.message` with a "Подробнее" expander (mirror `QueueItem.svelte`).

Use `export let job: InsightJob;` and design tokens for all styling.

- [ ] **Step 5: Run to pass**

Run: `npm run test`
Expected: PASS.

- [ ] **Step 6: Commit**

```bash
git add src/lib/components/InsightItem.svelte src/lib/components/InsightItem.test.ts vite.config.ts package.json package-lock.json
git commit -m "Add InsightItem component with running/done/error states"
```

---

## Task 13: InsightList + "✦ Суть" button + page wiring

**Files:**
- Create: `src/lib/components/InsightList.svelte`
- Modify: `src/lib/components/UrlBar.svelte`, `src/routes/+page.svelte`

- [ ] **Step 1: Create InsightList**

Create `src/lib/components/InsightList.svelte` (mirror `QueueList.svelte`): `SectionHeader title="Суть" count={$insights.length}`, empty state ("Вставьте ссылку и нажмите «Суть»"), and `{#each $insights as job (job.id)}<InsightItem {job} />{/each}` in a `.items` column.

- [ ] **Step 2: Add the Суть button to UrlBar**

In `UrlBar.svelte` add `export let onInsight: (() => void) | null = null;` and, when non-null, render a ghost button "✦ Суть" next to "Скачать" (reuse `.go` styling as a secondary variant, `--accent` outline). It is disabled when `!value.trim()`.

- [ ] **Step 3: Wire +page.svelte**

In `src/routes/+page.svelte`: import `InsightList`, `initInsights`, and add:

```ts
async function extractInsight() {
  if (!url.trim()) return;
  try { await api.startInsight(url); url = ""; }
  catch (e) { pushToast(`Не удалось начать анализ: ${e}`, "error"); }
}
```

Pass `onInsight={extractInsight}` to `<UrlBar>`. Call `initInsights()` in `onMount` (alongside `initStores()`). Render `<InsightList />` in a `reveal` wrapper between the `command` section and the Queue `reveal` wrapper.

- [ ] **Step 4: Type-check + manual run**

Run: `npm run check` (0 errors), then `npm run tauri dev`; confirm the button appears and a click creates a running insight card with the stepper.

- [ ] **Step 5: Commit**

```bash
git add src/lib/components/InsightList.svelte src/lib/components/UrlBar.svelte src/routes/+page.svelte
git commit -m "Add Суть section, button, and page wiring"
```

---

## Task 14: Settings panel (model + claude path)

**Files:**
- Create: `src/lib/components/SettingsPanel.svelte`; Modify: `src/routes/+page.svelte`

- [ ] **Step 1: Create the panel**

Create `src/lib/components/SettingsPanel.svelte`:
- `export let onClose: () => void;`
- On mount, `const s = await api.getSettings();` hold a local copy.
- Render a `select` bound to `whisper_model` (`tiny`/`small`/`medium`) and a text input bound to `claude_path` (placeholder "авто-поиск"), plus the existing download-dir affordance if desired.
- On change/blur, `await api.saveSettings({ ...s, whisper_model, claude_path: claude_path || null })`.
- Fixed panel sliding from the right (position like `Toasts.svelte`), dark backdrop, close button calling `onClose`. Style with tokens.

- [ ] **Step 2: Gear toggle in topbar**

In `src/routes/+page.svelte` topbar (`+page.svelte:50-69` area), add a gear `<button>` that toggles `let showSettings = false;`. Render `{#if showSettings}<SettingsPanel onClose={() => (showSettings = false)} />{/if}` inside `.app-root`.

- [ ] **Step 3: Type-check + manual run**

Run: `npm run check` (0 errors), then `npm run tauri dev`; open settings, change model, save, reopen — value persists.

- [ ] **Step 4: Commit**

```bash
git add src/lib/components/SettingsPanel.svelte src/routes/+page.svelte
git commit -m "Add settings panel for whisper model and claude path"
```

---

## Task 15: End-to-end verification + production build

- [ ] **Step 1: Full check + tests**

Run: `npm run check` (0 errors); `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable cargo test --manifest-path src-tauri/Cargo.toml` (all green); `npm run test` (green).

- [ ] **Step 2: Manual happy path (dev)**

`PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable npm run tauri dev`: paste a short video URL → "✦ Суть" → watch stepper (model download on first run) → TL;DR + Ключевое. Test Копировать / Экспорт .md / Открыть видео / Удалить. Restart app → the done insight persists.

- [ ] **Step 3: Production build + install**

Run: `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable npm run tauri build -- --bundles app`, then quit old `/Applications/ytube.app`, `ditto` the new bundle in, `open`.

- [ ] **Step 4: Commit fixes + push**

```bash
git add -A
git commit -m "Insight extraction: end-to-end verification fixes"
git push origin main
```

---

## Notes for the implementer

- **Build prefix everywhere:** `PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable` for any `cargo`/`tauri` command.
- **Module order:** `insight` (Task 5) before `claude` (Task 6) because `claude::parse_response` returns `insight::Summary`.
- **Sidecars** resolve from the executable's directory via `ytdlp::sidecar_dir()` (made `pub` in Task 7). Audio extraction passes `--ffmpeg-location` there; whisper is `.sidecar("whisper-cli")`.
- **Frontend list** merges active jobs (`insights://changed`) with persisted entries (`list_insight_entries`) de-duped by `id`, active winning — see `insights.ts`.
