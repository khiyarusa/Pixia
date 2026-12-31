<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from './Icon.svelte';
  import { COPY, type Lang } from './i18n';
  import type { ProjectDto } from './bridge';
  import { coreImportFormat } from './core';
  import {
    importImageBytes,
    type ImageImportResult,
    type ImportEntry,
  } from './storage';

  interface Props {
    lang: Lang;
    project: ProjectDto;
    seedFiles?: File[];
    onClose: () => void;
    onImport: (entries: ImportEntry[]) => Promise<number>;
    onReplaceProject?: (project: ProjectDto) => Promise<void>;
  }

  let { lang, project, seedFiles = [], onClose, onImport, onReplaceProject }: Props = $props();
  const ui = $derived(COPY[lang].editor.assetsUi);

  interface FileOutcome {
    file: File;
    status: 'ok' | 'error' | 'oversized';
    error?: string;
    oversized?: { width: number; height: number };
    result?: ImageImportResult;
  }

  let files = $state<File[]>([]);
  let outcomes = $state<FileOutcome[]>([]);
  let processing = $state(false);
  let importing = $state(false);
  let progress = $state({ done: 0, total: 0 });
  let dragOver = $state(false);
  let fileInput = $state<HTMLInputElement | null>(null);
  let folderInput = $state<HTMLInputElement | null>(null);
  let mode = $state<'none' | 'grid' | 'auto'>('none');
  let rows = $state(1);
  let cols = $state(4);
  let trim = $state(false);
  let sheetText = $state<string | null>(null);
  let importError = $state('');
  let duplicates = $state(0);
  let formatReport = $state<{ fa: string; en: string; skippedFa: string[]; skippedEn: string[]; licenceFa: string; licenceEn: string } | null>(null);
  let formatError = $state('');
  let formatBusy = $state(false);
  const FORMAT_TEXT = {
    fa: { title: 'ورود نقشه از Tiled / LDtk / Godot', pick: 'انتخاب فایل نقشه', rem: 'یادآوری مجوز' },
    en: { title: 'Import map from Tiled / LDtk / Godot', pick: 'Choose map file', rem: 'Licence reminder' },
  } as const;
  const fcopy = $derived(FORMAT_TEXT[lang]);
  async function importMapFile(file: File | undefined): Promise<void> {
    if (!file || formatBusy) return;
    formatBusy = true;
    formatError = '';
    formatReport = null;
    try {
      const name = file.name.toLowerCase();
      const format = name.endsWith('.tmx') ? 'tmx' : name.endsWith('.ldtk') ? 'ldtk' : name.endsWith('.tscn') ? 'tscn' : '';
      if (!format) throw new Error(lang === 'fa' ? 'فقط .tmx، .ldtk یا .tscn' : 'Only .tmx, .ldtk or .tscn files');
      const content = await file.text();
      const result = await coreImportFormat(format, content);
      const rep = result.report as Record<string, unknown>;
      formatReport = {
        fa: String(rep.reportFa ?? ''),
        en: String(rep.reportEn ?? ''),
        skippedFa: Array.isArray(rep.skipped) ? (rep.skipped as string[]) : [],
        skippedEn: Array.isArray(rep.skipped) ? (rep.skipped as string[]) : [],
        licenceFa: String(rep.licenceReminderFa ?? ''),
        licenceEn: String(rep.licenceReminderEn ?? ''),
      };
      await onReplaceProject?.(result.snapshot.project);
    } catch (error) {
      formatError = error instanceof Error ? error.message : String(error);
    } finally {
      formatBusy = false;
    }
  }

  const IMAGE_RE = /\.(png|jpe?g|webp|gif)$/i;

  function baseName(name: string): string {
    return name.replace(/^.*[\\/]/, '').replace(/\.[^.]+$/, '');
  }

  function bytesToBase64(bytes: Uint8Array): string {
    let binary = '';
    const chunk = 0x8000;
    for (let i = 0; i < bytes.length; i += chunk) {
      binary += String.fromCharCode(...bytes.subarray(i, i + chunk));
    }
    return btoa(binary);
  }

  async function fileToBase64(file: File): Promise<string> {
    return bytesToBase64(new Uint8Array(await file.arrayBuffer()));
  }

  const imageFiles = $derived(files.filter((file) => IMAGE_RE.test(file.name)));
  const jsonFile = $derived(files.find((file) => /\.json$/i.test(file.name)) ?? null);
  const effectiveMode = $derived(jsonFile ? 'sheet' : mode);
  const failureCount = $derived(outcomes.filter((item) => item.status !== 'ok').length);

  async function analyze(): Promise<void> {
    if (processing) return;
    processing = true;
    importError = '';
    outcomes = [];
    duplicates = 0;
    try {
      sheetText = null;
      if (jsonFile) {
        try {
          sheetText = await jsonFile.text();
        } catch (error) {
          outcomes = [
            {
              file: jsonFile,
              status: 'error',
              error: error instanceof Error ? error.message : String(error),
            },
          ];
          return;
        }
      }
      const images = imageFiles;
      progress = { done: 0, total: images.length };
      for (let index = 0; index < images.length; index += 1) {
        const file = images[index];
        if (!file) continue;
        let outcome: FileOutcome;
        try {
          const base64 = await fileToBase64(file);
          const result = await importImageBytes(base64, file.name, {
            mode: effectiveMode === 'sheet' ? 'none' : (effectiveMode as 'none' | 'grid' | 'auto'),
            rows,
            cols,
            trim,
            sheetJson: effectiveMode === 'sheet' ? (sheetText ?? undefined) : undefined,
          });
          if (result.ok) {
            outcome = { file, status: 'ok', result };
          } else if (result.oversized) {
            outcome = { file, status: 'oversized', error: result.error, oversized: result.oversized };
          } else {
            outcome = { file, status: 'error', error: result.error ?? 'import failed' };
          }
        } catch (error) {
          outcome = {
            file,
            status: 'error',
            error: error instanceof Error ? error.message : String(error),
          };
        }
        outcomes = [...outcomes, outcome];
        progress = { done: index + 1, total: images.length };
        if (index % 8 === 7) {
          await new Promise((resolve) => setTimeout(resolve, 0));
        }
      }
      if (images.length === 0) {
        outcomes = [
          {
            file: files[0] ?? new File([], 'empty'),
            status: 'error',
            error: 'no image files found',
          },
        ];
      }
    } finally {
      processing = false;
    }
    await refreshEntries();
  }

  async function applyResize(outcome: FileOutcome): Promise<void> {
    if (processing) return;
    processing = true;
    try {
      const base64 = await fileToBase64(outcome.file);
      const result = await importImageBytes(base64, outcome.file.name, {
        mode: effectiveMode === 'sheet' ? 'none' : (effectiveMode as 'none' | 'grid' | 'auto'),
        rows,
        cols,
        trim,
        sheetJson: effectiveMode === 'sheet' ? (sheetText ?? undefined) : undefined,
        resizeTo: 2048,
      });
      outcomes = outcomes.map((item) =>
        item === outcome
          ? result.ok
            ? { file: outcome.file, status: 'ok' as const, result }
            : { file: outcome.file, status: 'error' as const, error: result.error ?? 'import failed' }
          : item,
      );
      await refreshEntries();
    } finally {
      processing = false;
    }
  }

  interface Staged {
    entries: ImportEntry[];
    duplicates: number;
  }

  function buildEntries(): Staged {
    const existing = new Set(project.assets.map((asset) => asset.path));
    const entries: ImportEntry[] = [];
    let skipped = 0;
    for (const outcome of outcomes) {
      if (outcome.status !== 'ok' || !outcome.result) continue;
      const frames = outcome.result.frames;
      const multi = frames.length > 1;
      const stem = baseName(outcome.file.name);
      const tags = outcome.result.animations;
      frames.forEach((frame, index) => {
        const path = `assets/imported/${frame.sha256.slice(0, 16)}.png`;
        if (existing.has(path)) {
          skipped += 1;
          return;
        }
        existing.add(path);
        let label = stem;
        if (multi) {
          const tag = tags.find((item) => item.frames.includes(index));
          label = tag ? `${tag.name} ${tag.frames.indexOf(index) + 1}` : `${stem} ${index + 1}`;
        }
        entries.push({
          name: label,
          pngBase64: frame.pngBase64,
          sha256: frame.sha256,
          width: frame.width,
          height: frame.height,
          frameName: frame.name,
        });
      });
    }
    return { entries, duplicates: skipped };
  }

  let staged = $state<Staged>({ entries: [], duplicates: 0 });

  async function refreshEntries(): Promise<void> {
    staged = buildEntries();
    duplicates = staged.duplicates;
  }

  function previewFrames(): Array<{ key: string; src: string; label: string }> {
    const list: Array<{ key: string; src: string; label: string }> = [];
    let count = 0;
    for (const outcome of outcomes) {
      if (outcome.status !== 'ok' || !outcome.result) continue;
      outcome.result.frames.forEach((frame, index) => {
        if (count >= 24) return;
        count += 1;
        list.push({
          key: `${outcome.file.name}-${index}`,
          src: `data:image/png;base64,${frame.pngBase64}`,
          label: frame.name,
        });
      });
    }
    return list;
  }

  const previews = $derived(previewFrames());

  function acceptFiles(list: FileList | File[] | null): void {
    if (!list) return;
    const incoming = Array.from(list).filter(
      (file) => IMAGE_RE.test(file.name) || /\.json$/i.test(file.name),
    );
    if (incoming.length === 0) return;
    files = incoming;
    void analyze();
  }

  async function runImport(): Promise<void> {
    if (importing || staged.entries.length === 0) return;
    importing = true;
    importError = '';
    try {
      await onImport(staged.entries);
      onClose();
    } catch (error) {
      importError = error instanceof Error ? error.message : String(error);
    } finally {
      importing = false;
    }
  }

  function onDropFiles(event: DragEvent): void {
    event.preventDefault();
    dragOver = false;
    acceptFiles(event.dataTransfer?.files ?? null);
  }

  onMount(() => {
    if (seedFiles.length > 0) {
      acceptFiles(seedFiles);
    }
  });
