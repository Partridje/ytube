<script lang="ts">
  import { history } from "../stores";
  import { formatBytes } from "../format";
</script>

<section class="history">
  <header class="head">
    <h2 class="title">История</h2>
    {#if $history.length > 0}
      <span class="count mono">{$history.length}</span>
    {/if}
  </header>

  {#if $history.length === 0}
    <p class="empty">Здесь будут завершённые загрузки.</p>
  {:else}
    <div class="rows">
      {#each $history as h (h.id)}
        <div class="row">
          <span class="rtitle" title={h.title}>{h.title}</span>
          <span class="meta mono">
            <span class="path" title={h.path}>{h.path}</span>
            <span class="size">{formatBytes(h.size_bytes)}</span>
          </span>
        </div>
      {/each}
    </div>
  {/if}
</section>

<style>
  .head {
    display: flex;
    align-items: baseline;
    gap: 10px;
    margin-bottom: 12px;
  }
  .title {
    margin: 0;
    font-family: var(--font-display);
    font-weight: 700;
    font-size: 17px;
    letter-spacing: -0.01em;
    color: var(--text);
  }
  .count {
    font-size: 12px;
    color: var(--text-dim);
    padding: 1px 8px;
    border-radius: 999px;
    border: 1px solid var(--line);
    background: var(--bg-elev);
  }

  .empty {
    margin: 0;
    color: var(--text-faint);
    font-size: 13px;
  }

  .rows {
    display: flex;
    flex-direction: column;
  }
  .row {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 14px;
    padding: 9px 4px;
    border-bottom: 1px solid var(--line);
  }
  .row:last-child {
    border-bottom: 0;
  }

  .rtitle {
    flex: 1;
    min-width: 0;
    color: var(--text);
    font-size: 13.5px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .meta {
    flex-shrink: 0;
    display: flex;
    align-items: baseline;
    gap: 12px;
    max-width: 55%;
    font-size: 11.5px;
    color: var(--text-faint);
  }
  .path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 280px;
  }
  .size {
    color: var(--text-dim);
    white-space: nowrap;
  }
</style>
