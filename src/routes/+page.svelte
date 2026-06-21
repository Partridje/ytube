<script lang="ts">
  import { onMount } from "svelte";
  import UrlBar from "$lib/components/UrlBar.svelte";
  import OptionsRow from "$lib/components/OptionsRow.svelte";
  import FolderRow from "$lib/components/FolderRow.svelte";
  import QueueList from "$lib/components/QueueList.svelte";
  import HistoryList from "$lib/components/HistoryList.svelte";
  import InsightList from "$lib/components/InsightList.svelte";
  import ClipboardChip from "$lib/components/ClipboardChip.svelte";
  import Toasts from "$lib/components/Toasts.svelte";
  import SettingsPanel from "$lib/components/SettingsPanel.svelte";
  import { initStores, jobs } from "$lib/stores";
  import { isActive } from "$lib/jobs";
  import { api, type DownloadOptions, type Quality } from "$lib/ipc";
  import { pushToast } from "$lib/toast";
  import { initInsights } from "$lib/insights";

  let url = "";
  let quality: Quality = "P1080";
  let showSettings = false;
  let container = "mp4";
  let audioOnly = false;

  $: activeCount = $jobs.filter(isActive).length;

  function buildOptions(): DownloadOptions {
    return audioOnly
      ? { quality, mode: { AudioOnly: { audio_format: "mp3" } } }
      : { quality, mode: { Video: { container } } };
  }

  async function download() {
    if (!url.trim()) return;
    try {
      await api.startDownload(url, buildOptions());
      url = "";
    } catch (e) {
      pushToast(`Не удалось начать загрузку: ${e}`, "error");
    }
  }

  async function extractInsight() {
    if (!url.trim()) return;
    try {
      await api.startInsight(url);
      url = "";
    } catch (e) {
      pushToast(`Не удалось начать анализ: ${e}`, "error");
    }
  }

  onMount(() => {
    initStores();
    initInsights();
    api.onTrayDownloadClipboard(async () => {
      const { readText } = await import("@tauri-apps/plugin-clipboard-manager");
      const text = (await readText())?.trim() ?? "";
      if (text) {
        url = text;
        download();
      }
    });
  });
</script>

<div class="app-root">
  <header class="topbar reveal" style="animation-delay:0ms">
    <div class="brand">
      <span class="glyph" aria-hidden="true">▾</span>
      <span class="wordmark">ytube</span>
    </div>
    <div class="topbar-right">
      <button
        class="gear"
        aria-label="Настройки"
        on:click={() => (showSettings = true)}
      >⚙</button>
      <div
        class="status mono"
        class:on={activeCount > 0}
        role="status"
        aria-live="polite"
      >
        {#if activeCount > 0}
          <span class="dot" aria-hidden="true"></span>
          {activeCount} {activeCount === 1 ? "активна" : "активны"}
        {:else}
          <span class="dash" aria-hidden="true">—</span>
          простаивает
        {/if}
      </div>
    </div>
  </header>

  <main class="shell">
    <section class="command reveal" style="animation-delay:80ms">
      <UrlBar bind:value={url} onDownload={download} onInsight={extractInsight} />
      <OptionsRow bind:quality bind:container bind:audioOnly />
      <FolderRow />
      <ClipboardChip onUse={(u) => (url = u)} />
    </section>

    <div class="reveal" style="animation-delay:160ms">
      <InsightList />
    </div>

    <div class="reveal" style="animation-delay:240ms">
      <QueueList />
    </div>

    <div class="reveal" style="animation-delay:320ms">
      <HistoryList />
    </div>
  </main>

  <Toasts />
  {#if showSettings}
    <SettingsPanel onClose={() => (showSettings = false)} />
  {/if}
</div>

<style>
  .app-root {
    min-height: 100vh;
  }

  /* ---- sticky header ---- */
  .topbar {
    position: sticky;
    top: 0;
    z-index: 20;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 12px 14px;
    background: color-mix(in srgb, var(--bg) 78%, transparent);
    backdrop-filter: blur(14px) saturate(140%);
    -webkit-backdrop-filter: blur(14px) saturate(140%);
    border-bottom: 1px solid var(--line);
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .glyph {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: 50%;
    background: var(--accent);
    color: #fff;
    font-size: 13px;
    line-height: 1;
    box-shadow: 0 0 0 1px var(--accent-press), 0 4px 14px var(--accent-glow);
    transform: translateY(-1px);
  }

  .wordmark {
    font-family: var(--font-display);
    font-weight: 800;
    font-size: var(--fs-2xl);
    letter-spacing: -0.02em;
    color: var(--text);
  }

  .topbar-right {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .gear {
    width: 30px;
    height: 30px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: var(--r-xs);
    background: transparent;
    color: var(--text-dim);
    font-size: 16px;
    line-height: 1;
    transition: color var(--dur) ease, background var(--dur) ease;
  }
  .gear:hover {
    color: var(--accent);
    background: var(--bg-elev);
  }

  .status {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 5px 12px;
    font-size: var(--fs-xs);
    border-radius: 999px;
    color: var(--text-dim);
    background: var(--bg-elev);
    border: 1px solid var(--line);
    white-space: nowrap;
  }
  .status.on {
    color: var(--text);
    border-color: color-mix(in srgb, var(--accent) 45%, var(--line-strong));
    box-shadow: 0 0 0 1px var(--accent-glow);
  }
  .status .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 0 0 var(--accent-glow);
    animation: pulse 1.5s ease-out infinite;
  }
  .status .dash {
    color: var(--text-faint);
  }

  @keyframes pulse {
    0% {
      box-shadow: 0 0 0 0 var(--accent-glow);
    }
    70% {
      box-shadow: 0 0 0 6px transparent;
    }
    100% {
      box-shadow: 0 0 0 0 transparent;
    }
  }

  /* ---- content shell ---- */
  .shell {
    width: 100%;
    max-width: 640px;
    margin: 0 auto;
    padding: var(--sp-4) 14px var(--sp-6);
    display: flex;
    flex-direction: column;
    gap: 18px;
  }

  /* ---- command (hero) card ---- */
  .command {
    background: linear-gradient(
      180deg,
      var(--bg-elev-2) 0%,
      var(--bg-elev) 100%
    );
    border: 1px solid var(--line-strong);
    border-radius: var(--r);
    box-shadow: var(--shadow);
    padding: 14px;
    display: flex;
    flex-direction: column;
    gap: var(--sp-3);
  }

  @media (prefers-reduced-motion: reduce) {
    .status .dot {
      animation: none;
    }
  }
</style>
