<script lang="ts">
  import { untrack } from 'svelte';
  import Icon from './Icon.svelte';
  import { COPY, type Lang } from './i18n';
  import type { CommandDto, ProjectDto } from './bridge';
  import {
    downloadExportZip,
    downloadModZip,
    downloadSingleHtml,
    exportAndroid,
    exportDesktop,
    exportFileName,
    exportMod,
    exportHtml5,
    openExportedGame,
    type ExportResult,
  } from './export';
  import {
    downloadProjectZip,
    exportProjectZip,
    importProjectZipFile,
  } from './storage';

  interface Props {
    lang: Lang;
    project: ProjectDto;
    onClose: () => void;
    onImportProject?: (project: ProjectDto) => Promise<void>;
    onApply?: (commands: CommandDto[], labelFa: string, labelEn: string) => Promise<void>;
  }

  let { lang, project, onClose, onImportProject, onApply }: Props = $props();
  const copy = $derived(COPY[lang].editor);
  const ui = $derived(copy.exportUi);
  const ANDROID_COPY = {
    fa: {
      startAndroid: 'خروجی اندروید بگیر',
      downloadAndroid: 'دانلود بستهٔ اندروید',
      mobileSettingsTitle: 'تنظیمات موبایل',
      orientationLabel: 'جهت صفحه',
      safeAreaLabel: 'حاشیهٔ امن',
      lowTierLabel: 'کیفیت کم روی گوشی ضعیف',
      touchControlsLabel: 'دکمه‌های لمسی',
      androidNote: 'بستهٔ اندروید شامل همون هستهٔ بازی و پوستهٔ Tauri 2 است. APK از پیش ساخته نمی‌شود؛ با Android SDK خودت بساز و امضا کن.',
      unsignedAndroidBody: 'بستهٔ اندروید امضا نشده و کلید امضا داخلش نیست. فقط از خروجی خودت استفاده کن و APK را خودت امضا کن.',
    },
    en: {
      startAndroid: 'Export Android bundle',
      downloadAndroid: 'Download Android bundle',
      mobileSettingsTitle: 'Mobile settings',
      orientationLabel: 'Orientation',
      safeAreaLabel: 'Safe-area inset',
      lowTierLabel: 'Low tier on weak phones',
      touchControlsLabel: 'Touch controls',
      androidNote: 'The Android bundle carries the same game core plus a Tauri 2 mobile wrapper. No APK is prebuilt; build and sign it with your own Android SDK key.',
      unsignedAndroidBody: 'The Android bundle is unsigned and contains no signing key. Use only your own export and sign the APK yourself.',
    },
  } as const;
  const acopy = $derived(ANDROID_COPY[lang]);
  const SINGLE_COPY = {
    fa: {
      size: 'حجم HTML تک‌فایلی',
      download: 'دانلود HTML تک‌فایلی',
      over: 'فایل تک‌فایلی از ۸ مگابایت بزرگ‌تره؛ برای اشتراک‌گذاری از زیپ یا پوشه استفاده کن.',
      ready: 'یک فایل آفلاین با همه‌چیز داخلش',
    },
    en: {
      size: 'Single-file HTML size',
      download: 'Download single-file HTML',
      over: 'The single-file HTML is over 8 MB; use the zip/folder export for sharing.',
      ready: 'One offline file with everything inside',
    },
  } as const;
  const scopy = $derived(SINGLE_COPY[lang]);
  const OPT_COPY = {
    fa: {
      title: 'کارت عملکرد و بهینه‌سازی',
      atlas: 'اطلس تصویرها',
      efficiency: 'بهره‌وری',
      trimmed: 'لبه‌های خالی اطلس بریده شد',
      audio: 'صدای بازی',
      tiers: 'سقف هدف صدا: زیاد / متوسط / کم',
      suggestions: 'پیشنهادها',
      noSuggestions: 'همه‌چیز مرتبه؛ پیشنهاد تازه‌ای نیست.',
      fixLowTier: 'اعمال حالت کم برای گوشی',
      fixed: 'اعمال شد ✓',
    },
    en: {
      title: 'Performance & optimizer card',
      atlas: 'Image atlas',
      efficiency: 'Efficiency',
      trimmed: 'Empty atlas edges trimmed',
      audio: 'Game audio',
      tiers: 'Audio targets: High / Medium / Low',
      suggestions: 'Suggestions',
      noSuggestions: 'All clean — no new suggestions.',
      fixLowTier: 'Apply Low tier default',
      fixed: 'Applied ✓',
    },
  } as const;
  const ocopy = $derived(OPT_COPY[lang]);
  let lowTierFixed = $state(false);

  async function applyLowTierFix(): Promise<void> {
    if (!onApply || lowTierFixed) return;
    const settings = project.mobile ?? {
      orientation: 'landscape',
      safeAreaInset: 16,
      defaultLowTier: true,
    };
    await onApply(
      [{ type: 'setMobileSettings', settings: { ...settings, defaultLowTier: true } }],
      'تنظیم نمایش موبایل',
      'Tune phone display',
    );
    lowTierFixed = true;
  }

  const ICONS = [
    { id: 'logo', labelFa: 'پیکسیا', labelEn: 'Pixia' },
    { id: 'sparkle', labelFa: 'درخشش', labelEn: 'Spark' },
    { id: 'heart', labelFa: 'قلب', labelEn: 'Heart' },
    { id: 'coin', labelFa: 'سکه', labelEn: 'Coin' },
  ] as const;

  let outputName = $state(untrack(() => project.name));
  let icon = $state<(typeof ICONS)[number]['id']>('logo');
  let target = $state<'web' | 'desktop' | 'android'>('web');
  let desktopWidth = $state(960);
  let desktopHeight = $state(540);
  let desktopFullscreen = $state(false);
  let step = $state(-1); // completed steps 0..2, 3 = all done
  let busy = $state(false);
  let error = $state('');
  let result = $state<ExportResult | null>(null);
  let runBlocked = $state(false);
  let zipBusy = $state(false);
  let zipNote = $state('');
  let zipError = $state('');
  let zipInput = $state<HTMLInputElement | null>(null);
  const MOD_COPY = {
    fa: { button: 'گرفتن قالب ماد', done: 'قالب ماد آماده شد' },
    en: { button: 'Export mod template', done: 'Mod template ready' },
  } as const;
  const mcopy = $derived(MOD_COPY[lang]);
  async function exportModNow(): Promise<void> {
    try {
      const built = await exportMod(project, outputName);
      downloadModZip(built);
      zipNote = `${mcopy.done} · ${built.fileName}`;
    } catch (err) {
      zipError = `${ui.projectZipError}${err instanceof Error ? err.message : String(err)}`;
    }
  }

  async function exportProjectZipNow(): Promise<void> {
    if (zipBusy) return;
    zipBusy = true;
    zipNote = '';
    zipError = '';
    try {
      const built = await exportProjectZip(project);
      downloadProjectZip(built.zipBase64, project.name);
      zipNote = `${built.files.length} · ${formatBytes(built.totalBytes)}`;
    } catch (err) {
      zipError = `${ui.projectZipError}${err instanceof Error ? err.message : String(err)}`;
    } finally {
      zipBusy = false;
    }
  }

  async function importProjectZipChosen(file: File | undefined): Promise<void> {
    if (!file || zipBusy) return;
    zipBusy = true;
    zipNote = '';
    zipError = '';
    try {
      const imported = await importProjectZipFile(file);
      await onImportProject?.(imported.project);
      zipNote = ui.projectZipImported;
      step = -1;
      result = null;
    } catch (err) {
      zipError = `${ui.projectZipError}${err instanceof Error ? err.message : String(err)}`;
    } finally {
      zipBusy = false;
    }
  }

  const CATEGORY_ORDER = ['shell', 'wasm', 'atlas', 'audio', 'data', 'fonts', 'desktop', 'android', 'docs'];
  const report = $derived(result?.report ?? null);
  const optimizer = $derived(report?.optimizer ?? null);

  function formatBytes(bytes: number | undefined): string {
    if (bytes === undefined) return '—';
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
  }

  async function startExport(): Promise<void> {
    if (busy) return;
    busy = true;
    error = '';
    result = null;
    runBlocked = false;
    step = 0;
    try {
      const progress = (next: number) => {
        step = next;
      };
      const built =
        target === 'desktop'
          ? await exportDesktop(
              project,
              {
                width: Math.max(320, Math.min(7680, Math.round(desktopWidth || 960))),
                height: Math.max(240, Math.min(4320, Math.round(desktopHeight || 540))),
                fullscreen: desktopFullscreen,
              },
              progress,
              outputName,
              icon,
            )
          : target === 'android'
            ? await exportAndroid(project, progress, outputName, icon)
            : await exportHtml5(project, progress, outputName, icon);
      result = built;
      step = 3;
    } catch (err) {
      error = err instanceof Error ? err.message : String(err);
      step = -1;
    } finally {
      busy = false;
    }
  }

  function close(): void {
    if (busy) return;
    onClose();
  }

  function runNow(): void {
    if (!result) return;
    runBlocked = false;
    const before = window.open('', '_blank');
    // Use the real self-contained exported HTML via blob URL.
    if (before) before.close();
    openExportedGame(result);
  }
