<script lang="ts">
  import { onMount } from "svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import { api } from "../ipc";
  import { pushToast } from "../toast";

  let dir: string | null = null;

  async function load() {
    try {
      const s = await api.getSettings();
      dir = s.download_dir;
    } catch (e) {
      console.error("Failed to load settings", e);
    }
  }

  async function pick() {
    try {
      const chosen = await open({ directory: true, multiple: false });
      if (typeof chosen === "string") {
        const s = await api.getSettings();
        await api.saveSettings({ ...s, download_dir: chosen });
        dir = chosen;
      }
    } catch (e) {
      pushToast(`Не удалось сохранить папку: ${e}`, "error");
    }
  }

  onMount(load);
</script>

<div class="folder">
  <span class="glyph" aria-hidden="true">📁</span>
  <span class="path mono">{dir ?? "Системные «Загрузки» (по умолчанию)"}</span>
  <button class="pick" on:click={pick}>Выбрать…</button>
</div>

<style>
  .folder {
    display: flex;
    gap: 9px;
    align-items: center;
    padding: 7px 8px 7px 12px;
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: 999px;
    font-size: var(--fs-sm);
  }
  .glyph {
    font-size: 13px;
    line-height: 1;
    opacity: 0.85;
  }
  .path {
    flex: 1;
    min-width: 0;
    color: var(--text-dim);
    font-size: var(--fs-xs);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .pick {
    flex-shrink: 0;
    padding: 5px 12px;
    border: 1px solid var(--line-strong);
    border-radius: 999px;
    background: var(--bg-elev);
    color: var(--text);
    font-size: var(--fs-xs);
    font-weight: 500;
    transition: border-color var(--dur) ease, background var(--dur) ease;
  }
  .pick:hover {
    border-color: var(--accent);
    background: var(--bg-elev-2);
  }
</style>
