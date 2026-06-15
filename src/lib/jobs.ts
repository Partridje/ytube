export type JobStatus = "queued" | "running" | "done" | "error";

export interface Progress {
  downloaded_bytes: number;
  total_bytes: number | null;
  speed_bps: number | null;
  eta_secs: number | null;
  percent: number | null;
}

export interface Job {
  id: string;
  url: string;
  title: string | null;
  status: JobStatus;
  message?: string;
  progress: Progress | null;
}

export function isActive(job: Job): boolean {
  return job.status === "queued" || job.status === "running";
}

export function mergeJobs(jobs: Job[]): Job[] {
  return [...jobs].sort((a, b) => {
    const aActive = isActive(a) ? 0 : 1;
    const bActive = isActive(b) ? 0 : 1;
    if (aActive !== bActive) return aActive - bActive;
    return b.id.localeCompare(a.id);
  });
}
