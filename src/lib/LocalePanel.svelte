<script lang="ts">
  import type { Lang } from './i18n';
  import type { CommandDto, LocaleEntryDto, ProjectDto } from './bridge';
  import Icon from './Icon.svelte';

  interface Props {
    lang: Lang;
    project: ProjectDto;
    onApply: (commands: CommandDto[], labelFa: string, labelEn: string) => Promise<void>;
  }
  let { lang, project, onApply }: Props = $props();

  const COPY_LOCAL = {
    fa: {
      title: 'جدول رشته‌ها',
      subtitle: 'هر متن یک کلید داره و دو ستون فارسی و انگلیسی. هر تغییر با یک واگرد برمی‌گرده.',
      extract: 'استخراج متن‌های بازی',
      add: 'رشتهٔ تازه',
      key: 'کلید',
      fa: 'فارسی',
      en: 'انگلیسی',
      delete: 'برداشتن',
      missing: 'ترجمهٔ جامانده',
      missingNone: 'همهٔ رشته‌ها هر دو زبان رو دارن.',
      empty: 'هنوز رشته‌ای نیست؛ «استخراج متن‌های بازی» رو بزن تا متن‌های رابط، گفت‌وگو، مأموریت و وسیله‌ها بیان این‌جا.',
      count: 'رشته',
      search: 'جست‌جو در متن‌ها',
      note: 'داخل بازی، اگر متن یک ویجت یا گفت‌وگو برابر کلید جدول باشه، زبان بازی همون سطر رو نشون می‌ده. عددها و نام‌ها با جداسازی دوجهته نمایش داده می‌شن.',
    },
    en: {
      title: 'String table',
      subtitle: 'Every text has a key and Persian/English columns. Each change is one undo step.',
      extract: 'Extract game text',
      add: 'New string',
      key: 'Key',
      fa: 'Persian',
      en: 'English',
      delete: 'Remove',
      missing: 'Missing translations',
      missingNone: 'Every string has both languages.',
      empty: 'No strings yet — press Extract game text to pull UI, dialogue, quest and item text here.',
      count: 'strings',
      search: 'Search text',
      note: 'In game, when widget or dialogue text equals a table key, the runtime shows that row for the active language. Numbers and names use bidi isolation.',
    },
  } as const;
  const copy = $derived(COPY_LOCAL[lang]);
  const entries = $derived(project.strings ?? []);
  let filter = $state('');
  const filtered = $derived(
    entries
      .map((entry, index) => ({ ...entry, index }))
      .filter((entry) =>
        filter.trim() === ''
          ? true
          : [entry.key, entry.fa, entry.en].some((text) =>
              text.toLowerCase().includes(filter.trim().toLowerCase()),
            ),
      ),
  );
  const missing = $derived(entries.filter((entry) => entry.fa.trim() === '' || entry.en.trim() === ''));

  function commit(next: LocaleEntryDto[]): void {
    void onApply(
      [{ type: 'setStrings', entries: next }],
      'ویرایش جدول ترجمه',
      'Edit string table',
    );
  }

  function updateEntry(index: number, patch: Partial<LocaleEntryDto>): void {
    if (patch.key !== undefined) {
      const clean = patch.key.trim().replace(/[^A-Za-z0-9._-]/g, '_').slice(0, 64);
      patch = { ...patch, key: clean };
    }
    const next = entries.map((entry, i) => (i === index ? { ...entry, ...patch } : entry));
    commit(next);
  }

  function addEntry(): void {
    let n = entries.length + 1;
    while (entries.some((entry) => entry.key === `text.new.${n}`)) n += 1;
    commit([...entries, { key: `text.new.${n}`, fa: '', en: '' }]);
  }

  function removeEntry(index: number): void {
    commit(entries.filter((_, i) => i !== index));
  }

  function extract(): void {
    void onApply([{ type: 'extractStrings' }], 'استخراج متن‌ها به جدول ترجمه', 'Extract text to string table');
  }
</script>

