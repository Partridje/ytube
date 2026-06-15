import { writable } from "svelte/store";
import { listen } from "@tauri-apps/api/event";
import type { Job } from "./jobs";
import { mergeJobs } from "./jobs";
import { api, type HistoryEntry } from "./ipc";

export const jobs = writable<Job[]>([]);
export const history = writable<HistoryEntry[]>([]);

/** Monotonic-ish clock updated every second so live timers re-render. */
export const tick = writable<number>(Date.now());

/** Per-job wall-clock timing: when a job first ran and when it finished. */
const startedAt = new Map<string, number>();
const endedAt = new Map<string, number>();

let tickInterval: ReturnType<typeof setInterval> | null = null;

/** Record start/end times for the current set of jobs (idempotent per job). */
function recordTimings(next: Job[]): void {
  const now = Date.now();
  for (const job of next) {
    if (
      (job.status === "running" || job.status === "queued") &&
      !startedAt.has(job.id)
    ) {
      // First time we see real activity, anchor the start clock.
      if (job.status === "running") startedAt.set(job.id, now);
    }
    if (
      (job.status === "done" || job.status === "error") &&
      !endedAt.has(job.id)
    ) {
      // Ensure a start exists so elapsed is never negative for instant jobs.
      if (!startedAt.has(job.id)) startedAt.set(job.id, now);
      endedAt.set(job.id, now);
    }
  }
}

/**
 * Elapsed seconds for a job. Counts up live while running, freezes when done.
 * `tickNow` is passed so the value is reactive to the `tick` store.
 */
export function elapsedSecs(job: Job, tickNow: number): number | null {
  const start = startedAt.get(job.id);
  if (start === undefined) return null;
  const end = endedAt.get(job.id) ?? tickNow;
  return Math.max(0, (end - start) / 1000);
}

function applyJobs(next: Job[]): void {
  recordTimings(next);
  jobs.set(mergeJobs(next));
}

export async function initStores(): Promise<void> {
  applyJobs(await api.listJobs());
  history.set(await api.listHistory());
  await api.onQueueChanged((next) => applyJobs(next));
  await listen("history://changed", async () => {
    history.set(await api.listHistory());
  });

  // Single app-lifetime ticker driving live elapsed timers.
  if (tickInterval === null) {
    tickInterval = setInterval(() => tick.set(Date.now()), 1000);
  }
}
