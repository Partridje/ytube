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
    font-size: 13px;
    font-weight: 500;
    transition: background 0.16s ease, border-color 0.16s ease,
      transform 0.14s ease;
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
    font-size: 11px;
    color: var(--text-dim);
    border: 1px solid var(--line-strong);
    border-radius: 5px;
    padding: 0 5px;
  }
</style>