<div class="locale-panel" data-testid="locale-panel">
  <section class="card">
    <h3>{copy.title} <span class="count" data-testid="locale-count">{entries.length} {copy.count}</span></h3>
    <p class="hint">{copy.subtitle}</p>
    <div class="actions">
      <button type="button" class="primary-btn" data-testid="locale-extract" onclick={extract}>
        <Icon name="sparkle" size={14} /><span>{copy.extract}</span>
      </button>
      <button type="button" class="mini-btn" data-testid="locale-add" onclick={addEntry}>
        <Icon name="plus" size={13} /><span>{copy.add}</span>
      </button>
    </div>
  </section>

  <section class="card warning-card {missing.length === 0 ? 'ok' : ''}" data-testid="locale-missing">
    <strong>{copy.missing}: <span data-testid="locale-missing-count">{missing.length}</span></strong>
    {#if missing.length === 0}
      <p class="hint">{copy.missingNone}</p>
    {:else}
      <ul>
        {#each missing as entry (entry.key)}
          <li><code>{entry.key}</code> — {entry.fa.trim() === '' ? copy.fa : copy.en}</li>
        {/each}
      </ul>
    {/if}
  </section>

  {#if entries.length === 0}
    <p class="empty" data-testid="locale-empty">{copy.empty}</p>
  {:else}
    <label class="search">
      <span class="sr">{copy.search}</span>
      <input
        type="search"
        placeholder={copy.search}
        value={filter}
        data-testid="locale-search"
        oninput={(event) => (filter = event.currentTarget.value)}
      />
    </label>
    <div class="table" data-testid="locale-rows">
      {#each filtered as entry (entry.key)}
        <div class="row" data-testid="locale-row-{entry.key}">
          <div class="row-head">
            <input
              type="text"
              class="key-input"
              value={entry.key}
              aria-label={copy.key}
              data-testid="locale-key-{entry.index}"
              onchange={(event) => updateEntry(entry.index, { key: event.currentTarget.value })}
            />
            <button
              type="button"
              class="icon-btn delete"
              aria-label={copy.delete}
              title={copy.delete}
              data-testid="locale-delete-{entry.index}"
              onclick={() => removeEntry(entry.index)}
            >
              <Icon name="trash" size={14} />
            </button>
          </div>
          <label class="cell">
            <span>{copy.fa}</span>
            <textarea
              rows="2"
              value={entry.fa}
              dir={lang === 'fa' ? 'rtl' : 'ltr'}
              data-testid="locale-fa-{entry.index}"
              onchange={(event) => updateEntry(entry.index, { fa: event.currentTarget.value.slice(0, 500) })}
            ></textarea>
          </label>
          <label class="cell">
            <span>{copy.en}</span>
            <textarea
              rows="2"
              value={entry.en}
              dir="ltr"
              data-testid="locale-en-{entry.index}"
              onchange={(event) => updateEntry(entry.index, { en: event.currentTarget.value.slice(0, 500) })}
            ></textarea>
          </label>
        </div>
      {/each}
    </div>
  {/if}
  <p class="hint">{copy.note}</p>
</div>

<style>
  .locale-panel { display: grid; gap: 10px; font-size: 12px; }
  .card { border: 1px solid var(--border); border-radius: 12px; padding: 10px; background: var(--panel-2, rgb(255 255 255 / 0.02)); display: grid; gap: 8px; }
  h3 { margin: 0; font-size: 12px; font-weight: 700; color: var(--text, #eef); display: flex; align-items: center; justify-content: space-between; gap: 6px; }
  .count { color: var(--muted, #9aa4b2); font-weight: 500; font-size: 11px; }
  .hint { margin: 0; color: var(--muted, #9aa4b2); line-height: 1.65; }
  .actions { display: flex; flex-wrap: wrap; gap: 6px; }
  .primary-btn, .mini-btn, .icon-btn { border: 1px solid var(--border); border-radius: 8px; background: transparent; color: var(--text, #eef); padding: 6px 9px; font: inherit; cursor: pointer; display: inline-flex; align-items: center; gap: 5px; }
  .primary-btn { border-color: var(--accent, #ffb020); color: var(--accent, #ffb020); }
  .icon-btn { padding: 5px; }
  .delete { color: #ffb3b3; border-color: rgb(255 120 120 / 0.4); }
  .warning-card { border-color: rgb(255 190 90 / 0.4); }
  .warning-card.ok { border-color: rgb(80 200 130 / 0.35); }
  .warning-card ul { margin: 0; padding-inline-start: 16px; color: var(--muted, #9aa4b2); max-height: 110px; overflow: auto; }
  .empty { margin: 0; color: var(--muted, #9aa4b2); line-height: 1.7; }
  .search input { width: 100%; border: 1px solid var(--border); border-radius: 8px; background: var(--bg-2, #12151d); color: var(--text, #eef); padding: 7px 9px; font: inherit; }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); }
  .table { display: grid; gap: 8px; max-height: 46vh; overflow-y: auto; padding-inline-end: 2px; }
  .row { border: 1px solid var(--border); border-radius: 10px; padding: 8px; display: grid; gap: 6px; }
  .row-head { display: flex; align-items: center; gap: 6px; }
  .key-input { flex: 1; min-width: 0; border: 1px solid var(--border); border-radius: 7px; background: var(--bg-2, #12151d); color: var(--text, #eef); padding: 5px 7px; font: 11px ui-monospace, monospace; direction: ltr; }
  .cell { display: grid; gap: 3px; color: var(--muted, #9aa4b2); }
  .cell textarea { width: 100%; resize: vertical; border: 1px solid var(--border); border-radius: 7px; background: var(--bg-2, #12151d); color: var(--text, #eef); padding: 6px 8px; font: inherit; line-height: 1.5; }
</style>