</script>

<div
  class="export-backdrop"
  role="presentation"
  onclick={(event) => {
    if (event.target === event.currentTarget) close();
  }}
>
  <div
    class="export-dialog"
    role="dialog"
    aria-modal="true"
    aria-label={ui.dialogTitle}
    data-testid="export-dialog"
    dir={lang === 'fa' ? 'rtl' : 'ltr'}
  >
    <header class="dialog-head">
      <div>
        <h2>{ui.dialogTitle}</h2>
        <p>{ui.dialogSubtitle}</p>
      </div>
      <button
        type="button"
        class="dialog-close"
        onclick={close}
        aria-label={ui.close}
        title={ui.close}
        data-testid="export-close"
        disabled={busy}
      >
        <Icon name="close" size={18} />
      </button>
    </header>

    <div class="target-row" role="tablist" aria-label="target">
      <button
        type="button"
        class="target {target === 'web' ? 'active' : ''}"
        role="tab"
        aria-selected={target === 'web'}
        data-testid="export-target-web"
        disabled={busy}
        onclick={() => {
          target = 'web';
          result = null;
          step = -1;
          error = '';
        }}
      >
        <Icon name="globe" size={17} />
        <span>{ui.targetWeb}</span>
      </button>
      <button
        type="button"
        class="target {target === 'desktop' ? 'active' : ''}"
        role="tab"
        aria-selected={target === 'desktop'}
        data-testid="export-target-desktop"
        disabled={busy}
        onclick={() => {
          target = 'desktop';
          result = null;
          step = -1;
          error = '';
        }}
      >
        <Icon name="scene" size={17} />
        <span>{ui.targetDesktop}</span>
      </button>
      <button
        type="button"
        class="target {target === 'android' ? 'active' : ''}"
        role="tab"
        aria-selected={target === 'android'}
        data-testid="export-target-android"
        disabled={busy}
        onclick={() => {
          target = 'android';
          result = null;
          step = -1;
          error = '';
        }}
      >
        <Icon name="mobile" size={17} />
        <span>{ui.targetAndroid}</span>
      </button>
    </div>

    <div class="options-row">
      <label class="field">
        <span>{ui.nameLabel}</span>
        <input
          type="text"
          value={outputName}
          data-testid="export-name"
          disabled={busy}
          oninput={(event) => {
            outputName = event.currentTarget.value;
          }}
        />
      </label>
      <div class="field icon-field">
        <span>{ui.iconLabel}</span>
        <div class="icon-picker">
          {#each ICONS as option (option.id)}
            <button
              type="button"
              class="icon-option {icon === option.id ? 'selected' : ''}"
              aria-pressed={icon === option.id}
              aria-label={lang === 'fa' ? option.labelFa : option.labelEn}
              title={lang === 'fa' ? option.labelFa : option.labelEn}
              data-testid="export-icon-{option.id}"
              onclick={() => {
                icon = option.id;
              }}
            >
              <Icon name={option.id} size={19} />
            </button>
          {/each}
        </div>
      </div>
    </div>

    {#if target === 'android'}
      <div class="desktop-settings" data-testid="export-android-settings">
        <span class="report-label">{acopy.mobileSettingsTitle}</span>
        <div class="android-summary">
          <span class="pill">{acopy.orientationLabel}: {project.mobile?.orientation ?? 'landscape'}</span>
          <span class="pill">{acopy.safeAreaLabel}: {project.mobile?.safeAreaInset ?? 16}</span>
          <span class="pill">{acopy.lowTierLabel}: {(project.mobile?.defaultLowTier ?? true) ? '✓' : '—'}</span>
          <span class="pill">{acopy.touchControlsLabel}: {(project.touchControls ?? []).length || 4}</span>
        </div>
        <p class="save-note" data-testid="export-android-note">{acopy.androidNote}</p>
        <div class="unsigned-warning" data-testid="export-android-warning" role="note">
          <strong>{ui.unsignedTitle}</strong>
          <p>{acopy.unsignedAndroidBody}</p>
        </div>
      </div>
    {/if}
    {#if target === 'desktop'}
      <div class="desktop-settings" data-testid="export-desktop-settings">
        <span class="report-label">{ui.desktopSettingsTitle}</span>
        <div class="desktop-fields">
          <label class="field">
            <span>{ui.windowWidth}</span>
            <input
              type="number"
              min="320"
              max="7680"
              value={desktopWidth}
              data-testid="export-desktop-width"
              disabled={busy}
              oninput={(event) => {
                desktopWidth = Number(event.currentTarget.value);
              }}
            />
          </label>
          <label class="field">
            <span>{ui.windowHeight}</span>
            <input
              type="number"
              min="240"
              max="4320"
              value={desktopHeight}
              data-testid="export-desktop-height"
              disabled={busy}
              oninput={(event) => {
                desktopHeight = Number(event.currentTarget.value);
              }}
            />
          </label>
          <label class="checkbox-field">
            <input
              type="checkbox"
              checked={desktopFullscreen}
              data-testid="export-desktop-fullscreen"
              disabled={busy}
              onchange={(event) => {
                desktopFullscreen = event.currentTarget.checked;
              }}
            />
            <span>{ui.fullscreen}</span>
          </label>
        </div>
        <div class="unsigned-warning" data-testid="export-unsigned-warning" role="note">
          <strong>{ui.unsignedTitle}</strong>
          <p>{ui.unsignedBody}</p>
          <p class="save-note">{ui.saveLocation}</p>
        </div>
      </div>
    {/if}

    <ol class="steps" data-testid="export-steps">
      {#each ui.steps as label, index (label)}
        <li
          class="step {step > index ? 'done' : ''} {step === index && busy ? 'active' : ''}"
          data-testid="export-step-{index}"
        >
          <span class="step-mark">
            {#if step > index}
              <svg viewBox="0 0 24 24" width="14" height="14" aria-hidden="true">
                <path d="M5 12.5l4.5 4.5L19 7.5" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round" />
              </svg>
            {:else}
              {index + 1}
            {/if}
          </span>
          <span>{label}</span>
        </li>
      {/each}
    </ol>

    {#if busy}
      <p class="status-line" role="status">{ui.exporting}</p>
    {/if}
    {#if error}
      <p class="error-line" role="alert" data-testid="export-error">{ui.errorPrefix}{error}</p>
    {/if}

    {#if report && result}
      <div class="report" data-testid="export-size-report">
        <div class="totals">
          <div class="total-pill">
            <span>{ui.totalSize}</span>
            <strong data-testid="export-total-size">{formatBytes(report.totalBytes)}</strong>
          </div>
          <div class="total-pill">
            <span>{ui.zipSize}</span>
            <strong data-testid="export-zip-size">{formatBytes(report.zipBytes)}</strong>
          </div>
          <div class="total-pill">
            <span>{ui.filesTitle}</span>
            <strong>{report.files.length}</strong>
          </div>
        </div>
        {#if report.singleFileBytes !== undefined}
          <div class="total-pill single-pill" data-testid="export-single-info">
            <span>{scopy.size}</span>
            <strong>{formatBytes(report.singleFileBytes)}</strong>
            <em>{scopy.ready}</em>
          </div>
        {/if}
        {#if report.singleFileOverLimit}
          <p class="error-line" data-testid="export-single-warning">{scopy.over}</p>
        {/if}
        <div class="categories">
          {#each CATEGORY_ORDER as key (key)}
            <div class="category-row">
              <span>{ui.category[key] ?? key}</span>
              <div class="category-bar">
                <i style="width: {Math.max(2, Math.round(((report.categories[key] ?? 0) / Math.max(1, report.totalBytes)) * 100))}%"></i>
              </div>
              <strong>{formatBytes(report.categories[key] ?? 0)}</strong>
            </div>
          {/each}
        </div>
        <div class="stripped" data-testid="export-stripped">
          <span class="report-label">{ui.strippedTitle}</span>
          {#if report.stripped.length === 0}
            <p>{ui.strippedNone}</p>
          {:else}
            <p>{report.stripped.join(' · ')}</p>
          {/if}
        </div>
        {#if report.warnings.length > 0}
          <details class="warnings">
            <summary>{ui.warningsTitle}</summary>
            <ul>
              {#each report.warnings as warning (warning)}
                <li>{warning}</li>
              {/each}
            </ul>
          </details>
        {/if}
        {#if optimizer}
          <div class="optimizer-card" data-testid="optimizer-card">
            <span class="report-label">{ocopy.title}</span>
            <div class="optimizer-grid">
              <span data-testid="optimizer-atlas">{ocopy.atlas}: {optimizer.atlasWidth}×{optimizer.atlasHeight} · {optimizer.atlasFormat.toUpperCase()}</span>
              <span data-testid="optimizer-efficiency">{ocopy.efficiency}: {optimizer.atlasEfficiencyPct.toFixed(1)}%</span>
              <span>{formatBytes(optimizer.atlasBytes)} / {formatBytes(optimizer.sourcePngBytes)}</span>
              <span>{optimizer.trimmed ? ocopy.trimmed : '—'}</span>
              <span data-testid="optimizer-audio">{ocopy.audio}: {formatBytes(optimizer.audioBytes)}</span>
              <span>{ocopy.tiers}: {formatBytes(optimizer.audioTiers.highBytes)} / {formatBytes(optimizer.audioTiers.mediumBytes)} / {formatBytes(optimizer.audioTiers.lowBytes)}</span>
            </div>
            <p class="save-note">{lang === 'fa' ? optimizer.audioTiers.noteFa : optimizer.audioTiers.noteEn}</p>
            <div class="optimizer-suggestions">
              <span class="report-label">{ocopy.suggestions}</span>
              {#if optimizer.suggestions.length === 0}
                <p class="save-note">{ocopy.noSuggestions}</p>
              {:else}
                {#each optimizer.suggestions as suggestion (suggestion.id)}
                  <div class="optimizer-suggestion" data-testid="optimizer-suggestion-{suggestion.id}">
                    <strong>{lang === 'fa' ? suggestion.titleFa : suggestion.titleEn}</strong>
                    <p>{lang === 'fa' ? suggestion.detailFa : suggestion.detailEn}</p>
                    {#if suggestion.fix === 'enableLowTier' && onApply}
                      <button
                        type="button"
                        class="btn-secondary optimizer-fix"
                        data-testid="optimizer-fix-enable-low-tier"
                        disabled={lowTierFixed}
                        onclick={() => void applyLowTierFix()}
                      >
                        {lowTierFixed ? ocopy.fixed : ocopy.fixLowTier}
                      </button>
                    {/if}
                  </div>
                {/each}
              {/if}
            </div>
          </div>
        {/if}
        {#if result.desktopInfo?.coreFilesMatch || result.androidInfo?.coreFilesMatch}
          <p class="core-match" data-testid="export-core-match">{ui.coreMatch} · {result.desktopInfo?.coreHash ?? result.androidInfo?.coreHash}</p>
        {/if}
        {#if result.androidInfo}
          <p class="core-match" data-testid="export-android-info">{acopy.touchControlsLabel}: {result.androidInfo.touchControls} · {acopy.orientationLabel}: {result.androidInfo.orientation} · {acopy.safeAreaLabel}: {result.androidInfo.safeAreaInset}</p>
        {/if}
        <p class="done-line" data-testid="export-done">{ui.done}</p>
        {#if runBlocked}
          <p class="error-line">{ui.runBlocked}</p>
        {/if}
      </div>
    {/if}

    <section class="project-zip" data-testid="project-zip">
      <span class="report-label">{ui.projectZipTitle}</span>
      <div class="dialog-actions">
        <button
          type="button"
          class="btn-secondary"
          data-testid="project-zip-export"
          disabled={zipBusy}
          onclick={() => void exportProjectZipNow()}
        >
          <Icon name="export" size={16} />
          <span>{ui.projectZipExport}</span>
        </button>
        <button
          type="button"
          class="btn-secondary"
          data-testid="project-zip-import-btn"
          disabled={zipBusy}
          onclick={() => zipInput?.click()}
        >
          <Icon name="assets" size={16} />
          <span>{ui.projectZipImport}</span>
        </button>
        <button
          type="button"
          class="btn-secondary"
          data-testid="export-mod"
          disabled={zipBusy}
          onclick={() => void exportModNow()}
        >
          <Icon name="export" size={16} />
          <span>{mcopy.button}</span>
        </button>
        <input
          bind:this={zipInput}
          type="file"
          accept=".zip,application/zip"
          class="visually-hidden"
          data-testid="project-zip-input"
          onchange={(event) => {
            const file = event.currentTarget.files?.[0];
            void importProjectZipChosen(file);
            event.currentTarget.value = '';
          }}
        />
      </div>
      {#if zipNote}
        <p class="status-line" data-testid="project-zip-note">{zipNote}</p>
      {/if}
      {#if zipError}
        <p class="error-line" role="alert" data-testid="project-zip-error">{zipError}</p>
      {/if}
    </section>

    <footer class="dialog-actions">
      {#if result}
        <button type="button" class="btn-primary" data-testid="export-run-now" onclick={runNow}>
          <Icon name="play" size={16} />
          <span>{ui.runNow}</span>
        </button>
        <button type="button" class="btn-secondary" data-testid="export-download" onclick={() => result && downloadExportZip(result)}>
          <Icon name="export" size={16} />
          <span>{result.target === 'desktop' ? ui.downloadDesktop : result.target === 'android' ? acopy.downloadAndroid : ui.downloadZip}</span>
        </button>
        {#if result.target === 'web'}
          <button type="button" class="btn-secondary" data-testid="export-download-single" onclick={() => result && downloadSingleHtml(result)}>
            <Icon name="export" size={16} />
            <span>{scopy.download}</span>
          </button>
        {/if}
        <button type="button" class="btn-ghost" data-testid="export-close-done" onclick={close}>
          {ui.close}
        </button>
      {:else}
        <button
          type="button"
          class="btn-primary"
          data-testid="export-start"
          onclick={() => void startExport()}
          disabled={busy || !outputName.trim()}
        >
          <Icon name="export" size={16} />
          <span>{busy ? ui.exporting : target === 'desktop' ? ui.startDesktop : target === 'android' ? acopy.startAndroid : ui.start}</span>
        </button>
        <button type="button" class="btn-ghost" onclick={close} disabled={busy}>
          {ui.close}
        </button>
      {/if}
    </footer>
  </div>
</div>

<style>
  .export-backdrop {
    position: fixed;
    inset: 0;
    z-index: 40;
    display: grid;
    place-items: center;
    padding: 20px;
    background: rgb(6 8 12 / 0.68);
    backdrop-filter: blur(3px);
  }
  .export-dialog {
    width: min(600px, calc(100vw - 32px));
    max-height: calc(100vh - 32px);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 22px 24px;
    border-radius: 18px;
    border: 1px solid var(--border);
    background: var(--surface, #1d2029);
    color: var(--text, #eef1f8);
    box-shadow: var(--shadow-panel, 0 24px 60px rgb(0 0 0 / 0.5));
    animation: dialog-in 180ms ease-out both;
  }
  @keyframes dialog-in {
    from {
      opacity: 0;
      transform: translateY(8px) scale(0.985);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }
  .dialog-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
  }
  .dialog-head h2 {
    margin: 0 0 4px;
    font-size: 20px;
    line-height: 1.35;
  }
  .dialog-head p {
    margin: 0;
    color: var(--muted, #9aa4bb);
    font-size: 13px;
    line-height: 1.8;
  }
  .dialog-close {
    display: inline-grid;
    place-items: center;
    width: 34px;
    height: 34px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--muted);
    cursor: pointer;
    flex-shrink: 0;
  }
  .dialog-close:hover:not(:disabled) {
    background: var(--surface-2, #262a35);
    color: var(--text);
  }
  .target-row {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 8px;
  }
  .target {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    min-height: 42px;
    padding: 8px 10px;
    border-radius: 11px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--muted);
    font: inherit;
    font-size: 13px;
    cursor: pointer;
  }
  .target.active {
    border-color: rgb(77 163 255 / 0.65);
    background: rgb(77 163 255 / 0.14);
    color: var(--text);
    font-weight: 600;
  }
  .target:disabled {
    opacity: 0.62;
    cursor: default;
  }
  .optimizer-card {
    display: grid;
    gap: 8px;
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: rgb(255 255 255 / 0.02);
    font-size: 12px;
  }
  .optimizer-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 4px 12px;
    color: var(--muted);
  }
  .optimizer-suggestions { display: grid; gap: 6px; }
  .optimizer-suggestion {
    padding: 7px 9px;
    border: 1px solid var(--border);
    border-radius: 9px;
    display: grid;
    gap: 4px;
  }
  .optimizer-suggestion p { margin: 0; color: var(--muted); line-height: 1.65; }
  .optimizer-fix { justify-self: start; padding: 5px 10px; font-size: 11px; }
  .single-pill {
    margin-top: 4px;
    justify-content: flex-start;
  }
  .single-pill em {
    font-style: normal;
    font-size: 11px;
    color: var(--muted);
  }
  .android-summary {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .android-summary .pill {
    padding: 3px 8px;
    border-radius: 999px;
    border: 1px solid var(--border);
    font-size: 11px;
    color: var(--muted);
  }
  .options-row {
    display: grid;
    grid-template-columns: 1.4fr 1fr;
    gap: 12px;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 12px;
    color: var(--muted);
  }
  .field input {
    height: 38px;
    padding: 0 12px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: var(--bg, #0c0e14);
    color: var(--text);
    font: inherit;
    font-size: 13px;
  }
  .field input:focus {
    outline: 2px solid rgb(77 163 255 / 0.45);
    outline-offset: 1px;
  }
  .icon-picker {
    display: flex;
    gap: 6px;
  }
  .icon-option {
    display: inline-grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: var(--bg, #0c0e14);
    color: var(--muted);
    cursor: pointer;
  }
  .icon-option.selected {
    border-color: rgb(77 163 255 / 0.7);
    color: var(--accent, #4da3ff);
    background: rgb(77 163 255 / 0.12);
  }
  .steps {
    list-style: none;
    margin: 0;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 9px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: rgb(255 255 255 / 0.025);
  }
  .step {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 13px;
    color: var(--muted);
  }
  .step-mark {
    display: inline-grid;
    place-items: center;
    width: 22px;
    height: 22px;
    border-radius: 50%;
    border: 1px solid var(--border);
    font-size: 11px;
    font-weight: 700;
    flex-shrink: 0;
  }
  .step.active {
    color: var(--text);
  }
  .step.active .step-mark {
    border-color: var(--accent);
    color: var(--accent);
    box-shadow: 0 0 0 3px rgb(77 163 255 / 0.16);
  }
  .step.done {
    color: var(--text);
  }
  .step.done .step-mark {
    border-color: transparent;
    background: rgb(125 242 199 / 0.18);
    color: var(--ok, #7df2c7);
  }
  .status-line {
    margin: 0;
    color: var(--muted);
    font-size: 12px;
  }
  .error-line {
    margin: 0;
    color: var(--danger, #ff6b6b);
    font-size: 12px;
    line-height: 1.7;
  }
  .report {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 14px;
    border-radius: 12px;
    border: 1px solid rgb(125 242 199 / 0.28);
    background: rgb(125 242 199 / 0.05);
  }
  .totals {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 8px;
  }
  .total-pill {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 8px 10px;
    border-radius: 10px;
    background: rgb(255 255 255 / 0.05);
    font-size: 11px;
    color: var(--muted);
  }
  .total-pill strong {
    color: var(--text);
    font-size: 14px;
    font-variant-numeric: tabular-nums;
  }
  .categories {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .category-row {
    display: grid;
    grid-template-columns: 118px 1fr 66px;
    align-items: center;
    gap: 8px;
    font-size: 11px;
    color: var(--muted);
  }
  .category-row strong {
    color: var(--text);
    text-align: end;
    font-variant-numeric: tabular-nums;
    font-weight: 500;
  }
  .category-bar {
    height: 5px;
    border-radius: 999px;
    background: rgb(255 255 255 / 0.08);
    overflow: hidden;
  }
  .category-bar i {
    display: block;
    height: 100%;
    border-radius: inherit;
    background: linear-gradient(90deg, var(--accent), var(--ok));
  }
  .stripped p {
    margin: 4px 0 0;
    font-size: 12px;
    color: var(--muted);
    line-height: 1.7;
    word-break: break-word;
  }
  .report-label {
    font-size: 11px;
    font-weight: 600;
    color: var(--text);
  }
  .warnings summary {
    cursor: pointer;
    font-size: 12px;
    color: var(--muted);
  }
  .warnings ul {
    margin: 6px 0 0;
    padding-inline-start: 18px;
    font-size: 11px;
    color: var(--muted);
    line-height: 1.7;
  }
  .done-line {
    margin: 0;
    color: var(--ok, #7df2c7);
    font-size: 13px;
    font-weight: 700;
  }
  .project-zip {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px 14px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: rgb(255 255 255 / 0.025);
  }
  .visually-hidden {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
    white-space: nowrap;
    border: 0;
  }
  .dialog-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    justify-content: flex-end;
  }
  .btn-primary,
  .btn-secondary,
  .btn-ghost {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    min-height: 38px;
    padding: 0 16px;
    border-radius: 999px;
    font: inherit;
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
  }
  .btn-primary {
    border: 0;
    background: linear-gradient(180deg, #62b1ff, #3f93f2);
    color: #081221;
    box-shadow: 0 8px 18px rgb(77 163 255 / 0.28);
  }
  .btn-primary:disabled {
    opacity: 0.55;
    cursor: default;
    box-shadow: none;
  }
  .btn-secondary {
    border: 1px solid var(--border);
    background: var(--surface-2, #262a35);
    color: var(--text);
  }
  .btn-ghost {
    border: 1px solid transparent;
    background: transparent;
    color: var(--muted);
  }
  .btn-ghost:hover:not(:disabled) {
    color: var(--text);
  }
  @media (max-width: 560px) {
    .options-row,
    .totals {
      grid-template-columns: 1fr;
    }
    .target-row {
      grid-template-columns: 1fr;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .export-dialog {
      animation: none;
    }
  }

  .desktop-settings {
    display: grid;
    gap: 8px;
    padding: 10px 12px;
    border: 1px solid var(--line, #2c3a42);
    border-radius: 12px;
    background: color-mix(in srgb, var(--panel, #16232a) 82%, transparent);
  }
  .desktop-fields {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: 10px;
  }
  .desktop-fields input[type='number'] {
    width: 92px;
  }
  .checkbox-field {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 0.86rem;
    padding-bottom: 6px;
  }
  .unsigned-warning {
    border: 1px solid #b98a2e;
    background: color-mix(in srgb, #b98a2e 14%, transparent);
    border-radius: 10px;
    padding: 8px 10px;
    font-size: 0.84rem;
    line-height: 1.55;
  }
  .unsigned-warning p {
    margin: 3px 0 0;
  }
  .unsigned-warning .save-note {
    opacity: 0.82;
  }
  .core-match {
    font-size: 0.82rem;
    color: #7fd4b0;
    margin: 6px 0 0;
    word-break: break-all;
  }
</style>
