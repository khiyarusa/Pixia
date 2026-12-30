<script lang="ts">
  import { onMount, type Component } from 'svelte';
  import Icon from './Icon.svelte';
  import {
    CHOICES,
    COPY,
    type ChoiceId,
    type Lang,
  } from './i18n';
  import type { ProjectDto } from './bridge';
  import {
    deleteRecentProject,
    discardAutosave,
    duplicateRecentProject,
    getRecoveryOffer,
    listRecentProjects,
    openRecentProject,
    readAutosaveProject,
    renameRecentProject,
    type RecentProject,
    type RecoveryOffer,
  } from './storage';
  import bgUrl from '../../assets-cc0/kenney-match3/sprites/backgrounds/background.png';
  import grassUrl from '../../assets-cc0/kenney-match3/sprites/tiles/tile-grass.png';
  import gemUrl from '../../assets-cc0/kenney-match3/sprites/tiles/tile-gem.png';
  import heroUrl from '../../assets-cc0/kenney-match3/sprites/tiles/tile-kenney.png';
  import sparkleUrl from '../../assets-cc0/kenney-match3/sprites/particles/sparkle.png';

  interface Props {
    lang: Lang;
    onToggleLang: () => void;
    onOpen?: (choice: ChoiceId) => void;
    onOpenProject?: (project: ProjectDto, id: string) => void;
    onOpenTemplate?: (id: string, remix: boolean) => void;
  }

  let { lang, onToggleLang, onOpen, onOpenProject, onOpenTemplate }: Props = $props();
  let toast = $state('');
  let toastTimer: ReturnType<typeof setTimeout> | undefined;
  let recent = $state<RecentProject[]>([]);
  let recovery = $state<RecoveryOffer | null>(null);
  let repairError = $state('');
  let renameId = $state<string | null>(null);
  let renameValue = $state('');
  let deleteId = $state<string | null>(null);
  let homeBusy = $state(false);
  let GalleryComp = $state<Component<{ lang: Lang; onOpen: (id: string, remix: boolean) => void }> | null>(null);

  const t = $derived(COPY[lang]);

  function toggleLang() {
    onToggleLang();
  }

  function showToast(message: string) {
    toast = message;
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      toast = '';
    }, 3600);
  }

  async function refreshRecent(): Promise<void> {
    recent = listRecentProjects();
    recovery = await getRecoveryOffer();
  }

  function choose(id: ChoiceId) {
    if (id === 'continue') {
      const latest = recent[0];
      if (latest) {
        void openRecent(latest.id);
        return;
      }
    } else if (onOpen) {
      onOpen(id);
      return;
    }
    showToast(t.toast[id]);
  }

  async function openRecent(id: string): Promise<void> {
    if (homeBusy) return;
    homeBusy = true;
    repairError = '';
    try {
      const parsed = await openRecentProject(id);
      onOpenProject?.(parsed.project, id);
    } catch (error) {
      repairError = error instanceof Error ? error.message : String(error);
    } finally {
      homeBusy = false;
    }
  }

  async function restoreRecovery(): Promise<void> {
    const parsed = await readAutosaveProject();
    if (!parsed) {
      recovery = null;
      return;
    }
    discardAutosave();
    recovery = null;
    onOpenProject?.(parsed.project, `p-${Date.now().toString(36)}`);
  }

  function discardRecovery(): void {
    discardAutosave();
    recovery = null;
  }

  function commitRename(id: string): void {
    renameRecentProject(id, renameValue);
    renameId = null;
    renameValue = '';
    void refreshRecent();
  }

  function confirmDelete(id: string): void {
    deleteRecentProject(id);
    deleteId = null;
    void refreshRecent();
  }

  function duplicateProject(id: string): void {
    duplicateRecentProject(id);
    void refreshRecent();
  }

  onMount(() => {
    void refreshRecent();
    void import('./TemplateGallery.svelte').then((module) => {
      GalleryComp = module.default as unknown as Component<{
        lang: Lang;
        onOpen: (id: string, remix: boolean) => void;
      }>;
    });
    return () => {
      if (toastTimer) clearTimeout(toastTimer);
    };
  });
</script>

