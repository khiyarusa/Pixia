<script lang="ts">
  import type { Lang } from './i18n';
  import type { ProjectDto } from './bridge';
  import Icon from './Icon.svelte';

  interface Props {
    lang: Lang;
    project: ProjectDto;
    playing: boolean;
    exporting: boolean;
    onClose: () => void;
  }
  let { lang, project, playing, exporting, onClose }: Props = $props();

  const COPY_LOCAL = {
    fa: {
      title: 'ساخت اولین بازی در ۱۰ دقیقه',
      steps: [
        'خوش اومدی! قراره یک بازی کوچیک بسازیم: قهرمان، زمین، سکه، اجرا و خروجی.',
        'یک اسپرایت از «دارایی» بذار روی صحنه تا قهرمانت بیاد.',
        'با ابزار قلم زمین زیر پای قهرمان رو بکش.',
        'دکمهٔ «اجرا» رو بزن و ببین بازی‌ات زنده شد.',
        'از «خروجی» یک بازی مستقل HTML5 بگیر.',
      ],
      counts: 'موجودیت‌ها: {e} · کاشی‌ها: {t}',
      next: 'قدم بعد',
      skip: 'رد کردن',
      done: 'بازی‌ات آماده‌ست!',
      doneBody: 'خروجی HTML5 گرفتی؛ همین بازی رو می‌تونی به دوستات بدی یا روی وب بذاری.',
      share: 'کارت اشتراک آماده شد',
      close: 'بستن',
      hint: 'این راهنما فقط روی همین مرورگر ذخیره می‌شه؛ هر وقت خواستی از اول شروع کن.',
    },
    en: {
      title: 'Build your first game in 10 minutes',
      steps: [
        'Welcome! Let’s make a tiny game: a hero, ground, a coin, Play and Export.',
        'Place a sprite from Assets onto the scene so your hero appears.',
        'Paint ground under the hero with the brush tool.',
        'Press Play and watch your game come alive.',
        'Export a standalone HTML5 game.',
      ],
      counts: 'Entities: {e} · Tiles: {t}',
      next: 'Next step',
      skip: 'Skip tutorial',
      done: 'Your game is ready!',
      doneBody: 'You exported HTML5 — share it or host it on the web.',
      share: 'Share card ready',
      close: 'Close',
      hint: 'Progress stays on this browser only; you can restart any time.',
    },
  } as const;
  const copy = $derived(COPY_LOCAL[lang]);
  const entities = $derived(project.scenes.reduce((sum, scene) => sum + scene.entities.length, 0));
  const tiles = $derived(
    project.scenes.reduce(
      (sum, scene) =>
        sum + scene.layers.reduce((layerSum, layer) => layerSum + layer.chunks.reduce((c, chunk) => c + chunk.cells.length, 0), 0),
      0,
    ),
  );
  const storeKey = $derived(`pixia.tutorial.${project.name}`);
  const completed = $derived([entities > 0, entities > 0 && tiles > 0, playing, exporting]);
  let step = $state(0);
  let mounted = $state(false);
  let shared = $state(false);

  $effect(() => {
    if (!mounted) {
      mounted = true;
      try {
        const saved = Number(window.localStorage.getItem(storeKey) ?? '0');
        if (Number.isFinite(saved)) step = Math.max(0, Math.min(5, Math.floor(saved)));
      } catch { /* storage optional */ }
    }
  });
  $effect(() => {
    if (step >= 1 && step <= 4 && completed[step - 1]) {
      step = Math.min(5, step + 1);
    }
    if (mounted) {
      try { window.localStorage.setItem(storeKey, String(step)); } catch { /* optional */ }
    }
  });
  function setStep(next: number): void {
    step = Math.max(0, Math.min(5, next));
    try { window.localStorage.setItem(storeKey, String(step)); } catch { /* optional */ }
  }
  function finish(): void {
    setStep(5);
    try { window.localStorage.setItem(`${storeKey}.done`, '1'); } catch { /* optional */ }
  }
</script>

