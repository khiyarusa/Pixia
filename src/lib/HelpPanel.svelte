<script lang="ts">
  import type { Lang } from './i18n';
  import { HELP_ARTICLES, searchHelp } from './helpArticles';
  import Icon from './Icon.svelte';
  interface Props { lang: Lang; onClose: () => void; }
  let { lang, onClose }: Props = $props();
  let query = $state('');
  let active = $state(HELP_ARTICLES[0]?.id ?? '');
  const results = $derived(searchHelp(query, lang));
  const selected = $derived(results.find((a) => a.id === active) ?? results[0] ?? null);
  const copy = {
    fa: { title: 'راهنمای آفلاین پیکسیا', search: 'جست‌جو در راهنما…', close: 'بستن', empty: 'چیزی پیدا نشد.' },
    en: { title: 'Pixia offline help', search: 'Search help…', close: 'Close', empty: 'Nothing found.' },
  } as const;
  const c = $derived(copy[lang]);
</script>
<div class="help-backdrop" role="presentation" data-testid="help-panel" dir={lang === 'fa' ? 'rtl' : 'ltr'} onclick={(e) => { if (e.target === e.currentTarget) onClose(); }}>
  <div class="help-dialog" role="dialog" aria-modal="true" aria-label={c.title}>
    <header>
      <strong>{c.title}</strong>
      <button type="button" data-testid="help-close" aria-label={c.close} onclick={onClose}><Icon name="close" size={16} /></button>
    </header>
    <input type="search" placeholder={c.search} value={query} data-testid="help-search" oninput={(e) => { query = e.currentTarget.value; }} />
    <div class="help-body">
      <div class="help-list">
        {#if results.length === 0}<p class="hint">{c.empty}</p>{/if}
        {#each results as article (article.id)}
          <button type="button" class={selected?.id === article.id ? 'active' : ''} data-testid="help-result-{article.id}" onclick={() => { active = article.id; }}>
            <span>{lang === 'fa' ? article.titleFa : article.titleEn}</span>
            <em>{article.system}</em>
          </button>
        {/each}
      </div>
      {#if selected}
        <article data-testid="help-article">
          <h3>{lang === 'fa' ? selected.titleFa : selected.titleEn}</h3>
          <p>{lang === 'fa' ? selected.bodyFa : selected.bodyEn}</p>
        </article>
      {/if}
    </div>
  </div>
</div>
<style>
  .help-backdrop { position: fixed; inset: 0; z-index: 60; background: rgb(6 8 12 / 0.62); display: grid; place-items: center; padding: 20px; backdrop-filter: blur(3px); }
  .help-dialog { width: min(760px, 100%); max-height: min(620px, 88vh); overflow: hidden; display: grid; grid-template-rows: auto auto 1fr; gap: 12px; padding: 16px; border-radius: 16px; border: 1px solid var(--border); background: var(--surface, #1d2029); color: var(--text, #eef1f8); }
  header { display: flex; justify-content: space-between; align-items: center; gap: 8px; font-size: 15px; }
  header button { width: 30px; height: 30px; border-radius: 8px; border: 1px solid var(--border); background: transparent; color: var(--muted); cursor: pointer; display: grid; place-items: center; }
  input { height: 38px; padding: 0 12px; border-radius: 10px; border: 1px solid var(--border); background: var(--bg, #0c0e14); color: var(--text); font: inherit; }
  .help-body { display: grid; grid-template-columns: 240px 1fr; gap: 12px; min-height: 0; }
  .help-list { display: grid; gap: 5px; align-content: start; overflow-y: auto; max-height: 420px; }
  .help-list button { text-align: start; display: grid; gap: 2px; padding: 8px 10px; border-radius: 9px; border: 1px solid transparent; background: transparent; color: var(--text); font: inherit; cursor: pointer; }
  .help-list button.active { border-color: var(--accent); background: rgb(255 176 32 / 0.1); }
  .help-list em { font-style: normal; font-size: 10px; color: var(--muted); }
  article { padding: 14px; border-radius: 12px; border: 1px solid var(--border); background: rgb(255 255 255 / 0.02); line-height: 1.8; font-size: 13px; }
  article h3 { margin: 0 0 8px; font-size: 15px; }
  article p { margin: 0; color: var(--muted); }
  .hint { color: var(--muted); font-size: 12px; }
  @media (max-width: 720px) { .help-body { grid-template-columns: 1fr; } }
</style>
