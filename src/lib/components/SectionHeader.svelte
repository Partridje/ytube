<script lang="ts">
  export let title: string;
  export let count: number | null = null;
</script>

<header class="head">
  <h2 class="title">{title}</h2>
  {#if count != null && count > 0}
    <span class="count mono">{count}</span>
  {/if}
</header>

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
    font-size: var(--fs-xl);
    letter-spacing: -0.01em;
    color: var(--text);
  }
  .count {
    font-size: var(--fs-xs);
    color: var(--text-dim);
    padding: 1px 8px;
    border-radius: 999px;
    border: 1px solid var(--line);
    background: var(--bg-elev);
  }
</style>
