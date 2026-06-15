/** Human-readable formatters for download stats (size / speed / duration). */

const UNITS = ["B", "KB", "MB", "GB", "TB"] as const;

/** Format a byte count as B/KB/MB/GB/TB with 1 decimal place. */
export function formatBytes(n: number): string {
  if (!Number.isFinite(n) || n <= 0) return "0 B";
  let value = n;
  let unit = 0;
  while (value >= 1024 && unit < UNITS.length - 1) {
    value /= 1024;
    unit += 1;
  }
  // Bytes have no fractional part; larger units get one decimal.
  const text = unit === 0 ? Math.round(value).toString() : value.toFixed(1);
  return `${text} ${UNITS[unit]}`;
}

/** Format a transfer rate, e.g. "3.2 MB/s". Returns "—" when unknown. */
export function formatSpeed(bps: number | null): string {
  if (bps === null || !Number.isFinite(bps) || bps <= 0) return "—";
  return `${formatBytes(bps)}/s`;
}

/** Format a duration in seconds as "mm:ss" (or "h:mm:ss" when ≥ 1h). "—" when null. */
export function formatDuration(secs: number | null): string {
  if (secs === null || !Number.isFinite(secs) || secs < 0) return "—";
  const total = Math.floor(secs);
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  const pad = (x: number) => x.toString().padStart(2, "0");
  return h > 0 ? `${h}:${pad(m)}:${pad(s)}` : `${pad(m)}:${pad(s)}`;
}
