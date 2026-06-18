import { writable } from "svelte/store";

export type ToastKind = "error" | "info" | "success";

export interface Toast {
  id: number;
  kind: ToastKind;
  message: string;
}

export const toasts = writable<Toast[]>([]);

let seq = 0;

/**
 * Show a transient, styled message. Replaces native `alert()`.
 * Returns the toast id; auto-dismisses after `ttl` ms (0 = sticky).
 */
export function pushToast(
  message: string,
  kind: ToastKind = "info",
  ttl = 7000,
): number {
  const id = ++seq;
  toasts.update((list) => [...list, { id, kind, message }]);
  if (ttl > 0) {
    setTimeout(() => dismissToast(id), ttl);
  }
  return id;
}

export function dismissToast(id: number): void {
  toasts.update((list) => list.filter((t) => t.id !== id));
}
