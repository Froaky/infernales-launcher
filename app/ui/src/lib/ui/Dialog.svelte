<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    open: boolean;
    /** The id of the heading inside `children`, which names the dialog for screen readers. */
    titleId: string;
    /** Called when the player closes the dialog with Escape. */
    onclose: () => void;
    children: Snippet;
  }

  let { open, titleId, onclose, children }: Props = $props();

  let element = $state<HTMLDialogElement>();

  // The native dialog gives the focus trap, Escape and the return of the focus for free.
  $effect(() => {
    if (!element) return;
    if (open && !element.open) element.showModal();
    if (!open && element.open) element.close();
  });
</script>

<dialog bind:this={element} aria-labelledby={titleId} {onclose}>
  {#if open}
    <div class="body">{@render children()}</div>
  {/if}
</dialog>

<style>
  dialog {
    width: min(640px, 94vw); padding: 0; border: 1px solid var(--line); border-radius: 12px;
    background: var(--s1); color: var(--text);
  }
  dialog::backdrop { background: var(--backdrop); }
  .body { padding: 22px 24px; }
  :global(dialog h2) { font-size: 36px; margin-bottom: 4px; }
</style>