<div class="home">
  <header class="topbar">
    <div class="brand">
      <span class="brand-mark"><Icon name="logo" size={26} /></span>
      <span class="brand-name">Pixia</span>
      <span class="brand-tag">{t.brandTagline}</span>
    </div>
    <button
      class="lang-toggle"
      type="button"
      onclick={toggleLang}
      aria-label={t.languageLabel}
      title={t.languageLabel}
    >
      <Icon name="globe" size={18} />
      <span>{t.langSwitch}</span>
    </button>
  </header>

  <main class="hero-wrap">
    <section class="hero">
      <p class="eyebrow">
        <Icon name="sparkle" size={16} />
        <span>{t.eyebrow}</span>
      </p>
      <h1>{t.hero}</h1>
      <p class="subtitle">{t.subtitle}</p>
    </section>

    <section class="choices" aria-label={t.hero}>
      {#each CHOICES as choice (choice)}
        <button
          type="button"
          class="choice-card {choice === 'template' ? 'featured' : ''}"
          data-choice={choice}
          onclick={() => choose(choice)}
        >
          <div class="preview" aria-hidden="true">
            {#if choice === 'template'}
              <img class="preview-bg" src={bgUrl} alt="" />
              <div class="ground-row">
                {#each Array(5) as _, i (i)}
                  <img class="ground-tile" src={grassUrl} alt="" />
                {/each}
              </div>
              <img class="preview-gem gem-a" src={gemUrl} alt="" />
              <img class="preview-gem gem-b" src={gemUrl} alt="" />
              <img class="preview-sparkle" src={sparkleUrl} alt="" />
              <img class="preview-hero" src={heroUrl} alt="" />
            {:else if choice === 'continue'}
              <div class="continue-scene">
                <Icon name="clock" size={28} />
                <span class="continue-line"></span>
                <span class="continue-line short"></span>
              </div>
            {:else}
              <div class="empty-grid">
                <span class="empty-plus"><Icon name="plus" size={26} /></span>
              </div>
            {/if}
          </div>

          <div class="card-body">
            <span class="badge">{t.choices[choice].badge}</span>
            <h2>{t.choices[choice].title}</h2>
            <p class="desc">{t.choices[choice].desc}</p>
          </div>

          <div class="card-action">
            <span>{t.choices[choice].action}</span>
            <span class="action-icon mirror"><Icon name="continue" size={18} /></span>
          </div>
        </button>
      {/each}
    </section>

    {#if GalleryComp}
      <GalleryComp
        {lang}
        onOpen={(id, remix) => {
          if (onOpenTemplate) onOpenTemplate(id, remix);
          else onOpen?.('template');
        }}
      />
    {/if}

    {#if recovery}
      <section class="recovery-banner" data-testid="recovery-banner" role="status">
        <div>
          <strong>{t.homeUi.recoveryTitle}</strong>
          <p>
            {t.homeUi.recoveryBody}
            {#if recovery.diff}
              <b data-testid="recovery-diff">{lang === 'fa' ? recovery.diff.summaryFa : recovery.diff.summaryEn}</b>
            {:else}
              {t.homeUi.recoveryNoSaved}
            {/if}
          </p>
        </div>
        <div class="recovery-actions">
          <button
            type="button"
            class="mini-btn primary"
            data-testid="recovery-restore"
            onclick={() => void restoreRecovery()}
          >
            {t.homeUi.recoveryRestore}
          </button>
          <button
            type="button"
            class="mini-btn"
            data-testid="recovery-discard"
            onclick={discardRecovery}
          >
            {t.homeUi.recoveryDiscard}
          </button>
        </div>
      </section>
    {/if}

    {#if repairError}
      <section class="repair-banner" data-testid="repair-screen" role="alert">
        <div>
          <strong>{t.homeUi.repairTitle}</strong>
          <p>{repairError}</p>
          <p>{t.homeUi.repairBody}</p>
        </div>
        <div class="recovery-actions">
          {#if recovery}
            <button
              type="button"
              class="mini-btn primary"
              data-testid="repair-recover"
              onclick={() => void restoreRecovery()}
            >
              {t.homeUi.recoveryRestore}
            </button>
          {/if}
          <button
            type="button"
            class="mini-btn"
            data-testid="repair-fresh"
            onclick={() => {
              repairError = '';
              onOpen?.('empty');
            }}
          >
            {t.homeUi.repairFresh}
          </button>
        </div>
      </section>
    {/if}

    <section class="recent-section" data-testid="recent-section">
      <div class="recent-head">
        <h2>{t.homeUi.recentTitle}</h2>
        <span>{recent.length}</span>
      </div>
      {#if recent.length === 0}
        <p class="recent-empty" data-testid="recent-empty">{t.homeUi.recentEmpty}</p>
      {:else}
        <div class="recent-list" data-testid="recent-list">
          {#each recent as project (project.id)}
            <article class="recent-card" data-testid="recent-{project.id}">
              <button
                type="button"
                class="recent-thumb"
                aria-label="{t.homeUi.open}: {project.name}"
                data-testid="recent-open-{project.id}"
                onclick={() => void openRecent(project.id)}
              >
                {#if project.thumbnail}
                  <img src={project.thumbnail} alt="" />
                {:else}
                  <span class="thumb-fallback"><Icon name="scene" size={22} /></span>
                {/if}
              </button>
              {#if renameId === project.id}
                <form
                  class="recent-rename"
                  onsubmit={(event) => {
                    event.preventDefault();
                    commitRename(project.id);
                  }}
                >
                  <input
                    type="text"
                    aria-label={t.homeUi.renamePrompt}
                    placeholder={t.homeUi.renamePrompt}
                    data-testid="recent-rename-input"
                    bind:value={renameValue}
                  />
                  <div class="recent-actions">
                    <button type="submit" class="mini-btn primary" data-testid="recent-rename-save">
                      {t.homeUi.renameSave}
                    </button>
                    <button
                      type="button"
                      class="mini-btn"
                      onclick={() => {
                        renameId = null;
                      }}
                    >
                      {t.homeUi.renameCancel}
                    </button>
                  </div>
                </form>
              {:else}
                <strong class="recent-name" title={project.name}>{project.name}</strong>
                <div class="recent-actions">
                  <button
                    type="button"
                    class="mini-btn"
                    data-testid="recent-open-btn-{project.id}"
                    onclick={() => void openRecent(project.id)}
                  >
                    {t.homeUi.open}
                  </button>
                  <button
                    type="button"
                    class="mini-btn"
                    data-testid="recent-duplicate-{project.id}"
                    onclick={() => duplicateProject(project.id)}
                  >
                    {t.homeUi.duplicate}
                  </button>
                  <button
                    type="button"
                    class="mini-btn"
                    data-testid="recent-rename-{project.id}"
                    onclick={() => {
                      renameId = project.id;
                      renameValue = project.name;
                    }}
                  >
                    {t.homeUi.rename}
                  </button>
                  <button
                    type="button"
                    class="mini-btn danger"
                    data-testid="recent-delete-{project.id}"
                    onclick={() => {
                      deleteId = project.id;
                    }}
                  >
                    {t.homeUi.delete}
                  </button>
                </div>
                {#if deleteId === project.id}
                  <div class="recent-confirm" role="alertdialog" data-testid="recent-delete-confirm">
                    <span>{t.homeUi.deleteConfirm}</span>
                    <div class="recent-actions">
                      <button
                        type="button"
                        class="mini-btn danger"
                        data-testid="recent-delete-yes"
                        onclick={() => confirmDelete(project.id)}
                      >
                        {t.homeUi.deleteYes}
                      </button>
                      <button
                        type="button"
                        class="mini-btn"
                        data-testid="recent-delete-no"
                        onclick={() => {
                          deleteId = null;
                        }}
                      >
                        {t.homeUi.deleteNo}
                      </button>
                    </div>
                  </div>
                {/if}
              {/if}
            </article>
          {/each}
        </div>
      {/if}
    </section>
  </main>

  <div class="toast {toast !== '' ? 'show' : ''}" role="status" aria-live="polite">
    {toast}
  </div>

  <div class="creator"><span dir="rtl">{t.creator}</span></div>
</div>

<style>
  .home {
    position: relative;
    min-height: 100vh;
    display: flex;
    flex-direction: column;
    overflow-x: hidden;
    overflow-y: auto;
    background:
      radial-gradient(900px 480px at 85% -10%, rgb(183 140 255 / 0.14), transparent 60%),
      radial-gradient(760px 420px at 8% 100%, rgb(255 176 32 / 0.09), transparent 62%),
      var(--bg);
  }

  .topbar {
    height: 56px;
    flex: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding-inline: 24px;
    border-bottom: 1px solid var(--border);
    background: rgb(29 32 41 / 0.72);
    backdrop-filter: blur(10px);
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .brand-mark {
    color: var(--accent);
    display: grid;
    place-items: center;
  }

  .brand-name {
    font-family: 'Inter', 'Vazirmatn', sans-serif;
    font-weight: 800;
    font-size: 20px;
    letter-spacing: -0.01em;
  }

  .brand-tag {
    font-size: 13px;
    color: var(--muted);
    padding-inline-start: 10px;
    border-inline-start: 1px solid var(--border);
  }

  .lang-toggle {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-height: 36px;
    padding-inline: 14px;
    border-radius: var(--pill);
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font: inherit;
    font-size: 13px;
    cursor: pointer;
    transition:
      background var(--dur-hover) ease-out,
      border-color var(--dur-hover) ease-out,
      transform var(--dur-hover) ease-out;
  }

  .lang-toggle:hover {
    background: var(--surface-2);
    border-color: var(--muted);
    transform: translateY(-1px);
  }

  .hero-wrap {
    flex: 1;
    width: min(1120px, 100%);
    margin-inline: auto;
    padding: 34px 24px 56px;
    display: flex;
    flex-direction: column;
    gap: 30px;
    justify-content: center;
  }

  .hero {
    text-align: center;
    animation: screen-in var(--dur-screen) ease-out both;
  }

  .eyebrow {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    margin: 0 0 10px;
    padding: 5px 12px;
    border-radius: var(--pill);
    border: 1px solid rgb(183 140 255 / 0.35);
    background: rgb(183 140 255 / 0.12);
    color: var(--ai);
    font-size: 13px;
    font-weight: 600;
  }

  h1 {
    margin: 0;
    font-size: 28px;
    line-height: 1.35;
    font-weight: 800;
    letter-spacing: 0;
  }

  .subtitle {
    margin: 10px auto 0;
    max-width: 560px;
    color: var(--muted);
    font-size: 14px;
    line-height: 1.7;
  }

  .choices {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 16px;
    align-items: stretch;
  }

  .choice-card {
    display: flex;
    flex-direction: column;
    text-align: start;
    padding: 0;
    border-radius: var(--radius-card);
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font: inherit;
    cursor: pointer;
    overflow: hidden;
    box-shadow: var(--shadow-panel);
    transition:
      transform var(--dur-hover) ease-out,
      border-color var(--dur-hover) ease-out,
      background var(--dur-hover) ease-out;
    animation: screen-in var(--dur-screen) ease-out both;
  }

  .choice-card:nth-child(2) {
    animation-delay: 50ms;
  }

  .choice-card:nth-child(3) {
    animation-delay: 100ms;
  }

  .choice-card:hover,
  .choice-card:focus-visible {
    transform: translateY(-4px);
    border-color: rgb(255 176 32 / 0.62);
    background: var(--surface-2);
  }

  .choice-card.featured {
    border-color: rgb(255 176 32 / 0.34);
  }

  .preview {
    position: relative;
    height: 188px;
    flex: none;
    overflow: hidden;
    background: #1a1d27;
    border-bottom: 1px solid var(--border);
  }

  .choice-card.featured .preview {
    background: linear-gradient(180deg, #262a36, #1a1d27);
  }

  .preview-bg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    opacity: 0.92;
  }

  .ground-row {
    position: absolute;
    inset-inline: 0;
    bottom: -8px;
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: 2px;
    padding-inline: 6px;
  }

  .ground-tile {
    width: 100%;
    aspect-ratio: 1;
    display: block;
  }

  .preview-hero {
    position: absolute;
    width: 62px;
    height: 62px;
    inset-inline-start: 26%;
    bottom: 46px;
    filter: drop-shadow(0 8px 10px rgb(0 0 0 / 0.35));
    animation: hero-bob 1.8s ease-in-out infinite alternate;
  }

  .preview-gem {
    position: absolute;
    width: 34px;
    height: 34px;
    filter: drop-shadow(0 6px 8px rgb(0 0 0 / 0.3));
    animation: gem-float 1.5s ease-in-out infinite alternate;
  }

  .gem-a {
    inset-inline-start: 58%;
    bottom: 86px;
  }

  .gem-b {
    inset-inline-start: 72%;
    bottom: 118px;
    width: 28px;
    height: 28px;
    animation-delay: 300ms;
  }

  .preview-sparkle {
    position: absolute;
    width: 30px;
    height: 30px;
    inset-inline-start: 18%;
    top: 20px;
    opacity: 0.9;
    animation: sparkle 2.4s ease-in-out infinite;
  }

  .continue-scene {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    color: var(--info);
    background:
      radial-gradient(220px 180px at 50% 42%, rgb(77 163 255 / 0.16), transparent 70%),
      repeating-linear-gradient(
        0deg,
        transparent 0 23px,
        rgb(52 57 71 / 0.5) 23px 24px
      ),
      repeating-linear-gradient(
        90deg,
        transparent 0 23px,
        rgb(52 57 71 / 0.5) 23px 24px
      );
  }

  .continue-line {
    width: 142px;
    height: 8px;
    border-radius: var(--pill);
    background: var(--surface-2);
  }

  .continue-line.short {
    width: 92px;
    background: var(--border);
  }

  .empty-grid {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    background-image:
      linear-gradient(rgb(52 57 71 / 0.45) 1px, transparent 1px),
      linear-gradient(90deg, rgb(52 57 71 / 0.45) 1px, transparent 1px);
    background-size: 24px 24px;
  }

  .empty-plus {
    width: 54px;
    height: 54px;
    border-radius: 16px;
    display: grid;
    place-items: center;
    color: var(--accent);
    background: var(--surface-2);
    border: 1px dashed rgb(255 176 32 / 0.55);
    box-shadow: var(--shadow-panel);
  }

  .card-body {
    padding: 14px 14px 10px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    flex: 1;
  }

  .badge {
    align-self: flex-start;
    padding: 2px 9px;
    border-radius: var(--pill);
    font-size: 12px;
    font-weight: 600;
    color: var(--accent);
    background: rgb(255 176 32 / 0.12);
    border: 1px solid rgb(255 176 32 / 0.28);
  }

  .choice-card[data-choice='continue'] .badge {
    color: var(--info);
    background: rgb(77 163 255 / 0.12);
    border-color: rgb(77 163 255 / 0.3);
  }

  .choice-card[data-choice='empty'] .badge {
    color: var(--good);
    background: rgb(62 207 110 / 0.12);
    border-color: rgb(62 207 110 / 0.3);
  }

  h2 {
    margin: 0;
    font-size: 20px;
    line-height: 1.4;
    font-weight: 800;
  }

  .desc {
    margin: 0;
    color: var(--muted);
    font-size: 13px;
    line-height: 1.65;
  }

  .card-action {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 12px 14px;
    border-top: 1px solid var(--border);
    color: var(--accent);
    font-size: 14px;
    font-weight: 600;
  }

  .action-icon {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border-radius: 50%;
    color: var(--accent-ink);
    background: var(--accent);
    transition: transform var(--dur-hover) ease-out;
  }

  .choice-card:hover .mirror {
    transform: translateX(-3px);
  }

  .toast {
    position: fixed;
    left: 50%;
    bottom: 26px;
    transform: translate(-50%, 12px);
    max-width: min(520px, calc(100vw - 32px));
    padding: 10px 16px;
    border-radius: var(--pill);
    border: 1px solid var(--border);
    background: var(--surface-2);
    color: var(--text);
    font-size: 13px;
    box-shadow: var(--shadow-panel);
    opacity: 0;
    pointer-events: none;
    transition:
      opacity var(--dur-toast) ease-out,
      transform var(--dur-toast) ease-out;
    z-index: 20;
  }

  .toast.show {
    opacity: 1;
    transform: translate(-50%, 0);
  }

  .creator {
    position: fixed;
    bottom: 14px;
    inset-inline-end: 18px;
    color: var(--muted);
    opacity: 0.72;
    font-size: 12px;
    letter-spacing: 0;
    pointer-events: none;
  }

  @keyframes screen-in {
    from {
      opacity: 0;
      transform: translateY(4px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  @keyframes hero-bob {
    from {
      transform: translateY(0);
    }
    to {
      transform: translateY(-6px);
    }
  }

  @keyframes gem-float {
    from {
      transform: translateY(0) rotate(-4deg);
    }
    to {
      transform: translateY(-7px) rotate(4deg);
    }
  }

  @keyframes sparkle {
    0%,
    100% {
      transform: scale(0.85) rotate(0deg);
      opacity: 0.55;
    }
    50% {
      transform: scale(1.1) rotate(16deg);
      opacity: 1;
    }
  }

  @media (max-width: 920px) {
    .choices {
      grid-template-columns: 1fr;
    }

    .preview {
      height: 150px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    *,
    *::before,
    *::after {
      animation-duration: 0.001ms !important;
      animation-delay: 0ms !important;
      animation-iteration-count: 1 !important;
      transition-duration: 0.001ms !important;
    }
  }

  .recovery-banner,
  .repair-banner,
  .recent-section {
    width: 100%;
    border-radius: 16px;
    border: 1px solid var(--border);
    background: var(--surface);
    padding: 14px 18px;
  }
  .recovery-banner,
  .repair-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
  }
  .recovery-banner {
    border-color: rgb(255 176 32 / 0.45);
    background: rgb(255 176 32 / 0.08);
  }
  .repair-banner {
    border-color: rgb(255 107 107 / 0.45);
    background: rgb(255 107 107 / 0.08);
  }
  .recovery-banner p,
  .repair-banner p {
    margin: 4px 0 0;
    color: var(--muted);
    font-size: 12px;
    line-height: 1.7;
  }
  .recovery-banner b {
    color: var(--text);
  }
  .recovery-actions,
  .recent-actions {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }
  .mini-btn {
    min-height: 28px;
    padding: 0 11px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: 11px;
    cursor: pointer;
  }
  .mini-btn.primary {
    border-color: transparent;
    background: linear-gradient(180deg, #62b1ff, #3f93f2);
    color: #081221;
    font-weight: 700;
  }
  .mini-btn.danger {
    border-color: rgb(255 107 107 / 0.5);
    color: var(--danger, #ff6b6b);
  }
  .recent-head {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 10px;
  }
  .recent-head h2 {
    margin: 0;
    font-size: 15px;
    font-weight: 700;
  }
  .recent-head span {
    padding: 1px 8px;
    border-radius: 999px;
    background: rgb(255 255 255 / 0.08);
    color: var(--muted);
    font-size: 11px;
  }
  .recent-empty {
    margin: 0;
    color: var(--muted);
    font-size: 12px;
    line-height: 1.7;
  }
  .recent-list {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
    gap: 10px;
  }
  .recent-card {
    display: flex;
    flex-direction: column;
    gap: 7px;
    padding: 9px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: var(--surface-2, #262a35);
    min-width: 0;
  }
  .recent-thumb {
    padding: 0;
    border: 1px solid var(--border);
    border-radius: 8px;
    overflow: hidden;
    aspect-ratio: 16 / 9;
    background: var(--bg);
    cursor: pointer;
    display: grid;
    place-items: center;
  }
  .recent-thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .thumb-fallback {
    color: var(--muted);
  }
  .recent-name {
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .recent-rename {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .recent-rename input {
    height: 30px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--bg);
    color: var(--text);
    padding: 0 8px;
    font: inherit;
    font-size: 12px;
  }
  .recent-confirm {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px;
    border-radius: 9px;
    background: rgb(255 107 107 / 0.1);
    border: 1px solid rgb(255 107 107 / 0.35);
    font-size: 11px;
    color: var(--muted);
  }
</style>
