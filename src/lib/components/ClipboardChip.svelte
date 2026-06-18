<script lang="ts">
  import { onMount } from "svelte";
  import { readText } from "@tauri-apps/plugin-clipboard-manager";
  import { getCurrentWindow } from "@tauri-apps/api/window";

  export let onUse: (url: string) => void;
  let candidate: string | null = null;

  async function check() {
    try {
      const text = (await readText())?.trim() ?? "";
      candidate = /^https?:\/\/(www\.)?(youtube\.com|youtu\.be)\//.test(text)
        ? text
        : null;
    } catch {
      candidate = null;
    }
  }

  onMount(() => {
    check();
    const un = getCurrentWindow().onFocusChanged(({ payload }) => {
      if (payload) check();
    });
    return () => { un.then((f) => f()); };
  });
</script>

{#if candidate}
  <button class="chip" on:click={() => { onUse(candidate!); candidate = null; }}>
    <span class="ic" aria-hidden="true">📋</span>
    Вставить ссылку из буфера
    <span class="kbd mono">↵</span>
  </button>
{/if}

<style>
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    align-self: flex-start;
    padding: 7px 12px;
    border-radius: 999px;
    border: 1px dashed color-mix(in srgb, var(--accent) 50%, var(--line-strong));
    background: color-mix(in srgb, var(--accent) 10%, var(--bg-elev));
    color: var(--text);
    font-size: var(--fs-sm);
    font-weight: 500;
    transition: background var(--dur) ease, border-color var(--dur) ease,
      transform var(--dur-fast) ease;
  }
  .chip:hover {
    transform: translateY(-1px);
    background: color-mix(in srgb, var(--accent) 18%, var(--bg-elev));
    border-color: var(--accent);
  }
  .ic {
    font-size: 13px;
    line-height: 1;
  }
  .kbd {
    font-size: var(--fs-2xs);
    color: var(--text-dim);
    border: 1px solid var(--line-strong);
    border-radius: var(--r-xs);
    padding: 0 5px;
  }

  @media (prefers-reduced-motion: reduce) {
    .chip:hover {
      transform: none;
    }
  }
</style>
