<script lang="ts">
  export let value = "";
  export let onDownload: () => void;
  export let onInsight: (() => void) | null = null;
</script>

<div class="urlbar">
  <span class="prefix" aria-hidden="true">⌕</span>
  <input
    bind:value
    spellcheck="false"
    autocapitalize="off"
    autocomplete="off"
    placeholder="Вставьте ссылку на видео…"
    on:keydown={(e) => e.key === "Enter" && onDownload()}
  />
  {#if onInsight}
    <button class="insight" on:click={onInsight} disabled={!value.trim()}>
      ✦ Суть
    </button>
  {/if}
  <button class="go" on:click={onDownload} disabled={!value.trim()}>
    Скачать
  </button>
</div>

<style>
  .urlbar {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 6px 6px 14px;
    background: var(--bg);
    border: 1px solid var(--line-strong);
    border-radius: var(--r-sm);
    transition: border-color var(--dur) ease, box-shadow var(--dur) ease;
  }
  .urlbar:focus-within {
    border-color: color-mix(in srgb, var(--accent) 55%, var(--line-strong));
    box-shadow: 0 0 0 3px var(--accent-glow);
  }

  .prefix {
    color: var(--text-faint);
    font-size: 16px;
    line-height: 1;
  }

  input {
    flex: 1;
    min-width: 0;
    padding: 9px 0;
    background: transparent;
    border: 0;
    color: var(--text);
    font-size: var(--fs-lg);
    letter-spacing: -0.01em;
  }
  input::placeholder {
    color: var(--text-faint);
  }
  input:focus {
    outline: none;
  }

  .insight {
    flex-shrink: 0;
    padding: 9px 14px;
    border: 1px solid var(--line-strong);
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--text-dim);
    font-weight: 500;
    letter-spacing: -0.01em;
    transition: border-color var(--dur-fast) ease, color var(--dur-fast) ease,
      opacity var(--dur-fast) ease;
  }
  .insight:hover:not(:disabled) {
    border-color: var(--accent);
    color: var(--accent);
  }
  .insight:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .go {
    flex-shrink: 0;
    padding: 9px 18px;
    border: 0;
    border-radius: var(--r-sm);
    background: var(--accent);
    color: #fff;
    font-weight: 600;
    letter-spacing: -0.01em;
    box-shadow: 0 4px 14px var(--accent-glow);
    transition: transform var(--dur-fast) ease, background var(--dur-fast) ease,
      box-shadow var(--dur-fast) ease, opacity var(--dur-fast) ease;
  }
  .go:hover:not(:disabled) {
    transform: translateY(-1px);
    background: var(--accent);
    box-shadow: 0 6px 20px var(--accent-glow);
  }
  .go:active:not(:disabled) {
    transform: translateY(0);
    background: var(--accent-press);
  }
  .go:disabled {
    opacity: 0.4;
    cursor: not-allowed;
    box-shadow: none;
  }

  @media (prefers-reduced-motion: reduce) {
    .go:hover:not(:disabled) {
      transform: none;
    }
  }
</style>
