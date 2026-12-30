<script lang="ts">
  import Icon from './Icon.svelte';
  import manifest from '../../templates/manifest.json';
  import type { Lang } from './i18n';

  interface Props {
    lang: Lang;
    onOpen: (id: string, remix: boolean) => void;
  }

  interface GalleryTemplate {
    id: string;
    nameFa: string;
    nameEn: string;
    taglineFa: string;
    taglineEn: string;
    genreFa: string;
    genreEn: string;
    difficulty: 'easy' | 'medium' | 'hard';
    difficultyFa: string;
    difficultyEn: string;
    minutes: number;
    accent: string;
    poster: string;
    video: string;
    tutorialFa: string[];
    tutorialEn: string[];
    creditsFa: string[];
    creditsEn: string[];
  }

  let { lang, onOpen }: Props = $props();
  const COPY = {
    fa: {
      title: 'گالری قالب‌ها',
      subtitle: 'پنج بازی کامل و قابل‌بازی؛ پیش‌نمایش‌ها از خود بازی گرفتن. یکی رو باز کن یا ریمیکسش کن.',
      open: 'بازی با این قالب',
      remix: 'ریمیکس کن',
      minutes: '{n} دقیقه',
      tutorials: 'راهنمای سریع',
      credits: 'سازنده',
    },
    en: {
      title: 'Template gallery',
      subtitle: 'Five complete playable games; the previews are captured from the real games. Open one or remix it.',
      open: 'Play this template',
      remix: 'Remix',
      minutes: '{n} min',
      tutorials: 'Quick tips',
      credits: 'Credits',
    },
  } as const;
  const t = $derived(COPY[lang]);
  const templates: GalleryTemplate[] = manifest.templates as GalleryTemplate[];
  const galleryAssets = import.meta.glob('../assets/gallery/*', {
    eager: true,
    query: '?url',
    import: 'default',
  }) as Record<string, string>;

  function galleryUrl(name: string): string {
    for (const [key, url] of Object.entries(galleryAssets)) {
      if (key.endsWith(`/${name}`)) return url;
    }
    return '';
  }

  function faDigits(value: number): string {
    if (lang !== 'fa') return String(value);
    return String(value).replace(/[0-9]/g, (digit) => '۰۱۲۳۴۵۶۷۸۹'[Number(digit)] ?? digit);
  }