<div class="tutorial-overlay" data-testid="tutorial-overlay" dir={lang === 'fa' ? 'rtl' : 'ltr'}>
  <div class="tutorial-card" role="dialog" aria-modal="false" aria-label={copy.title}>
    <header class="tut-head">
      <div class="tut-logo"><Icon name="sparkle" size={18} /></div>
      <div>
        <strong>{copy.title}</strong>
        <p>{copy.counts.replace('{e}', String(entities)).replace('{t}', String(tiles))}</p>
      </div>
      <button type="button" class="tut-close" data-testid="tutorial-close" aria-label={copy.close} onclick={onClose}>
        <Icon name="close" size={15} />
      </button>
    </header>
    {#if step < 5}
      <div class="tut-steps" role="list">
        {#each copy.steps as text, index (text)}
          <div class="tut-step {index < step ? 'done' : ''} {index === step ? 'active' : ''}" data-testid="tutorial-step-{index}" role="listitem">
            <span class="tut-num">{index + 1}</span>
            <span>{text}</span>
          </div>
        {/each}
      </div>
      <p class="tut-hint">{copy.hint}</p>
      <div class="tut-actions">
        <button type="button" class="tut-btn primary" data-testid="tutorial-next" onclick={() => setStep(step + 1)}>
          {copy.next}
        </button>
        <button type="button" class="tut-btn" data-testid="tutorial-skip" onclick={onClose}>{copy.skip}</button>
      </div>
    {:else}
      <div class="tut-done" data-testid="tutorial-done">
        <h3>{copy.done}</h3>
        <p>{copy.doneBody}</p>
        <div class="tut-share-card" data-testid="tutorial-share-card">
          <Icon name="logo" size={30} />
          <div><strong>{project.name}</strong><span>{copy.share}</span></div>
        </div>
        <div class="tut-actions">
          <button type="button" class="tut-btn primary" data-testid="tutorial-finish" onclick={() => { shared = true; finish(); onClose(); }}>
            {copy.close}
          </button>
        </div>
      </div>
    {/if}
  </div>
</div>

<style>
  .tutorial-overlay {
    position: absolute;
    inset-inline-end: 16px;
    top: 64px;
    z-index: 35;
    width: min(340px, calc(100vw - 320px));
    pointer-events: none;
    animation: tut-in 180ms ease-out both;
  }
  @keyframes tut-in { from { opacity: 0; transform: translateY(-6px); } to { opacity: 1; transform: none; } }
  @media (prefers-reduced-motion: reduce) { .tutorial-overlay { animation: none; } }
  .tutorial-card {
    pointer-events: auto;
    display: grid;
    gap: 10px;
    padding: 12px 14px;
    border-radius: 14px;
    border: 1px solid rgb(143 227 255 / 0.35);
    background: rgb(16 20 31 / 0.96);
    color: #eef3fb;
    box-shadow: 0 18px 44px rgb(0 0 0 / 0.45);
    font-size: 12px;
  }
  .tut-head { display: flex; align-items: center; gap: 9px; }
  .tut-logo {
    width: 32px; height: 32px; border-radius: 10px; display: grid; place-items: center;
    background: rgb(143 227 255 / 0.16); color: #8fe3ff; flex-shrink: 0;
  }
  .tut-head strong { display: block; font-size: 13px; }
  .tut-head p { margin: 2px 0 0; color: #9aa8bc; font-size: 11px; }
  .tut-close {
    margin-inline-start: auto; width: 26px; height: 26px; border-radius: 8px;
    border: 1px solid rgb(255 255 255 / 0.16); background: transparent; color: #b9c6d8; cursor: pointer;
    display: grid; place-items: center;
  }
  .tut-steps { display: grid; gap: 6px; }
  .tut-step { display: flex; gap: 8px; align-items: flex-start; padding: 5px 7px; border-radius: 9px; color: #b7c3d6; line-height: 1.6; }
  .tut-step.active { background: rgb(143 227 255 / 0.12); color: #f2f8ff; }
  .tut-step.done { color: #77d99a; }
  .tut-num {
    width: 20px; height: 20px; flex-shrink: 0; border-radius: 50%; display: grid; place-items: center;
    background: rgb(255 255 255 / 0.08); font-size: 10px; font-weight: 700;
  }
  .tut-step.done .tut-num { background: rgb(80 200 130 / 0.24); }
  .tut-hint { margin: 0; color: #8795aa; font-size: 11px; line-height: 1.65; }
  .tut-actions { display: flex; flex-wrap: wrap; gap: 6px; }
  .tut-btn {
    border: 1px solid rgb(255 255 255 / 0.18); border-radius: 8px; background: transparent;
    color: #dfe8f5; padding: 6px 10px; font: inherit; cursor: pointer;
  }
  .tut-btn.primary { border-color: #8fe3ff; background: rgb(143 227 255 / 0.16); color: #eaf8ff; font-weight: 700; }
  .tut-done { display: grid; gap: 8px; }
  .tut-done h3 { margin: 0; font-size: 14px; color: #9ff0bd; }
  .tut-done p { margin: 0; color: #b7c3d6; line-height: 1.65; }
  .tut-share-card {
    display: flex; align-items: center; gap: 10px; padding: 10px; border-radius: 10px;
    border: 1px solid rgb(255 255 255 / 0.14); background: linear-gradient(135deg, rgb(30 48 72 / 0.8), rgb(16 24 40 / 0.9));
  }
  .tut-share-card strong { display: block; font-size: 12px; }
  .tut-share-card span { color: #9fb2cc; font-size: 11px; }
</style>
