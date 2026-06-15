# ytube

A desktop YouTube downloader for macOS, built on Tauri v2 + Svelte (TypeScript) with `yt-dlp` and `ffmpeg` bundled as sidecar binaries. It wraps `yt-dlp` in a single-screen UI with a download queue, history, clipboard auto-pickup, and a system tray.

## Legitimate use

This tool is intended for downloading your own content, Creative Commons material, videos where downloading is explicitly permitted, archiving, and offline viewing where that is allowed. Bulk-downloading other people's content may violate YouTube's Terms of Service. Use it responsibly and only where you have the right to do so.

## Features

- Download a single video to a chosen folder
- Quality / format selection (e.g. best, 1080p/720p/480p, MP4)
- Audio-only extraction to MP3
- Download queue with per-job progress (multiple concurrent downloads)
- History of completed downloads
- Clipboard auto-pickup of YouTube URLs
- System tray with quick actions (show window, download from clipboard, open downloads folder)

## Prerequisites

The toolchain (Node + Rust) is pinned via [`.mise.toml`](.mise.toml). With [mise](https://mise.jdx.dev/) installed:

```sh
mise install
```

This installs the pinned Node and Rust versions. `cargo` and `npm` are then available within the mise environment.

## Development

```sh
npm install
npm run tauri dev
```

This launches the app in development mode with hot reload.

## Production build

```sh
npm run tauri build
```

Artifacts are written under `src-tauri/target/release/bundle/`:

- `macos/ytube-scaffold.app` — the application bundle
- `dmg/ytube-scaffold_<version>_aarch64.dmg` — a distributable disk image

The bundled `yt-dlp` and `ffmpeg` sidecars are placed in the app's `Contents/MacOS/` directory, so no separate installation of those tools is required. The default macOS build is unsigned (ad-hoc); code signing and notarization are not configured.

## Where data lives

- **Downloads** go to the system Downloads folder by default; the destination is configurable in settings.
- **Settings** and **history** are stored as JSON files in the app data directory: `settings.json` and `history.json`.

## Tech stack

Tauri v2 (Rust + system webview), Svelte + TypeScript + Vite on the frontend, `yt-dlp` + `ffmpeg` as bundled sidecars, with the toolchain pinned by `mise`.