</script>

    <section class="gallery-section" data-testid="template-gallery">
      <div class="gallery-head">
        <h2>{t.title}</h2>
        <p>{t.subtitle}</p>
      </div>
      <div class="gallery-grid">
        {#each templates as tpl (tpl.id)}
          <article
            class="gallery-card"
            data-testid="gallery-card-{tpl.id}"
            style="--card-accent: {tpl.accent}"
          >
            <div class="gallery-preview">
              <video
                autoplay
                loop
                muted
                playsinline
                preload="metadata"
                poster={galleryUrl(tpl.poster)}
                data-testid="gallery-video-{tpl.id}"
              >
                <source src={galleryUrl(tpl.video)} type="video/webm" />
              </video>
              <span class="gallery-live">LIVE</span>
            </div>
            <div class="gallery-body">
              <div class="gallery-chips">
                <span class="g-chip">{lang === 'fa' ? tpl.genreFa : tpl.genreEn}</span>
                <span class="g-chip diff-{tpl.difficulty}">
                  {lang === 'fa' ? tpl.difficultyFa : tpl.difficultyEn}
                </span>
                <span class="g-chip time">
                  <Icon name="clock" size={12} />
                  {t.minutes.replace('{n}', faDigits(tpl.minutes))}
                </span>
              </div>
              <h3>{lang === 'fa' ? tpl.nameFa : tpl.nameEn}</h3>
              <p class="gallery-tag">{lang === 'fa' ? tpl.taglineFa : tpl.taglineEn}</p>
              <div class="gallery-tips">
                <span>{t.tutorials}</span>
                <ul>
                  {#each (lang === 'fa' ? tpl.tutorialFa : tpl.tutorialEn) as tip (tip)}
                    <li>{tip}</li>
                  {/each}
                </ul>
              </div>
              <p class="gallery-credits">
                <span>{t.credits}:</span>
                {(lang === 'fa' ? tpl.creditsFa : tpl.creditsEn).join(' · ')}
              </p>
              <div class="gallery-actions">
                <button
                  type="button"
                  class="g-btn primary"
                  data-testid="gallery-open-{tpl.id}"
                  onclick={() => onOpen(tpl.id, false)}
                >
                  {t.open}
                </button>
                <button
                  type="button"
                  class="g-btn"
                  data-testid="gallery-remix-{tpl.id}"
                  onclick={() => onOpen(tpl.id, true)}
                >
                  {t.remix}
                </button>
              </div>
            </div>
          </article>
        {/each}
      </div>
    </section>


<style>  .gallery-section {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .gallery-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 16px;
    flex-wrap: wrap;
  }

  .gallery-head h2 {
    margin: 0;
    font-size: 17px;
  }

  .gallery-head p {
    margin: 0;
    color: var(--muted);
    font-size: 12px;
  }

  .gallery-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(196px, 1fr));
    gap: 12px;
  }

  .gallery-card {
    display: flex;
    flex-direction: column;
    border-radius: 14px;
    border: 1px solid var(--border);
    background: var(--surface);
    overflow: hidden;
    box-shadow: var(--shadow-panel);
    transition:
      transform var(--dur-hover) ease-out,
      border-color var(--dur-hover) ease-out;
  }

  .gallery-card:hover {
    transform: translateY(-2px);
    border-color: color-mix(in srgb, var(--card-accent) 55%, var(--border));
  }

  .gallery-preview {
    position: relative;
    aspect-ratio: 16 / 10;
    background: #0c0e14;
    overflow: hidden;
  }

  .gallery-preview video {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .gallery-live {
    position: absolute;
    top: 7px;
    inset-inline-start: 7px;
    padding: 2px 6px;
    border-radius: 999px;
    background: rgb(10 12 18 / 0.72);
    border: 1px solid color-mix(in srgb, var(--card-accent) 60%, transparent);
    color: #fff;
    font-size: 8.5px;
    font-weight: 700;
    letter-spacing: 0.06em;
  }

  .gallery-body {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 9px 10px 10px;
    flex: 1;
  }

  .gallery-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }

  .g-chip {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    padding: 2px 6px;
    border-radius: 999px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    color: var(--muted);
    font-size: 9.5px;
    white-space: nowrap;
  }

  .g-chip.diff-easy {
    color: #8fe6ab;
  }

  .g-chip.diff-medium {
    color: #ffd166;
  }

  .g-chip.diff-hard {
    color: #ff9aa8;
  }

  .gallery-body h3 {
    margin: 0;
    font-size: 13.5px;
  }

  .gallery-tag {
    margin: 0;
    color: var(--muted);
    font-size: 10.5px;
    line-height: 1.55;
  }

  .gallery-tips {
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: 10px;
    color: var(--muted);
  }

  .gallery-tips > span {
    color: var(--text);
    font-weight: 600;
    font-size: 10px;
  }

  .gallery-tips ul {
    margin: 0;
    padding-inline-start: 14px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    line-height: 1.45;
  }

  .gallery-credits {
    margin: 0;
    color: var(--muted);
    font-size: 9px;
    line-height: 1.45;
    opacity: 0.85;
  }

  .gallery-credits span {
    color: var(--text);
    font-weight: 600;
  }

  .gallery-actions {
    display: flex;
    gap: 6px;
    margin-top: auto;
    padding-top: 4px;
  }

  .g-btn {
    flex: 1;
    min-height: 28px;
    padding: 4px 8px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--surface-2);
    color: var(--text);
    font: inherit;
    font-size: 10.5px;
    cursor: pointer;
  }

  .g-btn.primary {
    border-color: color-mix(in srgb, var(--card-accent) 55%, transparent);
    background: color-mix(in srgb, var(--card-accent) 18%, var(--surface-2));
  }

  .g-btn:hover {
    border-color: var(--muted);
  }

</style>
