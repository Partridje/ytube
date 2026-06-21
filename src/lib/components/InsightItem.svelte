<script lang="ts">
  import type { InsightJob } from "../ipc";
  import { api } from "../ipc";
  import { pushToast } from "../toast";
  import { openUrl } from "@tauri-apps/plugin-opener";

  export let job: InsightJob;

  let showError = false;

  const STAGES: [string, string][] = [
    ["audio", "Аудио"],
    ["transcribing", "Текст"],
    ["summarizing", "Суть"],
  ];

  function stageIndex(stage: string | null): number {
    if (stage === "downloading_model") return -1;
    return STAGES.findIndex(([key]) => key === stage);
  }

  function stageVerb(stage: string | null): string {
    if (stage === "downloading_model") return "загружаю модель";
    if (stage === "audio") return "извлекаю аудио";
    if (stage === "transcribing") return "распознаю";
    if (stage === "summarizing") return "осмысляю";
    return "обрабатываю";
  }

  $: currentIdx = stageIndex(job.stage);
  $: pct = Math.max(0, Math.min(100, job.progress?.percent ?? 0));
  $: verb = stageVerb(job.stage);

  async function handleCopy() {
    if (!job.summary) return;
    const bullets = job.summary.key_points.map((p) => `• ${p}`).join("\n");
    const text = `${job.summary.tldr}\n\n${bullets}`;
    try {
      await navigator.clipboard.writeText(text);
      pushToast("Скопировано", "success");
    } catch (err) {
      pushToast(String(err), "error");
    }
  }

  async function handleExport() {
    try {
      const path = await api.exportInsight(job.id);
      pushToast(`Сохранено: ${path}`, "success");
    } catch (err) {
      pushToast(String(err), "error");
    }
  }

  async function handleOpenVideo() {
    try {
      await openUrl(job.url);
    } catch (err) {
      pushToast(String(err), "error");
    }
  }

  async function handleDelete() {
    try {
      await api.deleteInsight(job.id);
    } catch (err) {
      pushToast(String(err), "error");
    }
  }
</script>

