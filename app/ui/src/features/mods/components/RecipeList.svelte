<script lang="ts">
  import type { RecipeDto } from '../../../lib/api';
  import { getLocale, t } from '../../../lib/i18n';
  import ErrorNotice from '../../../lib/ui/ErrorNotice.svelte';
  import type { RecipesState } from '../mods.store.svelte';
  import { prettySlug } from '../pretty-slug';

  interface Props {
    recipes: RecipesState;
    /** The recipe whose plan the tray is showing, if any. */
    chosenId: string | null;
    onchoose: (recipeId: string) => void;
    onretry: () => void;
  }

  let { recipes, chosenId, onchoose, onretry }: Props = $props();

  // Each goal gets one of the poster colours, always the same one.
  const COLORS = ['--poster-6', '--poster-4', '--poster-5', '--poster-2'] as const;
</script>

<p class="intro muted">{t('mods.recipes.intro')}</p>

{#if recipes.status === 'failed'}
  <ErrorNotice error={recipes.error} onretry={onretry} />
{:else if recipes.status === 'idle'}
  <p class="muted" role="status">{t('mods.recipes.loading')}</p>
{:else}
  <ul class="goals">
    {#each recipes.recipes as recipe, index (recipe.id)}
      {@render goal(recipe, index)}
    {/each}
  </ul>
{/if}

{#snippet goal(recipe: RecipeDto, index: number)}
  {@const locale = getLocale()}
  {@const isChosen = recipe.id === chosenId}
  <li class={['goal', isChosen && 'goal--chosen']} style:--c={`var(${COLORS[index % COLORS.length]})`}>
    <span class="gi" aria-hidden="true">{[...recipe.name[locale]][0]}</span>
    <h3>{recipe.name[locale]}</h3>
    <p class="muted">{recipe.description[locale]}</p>
    <details>
      <summary>{t(recipe.mods.length === 1 ? 'mods.recipes.includes_one' : 'mods.recipes.includes_other', { count: recipe.mods.length })}</summary>
      <ul class="mods">
        {#each recipe.mods as mod (mod.slug)}
          <li><b>{prettySlug(mod.slug)}</b> <span class="muted">{mod.reason[locale]}</span></li>
        {/each}
      </ul>
    </details>
    <button type="button" class={['btn', isChosen ? 'btn--ok' : 'btn--red']} data-recipe={recipe.id} aria-pressed={isChosen} onclick={() => onchoose(recipe.id)}>
      {isChosen ? t('mods.recipes.chosen') : t('mods.recipes.choose')}
      <span class="sr-only">{recipe.name[locale]}</span>
    </button>
  </li>
{/snippet}

<style>
  .intro { margin-bottom: 14px; max-width: 60ch; }
  .goals { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(250px, 1fr)); gap: 14px; }
  .goal { display: grid; gap: 8px; align-content: start; padding: 16px; background: var(--s1); border: 1px solid var(--line); border-radius: 10px; }
  .goal--chosen { border-color: var(--poncho); box-shadow: inset 0 0 0 1px var(--poncho); }
  .gi {
    width: 42px; height: 42px; border-radius: 6px; display: grid; place-items: center; background: var(--c);
    color: var(--lana); font-family: var(--f-display); font-weight: 900; font-size: 26px;
  }
  h3 { font-family: var(--f-display); font-weight: 800; font-size: 28px; line-height: 0.95; margin: 0; }
  p { font-size: 14px; }
  summary { cursor: pointer; font-size: 13.5px; font-weight: 600; color: var(--poncho-hi); }
  .mods { list-style: none; margin: 8px 0 0; padding: 0; display: grid; gap: 6px; font-size: 13px; }
  .mods li { line-height: 1.3; }
  .btn { justify-self: start; }
  .btn--ok { background: var(--ok-wash); border-color: var(--ok); color: var(--ok); }
</style>
