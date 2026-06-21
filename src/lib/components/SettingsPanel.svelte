<script lang="ts">
  import { onMount } from "svelte";
  import { api, type Settings } from "$lib/ipc";
  import { pushToast } from "$lib/toast";

  export let onClose: () => void;

  let settings: Settings | null = null;
  // Separate string binding for claude_path to avoid binding null to <input>
  let claudePathInput = "";
  let closeBtn: HTMLButtonElement | null = null;

  onMount(async () => {
    closeBtn?.focus();
    try {
      settings = await api.getSettings();
      claudePathInput = settings.claude_path ?? "";
    } catch (e) {
      pushToast(String(e), "error");
    }
  });

  async function save() {
    if (!settings) return;
    try {
      await api.saveSettings({
        ...settings,
        claude_path: claudePathInput.trim() || null,
      });
      pushToast("Сохранено", "success");
    } catch (e) {
      pushToast(String(e), "error");
    }
  }

  function handleBackdropClick(e: MouseEvent) {
    if (e.target === e.currentTarget) onClose();
  }

  function handleBackdropKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") onClose();
  }
</script>

<!-- svelte-ignore a11y-no-static-element-interactions -->
<div
  class="backdrop"
  tabindex="-1"
  on:click={handleBackdropClick}
  on:keydown={handleBackdropKeydown}
>
  <div class="panel" role="dialog" aria-modal="true" aria-label="Настройки">
    <header class="panel-header">
      <h2 class="panel-title">Настройки</h2>
      <button class="close-btn" aria-label="Закрыть" bind:this={closeBtn} on:click={onClose}>×</button>
    </header>

    {#if settings}
      <div class="panel-body">
        <div class="field">
          <label class="cap" for="whisper-model">Модель распознавания (Whisper)</label>
          <select
            id="whisper-model"
            bind:value={settings.whisper_model}
            on:change={save}
          >
            <option value="tiny">Tiny — быстро, грубо</option>
            <option value="small">Small — баланс</option>
            <option value="medium">Medium — точнее, медленнее</option>
          </select>
        </div>

        <div class="field">
          <label class="cap" for="claude-path">Путь к Claude CLI (необязательно)</label>
          <input
            id="claude-path"
            type="text"
            bind:value={claudePathInput}
            placeholder="авто-поиск"
            on:blur={save}
          />
        </div>
      </div>
    {:else}
      <div class="panel-body loading">
        <span class="text-faint">Загрузка…</span>
      </div>
    {/if}
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 100;
    background: rgba(0, 0, 0, 0.55);
    display: flex;
    justify-content: flex-end;
    animation: backdrop-in var(--dur) ease both;
  }

  .panel {
    width: min(360px, 90vw);
    height: 100%;
    background: var(--bg-elev-2);
    border-left: 1px solid var(--line-strong);
    display: flex;
    flex-direction: column;
    box-shadow: -8px 0 40px rgba(0, 0, 0, 0.55);
    animation: panel-in 0.28s cubic-bezier(0.22, 1, 0.36, 1) both;
  }

  .panel-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 14px 16px;
    border-bottom: 1px solid var(--line-strong);
    flex-shrink: 0;
  }

  .panel-title {
    margin: 0;
    font-family: var(--font-display);
    font-weight: 700;
    font-size: var(--fs-lg);
    color: var(--text);
    letter-spacing: -0.01em;
  }

  .close-btn {
    width: 28px;
    height: 28px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: var(--r-xs);
    background: transparent;
    color: var(--text-faint);
    font-size: var(--fs-xl);
    line-height: 1;
    transition: color var(--dur) ease, background var(--dur) ease;
  }
  .close-btn:hover {
    color: var(--text);
    background: var(--bg-elev);
  }

  .panel-body {
    flex: 1;
    overflow-y: auto;
    padding: 20px 16px;
    display: flex;
    flex-direction: column;
    gap: 20px;
  }

  .panel-body.loading {
    align-items: center;
    justify-content: center;
  }

  .text-faint {
    color: var(--text-faint);
    font-size: var(--fs-sm);
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 6px;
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
    width: 100%;
    transition: border-color var(--dur) ease, background-color var(--dur) ease;
  }
  select:hover {
    border-color: var(--accent);
  }

  input[type="text"] {
    padding: 8px 12px;
    background: var(--bg-elev);
    border: 1px solid var(--line-strong);
    border-radius: var(--r-sm);
    color: var(--text);
    width: 100%;
    transition: border-color var(--dur) ease;
  }
  input[type="text"]::placeholder {
    color: var(--text-faint);
  }
  input[type="text"]:hover {
    border-color: color-mix(in srgb, var(--accent) 45%, var(--line-strong));
  }
  input[type="text"]:focus-visible {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-glow);
  }

  @keyframes backdrop-in {
    from { opacity: 0; }
    to   { opacity: 1; }
  }

  @keyframes panel-in {
    from { transform: translateX(100%); }
    to   { transform: translateX(0); }
  }

  @media (prefers-reduced-motion: reduce) {
    .backdrop {
      animation: none;
    }
    .panel {
      animation: none;
    }
  }
</style>
