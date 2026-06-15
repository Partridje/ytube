import { describe, it, expect } from "vitest";
import { type Job, mergeJobs, isActive } from "./jobs";

const base: Job = {
  id: "1",
  url: "https://x",
  title: null,
  status: "queued",
  progress: null,
};

describe("jobs", () => {
  it("isActive is true for queued and running", () => {
    expect(isActive({ ...base, status: "queued" })).toBe(true);
    expect(isActive({ ...base, status: "running" })).toBe(true);
    expect(isActive({ ...base, status: "done" })).toBe(false);
    expect(isActive({ ...base, status: "error", message: "x" })).toBe(false);
  });

  it("mergeJobs sorts active first, keeps newest id order otherwise", () => {
    const done: Job = { ...base, id: "a", status: "done" };
    const running: Job = { ...base, id: "b", status: "running" };
    const merged = mergeJobs([done, running]);
    expect(merged[0].id).toBe("b");
    expect(merged[1].id).toBe("a");
  });
});
