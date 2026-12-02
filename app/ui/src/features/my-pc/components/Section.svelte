<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    /** The id of the heading, so the section is named for screen readers. */
    id: string;
    title: string;
    /** One line under the title that says what the section is for. */
    intro?: string;
    children: Snippet;
  }

  let { id, title, intro, children }: Props = $props();
</script>

<section class="card" aria-labelledby={id}>
  <header>
    <h2 {id}>{title}</h2>
    {#if intro}<p class="muted">{intro}</p>{/if}
  </header>
  {@render children()}
</section>

<style>
  .card { display: grid; gap: 14px; padding: 18px 20px; border: 1px solid var(--line); border-radius: 8px; background: var(--s1); min-width: 0; }
  header { display: grid; gap: 4px; }
  h2 { font-size: 32px; line-height: 1; }
</style>
