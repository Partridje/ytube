<script lang="ts">
  import { toasts, dismissToast } from "../toast";
</script>

<div class="toasts" aria-live="polite">
  {#each $toasts as t (t.id)}
    <div class="toast {t.kind}" role={t.kind === "error" ? "alert" : "status"}>
      <span class="msg">{t.message}</span>
      <button class="close" aria-label="Закрыть" on:click={() => dismissToast(t.id)}>
        ×
      </button>
    </div>
  {/each}
</div>

<style>
  .toasts {
    position: fixed;
    right: 14px;
    bottom: 14px;
    z-index: 50;
    display: flex;
    flex-direction: column;
    gap: 8px;
    max-width: min(380px, calc(100vw - 28px));
    pointer-events: none;
  }

  .toast {
    pointer-events: auto;
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 11px 12px;
    background: var(--bg-elev-2);
    border: 1px solid var(--line-strong);
    border-left-width: 3px;
    border-left-color: var(--accent);
    border-radius: var(--r-sm);
    box-shadow: var(--shadow);
    color: var(--text);
    font-size: var(--fs-sm);
    line-height: 1.4;
    animation: toast-in 0.32s cubic-bezier(0.22, 1, 0.36, 1) both;
  }
  .toast.error {
    border-left-color: var(--err);
  }
  .toast.success {
    border-left-color: var(--ok);
  }
  .toast.info {
    border-left-color: var(--accent);
  }

  .msg {
    flex: 1;
    min-width: 0;
    word-break: break-word;
  }

  .close {
    flex-shrink: 0;
    margin: -2px -2px 0 0;
    width: 20px;
    height: 20px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: var(--r-xs);
    background: transparent;
    color: var(--text-faint);
    font-size: 17px;
    line-height: 1;
    transition: color var(--dur) ease, background var(--dur) ease;
  }
  .close:hover {
    color: var(--text);
    background: var(--bg-elev);
  }

  @keyframes toast-in {
    from {
      opacity: 0;
      transform: translateY(8px) scale(0.98);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .toast {
      animation: none;
    }
  }
</style>