<div class="card" class:running={job.status === "running"}>
  <!-- Header: title + badge -->
  <div class="head">
    <span class="title">{job.title ?? job.url}</span>
    {#if job.status === "running"}
      <span class="badge badge-run">● анализ</span>
    {:else if job.status === "done"}
      <span class="badge badge-done">✓ готово</span>
    {:else}
      <span class="badge badge-err">ошибка</span>
    {/if}
  </div>

  <!-- Running state: stepper + progress + status line -->
  {#if job.status === "running"}
    <div class="stepper">
      {#each STAGES as [key, label], i}
        <span
          class="step"
          class:done={i < currentIdx}
          class:now={i === currentIdx}
        >
          <span class="dot"></span>{label}
        </span>
        {#if i < STAGES.length - 1}
          <span class="sep"></span>
        {/if}
      {/each}
    </div>
    <div class="prog-row">
      <div class="track">
        <div class="fill" style="width:{pct}%"></div>
      </div>
      <span class="status mono">{verb} · {pct.toFixed(0)}%</span>
    </div>

  <!-- Done state: meta + TL;DR + key points + actions -->
  {:else if job.status === "done" && job.summary}
    {#if job.duration_secs != null}
      <div class="meta mono">за {job.duration_secs}s</div>
    {/if}
    <div class="divider"></div>
    <div class="section-label">TL;DR</div>
    <p class="tldr">{job.summary.tldr}</p>
    <div class="section-label">Ключевое</div>
    <ul class="bullets">
      {#each job.summary.key_points as point}
        <li class="bullet">
          <span class="bullet-dot" aria-hidden="true"></span>
          <span>{point}</span>
        </li>
      {/each}
    </ul>
    <div class="divider"></div>
    <div class="actions">
      <button class="act" on:click={handleCopy}>⧉ Копировать</button>
      <button class="act" on:click={handleExport}>↧ Экспорт .md</button>
      <button class="act" on:click={handleOpenVideo}>▷ Открыть видео</button>
      <button class="act danger" on:click={handleDelete}>⌫ Удалить</button>
    </div>

  <!-- Error state: message + expandable detail -->
  {:else}
    <div class="errstats mono">
      <span class="errmsg">{job.message ?? "Неизвестная ошибка"}</span>
      {#if job.message && job.message.length > 80}
        <button class="more" on:click={() => (showError = !showError)}>
          {showError ? "Свернуть" : "Подробнее"}
        </button>
      {/if}
    </div>
    {#if showError && job.message}
      <pre class="errfull mono">{job.message}</pre>
    {/if}
  {/if}
</div>

<style>
  .card {
    padding: 12px 13px;
    background: var(--bg-elev);
    border: 1px solid var(--line);
    border-radius: var(--r);
    display: flex;
    flex-direction: column;
    gap: var(--sp-2);
    transition: border-color var(--dur) ease, box-shadow var(--dur) ease;
  }
  .card.running {
    border-color: color-mix(in srgb, var(--accent) 35%, var(--line-strong));
    box-shadow: 0 0 0 1px var(--accent-glow), var(--shadow);
  }

  /* ---- header ---- */
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--sp-2);
  }
  .title {
    flex: 1;
    min-width: 0;
    font-size: var(--fs-sm);
    font-weight: 500;
    color: var(--text);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* ---- badges ---- */
  .badge {
    flex-shrink: 0;
    font-size: var(--fs-2xs);
    font-weight: 600;
    padding: 2px 8px;
    border-radius: 999px;
    white-space: nowrap;
  }
  .badge-run {
    color: #fff;
    background: var(--accent);
    border: 1px solid var(--accent-press);
  }
  .badge-done {
    color: var(--ok);
    background: color-mix(in srgb, var(--ok) 12%, var(--bg-elev-2));
    border: 1px solid color-mix(in srgb, var(--ok) 35%, transparent);
  }
  .badge-err {
    color: var(--err);
    background: color-mix(in srgb, var(--err) 12%, var(--bg-elev-2));
    border: 1px solid color-mix(in srgb, var(--err) 35%, transparent);
  }

  /* ---- stepper ---- */
  .stepper {
    display: flex;
    align-items: center;
    gap: 5px;
    font-size: var(--fs-2xs);
  }
  .step {
    display: flex;
    align-items: center;
    gap: 4px;
    color: var(--text-faint);
  }
  .step.done {
    color: var(--ok);
  }
  .step.now {
    color: var(--text);
  }
  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    border: 1.5px solid currentColor;
    flex-shrink: 0;
  }
  .step.done .dot {
    background: var(--ok);
    border-color: var(--ok);
  }
  .step.now .dot {
    background: var(--accent);
    border-color: var(--accent);
  }
  .sep {
    flex: 1;
    height: 1px;
    background: var(--line-strong);
    min-width: 12px;
  }

  /* ---- progress row ---- */
  .prog-row {
    display: flex;
    align-items: center;
    gap: 9px;
  }
  .track {
    flex: 1;
    height: 7px;
    border-radius: 999px;
    background: var(--bg-elev-2);
    box-shadow: inset 0 0 0 1px var(--line);
    overflow: hidden;
  }
  .fill {
    height: 100%;
    background: var(--accent);
    border-radius: 999px;
    transition: width 0.4s cubic-bezier(0.22, 1, 0.36, 1);
  }
  @media (prefers-reduced-motion: reduce) {
    .fill {
      transition: none;
    }
  }
  .status {
    font-size: var(--fs-2xs);
    color: var(--text-dim);
    white-space: nowrap;
    flex-shrink: 0;
  }

  /* ---- done: meta + content ---- */
  .meta {
    font-size: var(--fs-2xs);
    color: var(--text-dim);
  }
  .divider {
    height: 1px;
    background: var(--line);
  }
  .section-label {
    font-size: var(--fs-2xs);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-faint);
    font-weight: 700;
  }
  .tldr {
    margin: 0;
    font-size: var(--fs-xs);
    line-height: 1.5;
    color: var(--text-dim);
  }
  .bullets {
    display: flex;
    flex-direction: column;
    gap: 5px;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .bullet {
    display: flex;
    gap: 7px;
    font-size: var(--fs-xs);
    line-height: 1.45;
    color: var(--text-dim);
  }
  .bullet-dot {
    width: 4px;
    height: 4px;
    border-radius: 50%;
    background: var(--accent);
    margin-top: 6px;
    flex-shrink: 0;
  }

  /* ---- actions ---- */
  .actions {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
    padding-top: 2px;
  }
  .act {
    font-size: var(--fs-2xs);
    color: var(--text);
    background: var(--bg-elev-2);
    border: 1px solid var(--line-strong);
    border-radius: 999px;
    padding: 4px 9px;
    transition: border-color var(--dur-fast) ease, color var(--dur-fast) ease;
  }
  .act:hover {
    border-color: var(--accent);
  }
  .act.danger {
    color: var(--text-dim);
  }
  .act.danger:hover {
    color: var(--err);
    border-color: var(--err);
  }

  /* ---- error state ---- */
  .errstats {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: var(--fs-xs);
    color: var(--err);
    flex-wrap: wrap;
  }
  .errmsg {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 100%;
  }
  .more {
    border: 1px solid var(--line-strong);
    background: var(--bg-elev-2);
    color: var(--text-dim);
    border-radius: var(--r-xs);
    padding: 1px 8px;
    font-size: var(--fs-2xs);
    flex-shrink: 0;
  }
  .more:hover {
    color: var(--text);
    border-color: var(--err);
  }
  .errfull {
    margin: 4px 0 0;
    padding: 10px 12px;
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: var(--r-sm);
    color: var(--text-dim);
    font-size: var(--fs-2xs);
    white-space: pre-wrap;
    word-break: break-word;
    max-height: 180px;
    overflow: auto;
  }
</style>
