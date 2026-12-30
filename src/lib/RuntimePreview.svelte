<script lang="ts">
  import { onMount } from 'svelte';
  import { COPY, type Lang } from './i18n';
  import type { GameSaveMeta, ProjectDto, StoryStateDto } from './bridge';
  import { GameSaveStore, createSaveBackend, readSaveMeta, type SaveSlotView } from './saveStore';
  import Icon from './Icon.svelte';
  import { assetUrl, loadAssetImages } from './assets';
  import { projectClipResolver } from './audio';
  import { defaultAudioBusSettings, GameAudio } from './gameAudio';
  import { GameUiController, type UiCopy } from './gameUi';
  import {
    buildAtlasCanvas,
    compileRuntime,
    RuntimeRenderer,
    RuntimeShell,
    type RuntimeStats,
  } from './runtime';
  import type { ScriptError, ScriptLog } from './scriptRuntime';

  interface Props {
    lang: Lang;
    project: ProjectDto;
    onToggleLang?: () => void;
  }

  let { lang, project, onToggleLang = undefined }: Props = $props();
  const t = $derived(COPY[lang].editor);
  const storyCopy = $derived(COPY[lang].editor.storyUi);
  const SAVE_COPY = {
    fa: {
      runtimeTitle: 'ذخیره و بارگذاری',
      runtimeSlots: 'خانهٔ ذخیره',
      runtimeMapToggle: 'نقشهٔ مراحل',
      runtimeSave: 'ذخیره کن',
      runtimeLoad: 'بارگذاری',
      runtimeExport: 'خروجی فایل',
      runtimeImport: 'آوردن فایل ذخیره',
      runtimeEmpty: 'این خانه خالیه؛ اول بازی رو ذخیره کن.',
      runtimeSaved: 'بازی توی این خانه ذخیره شد.',
      runtimeLoaded: 'بازی از همین جا ادامه پیدا کرد.',
      runtimeMigrated: 'این ذخیره از نسخهٔ قدیمی‌تر بازی درست شد.',
      runtimeCorrupt: 'این فایل ذخیره خراب است.',
      runtimeRecoveredBackup: 'ذخیرهٔ خراب بود؛ نسخهٔ پشتیبان قبلی بارگذاری شد.',
      runtimeRecoveredAutosave: 'ذخیرهٔ خراب بود؛ آخرین ذخیرهٔ خودکار بارگذاری شد.',
      runtimeRecoveredOther: 'ذخیرهٔ خراب بود؛ از خانهٔ سالم دیگه‌ای ادامه دادیم.',
      runtimeCorruptLost: 'ذخیره خراب بود و نسخهٔ سالمی پیدا نشد.',
      runtimeSaveFailed: 'ذخیره نشد؛ حافظهٔ مرورگر پر است یا در دسترس نیست.',
      runtimeImportFailed: 'این فایل ذخیره خونده نشد؛ فایل خراب یا نسخهٔ ناشناسه.',
      runtimeCheckpoint: 'چک‌پوینت خودکار',
      runtimeClose: 'بستن',
      runtimeLocked: 'قفله',
      runtimeStars: 'ستاره',
      runtimeLegacy: 'ذخیرهٔ قدیمی',
    },
    en: {
      runtimeTitle: 'Save and load',
      runtimeSlots: 'Save slot',
      runtimeMapToggle: 'Level map',
      runtimeSave: 'Save here',
      runtimeLoad: 'Load',
      runtimeExport: 'Export file',
      runtimeImport: 'Import save file',
      runtimeEmpty: 'This slot is empty; save the game first.',
      runtimeSaved: 'Game saved in this slot.',
      runtimeLoaded: 'Game resumed from this slot.',
      runtimeMigrated: 'This older save was upgraded to the current format.',
      runtimeCorrupt: 'This save file is corrupt.',
      runtimeRecoveredBackup: 'That save was corrupt; the previous backup was loaded.',
      runtimeRecoveredAutosave: 'That save was corrupt; the last autosave checkpoint was loaded.',
      runtimeRecoveredOther: 'That save was corrupt; we continued from another healthy slot.',
      runtimeCorruptLost: 'The save was corrupt and no healthy copy was found.',
      runtimeSaveFailed: 'Could not save; browser storage is full or unavailable.',
      runtimeImportFailed: 'That save file could not be read; it is corrupt or from an unknown version.',
      runtimeCheckpoint: 'Autosave checkpoint',
      runtimeClose: 'Close',
      runtimeLocked: 'Locked',
      runtimeStars: 'stars',
      runtimeLegacy: 'Old save',
    },
  } as const;
  const saveCopy = $derived(SAVE_COPY[lang]);

  let shellEl = $state<HTMLDivElement | null>(null);
  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let minimapEl = $state<HTMLCanvasElement | null>(null);
  let loading = $state(true);
  let ready = $state(false);
  let failed = $state(false);
  let started = $state(false);
  let weakPc = $state(false);
  let overlayVisible = $state(false);
  let saveStore: GameSaveStore | null = null;
  let saveOpen = $state(false);
  let mapOpen = $state(false);
  let saveSlots = $state<SaveSlotView[]>([]);
  let autosaveMeta = $state<GameSaveMeta | null>(null);
  let autosaveRaw = $state<string | null>(null);
  let saveMessage = $state('');
  let saveMessageKind = $state<'info' | 'error'>('info');
  let importTargetSlot = 1;
  let lastPersistedValues = '';
  let lastCheckpointSerial = 0;
  let checkpointPending = false;
  let variableIndexById = new Map<number, number>();
  let persistentIndices: number[] = [];
  const persistence = $derived(
    project.persistence ?? {
      persistSceneState: true,
      persistQuestsInventory: true,
      autosaveCheckpoints: true,
      saveSlots: 3,
    },
  );
  const slotCount = $derived(Math.max(1, Math.min(5, persistence.saveSlots)));
  const levelMap = $derived(project.levelMap ?? null);
  let stats = $state<RuntimeStats | null>(null);
  let rendererKind = $state<'webgl2' | 'canvas2d'>('canvas2d');

  let runToken = 0;
  let cleanupRun: (() => void) | null = null;
  let freezeResumeTimer: number | null = null;
  let audioEngine: GameAudio | null = null;
  let uiController: GameUiController | null = null;
  let uiMasterVolume = 1;
  let watchOpen = $state(false);
  let watchRows = $state<Array<{ index: number; name: string; type: string; text: string }>>([]);
  let scriptError = $state<ScriptError | null>(null);
  let scriptLogs = $state<ScriptLog[]>([]);
  let story = $state<StoryStateDto>({
    dialogue: null,
    prompt: null,
    quests: [],
    inventory: [],
    activeQuests: 0,
    ownedItems: 0,
  });
  let inventoryOpen = $state(false);
  let dialogueTyped = $state(0);
  const dialogueFullText = $derived(
    !story.dialogue ? '' : lang === 'fa' ? story.dialogue.textFa : story.dialogue.textEn,
  );
  const dialogueShown = $derived(dialogueFullText.slice(0, dialogueTyped));
  const dialogueTypedDone = $derived(dialogueTyped >= dialogueFullText.length);
  const activeQuests = $derived(story.quests.filter((quest) => quest.state === 'active'));
  const ownedInventory = $derived(story.inventory.filter((item) => item.count > 0));

  $effect(() => {
    const full = dialogueFullText;
    const key = `${story.dialogue?.dialogueId ?? 0}:${story.dialogue?.nodeId ?? 0}:${lang}`;
    void key;
    dialogueTyped = 0;
    if (!full) return;
    if (typeof window === 'undefined') {
      dialogueTyped = full.length;
      return;
    }
    const timer = window.setInterval(() => {
      dialogueTyped = Math.min(full.length, dialogueTyped + 1);
      if (dialogueTyped >= full.length) window.clearInterval(timer);
    }, 14);
    return () => window.clearInterval(timer);
  });

  function refreshStory(): void {
    if (!runtimeRef) return;
    try {
      story = JSON.parse(runtimeRef.storyJson()) as StoryStateDto;
    } catch {
      // Keep the last known story payload when parsing fails.
    }
  }

  function interact(): void {
    if (!runtimeRef) return;
    runtimeRef.interact();
    refreshStory();
  }

  function dialogueAdvance(): void {
    if (!runtimeRef) return;
    if (!dialogueTypedDone) {
      dialogueTyped = dialogueFullText.length;
      return;
    }
    runtimeRef.dialogueAdvance();
    refreshStory();
  }

  function dialogueChoose(index: number): void {
    if (!runtimeRef) return;
    if (!dialogueTypedDone) {
      dialogueTyped = dialogueFullText.length;
      return;
    }
    runtimeRef.dialogueChoose(index);
    refreshStory();
  }

  function dialogueClose(): void {
    runtimeRef?.dialogueClose();
    refreshStory();
  }

  function useItem(index: number): void {
    runtimeRef?.itemUse(index);
    refreshStory();
  }

  function equipItem(index: number): void {
    runtimeRef?.itemEquip(index);
    refreshStory();
  }

  function itemIcon(kind: string): 'potion' | 'sword' | 'key' {
    if (kind === 'equip') return 'sword';
    if (kind === 'key') return 'key';
    return 'potion';
  }

  function scopeFor(name: string): string {
    let hash = 2166136261;
    for (const byte of new TextEncoder().encode(name)) {
      hash ^= byte;
      hash = Math.imul(hash, 16777619);
    }
    return `game-${(hash >>> 0).toString(16)}`;
  }

  function setSaveMessage(message: string, kind: 'info' | 'error' = 'info'): void {
    saveMessage = message;
    saveMessageKind = kind;
  }

  async function refreshSlots(): Promise<void> {
    if (!saveStore) return;
    try {
      saveSlots = await saveStore.listSlots(slotCount);
      const raw = await saveStore.readAutosave();
      autosaveRaw = raw;
      autosaveMeta = raw ? readSaveMeta(raw) : null;
    } catch {
      saveSlots = [];
      autosaveRaw = null;
      autosaveMeta = null;
    }
  }

  async function saveToSlot(slot: number): Promise<void> {
    if (!runtimeRef || !saveStore) return;
    try {
      const raw = runtimeRef.exportSave(slot, Date.now(), runtimeRef.captureThumbnail(), false);
      await saveStore.writeSlot(slot, raw);
      setSaveMessage(saveCopy.runtimeSaved);
    } catch {
      setSaveMessage(saveCopy.runtimeSaveFailed, 'error');
    }
    await refreshSlots();
  }

  async function loadFromSlot(slot: number): Promise<void> {
    if (!runtimeRef || !saveStore) return;
    const runtime = runtimeRef;
    const result = await saveStore.loadWithRecovery(slot, slotCount, (raw) => runtime.importSave(raw));
    if (!result.ok) {
      setSaveMessage(
        result.source === 'empty' ? saveCopy.runtimeEmpty : saveCopy.runtimeCorruptLost,
        'error',
      );
      await refreshSlots();
      return;
    }
    if (result.source === 'slot') {
      setSaveMessage(result.migrated ? saveCopy.runtimeMigrated : saveCopy.runtimeLoaded);
    } else if (result.source === 'backup') {
      setSaveMessage(saveCopy.runtimeRecoveredBackup);
    } else if (result.source === 'autosave') {
      setSaveMessage(saveCopy.runtimeRecoveredAutosave);
    } else {
      setSaveMessage(saveCopy.runtimeRecoveredOther);
    }
    refreshStory();
    await refreshSlots();
  }

  async function loadAutosave(): Promise<void> {
    if (!runtimeRef || !saveStore) return;
    const raw = await saveStore.readAutosave();
    if (!raw) {
      setSaveMessage(saveCopy.runtimeEmpty, 'error');
      return;
    }
    const code = runtimeRef.importSave(raw);
    if (code === 0) {
      setSaveMessage(saveCopy.runtimeCorruptLost, 'error');
    } else {
      setSaveMessage(code === 2 ? saveCopy.runtimeMigrated : saveCopy.runtimeLoaded);
      refreshStory();
    }
    await refreshSlots();
  }

  async function exportSaveSlot(slot: number): Promise<void> {
    if (!saveStore) return;
    const raw = await saveStore.readSlot(slot);
    if (!raw) {
      setSaveMessage(saveCopy.runtimeEmpty, 'error');
      return;
    }
    const blob = new Blob([raw], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const anchor = document.createElement('a');
    anchor.href = url;
    anchor.download = `pixia-save-${slot}.json`;
    document.body.appendChild(anchor);
    anchor.click();
    anchor.remove();
    window.setTimeout(() => URL.revokeObjectURL(url), 4000);
  }

  async function importSaveFile(event: Event): Promise<void> {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = '';
    if (!file || !runtimeRef || !saveStore) return;
    if (file.size > 2 * 1024 * 1024) {
      setSaveMessage(saveCopy.runtimeImportFailed, 'error');
      return;
    }
    const text = await file.text();
    const code = runtimeRef.importSave(text);
    if (code === 0) {
      setSaveMessage(saveCopy.runtimeImportFailed, 'error');
      await refreshSlots();
      return;
    }
    const empty = saveSlots.find((view) => view.raw === null && view.slot !== importTargetSlot);
    const target = empty?.slot ?? importTargetSlot;
    try {
      await saveStore.writeSlot(target, text);
    } catch {
      setSaveMessage(saveCopy.runtimeSaveFailed, 'error');
    }
    setSaveMessage(code === 2 ? saveCopy.runtimeMigrated : saveCopy.runtimeLoaded);
    refreshStory();
    await refreshSlots();
  }

  function queueCheckpointAutosave(): void {
    if (!saveStore || checkpointPending || !persistence.autosaveCheckpoints) return;
    checkpointPending = true;
    window.setTimeout(() => {
      checkpointPending = false;
      const runtime = runtimeRef;
      const store = saveStore;
      if (!runtime || !store) return;
      try {
        const raw = runtime.exportSave(0, Date.now(), runtime.captureThumbnail(), true);
        void store
          .writeAutosave(raw)
          .then(() => {
            if (saveOpen) void refreshSlots();
          })
          .catch(() => undefined);
      } catch {
        // Autosave stays best-effort and never interrupts play.
      }
    }, 0);
  }

  function variableValue(variableId: number | null | undefined): number {
    if (variableId === null || variableId === undefined) return 0;
    const index = variableIndexById.get(variableId);
    if (index === undefined) return 0;
    return stats?.variables[index] ?? 0;
  }

  function mapNodeUnlocked(node: { unlockVariable?: number | null }): boolean {
    if (node.unlockVariable === null || node.unlockVariable === undefined) return true;
    return variableValue(node.unlockVariable) >= 1;
  }

  function mapNodeStars(node: { starsVariable?: number | null }): number {
    if (node.starsVariable === null || node.starsVariable === undefined) return 0;
    return Math.max(0, Math.min(3, Math.round(variableValue(node.starsVariable))));
  }

  function openSceneFromMap(sceneId: number): void {
    if (!runtimeRef) return;
    if (runtimeRef.startScene(sceneId)) {
      mapOpen = false;
      refreshStory();
    }
  }

  function toFaDigits(value: number): string {
    if (lang !== 'fa') return String(value);
    return String(value).replace(/[0-9]/g, (digit) => '۰۱۲۳۴۵۶۷۸۹'[Number(digit)] ?? digit);
  }

  function formatSaveTime(ms: number): string {
    if (!Number.isFinite(ms) || ms <= 0) return '—';
    try {
      return new Intl.DateTimeFormat(lang === 'fa' ? 'fa-IR' : 'en-US', {
        month: 'short',
        day: 'numeric',
        hour: '2-digit',
        minute: '2-digit',
      }).format(new Date(ms));
    } catch {
      return '—';
    }
  }

  function buildUiCopy(): UiCopy {
    const e = COPY[lang].editor;
    return {
      projectName: e.templateName,
      start: e.runtimeStart,
      startSubtitle: e.runtimeStartSubtitle,
      startHint: e.runtimeStartHint,
      controls: e.runtimeControls,
      coins: e.hudCoins,
      hearts: '',
      timer: '',
      winTitle: e.runtimeWinTitle,
      winSubtitle: e.runtimeWinSubtitle,
      replay: e.runtimeReplay,
      goal: e.runtimeGoal,
      language: COPY[lang].languageLabel,
      settings: lang === 'fa' ? 'تنظیمات' : 'Settings',
      back: lang === 'fa' ? 'برگشت' : 'Back',
      resume: lang === 'fa' ? 'ادامه' : 'Resume',
      restart: lang === 'fa' ? 'از اول' : 'Restart',
      pauseTitle: lang === 'fa' ? 'مکث' : 'Paused',
      loseTitle: lang === 'fa' ? 'باختی!' : 'Game over',
      mainMenu: lang === 'fa' ? 'منوی اصلی' : 'Main menu',
      volumeUp: lang === 'fa' ? 'صدای بیشتر' : 'Volume up',
      volumeDown: lang === 'fa' ? 'صدای کمتر' : 'Volume down',
    };
  }

  function stopUi(): void {
    uiController?.dispose();
    uiController = null;
  }

  function stopFreezeResume(): void {
    if (freezeResumeTimer !== null) {
      window.clearInterval(freezeResumeTimer);
      freezeResumeTimer = null;
    }
  }

  function canFreeze(): boolean {
    const params = new URLSearchParams(window.location.search);
    return (
      params.get('freeze') === '1' ||
      (window as Window & { __PIXIA_FREEZE_RUNTIME__?: boolean }).__PIXIA_FREEZE_RUNTIME__ ===
        true
    );
  }

  function refreshWatch(): void {
    if (!watchOpen || !runtimeRef) return;
    try {
      const parsed = JSON.parse(runtimeRef.variablesJson()) as {
        variables?: Array<{ index: number; name: string; type: string; text: string }>;
      };
      watchRows = parsed.variables ?? [];
    } catch {
      watchRows = [];
    }
  }

  function stopMusic(): void {
    audioEngine?.dispose();
    audioEngine = null;
  }

  function writeAudioDebug(audio: GameAudio, wrapper: HTMLDivElement): void {
    const state = audio.debugState();
    wrapper.setAttribute('data-audio-context', state.context);
    wrapper.setAttribute('data-audio-unlocked', state.unlocked ? 'true' : 'false');
    wrapper.setAttribute('data-audio-music', state.music);
    wrapper.setAttribute('data-audio-voices', String(state.voices));
    wrapper.setAttribute('data-audio-emitters', String(state.emitters));
    wrapper.setAttribute(
      'data-audio-buses',
      [state.buses.master, state.buses.music, state.buses.sfx, state.buses.ui]
        .map((value) => value.toFixed(2))
        .join(','),
    );
  }

  let runtimeRef: RuntimeShell | null = null;
  let drawMinimap: (next: RuntimeStats) => void = () => undefined;

  function startGame(): void {
    if (!runtimeRef) return;
    started = true;
    audioEngine?.unlock();
    stopFreezeResume();
    if (canFreeze()) {
      const params = new URLSearchParams(window.location.search);
      const freezeTicks = Number(
        params.get('freezeTicks') ??
          (window as Window & { __PIXIA_FREEZE_TICKS__?: number }).__PIXIA_FREEZE_TICKS__ ??
          0,
      );
      if (Number.isFinite(freezeTicks) && freezeTicks > 0) {
        runtimeRef.stepStill(freezeTicks);
      } else {
        runtimeRef.renderStill();
      }
      freezeResumeTimer = window.setInterval(() => {
        if (!canFreeze()) {
          stopFreezeResume();
          if (started) runtimeRef?.start();
        }
      }, 50);
    } else {
      runtimeRef.start();
    }
    uiController?.setPhase('play');
  }

  function replay(): void {
    void boot();
  }

  async function boot(): Promise<void> {
    const token = ++runToken;
    cleanupRun?.();
    cleanupRun = null;
    stopFreezeResume();
    runtimeRef = null;
    stopUi();
    stopMusic();
    loading = true;
    ready = false;
    failed = false;
    started = false;
    stats = null;
    scriptError = null;
    scriptLogs = [];
    const cancelled = (): boolean => token !== runToken;
    try {
      const paths = project.assets.map((asset) => asset.path);
      const images = await loadAssetImages(paths);
      if (cancelled()) return;
      const sizes = project.assets.map((asset) => {
        const url = assetUrl(asset.path);
        const image = url ? images.get(url) : undefined;
        return {
          id: asset.id,
          width: image?.naturalWidth || 128,
          height: image?.naturalHeight || 128,
        };
      });
      const params = new URLSearchParams(window.location.search);
      const seedVariable = project.variables.find((variable) => variable.name === 'seed');
      const templateSeed =
        seedVariable && seedVariable.value.type === 'number' ? seedVariable.value.value : 0;
      const querySeed = Number(params.get('seed') ?? '');
      const runSeed =
        Number.isFinite(querySeed) && querySeed > 0
          ? Math.floor(querySeed) % 16_777_216
          : templateSeed > 0
            ? Math.floor(templateSeed) % 16_777_216
            : undefined;
      const engine = await compileRuntime(project, sizes, runSeed);
      if (cancelled()) return;
      variableIndexById = new Map(engine.data.variables.map((variable, index) => [variable.id, index]));
      persistentIndices = engine.data.variables
        .map((variable, index) => (variable.persistent ? index : -1))
        .filter((index) => index >= 0);
      const bestIndex = project.variables.findIndex((variable) => variable.name === 'best');
      const bestKey = `pixia.runner.best.${project.name}`;
      let lastBest = 0;
      if (bestIndex >= 0) {
        try {
          const stored = Number(window.localStorage.getItem(bestKey) ?? '0');
          if (Number.isFinite(stored) && stored > 0) {
            engine.setVariable(bestIndex, stored);
          }
          lastBest = Number.isFinite(stored) && stored > 0 ? stored : 0;
        } catch {
          lastBest = 0;
        }
      }
      const atlas = buildAtlasCanvas(engine.data, engine.atlas, images);
      const canvas = canvasEl;
      const wrapper = shellEl;
      if (!canvas || !wrapper) return;
      const force2d =
        params.get('renderer') === '2d' || params.get('renderer') === 'canvas2d';
      const renderer = new RuntimeRenderer(canvas, engine.data, atlas, force2d);
      rendererKind = renderer.kind;
      const audio = new GameAudio(
        { ...defaultAudioBusSettings(), ...(engine.data.audio ?? {}) },
        projectClipResolver(project.assets),
        () => writeAudioDebug(audio, wrapper),
      );
      audioEngine = audio;
      writeAudioDebug(audio, wrapper);
      const scope = scopeFor(project.name);
      const store = new GameSaveStore(createSaveBackend(scope), scope);
      saveStore = store;
      lastPersistedValues = '';
      lastCheckpointSerial = 0;
      const runtime = new RuntimeShell(
        canvas,
        engine,
        renderer,
        (next) => {
          stats = next;
          const persistKey = persistentIndices.map((index) => next.variables[index] ?? 0).join(',');
          if (persistKey !== lastPersistedValues && saveStore) {
            lastPersistedValues = persistKey;
            void saveStore.writePersist(runtime.persistentVariablesJson()).catch(() => undefined);
          }
          if (next.checkpointSerial > lastCheckpointSerial) {
            lastCheckpointSerial = next.checkpointSerial;
            if (started) queueCheckpointAutosave();
          }
          rendererKind = next.renderer;
          drawMinimap(next);
          if (bestIndex >= 0 && Number.isFinite(next.variables[bestIndex])) {
            const bestNow = next.variables[bestIndex] ?? 0;
            if (bestNow > lastBest + 0.001) {
              lastBest = bestNow;
              try {
                window.localStorage.setItem(bestKey, String(Math.floor(bestNow * 100) / 100));
              } catch {
                // Persistence is best-effort (private mode / quota).
              }
            }
          }
          uiController?.refresh();
          refreshStory();
          if (watchOpen) refreshWatch();
          if (next.goalReached) runtime.stop();
        },
        (camera) => {
          wrapper.setAttribute('data-camera-x', camera.x.toFixed(2));
          wrapper.setAttribute('data-camera-y', camera.y.toFixed(2));
          wrapper.setAttribute('data-camera-zoom', camera.zoom.toFixed(3));
          wrapper.setAttribute(
            'data-camera-shake',
            Math.hypot(camera.shakeX, camera.shakeY).toFixed(3),
          );
        },
        audio,
        {
          onScriptError: (error) => {
            if (cancelled()) return;
            scriptError = error;
            wrapper.setAttribute('data-script-error', 'true');
            wrapper.setAttribute(
              'data-script-error-line',
              error.line ? String(error.line) : '',
            );
          },
          onScriptLogs: (logs) => {
            if (cancelled()) return;
            scriptLogs = [...scriptLogs, ...logs].slice(-50);
          },
        },
      );
      runtimeRef = runtime;
      runtime.setQuality(weakPc);
      try {
        const persistJson = await store.readPersist();
        if (persistJson) runtime.loadPersistentVariables(persistJson);
      } catch {
        // No previous persistent profile.
      }
      if (cancelled()) return;
      await refreshSlots();
      if (cancelled()) return;
      drawMinimap = (next: RuntimeStats): void => {
        const minimap = minimapEl;
        if (!minimap) return;
        const scene = engine.data.scenes[next.activeScene];
        if (!started || !scene?.showMinimap || !scene.rooms?.length) {
          minimap.style.display = 'none';
          return;
        }
        minimap.style.display = 'block';
        const c = minimap.getContext('2d');
        if (!c) return;
        const w = minimap.width;
        const h = minimap.height;
        c.clearRect(0, 0, w, h);
        c.fillStyle = 'rgba(12,14,20,0.82)';
        c.fillRect(0, 0, w, h);
        const pad = 8;
        const scale = Math.min((w - pad * 2) / scene.width, (h - pad * 2) / scene.height);
        const ox = (w - scene.width * scale) / 2;
        const oy = (h - scene.height * scale) / 2;
        let activeName = '';
        for (const room of scene.rooms) {
          const rx = ox + room.x * scale;
          const ry = oy + room.y * scale;
          const rw = room.width * scale;
          const rh = room.height * scale;
          const active =
            next.playerX >= room.x &&
            next.playerX <= room.x + room.width &&
            next.playerY >= room.y &&
            next.playerY <= room.y + room.height;
          if (active) activeName = room.name;
          c.fillStyle = active ? 'rgba(77,163,255,0.36)' : 'rgba(77,163,255,0.14)';
          c.strokeStyle = active ? '#7cc0ff' : '#4da3ff';
          c.lineWidth = 1.5;
          c.fillRect(rx, ry, rw, rh);
          c.strokeRect(rx + 0.75, ry + 0.75, rw - 1.5, rh - 1.5);
        }
        c.fillStyle = '#ffd24a';
        c.beginPath();
        c.arc(
          ox + Math.max(0, Math.min(scene.width, next.playerX)) * scale,
          oy + Math.max(0, Math.min(scene.height, next.playerY)) * scale,
          3.4,
          0,
          Math.PI * 2,
        );
        c.fill();
        minimap.setAttribute('data-minimap-rooms', String(scene.rooms.length));
        minimap.setAttribute('data-minimap-active-room', activeName);
        minimap.setAttribute('data-minimap-visible', 'true');
      };
      uiMasterVolume = engine.data.audio?.masterVolume ?? 1;
      const bakedAssets = engine.data.assets.map((asset) => ({
        id: asset.id,
        name: asset.name,
        kind: asset.frames > 0 ? ('sprite' as const) : ('sprite' as const),
        path: asset.path,
        source: asset.source,
        licence: asset.licence,
        frames: asset.frames,
      }));
      uiController = new GameUiController(
        wrapper,
        engine.data.uiScreens ?? [],
        project.assets,
        { nextId: project.nextId, assets: project.assets },
        {
          getLang: () => lang,
          getCopy: () => buildUiCopy(),
          getBindings: () => runtime.uiBindings(),
          engineAction: (widgetId) => runtime.uiAction(widgetId),
          onMenuStart: () => startGame(),
          onReplay: () => replay(),
          onGoMenu: () => replay(),
          onToggleLanguage: () => {
            onToggleLang?.();
          },
          onAdjustVolume: (delta) => {
            uiMasterVolume = Math.max(0, Math.min(1, uiMasterVolume + delta));
            audioEngine?.updateSettings({
              ...defaultAudioBusSettings(),
              ...(engine.data.audio ?? {}),
              masterVolume: uiMasterVolume,
            });
          },
          resolveImage: (assetId) => {
            const asset = project.assets.find((item) => item.id === assetId);
            return asset ? assetUrl(asset.path) : undefined;
          },
          variableIds: engine.data.variables.map((variable) => variable.id),
          resolveVariableIndex: (variableId) =>
            engine.data.variables.findIndex((variable) => variable.id === variableId) >= 0
              ? engine.data.variables.findIndex((variable) => variable.id === variableId)
              : variableId,
        },
      );
      void bakedAssets;
      uiController.setLanguage(lang);
      const resize = (): void => {
        const rect = wrapper.getBoundingClientRect();
        runtime.resize(
          Math.max(1, rect.width),
          Math.max(1, rect.height),
          window.devicePixelRatio || 1,
        );
      };
      resize();
      const observer = new ResizeObserver(resize);
      observer.observe(wrapper);
      cleanupRun = () => {
        observer.disconnect();
        stopFreezeResume();
        runtime.dispose();
        runtimeRef = null;
        saveStore = null;
        stopUi();
        stopMusic();
      };
      loading = false;
      ready = true;
      refreshStory();
      runtime.renderStill();
    } catch {
      if (!cancelled()) {
        loading = false;
        failed = true;
      }
    }
  }

  onMount(() => {
    void boot();
    const onKey = (event: KeyboardEvent): void => {
      if (event.key === 'F9') {
        event.preventDefault();
        overlayVisible = !overlayVisible;
      } else if (event.key === 'F8') {
        event.preventDefault();
        watchOpen = !watchOpen;
        if (watchOpen) refreshWatch();
      } else if ((event.key === 'p' || event.key === 'P') && started && ready && runtimeRef) {
        event.preventDefault();
        runtimeRef.togglePause();
        uiController?.refresh();
      } else if ((event.key === 'i' || event.key === 'I') && started && ready) {
        event.preventDefault();
        inventoryOpen = !inventoryOpen;
      } else if ((event.key === 'm' || event.key === 'M') && started && ready && levelMap?.nodes.length) {
        event.preventDefault();
        mapOpen = !mapOpen;
        saveOpen = false;
        if (mapOpen) queueMicrotask(() => undefined);
      } else if ((event.key === 'o' || event.key === 'O') && started && ready) {
        event.preventDefault();
        saveOpen = !saveOpen;
        mapOpen = false;
        if (saveOpen) void refreshSlots();
      } else if ((event.key === 'e' || event.key === 'E') && started && ready && runtimeRef) {
        event.preventDefault();
        if (story.dialogue) {
          if (!story.dialogue.choices.length) dialogueAdvance();
          else if (!dialogueTypedDone) dialogueTyped = dialogueFullText.length;
        } else {
          interact();
        }
      } else if (event.key === 'Escape' && (saveOpen || mapOpen)) {
        event.preventDefault();
        saveOpen = false;
        mapOpen = false;
      } else if (event.key === 'Escape' && story.dialogue) {
        event.preventDefault();
        dialogueClose();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => {
      runToken += 1;
      window.removeEventListener('keydown', onKey);
      cleanupRun?.();
      cleanupRun = null;
      stopUi();
      stopMusic();
    };
  });

  $effect(() => {
    const currentLang = lang;
    uiController?.setLanguage(currentLang);
  });

  $effect(() => {
    const phase = started ? 'play' : 'menu';
    uiController?.setPhase(phase);
  });
</script>

<div
  class="runtime-shell"
  bind:this={shellEl}
  data-testid="runtime-shell"
  data-runtime-ready={ready ? 'true' : 'false'}
  data-runtime-error={failed ? 'true' : 'false'}
  data-runtime-renderer={rendererKind}
  data-started={started ? 'true' : 'false'}
  data-fps={stats ? stats.fps.toFixed(1) : '0'}
  data-frame-ms={stats ? stats.frameMs.toFixed(3) : '0'}
  data-tick-ms={stats ? stats.tickMs.toFixed(3) : '0'}
  data-draw-calls={stats ? String(stats.drawCalls) : '0'}
  data-tick-count={stats ? String(stats.tickCount) : '0'}
  data-tick-hash={stats ? String(stats.tickHash) : '0'}
  data-entity-count={stats ? String(stats.entityCount) : '0'}
  data-player-x={stats ? stats.playerX.toFixed(3) : '0'}
  data-player-y={stats ? stats.playerY.toFixed(3) : '0'}
  data-player-health={stats ? stats.playerHealth.toFixed(1) : '0'}
  data-player-max-health={stats ? stats.playerMaxHealth.toFixed(1) : '0'}
  data-active-scene={stats ? String(stats.activeScene) : '0'}
  data-last-sound={stats ? stats.lastSound : ''}
  data-variables={stats ? stats.variables.join(',') : ''}
  data-goal={stats ? String(stats.goalReached) : 'false'}
  data-shooter-bullets={stats ? String(stats.shooterBullets) : '0'}
  data-shooter-wave={stats ? String(stats.shooterWave) : '0'}
  data-shooter-boss-phase={stats ? String(stats.shooterBossPhase) : '0'}
  data-ai-count={stats ? String(stats.aiCount) : '0'}
  data-ai-x={stats ? stats.aiX.toFixed(3) : '0'}
  data-ai-y={stats ? stats.aiY.toFixed(3) : '0'}
  data-boss-phase={stats ? String(stats.bossPhase) : '0'}
  data-particle-count={stats ? String(stats.particleCount) : '0'}
  data-hit-stop={stats ? String(stats.hitStop) : '0'}
  data-dialogue-active={story.dialogue ? 'true' : 'false'}
  data-dialogue-node={story.dialogue ? String(story.dialogue.nodeId) : '0'}
  data-quest-active={String(story.activeQuests)}
  data-owned-items={String(story.ownedItems)}
  data-prompt={story.prompt ? 'true' : 'false'}
  data-sound-serial={stats ? String(stats.soundSerial) : '0'}
  data-overlay={overlayVisible ? 'true' : 'false'}
  data-quality={weakPc ? 'low' : 'high'}
  data-weak-pc={weakPc ? 'true' : 'false'}
  data-save-open={saveOpen ? 'true' : 'false'}
  data-map-open={mapOpen ? 'true' : 'false'}
  data-save-message={saveMessageKind}
  data-checkpoint-serial={stats ? String(stats.checkpointSerial) : '0'}
  data-script-error={scriptError ? 'true' : 'false'}
  data-script-error-line={scriptError?.line ? String(scriptError.line) : ''}
>
  <canvas class="runtime-canvas" bind:this={canvasEl}></canvas>
  {#if weakPc && ready}
    <div class="weak-badge" data-testid="runtime-weak-badge" dir={lang === 'fa' ? 'rtl' : 'ltr'}>
      <Icon name="sparkle" size={13} />
      <span>{lang === 'fa' ? 'حالت کم' : 'Low tier'}</span>
    </div>
  {/if}
  {#if started && ready}
    <canvas
      class="runtime-minimap"
      data-testid="runtime-minimap"
      width="144"
      height="94"
      aria-hidden="true"
      bind:this={minimapEl}
    ></canvas>
  {/if}

  {#if started && ready && activeQuests.length > 0}
    <div
      class="runtime-quests"
      data-testid="runtime-quests"
      dir={lang === 'fa' ? 'rtl' : 'ltr'}
    >
      <strong>{storyCopy.runtimeQuestTitle}</strong>
      {#each activeQuests as quest (quest.id)}
        <div class="quest-row" data-testid="runtime-quest-{quest.id}">
          <span class="quest-name">{lang === 'fa' ? quest.nameFa : quest.nameEn}</span>
          {#each quest.steps as step (step.textEn)}
            <div class="quest-step {step.done ? 'done' : ''}">
              <span>{lang === 'fa' ? step.textFa : step.textEn}</span>
              <span class="quest-num">{Math.floor(step.current)}/{step.target}</span>
            </div>
          {/each}
        </div>
      {/each}
    </div>
  {/if}

  {#if started && ready}
    <button
      type="button"
      class="runtime-inventory-btn"
      data-testid="runtime-inventory-toggle"
      aria-pressed={inventoryOpen}
      dir={lang === 'fa' ? 'rtl' : 'ltr'}
      onclick={() => {
        inventoryOpen = !inventoryOpen;
      }}
    >
      <Icon name="assets" size={16} />
      <span>{storyCopy.runtimeInventoryTitle}</span>
      <b>{ownedInventory.length}</b>
    </button>
  {/if}

  {#if started && ready}
    <div class="runtime-tools" dir={lang === 'fa' ? 'rtl' : 'ltr'}>
      <button
        type="button"
        class="runtime-tool-btn"
        data-testid="runtime-save-toggle"
        aria-pressed={saveOpen}
        onclick={() => {
          saveOpen = !saveOpen;
          mapOpen = false;
          if (saveOpen) void refreshSlots();
        }}
      >
        <Icon name="clock" size={15} />
        <span>{saveCopy.runtimeSlots}</span>
      </button>
      {#if levelMap && levelMap.nodes.length > 0}
        <button
          type="button"
          class="runtime-tool-btn"
          data-testid="runtime-map-toggle"
          aria-pressed={mapOpen}
          onclick={() => {
            mapOpen = !mapOpen;
            saveOpen = false;
          }}
        >
          <Icon name="grid" size={15} />
          <span>{saveCopy.runtimeMapToggle}</span>
        </button>
      {/if}
    </div>
  {/if}

  {#if started && ready && saveOpen}
    <div class="runtime-saves" data-testid="runtime-saves" dir={lang === 'fa' ? 'rtl' : 'ltr'}>
      <div class="inventory-head">
        <strong>{saveCopy.runtimeTitle}</strong>
        <button
          type="button"
          class="dialogue-close"
          aria-label={saveCopy.runtimeClose}
          data-testid="runtime-save-close"
          onclick={() => {
            saveOpen = false;
          }}
        >
          <Icon name="close" size={14} />
        </button>
      </div>
      {#if saveMessage}
        <p
          class="save-message {saveMessageKind}"
          role="status"
          data-testid="runtime-save-message"
          data-kind={saveMessageKind}
        >
          {saveMessage}
        </p>
      {/if}
      {#if autosaveRaw}
        <div class="save-card autosave" data-testid="runtime-autosave-card">
          <span class="save-thumb">
            {#if autosaveMeta?.thumbnail}
              <img src={autosaveMeta.thumbnail} alt="" />
            {:else}
              <Icon name="clock" size={20} />
            {/if}
          </span>
          <span class="save-info">
            <strong>{saveCopy.runtimeCheckpoint}</strong>
            <em>{autosaveMeta?.sceneName || saveCopy.runtimeLegacy}</em>
            <small>{formatSaveTime(autosaveMeta?.timestampMs ?? 0)}</small>
          </span>
          <button
            type="button"
            class="save-action primary"
            data-testid="runtime-autosave-load"
            onclick={() => void loadAutosave()}
          >
            {saveCopy.runtimeLoad}
          </button>
        </div>
      {/if}
      {#each saveSlots as view (view.slot)}
        <div
          class="save-card {view.corrupt ? 'corrupt' : ''}"
          data-testid="runtime-save-slot-{view.slot}"
          data-empty={view.raw === null ? 'true' : 'false'}
          data-corrupt={view.corrupt ? 'true' : 'false'}
        >
          <span class="save-thumb">
            {#if view.meta?.thumbnail}
              <img src={view.meta.thumbnail} alt="" />
            {:else}
              <Icon name="assets" size={20} />
            {/if}
          </span>
          <span class="save-info">
            <strong>{saveCopy.runtimeSlots} {lang === 'fa' ? toFaDigits(view.slot) : view.slot}</strong>
            {#if view.corrupt}
              <em class="bad">{saveCopy.runtimeCorrupt}</em>
            {:else if view.meta}
              <em>{view.meta.sceneName || saveCopy.runtimeLegacy}</em>
              <small>
                {formatSaveTime(view.meta.timestampMs)}
                {#if view.meta.saveVersion === 1}
                  · {saveCopy.runtimeLegacy}
                {/if}
              </small>
            {:else}
              <em>{saveCopy.runtimeEmpty}</em>
            {/if}
          </span>
          <span class="save-actions">
            <button
              type="button"
              class="save-action primary"
              data-testid="runtime-save-slot-btn-{view.slot}"
              onclick={() => void saveToSlot(view.slot)}
            >
              {saveCopy.runtimeSave}
            </button>
            <button
              type="button"
              class="save-action"
              data-testid="runtime-load-slot-{view.slot}"
              disabled={view.raw === null}
              onclick={() => void loadFromSlot(view.slot)}
            >
              {saveCopy.runtimeLoad}
            </button>
            <button
              type="button"
              class="save-action"
              data-testid="runtime-export-slot-{view.slot}"
              disabled={view.raw === null}
              onclick={() => void exportSaveSlot(view.slot)}
            >
              {saveCopy.runtimeExport}
            </button>
          </span>
        </div>
      {/each}
      <label class="import-label">
        <span>{saveCopy.runtimeImport}</span>
        <input
          type="file"
          accept=".json,application/json"
          data-testid="runtime-import-input"
          onchange={importSaveFile}
        />
      </label>
    </div>
  {/if}

  {#if started && ready && mapOpen && levelMap}
    <div class="runtime-map" data-testid="runtime-level-map" dir={lang === 'fa' ? 'rtl' : 'ltr'}>
      <div class="inventory-head">
        <strong>{lang === 'fa' ? levelMap.titleFa : levelMap.titleEn}</strong>
        <button
          type="button"
          class="dialogue-close"
          aria-label={saveCopy.runtimeClose}
          data-testid="runtime-map-close"
          onclick={() => {
            mapOpen = false;
          }}
        >
          <Icon name="close" size={14} />
        </button>
      </div>
      <div class="level-grid">
        {#each levelMap.nodes as node, index (node.scene)}
          <button
            type="button"
            class="level-card {mapNodeUnlocked(node) ? 'open' : 'locked'}"
            data-testid="runtime-level-node-{index}"
            data-locked={mapNodeUnlocked(node) ? 'false' : 'true'}
            data-stars={String(mapNodeStars(node))}
            disabled={!mapNodeUnlocked(node)}
            onclick={() => openSceneFromMap(node.scene)}
          >
            <span class="level-art">
              <span class="level-num">{lang === 'fa' ? toFaDigits(index + 1) : index + 1}</span>
              {#if !mapNodeUnlocked(node)}
                <span class="level-lock"><Icon name="lock" size={15} /> {saveCopy.runtimeLocked}</span>
              {/if}
            </span>
            <span class="level-name">{lang === 'fa' ? node.titleFa : node.titleEn}</span>
            <span class="level-stars" aria-label={saveCopy.runtimeStars}>
              {#each [0, 1, 2] as star (star)}
                <span class="level-star {star < mapNodeStars(node) ? 'on' : ''}">
                  <Icon name="star" size={13} />
                </span>
              {/each}
            </span>
          </button>
        {/each}
      </div>
    </div>
  {/if}

  {#if started && ready && story.prompt && !story.dialogue}
    <button
      type="button"
      class="runtime-prompt"
      data-testid="runtime-interact"
      dir={lang === 'fa' ? 'rtl' : 'ltr'}
      onclick={interact}
    >
      <kbd>E</kbd>
      <span>{lang === 'fa' ? story.prompt.promptFa : story.prompt.promptEn}</span>
      <em>{storyCopy.runtimePromptKey}</em>
    </button>
  {/if}

  {#if started && ready && story.dialogue}
    <div
      class="runtime-dialogue"
      data-testid="runtime-dialogue"
      data-dialogue-node={story.dialogue.nodeId}
      dir={lang === 'fa' ? 'rtl' : 'ltr'}
    >
      <div class="dialogue-card">
        <div class="dialogue-head">
          <span class="dialogue-speaker">{story.dialogue.speaker}</span>
          <button
            type="button"
            class="dialogue-close"
            data-testid="runtime-dialogue-close"
            aria-label={storyCopy.runtimeDialogueClose}
            onclick={dialogueClose}
          >
            <Icon name="close" size={14} />
          </button>
        </div>
        <p
          class="dialogue-text"
          data-testid="runtime-dialogue-text"
          data-typed-complete={dialogueTypedDone ? 'true' : 'false'}
        >
          {dialogueShown}<span class="caret {dialogueTypedDone ? 'done' : ''}"></span>
        </p>
        {#if dialogueTypedDone}
          {#if story.dialogue.choices.length > 0}
            <div class="dialogue-choices">
              {#each story.dialogue.choices as choice (choice.index)}
                <button
                  type="button"
                  class="dialogue-choice"
                  data-testid="runtime-dialogue-choice-{choice.index}"
                  onclick={() => dialogueChoose(choice.index)}
                >
                  {lang === 'fa' ? choice.textFa : choice.textEn}
                </button>
              {/each}
            </div>
          {:else if story.dialogue.hasNext}
            <button
              type="button"
              class="dialogue-next"
              data-testid="runtime-dialogue-next"
              onclick={dialogueAdvance}
            >
              {storyCopy.runtimeDialogueNext}
              <span class="mirror"><Icon name="continue" size={14} /></span>
            </button>
          {:else}
            <button
              type="button"
              class="dialogue-next"
              data-testid="runtime-dialogue-next"
              onclick={dialogueClose}
            >
              {storyCopy.runtimeDialogueClose}
            </button>
          {/if}
        {/if}
      </div>
    </div>
  {/if}

  {#if started && ready && inventoryOpen}
    <div
      class="runtime-inventory"
      data-testid="runtime-inventory"
      dir={lang === 'fa' ? 'rtl' : 'ltr'}
    >
      <div class="inventory-head">
        <strong>{storyCopy.runtimeInventoryTitle}</strong>
        <button
          type="button"
          class="dialogue-close"
          aria-label={storyCopy.runtimeDialogueClose}
          onclick={() => {
            inventoryOpen = false;
          }}
        >
          <Icon name="close" size={14} />
        </button>
      </div>
      {#if ownedInventory.length === 0}
        <p class="inventory-empty">{storyCopy.gridEmpty}</p>
      {:else}
        <div class="runtime-inv-grid">
          {#each story.inventory as item (item.itemId)}
            <div
              class="runtime-inv-slot {item.count === 0 ? 'empty' : ''}"
              data-testid="runtime-inv-slot-{item.index}"
              data-item-count={item.count}
              data-equipped={item.equipped ? 'true' : 'false'}
            >
              <span class="inv-glyph kind-{item.kind}">
                <Icon name={itemIcon(item.kind)} size={22} />
              </span>
              <span class="inv-title">{lang === 'fa' ? item.nameFa : item.nameEn}</span>
              <span class="inv-count">×{item.count}</span>
              {#if item.usable}
                <button
                  type="button"
                  class="inv-action"
                  data-testid="runtime-item-use-{item.index}"
                  onclick={() => useItem(item.index)}
                >
                  {storyCopy.runtimeUse}
                </button>
              {:else if item.equippable}
                <button
                  type="button"
                  class="inv-action {item.equipped ? 'on' : ''}"
                  data-testid="runtime-item-equip-{item.index}"
                  onclick={() => equipItem(item.index)}
                >
                  {item.equipped ? storyCopy.runtimeEquipped : storyCopy.runtimeEquip}
                </button>
              {:else}
                <span class="inv-note">{storyCopy.kinds[item.kind]}</span>
              {/if}
            </div>
          {/each}
        </div>
      {/if}
    </div>
  {/if}

  {#if loading}
    <div class="runtime-loading" role="status" aria-live="polite" data-testid="runtime-loading">
      <div class="loading-card">
        <span class="loading-mark">Pixia</span>
        <span class="loading-text">{t.runtimeLoading}</span>
        <span class="loading-track" aria-hidden="true"><span class="loading-bar"></span></span>
      </div>
    </div>
  {:else if failed}
    <div class="runtime-loading" role="alert" data-testid="runtime-error">
      <div class="loading-card error">
        <span class="loading-text">{t.runtimeError}</span>
      </div>
    </div>
  {/if}

  {#if scriptLogs.length > 0}
    <div class="runtime-console" data-testid="runtime-console" dir={lang === 'fa' ? 'rtl' : 'ltr'}>
      <div class="console-head">
        <strong>{t.runtimeConsoleTitle}</strong>
        <button
          type="button"
          data-testid="runtime-console-clear"
          onclick={() => {
            scriptLogs = [];
          }}
        >
          {t.runtimeConsoleClear}
        </button>
      </div>
      {#each scriptLogs as entry, index (index)}
        <div class="console-line level-{entry.level}">
          <span class="console-tick">{entry.tick}</span>
          <span class="console-msg">{entry.message}</span>
        </div>
      {/each}
    </div>
  {/if}

  {#if scriptError}
    <div
      class="runtime-script-error"
      data-testid="runtime-script-error"
      role="alert"
      dir={lang === 'fa' ? 'rtl' : 'ltr'}
    >
      <div class="script-error-card">
        <span class="script-error-mark">Pixia</span>
        <strong>{t.runtimeScriptErrorTitle}</strong>
        {#if scriptError.behaviourName}
          <span class="script-error-where">{scriptError.behaviourName}</span>
        {/if}
        <code class="script-error-message">{scriptError.message}</code>
        {#if scriptError.line}
          <span class="script-error-line" data-testid="runtime-script-error-line">
            {t.runtimeScriptLine} {scriptError.line}:{scriptError.column ?? 1}
          </span>
        {/if}
        <p>{t.runtimeScriptErrorHint}</p>
        <button
          type="button"
          class="script-error-close"
          data-testid="script-error-close"
          onclick={() => {
            scriptError = null;
          }}
        >
          {lang === 'fa' ? 'باشه' : 'OK'}
        </button>
      </div>
    </div>
  {/if}

  {#if ready && watchOpen}
    <div class="runtime-watch" data-testid="runtime-watch" dir={lang === 'fa' ? 'rtl' : 'ltr'}>
      <div class="watch-head">
        <strong>{t.runtimeWatchTitle}</strong>
        <span>{t.runtimeWatchHint}</span>
      </div>
      {#if watchRows.length === 0}
        <p class="watch-empty">—</p>
      {:else}
        {#each watchRows as row (row.index)}
          <div class="watch-row" data-testid="watch-var-{row.index}">
            <span class="watch-name">{row.name}</span>
            <em>{row.type}</em>
            <strong>{row.text}</strong>
          </div>
        {/each}
      {/if}
    </div>
  {/if}

  {#if ready}
    <div
      class="runtime-overlay {overlayVisible ? 'show' : ''}"
      data-testid="runtime-overlay"
      dir="ltr"
      aria-hidden={!overlayVisible}
    >
      <span class="overlay-title">{t.runtimeOverlayTitle}</span>
      <span class="overlay-row">
        <span>{t.fpsLabel}</span>
        <strong>{stats ? stats.fps.toFixed(1) : '0'}</strong>
      </span>
      <span class="overlay-row">
        <span>{t.tickMsLabel}</span>
        <strong>{stats ? stats.tickMs.toFixed(3) : '0'}</strong>
      </span>
      <span class="overlay-row">
        <span>{t.drawCallsLabel}</span>
        <strong>{stats ? stats.drawCalls : 0}</strong>
      </span>
      <span class="overlay-row">
        <span>{t.tickLabel}</span>
        <strong>{stats ? stats.tickCount : 0}</strong>
      </span>
      <span class="overlay-row">
        <span>hash</span>
        <strong>{stats ? (stats.tickHash >>> 0).toString(16) : '0'}</strong>
      </span>
      <span class="overlay-row">
        <span>renderer</span>
        <strong data-testid="runtime-renderer">{rendererKind}</strong>
      </span>
      <button
        type="button"
        class="overlay-weak-btn"
        data-testid="runtime-weak-pc"
        aria-pressed={weakPc}
        onclick={() => {
          weakPc = !weakPc;
          runtimeRef?.setQuality(weakPc);
        }}
      >
        <Icon name="sparkle" size={14} />
        <span>{lang === 'fa' ? 'حالت کم (نمایش ضعیف)' : 'Weak-PC Low tier'}</span>
      </button>
    </div>
  {/if}
</div>

<style>
  .runtime-shell {
    position: fixed;
    inset: 0;
    z-index: 5;
    background: #0c0e14;
    overflow: hidden;
    user-select: none;
  }

  .runtime-canvas {
    display: block;
    width: 100%;
    height: 100%;
    image-rendering: pixelated;
  }

  .weak-badge {
    position: absolute;
    top: 54px;
    inset-inline-start: 12px;
    z-index: 6;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 5px 10px;
    border-radius: 999px;
    border: 1px solid rgb(143 227 255 / 0.45);
    background: rgb(16 30 46 / 0.86);
    color: #d9f3ff;
    font-size: 11px;
    font-weight: 700;
    pointer-events: none;
  }
  .runtime-minimap {
    position: absolute;
    bottom: 34px;
    inset-inline-end: 14px;
    z-index: 4;
    display: none;
    width: 144px;
    height: 94px;
    border: 1px solid rgb(255 255 255 / 0.16);
    border-radius: 10px;
    box-shadow: 0 8px 22px rgb(0 0 0 / 0.4);
    pointer-events: none;
  }

  .runtime-loading {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    background:
      radial-gradient(circle at 50% 42%, rgb(77 163 255 / 0.12), transparent 55%),
      #0c0e14;
    z-index: 2;
  }

  .loading-card {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    padding: 22px 28px;
    border: 1px solid var(--border);
    border-radius: 16px;
    background: rgb(29 32 41 / 0.92);
    box-shadow: var(--shadow-panel);
  }

  .loading-mark {
    font-family: 'Inter', 'Vazirmatn', sans-serif;
    font-weight: 800;
    font-size: 20px;
    color: var(--accent);
    letter-spacing: -0.02em;
  }

  .loading-text {
    font-size: 13px;
    color: var(--text);
  }

  .loading-track {
    width: 190px;
    height: 5px;
    border-radius: 999px;
    background: var(--surface-2);
    overflow: hidden;
  }

  .loading-bar {
    display: block;
    width: 42%;
    height: 100%;
    border-radius: inherit;
    background: linear-gradient(90deg, var(--info), var(--accent));
    animation: loading-slide 1.1s ease-in-out infinite;
  }

  @keyframes loading-slide {
    0% {
      transform: translateX(-110%);
    }
    100% {
      transform: translateX(260%);
    }
  }

  .runtime-overlay {
    position: absolute;
    top: 54px;
    inset-inline-start: 12px;
    z-index: 4;
    display: grid;
    gap: 4px;
    padding: 10px 12px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgb(20 22 29 / 0.88);
    color: var(--muted);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    opacity: 0;
    pointer-events: none;
    transition: opacity 140ms ease-out;
  }

  .runtime-overlay.show {
    opacity: 1;
  }

  .overlay-title {
    color: var(--accent);
    font-weight: 700;
    margin-bottom: 2px;
  }

  .overlay-row {
    display: flex;
    justify-content: space-between;
    gap: 18px;
  }

  .overlay-weak-btn {
    pointer-events: auto;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    margin-top: 4px;
    padding: 5px 9px;
    border-radius: 8px;
    border: 1px solid rgb(143 227 255 / 0.35);
    background: rgb(20 34 48 / 0.75);
    color: #d9f3ff;
    font: inherit;
    font-size: 11px;
    cursor: pointer;
  }
  .overlay-weak-btn[aria-pressed='true'] {
    border-color: var(--accent, #8fe3ff);
    background: rgb(38 78 104 / 0.85);
  }
  .overlay-row strong {
    color: var(--text);
    font-weight: 600;
  }

  @media (prefers-reduced-motion: reduce) {
    .loading-bar {
      animation: none;
    }
    .runtime-overlay {
      transition: none;
    }
  }


  .runtime-watch {
    position: absolute;
    top: 54px;
    inset-inline-end: 12px;
    z-index: 5;
    display: grid;
    gap: 4px;
    min-width: 190px;
    max-width: 300px;
    padding: 10px 12px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgb(20 22 29 / 0.92);
    color: var(--muted);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
  }
  .watch-head {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 10px;
    margin-bottom: 2px;
  }
  .watch-head strong {
    color: var(--accent);
  }
  .watch-head span {
    font-size: 10px;
  }
  .watch-row {
    display: grid;
    grid-template-columns: 1fr auto auto;
    gap: 6px;
    align-items: baseline;
  }
  .watch-name {
    color: var(--text);
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .watch-row em {
    font-style: normal;
    font-size: 10px;
    color: var(--muted);
  }
  .watch-row strong {
    color: #8fe3ff;
    max-width: 120px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .watch-empty {
    margin: 0;
    text-align: center;
  }
  .runtime-console {
    position: absolute;
    left: 12px;
    bottom: 12px;
    z-index: 6;
    display: grid;
    gap: 2px;
    width: min(360px, 46%);
    max-height: 170px;
    overflow: auto;
    padding: 8px 10px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgb(14 16 22 / 0.9);
    color: var(--muted);
    font-size: 11px;
    direction: ltr;
    text-align: left;
  }
  .console-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    color: var(--accent);
    margin-bottom: 2px;
  }
  .console-head button {
    border: 1px solid var(--border);
    background: transparent;
    color: var(--muted);
    border-radius: 6px;
    font: inherit;
    padding: 1px 7px;
    cursor: pointer;
  }
  .console-line {
    display: grid;
    grid-template-columns: 34px 1fr;
    gap: 6px;
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  }
  .console-tick {
    color: #6f7686;
    text-align: right;
  }
  .console-line.level-warn .console-msg {
    color: #ffd479;
  }
  .console-line.level-error .console-msg {
    color: #ff8f8f;
  }
  .runtime-script-error {
    position: absolute;
    inset: 0;
    z-index: 20;
    display: grid;
    place-items: center;
    padding: 24px;
    background: rgb(8 10 14 / 0.72);
    backdrop-filter: blur(3px);
  }
  .script-error-card {
    display: grid;
    gap: 8px;
    max-width: 440px;
    padding: 18px 20px;
    border-radius: 14px;
    border: 1px solid rgb(255 110 110 / 0.55);
    background: #171a22;
    color: var(--text, #e9ecf5);
    box-shadow: 0 18px 50px rgb(0 0 0 / 0.45);
    font-size: 13px;
  }
  .script-error-mark {
    color: #ff7b7b;
    font-weight: 700;
    font-size: 11px;
    letter-spacing: 0.05em;
  }
  .script-error-where {
    color: var(--muted, #98a0b3);
    font-size: 12px;
  }
  .script-error-message {
    display: block;
    padding: 8px 10px;
    border-radius: 8px;
    background: rgb(255 110 110 / 0.1);
    color: #ffb3b3;
    white-space: pre-wrap;
    word-break: break-word;
    direction: ltr;
    text-align: left;
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  }
  .script-error-line {
    color: #ffd479;
    font-weight: 600;
  }
  .script-error-card p {
    margin: 0;
    color: var(--muted, #98a0b3);
    line-height: 1.6;
  }
  .script-error-close {
    justify-self: end;
    border: 1px solid var(--border, #2c3040);
    background: var(--accent, #ffd166);
    color: #171a22;
    font-weight: 700;
    border-radius: 8px;
    padding: 6px 14px;
    cursor: pointer;
  }
  .runtime-quests {
    position: absolute;
    top: 58px;
    inset-inline-start: 16px;
    z-index: 26;
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-width: 270px;
    padding: 9px 11px;
    border-radius: 12px;
    background: rgb(14 17 26 / 0.84);
    border: 1px solid rgb(181 156 255 / 0.35);
    color: #eef0f8;
    font-size: 11.5px;
    line-height: 1.55;
    box-shadow: 0 10px 26px rgb(0 0 0 / 0.35);
    backdrop-filter: blur(8px);
  }
  .runtime-quests strong {
    color: #d5c8ff;
    font-size: 11px;
  }
  .quest-row {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .quest-name {
    font-weight: 700;
    color: #fff;
  }
  .quest-step {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    color: #c3c9da;
  }
  .quest-step.done {
    color: #9be8b4;
  }
  .quest-num {
    font-variant-numeric: tabular-nums;
    color: #ffd166;
  }
  .runtime-inventory-btn {
    position: absolute;
    top: 58px;
    inset-inline-end: 16px;
    z-index: 27;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 6px 10px;
    border-radius: 999px;
    border: 1px solid rgb(159 232 255 / 0.32);
    background: rgb(14 17 26 / 0.82);
    color: #d9f4ff;
    font: inherit;
    font-size: 11.5px;
    cursor: pointer;
    backdrop-filter: blur(8px);
  }
  .runtime-inventory-btn b {
    min-width: 18px;
    padding: 1px 5px;
    border-radius: 999px;
    background: rgb(95 208 255 / 0.22);
    color: #9fe8ff;
    font-size: 10px;
  }
  .runtime-prompt {
    position: absolute;
    left: 50%;
    bottom: 26px;
    transform: translateX(-50%);
    z-index: 28;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 9px 14px;
    border-radius: 999px;
    border: 1px solid rgb(255 209 102 / 0.55);
    background: rgb(18 21 29 / 0.92);
    color: #fff4d6;
    font: inherit;
    font-size: 13px;
    cursor: pointer;
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.42);
    animation: prompt-pop 1.6s ease-in-out infinite;
  }
  .runtime-prompt kbd {
    display: inline-grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border-radius: 7px;
    background: #ffd166;
    color: #171a22;
    font: 700 12px ui-monospace, SFMono-Regular, Menlo, monospace;
  }
  .runtime-prompt em {
    font-style: normal;
    color: #c3c9da;
    font-size: 11px;
  }
  .runtime-dialogue {
    position: absolute;
    left: 50%;
    bottom: 22px;
    transform: translateX(-50%);
    z-index: 35;
    width: min(620px, calc(100% - 48px));
  }
  .dialogue-card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 14px 16px;
    border-radius: 16px;
    background: linear-gradient(180deg, rgb(24 28 40 / 0.97), rgb(15 18 27 / 0.97));
    border: 1px solid rgb(181 156 255 / 0.42);
    color: #f0f2fa;
    box-shadow: 0 18px 50px rgb(0 0 0 / 0.5);
    font-size: 13.5px;
    line-height: 1.75;
  }
  .dialogue-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .dialogue-speaker {
    color: #c9b9ff;
    font-size: 11.5px;
    font-weight: 700;
  }
  .dialogue-close {
    display: inline-grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border-radius: 999px;
    border: 1px solid var(--border, #2c3040);
    background: transparent;
    color: #aab2c5;
    cursor: pointer;
  }
  .dialogue-text {
    margin: 0;
    min-height: 26px;
    white-space: pre-wrap;
  }
  .caret {
    display: inline-block;
    width: 2px;
    height: 1em;
    margin-inline-start: 2px;
    vertical-align: -2px;
    background: #c9b9ff;
    animation: caret-blink 0.9s steps(2) infinite;
  }
  .caret.done {
    display: none;
  }
  .dialogue-choices {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .dialogue-choice,
  .dialogue-next {
    display: inline-flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 8px 12px;
    border-radius: 10px;
    border: 1px solid rgb(181 156 255 / 0.35);
    background: rgb(181 156 255 / 0.12);
    color: #f0f2fa;
    font: inherit;
    font-size: 12.5px;
    cursor: pointer;
    text-align: start;
  }
  .dialogue-choice:hover,
  .dialogue-next:hover {
    background: rgb(181 156 255 / 0.22);
  }
  .dialogue-next {
    align-self: flex-end;
    background: rgb(255 209 102 / 0.16);
    border-color: rgb(255 209 102 / 0.45);
    color: #fff2cc;
  }
  .runtime-dialogue[dir='rtl'] .mirror {
    transform: scaleX(-1);
  }
  .runtime-inventory {
    position: absolute;
    top: 100px;
    inset-inline-end: 16px;
    z-index: 32;
    width: min(330px, calc(100% - 32px));
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px;
    border-radius: 16px;
    background: rgb(16 19 28 / 0.96);
    border: 1px solid rgb(159 232 255 / 0.35);
    color: #eef0f8;
    box-shadow: 0 18px 46px rgb(0 0 0 / 0.45);
  }
  .inventory-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    color: #ccefff;
    font-size: 12.5px;
  }
  .inventory-empty {
    margin: 0;
    color: #98a0b3;
    font-size: 11.5px;
  }
  .runtime-inv-grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 6px;
  }
  .runtime-inv-slot {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 3px;
    padding: 7px 4px;
    border-radius: 10px;
    border: 1px solid rgb(255 255 255 / 0.1);
    background: rgb(255 255 255 / 0.035);
    text-align: center;
    min-width: 0;
  }
  .runtime-inv-slot.empty {
    opacity: 0.35;
  }
  .inv-glyph {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: 9px;
    background: rgb(255 255 255 / 0.05);
  }
  .inv-glyph.kind-consumable {
    color: #ff9aa8;
  }
  .inv-glyph.kind-equip {
    color: #9fe8ff;
  }
  .inv-glyph.kind-key {
    color: #ffd166;
  }
  .inv-title {
    font-size: 9.5px;
    line-height: 1.25;
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .inv-count {
    font-size: 9px;
    color: #ffd166;
    font-variant-numeric: tabular-nums;
  }
  .inv-action {
    margin-top: 2px;
    padding: 3px 6px;
    border-radius: 7px;
    border: 1px solid rgb(181 156 255 / 0.35);
    background: rgb(181 156 255 / 0.14);
    color: #efe9ff;
    font: inherit;
    font-size: 9.5px;
    cursor: pointer;
  }
  .inv-action.on {
    background: rgb(155 232 180 / 0.18);
    border-color: rgb(155 232 180 / 0.45);
    color: #c9f7d8;
  }
  .inv-note {
    font-size: 8.5px;
    color: #98a0b3;
  }
  .runtime-tools {
    position: absolute;
    top: 92px;
    inset-inline-end: 16px;
    z-index: 27;
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 6px;
  }
  .runtime-tool-btn {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 6px 10px;
    border-radius: 999px;
    border: 1px solid rgb(255 209 102 / 0.32);
    background: rgb(14 17 26 / 0.82);
    color: #fff2cf;
    font: inherit;
    font-size: 11.5px;
    cursor: pointer;
    backdrop-filter: blur(8px);
  }
  .runtime-tool-btn[aria-pressed='true'] {
    border-color: rgb(255 209 102 / 0.7);
    background: rgb(46 38 18 / 0.92);
  }
  .runtime-saves,
  .runtime-map {
    position: absolute;
    top: 140px;
    inset-inline-end: 16px;
    z-index: 34;
    width: min(380px, calc(100% - 32px));
    max-height: calc(100% - 164px);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px;
    border-radius: 16px;
    background: rgb(16 19 28 / 0.97);
    border: 1px solid rgb(255 209 102 / 0.32);
    color: #eef0f8;
    box-shadow: 0 18px 46px rgb(0 0 0 / 0.5);
  }
  .save-message {
    margin: 0;
    padding: 7px 9px;
    border-radius: 9px;
    background: rgb(155 232 180 / 0.12);
    border: 1px solid rgb(155 232 180 / 0.3);
    color: #c9f7d8;
    font-size: 11px;
    line-height: 1.5;
  }
  .save-message.error {
    background: rgb(255 130 150 / 0.12);
    border-color: rgb(255 130 150 / 0.35);
    color: #ffd0d8;
  }
  .save-card {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 8px;
    border-radius: 11px;
    border: 1px solid rgb(255 255 255 / 0.1);
    background: rgb(255 255 255 / 0.035);
  }
  .save-card.corrupt {
    border-color: rgb(255 130 150 / 0.4);
  }
  .save-thumb {
    display: grid;
    place-items: center;
    width: 52px;
    height: 34px;
    flex: none;
    border-radius: 7px;
    overflow: hidden;
    background: linear-gradient(140deg, rgb(77 163 255 / 0.32), rgb(24 30 46 / 0.9));
    color: #cfe8ff;
  }
  .save-thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .save-info {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
    flex: 1;
  }
  .save-info strong {
    font-size: 11.5px;
  }
  .save-info em,
  .save-info small {
    font-style: normal;
    color: #98a0b3;
    font-size: 10px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .save-info em.bad {
    color: #ffb3c0;
  }
  .save-actions {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .save-action {
    padding: 4px 8px;
    border-radius: 8px;
    border: 1px solid rgb(255 255 255 / 0.14);
    background: rgb(255 255 255 / 0.06);
    color: #eef0f8;
    font: inherit;
    font-size: 10px;
    cursor: pointer;
    white-space: nowrap;
  }
  .save-action.primary {
    border-color: rgb(255 209 102 / 0.45);
    background: rgb(255 209 102 / 0.16);
    color: #fff1c7;
  }
  .save-action:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }
  .import-label {
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 6px 9px;
    border-radius: 9px;
    border: 1px dashed rgb(159 232 255 / 0.35);
    color: #bfeaff;
    font-size: 10.5px;
    cursor: pointer;
  }
  .import-label input {
    display: none;
  }
  .level-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
  }
  .level-card {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 7px;
    border-radius: 12px;
    border: 1px solid rgb(255 255 255 / 0.12);
    background: rgb(255 255 255 / 0.04);
    color: inherit;
    font: inherit;
    text-align: start;
    cursor: pointer;
  }
  .level-card.locked {
    opacity: 0.65;
    cursor: not-allowed;
  }
  .level-art {
    position: relative;
    display: grid;
    place-items: center;
    height: 52px;
    border-radius: 8px;
    background: linear-gradient(135deg, rgb(77 163 255 / 0.42), rgb(26 34 54 / 0.95));
    overflow: hidden;
  }
  .level-num {
    font-size: 19px;
    font-weight: 700;
    color: #eff6ff;
  }
  .level-lock {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    background: rgb(8 10 16 / 0.62);
    color: #ffd6dc;
    font-size: 10px;
  }
  .level-name {
    font-size: 11.5px;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .level-stars {
    display: flex;
    gap: 3px;
  }
  .level-star {
    color: rgb(255 255 255 / 0.2);
    display: inline-flex;
  }
  .level-star.on {
    color: #ffd24a;
  }
  @keyframes prompt-pop {
    0%,
    100% {
      transform: translateX(-50%) translateY(0);
    }
    50% {
      transform: translateX(-50%) translateY(-3px);
    }
  }
  @keyframes caret-blink {
    50% {
      opacity: 0;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .runtime-prompt,
    .caret {
      animation: none;
    }
  }
</style>
