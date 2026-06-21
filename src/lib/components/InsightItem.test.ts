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