</script>

<div
  class="modal-backdrop"
  role="presentation"
  onclick={(event) => {
    if (event.target === event.currentTarget) onClose();
  }}
  onkeydown={(event) => {
    if (event.key === 'Escape') onClose();
  }}
  tabindex="-1"
>
  <div
    class="import-dialog"
    role="dialog"
    aria-modal="true"
    aria-label={ui.importTitle}
    tabindex="-1"
    data-testid="asset-import-dialog"
    ondragover={(event) => {
      event.preventDefault();
      dragOver = true;
    }}
    ondragleave={() => {
      dragOver = false;
    }}
    ondrop={onDropFiles}
  >
    <header class="dialog-head">
      <div>
        <h2>{ui.importTitle}</h2>
        <p class="licence-note">{ui.licenceReminder}</p>
      </div>
      <button
        type="button"
        class="icon-btn small"
        aria-label={ui.close}
        title={ui.close}
        data-testid="asset-import-close"
        onclick={onClose}
      >
        <Icon name="close" size={16} />
      </button>
    </header>

    <div class="dialog-body">
      <div class="drop-zone {dragOver ? 'over' : ''}" data-testid="asset-drop-zone">
        <Icon name="assets" size={26} />
        <p>{ui.importDrop}</p>
        <div class="drop-actions">
          <button
            type="button"
            class="btn-secondary"
            data-testid="asset-choose-files"
            onclick={() => fileInput?.click()}
          >
            <Icon name="assets" size={15} />
            <span>{ui.chooseFiles}</span>
          </button>
          <button
            type="button"
            class="btn-secondary"
            data-testid="asset-choose-folder"
            onclick={() => folderInput?.click()}
          >
            <Icon name="scene" size={15} />
            <span>{ui.importFolder}</span>
          </button>
        </div>
        <input
          bind:this={fileInput}
          type="file"
          multiple
          accept="image/png,image/jpeg,image/webp,image/gif,.json"
          class="visually-hidden"
          data-testid="asset-import-input"
          onchange={(event) => {
            acceptFiles(event.currentTarget.files);
            event.currentTarget.value = '';
          }}
        />
        <input
          bind:this={folderInput}
          type="file"
          multiple
          webkitdirectory
          class="visually-hidden"
          data-testid="asset-import-folder-input"
          onchange={(event) => {
            acceptFiles(event.currentTarget.files);
            event.currentTarget.value = '';
          }}
        />
      </div>

      <div class="slice-options">
        <div class="chip-row" role="group" aria-label={ui.preview}>
          {#if jsonFile}
            <span class="chip active" data-testid="slice-mode-sheet">{ui.modeSheet}</span>
          {:else}
            <button
              type="button"
              class="chip {mode === 'none' ? 'active' : ''}"
              data-testid="slice-mode-none"
              onclick={() => {
                mode = 'none';
                void analyze();
              }}
            >
              {ui.modeNone}
            </button>
            <button
              type="button"
              class="chip {mode === 'grid' ? 'active' : ''}"
              data-testid="slice-mode-grid"
              onclick={() => {
                mode = 'grid';
                void analyze();
              }}
            >
              {ui.modeGrid}
            </button>
            <button
              type="button"
              class="chip {mode === 'auto' ? 'active' : ''}"
              data-testid="slice-mode-auto"
              onclick={() => {
                mode = 'auto';
                void analyze();
              }}
            >
              {ui.modeAuto}
            </button>
          {/if}
        </div>
        <div class="option-row">
          {#if mode === 'grid' && !jsonFile}
            <label class="field-inline">
              <span>{ui.rows}</span>
              <input
                type="number"
                min="1"
                max="64"
                value={rows}
                data-testid="slice-rows"
                onchange={(event) => {
                  rows = Math.max(1, Math.floor(Number(event.currentTarget.value) || 1));
                  void analyze();
                }}
              />
            </label>
            <label class="field-inline">
              <span>{ui.cols}</span>
              <input
                type="number"
                min="1"
                max="64"
                value={cols}
                data-testid="slice-cols"
                onchange={(event) => {
                  cols = Math.max(1, Math.floor(Number(event.currentTarget.value) || 1));
                  void analyze();
                }}
              />
            </label>
          {/if}
          <label class="check-inline">
            <input
              type="checkbox"
              checked={trim}
              data-testid="slice-trim"
              onchange={(event) => {
                trim = event.currentTarget.checked;
                void analyze();
              }}
            />
            <span>{ui.trim}</span>
          </label>
        </div>
      </div>

      {#if processing}
        <p class="status-line" data-testid="asset-import-progress">
          {ui.processing} {progress.done}/{progress.total}
        </p>
      {/if}

      {#if outcomes.length > 0}
        <section class="report" data-testid="asset-import-report">
          <ul class="outcome-list">
            {#each outcomes as outcome (outcome.file.name + outcome.status)}
              <li class="outcome {outcome.status}" data-testid="outcome-{outcome.file.name}">
                <div class="outcome-main">
                  <strong dir="ltr">{outcome.file.name}</strong>
                  {#if outcome.status === 'ok' && outcome.result}
                    <span>
                      {outcome.result.width}×{outcome.result.height} · {outcome.result.frames.length}
                      {ui.framesCount}
                    </span>
                    {#if outcome.result.animations.length > 0}
                      <span class="tags">
                        {ui.animationsLabel}:
                        {outcome.result.animations.map((tag) => `${tag.name} (${tag.frames.length})`).join('، ')}
                      </span>
                    {/if}
                    {#each outcome.result.warnings as warning}
                      <span class="warn">{warning}</span>
                    {/each}
                  {:else if outcome.status === 'oversized' && outcome.oversized}
                    <span class="warn">
                      {ui.oversizedTitle}: {outcome.oversized.width}×{outcome.oversized.height} — {ui.oversizedBody}
                    </span>
                    <button
                      type="button"
                      class="btn-secondary small"
                      data-testid="outcome-resize"
                      disabled={processing}
                      onclick={() => void applyResize(outcome)}
                    >
                      {ui.resizeImport}
                    </button>
                  {:else}
                    <span class="err">{outcome.error}</span>
                  {/if}
                </div>
              </li>
            {/each}
          </ul>
          {#if failureCount > 0}
            <p class="section-label">{ui.failuresTitle}</p>
          {/if}
          {#if duplicates > 0}
            <p class="status-line" data-testid="asset-import-duplicates">
              {duplicates} · {ui.duplicateSkipped}
            </p>
          {/if}
        </section>
      {/if}

      {#if previews.length > 0}
        <section class="preview-section">
          <div class="preview-head">
            <span class="section-label">{ui.preview}</span>
            <span class="count-pill">{staged.entries.length} {ui.framesCount}</span>
          </div>
          <div class="frame-grid" data-testid="slice-preview">
            {#each previews as item (item.key)}
              <figure>
                <img src={item.src} alt={item.label} />
              </figure>
            {/each}
          </div>
        </section>
      {/if}

      <section class="format-import" data-testid="format-import">
        <span class="section-label">{fcopy.title}</span>
        <label class="btn-secondary">
          <span>{fcopy.pick}</span>
          <input
            type="file"
            accept=".tmx,.ldtk,.tscn"
            data-testid="format-import-input"
            onchange={(event) => {
              const file = event.currentTarget.files?.[0];
              void importMapFile(file);
              event.currentTarget.value = '';
            }}
          />
        </label>
        {#if formatError}
          <p class="err" role="alert" data-testid="format-import-error">{formatError}</p>
        {/if}
        {#if formatReport}
          <div class="report" data-testid="format-import-report">
            <p>{lang === 'fa' ? formatReport.fa : formatReport.en}</p>
            <p class="licence-note">{fcopy.rem}: {lang === 'fa' ? formatReport.licenceFa : formatReport.licenceEn}</p>
          </div>
        {/if}
      </section>
      {#if importError}
        <p class="err" role="alert">{importError}</p>
      {/if}
    </div>

    <footer class="dialog-foot">
      <button type="button" class="btn-secondary" data-testid="asset-import-cancel" onclick={onClose}>
        {ui.close}
      </button>
      <button
        type="button"
        class="btn-primary"
        data-testid="asset-import-run"
        disabled={processing || importing || staged.entries.length === 0}
        onclick={() => void runImport()}
      >
        {importing ? ui.importing : `${ui.importFrames} (${staged.entries.length})`}
      </button>
    </footer>
  </div>
</div>

<style>
  .modal-backdrop {
    position: fixed;
    inset: 0;
    z-index: 80;
    display: grid;
    place-items: center;
    padding: 24px;
    background: rgb(5 7 12 / 0.72);
    backdrop-filter: blur(4px);
  }
  .import-dialog {
    width: min(760px, 100%);
    max-height: min(86vh, 740px);
    display: flex;
    flex-direction: column;
    border-radius: 18px;
    border: 1px solid var(--border);
    background: var(--surface);
    box-shadow: 0 24px 70px rgb(0 0 0 / 0.45);
    overflow: hidden;
  }
  .dialog-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
    padding: 16px 18px 10px;
  }
  .dialog-head h2 {
    margin: 0;
    font-size: 17px;
  }
  .licence-note {
    margin: 4px 0 0;
    color: var(--muted);
    font-size: 11.5px;
  }
  .dialog-body {
    padding: 4px 18px 12px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .drop-zone {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    padding: 18px 14px;
    border-radius: 14px;
    border: 1.5px dashed var(--border);
    background: rgb(255 255 255 / 0.02);
    color: var(--muted);
    text-align: center;
    transition:
      border-color 0.16s ease,
      background 0.16s ease;
  }
  .drop-zone.over {
    border-color: var(--accent, #ffb020);
    background: rgb(255 176 32 / 0.08);
  }
  .drop-zone p {
    margin: 0;
    font-size: 12px;
    line-height: 1.7;
  }
  .drop-actions {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    justify-content: center;
  }
  .slice-options {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .chip-row {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }
  .chip {
    min-height: 28px;
    padding: 0 11px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--muted);
    font: inherit;
    font-size: 11.5px;
    cursor: pointer;
  }
  .chip.active {
    border-color: transparent;
    background: linear-gradient(180deg, #62b1ff, #3f93f2);
    color: #081221;
    font-weight: 700;
  }
  .option-row {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }
  .field-inline {
    display: flex;
    align-items: center;
    gap: 5px;
    font-size: 11px;
    color: var(--muted);
  }
  .field-inline input {
    width: 52px;
    height: 26px;
    border-radius: 7px;
    border: 1px solid var(--border);
    background: var(--bg);
    color: var(--text);
    font: inherit;
    padding: 0 6px;
  }
  .check-inline {
    display: flex;
    align-items: center;
    gap: 5px;
    font-size: 11px;
    color: var(--muted);
  }
  .report {
    border-radius: 12px;
    border: 1px solid var(--border);
    padding: 8px 10px;
    background: rgb(255 255 255 / 0.02);
  }
  .outcome-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 5px;
    max-height: 170px;
    overflow-y: auto;
  }
  .outcome-main {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
    font-size: 11.5px;
    color: var(--muted);
  }
  .outcome-main strong {
    color: var(--text);
    font-weight: 600;
  }
  .outcome.error .err,
  .err {
    color: var(--danger, #ff6b6b);
  }
  .outcome.oversized .warn,
  .warn {
    color: #ffb020;
  }
  .tags {
    color: #9dd0ff;
  }
  .btn-secondary.small {
    min-height: 26px;
    padding: 0 9px;
    font-size: 11px;
  }
  .section-label {
    font-size: 11px;
    font-weight: 700;
    color: var(--muted);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
  .status-line {
    margin: 4px 0 0;
    font-size: 11.5px;
    color: var(--muted);
  }
  .preview-head {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 6px;
  }
  .count-pill {
    padding: 1px 8px;
    border-radius: 999px;
    background: rgb(255 255 255 / 0.08);
    font-size: 10.5px;
    color: var(--muted);
  }
  .frame-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(58px, 1fr));
    gap: 7px;
  }
  .frame-grid figure {
    margin: 0;
    aspect-ratio: 1;
    display: grid;
    place-items: center;
    padding: 4px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background:
      repeating-conic-gradient(rgb(255 255 255 / 0.05) 0% 25%, transparent 0% 50%) 50% / 12px 12px,
      var(--bg);
  }
  .frame-grid img {
    max-width: 100%;
    max-height: 100%;
    image-rendering: pixelated;
  }
  .dialog-foot {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding: 12px 18px 16px;
    border-top: 1px solid var(--border);
  }
  .btn-primary,
  .btn-secondary {
    min-height: 34px;
    padding: 0 14px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: 12.5px;
    font-weight: 600;
    cursor: pointer;
  }
  .btn-primary {
    border-color: transparent;
    background: linear-gradient(180deg, #ffc24d, #ffb020);
    color: #1b1200;
  }
  .btn-primary:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .visually-hidden {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
    white-space: nowrap;
  }
  .icon-btn.small {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--text);
    display: grid;
    place-items: center;
    cursor: pointer;
  }
</style>
