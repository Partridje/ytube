<script lang="ts">
  import { history } from "../stores";
  import { formatBytes } from "../format";
  import SectionHeader from "./SectionHeader.svelte";
</script>

<section class="history">
  <SectionHeader title="История" count={$history.length} />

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
  .empty {
    margin: 0;
    color: var(--text-faint);
    font-size: var(--fs-sm);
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
    font-size: var(--fs-sm);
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
    font-size: var(--fs-2xs);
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
