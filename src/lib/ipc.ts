import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Job } from "./jobs";

export type Quality = "Best" | "P1080" | "P720" | "P480";

export type DownloadOptions =
  | { quality: Quality; mode: { Video: { container: string } } }
  | { quality: Quality; mode: { AudioOnly: { audio_format: string } } };

export interface HistoryEntry {
  id: string;
  title: string;
  url: string;
  path: string;
  format: string;
  size_bytes: number;
  finished_at: string;
}

export interface Settings {
  download_dir: string | null;
  default_quality: Quality;
  filename_template: string;
  max_concurrent: number;
  minimize_to_tray: boolean;
}

export const api = {
  fetchMetadata: (url: string) => invoke<string>("fetch_metadata", { url }),
  getSettings: () => invoke<Settings>("get_settings"),
  saveSettings: (settings: Settings) => invoke<void>("save_settings", { new: settings }),
  startDownload: (url: string, options: DownloadOptions) =>
    invoke<void>("start_download", { url, options }),
  listJobs: () => invoke<Job[]>("list_jobs"),
  listHistory: () => invoke<HistoryEntry[]>("list_history"),
  onQueueChanged: (cb: (jobs: Job[]) => void) =>
    listen<Job[]>("queue://changed", (e) => cb(e.payload)),
  onTrayDownloadClipboard: (cb: () => void) =>
    listen("tray://download-clipboard", () => cb()),
};
