<script lang="ts">
  import { jobs } from "../stores";
  import QueueItem from "./QueueItem.svelte";
</script>

<section class="queue">
  <header class="head">
    <h2 class="title">Очередь</h2>
    {#if $jobs.length > 0}
      <span class="count mono">{$jobs.length}</span>
    {/if}
  </header>

  {#if $jobs.length === 0}
    <div class="empty">
      <div class="empty-glyph" aria-hidden="true">▾</div>
      <p class="empty-text">Вставьте ссылку, чтобы начать</p>
      <p class="empty-sub">Загрузки появятся здесь</p>
    </div>
  {:else}
    <div class="items">
      {#each $jobs as job (job.id)}
        <QueueItem {job} />
      {/each}
    </div>
  {/if}
</section>

<style>
  .head {
    display: flex;
    align-items: baseline;
    gap: 10px;
    margin-bottom: 14px;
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

  .items {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 44px 20px;
    text-align: center;
    border: 1px dashed var(--line-strong);
    border-radius: var(--r);
    background:
      radial-gradient(
        420px 160px at 50% 0%,
        rgba(255, 90, 69, 0.05),
        transparent 70%
      ),
      var(--bg-elev);
  }
  .empty-glyph {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    border-radius: 50%;
    border: 1px solid var(--line-strong);
    color: var(--accent);
    font-size: 20px;
    margin-bottom: 4px;
  }
  .empty-text {
    margin: 0;
    color: var(--text);
    font-weight: 500;
    font-size: 15px;
  }
  .empty-sub {
    margin: 0;
    color: var(--text-faint);
    font-size: 12.5px;
  }
</style>
