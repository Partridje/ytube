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
  await api.onInsightsChanged(async (next) => {
    const entries = await api.listInsightEntries();
    insights.set(merge(next, entries.map(entryToJob)));
  });
}
