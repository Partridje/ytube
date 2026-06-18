<script lang="ts">
  import type { Quality } from "../ipc";
  export let quality: Quality = "P1080";
  export let container = "mp4";
  export let audioOnly = false;
</script>

<div class="options">
  <div class="field" class:muted={audioOnly}>
    <span class="cap">Качество</span>
    <select bind:value={quality} disabled={audioOnly}>
      <option value="Best">Лучшее</option>
      <option value="P1080">1080p</option>
      <option value="P720">720p</option>
      <option value="P480">480p</option>
    </select>
  </div>

  <div class="field" class:muted={audioOnly}>
    <span class="cap">Формат</span>
    <select bind:value={container} disabled={audioOnly}>
      <option value="mp4">MP4</option>
      <option value="mkv">MKV</option>
    </select>
  </div>

  <div class="segmented" role="group" aria-label="Режим загрузки">
    <button
      type="button"
      class="seg"
      class:active={!audioOnly}
      aria-pressed={!audioOnly}
      on:click={() => (audioOnly = false)}
    >
      Видео
    </button>
    <button
      type="button"
      class="seg"
      class:active={audioOnly}
      aria-pressed={audioOnly}
      on:click={() => (audioOnly = true)}
    >
      Только аудио
    </button>
  </div>
</div>

<style>
  .options {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: 10px;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 5px;
    transition: opacity var(--dur) ease;
  }
  .field.muted {
    opacity: 0.45;
  }

  .cap {
    font-size: var(--fs-2xs);
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--text-faint);
    padding-left: 2px;
  }

  select {
    appearance: none;
    -webkit-appearance: none;
    padding: 8px 30px 8px 12px;
    background-color: var(--bg-elev);
    background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='10' height='6' viewBox='0 0 10 6'%3E%3Cpath d='M1 1l4 4 4-4' fill='none' stroke='%239a9aa2' stroke-width='1.5' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E");
    background-repeat: no-repeat;
    background-position: right 11px center;
    border: 1px solid var(--line-strong);
    border-radius: var(--r-sm);
    color: var(--text);
    font-weight: 500;
    cursor: pointer;
    transition: border-color var(--dur) ease, background-color var(--dur) ease;
  }
  select:hover:not(:disabled) {
    border-color: var(--accent);
  }
  select:disabled {
    cursor: not-allowed;
  }

  /* segmented audio/video toggle */
  .segmented {
    display: inline-flex;
    padding: 3px;
    margin-left: auto;
    background: var(--bg-elev);
    border: 1px solid var(--line-strong);
    border-radius: 999px;
  }
  .seg {
    padding: 7px 14px;
    border: 0;
    border-radius: 999px;
    background: transparent;
    color: var(--text-dim);
    font-weight: 500;
    font-size: var(--fs-sm);
    transition: color var(--dur) ease, background var(--dur) ease, box-shadow var(--dur) ease;
  }
  .seg:hover:not(.active) {
    color: var(--text);
  }
  .seg.active {
    color: #fff;
    background: var(--accent);
    box-shadow: 0 2px 10px var(--accent-glow);
  }
</style>
