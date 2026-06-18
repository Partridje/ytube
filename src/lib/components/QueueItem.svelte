<script lang="ts">
  import type { Job } from "../jobs";
  import { tick, elapsedSecs } from "../stores";
  import { formatBytes, formatSpeed, formatDuration } from "../format";

  export let job: Job;

  let showError = false;

  $: pct = job.progress?.percent ?? 0;
  $: clampedPct = Math.max(0, Math.min(100, pct));
  $: prog = job.progress;
  $: elapsed = elapsedSecs(job, $tick);

  $: title = job.title ?? job.url;
  $: downloaded = prog ? formatBytes(prog.downloaded_bytes) : "—";
  $: total = prog && prog.total_bytes != null ? formatBytes(prog.total_bytes) : "—";
  $: speed = formatSpeed(prog?.speed_bps ?? null);
  $: eta = formatDuration(prog?.eta_secs ?? null);
  $: elapsedText = formatDuration(elapsed);
</script>

<div class="card" class:running={job.status === "running"}>
  <div class="row1">
    <span class="title" title={title}>{title}</span>

    {#if job.status === "queued"}
      <span class="chip chip-queued">в очереди</span>
    {:else if job.status === "running"}
      <span class="chip chip-running">
        <span class="rdot" aria-hidden="true"></span>загрузка
      </span>
    {:else if job.status === "done"}
      <span class="chip chip-done">✓ готово</span>
    {:else}
      <span class="chip chip-error">ошибка</span>
    {/if}
  </div>

  {#if job.status === "queued" || job.status === "running"}
    <div class="progress">
      <div class="track">
        <div
          class="fill"
          class:active={job.status === "running"}
          style={`width:${clampedPct}%`}
        ></div>
      </div>
      <span class="pct mono">{clampedPct.toFixed(0)}%</span>
    </div>
    <div class="stats mono">
      <span>↓ {downloaded}/{total}</span>
      <span class="sep">·</span>
      <span>{speed}</span>
      <span class="sep">·</span>
      <span>ETA {eta}</span>
      <span class="sep">·</span>
      <span>⏱ {elapsedText}</span>
    </div>
  {:else if job.status === "done"}
    <div class="stats mono done">
      <span>{total !== "—" ? total : downloaded}</span>
      <span class="sep">·</span>
      <span>готово за {elapsedText}</span>
    </div>
  {:else}
    <div class="stats mono err">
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
    padding: 13px 15px;
    background: var(--bg-elev);
    border: 1px solid var(--line);
    border-radius: var(--r);
    transition: border-color var(--dur) ease, box-shadow var(--dur) ease;
  }
  .card.running {
    border-color: color-mix(in srgb, var(--accent) 35%, var(--line-strong));
    box-shadow: 0 0 0 1px var(--accent-glow), var(--shadow);
  }

  .row1 {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .title {
    flex: 1;
    min-width: 0;
    font-weight: 500;
    font-size: var(--fs-md);
    color: var(--text);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* ---- status chips ---- */
  .chip {
    flex-shrink: 0;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 3px 9px;
    border-radius: 999px;
    font-size: var(--fs-2xs);
    font-weight: 600;
    letter-spacing: 0.01em;
    border: 1px solid var(--line-strong);
    white-space: nowrap;
  }
  .chip-queued {
    color: var(--text-dim);
    background: var(--bg-elev-2);
  }
  .chip-running {
    color: #fff;
    background: var(--accent);
    border-color: var(--accent-press);
  }
  .chip-running .rdot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #fff;
    animation: blink 1.1s ease-in-out infinite;
  }
  .chip-done {
    color: var(--ok);
    background: color-mix(in srgb, var(--ok) 12%, var(--bg-elev-2));
    border-color: color-mix(in srgb, var(--ok) 35%, transparent);
  }
  .chip-error {
    color: var(--err);
    background: color-mix(in srgb, var(--err) 12%, var(--bg-elev-2));
    border-color: color-mix(in srgb, var(--err) 35%, transparent);
  }

  @keyframes blink {
    0%,
    100% {
      opacity: 1;
    }
    50% {
      opacity: 0.25;
    }
  }

  /* ---- progress ---- */
  .progress {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-top: 12px;
  }
  .track {
    flex: 1;
    height: 8px;
    border-radius: 999px;
    background: var(--bg-elev-2);
    overflow: hidden;
    box-shadow: inset 0 0 0 1px var(--line);
  }
  .fill {
    height: 100%;
    border-radius: 999px;
    background: var(--accent);
    transition: width 0.4s cubic-bezier(0.22, 1, 0.36, 1);
  }
  .fill.active {
    background-image: linear-gradient(
      115deg,
      rgba(255, 255, 255, 0) 0%,
      rgba(255, 255, 255, 0) 38%,
      rgba(255, 255, 255, 0.28) 50%,
      rgba(255, 255, 255, 0) 62%,
      rgba(255, 255, 255, 0) 100%
    );
    background-size: 220% 100%;
    animation: sheen 1.5s linear infinite;
  }
  .pct {
    flex-shrink: 0;
    width: 44px;
    text-align: right;
    font-size: var(--fs-xs);
    font-weight: 500;
    color: var(--text);
  }

  @keyframes sheen {
    from {
      background-position: 140% 0;
    }
    to {
      background-position: -40% 0;
    }
  }

  /* ---- stat line ---- */
  .stats {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 7px;
    margin-top: 9px;
    font-size: var(--fs-xs);
    color: var(--text-dim);
  }
  .stats .sep {
    color: var(--text-faint);
  }
  .stats.done {
    color: var(--text-dim);
  }
  .stats.err {
    color: var(--err);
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
    margin: 9px 0 0;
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

  @media (prefers-reduced-motion: reduce) {
    .fill.active {
      animation: none;
    }
    .chip-running .rdot {
      animation: none;
    }
  }
</style>
