<script lang="ts">
  import { jobs } from "../stores";
  import QueueItem from "./QueueItem.svelte";
  import SectionHeader from "./SectionHeader.svelte";
</script>

<section class="queue">
  <SectionHeader title="Очередь" count={$jobs.length} />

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
        color-mix(in srgb, var(--accent) 5%, transparent),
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
    font-size: var(--fs-lg);
  }
  .empty-sub {
    margin: 0;
    color: var(--text-faint);
    font-size: var(--fs-xs);
  }
</style>
