<script lang="ts">
  import { onMount, untrack, type Component } from 'svelte';
  import Icon from './Icon.svelte';
  import Tutorial from './Tutorial.svelte';
  import HelpPanel from './HelpPanel.svelte';
  import EditorCanvas from './EditorCanvas.svelte';

  type LazyComp = Component<Record<string, unknown>>;
  import {
    COPY,
    type ChoiceId,
    type Lang,
    type RailSection,
    type ToolId,
  } from './i18n';
  import {
    coreApply,
    coreNewProject,
    coreNewTemplate,
    corePlaceEntity,
    coreRedo,
    coreUndo,
    coreUseProject,
    getLastCoreCallMs,
  } from './core';
  import { saveRecentProject, writeAutosave } from './storage';
  import { assetUrl, loadAssetImages, registerImportedAsset } from './assets';
  import { saveImportedAsset, type ImportEntry } from './storage';
  import { DEFAULT_SPRITE_SCALE, TILE_GRID, TILE_PALETTE } from './sceneConst';
  import { formatZoom } from './viewport';
  import type { RendererKind } from './renderer';
  import type {
    AssetDto,
    BodyDto,
    CameraSettingsDto,
    CameraTargetDto,
    ChangeEventDto,
    CommandDto,
    EntityDto,
    FieldValueDto,
    PlatformerMotorDto,
    ProjectDto,
    ConditionCatalogueEntryDto,
    SessionSnapshotDto,
    SoundEmitterDto,
    SpriteDto,
    TileLayerDto,
    TilePropertiesDto,
    TransformDto,
  } from './bridge';

  interface Props {
    lang: Lang;
    choice: ChoiceId;
    onToggleLang: () => void;
    onHome: () => void;
    initialProject?: ProjectDto | null;
    initialProjectId?: string | null;
    initialTemplate?: string | null;
    remix?: boolean;
  }

  let {
    lang,
    choice,
    onToggleLang,
    onHome,
    initialProject = null,
    initialProjectId = null,
    initialTemplate = null,
    remix = false,
  }: Props = $props();
  const t = $derived(COPY[lang].editor);

  interface EditorCanvasApi {
    zoomIn: () => void;
    zoomOut: () => void;
    resetView: () => void;
    clientToWorldPoint: (clientX: number, clientY: number) => { x: number; y: number };
    focusWorldPoint: (worldX: number, worldY: number) => void;
    captureScreenshot: () => string;
  }

  const RAIL_SECTIONS = [
    { id: 'scene', icon: 'scene' },
    { id: 'assets', icon: 'assets' },
    { id: 'animation', icon: 'animation' },
    { id: 'ui', icon: 'ui' },
    { id: 'behaviour', icon: 'behaviour' },
    { id: 'sound', icon: 'sound' },
    { id: 'effects', icon: 'effects' },
    { id: 'enemies', icon: 'enemies' },
    { id: 'story', icon: 'story' },
    { id: 'mobile', icon: 'mobile' },
    { id: 'locale', icon: 'globe' },
    { id: 'ai', icon: 'ai' },
  ] as const satisfies ReadonlyArray<{
    id: RailSection;
    icon: 'scene' | 'assets' | 'animation' | 'ui' | 'behaviour' | 'sound' | 'effects' | 'enemies' | 'story' | 'mobile' | 'globe' | 'ai';
  }>;

  type ToolIcon = 'cursor' | 'brush' | 'bucket' | 'rect' | 'eraser' | 'eyedropper';
  const TOOLS: ReadonlyArray<{ id: ToolId; icon: ToolIcon; testId: string }> = [
    { id: 'select', icon: 'cursor', testId: 'tool-select' },
    { id: 'brush', icon: 'brush', testId: 'tool-brush' },
    { id: 'fill', icon: 'bucket', testId: 'tool-fill' },
    { id: 'rect', icon: 'rect', testId: 'tool-rect' },
    { id: 'eraser', icon: 'eraser', testId: 'tool-eraser' },
    { id: 'eyedropper', icon: 'eyedropper', testId: 'tool-eyedropper' },
  ];

  type MotorField =
    | 'moveSpeed'
    | 'jumpPower'
    | 'coyoteTime'
    | 'jumpBuffer'
    | 'maxFall'
    | 'gravity'
    | 'fallMultiplier'
    | 'apexHang';

  const MOTOR_SLIDERS: ReadonlyArray<{
    field: MotorField;
    min: number;
    max: number;
    step: number;
  }> = [
    { field: 'moveSpeed', min: 0, max: 600, step: 10 },
    { field: 'jumpPower', min: 0, max: 900, step: 10 },
    { field: 'coyoteTime', min: 0, max: 0.3, step: 0.01 },
    { field: 'jumpBuffer', min: 0, max: 0.3, step: 0.01 },
    { field: 'maxFall', min: 100, max: 1600, step: 10 },
    { field: 'gravity', min: 200, max: 4000, step: 50 },
    { field: 'fallMultiplier', min: 1, max: 3, step: 0.05 },
    { field: 'apexHang', min: 0.1, max: 1, step: 0.05 },
  ];

  const DEFAULT_MOTOR: PlatformerMotorDto = {
    type: 'platformerMotor',
    moveSpeed: 180,
    jumpPower: 420,
    coyoteTime: 0.1,
    jumpBuffer: 0.12,
    maxFall: 900,
    gravity: 1800,
    fallMultiplier: 1.6,
    apexHang: 0.5,
    apexThreshold: 60,
    groundAccel: 4000,
    airAccel: 2600,
    friction: 2600,
    wallJumpPower: 380,
    wallSlideSpeed: 90,
    dashSpeed: 460,
    dashTicks: 10,
    dashCooldown: 48,
  };

  const DEFAULT_BODY: BodyDto = {
    type: 'body',
    kind: 'dynamic',
    shape: 'aabb',
    width: 32,
    height: 32,
    offsetX: 0,
    offsetY: 0,
    layer: 1,
    mask: 4294967295,
    trigger: false,
  };

  let canvasApi = $state<EditorCanvasApi | null>(null);
  let activePanel = $state<RailSection | null>(null);
  let tutorialOpen = $state(false);
  let helpOpen = $state(false);
  let waypointEditing = $state(false);
  let lastPanel = $state<RailSection>('scene');
  let zoom = $state(1);
  let gridVisible = $state(true);
  let rendererKind = $state<RendererKind>('canvas2d');
  let loadedName = $state('');
  let toast = $state('');
  let exportOpen = $state(false);
  let importOpen = $state(false);
  let pixelOpen = $state(false);
  let ExportDialogComp = $state<LazyComp | null>(null);
  let AgentPanelComp = $state<LazyComp | null>(null);
  let AssetImportDialogComp = $state<LazyComp | null>(null);
  let AnimationPanelComp = $state<LazyComp | null>(null);
  let SoundPanelComp = $state<LazyComp | null>(null);
  let UiPanelComp = $state<LazyComp | null>(null);
  let StoryPanelComp = $state<LazyComp | null>(null);
  let EffectsPanelComp = $state<LazyComp | null>(null);
  let MobilePanelComp = $state<LazyComp | null>(null);
  let LocalePanelComp = $state<LazyComp | null>(null);
  let BehaviourPanelComp = $state<LazyComp | null>(null);
  let EnemyPanelComp = $state<LazyComp | null>(null);
  let PixelEditorComp = $state<LazyComp | null>(null);
  let RuntimePreviewComp = $state<LazyComp | null>(null);
  let importSeedFiles = $state<File[]>([]);
  let assetSearch = $state('');
  let assetCategory = $state<'all' | 'characters' | 'items' | 'scenery' | 'imported'>('all');
  let assetStyle = $state<'all' | 'pixel' | 'smooth'>('all');
  let importedToastCount = $state(0);
  let agentCursor = $state<{
    x: number;
    y: number;
    visible: boolean;
    nonce: number;
  } | null>(null);

  let currentProjectId = untrack(
    () =>
      initialProjectId ??
      `p-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 6)}`,
  );
  let validationWarnings = $state<string[]>([]);
  let conditionCatalogue = $state<ConditionCatalogueEntryDto[]>([]);
  let animationPreview = $state<{
    url: string;
    frames: number;
    frame: number;
    prevFrame: number | null;
    onion: boolean;
    anchorEntityId: number | null;
  } | null>(null);
  let blob47Table = $state<number[]>([]);
  let sceneTab = $state<'layer' | 'properties' | 'autotile' | 'camera'>('layer');
  let autotileMask = $state(5);
  let autosaveCount = $state(0);
  let autosavePending = $state(false);
  let autosaveAt = $state(0);
  let autosaveVersion = 0;
  let autosaveSavedVersion = 0;
  let autosaveTimer: ReturnType<typeof setTimeout> | undefined;
  let autosaveInterval: ReturnType<typeof setInterval> | undefined;
  let autosaveRunning = false;

  function scheduleAutosave(): void {
    autosaveVersion += 1;
    autosavePending = true;
    if (autosaveTimer) clearTimeout(autosaveTimer);
    autosaveTimer = setTimeout(() => {
      void runAutosave();
    }, 600);
  }

  async function runAutosave(): Promise<void> {
    if (!project || autosaveRunning) return;
    const versionAtStart = autosaveVersion;
    const snapshotProject = project;
    autosaveRunning = true;
    try {
      const at = await writeAutosave(snapshotProject, currentProjectId);
      autosaveAt = at;
      autosaveCount += 1;
      autosaveSavedVersion = versionAtStart;
      if (autosaveVersion === versionAtStart) {
        autosavePending = false;
      } else if (autosaveTimer) {
        clearTimeout(autosaveTimer);
        autosaveTimer = setTimeout(() => {
          void runAutosave();
        }, 600);
      }
    } catch {
      autosavePending = false;
    } finally {
      autosaveRunning = false;
    }
  }
  let toastTimer: ReturnType<typeof setTimeout> | undefined;
  let pulseTimer: ReturnType<typeof setTimeout> | undefined;

  let project = $state<ProjectDto | null>(null);
  let events = $state<ChangeEventDto[]>([]);
  let images = $state<ReadonlyMap<string, HTMLImageElement>>(new Map());
  let canUndo = $state(false);
  let canRedo = $state(false);
  let undoDepth = $state(0);
  let redoDepth = $state(0);
  let lastCommandMs = $state(0);
  let undoLabelFa = $state<string | null>(null);
  let undoLabelEn = $state<string | null>(null);
  let redoLabelFa = $state<string | null>(null);
  let redoLabelEn = $state<string | null>(null);
  let projectReady = $state(false);
  let playing = $state(false);

  let tool = $state<ToolId>('select');
  let activeLayerId = $state<number | null>(null);
  let activeTile = $state(1);
  let snapEnabled = $state(true);
  let selection = $state<number[]>([]);
  let placePulse = $state<{
    x: number;
    y: number;
    width: number;
    height: number;
    nonce: number;
  } | null>(null);
  let pulseNonce = 0;

  interface AssetDrag {
    asset: AssetDto;
    startX: number;
    startY: number;
    x: number;
    y: number;
    over: boolean;
  }
  let assetDrag = $state<AssetDrag | null>(null);
  let suppressAssetClick = false;
  let loadedAssetKey = '';

  const displayName = $derived(
    loadedName ||
      project?.name ||
      (choice === 'template' ? t.templateName : t.emptyName),
  );
  const activeScene = $derived(project?.scenes[0] ?? null);
  const layers = $derived(
    activeScene
      ? activeScene.layers.filter((layer) =>
          ['ground', 'decoration', 'collision', 'foreground'].includes(layer.kind),
        )
      : [],
  );
  const activeLayer = $derived<TileLayerDto | null>(
    activeScene?.layers.find((layer) => layer.id === activeLayerId) ??
      activeScene?.layers[0] ??
      null,
  );

  const DEFAULT_TILE_PROPERTIES: Record<number, TilePropertiesDto> = {
    0: {
      solid: false,
      oneWay: false,
      slope: 'none',
      hazard: false,
      trigger: false,
      ladder: false,
      ice: false,
      conveyor: 0,
    },
    1: {
      solid: true,
      oneWay: false,
      slope: 'none',
      hazard: false,
      trigger: false,
      ladder: false,
      ice: false,
      conveyor: 0,
    },
    2: {
      solid: false,
      oneWay: false,
      slope: 'none',
      hazard: true,
      trigger: false,
      ladder: false,
      ice: false,
      conveyor: 0,
    },
    3: {
      solid: false,
      oneWay: false,
      slope: 'none',
      hazard: false,
      trigger: true,
      ladder: false,
      ice: false,
      conveyor: 0,
    },
    4: {
      solid: false,
      oneWay: true,
      slope: 'none',
      hazard: false,
      trigger: false,
      ladder: false,
      ice: false,
      conveyor: 0,
    },
  };

  const DEFAULT_CAMERA: CameraSettingsDto = {
    follow: true,
    stiffness: 6,
    lookahead: 80,
    deadzoneX: 0.1,
    deadzoneY: 0.08,
    bounds: true,
    zoom: 1,
    pixelPerfect: true,
    shakeDecay: 1.8,
    zoomZones: [],
  };

  const sceneCamera = $derived.by<CameraSettingsDto>(() => ({
    ...DEFAULT_CAMERA,
    ...(activeScene?.camera ?? {}),
    zoomZones: activeScene?.camera?.zoomZones ?? [],
  }));

  function applyCamera(patch: Partial<CameraSettingsDto>): void {
    if (!activeScene) return;
    const next: CameraSettingsDto = {
      ...sceneCamera,
      ...patch,
      zoomZones: patch.zoomZones ?? sceneCamera.zoomZones ?? [],
    };
    void applyCommands(
      [{ type: 'setSceneCamera', scene: activeScene.id, camera: next }],
      'تنظیم دوربین',
      'Camera settings',
    );
  }

  function addZoomZone(): void {
    const zones = [...(sceneCamera.zoomZones ?? []), { x: 0, y: 0, width: 240, height: 540, zoom: 1.2 }];
    applyCamera({ zoomZones: zones });
  }

  function updateZoomZone(index: number, patch: Partial<{ x: number; y: number; width: number; height: number; zoom: number }>): void {
    const zones = (sceneCamera.zoomZones ?? []).map((zone, i) => (i === index ? { ...zone, ...patch } : zone));
    applyCamera({ zoomZones: zones });
  }

  function removeZoomZone(index: number): void {
    applyCamera({ zoomZones: (sceneCamera.zoomZones ?? []).filter((_, i) => i !== index) });
  }

  const activeTileProps = $derived.by<TilePropertiesDto>(() => {
    const override = project?.tileProperties?.find((entry) => entry.tile === activeTile)?.properties;
    if (override) return override;
    return DEFAULT_TILE_PROPERTIES[activeTile] ?? { ...DEFAULT_TILE_PROPERTIES[1]! };
  });

  const autotileVariantIndex = $derived.by(() => {
    const mode = activeLayer?.autotile ?? 'none';
    if (mode === 'none') return 0;
    if (mode === 'full256') return autotileMask & 0xff;
    return blob47Table[autotileMask] ?? 0;
  });

  const blob47Masks = $derived.by(() => {
    const masks = new Array<number>(47).fill(0);
    const seen = new Set<number>();
    for (let mask = 0; mask < 256; mask += 1) {
      const variant = blob47Table[mask] ?? 0;
      if (variant < 47 && !seen.has(variant)) {
        seen.add(variant);
        masks[variant] = mask;
      }
    }
    return masks;
  });

  const TILE_PROP_KEYS = ['solid', 'oneWay', 'hazard', 'trigger', 'ladder', 'ice'] as const;

  const AUTOTILE_BITS: ReadonlyArray<{ bit: number; label: string }> = [
    { bit: 128, label: 'NW' },
    { bit: 1, label: 'N' },
    { bit: 2, label: 'NE' },
    { bit: 64, label: 'W' },
    { bit: 0, label: '·' },
    { bit: 4, label: 'E' },
    { bit: 32, label: 'SW' },
    { bit: 16, label: 'S' },
    { bit: 8, label: 'SE' },
  ];

  function maskRects(mask: number): Array<{ x: number; y: number; w: number; h: number }> {
    const rects = [{ x: 3, y: 3, w: 3, h: 3 }];
    if (mask & 1) rects.push({ x: 3.5, y: 0.5, w: 2, h: 3 });
    if (mask & 4) rects.push({ x: 5.5, y: 3.5, w: 3, h: 2 });
    if (mask & 16) rects.push({ x: 3.5, y: 5.5, w: 2, h: 3 });
    if (mask & 64) rects.push({ x: 0.5, y: 3.5, w: 3, h: 2 });
    if ((mask & 1) && (mask & 4)) rects.push({ x: 5.5, y: 0.5, w: 3, h: 3 });
    if ((mask & 4) && (mask & 16)) rects.push({ x: 5.5, y: 5.5, w: 3, h: 3 });
    if ((mask & 16) && (mask & 64)) rects.push({ x: 0.5, y: 5.5, w: 3, h: 3 });
    if ((mask & 64) && (mask & 1)) rects.push({ x: 0.5, y: 0.5, w: 3, h: 3 });
    return rects;
  }

  function applyLayerSettings(patch: Partial<{
    opacity: number;
    locked: boolean;
    parallaxX: number;
    parallaxY: number;
    autotile: 'none' | 'full256' | 'blob47';
  }>): void {
    if (!activeScene || !activeLayer) return;
    const next = {
      opacity: activeLayer.opacity ?? 1,
      locked: activeLayer.locked ?? false,
      parallaxX: activeLayer.parallaxX ?? 1,
      parallaxY: activeLayer.parallaxY ?? 1,
      autotile: activeLayer.autotile ?? 'none',
      ...patch,
    };
    if (
      next.opacity === (activeLayer.opacity ?? 1) &&
      next.locked === (activeLayer.locked ?? false) &&
      next.parallaxX === (activeLayer.parallaxX ?? 1) &&
      next.parallaxY === (activeLayer.parallaxY ?? 1) &&
      next.autotile === (activeLayer.autotile ?? 'none')
    ) {
      return;
    }
    void applyCommands(
      [
        {
          type: 'setLayerSettings',
          scene: activeScene.id,
          layer: activeLayer.id,
          opacity: next.opacity,
          locked: next.locked,
          parallaxX: next.parallaxX,
          parallaxY: next.parallaxY,
          autotile: next.autotile,
        },
      ],
      'تنظیمات لایه',
      'Layer settings',
    );
  }

  function applyTileProperties(patch: Partial<TilePropertiesDto>, reset = false): void {
    if (!project) return;
    const next: TilePropertiesDto | null = reset
      ? null
      : { ...activeTileProps, ...patch };
    if (!reset && next) {
      const same =
        next.solid === activeTileProps.solid &&
        next.oneWay === activeTileProps.oneWay &&
        next.slope === activeTileProps.slope &&
        next.hazard === activeTileProps.hazard &&
        next.trigger === activeTileProps.trigger &&
        next.ladder === activeTileProps.ladder &&
        next.ice === activeTileProps.ice &&
        next.conveyor === activeTileProps.conveyor;
      if (same) return;
      next.conveyor = Math.max(-500, Math.min(500, next.conveyor));
    }
    void applyCommands(
      [{ type: 'setTileProperties', tile: activeTile, properties: next }],
      `ویژگی کاشی ${activeTile}`,
      `Tile ${activeTile} properties`,
    );
  }

  function toggleAutotileBit(bit: number): void {
    if (bit === 0) return;
    autotileMask = (autotileMask ^ bit) & 0xff;
  }

  const spriteAssets = $derived(
    project
      ? project.assets.filter(
          (asset) => asset.kind === 'sprite' || asset.kind === 'tileset',
        )
      : [],
  );
  const filteredSpriteAssets = $derived.by(() => {
    const query = assetSearch.trim().toLowerCase();
    return spriteAssets.filter((asset) => {
      if (query && !asset.name.toLowerCase().includes(query)) return false;
      const imported = asset.source === 'user' || asset.path.startsWith('assets/imported/');
      const category = imported
        ? 'imported'
        : /hero|slime/i.test(asset.name)
          ? 'characters'
          : /coin|sparkle|gem|heart/i.test(asset.name)
            ? 'items'
            : 'scenery';
      if (assetCategory !== 'all' && assetCategory !== category) return false;
      const style = imported ? 'smooth' : 'pixel';
      if (assetStyle !== 'all' && assetStyle !== style) return false;
      return true;
    });
  });
  const categoryChips = $derived(
    [
      { id: 'all', label: t.assetsUi.catAll },
      { id: 'characters', label: t.assetsUi.catCharacters },
      { id: 'items', label: t.assetsUi.catItems },
      { id: 'scenery', label: t.assetsUi.catScenery },
      { id: 'imported', label: t.assetsUi.catImported },
    ] as const,
  );
  const styleChips = $derived(
    [
      { id: 'all', label: t.assetsUi.styleAll },
      { id: 'pixel', label: t.assetsUi.stylePixel },
      { id: 'smooth', label: t.assetsUi.styleSmooth },
    ] as const,
  );

  const selectedEntity = $derived<EntityDto | null>(
    selection.length === 1 && activeScene
      ? (activeScene.entities.find((entity) => entity.id === selection[0]) ?? null)
      : null,
  );
  const selectedEntityAny = $derived<EntityDto | null>(
    selection.length === 1 && project
      ? (project.scenes
          .flatMap((scene) => scene.entities)
          .find((entity) => entity.id === selection[0]) ?? null)
      : null,
  );
  const selectedTransform = $derived<TransformDto | null>(
    selectedEntity
      ? (selectedEntity.components.find(
          (component): component is TransformDto => component.type === 'transform',
        ) ?? null)
      : null,
  );
  const selectedSprite = $derived<SpriteDto | null>(
    selectedEntity
      ? (selectedEntity.components.find(
          (component): component is SpriteDto => component.type === 'sprite',
        ) ?? null)
      : null,
  );
  const selectedMotor = $derived<PlatformerMotorDto | null>(
    selectedEntity
      ? (selectedEntity.components.find(
          (component): component is PlatformerMotorDto =>
            component.type === 'platformerMotor',
        ) ?? null)
      : null,
  );
  const selectedBody = $derived<BodyDto | null>(
    selectedEntity
      ? (selectedEntity.components.find(
          (component): component is BodyDto => component.type === 'body',
        ) ?? null)
      : null,
  );
  const selectedCameraTarget = $derived<CameraTargetDto | null>(
    selectedEntity
      ? (selectedEntity.components.find(
          (component): component is CameraTargetDto => component.type === 'cameraTarget',
        ) ?? null)
      : null,
  );
  const selectedSoundEmitter = $derived<SoundEmitterDto | null>(
    selectedEntity
      ? (selectedEntity.components.find(
          (component): component is SoundEmitterDto => component.type === 'soundEmitter',
        ) ?? null)
      : null,
  );
  const selectedAssetUrl = $derived.by(() => {
    if (!selectedSprite || !project || selectedSprite.asset === null) return undefined;
    const asset = project.assets.find((item) => item.id === selectedSprite.asset);
    return asset ? assetUrl(asset.path) : undefined;
  });

  $effect(() => {
    if (activePanel && lastPanel !== activePanel) {
      lastPanel = activePanel;
    }
  });

  $effect(() => {
    if (playing && !RuntimePreviewComp) {
      void import('./RuntimePreview.svelte').then((module) => {
        RuntimePreviewComp = module.default as unknown as LazyComp;
      });
    }
  });

  $effect(() => {
    if (lastPanel === 'animation' && !AnimationPanelComp) {
      void import('./AnimationPanel.svelte').then((module) => {
        AnimationPanelComp = module.default as unknown as LazyComp;
      });
    }
    if (lastPanel === 'ai' && !AgentPanelComp) {
      void import('./AgentPanel.svelte').then((module) => {
        AgentPanelComp = module.default as unknown as LazyComp;
      });
    }
    if (lastPanel === 'sound' && !SoundPanelComp) {
      void import('./SoundPanel.svelte').then((module) => {
        SoundPanelComp = module.default as unknown as LazyComp;
      });
    }
    if (lastPanel === 'ui' && !UiPanelComp) {
      void import('./UiPanel.svelte').then((module) => {
        UiPanelComp = module.default as unknown as LazyComp;
      });
    }
    if (lastPanel === 'story' && !StoryPanelComp) {
      void import('./StoryPanel.svelte').then((module) => {
        StoryPanelComp = module.default as unknown as LazyComp;
      });
    }
    if (lastPanel === 'effects' && !EffectsPanelComp) {
      void import('./EffectsPanel.svelte').then((module) => {
        EffectsPanelComp = module.default as unknown as LazyComp;
      });
    }
    if (lastPanel === 'mobile' && !MobilePanelComp) {
      void import('./MobilePanel.svelte').then((module) => {
        MobilePanelComp = module.default as unknown as LazyComp;
      });
    }
    if (lastPanel === 'locale' && !LocalePanelComp) {
      void import('./LocalePanel.svelte').then((module) => {
        LocalePanelComp = module.default as unknown as LazyComp;
      });
    }
    if (lastPanel === 'behaviour' && !BehaviourPanelComp) {
      void import('./BehaviourPanel.svelte').then((module) => {
        BehaviourPanelComp = module.default as unknown as LazyComp;
      });
    }
    if (lastPanel === 'enemies' && !EnemyPanelComp) {
      void import('./EnemyPanel.svelte').then((module) => {
        EnemyPanelComp = module.default as unknown as LazyComp;
      });
    }
  });

  function showToast(message: string): void {
    toast = message;
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      toast = '';
    }, 2600);
  }

  function togglePanel(section: RailSection): void {
    activePanel = activePanel === section ? null : section;
  }

  function cmdPair(key: 'cmdMove' | 'cmdDelete' | 'cmdPaint' | 'cmdErase' | 'cmdFill' | 'cmdPlace' | 'cmdResize' | 'cmdRotate'): [string, string] {
    return [COPY.fa.editor[key], COPY.en.editor[key]];
  }

  function syncSnapshot(snap: SessionSnapshotDto): void {
    project = snap.project;
    events = snap.events;
    canUndo = snap.canUndo;
    canRedo = snap.canRedo;
    undoDepth = snap.undoDepth;
    redoDepth = snap.redoDepth;
    undoLabelFa = snap.undoLabelFa;
    undoLabelEn = snap.undoLabelEn;
    redoLabelFa = snap.redoLabelFa;
    redoLabelEn = snap.redoLabelEn;
    loadedName = snap.project.name;
    validationWarnings = snap.warnings ?? [];
    conditionCatalogue = snap.conditions ?? [];
    blob47Table = snap.blob47Table ?? [];
    projectReady = true;

    const scene = snap.project.scenes[0];
    const entityIds = new Set(
      snap.project.scenes.flatMap((item) => item.entities.map((entity) => entity.id)),
    );
    selection = selection.filter((id) => entityIds.has(id));
    if (
      activeLayerId === null ||
      !scene?.layers.some((layer) => layer.id === activeLayerId)
    ) {
      activeLayerId = scene?.layers[0]?.id ?? null;
    }
    const key = snap.project.assets
      .map((asset) => `${asset.id}:${asset.path}`)
      .join('|');
    if (key !== loadedAssetKey) {
      loadedAssetKey = key;
      const paths = snap.project.assets.map((asset) => asset.path);
      void loadAssetImages(paths).then((map) => {
        images = map;
      });
    }
  }

  function handleFailure(): void {
    showToast(t.commandFailed);
  }

  async function applyCommands(
    commands: CommandDto[],
    labelFa: string,
    labelEn: string,
  ): Promise<void> {
    if (commands.length === 0) return;
    try {
      const snap = await coreApply(commands, {
        actor: 'user',
        labelFa,
        labelEn,
      });
      lastCommandMs = getLastCoreCallMs();
      syncSnapshot(snap);
      scheduleAutosave();
    } catch {
      handleFailure();
    }
  }

  async function applyAgentCommands(
    commands: CommandDto[],
    labelFa: string,
    labelEn: string,
  ): Promise<ProjectDto> {
    const snap = await coreApply(commands, {
      actor: 'ai',
      labelFa,
      labelEn,
    });
    lastCommandMs = getLastCoreCallMs();
    syncSnapshot(snap);
    scheduleAutosave();
    return snap.project;
  }

  async function triggerUndo(): Promise<void> {
    if (!canUndo) {
      showToast(t.nothingToUndo);
      return;
    }
    try {
      syncSnapshot(await coreUndo());
      scheduleAutosave();
      showToast(t.undoDone);
    } catch {
      handleFailure();
    }
  }

  async function triggerRedo(): Promise<void> {
    if (!canRedo) {
      showToast(t.nothingToRedo);
      return;
    }
    try {
      syncSnapshot(await coreRedo());
      scheduleAutosave();
      showToast(t.redoDone);
    } catch {
      handleFailure();
    }
  }

  async function openAssetImport(files: File[] = []): Promise<void> {
    if (!AssetImportDialogComp) {
      const module = await import('./AssetImportDialog.svelte');
      AssetImportDialogComp = module.default as unknown as LazyComp;
    }
    importSeedFiles = files;
    importOpen = true;
  }

  async function openPixelEditor(): Promise<void> {
    if (!PixelEditorComp) {
      const module = await import('./PixelEditor.svelte');
      PixelEditorComp = module.default as unknown as LazyComp;
    }
    pixelOpen = true;
  }

  async function openExportDialog(): Promise<void> {
    if (!ExportDialogComp) {
      const module = await import('./ExportDialog.svelte');
      ExportDialogComp = module.default as unknown as LazyComp;
    }
    exportOpen = true;
  }

  async function applyImportedAssets(entries: ImportEntry[]): Promise<number> {
    if (!project || entries.length === 0) return 0;
    const usedPaths = new Set(project.assets.map((asset) => asset.path));
    const usedNames = new Set(project.assets.map((asset) => asset.name));
    let nextId = project.nextId;
    const commands: CommandDto[] = [];
    for (const entry of entries) {
      const path = `assets/imported/${entry.sha256.slice(0, 16)}.png`;
      if (usedPaths.has(path)) continue;
      let name = entry.name.trim() || 'Imported Sprite';
      if (usedNames.has(name)) {
        let suffix = 2;
        while (usedNames.has(`${name} ${suffix}`)) suffix += 1;
        name = `${name} ${suffix}`;
      }
      usedPaths.add(path);
      usedNames.add(name);
      registerImportedAsset(path, entry.pngBase64);
      saveImportedAsset(path, entry.pngBase64);
      commands.push({
        type: 'addAsset',
        asset: {
          id: nextId,
          name,
          kind: 'sprite',
          path,
          source: 'user',
          licence: 'user',
          frames: entry.frames ?? 1,
        },
      });
      nextId += 1;
    }
    if (commands.length === 0) return 0;
    try {
      const snap = await coreApply(commands, {
        actor: 'user',
        labelFa: `آوردن ${commands.length} تصویر`,
        labelEn: `Import ${commands.length} images`,
      });
      lastCommandMs = getLastCoreCallMs();
      syncSnapshot(snap);
      scheduleAutosave();
      importedToastCount = commands.length;
      showToast(t.assetsUi.importDone.replace('{n}', String(commands.length)));
      return commands.length;
    } catch {
      handleFailure();
      return 0;
    }
  }

  function triggerPlay(): void {
    if (playing) {
      playing = false;
      return;
    }
    if (!project) return;
    if (assetDrag) assetDrag = null;
    activePanel = null;
    playing = true;
  }

  function triggerExport(): void {
    if (!project) return;
    if (assetDrag) assetDrag = null;
    if (playing) playing = false;
    activePanel = null;
    void openExportDialog();
  }

  let saving = false;
  async function triggerSave(): Promise<void> {
    if (!project || saving) return;
    saving = true;
    try {
      const shot = canvasApi?.captureScreenshot() ?? '';
      await saveRecentProject(currentProjectId, project.name, project, undefined, shot);
      autosavePending = false;
      autosaveSavedVersion = autosaveVersion;
      autosaveAt = Date.now();
      showToast(t.savedToast);
    } catch {
      showToast(t.saveFailed);
    } finally {
      saving = false;
    }
  }

  async function importProject(imported: ProjectDto): Promise<void> {
    const snap = await coreUseProject(imported);
    selection = [];
    syncSnapshot(snap);
    scheduleAutosave();
  }

  function triggerSaveKey(): void {
    void triggerSave();
  }

  function deleteSelected(): void {
    if (!activeScene || selection.length === 0) return;
    const selectedIds = new Set(selection);
    const commands: CommandDto[] = [];
    for (const machine of project?.stateMachines ?? []) {
      if (machine.owner !== null && selectedIds.has(machine.owner)) {
        commands.push({
          type: 'removeStateMachine',
          machine: JSON.parse(JSON.stringify(machine)) as typeof machine,
          restoreNextId: project?.nextId,
        });
      }
    }
    for (const entity of selection) {
      commands.push({
        type: 'deleteEntity',
        scene: activeScene.id,
        entity,
      });
    }
    const pair = cmdPair('cmdDelete');
    void applyCommands(commands, pair[0], pair[1]);
  }

  function nudgeSelection(dx: number, dy: number): void {
    if (!activeScene || selection.length === 0) return;
    const commands: CommandDto[] = [];
    for (const entity of activeScene.entities) {
      if (!selection.includes(entity.id)) continue;
      const transform = entity.components.find(
        (component): component is TransformDto => component.type === 'transform',
      );
      if (!transform) continue;
      commands.push({
        type: 'moveEntity',
        entity: entity.id,
        x: transform.x + dx,
        y: transform.y + dy,
      });
    }
    const pair = cmdPair('cmdMove');
    void applyCommands(commands, pair[0], pair[1]);
  }

  function editTransformField(
    field: 'x' | 'y' | 'rotation' | 'scaleX' | 'scaleY',
    value: number,
    input: HTMLInputElement,
  ): void {
    if (!selectedTransform || !Number.isFinite(value)) {
      input.value = String(
        field === 'x'
          ? (selectedTransform?.x ?? 0)
          : field === 'y'
            ? (selectedTransform?.y ?? 0)
            : field === 'rotation'
              ? (selectedTransform?.rotation ?? 0)
              : field === 'scaleX'
                ? (selectedTransform?.scaleX ?? 1)
                : (selectedTransform?.scaleY ?? 1),
      );
      return;
    }
    const current =
      field === 'x'
        ? selectedTransform.x
        : field === 'y'
          ? selectedTransform.y
          : field === 'rotation'
            ? selectedTransform.rotation
            : field === 'scaleX'
              ? selectedTransform.scaleX
              : selectedTransform.scaleY;
    if (Math.abs(current - value) < 1e-6) return;
    const labelFa =
      field === 'x'
        ? t.fieldX
        : field === 'y'
          ? t.fieldY
          : field === 'rotation'
            ? t.fieldRotation
            : field === 'scaleX'
              ? t.fieldScaleX
              : t.fieldScaleY;
    void applyCommands(
      [
        {
          type: 'setComponentField',
          entity: selectedEntity!.id,
          kind: 'transform',
          field,
          value: { type: 'number', value },
        },
      ],
      `تغییر ${labelFa}`,
      `Edit ${labelFa}`,
    );
  }

  function formatMotorValue(field: MotorField, value: number): string {
    if (field === 'coyoteTime' || field === 'jumpBuffer') {
      return `${Math.round(value * 1000)} ms`;
    }
    return String(Math.round(value * 100) / 100);
  }

  function addPhysicsComponent(kind: 'motor' | 'body'): void {
    if (!selectedEntity) return;
    const component = kind === 'motor' ? { ...DEFAULT_MOTOR } : { ...DEFAULT_BODY };
    const labelFa = kind === 'motor' ? t.addMotor : t.addBody;
    void applyCommands(
      [{ type: 'addComponent', entity: selectedEntity.id, component }],
      labelFa,
      labelFa,
    );
  }

  function addCameraTarget(): void {
    if (!selectedEntity) return;
    const component: CameraTargetDto = { type: 'cameraTarget', weight: 1, lookahead: 80 };
    void applyCommands(
      [{ type: 'addComponent', entity: selectedEntity.id, component }],
      'افزودن هدف دوربین',
      'Add camera target',
    );
  }

  function editCameraTargetField(field: 'weight' | 'lookahead', value: number): void {
    if (!selectedEntity || !Number.isFinite(value)) return;
    const clamped = field === 'weight' ? Math.max(0, Math.min(10, value)) : Math.max(0, Math.min(500, value));
    if (selectedCameraTarget && Math.abs(selectedCameraTarget[field] - clamped) < 1e-6) return;
    const label = field === 'weight' ? t.cameraTargetWeight : t.cameraTargetLookahead;
    void applyCommands(
      [
        {
          type: 'setComponentField',
          entity: selectedEntity.id,
          kind: 'cameraTarget',
          field,
          value: { type: 'number', value: clamped },
        },
      ],
      `تغییر ${label}`,
      `Edit ${label}`,
    );
  }

  function addSoundEmitter(): void {
    if (!selectedEntity) return;
    const component: SoundEmitterDto = {
      type: 'soundEmitter',
      clip: 'coin',
      volume: 0.8,
      loop: false,
      spatial: true,
    };
    void applyCommands(
      [{ type: 'addComponent', entity: selectedEntity.id, component }],
      'افزودن منبع صدا',
      'Add sound emitter',
    );
  }

  function editSoundEmitterField(
    field: 'clip' | 'volume' | 'loop' | 'spatial',
    value: string | number | boolean,
  ): void {
    if (!selectedEntity || !selectedSoundEmitter) return;
    let typed: FieldValueDto;
    if (field === 'clip') {
      const text = String(value).trim();
      if (text === '') return;
      typed = { type: 'text', value: text };
    } else if (field === 'volume') {
      const volume = Math.max(0, Math.min(1, Number(value)));
      if (!Number.isFinite(volume)) return;
      typed = { type: 'number', value: volume };
    } else {
      typed = { type: 'bool', value: Boolean(value) };
    }
    if (selectedSoundEmitter[field] === typed.value) return;
    const label = field === 'clip' ? t.emitterClip : field === 'volume' ? t.emitterVolume : field === 'loop' ? t.emitterLoop : t.emitterSpatial;
    void applyCommands(
      [
        {
          type: 'setComponentField',
          entity: selectedEntity.id,
          kind: 'soundEmitter',
          field,
          value: typed,
        },
      ],
      `تغییر ${label}`,
      `Edit ${label}`,
    );
  }

  function applyMotorPreset(preset: 'snappy' | 'floaty' | 'heavy'): void {
    if (!selectedEntity) return;
    const presets: Record<'snappy' | 'floaty' | 'heavy', Record<string, number>> = {
      snappy: {
        moveSpeed: 230,
        jumpPower: 560,
        coyoteTime: 0.08,
        jumpBuffer: 0.1,
        gravity: 2100,
        fallMultiplier: 1.8,
        apexHang: 0.35,
        apexThreshold: 50,
        groundAccel: 5200,
        airAccel: 3600,
        friction: 3200,
        wallJumpPower: 420,
        wallSlideSpeed: 100,
        dashSpeed: 520,
        dashTicks: 9,
        dashCooldown: 36,
      },
      floaty: {
        moveSpeed: 170,
        jumpPower: 400,
        coyoteTime: 0.14,
        jumpBuffer: 0.16,
        gravity: 1250,
        fallMultiplier: 1.25,
        apexHang: 0.25,
        apexThreshold: 90,
        groundAccel: 2400,
        airAccel: 1800,
        friction: 1800,
        wallJumpPower: 330,
        wallSlideSpeed: 70,
        dashSpeed: 380,
        dashTicks: 12,
        dashCooldown: 60,
      },
      heavy: {
        moveSpeed: 150,
        jumpPower: 460,
        coyoteTime: 0.06,
        jumpBuffer: 0.08,
        gravity: 2800,
        fallMultiplier: 2.1,
        apexHang: 0.7,
        apexThreshold: 30,
        groundAccel: 2200,
        airAccel: 1500,
        friction: 4200,
        wallJumpPower: 340,
        wallSlideSpeed: 120,
        dashSpeed: 420,
        dashTicks: 8,
        dashCooldown: 70,
      },
    };
    const values = presets[preset];
    const commands: CommandDto[] = [];
    for (const [field, value] of Object.entries(values)) {
      commands.push({
        type: 'setComponentField',
        entity: selectedEntity.id,
        kind: 'platformerMotor',
        field,
        value: field === 'dashTicks' || field === 'dashCooldown'
          ? { type: 'int', value: Math.round(value) }
          : { type: 'number', value },
      });
    }
    void applyCommands(
      commands,
      `حس حرکت: ${t.motorPresets[preset]}`,
      `Feel preset: ${t.motorPresets[preset]}`,
    );
  }

  function editMotorField(
    field: MotorField,
    value: number,
    input: HTMLInputElement,
  ): void {
    if (!selectedEntity || !selectedMotor || !Number.isFinite(value)) {
      input.value = String(selectedMotor?.[field] ?? 0);
      return;
    }
    if (Math.abs(selectedMotor[field] - value) < 1e-6) return;
    const label = t.motor[field];
    void applyCommands(
      [
        {
          type: 'setComponentField',
          entity: selectedEntity.id,
          kind: 'platformerMotor',
          field,
          value: { type: 'number', value },
        },
      ],
      `تغییر ${label}`,
      `Edit ${label}`,
    );
  }

  function editBodyField(
    field: 'width' | 'height',
    value: number,
    input: HTMLInputElement,
  ): void {
    if (!selectedEntity || !selectedBody || !Number.isFinite(value) || value <= 0) {
      input.value = String(selectedBody?.[field] ?? 32);
      return;
    }
    if (Math.abs(selectedBody[field] - value) < 1e-6) return;
    const label = t.body[field];
    void applyCommands(
      [
        {
          type: 'setComponentField',
          entity: selectedEntity.id,
          kind: 'body',
          field,
          value: { type: 'number', value },
        },
      ],
      `تغییر ${label}`,
      `Edit ${label}`,
    );
  }

  function editBodyTrigger(checked: boolean): void {
    if (!selectedEntity || !selectedBody || selectedBody.trigger === checked) return;
    const label = t.body.trigger;
    void applyCommands(
      [
        {
          type: 'setComponentField',
          entity: selectedEntity.id,
          kind: 'body',
          field: 'trigger',
          value: { type: 'bool', value: checked },
        },
      ],
      `تغییر ${label}`,
      `Edit ${label}`,
    );
  }

  function editSpriteOpacity(value: number, input: HTMLInputElement): void {
    if (!selectedEntity || !selectedSprite || !Number.isFinite(value)) {
      input.value = String(selectedSprite?.opacity ?? 1);
      return;
    }
    const clamped = Math.min(1, Math.max(0, value));
    if (Math.abs(clamped - selectedSprite.opacity) < 1e-6) return;
    void applyCommands(
      [
        {
          type: 'setComponentField',
          entity: selectedEntity.id,
          kind: 'sprite',
          field: 'opacity',
          value: { type: 'number', value: clamped },
        },
      ],
      `تغییر ${t.fieldOpacity}`,
      `Edit ${t.fieldOpacity}`,
    );
  }

  function sceneDims(): { width: number; height: number } {
    return activeScene
      ? { width: activeScene.size.width, height: activeScene.size.height }
      : { width: 960, height: 540 };
  }

  function spriteSize(asset: AssetDto, scale: number): { width: number; height: number } {
    const url = assetUrl(asset.path);
    const image = url ? images.get(url) : undefined;
    const naturalW = image?.naturalWidth ?? 128;
    const naturalH = image?.naturalHeight ?? 128;
    return { width: naturalW * scale, height: naturalH * scale };
  }

  async function placeAssetAt(asset: AssetDto, worldX: number, worldY: number): Promise<void> {
    if (!activeScene) return;
    const dims = sceneDims();
    const scale = DEFAULT_SPRITE_SCALE;
    const size = spriteSize(asset, scale);
    let x = worldX - size.width / 2;
    let y = worldY - size.height / 2;
    x = Math.min(Math.max(0, x), Math.max(0, dims.width - size.width));
    y = Math.min(Math.max(0, y), Math.max(0, dims.height - size.height));
    if (snapEnabled) {
      x = Math.round(x / TILE_GRID) * TILE_GRID;
      y = Math.round(y / TILE_GRID) * TILE_GRID;
    } else {
      x = Math.round(x);
      y = Math.round(y);
    }
    const previousIds = new Set(activeScene.entities.map((entity) => entity.id));
    const sceneId = activeScene.id;
    try {
      const snap = await corePlaceEntity(sceneId, asset.name, asset.id, x, y, scale);
      syncSnapshot(snap);
      scheduleAutosave();
      const created = snap.project.scenes
        .find((scene) => scene.id === sceneId)
        ?.entities.find((entity) => !previousIds.has(entity.id));
      if (created) selection = [created.id];
      pulseNonce += 1;
      placePulse = { x, y, width: size.width, height: size.height, nonce: pulseNonce };
      if (pulseTimer) clearTimeout(pulseTimer);
      pulseTimer = setTimeout(() => {
        placePulse = null;
      }, 900);
    } catch {
      handleFailure();
    }
  }

  function placeAssetAtCenter(asset: AssetDto): void {
    const dims = sceneDims();
    void placeAssetAt(asset, dims.width / 2, dims.height / 2);
  }

  function startAssetDrag(event: PointerEvent, asset: AssetDto): void {
    if (event.button !== 0) return;
    event.preventDefault();
    suppressAssetClick = false;
    const insideCanvas =
      typeof document !== 'undefined' &&
      document.elementFromPoint(event.clientX, event.clientY)?.closest('.canvas-shell');
    assetDrag = {
      asset,
      startX: event.clientX,
      startY: event.clientY,
      x: event.clientX,
      y: event.clientY,
      over: Boolean(insideCanvas),
    };
  }

  function updateAssetDrag(event: PointerEvent): void {
    if (!assetDrag) return;
    const over =
      typeof document !== 'undefined' &&
      Boolean(
        document
          .elementFromPoint(event.clientX, event.clientY)
          ?.closest('.canvas-shell'),
      );
    const moved = Math.hypot(
      event.clientX - assetDrag.startX,
      event.clientY - assetDrag.startY,
    ) > 4;
    if (moved) suppressAssetClick = true;
    assetDrag = { ...assetDrag, x: event.clientX, y: event.clientY, over };
  }

  function finishAssetDrag(event: PointerEvent): void {
    if (!assetDrag) return;
    const current = assetDrag;
    assetDrag = null;
    const target =
      typeof document !== 'undefined'
        ? document.elementFromPoint(event.clientX, event.clientY)
        : null;
    const onCanvas = Boolean(target?.closest('.canvas-shell'));
    if (!onCanvas) return;
    const world = canvasApi?.clientToWorldPoint(event.clientX, event.clientY);
    if (!world) return;
    suppressAssetClick = true;
    void placeAssetAt(current.asset, world.x, world.y);
  }

  function assetClick(asset: AssetDto): void {
    if (suppressAssetClick) {
      suppressAssetClick = false;
      return;
    }
    placeAssetAtCenter(asset);
  }

  function handleKeydown(event: KeyboardEvent): void {
    const target = event.target;
    const inField =
      target instanceof HTMLElement &&
      (['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName) ||
        target.isContentEditable);
    const mod = event.ctrlKey || event.metaKey;
    const key = event.key.toLowerCase();
    if (event.defaultPrevented) return;
    if (exportOpen) {
      if (event.key === 'Escape') {
        exportOpen = false;
        event.preventDefault();
      }
      return;
    }
    if (playing) {
      if (event.key === 'Escape' || event.key === 'F5') {
        event.preventDefault();
        playing = false;
      }
      return;
    }
    if (event.key === 'Escape') {
      if (assetDrag) {
        assetDrag = null;
        event.preventDefault();
        return;
      }
      if (activePanel) {
        activePanel = null;
        event.preventDefault();
        return;
      }
      if (!inField && tool !== 'select') {
        tool = 'select';
        event.preventDefault();
      }
      return;
    }
    if (inField) return;
    if (mod && key === 'z') {
      event.preventDefault();
      if (event.shiftKey) void triggerRedo();
      else void triggerUndo();
      return;
    }
    if (mod && key === 'y') {
      event.preventDefault();
      void triggerRedo();
      return;
    }
    if (mod && key === 's') {
      event.preventDefault();
      triggerSaveKey();
      return;
    }
    if (event.key === 'F5') {
      event.preventDefault();
      triggerPlay();
      return;
    }
    if (event.key === 'ArrowUp' || event.key === 'ArrowDown' || event.key === 'ArrowLeft' || event.key === 'ArrowRight') {
      if (selection.length === 0) return;
      event.preventDefault();
      const step = event.shiftKey ? 10 : 1;
      const dx = event.key === 'ArrowLeft' ? -step : event.key === 'ArrowRight' ? step : 0;
      const dy = event.key === 'ArrowUp' ? -step : event.key === 'ArrowDown' ? step : 0;
      nudgeSelection(dx, dy);
      return;
    }
    if (event.key === 'Delete' || event.key === 'Backspace') {
      if (selection.length > 0) {
        event.preventDefault();
        deleteSelected();
      }
      return;
    }
    if (key === 'g' && !mod) {
      snapEnabled = !snapEnabled;
      event.preventDefault();
      return;
    }
    if (key === 'b') {
      tool = 'brush';
      event.preventDefault();
      return;
    }
    if (key === 'e') {
      tool = 'eraser';
      event.preventDefault();
      return;
    }
    if (key === 'i') {
      tool = 'eyedropper';
      event.preventDefault();
      return;
    }
    if (['1', '2', '3', '4', '5'].includes(event.key)) {
      const section = RAIL_SECTIONS[Number(event.key) - 1];
      if (section) {
        togglePanel(section.id);
        event.preventDefault();
      }
    }
  }

  function handleWindowDragOver(event: DragEvent): void {
    if (event.dataTransfer?.types?.includes('Files')) {
      event.preventDefault();
    }
  }

  function handleWindowDrop(event: DragEvent): void {
    const dropped = event.dataTransfer?.files;
    if (!dropped || dropped.length === 0) return;
    const files = Array.from(dropped).filter(
      (file) => /\.(png|jpe?g|webp|gif|json)$/i.test(file.name),
    );
    if (files.length === 0) return;
    event.preventDefault();
    openAssetImport(files);
  }

  onMount(() => {
    try {
      const params = new URLSearchParams(window.location.search);
      if (params.get('tutorial') === '1') tutorialOpen = true;
      if (params.get('help') === '1') helpOpen = true;
    } catch {
      // ignore invalid location
    }
    const boot = initialProject
      ? coreUseProject(initialProject)
      : (() => {
          const params = new URLSearchParams(window.location.search);
          const rawTemplate = initialTemplate ?? params.get('template');
          const templateKind:
            | 'platformer'
            | 'topdown'
            | 'runner'
            | 'puzzle'
            | 'shooter'
            | 'arena'
            | undefined =
            rawTemplate === 'platformer' ||
            rawTemplate === 'topdown' ||
            rawTemplate === 'runner' ||
            rawTemplate === 'puzzle' ||
            rawTemplate === 'shooter' ||
            rawTemplate === 'arena'
              ? rawTemplate
              : undefined;
          const baseName =
            choice !== 'template'
              ? COPY[lang].editor.emptyName
              : templateKind === 'platformer'
                ? 'Tiny Platformer'
                : templateKind === 'topdown'
                ? 'Top-Down Adventure'
                : templateKind === 'runner'
                  ? 'Endless Runner'
                  : templateKind === 'puzzle'
                    ? 'Crate Puzzle'
                    : templateKind === 'shooter'
                      ? 'Arena Shooter'
                      : templateKind === 'arena'
                        ? 'Versus Arena'
                        : COPY[lang].editor.templateName;
          const chosenName =
            choice === 'template' && remix
              ? `${baseName} — ${lang === 'fa' ? 'ریمیکس' : 'Remix'}`
              : baseName;
          const create = choice === 'template' ? coreNewTemplate : coreNewProject;
          return choice === 'template'
            ? coreNewTemplate(chosenName, templateKind)
            : create(chosenName);
        })();
    void boot
      .then((snap) => {
        syncSnapshot(snap);
      })
      .catch(() => {
        showToast(t.commandFailed);
      });
    autosaveInterval = setInterval(() => {
      if (autosavePending) void runAutosave();
    }, 20000);
    window.addEventListener('keydown', handleKeydown);
    window.addEventListener('pointermove', updateAssetDrag);
    window.addEventListener('pointerup', finishAssetDrag);
    window.addEventListener('pointercancel', finishAssetDrag);
    window.addEventListener('dragover', handleWindowDragOver);
    window.addEventListener('drop', handleWindowDrop);
    return () => {
      window.removeEventListener('keydown', handleKeydown);
      window.removeEventListener('pointermove', updateAssetDrag);
      window.removeEventListener('pointerup', finishAssetDrag);
      window.removeEventListener('pointercancel', finishAssetDrag);
      window.removeEventListener('dragover', handleWindowDragOver);
      window.removeEventListener('drop', handleWindowDrop);
      if (toastTimer) clearTimeout(toastTimer);
      if (pulseTimer) clearTimeout(pulseTimer);
      if (autosaveTimer) clearTimeout(autosaveTimer);
      if (autosaveInterval) clearInterval(autosaveInterval);
    };
  });
</script>

<div
  class="editor-root {playing ? 'playing' : ''}"
  data-lang={lang}
  data-playing={playing ? 'true' : 'false'}
  data-project-ready={projectReady ? 'true' : 'false'}
  data-assets-loaded={images.size}
  data-undo-depth={undoDepth}
  data-redo-depth={redoDepth}
  data-entity-count={activeScene?.entities.length ?? 0}
  data-asset-count={project?.assets.length ?? 0}
  data-selected-count={selection.length}
  data-last-command-ms={lastCommandMs.toFixed(3)}
  data-autosave-count={autosaveCount}
  data-autosave-pending={autosavePending ? 'true' : 'false'}
  data-autosave-at={autosaveAt}
  data-tool={tool}
  aria-busy={!projectReady}
>
{#if !playing}
  <EditorCanvas
    bind:this={canvasApi}
    {lang}
    {project}
    {images}
    {events}
    {gridVisible}
    {tool}
    {activeLayerId}
    {activeTile}
    {snapEnabled}
    {selection}
    {placePulse}
    {agentCursor}
    {animationPreview}
    showCameraFrame={activePanel === 'scene'}
    waypointEditing={activePanel === 'enemies' && waypointEditing}
    onChangeSelection={(ids) => {
      selection = ids;
    }}
    onApply={applyCommands}
    onTilePick={(tile) => {
      activeTile = tile;
    }}
    onZoomChange={(value) => {
      zoom = value;
    }}
    onRendererReady={(kind) => {
      rendererKind = kind;
    }}
  />
{:else if project && RuntimePreviewComp}
  <RuntimePreviewComp {lang} {project} {onToggleLang} />
{/if}

  <header class="topbar">
    <div class="topbar-start">
      <button
        type="button"
        class="brand-btn"
        onclick={onHome}
        aria-label={t.backHomeHint}
        title={t.backHomeHint}
        data-testid="back-home"
      >
        <span class="brand-mark"><Icon name="logo" size={22} /></span>
        <span class="brand-word">Pixia</span>
      </button>
      <span class="divider" aria-hidden="true"></span>
      <div class="project-meta">
        <span class="project-label">{t.projectLabel}</span>
        <span class="project-name" data-testid="project-name">{displayName}</span>
      </div>
    </div>

    <div class="topbar-actions">
      <div class="action-group">
        <button
          type="button"
          class="icon-btn"
          onclick={() => void triggerUndo()}
          aria-label={t.undo}
          title={(lang === 'fa' ? undoLabelFa : undoLabelEn) ?? t.undo}
          data-testid="undo-btn"
          disabled={!canUndo}
        >
          <span class="mirror"><Icon name="undo" size={18} /></span>
        </button>
        <button
          type="button"
          class="icon-btn"
          onclick={() => void triggerRedo()}
          aria-label={t.redo}
          title={(lang === 'fa' ? redoLabelFa : redoLabelEn) ?? t.redo}
          data-testid="redo-btn"
          disabled={!canRedo}
        >
          <span class="mirror"><Icon name="redo" size={18} /></span>
        </button>
      </div>

      <button
        type="button"
        class="play-btn {playing ? 'playing' : ''}"
        onclick={triggerPlay}
        aria-label={playing ? t.stop : t.play}
        title={playing ? t.stop : t.play}
        aria-pressed={playing}
        data-testid="play-btn"
      >
        <Icon name={playing ? 'stop' : 'play'} size={16} />
        <span>{playing ? t.stop : t.play}</span>
      </button>

      <button
        type="button"
        class="ghost-btn"
        onclick={triggerExport}
        aria-label={t.export}
        title={t.export}
        data-testid="export-btn"
      >
        <Icon name="export" size={17} />
        <span>{t.export}</span>
      </button>

      <button
        type="button"
        class="ghost-btn lang-btn"
        onclick={onToggleLang}
        aria-label={COPY[lang].languageLabel}
        title={COPY[lang].languageLabel}
        data-testid="editor-lang-btn"
      >
        <Icon name="globe" size={17} />
        <span>{COPY[lang].langSwitch}</span>
      </button>
    </div>
  </header>

  <nav class="rail" aria-label="Pixia">
    {#each RAIL_SECTIONS as section (section.id)}
      <button
        type="button"
        class="rail-btn {activePanel === section.id ? 'active' : ''}"
        data-section={section.id}
        onclick={() => togglePanel(section.id)}
        aria-label={t.rail[section.id]}
        title={t.rail[section.id]}
        aria-pressed={activePanel === section.id}
      >
        <Icon name={section.icon} size={21} />
        <span class="rail-label">{t.rail[section.id]}</span>
      </button>
    {/each}
  </nav>

  <aside
    class="inspector {activePanel ? 'open' : ''}"
    aria-hidden={activePanel === null}
    aria-label={t.rail[lastPanel]}
    data-testid="inspector"
    inert={activePanel === null}
  >
    <div class="inspector-head">
      <h2>{t.rail[lastPanel]}</h2>
      <button
        type="button"
        class="icon-btn small"
        onclick={() => {
          activePanel = null;
        }}
        aria-label={t.close}
        title={t.close}
        data-testid="inspector-close"
      >
        <Icon name="close" size={16} />
      </button>
    </div>
    <div class="inspector-body">
      <p class="panel-copy">{t.panels[lastPanel]}</p>

      {#if lastPanel === 'scene'}
        {#if selectedEntity && selectedTransform}
          <section class="selection-card" data-testid="selection-card">
            <div class="selection-head">
              {#if selectedAssetUrl}
                <img class="selection-thumb" src={selectedAssetUrl} alt="" width="36" height="36" />
              {/if}
              <span class="selection-name">{selectedEntity.name}</span>
              <button
                type="button"
                class="icon-btn small danger"
                onclick={deleteSelected}
                aria-label={t.cmdDelete}
                title={t.cmdDelete}
                data-testid="delete-selected"
              >
                <Icon name="trash" size={16} />
              </button>
            </div>
            <div class="field-grid">
              <label class="field">
                <span>{t.fieldX}</span>
                <input
                  type="number"
                  step="1"
                  value={selectedTransform.x}
                  data-testid="field-x"
                  onchange={(event) =>
                    editTransformField('x', Number(event.currentTarget.value), event.currentTarget)}
                />
              </label>
              <label class="field">
                <span>{t.fieldY}</span>
                <input
                  type="number"
                  step="1"
                  value={selectedTransform.y}
                  data-testid="field-y"
                  onchange={(event) =>
                    editTransformField('y', Number(event.currentTarget.value), event.currentTarget)}
                />
              </label>
              <label class="field">
                <span>{t.fieldRotation}</span>
                <input
                  type="number"
                  step="1"
                  value={Math.round(selectedTransform.rotation * 10) / 10}
                  data-testid="field-rotation"
                  onchange={(event) =>
                    editTransformField(
                      'rotation',
                      Number(event.currentTarget.value),
                      event.currentTarget,
                    )}
                />
              </label>
              <label class="field">
                <span>{t.fieldScaleX}</span>
                <input
                  type="number"
                  step="0.05"
                  min="0.01"
                  value={selectedTransform.scaleX}
                  data-testid="field-scale-x"
                  onchange={(event) =>
                    editTransformField(
                      'scaleX',
                      Number(event.currentTarget.value),
                      event.currentTarget,
                    )}
                />
              </label>
              <label class="field">
                <span>{t.fieldScaleY}</span>
                <input
                  type="number"
                  step="0.05"
                  min="0.01"
                  value={selectedTransform.scaleY}
                  data-testid="field-scale-y"
                  onchange={(event) =>
                    editTransformField(
                      'scaleY',
                      Number(event.currentTarget.value),
                      event.currentTarget,
                    )}
                />
              </label>
              {#if selectedSprite}
                <label class="field field-wide">
                  <span>{t.fieldOpacity}</span>
                  <input
                    type="number"
                    step="0.05"
                    min="0"
                    max="1"
                    value={selectedSprite.opacity}
                    data-testid="field-opacity"
                    onchange={(event) =>
                      editSpriteOpacity(Number(event.currentTarget.value), event.currentTarget)}
                  />
                </label>
              {/if}
            </div>
            {#if selectedMotor}
              <section class="component-card" data-testid="motor-card">
                <h3>{t.motorTitle}</h3>
                <div class="preset-row" data-testid="motor-presets">
                  <span>{t.motorFeel}</span>
                  {#each ['snappy', 'floaty', 'heavy'] as const as preset (preset)}
                    <button
                      type="button"
                      class="mini-btn"
                      data-testid="motor-preset-{preset}"
                      onclick={() => applyMotorPreset(preset)}
                    >
                      {t.motorPresets[preset]}
                    </button>
                  {/each}
                </div>
                {#each MOTOR_SLIDERS as slider (slider.field)}
                  <label class="slider-field">
                    <span class="slider-head">
                      <span>{t.motor[slider.field]}</span>
                      <em dir="ltr">{formatMotorValue(slider.field, selectedMotor[slider.field])}</em>
                    </span>
                    <input
                      type="range"
                      min={slider.min}
                      max={slider.max}
                      step={slider.step}
                      value={selectedMotor[slider.field]}
                      data-testid="motor-{slider.field}"
                      aria-label={t.motor[slider.field]}
                      onchange={(event) =>
                        editMotorField(
                          slider.field,
                          Number(event.currentTarget.value),
                          event.currentTarget,
                        )}
                    />
                  </label>
                {/each}
              </section>
            {:else}
              <button
                type="button"
                class="component-add"
                data-testid="add-motor"
                onclick={() => addPhysicsComponent('motor')}
              >
                <Icon name="plus" size={15} />
                <span>{t.addMotor}</span>
              </button>
            {/if}
            {#if selectedBody}
              <section class="component-card" data-testid="body-card">
                <h3>{t.bodyTitle}</h3>
                <div class="field-grid">
                  <label class="field">
                    <span>{t.body.width}</span>
                    <input
                      type="number"
                      step="1"
                      min="1"
                      value={selectedBody.width}
                      data-testid="body-width"
                      onchange={(event) =>
                        editBodyField('width', Number(event.currentTarget.value), event.currentTarget)}
                    />
                  </label>
                  <label class="field">
                    <span>{t.body.height}</span>
                    <input
                      type="number"
                      step="1"
                      min="1"
                      value={selectedBody.height}
                      data-testid="body-height"
                      onchange={(event) =>
                        editBodyField('height', Number(event.currentTarget.value), event.currentTarget)}
                    />
                  </label>
                </div>
                <label class="check-field">
                  <input
                    type="checkbox"
                    checked={selectedBody.trigger}
                    data-testid="body-trigger"
                    onchange={(event) => editBodyTrigger(event.currentTarget.checked)}
                  />
                  <span>{t.body.trigger}</span>
                </label>
              </section>
            {:else}
              <button
                type="button"
                class="component-add"
                data-testid="add-body"
                onclick={() => addPhysicsComponent('body')}
              >
                <Icon name="plus" size={15} />
                <span>{t.addBody}</span>
              </button>
            {/if}
            {#if selectedCameraTarget}
              <section class="component-card" data-testid="camera-target-card">
                <h3>{t.cameraTargetTitle}</h3>
                <div class="field-grid">
                  <label class="field">
                    <span>{t.cameraTargetWeight}</span>
                    <input
                      type="number"
                      min="0"
                      max="10"
                      step="0.1"
                      value={selectedCameraTarget.weight}
                      data-testid="camera-target-weight"
                      onchange={(event) =>
                        editCameraTargetField('weight', Number(event.currentTarget.value))}
                    />
                  </label>
                  <label class="field">
                    <span>{t.cameraTargetLookahead}</span>
                    <input
                      type="number"
                      min="0"
                      max="500"
                      step="10"
                      value={selectedCameraTarget.lookahead}
                      data-testid="camera-target-lookahead"
                      onchange={(event) =>
                        editCameraTargetField('lookahead', Number(event.currentTarget.value))}
                    />
                  </label>
                </div>
              </section>
            {:else}
              <button
                type="button"
                class="component-add"
                data-testid="add-camera-target"
                onclick={addCameraTarget}
              >
                <Icon name="plus" size={15} />
                <span>{t.addCameraTarget}</span>
              </button>
            {/if}
            {#if selectedSoundEmitter}
              <section class="component-card" data-testid="sound-emitter-card">
                <h3>{t.soundEmitterTitle}</h3>
                <label class="field field-wide">
                  <span>{t.emitterClip}</span>
                  <input
                    type="text"
                    value={selectedSoundEmitter.clip}
                    data-testid="emitter-clip"
                    onchange={(event) =>
                      editSoundEmitterField('clip', event.currentTarget.value)}
                  />
                </label>
                <label class="slider-field">
                  <span class="slider-head">
                    <span>{t.emitterVolume}</span>
                    <em dir="ltr">{Math.round(selectedSoundEmitter.volume * 100)}%</em>
                  </span>
                  <input
                    type="range"
                    min="0"
                    max="1"
                    step="0.05"
                    value={selectedSoundEmitter.volume}
                    data-testid="emitter-volume"
                    onchange={(event) =>
                      editSoundEmitterField('volume', Number(event.currentTarget.value))}
                  />
                </label>
                <label class="check-field">
                  <input
                    type="checkbox"
                    checked={selectedSoundEmitter.loop}
                    data-testid="emitter-loop"
                    onchange={(event) =>
                      editSoundEmitterField('loop', event.currentTarget.checked)}
                  />
                  <span>{t.emitterLoop}</span>
                </label>
                <label class="check-field">
                  <input
                    type="checkbox"
                    checked={selectedSoundEmitter.spatial}
                    data-testid="emitter-spatial"
                    onchange={(event) =>
                      editSoundEmitterField('spatial', event.currentTarget.checked)}
                  />
                  <span>{t.emitterSpatial}</span>
                </label>
              </section>
            {:else}
              <button
                type="button"
                class="component-add"
                data-testid="add-sound-emitter"
                onclick={addSoundEmitter}
              >
                <Icon name="plus" size={15} />
                <span>{t.addSoundEmitter}</span>
              </button>
            {/if}
          </section>
        {:else if selection.length > 1}
          <div class="stat-card">
            <span class="stat-label">{t.selectionTitle}</span>
            <span class="stat-value">{selection.length}</span>
          </div>
        {:else}
          <p class="panel-note" data-testid="empty-selection">{t.emptySelection}</p>
        {/if}
        <div class="stat-card">
          <span class="stat-label">{t.sceneSizeLabel}</span>
          <span class="stat-value" dir="ltr">
            {activeScene ? `${activeScene.size.width} × ${activeScene.size.height} px` : t.sceneSizeValue}
          </span>
        </div>
        <div class="stat-card">
          <span class="stat-label">{t.rendererLabel}</span>
          <span class="stat-value">
            {rendererKind === 'webgl2' ? t.webglLabel : t.canvas2dLabel}
          </span>
        </div>
        {#if activeScene && activeLayer}
          <section class="component-card tilemap-card" data-testid="tilemap-card">
            <div class="tilemap-tabs" role="tablist">
              <button
                type="button"
                class="tilemap-tab {sceneTab === 'layer' ? 'active' : ''}"
                role="tab"
                aria-selected={sceneTab === 'layer'}
                data-testid="scene-tab-layer"
                onclick={() => (sceneTab = 'layer')}
              >
                {t.tilemapUi.layerSettings}
              </button>
              <button
                type="button"
                class="tilemap-tab {sceneTab === 'properties' ? 'active' : ''}"
                role="tab"
                aria-selected={sceneTab === 'properties'}
                data-testid="scene-tab-properties"
                onclick={() => (sceneTab = 'properties')}
              >
                {t.tilemapUi.tileProperties}
              </button>
              <button
                type="button"
                class="tilemap-tab {sceneTab === 'autotile' ? 'active' : ''}"
                role="tab"
                aria-selected={sceneTab === 'autotile'}
                data-testid="scene-tab-autotile"
                onclick={() => (sceneTab = 'autotile')}
              >
                {t.tilemapUi.autotileRules}
              </button>
              <button
                type="button"
                class="tilemap-tab {sceneTab === 'camera' ? 'active' : ''}"
                role="tab"
                aria-selected={sceneTab === 'camera'}
                data-testid="scene-tab-camera"
                onclick={() => (sceneTab = 'camera')}
              >
                {t.cameraUi.title}
              </button>
            </div>
            {#if sceneTab === 'layer'}
              <label class="field field-wide">
                <span>{t.tilemapUi.layer}</span>
                <select
                  data-testid="scene-layer-select"
                  value={activeLayer.id}
                  onchange={(event) => {
                    activeLayerId = Number(event.currentTarget.value) || null;
                  }}
                >
                  {#each activeScene.layers as layer (layer.id)}
                    <option value={layer.id}>{t.layers[layer.kind]}</option>
                  {/each}
                </select>
              </label>
              <label class="slider-field">
                <span class="slider-head">
                  <span>{t.tilemapUi.opacity}</span>
                  <em dir="ltr">{Math.round((activeLayer.opacity ?? 1) * 100)}%</em>
                </span>
                <input
                  type="range"
                  min="0"
                  max="1"
                  step="0.05"
                  value={activeLayer.opacity ?? 1}
                  data-testid="scene-layer-opacity"
                  aria-label={t.tilemapUi.opacity}
                  onchange={(event) =>
                    applyLayerSettings({ opacity: Number(event.currentTarget.value) })}
                />
              </label>
              <label class="check-field">
                <input
                  type="checkbox"
                  checked={activeLayer.locked ?? false}
                  data-testid="scene-layer-lock"
                  onchange={(event) =>
                    applyLayerSettings({ locked: event.currentTarget.checked })}
                />
                <span>{t.tilemapUi.locked}</span>
              </label>
              <div class="field-grid">
                <label class="field">
                  <span>{t.tilemapUi.parallaxX}</span>
                  <input
                    type="number"
                    step="0.1"
                    min="-8"
                    max="8"
                    value={activeLayer.parallaxX ?? 1}
                    data-testid="scene-layer-parallax-x"
                    onchange={(event) =>
                      applyLayerSettings({
                        parallaxX: Math.max(-8, Math.min(8, Number(event.currentTarget.value))),
                      })}
                  />
                </label>
                <label class="field">
                  <span>{t.tilemapUi.parallaxY}</span>
                  <input
                    type="number"
                    step="0.1"
                    min="-8"
                    max="8"
                    value={activeLayer.parallaxY ?? 1}
                    data-testid="scene-layer-parallax-y"
                    onchange={(event) =>
                      applyLayerSettings({
                        parallaxY: Math.max(-8, Math.min(8, Number(event.currentTarget.value))),
                      })}
                  />
                </label>
              </div>
              {#if activeLayer.locked}
                <p class="panel-note locked-note" data-testid="scene-layer-locked-note">
                  {t.tilemapUi.lockedHint}
                </p>
              {/if}
            {:else if sceneTab === 'properties'}
              <div class="prop-grid">
                {#each TILE_PROP_KEYS as key (key)}
                  <label class="check-field">
                    <input
                      type="checkbox"
                      checked={activeTileProps[key]}
                      data-testid="tile-prop-{key}"
                      onchange={(event) =>
                        applyTileProperties({
                          [key]: event.currentTarget.checked,
                        } as Partial<TilePropertiesDto>)}
                    />
                    <span>{t.tilemapUi[key]}</span>
                  </label>
                {/each}
              </div>
              <label class="field field-wide">
                <span>{t.tilemapUi.slope}</span>
                <select
                  data-testid="tile-prop-slope"
                  value={activeTileProps.slope}
                  onchange={(event) =>
                    applyTileProperties({
                      slope: event.currentTarget.value as TilePropertiesDto['slope'],
                    })}
                >
                  <option value="none">{t.tilemapUi.slopeNone}</option>
                  <option value="upRight">{t.tilemapUi.slopeUpRight}</option>
                  <option value="upLeft">{t.tilemapUi.slopeUpLeft}</option>
                </select>
              </label>
              <label class="field field-wide">
                <span>{t.tilemapUi.conveyor}</span>
                <input
                  type="number"
                  step="10"
                  min="-500"
                  max="500"
                  value={activeTileProps.conveyor}
                  data-testid="tile-prop-conveyor"
                  onchange={(event) =>
                    applyTileProperties({ conveyor: Number(event.currentTarget.value) })}
                />
              </label>
              <button
                type="button"
                class="component-add"
                data-testid="tile-prop-reset"
                onclick={() => applyTileProperties({}, true)}
              >
                <Icon name="reset" size={14} />
                <span>{t.tilemapUi.resetProperties}</span>
              </button>
            {:else if sceneTab === 'camera'}
              <label class="check-field">
                <input
                  type="checkbox"
                  checked={sceneCamera.follow}
                  data-testid="camera-follow"
                  onchange={(event) => applyCamera({ follow: event.currentTarget.checked })}
                />
                <span>{t.cameraUi.follow}</span>
              </label>
              <label class="slider-field">
                <span class="slider-head">
                  <span>{t.cameraUi.stiffness}</span>
                  <em dir="ltr">{sceneCamera.stiffness.toFixed(1)}</em>
                </span>
                <input
                  type="range"
                  min="0.5"
                  max="20"
                  step="0.5"
                  value={sceneCamera.stiffness}
                  data-testid="camera-stiffness"
                  onchange={(event) => applyCamera({ stiffness: Number(event.currentTarget.value) })}
                />
              </label>
              <label class="slider-field">
                <span class="slider-head">
                  <span>{t.cameraUi.lookahead}</span>
                  <em dir="ltr">{Math.round(sceneCamera.lookahead)} px</em>
                </span>
                <input
                  type="range"
                  min="0"
                  max="300"
                  step="10"
                  value={sceneCamera.lookahead}
                  data-testid="camera-lookahead"
                  onchange={(event) => applyCamera({ lookahead: Number(event.currentTarget.value) })}
                />
              </label>
              <div class="field-grid">
                <label class="field">
                  <span>{t.cameraUi.deadzoneX}</span>
                  <input
                    type="number"
                    min="0"
                    max="0.5"
                    step="0.02"
                    value={sceneCamera.deadzoneX}
                    data-testid="camera-deadzone-x"
                    onchange={(event) =>
                      applyCamera({ deadzoneX: Math.max(0, Math.min(0.5, Number(event.currentTarget.value))) })}
                  />
                </label>
                <label class="field">
                  <span>{t.cameraUi.deadzoneY}</span>
                  <input
                    type="number"
                    min="0"
                    max="0.5"
                    step="0.02"
                    value={sceneCamera.deadzoneY}
                    data-testid="camera-deadzone-y"
                    onchange={(event) =>
                      applyCamera({ deadzoneY: Math.max(0, Math.min(0.5, Number(event.currentTarget.value))) })}
                  />
                </label>
              </div>
              <label class="slider-field">
                <span class="slider-head">
                  <span>{t.cameraUi.zoom}</span>
                  <em dir="ltr">{sceneCamera.zoom.toFixed(2)}×</em>
                </span>
                <input
                  type="range"
                  min="0.5"
                  max="3"
                  step="0.05"
                  value={sceneCamera.zoom}
                  data-testid="camera-zoom"
                  onchange={(event) => applyCamera({ zoom: Number(event.currentTarget.value) })}
                />
              </label>
              <label class="slider-field">
                <span class="slider-head">
                  <span>{t.cameraUi.shakeDecay}</span>
                  <em dir="ltr">{sceneCamera.shakeDecay.toFixed(1)}</em>
                </span>
                <input
                  type="range"
                  min="0"
                  max="10"
                  step="0.2"
                  value={sceneCamera.shakeDecay}
                  data-testid="camera-shake-decay"
                  onchange={(event) => applyCamera({ shakeDecay: Number(event.currentTarget.value) })}
                />
              </label>
              <label class="check-field">
                <input
                  type="checkbox"
                  checked={sceneCamera.bounds}
                  data-testid="camera-bounds"
                  onchange={(event) => applyCamera({ bounds: event.currentTarget.checked })}
                />
                <span>{t.cameraUi.bounds}</span>
              </label>
              <label class="check-field">
                <input
                  type="checkbox"
                  checked={sceneCamera.pixelPerfect}
                  data-testid="camera-pixel-perfect"
                  onchange={(event) => applyCamera({ pixelPerfect: event.currentTarget.checked })}
                />
                <span>{t.cameraUi.pixelPerfect}</span>
              </label>
              <div class="zone-head">
                <span>{t.cameraUi.zoomZones}</span>
                <button
                  type="button"
                  class="component-add small"
                  data-testid="camera-add-zone"
                  onclick={addZoomZone}
                >
                  <Icon name="plus" size={13} />
                  <span>{t.cameraUi.addZone}</span>
                </button>
              </div>
              {#each sceneCamera.zoomZones ?? [] as zone, index (index)}
                <div class="zone-card" data-testid="camera-zone-{index}">
                  <div class="field-grid">
                    <label class="field">
                      <span>{t.cameraUi.zoneX}</span>
                      <input
                        type="number"
                        value={zone.x}
                        data-testid="camera-zone-{index}-x"
                        onchange={(event) => updateZoomZone(index, { x: Number(event.currentTarget.value) })}
                      />
                    </label>
                    <label class="field">
                      <span>{t.cameraUi.zoneY}</span>
                      <input
                        type="number"
                        value={zone.y}
                        data-testid="camera-zone-{index}-y"
                        onchange={(event) => updateZoomZone(index, { y: Number(event.currentTarget.value) })}
                      />
                    </label>
                    <label class="field">
                      <span>{t.cameraUi.zoneWidth}</span>
                      <input
                        type="number"
                        min="1"
                        value={zone.width}
                        data-testid="camera-zone-{index}-width"
                        onchange={(event) => updateZoomZone(index, { width: Math.max(1, Number(event.currentTarget.value)) })}
                      />
                    </label>
                    <label class="field">
                      <span>{t.cameraUi.zoneHeight}</span>
                      <input
                        type="number"
                        min="1"
                        value={zone.height}
                        data-testid="camera-zone-{index}-height"
                        onchange={(event) => updateZoomZone(index, { height: Math.max(1, Number(event.currentTarget.value)) })}
                      />
                    </label>
                  </div>
                  <div class="zone-foot">
                    <label class="field">
                      <span>{t.cameraUi.zoneZoom}</span>
                      <input
                        type="number"
                        min="0.25"
                        max="4"
                        step="0.05"
                        value={zone.zoom}
                        data-testid="camera-zone-{index}-zoom"
                        onchange={(event) => updateZoomZone(index, { zoom: Math.max(0.25, Math.min(4, Number(event.currentTarget.value))) })}
                      />
                    </label>
                    <button
                      type="button"
                      class="component-add small danger"
                      data-testid="camera-remove-zone-{index}"
                      onclick={() => removeZoomZone(index)}
                    >
                      {t.cameraUi.removeZone}
                    </button>
                  </div>
                </div>
              {/each}
            {:else}
              <label class="field field-wide">
                <span>{t.tilemapUi.autotile}</span>
                <select
                  data-testid="scene-layer-autotile"
                  value={activeLayer.autotile ?? 'none'}
                  onchange={(event) =>
                    applyLayerSettings({
                      autotile: event.currentTarget.value as 'none' | 'full256' | 'blob47',
                    })}
                >
                  <option value="none">{t.tilemapUi.autotileNone}</option>
                  <option value="full256">{t.tilemapUi.autotileFull}</option>
                  <option value="blob47">{t.tilemapUi.autotileBlob}</option>
                </select>
              </label>
              <p class="panel-note">{t.tilemapUi.autotileNote}</p>
              <div class="autotile-editor">
                <div class="autotile-grid" data-testid="autotile-grid">
                  {#each AUTOTILE_BITS as item (item.bit)}
                    {#if item.bit === 0}
                      <span class="autotile-center" aria-hidden="true"></span>
                    {:else}
                      <button
                        type="button"
                        class="autotile-bit {(autotileMask & item.bit) !== 0 ? 'on' : ''}"
                        data-testid="autotile-bit-{item.bit}"
                        aria-label={item.label}
                        aria-pressed={(autotileMask & item.bit) !== 0}
                        onclick={() => toggleAutotileBit(item.bit)}
                      >
                        {item.label}
                      </button>
                    {/if}
                  {/each}
                </div>
                <div class="autotile-readout" dir="ltr">
                  <span>{t.tilemapUi.maskLabel}: <b data-testid="autotile-mask">{autotileMask}</b></span>
                  <span>{t.tilemapUi.variantLabel}: <b data-testid="autotile-variant">{autotileVariantIndex}</b></span>
                </div>
              </div>
              <div class="autotile-strip" data-testid="autotile-strip" aria-label={t.tilemapUi.blobSet}>
                {#each blob47Masks as mask, index (index)}
                  <button
                    type="button"
                    class="autotile-tile {autotileVariantIndex === index ? 'active' : ''}"
                    data-testid="autotile-variant-{index}"
                    aria-label="variant {index}"
                    title="variant {index}"
                    onclick={() => {
                      autotileMask = mask;
                    }}
                  >
                    <svg viewBox="0 0 9 9" width="16" height="16" aria-hidden="true">
                      {#each maskRects(mask) as rect (rect.x + '-' + rect.y)}
                        <rect x={rect.x} y={rect.y} width={rect.w} height={rect.h} />
                      {/each}
                    </svg>
                  </button>
                {/each}
              </div>
            {/if}
          </section>
        {/if}
      {:else if lastPanel === 'assets'}
        <div class="asset-import-row">
          <button
            type="button"
            class="asset-import-btn"
            data-testid="asset-import-open"
            onclick={() => openAssetImport()}
          >
            <Icon name="assets" size={15} />
            <span>{t.assetsUi.importOpen}</span>
          </button>
          <button
            type="button"
            class="asset-folder-btn"
            data-testid="pixel-open"
            onclick={() => void openPixelEditor()}
          >
            <Icon name="brush" size={15} />
            <span>{t.pixelUi.open}</span>
          </button>
          <label class="asset-folder-btn" title={t.assetsUi.importFolder}>
            <Icon name="scene" size={15} />
            <span>{t.assetsUi.importFolder}</span>
            <input
              type="file"
              multiple
              webkitdirectory
              class="visually-hidden"
              data-testid="asset-folder-input"
              onchange={(event) => {
                const list = event.currentTarget.files;
                if (list && list.length > 0) openAssetImport(Array.from(list));
                event.currentTarget.value = '';
              }}
            />
          </label>
        </div>
        <input
          type="search"
          class="asset-search"
          placeholder={t.assetsUi.searchPlaceholder}
          aria-label={t.assetsUi.searchPlaceholder}
          data-testid="asset-search"
          bind:value={assetSearch}
        />
        <div class="asset-filter-row" data-testid="asset-categories">
          {#each categoryChips as chip (chip.id)}
            <button
              type="button"
              class="filter-chip {assetCategory === chip.id ? 'active' : ''}"
              data-testid="asset-cat-{chip.id}"
              onclick={() => (assetCategory = chip.id)}
            >
              {chip.label}
            </button>
          {/each}
        </div>
        <div class="asset-filter-row" data-testid="asset-styles">
          {#each styleChips as chip (chip.id)}
            <button
              type="button"
              class="filter-chip subtle {assetStyle === chip.id ? 'active' : ''}"
              data-testid="asset-style-{chip.id}"
              onclick={() => (assetStyle = chip.id)}
            >
              {chip.label}
            </button>
          {/each}
        </div>
        <div class="asset-tray">
          {#each filteredSpriteAssets as asset (asset.id)}
            <button
              type="button"
              class="asset-chip"
              data-testid="asset-{asset.id}"
              data-asset={asset.name}
              onpointerdown={(event) => startAssetDrag(event, asset)}
              onclick={() => assetClick(asset)}
              aria-label="{asset.name} — {t.dragHint}"
              title="{t.dragHint}: {asset.name}"
            >
              {#if assetUrl(asset.path)}
                <img src={assetUrl(asset.path)} alt="" draggable="false" />
              {/if}
              <span class="asset-name">{asset.name}</span>
              <span class="asset-licence">{asset.licence}</span>
            </button>
          {/each}
        </div>
        {#if filteredSpriteAssets.length === 0}
          <p class="panel-note" data-testid="asset-empty">{t.assetsUi.emptySearch}</p>
        {/if}
        <p class="panel-note">{t.assetsPreviewNote}</p>
      {:else if lastPanel === 'animation'}
        {#if project}
          {#if AnimationPanelComp}
            <AnimationPanelComp
              {lang}
              {project}
              selectedEntityId={selectedEntity?.id ?? null}
              warnings={validationWarnings}
              previewEnabled={activePanel === 'animation' && !playing}
              conditions={conditionCatalogue}
              onPreview={(preview: {
                url: string;
                frames: number;
                frame: number;
                prevFrame: number | null;
                onion: boolean;
              } | null) => {
                animationPreview = preview
                  ? { ...preview, anchorEntityId: selectedEntity?.id ?? null }
                  : null;
              }}
              onApply={applyCommands}
            ></AnimationPanelComp>
          {/if}
        {/if}
      {:else if lastPanel === 'behaviour'}
        {#if project && BehaviourPanelComp}
          <BehaviourPanelComp
            {lang}
            {project}
            selectedEntityId={selectedEntity?.id ?? null}
            selectedEntityName={selectedEntity?.name ?? null}
            onApply={applyCommands}
          ></BehaviourPanelComp>
        {/if}
      {:else if lastPanel === 'ui'}
        {#if project && UiPanelComp}
          <UiPanelComp
            {lang}
            {project}
            activeSceneId={activeScene?.id ?? null}
            onApply={applyCommands}
          ></UiPanelComp>
        {/if}
      {:else if lastPanel === 'sound'}
        {#if project && SoundPanelComp}
          <SoundPanelComp
            {lang}
            {project}
            activeSceneId={activeScene?.id ?? null}
            onApply={applyCommands}
          ></SoundPanelComp>
        {/if}
      {:else if lastPanel === 'effects'}
        {#if project && EffectsPanelComp}
          <EffectsPanelComp
            {lang}
            {project}
            activeSceneId={activeScene?.id ?? null}
            selectedEntityId={selectedEntity?.id ?? null}
            onApply={applyCommands}
          ></EffectsPanelComp>
        {/if}
      {:else if lastPanel === 'story'}
        {#if project && StoryPanelComp}
          <StoryPanelComp
            {lang}
            {project}
            activeSceneId={activeScene?.id ?? null}
            selectedEntityId={selectedEntity?.id ?? null}
            onApply={applyCommands}
          ></StoryPanelComp>
        {/if}
      {:else if lastPanel === 'mobile'}
        {#if project && MobilePanelComp}
          <MobilePanelComp
            {lang}
            {project}
            onApply={applyCommands}
          ></MobilePanelComp>
        {/if}
      {:else if lastPanel === 'locale'}
        {#if project && LocalePanelComp}
          <LocalePanelComp {lang} {project} onApply={applyCommands}></LocalePanelComp>
        {/if}
      {:else if lastPanel === 'enemies'}
        {#if project && EnemyPanelComp}
          <EnemyPanelComp
            {lang}
            {project}
            selectedEntityId={selectedEntityAny?.id ?? null}
            activeSceneId={activeScene?.id ?? null}
            {waypointEditing}
            onWaypointEditing={(value: boolean) => {
              waypointEditing = value;
            }}
            onSelectEntity={(id: number) => {
              selection = [id];
            }}
            onApply={applyCommands}
          ></EnemyPanelComp>
        {/if}
      {:else if lastPanel === 'ai'}
        {#if project}
          {#if AgentPanelComp}
            <AgentPanelComp
              {lang}
              {project}
              onApply={applyAgentCommands}
              onFocus={(x: number, y: number) => canvasApi?.focusWorldPoint(x, y)}
              onCursor={(cursor: unknown) => {
                agentCursor = cursor as typeof agentCursor;
              }}
              onScreenshot={() => canvasApi?.captureScreenshot() ?? ''}
            ></AgentPanelComp>
          {/if}
        {/if}
      {/if}
    </div>
  </aside>

  <section class="tool-dock" aria-label={t.toolsTitle} data-testid="tool-dock">
    <div class="dock-row">
      <span class="dock-label">{t.toolsTitle}</span>
      {#each TOOLS as item (item.id)}
        <button
          type="button"
          class="tool-btn {tool === item.id ? 'active' : ''}"
          data-testid={item.testId}
          data-tool={item.id}
          onclick={() => {
            tool = item.id;
          }}
          aria-label={t.tools[item.id]}
          title={t.tools[item.id]}
          aria-pressed={tool === item.id}
        >
          <Icon name={item.icon} size={17} />
        </button>
      {/each}
    </div>
    <div class="dock-row">
      <span class="dock-label">{t.tilesTitle}</span>
      {#each TILE_PALETTE as swatch (swatch.tile)}
        <button
          type="button"
          class="tile-swatch {activeTile === swatch.tile ? 'active' : ''}"
          data-testid="tile-{swatch.tile}"
          onclick={() => {
            activeTile = swatch.tile;
          }}
          aria-label={t[swatch.labelKey]}
          title={t[swatch.labelKey]}
          aria-pressed={activeTile === swatch.tile}
        >
          {#if assetUrl(swatch.path)}
            <img src={assetUrl(swatch.path)} alt="" draggable="false" />
          {/if}
        </button>
      {/each}
      <span class="dock-divider" aria-hidden="true"></span>
      <span class="dock-label">{t.layersTitle}</span>
      {#each layers.filter((layer) => ['ground', 'decoration', 'collision'].includes(layer.kind)) as layer (layer.id)}
        <button
          type="button"
          class="layer-chip kind-{layer.kind} {activeLayerId === layer.id ? 'active' : ''}"
          data-testid="layer-{layer.kind}"
          data-layer={layer.id}
          onclick={() => {
            activeLayerId = layer.id;
          }}
          aria-label={t.layers[layer.kind]}
          title={t.layers[layer.kind]}
          aria-pressed={activeLayerId === layer.id}
        >
          <span class="layer-dot" aria-hidden="true"></span>
          {t.layers[layer.kind]}
        </button>
      {/each}
    </div>
  </section>

  {#if assetDrag}
    <div
      class="drag-ghost {assetDrag.over ? 'over' : ''}"
      style="left: {assetDrag.x + 14}px; top: {assetDrag.y + 14}px;"
      aria-hidden="true"
    >
      {#if assetUrl(assetDrag.asset.path)}
        <img src={assetUrl(assetDrag.asset.path)} alt="" />
      {/if}
      <span>{t.dragToPlace}</span>
    </div>
  {/if}

  <footer class="statusbar">
    {#if !playing}
    <div class="strip-group">
      <button
        type="button"
        class="strip-btn"
        onclick={() => canvasApi?.zoomOut()}
        aria-label={t.zoomOut}
        title={t.zoomOut}
        data-testid="zoom-out"
      >
        <Icon name="minus" size={15} />
      </button>
      <span class="zoom-readout" data-testid="zoom-readout">{formatZoom(zoom)}</span>
      <button
        type="button"
        class="strip-btn"
        onclick={() => canvasApi?.zoomIn()}
        aria-label={t.zoomIn}
        title={t.zoomIn}
        data-testid="zoom-in"
      >
        <Icon name="plus" size={15} />
      </button>
      <button
        type="button"
        class="strip-btn"
        onclick={() => canvasApi?.resetView()}
        aria-label={t.resetView}
        title={t.resetView}
        data-testid="zoom-reset"
      >
        <Icon name="reset" size={15} />
      </button>
      <button
        type="button"
        class="strip-toggle {gridVisible ? 'on' : ''}"
        onclick={() => {
          gridVisible = !gridVisible;
        }}
        aria-pressed={gridVisible}
        aria-label={t.grid}
        title={t.grid}
        data-testid="grid-toggle"
      >
        <Icon name="grid" size={15} />
        <span>{t.grid}</span>
      </button>
      <button
        type="button"
        class="strip-toggle {snapEnabled ? 'on' : ''}"
        onclick={() => {
          snapEnabled = !snapEnabled;
        }}
        aria-pressed={snapEnabled}
        aria-label={t.snap}
        title={t.snap}
        data-testid="snap-toggle"
      >
        <Icon name="magnet" size={15} />
        <span>{t.snap}</span>
      </button>
    </div>
    {/if}

    <div class="strip-group strip-end">
      <span class="status-item" data-testid="status-mode">
        <span class="status-dot {playing ? 'playing' : ''}" aria-hidden="true"></span>
        {playing ? t.statusPlaying : t.statusDraft}
      </span>
      <span class="status-item renderer-item" data-testid="renderer-kind">
        {rendererKind === 'webgl2'
          ? `${t.rendererLabel}: ${t.webglLabel}`
          : `${t.rendererLabel}: ${t.canvas2dLabel}`}
      </span>
    </div>
  </footer>

  {#if pixelOpen && project && PixelEditorComp}
    <PixelEditorComp
      {lang}
      onClose={() => (pixelOpen = false)}
      onSaved={async (entry: ImportEntry) => {
        await applyImportedAssets([entry]);
      }}
    ></PixelEditorComp>
  {/if}

  {#if importOpen && project && AssetImportDialogComp}
    <AssetImportDialogComp
      {lang}
      {project}
      seedFiles={importSeedFiles}
      onClose={() => {
        importOpen = false;
        importSeedFiles = [];
      }}
      onImport={applyImportedAssets}
      onReplaceProject={importProject}
    ></AssetImportDialogComp>
  {/if}

  {#if exportOpen && project && ExportDialogComp}
    <ExportDialogComp
      {lang}
      {project}
      onClose={() => (exportOpen = false)}
      onImportProject={importProject}
      onApply={applyCommands}
    ></ExportDialogComp>
  {/if}

  {#if helpOpen}
    <HelpPanel {lang} onClose={() => (helpOpen = false)}></HelpPanel>
  {/if}

  {#if tutorialOpen && project}
    <Tutorial
      {lang}
      {project}
      playing={playing}
      exporting={exportOpen}
      onClose={() => (tutorialOpen = false)}
    ></Tutorial>
  {/if}

  <div class="toast {toast !== '' ? 'show' : ''}" role="status" aria-live="polite">
    {toast}
  </div>

  <div class="creator"><span dir="rtl">{COPY[lang].creator}</span></div>
</div>

<style>
  .editor-root {
    position: relative;
    width: 100vw;
    height: 100vh;
    overflow: hidden;
    background: var(--bg);
  }

  .topbar {
    position: fixed;
    inset-inline: 0;
    top: 0;
    height: 44px;
    z-index: 20;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding-inline: 10px 12px;
    background: rgb(29 32 41 / 0.88);
    border-bottom: 1px solid var(--border);
    backdrop-filter: blur(12px);
  }

  .topbar-start,
  .topbar-actions {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .brand-btn {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 36px;
    padding-inline: 6px 8px;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--text);
    cursor: pointer;
    transition: background var(--dur-hover) ease-out;
  }

  .brand-btn:hover {
    background: var(--surface-2);
  }

  .brand-mark {
    color: var(--accent);
    display: grid;
    place-items: center;
  }

  .brand-word {
    font-family: 'Inter', 'Vazirmatn', sans-serif;
    font-weight: 800;
    font-size: 16px;
    letter-spacing: -0.01em;
  }

  .divider {
    width: 1px;
    height: 20px;
    background: var(--border);
    flex: none;
  }

  .project-meta {
    display: flex;
    align-items: baseline;
    gap: 6px;
    min-width: 0;
  }

  .project-label {
    color: var(--muted);
    font-size: 12px;
    white-space: nowrap;
  }

  .project-name {
    font-size: 14px;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 230px;
  }

  .action-group {
    display: flex;
    align-items: center;
    gap: 2px;
    padding-inline: 2px;
    border-inline-end: 1px solid var(--border);
    margin-inline-end: 4px;
  }

  .icon-btn {
    width: 36px;
    height: 36px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--muted);
    cursor: pointer;
    transition:
      background var(--dur-hover) ease-out,
      color var(--dur-hover) ease-out;
  }

  .icon-btn:hover:not(:disabled) {
    background: var(--surface-2);
    color: var(--text);
  }

  .icon-btn:disabled {
    opacity: 0.35;
    cursor: default;
  }

  .icon-btn.small {
    width: 32px;
    height: 32px;
  }

  .icon-btn.danger:hover {
    background: rgb(255 93 93 / 0.14);
    color: var(--bad);
  }

  .mirror {
    display: grid;
    place-items: center;
  }

  .play-btn {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    height: 36px;
    padding-inline: 14px 16px;
    border: 0;
    border-radius: var(--radius-control);
    background: var(--accent);
    color: var(--accent-ink);
    font: inherit;
    font-size: 14px;
    font-weight: 700;
    cursor: pointer;
    box-shadow: 0 0 0 0 rgb(255 176 32 / 0.35);
    animation: play-pulse 2.8s ease-in-out infinite;
    transition:
      transform var(--dur-hover) ease-out,
      filter var(--dur-hover) ease-out;
  }

  .play-btn:hover {
    transform: translateY(-1px);
    filter: brightness(1.05);
  }

  .play-btn.playing {
    background: var(--bad);
    color: #fff;
    animation: none;
  }

  .editor-root.playing .rail,
  .editor-root.playing .inspector,
  .editor-root.playing .tool-dock {
    display: none;
  }

  .ghost-btn {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    height: 36px;
    padding-inline: 11px 12px;
    border: 1px solid var(--border);
    border-radius: var(--radius-control);
    background: var(--surface);
    color: var(--text);
    font: inherit;
    font-size: 13px;
    cursor: pointer;
    transition:
      background var(--dur-hover) ease-out,
      border-color var(--dur-hover) ease-out;
  }

  .ghost-btn:hover {
    background: var(--surface-2);
    border-color: var(--muted);
  }

  .lang-btn {
    background: transparent;
  }

  .rail {
    position: fixed;
    top: 44px;
    bottom: 32px;
    inset-inline-end: 0;
    width: 56px;
    z-index: 18;
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 4px;
    padding-block: 8px;
    background: rgb(29 32 41 / 0.9);
    border-inline-start: 1px solid var(--border);
    backdrop-filter: blur(12px);
  }

  .rail-btn {
    position: relative;
    height: 54px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    border: 0;
    background: transparent;
    color: var(--muted);
    font: inherit;
    cursor: pointer;
    transition:
      background var(--dur-hover) ease-out,
      color var(--dur-hover) ease-out;
  }

  .rail-btn:hover {
    background: var(--surface-2);
    color: var(--text);
  }

  .rail-btn.active {
    background: var(--surface-2);
    color: var(--text);
  }

  .rail-btn.active::before {
    content: '';
    position: absolute;
    inset-inline-start: 0;
    top: 12px;
    bottom: 12px;
    width: 2px;
    border-radius: var(--pill);
    background: var(--info);
  }

  .rail-btn[data-section='effects'] {
    color: #9fe8ff;
  }

  .rail-btn[data-section='effects'].active {
    color: #5fd0ff;
  }

  .rail-btn[data-section='effects'].active::before {
    background: #5fd0ff;
  }

  .rail-btn[data-section='enemies'] {
    color: #ffd9a0;
  }

  .rail-btn[data-section='enemies'].active {
    color: #ffd166;
  }

  .rail-btn[data-section='enemies'].active::before {
    background: #ffd166;
  }

  .rail-btn[data-section='story'] {
    color: #d5c8ff;
  }

  .rail-btn[data-section='story'].active {
    color: #b59cff;
  }

  .rail-btn[data-section='story'].active::before {
    background: #b59cff;
  }

  .rail-btn[data-section='ai'] {
    color: var(--muted);
  }

  .rail-btn[data-section='ai'].active {
    color: var(--ai);
  }

  .rail-btn[data-section='ai'].active::before {
    background: var(--ai);
  }

  .rail-label {
    font-size: 12px;
    line-height: 1.2;
  }

  .inspector {
    position: fixed;
    top: 44px;
    bottom: 32px;
    inset-inline-end: 56px;
    width: 280px;
    z-index: 15;
    display: flex;
    flex-direction: column;
    background: rgb(29 32 41 / 0.97);
    border-inline-start: 1px solid var(--border);
    box-shadow: var(--shadow-panel);
    opacity: 0;
    visibility: hidden;
    pointer-events: none;
    transform: translateX(18px);
    transition:
      opacity var(--dur-panel) cubic-bezier(0.22, 0.61, 0.36, 1),
      transform var(--dur-panel) cubic-bezier(0.22, 0.61, 0.36, 1),
      visibility 0s linear var(--dur-panel);
  }

  .editor-root[data-lang='fa'] .inspector {
    transform: translateX(-18px);
  }

  .inspector.open {
    opacity: 1;
    visibility: visible;
    pointer-events: auto;
    transform: translateX(0);
    transition:
      opacity var(--dur-panel) cubic-bezier(0.22, 0.61, 0.36, 1),
      transform var(--dur-panel) cubic-bezier(0.22, 0.61, 0.36, 1),
      visibility 0s linear 0s;
  }

  .inspector-head {
    height: 48px;
    flex: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-inline: 16px 10px;
    border-bottom: 1px solid var(--border);
  }

  .inspector-head h2 {
    margin: 0;
    font-size: 16px;
    line-height: 1.4;
    font-weight: 700;
  }

  .inspector-body {
    flex: 1;
    overflow: auto;
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .panel-copy {
    margin: 0;
    color: var(--muted);
    font-size: 13px;
    line-height: 1.7;
  }

  .stat-card {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 10px 12px;
    border-radius: var(--radius-control);
    background: var(--surface-2);
    border: 1px solid var(--border);
    font-size: 13px;
  }

  .stat-label {
    color: var(--muted);
  }

  .stat-value {
    font-weight: 600;
  }

  .selection-card {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 12px;
    border-radius: var(--radius-card);
    background: var(--surface-2);
    border: 1px solid rgb(77 163 255 / 0.42);
  }

  .selection-head {
    display: flex;
    align-items: center;
    gap: 9px;
  }

  .selection-thumb {
    width: 36px;
    height: 36px;
    object-fit: contain;
    border-radius: 7px;
    background: var(--surface);
    border: 1px solid var(--border);
    padding: 3px;
    image-rendering: pixelated;
  }

  .selection-name {
    flex: 1;
    min-width: 0;
    font-size: 13px;
    font-weight: 700;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .field-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 12px;
    color: var(--muted);
  }

  .field-wide {
    grid-column: 1 / -1;
  }

  .field input {
    height: 32px;
    width: 100%;
    box-sizing: border-box;
    padding-inline: 8px;
    border-radius: 7px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font: inherit;
    font-size: 13px;
    font-variant-numeric: tabular-nums;
  }

  .field input:focus-visible {
    outline: 2px solid var(--info);
    outline-offset: 1px;
  }

  .component-card {
    display: flex;
    flex-direction: column;
    gap: 9px;
    padding: 10px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgb(20 22 29 / 0.55);
  }

  .component-card h3 {
    margin: 0;
    font-size: 12px;
    font-weight: 700;
    color: var(--text);
  }

  .slider-field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 12px;
    color: var(--muted);
  }

  .slider-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .slider-head em {
    font-style: normal;
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }

  .slider-field input[type='range'] {
    width: 100%;
    accent-color: var(--accent);
  }

  .check-field {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 12px;
    color: var(--muted);
    cursor: pointer;
  }

  .check-field input {
    accent-color: var(--accent);
  }

  .component-add {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    min-height: 34px;
    padding-inline: 10px;
    border-radius: 8px;
    border: 1px dashed var(--border);
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
    transition:
      border-color var(--dur-hover) ease-out,
      background var(--dur-hover) ease-out;
  }

  .component-add:hover {
    border-color: var(--info);
    background: rgb(77 163 255 / 0.08);
  }

  .asset-tray {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }

  .asset-chip {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 5px;
    padding: 8px 6px 7px;
    border-radius: var(--radius-control);
    background: var(--surface-2);
    border: 1px solid var(--border);
    color: var(--text);
    font: inherit;
    cursor: grab;
    touch-action: none;
    transition:
      transform var(--dur-hover) ease-out,
      border-color var(--dur-hover) ease-out;
  }

  .asset-chip:hover {
    transform: translateY(-2px);
    border-color: rgb(77 163 255 / 0.55);
  }

  .asset-chip:active {
    cursor: grabbing;
  }

  .asset-chip img {
    width: 48px;
    height: 48px;
    object-fit: contain;
    image-rendering: pixelated;
    pointer-events: none;
  }

  .asset-name {
    font-size: 12px;
    line-height: 1.3;
    text-align: center;
  }

  .asset-licence {
    position: absolute;
    top: 5px;
    inset-inline-end: 5px;
    padding: 1px 5px;
    border-radius: var(--pill);
    font-size: 10px;
    color: var(--good);
    background: rgb(62 207 110 / 0.12);
    border: 1px solid rgb(62 207 110 / 0.3);
  }

  .panel-note {
    margin: -6px 0 0;
    color: var(--muted);
    font-size: 12px;
    line-height: 1.6;
  }

  .sentence-preview {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 12px;
    border-radius: var(--radius-card);
    border: 1px dashed rgb(183 140 255 / 0.45);
    background: rgb(183 140 255 / 0.08);
    color: var(--text);
    font-size: 13px;
    line-height: 1.7;
  }

  .sentence-preview :global(.icon) {
    color: var(--ai);
    margin-top: 2px;
  }

  .ai-preview {
    display: grid;
    place-items: center;
    padding: 14px 0 4px;
  }

  .ai-orb {
    width: 56px;
    height: 56px;
    display: grid;
    place-items: center;
    border-radius: 50%;
    color: var(--ai);
    background: radial-gradient(circle at 35% 30%, rgb(183 140 255 / 0.35), rgb(183 140 255 / 0.08));
    border: 1px solid rgb(183 140 255 / 0.4);
  }

  .coming-badge {
    align-self: flex-start;
    padding: 2px 9px;
    border-radius: var(--pill);
    font-size: 12px;
    color: var(--info);
    background: rgb(77 163 255 / 0.12);
    border: 1px solid rgb(77 163 255 / 0.32);
  }

  .tool-dock {
    position: fixed;
    bottom: 40px;
    inset-inline-start: 10px;
    z-index: 12;
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 7px 9px;
    border-radius: var(--radius-card);
    background: rgb(29 32 41 / 0.9);
    border: 1px solid var(--border);
    box-shadow: var(--shadow-panel);
    backdrop-filter: blur(10px);
  }

  .dock-row {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .dock-label {
    font-size: 11px;
    color: var(--muted);
    margin-inline-end: 2px;
    white-space: nowrap;
  }

  .dock-divider {
    width: 1px;
    height: 18px;
    background: var(--border);
    margin-inline: 3px;
  }

  .tool-btn {
    width: 30px;
    height: 30px;
    display: grid;
    place-items: center;
    border: 1px solid transparent;
    border-radius: 7px;
    background: transparent;
    color: var(--muted);
    cursor: pointer;
    transition:
      background var(--dur-hover) ease-out,
      color var(--dur-hover) ease-out,
      border-color var(--dur-hover) ease-out;
  }

  .tool-btn:hover {
    background: var(--surface-2);
    color: var(--text);
  }

  .tool-btn.active {
    background: rgb(255 176 32 / 0.16);
    border-color: rgb(255 176 32 / 0.55);
    color: var(--accent);
  }

  .tilemap-card {
    gap: 8px;
  }
  .tilemap-tabs {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 4px;
  }
  .zone-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    font-size: 11px;
    color: var(--muted);
  }
  .zone-card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 7px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: rgb(20 22 30 / 0.45);
  }
  .zone-foot {
    display: flex;
    align-items: flex-end;
    gap: 6px;
  }
  .component-add.small {
    padding: 4px 8px;
    font-size: 10px;
  }
  .component-add.danger {
    color: #ff8e8e;
    border-color: rgb(255 93 93 / 0.45);
  }
  .tilemap-tab {
    border: 1px solid var(--line, #2c3245);
    background: transparent;
    color: var(--muted, #9aa3bd);
    font-size: 10px;
    padding: 5px 4px;
    border-radius: 7px;
    cursor: pointer;
    font-family: inherit;
  }
  .tilemap-tab.active {
    background: rgb(255 176 32 / 0.16);
    border-color: var(--accent, #ffb020);
    color: var(--text, #f4f6ff);
  }
  .prop-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 4px 8px;
  }
  .autotile-editor {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .autotile-grid {
    display: grid;
    grid-template-columns: repeat(3, 26px);
    gap: 3px;
  }
  .autotile-bit,
  .autotile-center {
    width: 26px;
    height: 26px;
    border-radius: 5px;
    border: 1px solid var(--line, #2c3245);
    background: #1a1d29;
    color: #8e97b3;
    font-size: 8px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    font-family: inherit;
  }
  .autotile-bit.on {
    background: rgb(77 163 255 / 0.28);
    border-color: #4da3ff;
    color: #dbeaff;
  }
  .autotile-center {
    background: #2f3548;
    border-color: #566180;
    cursor: default;
  }
  .autotile-readout {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 11px;
    color: var(--muted, #9aa3bd);
  }
  .autotile-readout b {
    color: var(--text, #f4f6ff);
  }
  .autotile-strip {
    display: grid;
    grid-template-columns: repeat(8, 1fr);
    gap: 3px;
    max-height: 190px;
    overflow: auto;
    padding-inline-end: 2px;
  }
  .autotile-tile {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 2px;
    border-radius: 4px;
    border: 1px solid transparent;
    background: #1a1d29;
    cursor: pointer;
  }
  .autotile-tile svg rect {
    fill: #7fa6e8;
  }
  .autotile-tile.active {
    border-color: var(--accent, #ffb020);
    background: rgb(255 176 32 / 0.18);
  }
  .autotile-tile.active svg rect {
    fill: #ffd37a;
  }
  .locked-note {
    color: #ffcf7a;
  }
  .tile-swatch {
    width: 30px;
    height: 30px;
    padding: 2px;
    border: 1px solid var(--border);
    border-radius: 7px;
    background: var(--surface-2);
    cursor: pointer;
    transition:
      border-color var(--dur-hover) ease-out,
      transform var(--dur-hover) ease-out;
  }

  .tile-swatch:hover {
    transform: translateY(-1px);
  }

  .tile-swatch.active {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px rgb(255 176 32 / 0.28);
  }

  .tile-swatch img {
    width: 100%;
    height: 100%;
    object-fit: contain;
    image-rendering: pixelated;
    display: block;
    pointer-events: none;
  }

  .layer-chip {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 28px;
    padding-inline: 8px;
    border: 1px solid var(--border);
    border-radius: var(--pill);
    background: transparent;
    color: var(--muted);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
    white-space: nowrap;
    transition:
      background var(--dur-hover) ease-out,
      color var(--dur-hover) ease-out,
      border-color var(--dur-hover) ease-out;
  }

  .layer-chip:hover {
    color: var(--text);
    background: var(--surface-2);
  }

  .layer-chip.active {
    color: var(--text);
    background: var(--surface-2);
    border-color: rgb(77 163 255 / 0.6);
  }

  .layer-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--good);
  }

  .layer-chip.kind-decoration .layer-dot {
    background: var(--info);
  }

  .layer-chip.kind-collision .layer-dot {
    background: var(--bad);
  }

  .drag-ghost {
    position: fixed;
    z-index: 40;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px 6px 6px;
    border-radius: 10px;
    background: rgb(38 42 54 / 0.96);
    border: 1px solid var(--border);
    box-shadow: var(--shadow-panel);
    color: var(--muted);
    font-size: 12px;
    pointer-events: none;
    opacity: 0.92;
  }

  .drag-ghost.over {
    border-color: var(--accent);
    color: var(--text);
  }

  .drag-ghost img {
    width: 30px;
    height: 30px;
    object-fit: contain;
    image-rendering: pixelated;
  }

  .statusbar {
    position: fixed;
    inset-inline: 0;
    bottom: 0;
    height: 32px;
    z-index: 20;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding-inline: 8px;
    background: rgb(29 32 41 / 0.9);
    border-top: 1px solid var(--border);
    backdrop-filter: blur(12px);
    font-size: 12px;
    color: var(--muted);
  }

  .strip-group {
    display: flex;
    align-items: center;
    gap: 2px;
    min-width: 0;
  }

  .strip-end {
    gap: 14px;
    padding-inline-end: 4px;
  }

  .strip-btn {
    width: 28px;
    height: 26px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--muted);
    cursor: pointer;
    transition:
      background var(--dur-hover) ease-out,
      color var(--dur-hover) ease-out;
  }

  .strip-btn:hover {
    background: var(--surface-2);
    color: var(--text);
  }

  .zoom-readout {
    min-width: 44px;
    text-align: center;
    font-variant-numeric: tabular-nums;
    color: var(--text);
    font-size: 12px;
  }

  .strip-toggle {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 26px;
    padding-inline: 8px;
    margin-inline-start: 6px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: transparent;
    color: var(--muted);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
    transition:
      background var(--dur-hover) ease-out,
      color var(--dur-hover) ease-out,
      border-color var(--dur-hover) ease-out;
  }

  .strip-toggle.on {
    color: var(--text);
    background: var(--surface-2);
    border-color: rgb(77 163 255 / 0.45);
  }

  .status-item {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    white-space: nowrap;
  }

  .status-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--info);
  }

  .status-dot.playing {
    background: var(--good);
    box-shadow: 0 0 0 3px rgb(62 207 110 / 0.18);
  }

  .renderer-item {
    font-variant-numeric: tabular-nums;
  }

  .toast {
    position: fixed;
    left: 50%;
    bottom: 46px;
    transform: translate(-50%, 10px);
    max-width: min(480px, calc(100vw - 32px));
    padding: 9px 16px;
    border-radius: var(--pill);
    border: 1px solid var(--border);
    background: var(--surface-2);
    color: var(--text);
    font-size: 13px;
    box-shadow: var(--shadow-panel);
    opacity: 0;
    pointer-events: none;
    transition:
      opacity var(--dur-toast-in) ease-out,
      transform var(--dur-toast-in) ease-out;
    z-index: 30;
  }

  .toast.show {
    opacity: 1;
    transform: translate(-50%, 0);
  }

  .creator {
    position: fixed;
    bottom: 40px;
    inset-inline-end: 68px;
    color: var(--muted);
    opacity: 0.55;
    font-size: 12px;
    pointer-events: none;
    z-index: 2;
  }

  @keyframes play-pulse {
    0%,
    100% {
      box-shadow: 0 0 0 0 rgb(255 176 32 / 0.3);
    }
    50% {
      box-shadow: 0 0 0 6px rgb(255 176 32 / 0);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .play-btn {
      animation: none;
    }
  }

  .asset-import-row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-bottom: 8px;
  }
  .asset-import-btn,
  .asset-folder-btn {
    flex: 1 1 40%;
    min-height: 32px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: linear-gradient(180deg, #ffc24d, #ffb020);
    color: #1b1200;
    font: inherit;
    font-size: 11.5px;
    font-weight: 700;
    cursor: pointer;
  }
  .asset-folder-btn {
    background: transparent;
    color: var(--text);
    font-weight: 600;
  }
  .asset-search {
    width: 100%;
    height: 30px;
    margin-bottom: 7px;
    padding: 0 9px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--bg);
    color: var(--text);
    font: inherit;
    font-size: 12px;
  }
  .asset-filter-row {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-bottom: 6px;
  }
  .filter-chip {
    min-height: 24px;
    padding: 0 8px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--muted);
    font: inherit;
    font-size: 10.5px;
    cursor: pointer;
  }
  .filter-chip.active {
    border-color: transparent;
    background: rgb(98 177 255 / 0.22);
    color: #bfe0ff;
    font-weight: 700;
  }
  .filter-chip.subtle.active {
    background: rgb(255 176 32 / 0.18);
    color: #ffd28a;
  }
  .asset-chip img {
    animation: asset-bob 2.8s ease-in-out infinite;
  }
  .asset-chip:nth-child(2n) img {
    animation-delay: -0.9s;
  }
  .asset-chip:nth-child(3n) img {
    animation-delay: -1.7s;
  }
  .asset-chip:hover img {
    animation-play-state: paused;
    transform: translateY(-2px) scale(1.06);
  }
  @keyframes asset-bob {
    0%,
    100% {
      transform: translateY(0);
    }
    50% {
      transform: translateY(-1.5px);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .asset-chip img {
      animation: none;
    }
  }
  .visually-hidden {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
    white-space: nowrap;
  }
</style>
