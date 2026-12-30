export type Lang = 'fa' | 'en';
export type ChoiceId = 'template' | 'continue' | 'empty';
export type ToastId = ChoiceId;
export type RailSection = 'scene' | 'assets' | 'animation' | 'ui' | 'behaviour' | 'sound' | 'effects' | 'enemies' | 'story' | 'ai';
export type AiPresetId = 'patrol' | 'chase' | 'flee' | 'guard' | 'shoot' | 'leap';
export type ParticlePresetId = 'explosion' | 'sparkle' | 'dust' | 'rain' | 'snow' | 'fireflies';
export type WeatherKindId = 'none' | 'rain' | 'snow' | 'fireflies';
export type SynthPresetId = 'jump' | 'coin' | 'hit' | 'explosion' | 'powerup' | 'laser' | 'click' | 'step' | 'checkpoint' | 'select';
export type ToolId = 'select' | 'brush' | 'fill' | 'rect' | 'eraser' | 'eyedropper';
export type BehaviourTriggerId =
  | 'onStart'
  | 'onUpdate'
  | 'onKeyPressed'
  | 'onCollide'
  | 'onTriggerEnter'
  | 'onTriggerExit'
  | 'onCollect'
  | 'onBlockOnTarget'
  | 'onHealthZero'
  | 'onVariableChanged'
  | 'onTimer'
  | 'onEvent';
export type BehaviourActionId =
  | 'moveWithKeys'
  | 'jump'
  | 'addToVariable'
  | 'takeDamage'
  | 'changeScene'
  | 'reachGoal'
  | 'playSound'
  | 'stopSound'
  | 'playMusic'
  | 'destroySelf'
  | 'patrol'
  | 'cameraShake'
  | 'cameraPan'
  | 'cameraZoom'
  | 'cameraFollow'
  | 'changeVariable'
  | 'wait'
  | 'tweenTo'
  | 'spawn'
  | 'broadcastEvent'
  | 'chasePlayer'
  | 'wander'
  | 'shootAtPlayer'
  | 'changeSceneIf'
  | 'burst'
  | 'hitStop'
  | 'flash'
  | 'squash'
  | 'tweenScale'
  | 'tweenOpacity';

export interface BehaviourUiCopy {
  targetGlobal: string;
  globalName: string;
  rulesSuffix: string;
  create: string;
  builderTitle: string;
  noCards: string;
  addCard: string;
  when: string;
  then: string;
  cardError: string;
  dragHint: string;
  keyAction: string;
  tag: string;
  speed: string;
  power: string;
  variable: string;
  amount: string;
  scene: string;
  clip: string;
  volume: string;
  crossfade: string;
  strength: string;
  duration: string;
  panX: string;
  panY: string;
  zoom: string;
  followTarget: string;
  x: string;
  y: string;
  timerSeconds: string;
  eventName: string;
  varOp: string;
  value: string;
  valueMax: string;
  waitSeconds: string;
  tweenDuration: string;
  spawnEntity: string;
  consumeKey: string;
  spawnSpread: string;
  variablesTitle: string;
  variableName: string;
  variableType: string;
  variableScope: string;
  variableValue: string;
  persistent: string;
  addVariable: string;
  deleteVariable: string;
  scopeGlobal: string;
  scopeScene: string;
  varOps: Record<'set' | 'add' | 'sub' | 'mul' | 'div' | 'random', string>;
  varTypes: Record<'number' | 'bool' | 'text' | 'list', string>;
  codeMode: string;
  codeTitle: string;
  codeLanguage: string;
  codeJs: string;
  codeTs: string;
  codeApply: string;
  codeClear: string;
  codeClose: string;
  codeHint: string;
  codeHasScript: string;
  codeNoScript: string;
  triggers: Record<BehaviourTriggerId, string>;
  actions: Record<BehaviourActionId, string>;
}

export interface EffectsUiCopy {
  title: string;
  subtitle: string;
  qualityTitle: string;
  qualityHigh: string;
  qualityLow: string;
  qualityHint: string;
  stress: string;
  stressHint: string;
  fps: string;
  particleCount: string;
  presetsTitle: string;
  presetsHint: string;
  presets: Record<ParticlePresetId, string>;
  previewTitle: string;
  previewHint: string;
  emitterTitle: string;
  emitterHint: string;
  addEmitter: string;
  emitterPreset: string;
  rate: string;
  lifetime: string;
  speed: string;
  spread: string;
  size: string;
  color: string;
  active: string;
  visualOnly: string;
  weatherTitle: string;
  weatherHint: string;
  weatherKind: string;
  weatherIntensity: string;
  weatherWind: string;
  weatherKinds: Record<WeatherKindId, string>;
}

export type StoryTabId = 'dialogue' | 'quests' | 'inventory' | 'save';
export type ItemKindId = 'consumable' | 'equip' | 'key';

export interface StoryUiCopy {
  title: string;
  subtitle: string;
  tabs: Record<StoryTabId, string>;
  newDialogue: string;
  deleteDialogue: string;
  dialogueName: string;
  startNode: string;
  addNode: string;
  deleteNode: string;
  speaker: string;
  textFa: string;
  textEn: string;
  nextNode: string;
  noNext: string;
  choices: string;
  addChoice: string;
  deleteChoice: string;
  choiceFa: string;
  choiceEn: string;
  condition: string;
  conditionNone: string;
  conditionVariable: string;
  conditionItem: string;
  conditionThreshold: string;
  conditionCount: string;
  effects: string;
  addEffect: string;
  removeEffect: string;
  effectVariable: string;
  effectItem: string;
  effectQuest: string;
  effectAmount: string;
  effectCount: string;
  effectValue: string;
  effectAddVariable: string;
  effectSetVariable: string;
  effectGiveItem: string;
  effectStartQuest: string;
  effectCompleteQuest: string;
  previewTitle: string;
  previewHint: string;
  previewRestart: string;
  previewDoneLabel: string;
  warningsTitle: string;
  noWarnings: string;
  npcTitle: string;
  npcHint: string;
  npcNoEntity: string;
  npcAdd: string;
  npcRemove: string;
  npcDialogue: string;
  npcPromptFa: string;
  npcPromptEn: string;
  npcRange: string;
  npcAttached: string;
  questsTitle: string;
  questsHint: string;
  newQuest: string;
  deleteQuest: string;
  questNameFa: string;
  questNameEn: string;
  stepsTitle: string;
  addStep: string;
  deleteStep: string;
  stepFa: string;
  stepEn: string;
  stepVariable: string;
  stepTarget: string;
  rewardTitle: string;
  rewardVariable: string;
  rewardAmount: string;
  rewardItem: string;
  rewardItemNone: string;
  rewardItemCount: string;
  questEmpty: string;
  inventoryTitle: string;
  inventoryHint: string;
  newItem: string;
  deleteItem: string;
  itemNameFa: string;
  itemNameEn: string;
  itemDescFa: string;
  itemDescEn: string;
  itemKind: string;
  itemStack: string;
  itemUseVariable: string;
  itemUseNone: string;
  itemUseAmount: string;
  itemEmpty: string;
  gridTitle: string;
  gridEmpty: string;
  use: string;
  equip: string;
  equipped: string;
  stackLabel: string;
  kinds: Record<ItemKindId, string>;
  runtimeQuestTitle: string;
  runtimeInventoryTitle: string;
  runtimePromptKey: string;
  runtimeDialogueNext: string;
  runtimeDialogueClose: string;
  runtimeUse: string;
  runtimeEquip: string;
  runtimeEquipped: string;
  saveUi: SaveUiCopy;
}

export interface SaveUiCopy {
  title: string;
  subtitle: string;
  slotsTitle: string;
  slotsHint: string;
  persistScene: string;
  persistSceneHint: string;
  persistStory: string;
  persistStoryHint: string;
  autosave: string;
  autosaveHint: string;
  saveSlots: string;
  saveSlotsHint: string;
  mapTitle: string;
  mapHint: string;
  mapNameFa: string;
  mapNameEn: string;
  createMap: string;
  nodesTitle: string;
  addNode: string;
  removeNode: string;
  nodeScene: string;
  nodeTitleFa: string;
  nodeTitleEn: string;
  unlockVariable: string;
  unlockNone: string;
  starsVariable: string;
  starsNone: string;
  previewTitle: string;
  previewLocked: string;
  previewStars: string;
  mapEmpty: string;
}

export interface EnemyUiCopy {
  title: string;
  subtitle: string;
  globalDifficulty: string;
  difficultyHint: string;
  brainsTitle: string;
  noEnemy: string;
  addBrain: string;
  addBoss: string;
  selectedHint: string;
  presetTitle: string;
  presetHint: string;
  presets: Record<AiPresetId, string>;
  sentences: Record<AiPresetId, string>;
  tuningTitle: string;
  perception: string;
  speed: string;
  enemyDifficulty: string;
  attackRange: string;
  cooldown: string;
  projectileSpeed: string;
  lineOfSight: string;
  projectile: string;
  none: string;
  waypointsTitle: string;
  waypointsHint: string;
  waypointEdit: string;
  waypointDone: string;
  waypointClear: string;
  waypointCount: string;
  bossTitle: string;
  bossHint: string;
  phaseName: string;
  phaseHp: string;
  phaseInterval: string;
  addPhase: string;
  removePhase: string;
  addBossCard: string;
  removeCard: string;
  action: string;
  targetEntity: string;
  seconds: string;
  speedValue: string;
  strength: string;
  duration: string;
  spread: string;
  clip: string;
  volume: string;
  actions: Record<
    'shootAtPlayer' | 'spawn' | 'playSound' | 'wait' | 'patrol' | 'chasePlayer' | 'cameraShake',
    string
  >;
  applyFailed: string;
  difficultyLabel: string;
  waypointHintCanvas: string;
}

export interface ChoiceCopy {
  badge: string;
  title: string;
  desc: string;
  action: string;
}

export interface EditorCopy {
  projectLabel: string;
  sceneFallback: string;
  homeLabel: string;
  backHomeHint: string;
  undo: string;
  redo: string;
  play: string;
  stop: string;
  export: string;
  close: string;
  rail: Record<RailSection, string>;
  panels: Record<RailSection, string>;
  uiUi: {
    title: string;
    subtitle: string;
    screens: string;
    newScreen: string;
    deleteScreen: string;
    screenName: string;
    screenKind: string;
    frame: string;
    framePc: string;
    framePhone: string;
    framePhoneLandscape: string;
    palette: string;
    properties: string;
    noWidget: string;
    widgetName: string;
    label: string;
    labelEn: string;
    x: string;
    y: string;
    width: string;
    height: string;
    fontSize: string;
    anchor: string;
    binding: string;
    bindingNone: string;
    bindingVariable: string;
    bindingHearts: string;
    bindingTimer: string;
    variable: string;
    action: string;
    actionNone: string;
    actionStartGame: string;
    actionPause: string;
    actionResume: string;
    actionRestart: string;
    actionWin: string;
    actionChangeScene: string;
    actionOpenScreen: string;
    actionCloseScreen: string;
    actionToggleLanguage: string;
    actionVolumeUp: string;
    actionVolumeDown: string;
    actionUndo: string;
    actionNextLevel: string;
    actionStartScene: string;
    targetScene: string;
    targetScreen: string;
    imageAsset: string;
    noImage: string;
    style: string;
    deleteWidget: string;
    safeAreaNote: string;
    kinds: Record<'text' | 'button' | 'bar' | 'image' | 'joystick', string>;
    anchors: Record<'topLeft' | 'topCenter' | 'topRight' | 'middleLeft' | 'center' | 'middleRight' | 'bottomLeft' | 'bottomCenter' | 'bottomRight', string>;
    styles: Record<'primary' | 'secondary' | 'ghost' | 'danger', string>;
    screenKinds: Record<'hud' | 'mainMenu' | 'pause' | 'win' | 'lose' | 'settings', string>;
  };
  comingSoon: string;
  sceneSizeLabel: string;
  sceneSizeValue: string;
  zoomIn: string;
  zoomOut: string;
  resetView: string;
  grid: string;
  statusDraft: string;
  statusPlaying: string;
  rendererLabel: string;
  webglLabel: string;
  canvas2dLabel: string;
  assetsPreviewNote: string;
  assetsUi: {
    importOpen: string;
    importFolder: string;
    importTitle: string;
    importDrop: string;
    chooseFiles: string;
    modeNone: string;
    modeGrid: string;
    modeAuto: string;
    modeSheet: string;
    rows: string;
    cols: string;
    trim: string;
    preview: string;
    framesCount: string;
    animationsLabel: string;
    importFrames: string;
    failuresTitle: string;
    warningsTitle: string;
    oversizedTitle: string;
    oversizedBody: string;
    resizeImport: string;
    licenceReminder: string;
    duplicateSkipped: string;
    importDone: string;
    importing: string;
    processing: string;
    searchPlaceholder: string;
    catAll: string;
    catCharacters: string;
    catItems: string;
    catScenery: string;
    catImported: string;
    styleAll: string;
    stylePixel: string;
    styleSmooth: string;
    emptySearch: string;
    close: string;
  };
  pixelUi: {
    open: string;
    title: string;
    subtitle: string;
    pencil: string;
    eraser: string;
    fill: string;
    line: string;
    rect: string;
    eyedropper: string;
    mirrorX: string;
    mirrorY: string;
    palette: string;
    extractPalette: string;
    onion: string;
    frames: string;
    addFrame: string;
    duplicateFrame: string;
    deleteFrame: string;
    zoomIn: string;
    zoomOut: string;
    play: string;
    stop: string;
    fps: string;
    loop: string;
    save: string;
    saving: string;
    cancel: string;
    nameLabel: string;
    defaultName: string;
    shortcutHint: string;
    savedToast: string;
  };
  animationUi: {
    title: string;
    note: string;
    animations: string;
    newAnimation: string;
    name: string;
    asset: string;
    frames: string;
    fps: string;
    loopMode: string;
    loop: string;
    once: string;
    pingPong: string;
    blend: string;
    snap: string;
    crossfade: string;
    onion: string;
    preview: string;
    play: string;
    pause: string;
    events: string;
    addEvent: string;
    eventFrame: string;
    eventKind: string;
    toggleFrameHint: string;
    delete: string;
    stateMachines: string;
    newMachine: string;
    ownerPlayer: string;
    initial: string;
    states: string;
    addState: string;
    stateName: string;
    stateAnimation: string;
    transitions: string;
    addTransition: string;
    when: string;
    toState: string;
    condition: string;
    keyAction: string;
    eventTag: string;
    remove: string;
    warnings: string;
    needAnimation: string;
  };
  cameraUi: {
    title: string;
    follow: string;
    stiffness: string;
    lookahead: string;
    deadzoneX: string;
    deadzoneY: string;
    bounds: string;
    zoom: string;
    pixelPerfect: string;
    shakeDecay: string;
    zoomZones: string;
    addZone: string;
    removeZone: string;
    zoneX: string;
    zoneY: string;
    zoneWidth: string;
    zoneHeight: string;
    zoneZoom: string;
    previewLabel: string;
    targetTitle: string;
    addTarget: string;
    weight: string;
    targetLookahead: string;
  };
  tilemapUi: {
    layerSettings: string;
    tileProperties: string;
    autotileRules: string;
    layer: string;
    opacity: string;
    locked: string;
    parallaxX: string;
    parallaxY: string;
    autotile: string;
    autotileNone: string;
    autotileFull: string;
    autotileBlob: string;
    solid: string;
    oneWay: string;
    slope: string;
    slopeNone: string;
    slopeUpRight: string;
    slopeUpLeft: string;
    hazard: string;
    trigger: string;
    ladder: string;
    ice: string;
    conveyor: string;
    resetProperties: string;
    autotileNote: string;
    maskLabel: string;
    variantLabel: string;
    blobSet: string;
    minimap: string;
    lockedHint: string;
  };
  soundUi: {
    title: string;
    subtitle: string;
    busesTitle: string;
    master: string;
    music: string;
    sfx: string;
    ui: string;
    mutedOnBlur: string;
    crossfade: string;
    loopStart: string;
    loopEnd: string;
    sceneMusic: string;
    sceneMusicNone: string;
    libraryTitle: string;
    libraryNote: string;
    play: string;
    stop: string;
    synthTitle: string;
    synthNote: string;
    pitch: string;
    length: string;
    addToProject: string;
    adding: string;
    waveform: string;
    savedToast: string;
    presets: Record<SynthPresetId, string>;
  };
  behaviourPreview: string;
  editorHint: string;
  undoEmpty: string;
  redoEmpty: string;
  saveStub: string;
  playStub: string;
  exportStub: string;
  savedToast: string;
  saveFailed: string;
  autosavedToast: string;
  agentCursor: string;
  agentUi: {
    title: string;
    subtitle: string;
    comingNote: string;
    chatPlaceholder: string;
    send: string;
    stop: string;
    settings: string;
    providerUrl: string;
    model: string;
    apiKey: string;
    keyPlaceholder: string;
    saveKey: string;
    clearKey: string;
    keySavedKeyring: string;
    keySavedMemory: string;
    keyCleared: string;
    costCap: string;
    costSpent: string;
    checklist: string;
    log: string;
    logEmpty: string;
    confirmTitle: string;
    confirmYes: string;
    confirmNo: string;
    undoStep: string;
    playtestPassed: string;
    playtestFailed: string;
    playtestDetail: string;
    coins: string;
    goal: string;
    stopped: string;
    costCapReached: string;
    errorPrefix: string;
    screenshot: string;
    providerReply: string;
    keyMissing: string;
    offlineNote: string;
    toolNames: Record<string, string>;
  };
  exportUi: {
    dialogTitle: string;
    dialogSubtitle: string;
    targetWeb: string;
    targetDesktop: string;
    targetAndroid: string;
    soon: string;
    nameLabel: string;
    iconLabel: string;
    start: string;
    steps: string[];
    exporting: string;
    done: string;
    totalSize: string;
    zipSize: string;
    runNow: string;
    downloadZip: string;
    close: string;
    strippedTitle: string;
    strippedNone: string;
    filesTitle: string;
    warningsTitle: string;
    errorPrefix: string;
    runBlocked: string;
    category: Record<string, string>;
    projectZipTitle: string;
    projectZipExport: string;
    projectZipImport: string;
    projectZipImported: string;
    projectZipError: string;
  };
  runtimeLoading: string;
  runtimeError: string;
  runtimeHint: string;
  runtimeOverlayTitle: string;
  fpsLabel: string;
  tickMsLabel: string;
  drawCallsLabel: string;
  tickLabel: string;
  runtimeGoal: string;
  runtimeStartSubtitle: string;
  runtimeStart: string;
  runtimeStartHint: string;
  runtimeWatchTitle: string;
  runtimeWatchHint: string;
  runtimeScriptErrorTitle: string;
  runtimeScriptErrorHint: string;
  runtimeScriptLine: string;
  runtimeConsoleTitle: string;
  runtimeConsoleClear: string;
  runtimeControls: string;
  runtimeWinTitle: string;
  runtimeWinSubtitle: string;
  runtimeReplay: string;
  hudCoins: string;
  templateName: string;
  emptyName: string;
  tools: Record<ToolId, string>;
  toolsTitle: string;
  layers: Record<'ground' | 'decoration' | 'collision' | 'foreground', string>;
  tilesTitle: string;
  layersTitle: string;
  snap: string;
  dragHint: string;
  tileGrass: string;
  tileSpike: string;
  tileGem: string;
  tileFloor: string;
  tileWall: string;
  tileDoor: string;
  tileTarget: string;
  tileSwitch: string;
  tileSpring: string;
  tileWater: string;
  tileLadder: string;
  tileSlope: string;
  emptySelection: string;
  selectionTitle: string;
  fieldX: string;
  fieldY: string;
  fieldRotation: string;
  fieldScaleX: string;
  fieldScaleY: string;
  fieldOpacity: string;
  undoDone: string;
  redoDone: string;
  nothingToUndo: string;
  nothingToRedo: string;
  commandFailed: string;
  entityLabel: string;
  dragToPlace: string;
  cmdMove: string;
  cmdResize: string;
  cmdRotate: string;
  cmdPaint: string;
  cmdErase: string;
  cmdFill: string;
  cmdPlace: string;
  cmdDelete: string;
  motorTitle: string;
  addMotor: string;
  addBody: string;
  bodyTitle: string;
  cameraTargetTitle: string;
  addCameraTarget: string;
  cameraTargetWeight: string;
  cameraTargetLookahead: string;
  soundEmitterTitle: string;
  addSoundEmitter: string;
  emitterClip: string;
  emitterVolume: string;
  emitterLoop: string;
  emitterSpatial: string;
  motor: Record<
    | 'moveSpeed'
    | 'jumpPower'
    | 'coyoteTime'
    | 'jumpBuffer'
    | 'maxFall'
    | 'gravity'
    | 'fallMultiplier'
    | 'apexHang',
    string
  >;
  body: Record<'width' | 'height' | 'trigger', string>;
  motorFeel: string;
  motorPresets: Record<'snappy' | 'floaty' | 'heavy', string>;
  behaviourUi: BehaviourUiCopy;
  enemyUi: EnemyUiCopy;
  effectsUi: EffectsUiCopy;
  storyUi: StoryUiCopy;
}

export interface Copy {
  langSwitch: string;
  languageLabel: string;
  brandTagline: string;
  eyebrow: string;
  hero: string;
  subtitle: string;
  previewAlt: string;
  creator: string;
  choices: Record<ChoiceId, ChoiceCopy>;
  toast: Record<ToastId, string>;
  homeUi: {
    recentTitle: string;
    recentEmpty: string;
    open: string;
    duplicate: string;
    rename: string;
    delete: string;
    deleteConfirm: string;
    deleteYes: string;
    deleteNo: string;
    renamePrompt: string;
    renameSave: string;
    renameCancel: string;
    recoveryTitle: string;
    recoveryBody: string;
    recoveryNoSaved: string;
    recoveryRestore: string;
    recoveryDiscard: string;
    repairTitle: string;
    repairBody: string;
    repairFresh: string;
    savedAt: string;
  };
  editor: EditorCopy;
}

export const CHOICES: readonly ChoiceId[] = ['template', 'continue', 'empty'];

export const COPY: Record<Lang, Copy> = {
  fa: {
    langSwitch: 'English',
    languageLabel: 'تغییر زبان',
    brandTagline: 'بازی‌ساز دوبعدی',
    eyebrow: 'آماده‌ای بسازی؟',
    hero: 'بازی‌تو بساز',
    subtitle: 'با کشیدن و چیدن، بازی دوبعدی‌ت رو بساز و همون‌جا امتحانش کن.',
    previewAlt: 'پیش‌نمایش قالب پلتفرمر',
    creator: 'ساختهٔ امین',
    choices: {
      template: {
        badge: 'قالب آماده',
        title: 'پلتفرمر کوچولو',
        desc: 'یه مرحلهٔ کوتاه با سکو، سکه و پرش‌های نرم.',
        action: 'باز کردن قالب',
      },
      continue: {
        badge: 'ادامه',
        title: 'ادامهٔ بازی قبلی',
        desc: 'از همون‌جایی که ول کردی ادامه بده.',
        action: 'ادامه بده',
      },
      empty: {
        badge: 'از صفر',
        title: 'بازی خالی',
        desc: 'صفحه‌ای سفید، برای هر بازی‌ای که توی ذهنته.',
        action: 'شروع کن',
      },
    },
    toast: {
      template: 'قالب پلتفرمر توی مرحلهٔ بعد باز می‌شه.',
      continue: 'هنوز بازی ذخیره‌شده‌ای نداری.',
      empty: 'بازی خالی توی مرحلهٔ بعد ساخته می‌شه.',
    },
    homeUi: {
      recentTitle: 'پروژه‌های اخیر',
      recentEmpty: 'هنوز پروژه‌ای ذخیره نکردی؛ با Ctrl+S توی ویرایشگر ذخیره می‌شه.',
      open: 'باز کن',
      duplicate: 'کپی',
      rename: 'تغییر نام',
      delete: 'حذف',
      deleteConfirm: 'این پروژه از لیست اخیرها حذف بشه؟',
      deleteYes: 'بله، حذف کن',
      deleteNo: 'نه',
      renamePrompt: 'اسم تازه',
      renameSave: 'ثبت',
      renameCancel: 'لغو',
      recoveryTitle: 'نسخهٔ ذخیرهٔ خودکار پیدا شد',
      recoveryBody: 'برنامه قبلاً بسته شده بود؛ این تغییرها ذخیره نشده بودن:',
      recoveryNoSaved: 'هنوز نسخهٔ دستی ذخیره نشده بود.',
      recoveryRestore: 'بازیابی کن',
      recoveryDiscard: 'دور بریز',
      repairTitle: 'این فایل پروژه سالم نیست',
      repairBody: 'می‌تونی یه پروژهٔ تازه شروع کنی یا نسخهٔ خودکار رو بازیابی کنی.',
      repairFresh: 'شروع پروژهٔ تازه',
      savedAt: 'ذخیره‌شده',
    },
    editor: {
      projectLabel: 'پروژه',
      sceneFallback: 'صحنهٔ تازه',
      homeLabel: 'برگشت به خانه',
      backHomeHint: 'برگشت به صفحهٔ اول',
      undo: 'واگرد',
      redo: 'دوباره',
      play: 'اجرا کن',
      stop: 'توقف',
      export: 'خروجی بگیر',
      close: 'بستن',
      rail: {
        scene: 'صحنه',
        assets: 'دارایی',
        animation: 'انیمیشن',
        ui: 'چیدمان',
        behaviour: 'رفتار',
        sound: 'صدا',
        effects: 'افکت',
        enemies: 'دشمن',
        story: 'داستان',
        ai: 'دستیار',
      },
      panels: {
        scene: 'اندازهٔ صحنه و تنظیمات چیزی که انتخاب کردی این‌جاست.',
        assets: 'اسپرایت‌ها رو از این‌جا بکش و بذار روی صحنه؛ یا روشون کلیک کن تا وسط صحنه بیان.',
        animation: 'قاب‌های انیمیشن و ماشین حالت شخصیت‌ها این‌جاست.',
        behaviour: 'با کارت‌های «وقتی … آن‌وقت» بدون کد به بازی‌ت منطق بده.',
        sound: 'صدا، موسیقی و افکت‌های بازی رو تنظیم کن و افکت تازه بساز.',
        ui: 'منوها و نوار بازی رو بدون کد بچین: متن، دکمه، نوار و متغیر.',
        effects: 'ذرات، آب‌وهوا و کارت‌های جان‌بخشی مثل لرزش، توقف ضربه، فلش و کشیدگی رو این‌جا تنظیم کن.',
        enemies: 'به هر دشمن یک مغز بده: گشت، تعقیب، فرار، نگهبانی، تیراندازی یا جهش؛ مسیر گشت و مراحل رئیس رو هم همین‌جا بچین.',
        story: 'گفت‌وگو، مأموریت و کیف وسایل بازی رو این‌جا بساز: انتخاب‌ها، شرط‌ها، جایزه و NPC.',
        ai: 'دستیار هنوز راه نیفتاده. وقتی بیاد، با کلید خودت کنار تو بازی می‌سازه.',
      },
      uiUi: {
        title: 'رابط کاربری بازی',
        subtitle: 'منوها، مکث، برد و نوار بازی رو این‌جا بچین؛ هر تغییر با یک واگرد برمی‌گرده.',
        screens: 'صفحه‌ها',
        newScreen: 'صفحهٔ تازه',
        deleteScreen: 'برداشتن صفحه',
        screenName: 'نام صفحه',
        screenKind: 'نوع صفحه',
        frame: 'کادر پیش‌نمایش',
        framePc: 'کامپیوتر ۱۶:۹',
        framePhone: 'موبایل عمودی',
        framePhoneLandscape: 'موبایل افقی',
        palette: 'ابزارها',
        properties: 'تنظیمات ویجت',
        noWidget: 'یه ویجت رو از کادر یا ابزارها انتخاب کن.',
        widgetName: 'نام ویجت',
        label: 'متن',
        labelEn: 'متن انگلیسی',
        x: 'افق',
        y: 'عمق',
        width: 'پهنا',
        height: 'بلندی',
        fontSize: 'اندازهٔ قلم',
        anchor: 'لنگر',
        binding: 'اتصال زنده',
        bindingNone: 'بدون اتصال',
        bindingVariable: 'متغیر',
        bindingHearts: 'قلب‌های بازیکن',
        bindingTimer: 'زمان بازی',
        variable: 'متغیر',
        action: 'کاری که دکمه می‌کنه',
        actionNone: 'هیچی',
        actionStartGame: 'شروع بازی',
        actionPause: 'مکث',
        actionResume: 'ادامه',
        actionRestart: 'از اول',
        actionWin: 'برد',
        actionChangeScene: 'رفتن به صحنه',
        actionOpenScreen: 'باز کردن صفحه',
        actionCloseScreen: 'بستن صفحه',
        actionToggleLanguage: 'تغییر زبان',
        actionVolumeUp: 'صدای بیشتر',
        actionVolumeDown: 'صدای کمتر',
        actionUndo: 'واگرد حرکت',
        actionNextLevel: 'سطح بعد',
        actionStartScene: 'شروع این صحنه',
        targetScene: 'صحنهٔ مقصد',
        targetScreen: 'صفحهٔ مقصد',
        imageAsset: 'تصویر',
        noImage: 'بدون تصویر',
        style: 'حالت دکمه',
        deleteWidget: 'برداشتن ویجت',
        safeAreaNote: 'خط‌چین گوشه‌ها محدودهٔ امن صفحه‌ست.',
        kinds: { text: 'متن', button: 'دکمه', bar: 'نوار', image: 'تصویر', joystick: 'جوی‌استیک' },
        anchors: {
          topLeft: 'بالا چپ',
          topCenter: 'بالا وسط',
          topRight: 'بالا راست',
          middleLeft: 'وسط چپ',
          center: 'وسط',
          middleRight: 'وسط راست',
          bottomLeft: 'پایین چپ',
          bottomCenter: 'پایین وسط',
          bottomRight: 'پایین راست',
        },
        styles: { primary: 'اصلی', secondary: 'معمولی', ghost: 'ساده', danger: 'خطرناک' },
        screenKinds: {
          hud: 'نوار بازی',
          mainMenu: 'منوی اصلی',
          pause: 'مکث',
          win: 'برد',
          lose: 'باخت',
          settings: 'تنظیمات',
        },
      },
      comingSoon: 'به‌زودی',
      sceneSizeLabel: 'اندازهٔ صحنه',
      sceneSizeValue: '۹۶۰ × ۵۴۰ پیکسل',
      zoomIn: 'بزرگ‌نمایی',
      zoomOut: 'کوچک‌نمایی',
      resetView: 'برگشت به وسط',
      grid: 'شبکه',
      statusDraft: 'پیش‌نویس',
      statusPlaying: 'در حال اجرا',
      rendererLabel: 'رندر',
      webglLabel: 'WebGL2',
      canvas2dLabel: 'Canvas2D',
      assetsPreviewNote: 'همه CC0 هستن؛ منبع و مجوزشون ثبت شده.',
      assetsUi: {
        importOpen: 'آوردن تصویر',
        importFolder: 'آوردن پوشه',
        importTitle: 'آوردن هنر به بازی',
        importDrop: 'فایل‌ها رو بکش و بذار اینجا — PNG، JPG، WebP، GIF یا شیت با JSON',
        chooseFiles: 'انتخاب فایل',
        modeNone: 'تک‌تصویر',
        modeGrid: 'خانه‌بندی',
        modeAuto: 'برش خودکار',
        modeSheet: 'از روی JSON شیت',
        rows: 'ردیف‌ها',
        cols: 'ستون‌ها',
        trim: 'حاشیه‌های خالی بریده بشه',
        preview: 'پیش‌نمایش برش‌ها',
        framesCount: 'قاب',
        animationsLabel: 'انیمیشن‌ها',
        importFrames: 'بیار توی پروژه',
        failuresTitle: 'این فایل‌ها نیومدن',
        warningsTitle: 'نکته‌ها',
        oversizedTitle: 'تصویر بزرگ‌تر از حده',
        oversizedBody: 'برای اینکه بازی رو سنگین نکنه باید کوچک‌ترش کنیم؛ با اجازهٔ خودت.',
        resizeImport: 'کوچک‌ش کن و بیار',
        licenceReminder: 'فقط فایلی رو بیار که اجازهٔ استفاده‌ش رو داری.',
        duplicateSkipped: 'تکراری بود، رد شد',
        importDone: '{n} تصویر اضافه شد.',
        importing: 'در حال آوردن…',
        processing: 'در حال بررسی فایل‌ها…',
        searchPlaceholder: 'جست‌وجوی دارایی…',
        catAll: 'همه',
        catCharacters: 'شخصیت‌ها',
        catItems: 'آیتم‌ها',
        catScenery: 'زمین و صحنه',
        catImported: 'آورده‌شده',
        styleAll: 'همهٔ سبک‌ها',
        stylePixel: 'پیکسلی',
        styleSmooth: 'نرم',
        emptySearch: 'چیزی با این فیلتر پیدا نشد.',
        close: 'بستن',
      },
      pixelUi: {
        open: 'طراحی پیکسلی',
        title: 'کارگاه پیکسل',
        subtitle: 'با مداد بکش؛ هر کشیدن یه قدم واگرد داره.',
        pencil: 'مداد',
        eraser: 'پاک‌کن',
        fill: 'سطل رنگ',
        line: 'خط',
        rect: 'مستطیل',
        eyedropper: 'قطره‌چکان',
        mirrorX: 'قرینهٔ افقی',
        mirrorY: 'قرینهٔ عمودی',
        palette: 'رنگ‌ها',
        extractPalette: 'رنگ‌ها رو از تصویر بردار',
        onion: 'پوست‌پیاز',
        frames: 'قاب‌ها',
        addFrame: 'قاب تازه',
        duplicateFrame: 'کپی قاب',
        deleteFrame: 'حذف قاب',
        zoomIn: 'بزرگ‌تر',
        zoomOut: 'کوچک‌تر',
        play: 'پخش',
        stop: 'ایست',
        fps: 'سرعت',
        loop: 'تکرار',
        save: 'ذخیرهٔ اسپرایت',
        saving: 'در حال ذخیره…',
        cancel: 'بستن',
        nameLabel: 'اسم اسپرایت',
        defaultName: 'اسپرایت من',
        shortcutHint: 'میان‌برها: B مداد، E پاک‌کن، G سطل، L خط، R مستطیل، I قطره‌چکان، M قرینه، Ctrl+Z واگرد',
        savedToast: 'اسپرایت ذخیره شد.',
      },
      animationUi: {
        title: 'انیمیشن‌ها',
        note: 'قاب‌ها رو انتخاب کن، سرعت رو تنظیم کن و با ماشین حالت حرکت شخصیت رو بساز.',
        animations: 'کلیپ‌های انیمیشن',
        newAnimation: 'انیمیشن تازه',
        name: 'اسم',
        asset: 'تصویر',
        frames: 'قاب‌های تصویر',
        fps: 'سرعت (FPS)',
        loopMode: 'تکرار',
        loop: 'حلقه',
        once: 'یک‌بار',
        pingPong: 'رفت‌وبرگشت',
        blend: 'ترکیب قاب‌ها',
        snap: 'یک‌ضرب',
        crossfade: 'محو نرم',
        onion: 'پوست‌پیاز',
        preview: 'پیش‌نمایش',
        play: 'پخش',
        pause: 'ایست',
        events: 'رخداد قاب‌ها',
        addEvent: 'رخداد تازه',
        eventFrame: 'قاب',
        eventKind: 'رخداد',
        toggleFrameHint: 'روی قاب‌های تصویر بزن تا وارد کلیپ بشن یا خارج بشن.',
        delete: 'حذف',
        stateMachines: 'ماشین‌های حالت',
        newMachine: 'ماشین حالت تازه',
        ownerPlayer: 'بازیکن',
        initial: 'حالت شروع',
        states: 'حالت‌ها',
        addState: 'حالت تازه',
        stateName: 'اسم حالت',
        stateAnimation: 'انیمیشن',
        transitions: 'گذارها',
        addTransition: 'گذار تازه',
        when: 'وقتی',
        toState: 'برو به',
        condition: 'شرط',
        keyAction: 'کلید',
        eventTag: 'رخداد',
        remove: 'برداشتن',
        warnings: 'هشدار',
        needAnimation: 'اول یه انیمیشن بساز.',
      },
      cameraUi: {
        title: 'دوربین',
        follow: 'دنبال بازیکن بره',
        stiffness: 'نرمی حرکت',
        lookahead: 'نگاه به جلو',
        deadzoneX: 'حاشیهٔ افقی',
        deadzoneY: 'حاشیهٔ عمودی',
        bounds: 'محدود به صحنه',
        zoom: 'زوم پایه',
        pixelPerfect: 'پیکسل‌کامل (بدون لرزش تصویر)',
        shakeDecay: 'افت لرزش',
        zoomZones: 'نواحی زوم',
        addZone: 'ناحیهٔ زوم تازه',
        removeZone: 'برداشتن ناحیه',
        zoneX: 'افق ناحیه',
        zoneY: 'عمق ناحیه',
        zoneWidth: 'پهنای ناحیه',
        zoneHeight: 'بلندی ناحیه',
        zoneZoom: 'زوم ناحیه',
        previewLabel: 'کادر دوربین',
        targetTitle: 'هدف دوربین',
        addTarget: 'افزودن هدف دوربین',
        weight: 'وزن',
        targetLookahead: 'نگاه به جلو',
      },
      tilemapUi: {
        layerSettings: 'تنظیمات لایه',
        tileProperties: 'ویژگی کاشی',
        autotileRules: 'قانون خودکارسازی',
        layer: 'لایه',
        opacity: 'شفافیت',
        locked: 'قفل',
        parallaxX: 'پارالاکس افقی',
        parallaxY: 'پارالاکس عمودی',
        autotile: 'خودکارسازی کاشی',
        autotileNone: 'بدون',
        autotileFull: '۲۵۶ حالتی',
        autotileBlob: '۴۷ حالتی',
        solid: 'توپر',
        oneWay: 'یک‌طرفه',
        slope: 'شیب',
        slopeNone: 'بدون شیب',
        slopeUpRight: 'بالا به راست',
        slopeUpLeft: 'بالا به چپ',
        hazard: 'خطرناک',
        trigger: 'محرک',
        ladder: 'نردبان',
        ice: 'یخ',
        conveyor: 'نوار متحرک',
        resetProperties: 'برگشت به پیش‌فرض',
        autotileNote: 'همسایه‌ها رو بزن تا شکل کاشی زنده عوض بشه.',
        maskLabel: 'ماسک',
        variantLabel: 'شکل',
        blobSet: 'مجموعهٔ ۴۷ تایی',
        minimap: 'نقشهٔ کوچک صحنه',
        lockedHint: 'این لایه قفله؛ برای نقاشی اول بازش کن.',
      },
      behaviourPreview: 'وقتی پریدی، صدای پرش پخش کن',
      editorHint: 'با کشیدن صحنه جابه‌جا کن؛ با چرخ ماوس زوم کن.',
      undoEmpty: 'چیزی برای واگرد نیست.',
      redoEmpty: 'چیزی برای دوباره نیست.',
      saveStub: 'ذخیرهٔ پروژه توی مرحله‌های بعد فعال می‌شه.',
      playStub: 'موتور بازی توی مرحلهٔ بعد راه می‌افته.',
      exportStub: 'خروجی گرفتن توی مرحلهٔ بعد فعال می‌شه.',
      savedToast: 'پروژه ذخیره شد.',
      saveFailed: 'ذخیره نشد؛ دوباره امتحان کن.',
      autosavedToast: 'خودکار ذخیره شد.',
      agentCursor: 'دستیار',
      agentUi: {
        title: 'دستیار',
        subtitle: 'با کلید خودت، قدم‌به‌قدم کنار تو بازی می‌سازه.',
        comingNote: '',
        chatPlaceholder: 'بگو چی بسازیم… مثلاً «یه سکو بساز و سه تا سکه بذار»',
        send: 'بفرست',
        stop: 'توقف',
        settings: 'تنظیمات اتصال',
        providerUrl: 'نشانی سرویس (HTTPS)',
        model: 'مدل',
        apiKey: 'کلید API',
        keyPlaceholder: 'کلید فقط در کی‌رینگ سیستم می‌مونه',
        saveKey: 'ذخیرهٔ کلید',
        clearKey: 'پاک کردن کلید',
        keySavedKeyring: 'کلید در کی‌رینگ سیستم ذخیره شد.',
        keySavedMemory: 'در پیش‌نمایش مرورگر، کلید فقط تا بستن پنجره توی حافظه می‌مونه.',
        keyCleared: 'کلید پاک شد.',
        costCap: 'سقف هزینهٔ هر نشست (دلار)',
        costSpent: 'هزینهٔ این نشست',
        checklist: 'مرحله‌ها',
        log: 'گزارش کارها',
        logEmpty: 'هنوز کاری انجام نشده.',
        confirmTitle: 'تأیید لازمه',
        confirmYes: 'تأیید و انجام',
        confirmNo: 'لغو',
        undoStep: 'واگرد',
        playtestPassed: 'آزمایش بازی موفق بود',
        playtestFailed: 'آزمایش بازی مشکل داشت',
        playtestDetail: 'تیک',
        coins: 'سکه',
        goal: 'رسیدن به هدف',
        stopped: 'متوقف شد.',
        costCapReached: 'سقف هزینهٔ این نشست پر شد؛ ادامه ندادم.',
        errorPrefix: 'انجام نشد: ',
        screenshot: 'عکس گرفته شد',
        providerReply: 'پاسخ',
        keyMissing: 'کلید API تنظیم نشده؛ الان با برنامه‌ریز داخلی کار می‌کنم.',
        offlineNote: 'بدون کلید هم برنامه‌ریز داخلی کارهای رایج رو انجام می‌ده.',
        toolNames: {
          read: 'خواندن پروژه',
          create: 'ساختن',
          modify: 'ویرایش',
          delete: 'حذف',
          paint: 'نقاشی کاشی',
          behaviour: 'رفتار',
          playtest: 'آزمایش بازی',
          screenshot: 'گرفتن عکس',
          export: 'خروجی',
          variable: 'متغیر',
          deleteConfirm: 'حذف (نیاز به تأیید)',
        },
      },
      exportUi: {
        dialogTitle: 'خروجی HTML5',
        dialogSubtitle: 'یه بازی مستقل بساز که بدون اینترنت و با دوبار کلیک روی index.html اجرا می‌شه.',
        targetWeb: 'وب (HTML5)',
        targetDesktop: 'کامپیوتر',
        targetAndroid: 'اندروید',
        soon: 'به‌زودی',
        nameLabel: 'اسم فایل خروجی',
        iconLabel: 'آیکون بازی',
        start: 'خروجی HTML5 بگیر',
        steps: ['بررسی پروژه', 'چیدن تصویرها و صداها', 'ساخت فایل نهایی'],
        exporting: 'داریم آماده می‌کنیم…',
        done: 'آماده‌ست!',
        totalSize: 'حجم کل',
        zipSize: 'حجم فایل زیپ',
        runNow: 'همین‌جا اجرا کن',
        downloadZip: 'دانلود زیپ',
        close: 'بستن',
        strippedTitle: 'چیزهای استفاده‌نشده که حذف شدن',
        strippedNone: 'همه‌چیز استفاده شده.',
        filesTitle: 'فایل‌های خروجی',
        warningsTitle: 'نکته‌ها',
        errorPrefix: 'خروجی ساخته نشد: ',
        runBlocked: 'مرورگر پنجرهٔ بازی رو باز نکرد؛ فایل زیپ رو دانلود کن.',
        projectZipTitle: 'پروژهٔ کامل',
        projectZipExport: 'گرفتن زیپ پروژه',
        projectZipImport: 'آوردن زیپ پروژه',
        projectZipImported: 'پروژه وارد شد.',
        projectZipError: 'این زیپ پروژه سالم نبود: ',
        category: {
          shell: 'پوستهٔ بازی',
          wasm: 'هستهٔ شبیه‌سازی',
          data: 'دادهٔ کامپایل‌شده',
          atlas: 'اطلس تصویرها',
          audio: 'صداها',
          fonts: 'فونت‌ها',
          docs: 'راهنما و مجوزها',
        },
      },
      runtimeLoading: 'داریم بازی رو آماده می‌کنیم…',
      runtimeError: 'بازی بالا نیومد؛ دوباره «اجرا کن» رو بزن.',
      runtimeHint: 'با کلیدهای جهت‌نما یا WASD حرکت کن؛ Space بپر، Shift بدو، Esc برگرد.',
      runtimeOverlayTitle: 'عملکرد',
      fpsLabel: 'فریم بر ثانیه',
      tickMsLabel: 'میلی‌ثانیهٔ شبیه‌سازی',
      drawCallsLabel: 'فراخوان رسم',
      tickLabel: 'تیک',
      runtimeGoal: 'به هدف رسیدی!',
      runtimeStartSubtitle: 'دو مرحلهٔ کوتاه؛ سکه‌ها رو جمع کن و به پرچم برس.',
      runtimeStart: 'شروع بازی',
      runtimeStartHint: 'برای شروع بزن',
      runtimeWatchTitle: 'نگاه متغیرها',
      runtimeWatchHint: 'F8 برای باز و بسته کردن',
      runtimeScriptErrorTitle: 'خطای کد بازی',
      runtimeScriptErrorHint: 'بازی امن متوقف شد. کد را درست کن و دوباره اجرا کن.',
      runtimeScriptLine: 'خط',
      runtimeConsoleTitle: 'کنسول',
      runtimeConsoleClear: 'پاک کردن',
      runtimeControls: 'با کلیدهای جهت‌نما یا A/D بدو، Space بپر، Shift سریع‌تر بدو.',
      runtimeWinTitle: 'بردی!',
      runtimeWinSubtitle: 'هر دو مرحله رو تموم کردی.',
      runtimeReplay: 'دوباره بازی کن',
      hudCoins: 'سکه',
      templateName: 'پلتفرمر کوچولو',
      emptyName: 'بازی خالی',
      tools: {
        select: 'انتخاب',
        brush: 'قلم',
        fill: 'سطل رنگ',
        rect: 'مستطیل',
        eraser: 'پاک‌کن',
        eyedropper: 'قطره‌چکان',
      },
      toolsTitle: 'ابزارها',
      layers: {
        ground: 'زمین',
        decoration: 'تزئین',
        collision: 'برخورد',
        foreground: 'پیش‌زمینه',
      },
      tilesTitle: 'کاشی‌ها',
      layersTitle: 'لایه‌ها',
      snap: 'چسبیدن به شبکه',
      dragHint: 'بکش و بذار روی صحنه',
      tileGrass: 'چمن',
      tileSpike: 'خار',
      tileGem: 'جواهر',
      tileFloor: 'زمین',
      tileWall: 'دیوار',
      tileDoor: 'در',
      tileTarget: 'هدف',
      tileSwitch: 'کلید',
      tileSpring: 'فنر',
      tileWater: 'آب',
      tileLadder: 'نردبان',
      tileSlope: 'شیب',
      emptySelection: 'یه چیزی روی صحنه انتخاب کن تا تنظیماتش این‌جا بیاد.',
      selectionTitle: 'انتخاب‌شده',
      fieldX: 'افقی',
      fieldY: 'عمودی',
      fieldRotation: 'چرخش',
      fieldScaleX: 'مقیاس افقی',
      fieldScaleY: 'مقیاس عمودی',
      fieldOpacity: 'شفافیت',
      undoDone: 'واگرد شد.',
      redoDone: 'دوباره انجام شد.',
      nothingToUndo: 'چیزی برای واگرد نیست.',
      nothingToRedo: 'چیزی برای دوباره نیست.',
      commandFailed: 'این کار انجام نشد؛ دوباره امتحان کن.',
      entityLabel: 'شیء',
      dragToPlace: 'برای گذاشتن روی صحنه رها کن',
      cmdMove: 'جابه‌جایی',
      cmdResize: 'تغییر اندازه',
      cmdRotate: 'چرخش',
      cmdPaint: 'نقاشی کاشی‌ها',
      cmdErase: 'پاک کردن کاشی‌ها',
      cmdFill: 'پر کردن محدوده',
      cmdPlace: 'گذاشتن روی صحنه',
      cmdDelete: 'حذف',
      motorTitle: 'حرکت پلتفرمر',
      addMotor: 'افزودن حرکت پلتفرمر',
      motorFeel: 'حس حرکت',
      motorPresets: { snappy: 'چابک', floaty: 'شناور', heavy: 'سنگین' },
      addBody: 'افزودن بدنهٔ برخورد',
      bodyTitle: 'بدنهٔ برخورد',
      cameraTargetTitle: 'هدف دوربین',
      addCameraTarget: 'افزودن هدف دوربین',
      cameraTargetWeight: 'وزن',
      cameraTargetLookahead: 'نگاه به جلو',
      soundEmitterTitle: 'منبع صدا',
      addSoundEmitter: 'افزودن منبع صدا',
      emitterClip: 'صدای پخش‌شده',
      emitterVolume: 'بلندی صدا',
      emitterLoop: 'حلقه‌ای',
      emitterSpatial: 'جهت‌دار نسبت به دوربین',
      effectsUi: {
        title: 'ذرات و جان‌بخشی',
        subtitle: 'ذره‌ها، آب‌وهوا و افکت‌های جان‌بخشی بازی رو زنده و سبک نگه دار.',
        qualityTitle: 'کیفیت ذرات',
        qualityHigh: 'بالا',
        qualityLow: 'پایین (نصف تعداد)',
        qualityHint: 'کیفیت پایین تعداد ذره‌ها رو نصف می‌کنه تا روی سیستم ضعیف روان بمونه.',
        stress: 'تست ۲۰۰۰ ذره',
        stressHint: 'برای سنجش بار روی سیستم، انفجار ۲۰۰۰ ذره‌ای رو روشن می‌کنه.',
        fps: 'فریم بر ثانیه',
        particleCount: 'تعداد ذره‌ها',
        presetsTitle: 'کتابخانهٔ پیش‌تنظیم‌ها',
        presetsHint: 'یکی رو انتخاب کن تا پیش‌نمایش زنده‌اش رو ببینی.',
        presets: {
          explosion: 'انفجار',
          sparkle: 'برق‌و‌جرقه',
          dust: 'گرد و خاک',
          rain: 'باران',
          snow: 'برف',
          fireflies: 'کرم شب‌تاب',
        },
        previewTitle: 'پیش‌نمایش زنده',
        previewHint: 'همین ذره‌ها توی بازی و خروجی هم با موتور Rust اجرا می‌شن.',
        emitterTitle: 'ذره‌ساز موجودیت',
        emitterHint: 'به موجودیت انتخاب‌شده یک ذره‌ساز پیوسته بده.',
        addEmitter: 'افزودن ذره‌ساز',
        emitterPreset: 'نوع ذره',
        rate: 'سرعت پخش (در ثانیه)',
        lifetime: 'عمر (ثانیه)',
        speed: 'سرعت',
        spread: 'پراکندگی (درجه)',
        size: 'اندازه',
        color: 'رنگ',
        active: 'فعال',
        visualOnly: 'فقط تصویری (روی گیم‌پلی اثر نداره)',
        weatherTitle: 'آب‌وهوای صحنه',
        weatherHint: 'باران، برف یا کرم شب‌تاب رو روی کل صحنه پخش می‌کنه؛ فقط تصویری و قطعی.',
        weatherKind: 'نوع آب‌وهوا',
        weatherIntensity: 'شدت',
        weatherWind: 'باد',
        weatherKinds: {
          none: 'بدون آب‌وهوا',
          rain: 'باران',
          snow: 'برف',
          fireflies: 'کرم شب‌تاب',
        },
      },
      storyUi: {
        title: 'داستان و وسایل',
        subtitle: 'گفت‌وگو با انتخاب و شرط بنویس، مأموریت بساز و کیف وسایل رو مرتب کن؛ هر تغییر با یک واگرد برمی‌گرده.',
        tabs: {
          dialogue: 'گفت‌وگو',
          quests: 'مأموریت',
          inventory: 'وسایل',
          save: 'ذخیره و نقشه',
        },
        newDialogue: 'گفت‌وگوی تازه',
        deleteDialogue: 'برداشتن گفت‌وگو',
        dialogueName: 'نام گفت‌وگو',
        startNode: 'نقطهٔ شروع',
        addNode: 'گرهٔ تازه',
        deleteNode: 'برداشتن گره',
        speaker: 'گوینده',
        textFa: 'متن فارسی',
        textEn: 'متن انگلیسی',
        nextNode: 'گرهٔ بعدی',
        noNext: 'پایان گفت‌وگو',
        choices: 'انتخاب‌ها',
        addChoice: 'انتخاب تازه',
        deleteChoice: 'برداشتن انتخاب',
        choiceFa: 'متن انتخاب فارسی',
        choiceEn: 'متن انتخاب انگلیسی',
        condition: 'شرط نمایش',
        conditionNone: 'بدون شرط',
        conditionVariable: 'وقتی متغیر به حد برسه',
        conditionItem: 'وقتی آیتم کافی باشه',
        conditionThreshold: 'حداقل مقدار',
        conditionCount: 'تعداد لازم',
        effects: 'اثرها',
        addEffect: 'اثر تازه',
        removeEffect: 'برداشتن اثر',
        effectVariable: 'متغیر',
        effectItem: 'آیتم',
        effectQuest: 'مأموریت',
        effectAmount: 'مقدار افزودن',
        effectCount: 'تعداد',
        effectValue: 'مقدار دقیق',
        effectAddVariable: 'افزودن به متغیر',
        effectSetVariable: 'تنظیم متغیر',
        effectGiveItem: 'دادن آیتم',
        effectStartQuest: 'شروع مأموریت',
        effectCompleteQuest: 'تمام کردن مأموریت',
        previewTitle: 'پیش‌نمایش زنده',
        previewHint: 'متن با افکت تایپ‌رایتر نمایش داده می‌شه؛ روی انتخاب‌ها بزن تا مسیر رو ببینی.',
        previewRestart: 'از اول',
        previewDoneLabel: 'پایان',
        warningsTitle: 'هشدارهای گفت‌وگو',
        noWarnings: 'مسیر گفت‌وگو سالمه؛ بن‌بست یا گرهٔ جداافتاده‌ای نیست.',
        npcTitle: 'NPC و تعامل',
        npcHint: 'یک NPC بساز تا بازیکن با رو کردن بهش و زدن دکمهٔ تعامل صحبت کنه.',
        npcNoEntity: 'اول یک موجودیت روی صحنه انتخاب کن.',
        npcAdd: 'افزودن NPC به انتخاب',
        npcRemove: 'برداشتن NPC',
        npcDialogue: 'گفت‌وگوی NPC',
        npcPromptFa: 'متن دعوت فارسی',
        npcPromptEn: 'متن دعوت انگلیسی',
        npcRange: 'فاصلهٔ تعامل',
        npcAttached: 'این موجودیت حالا NPC است.',
        questsTitle: 'مأموریت‌ها',
        questsHint: 'هر مأموریت چند قدم داره؛ وقتی متغیر هر قدم به هدف برسه، جایزهٔ متغیر و آیتم داده می‌شه.',
        newQuest: 'مأموریت تازه',
        deleteQuest: 'برداشتن مأموریت',
        questNameFa: 'نام فارسی',
        questNameEn: 'نام انگلیسی',
        stepsTitle: 'قدم‌ها',
        addStep: 'قدم تازه',
        deleteStep: 'برداشتن قدم',
        stepFa: 'متن قدم فارسی',
        stepEn: 'متن قدم انگلیسی',
        stepVariable: 'متغیر قدم',
        stepTarget: 'هدف عددی',
        rewardTitle: 'جایزهٔ پایان',
        rewardVariable: 'متغیر جایزه',
        rewardAmount: 'مقدار جایزه',
        rewardItem: 'آیتم جایزه',
        rewardItemNone: 'بدون آیتم',
        rewardItemCount: 'تعداد آیتم جایزه',
        questEmpty: 'هنوز مأموریتی نساختی.',
        inventoryTitle: 'کیف وسایل',
        inventoryHint: 'آیتم‌ها رو تعریف کن: مصرفی، قابل تجهیز یا کلید؛ بعد توی بازی از شبکهٔ وسایل استفاده کن.',
        newItem: 'آیتم تازه',
        deleteItem: 'برداشتن آیتم',
        itemNameFa: 'نام فارسی',
        itemNameEn: 'نام انگلیسی',
        itemDescFa: 'توضیح فارسی',
        itemDescEn: 'توضیح انگلیسی',
        itemKind: 'نوع آیتم',
        itemStack: 'حداکثر تعداد در هر خانه',
        itemUseVariable: 'متغیر مصرف',
        itemUseNone: 'بدون متغیر',
        itemUseAmount: 'مقدار اثر مصرف',
        itemEmpty: 'هنوز آیتمی نساختی.',
        gridTitle: 'شبکهٔ وسایل',
        gridEmpty: 'کیف خالیه؛ آیتم تازه بساز تا این‌جا ظاهر بشه.',
        use: 'مصرف',
        equip: 'تجهیز',
        equipped: 'تجهیز شده',
        stackLabel: 'تعداد',
        kinds: {
          consumable: 'مصرفی',
          equip: 'قابل تجهیز',
          key: 'کلید',
        },
        runtimeQuestTitle: 'مأموریت‌ها',
        runtimeInventoryTitle: 'کیف وسایل',
        runtimePromptKey: 'برای صحبت بزن',
        runtimeDialogueNext: 'ادامه',
        runtimeDialogueClose: 'بستن',
        runtimeUse: 'مصرف',
        runtimeEquip: 'تجهیز',
        runtimeEquipped: 'تجهیز شده',
        saveUi: {
          title: 'ذخیره و نقشهٔ مراحل',
          subtitle: 'چک‌پوینت خودکار، خانه‌های ذخیره و نقشهٔ مرحله‌ها رو تنظیم کن؛ هر تغییر با یک واگرد برمی‌گرده.',
          slotsTitle: 'خانه‌های ذخیره',
          slotsHint: 'بازیکن توی این تعداد خانه می‌تونه بازی رو ذخیره و بعد ادامه بده؛ نسخهٔ پشتیبان خانهٔ قبلی نگه داشته می‌شه.',
          persistScene: 'نگه‌داشتن وضعیت صحنه',
          persistSceneHint: 'جای بازیکن، جان، دشمن‌ها و سکه‌ها هم توی ذخیره می‌مونه.',
          persistStory: 'نگه‌داشتن مأموریت و وسایل',
          persistStoryHint: 'مأموریت‌های شروع‌شده، وسایل کیف و تجهیزات هم ذخیره می‌شن.',
          autosave: 'ذخیرهٔ خودکار در چک‌پوینت',
          autosaveHint: 'وقتی بازیکن به چک‌پوینت می‌رسه، بازی خودش ذخیره می‌شه تا بعد از بستن هم ادامه بده.',
          saveSlots: 'تعداد خانه‌ها',
          saveSlotsHint: 'بین ۱ تا ۵ خانه؛ سه تا برای بیشتر بازی‌ها کافیه.',
          mapTitle: 'نقشهٔ مرحله‌ها',
          mapHint: 'هر مرحله یک کارت روی نقشه می‌شه؛ بازیکن با رسیدن ستاره‌ها مرحلهٔ بعد رو باز می‌کنه.',
          mapNameFa: 'عنوان نقشه (فارسی)',
          mapNameEn: 'عنوان نقشه (انگلیسی)',
          createMap: 'ساختن نقشهٔ مرحله‌ها',
          nodesTitle: 'مرحله‌های نقشه',
          addNode: 'افزودن مرحله',
          removeNode: 'برداشتن',
          nodeScene: 'صحنه',
          nodeTitleFa: 'نام فارسی',
          nodeTitleEn: 'نام انگلیسی',
          unlockVariable: 'با این متغیر باز می‌شه',
          unlockNone: 'از اول باز است',
          starsVariable: 'ستاره‌ها از این متغیر',
          starsNone: 'بدون ستاره',
          previewTitle: 'پیش‌نمایش نقشه',
          previewLocked: 'قفله',
          previewStars: 'ستاره',
          mapEmpty: 'هنوز مرحله‌ای روی نقشه نیست؛ یک صحنه اضافه کن.',
        },
      },
      enemyUi: {
        title: 'مغز دشمن‌ها',
        subtitle: 'به هر دشمن یک الگوی رفتاری بده، عددها رو تنظیم کن و مسیر گشتش رو روی صحنه بکش.',
        globalDifficulty: 'سختی کل بازی',
        difficultyHint: 'روی سرعت و فاصلهٔ حملهٔ همهٔ دشمن‌ها ضرب می‌شه.',
        brainsTitle: 'دشمن‌های صحنه',
        noEnemy: 'یکی از دشمن‌های صحنه رو انتخاب کن تا مغزش رو تنظیم کنی.',
        addBrain: 'افزودن مغز به انتخاب',
        addBoss: 'افزودن الگوی رئیس',
        selectedHint: 'انتخاب فعلی: {name}',
        presetTitle: 'الگوی رفتاری',
        presetHint: 'یکی رو انتخاب کن؛ جملهٔ زیرش رفتارش رو توضیح می‌ده.',
        presets: {
          patrol: 'گشت',
          chase: 'تعقیب',
          flee: 'فرار',
          guard: 'نگهبانی',
          shoot: 'تیراندازی',
          leap: 'جهش',
        },
        sentences: {
          patrol: 'بین نقطه‌های مسیر گشت می‌زنه؛ تا شعاع {radius} بازیکن رو دید، دنبالش می‌ره.',
          chase: 'بازیکن رو تا شعاع {radius} می‌بینه و با سرعت {speed} دنبالش می‌کنه.',
          flee: 'از بازیکن توی شعاع {radius} فرار می‌کنه.',
          guard: 'دور خونه‌اش نگهبانی می‌ده و تا بازیکن نزدیک نشده برمی‌گرده.',
          shoot: 'توی شعاع {radius} و برد {range} تیر می‌زنه؛ هر {cooldown} تیک یک تیر.',
          leap: 'با دیدن بازیکن توی شعاع {radius} می‌پره و حمله می‌کنه.',
        },
        tuningTitle: 'عددها',
        perception: 'شعاع دید',
        speed: 'سرعت',
        enemyDifficulty: 'سختی این دشمن',
        attackRange: 'برد حمله',
        cooldown: 'فاصلهٔ تیرها (تیک)',
        projectileSpeed: 'سرعت تیر',
        lineOfSight: 'دیوار جلوی دید رو بگیره',
        projectile: 'تیر',
        none: 'بدون تیر',
        waypointsTitle: 'مسیر گشت',
        waypointsHint: 'روی دکمهٔ ویرایش بزن و روی صحنه کلیک کن تا نقطه‌های مسیر اضافه بشن.',
        waypointEdit: 'ویرایش مسیر روی صحنه',
        waypointDone: 'تمام شد',
        waypointClear: 'پاک کردن مسیر',
        waypointCount: '{n} نقطه',
        bossTitle: 'مراحل رئیس',
        bossHint: 'هر مرحله یک دسته کارت داره که با پایین اومدن جان رئیس عوض می‌شه؛ کارت‌ها به‌ترتیب اجرا می‌شن.',
        phaseName: 'نام مرحله',
        phaseHp: 'سقف جان',
        phaseInterval: 'فاصلهٔ کارت‌ها (تیک)',
        addPhase: 'افزودن مرحله',
        removePhase: 'برداشتن مرحله',
        addBossCard: 'افزودن کارت',
        removeCard: 'برداشتن',
        action: 'کار',
        targetEntity: 'هدف',
        seconds: 'ثانیه',
        speedValue: 'سرعت',
        strength: 'شدت',
        duration: 'مدت',
        spread: 'پراکندگی',
        clip: 'نام صدا',
        volume: 'بلندی',
        actions: {
          shootAtPlayer: 'شلیک به بازیکن',
          spawn: 'ساختن موجودیت',
          playSound: 'پخش صدا',
          wait: 'صبر',
          patrol: 'گشت',
          chasePlayer: 'تعقیب بازیکن',
          cameraShake: 'لرزش دوربین',
        },
        applyFailed: 'این تغییر اعمال نشد.',
        difficultyLabel: 'سختی',
        waypointHintCanvas: 'با کلیک روی صحنه نقطه اضافه کن.',
      },
      soundUi: {
        title: 'صدا و موسیقی',
        subtitle: 'صدای بازی رو همین‌جا تنظیم کن؛ هر تغییر با یک واگرد برمی‌گرده.',
        busesTitle: 'شاخه‌های صدا',
        master: 'صدای کل',
        music: 'موسیقی',
        sfx: 'افکت‌ها',
        ui: 'صدای منو',
        mutedOnBlur: 'وقتی از بازی بیرون می‌ری ساکت بشه',
        crossfade: 'محو شدن موسیقی (ثانیه)',
        loopStart: 'شروع حلقهٔ موسیقی (ثانیه)',
        loopEnd: 'پایان حلقهٔ موسیقی (ثانیه)',
        sceneMusic: 'موسیقی این صحنه',
        sceneMusicNone: 'بدون موسیقی',
        libraryTitle: 'کتابخانهٔ صداهای CC0',
        libraryNote: 'همهٔ صداهای این کتابخانه با مجوز CC0 ثبت شدن و فایل اصلی‌شون توی پروژه هست.',
        play: 'پخش',
        stop: 'توقف',
        synthTitle: 'ساز افکت صوتی',
        synthNote: 'پرش، سکه، انفجار و بقیه رو با گام و طول دلخواه بساز؛ فایل WAV واقعی توی Rust تولید می‌شه.',
        pitch: 'گام صدا',
        length: 'طول صدا (ثانیه)',
        addToProject: 'افزودن به پروژه',
        adding: 'در حال افزودن…',
        waveform: 'شکل موج',
        savedToast: 'افکت صوتی ساخته و به پروژه اضافه شد.',
        presets: {
          jump: 'پرش',
          coin: 'سکه',
          hit: 'ضربه',
          explosion: 'انفجار',
          powerup: 'قدرت‌گیری',
          laser: 'لیزر',
          click: 'کلیک',
          step: 'قدم',
          checkpoint: 'چک‌پوینت',
          select: 'انتخاب',
        },
      },
      motor: {
        moveSpeed: 'سرعت دویدن',
        jumpPower: 'قدرت پرش',
        coyoteTime: 'فرصت لبه',
        jumpBuffer: 'صبر پرش',
        maxFall: 'حداکثر سقوط',
        gravity: 'گرانش',
        fallMultiplier: 'ضریب سقوط',
        apexHang: 'مکث اوج',
      },
      body: {
        width: 'عرض',
        height: 'ارتفاع',
        trigger: 'ناحیهٔ محرک (فقط رویداد)',
      },
      behaviourUi: {
        targetGlobal: 'رفتار همه‌جا',
        globalName: 'قوانین همه‌جا',
        rulesSuffix: 'رفتار',
        create: 'ساختن رفتار',
        builderTitle: 'سازندهٔ جمله',
        noCards: 'هنوز کارتی نداری؛ از سازندهٔ جمله یکی بساز.',
        addCard: 'افزودن کارت',
        when: 'وقتی',
        then: 'آن‌وقت',
        cardError: 'کارت {n} مشکل داره؛ جای خالی‌ها رو پر کن.',
        dragHint: 'بکش تا جابه‌جا بشه',
        keyAction: 'کلید',
        tag: 'برچسب',
        speed: 'سرعت',
        power: 'قدرت',
        variable: 'متغیر',
        amount: 'مقدار',
        scene: 'صحنه',
        clip: 'صدا',
        volume: 'بلندی',
        crossfade: 'طول محو شدن (ثانیه)',
        strength: 'شدت لرزش',
        duration: 'مدت (ثانیه)',
        panX: 'افق هدف',
        panY: 'عمق هدف',
        zoom: 'زوم',
        followTarget: 'دنبال‌کننده',
        x: 'افق',
        y: 'عمق',
        timerSeconds: 'چند ثانیه',
        eventName: 'اسم رخداد',
        varOp: 'چه حسابی',
        value: 'مقدار',
        valueMax: 'تا چقدر',
        waitSeconds: 'مدت صبر (ثانیه)',
        tweenDuration: 'مدت حرکت (ثانیه)',
        spawnEntity: 'کدوم موجودیت',
        consumeKey: 'کلید مصرف بشه',
        spawnSpread: 'پخش تصادفی',
        variablesTitle: 'متغیرها',
        variableName: 'نام متغیر',
        variableType: 'نوع',
        variableScope: 'محدوده',
        variableValue: 'مقدار اول',
        persistent: 'توی ذخیره بمونه',
        addVariable: 'متغیر تازه',
        deleteVariable: 'حذف متغیر',
        scopeGlobal: 'همهٔ بازی',
        scopeScene: 'همین صحنه',
        varOps: { set: 'بشه', add: 'اضافه بشه', sub: 'کم بشه', mul: 'ضرب بشه', div: 'تقسیم بشه', random: 'تصادفی' },
        varTypes: { number: 'عدد', bool: 'درست/غلط', text: 'متن', list: 'لیست اعداد' },
        codeMode: 'کد',
        codeTitle: 'کد رفتار',
        codeLanguage: 'زبان',
        codeJs: 'جاوااسکریپت',
        codeTs: 'تایپ‌اسکریپت',
        codeApply: 'ذخیرهٔ کد',
        codeClear: 'پاک کردن کد',
        codeClose: 'بستن',
        codeHint: 'کد و کارت‌ها با هم کار می‌کنن؛ توی بازی با F8 متغیرها رو ببین.',
        codeHasScript: 'کد دارد',
        codeNoScript: 'کد ندارد',
        triggers: {
          onStart: 'بازی شروع بشه',
          onUpdate: 'هر لحظه',
          onKeyPressed: 'دکمه زده بشه',
          onCollide: 'به چیزی بخوره',
          onTriggerEnter: 'وارد محدوده بشه',
          onTriggerExit: 'از محدوده بیاد بیرون',
          onCollect: 'سکه رو بگیره',
          onBlockOnTarget: 'جعبه روی هدف بشینه',
          onHealthZero: 'جونش تموم بشه',
          onVariableChanged: 'مقدار متغیر عوض بشه',
          onTimer: 'وقتش برسه',
          onEvent: 'یه رخداد برسه',
        },
        actions: {
          moveWithKeys: 'با کلیدها حرکت کن',
          jump: 'بپر',
          addToVariable: 'به متغیر اضافه کن',
          takeDamage: 'آسیب ببین',
          changeScene: 'برو به صحنهٔ بعد',
          reachGoal: 'به هدف برس',
          playSound: 'صدا پخش کن',
          stopSound: 'صدا رو قطع کن',
          playMusic: 'موسیقی پخش کن',
          destroySelf: 'خودش رو بردار',
          patrol: 'گشت بزن',
          cameraShake: 'دوربین بلرزه',
          cameraPan: 'دوربین بره اون‌جا',
          cameraZoom: 'زوم دوربین عوض بشه',
          cameraFollow: 'دوربین دنبالش کنه',
          changeVariable: 'متغیر رو حساب کن',
          wait: 'یه کم صبر کن',
          tweenTo: 'نرم بره اون‌جا',
          spawn: 'ظاهر بشه',
          broadcastEvent: 'رخداد بفرست',
          chasePlayer: 'دنبال بازیکن بره',
          wander: 'این‌ور و اون‌ور بگرده',
          shootAtPlayer: 'به طرف بازیکن شلیک کنه',
          changeSceneIf: 'اگه متغیر کافی بود بره صحنهٔ بعد',
          burst: 'ذره‌ها بترکن',
          hitStop: 'لحظه‌ای زمان بایسته',
          flash: 'فلش رنگی بزنه',
          squash: 'له و کشیده بشه',
          tweenScale: 'اندازه‌اش نرم عوض بشه',
          tweenOpacity: 'شفافیتش نرم عوض بشه',
        },
      },
    },
  },
  en: {
    langSwitch: 'فارسی',
    languageLabel: 'Switch language',
    brandTagline: '2D game maker',
    eyebrow: 'Ready to make something?',
    hero: 'Build your game',
    subtitle: 'Drag, paint, and play — no code needed.',
    previewAlt: 'Platformer template preview',
    creator: 'ساختهٔ امین',
    choices: {
      template: {
        badge: 'Template',
        title: 'Tiny Platformer',
        desc: 'A short level with platforms, gems, and smooth jumps.',
        action: 'Open template',
      },
      continue: {
        badge: 'Pick up',
        title: 'Continue last game',
        desc: 'Jump back in right where you stopped.',
        action: 'Keep going',
      },
      empty: {
        badge: 'Blank',
        title: 'Empty game',
        desc: 'A clean page for whatever is in your head.',
        action: 'Start fresh',
      },
    },
    toast: {
      template: 'The platformer template opens in the next stage.',
      continue: 'No saved game yet.',
      empty: 'Empty games arrive in the next stage.',
    },
    homeUi: {
      recentTitle: 'Recent projects',
      recentEmpty: 'No saved projects yet — Ctrl+S in the editor saves one.',
      open: 'Open',
      duplicate: 'Duplicate',
      rename: 'Rename',
      delete: 'Delete',
      deleteConfirm: 'Remove this project from recents?',
      deleteYes: 'Yes, delete',
      deleteNo: 'No',
      renamePrompt: 'New name',
      renameSave: 'Save',
      renameCancel: 'Cancel',
      recoveryTitle: 'An autosave was found',
      recoveryBody: 'The app closed earlier; these changes were not saved:',
      recoveryNoSaved: 'No manual save existed yet.',
      recoveryRestore: 'Recover it',
      recoveryDiscard: 'Discard',
      repairTitle: 'This project file is not valid',
      repairBody: 'Start a fresh project or recover the autosave instead.',
      repairFresh: 'Start fresh project',
      savedAt: 'saved',
    },
    editor: {
      projectLabel: 'Project',
      sceneFallback: 'New scene',
      homeLabel: 'Back to home',
      backHomeHint: 'Back to the home screen',
      undo: 'Undo',
      redo: 'Redo',
      play: 'Play',
      stop: 'Stop',
      export: 'Export',
      close: 'Close',
      rail: {
        scene: 'Scene',
        assets: 'Assets',
        animation: 'Animation',
        ui: 'Layout',
        behaviour: 'Behaviour',
        sound: 'Sound',
        effects: 'Effects',
        enemies: 'Enemies',
        story: 'Story',
        ai: 'Assistant',
      },
      panels: {
        scene: 'Scene size and the settings for whatever you select live here.',
        assets: 'Drag sprites from here onto the scene, or click one to drop it in the middle.',
        animation: 'Animation frames and character state machines live here.',
        behaviour: 'Give your game logic with When/Then cards — no code.',
        sound: 'Tune game audio and craft new sound effects.',
        ui: 'Lay out menus and HUD without code: text, buttons, bars and variables.',
        effects: 'Tune particles, weather and juice cards: shake, hit-stop, flash, squash and tweens.',
        enemies: 'Give each enemy a brain — patrol, chase, flee, guard, shoot or leap — plus patrol path hints and boss phases.',
        story: 'Build dialogue, quests and inventory here: choices, conditions, rewards and NPCs.',
        ai: 'The assistant is not wired up yet. When it arrives, it builds beside you with your own key.',
      },
      comingSoon: 'Coming soon',
      uiUi: {
        title: 'Game UI',
        subtitle: 'Lay out menus, pause, win and HUD here; every change is one Undo step.',
        screens: 'Screens',
        newScreen: 'New screen',
        deleteScreen: 'Remove screen',
        screenName: 'Screen name',
        screenKind: 'Screen kind',
        frame: 'Preview frame',
        framePc: 'PC 16:9',
        framePhone: 'Phone portrait',
        framePhoneLandscape: 'Phone landscape',
        palette: 'Widgets',
        properties: 'Widget settings',
        noWidget: 'Pick a widget on the frame or from the palette.',
        widgetName: 'Widget name',
        label: 'Label',
        labelEn: 'English label',
        x: 'X',
        y: 'Y',
        width: 'Width',
        height: 'Height',
        fontSize: 'Font size',
        anchor: 'Anchor',
        binding: 'Live binding',
        bindingNone: 'No binding',
        bindingVariable: 'Variable',
        bindingHearts: 'Player hearts',
        bindingTimer: 'Game timer',
        variable: 'Variable',
        action: 'Button action',
        actionNone: 'Nothing',
        actionStartGame: 'Start game',
        actionPause: 'Pause',
        actionResume: 'Resume',
        actionRestart: 'Restart',
        actionWin: 'Win',
        actionChangeScene: 'Go to scene',
        actionOpenScreen: 'Open screen',
        actionCloseScreen: 'Close screen',
        actionToggleLanguage: 'Switch language',
        actionVolumeUp: 'Volume up',
        actionVolumeDown: 'Volume down',
        actionUndo: 'Undo move',
        actionNextLevel: 'Next level',
        actionStartScene: 'Start this scene',
        targetScene: 'Target scene',
        targetScreen: 'Target screen',
        imageAsset: 'Image',
        noImage: 'No image',
        style: 'Button style',
        deleteWidget: 'Remove widget',
        safeAreaNote: 'The dashed corners mark the safe area.',
        kinds: { text: 'Text', button: 'Button', bar: 'Bar', image: 'Image', joystick: 'Joystick' },
        anchors: {
          topLeft: 'Top left',
          topCenter: 'Top center',
          topRight: 'Top right',
          middleLeft: 'Middle left',
          center: 'Center',
          middleRight: 'Middle right',
          bottomLeft: 'Bottom left',
          bottomCenter: 'Bottom center',
          bottomRight: 'Bottom right',
        },
        styles: { primary: 'Primary', secondary: 'Secondary', ghost: 'Ghost', danger: 'Danger' },
        screenKinds: {
          hud: 'HUD',
          mainMenu: 'Main menu',
          pause: 'Pause',
          win: 'Win',
          lose: 'Lose',
          settings: 'Settings',
        },
      },
      sceneSizeLabel: 'Scene size',
      sceneSizeValue: '960 × 540 px',
      zoomIn: 'Zoom in',
      zoomOut: 'Zoom out',
      resetView: 'Reset view',
      grid: 'Grid',
      statusDraft: 'Draft',
      statusPlaying: 'Playing',
      rendererLabel: 'Renderer',
      webglLabel: 'WebGL2',
      canvas2dLabel: 'Canvas2D',
      assetsPreviewNote: 'All CC0 — source and licence recorded.',
      assetsUi: {
        importOpen: 'Import art',
        importFolder: 'Import folder',
        importTitle: 'Bring art into the game',
        importDrop: 'Drop files here — PNG, JPG, WebP, GIF or a sheet with JSON',
        chooseFiles: 'Choose files',
        modeNone: 'Single image',
        modeGrid: 'Grid',
        modeAuto: 'Auto-slice',
        modeSheet: 'From sheet JSON',
        rows: 'Rows',
        cols: 'Columns',
        trim: 'Trim empty borders',
        preview: 'Slice preview',
        framesCount: 'frames',
        animationsLabel: 'Animations',
        importFrames: 'Add to project',
        failuresTitle: 'These files failed',
        warningsTitle: 'Notes',
        oversizedTitle: 'Image is over the limit',
        oversizedBody: 'Resize it with your permission so the game stays light.',
        resizeImport: 'Resize and import',
        licenceReminder: 'Only import files you are allowed to use.',
        duplicateSkipped: 'Already in the project — skipped',
        importDone: '{n} images added.',
        importing: 'Importing…',
        processing: 'Checking files…',
        searchPlaceholder: 'Search assets…',
        catAll: 'All',
        catCharacters: 'Characters',
        catItems: 'Items',
        catScenery: 'Scenery',
        catImported: 'Imported',
        styleAll: 'All styles',
        stylePixel: 'Pixel',
        styleSmooth: 'Smooth',
        emptySearch: 'Nothing matches this filter.',
        close: 'Close',
      },
      pixelUi: {
        open: 'Pixel draw',
        title: 'Pixel workshop',
        subtitle: 'Draw with the pencil; every stroke is one undo step.',
        pencil: 'Pencil',
        eraser: 'Eraser',
        fill: 'Fill',
        line: 'Line',
        rect: 'Rectangle',
        eyedropper: 'Eyedropper',
        mirrorX: 'Mirror X',
        mirrorY: 'Mirror Y',
        palette: 'Palette',
        extractPalette: 'Extract colors from image',
        onion: 'Onion skin',
        frames: 'Frames',
        addFrame: 'New frame',
        duplicateFrame: 'Duplicate frame',
        deleteFrame: 'Delete frame',
        zoomIn: 'Zoom in',
        zoomOut: 'Zoom out',
        play: 'Play',
        stop: 'Stop',
        fps: 'Speed',
        loop: 'Loop',
        save: 'Save sprite',
        saving: 'Saving…',
        cancel: 'Close',
        nameLabel: 'Sprite name',
        defaultName: 'My sprite',
        shortcutHint: 'Shortcuts: B pencil, E eraser, G fill, L line, R rect, I eyedropper, M mirror, Ctrl+Z undo',
        savedToast: 'Sprite saved.',
      },
      animationUi: {
        title: 'Animations',
        note: 'Pick frames, set the speed and wire character motion with a state machine.',
        animations: 'Animation clips',
        newAnimation: 'New animation',
        name: 'Name',
        asset: 'Image',
        frames: 'Sheet frames',
        fps: 'Speed (FPS)',
        loopMode: 'Loop',
        loop: 'Loop',
        once: 'Once',
        pingPong: 'Ping-pong',
        blend: 'Frame blend',
        snap: 'Snap',
        crossfade: 'Crossfade',
        onion: 'Onion skin',
        preview: 'Preview',
        play: 'Play',
        pause: 'Pause',
        events: 'Frame events',
        addEvent: 'Add event',
        eventFrame: 'Frame',
        eventKind: 'Event',
        toggleFrameHint: 'Click sheet frames to include or exclude them in the clip.',
        delete: 'Delete',
        stateMachines: 'State machines',
        newMachine: 'New state machine',
        ownerPlayer: 'Player',
        initial: 'Initial state',
        states: 'States',
        addState: 'Add state',
        stateName: 'State name',
        stateAnimation: 'Animation',
        transitions: 'Transitions',
        addTransition: 'Add transition',
        when: 'When',
        toState: 'Go to',
        condition: 'Condition',
        keyAction: 'Key',
        eventTag: 'Event',
        remove: 'Remove',
        warnings: 'Warnings',
        needAnimation: 'Create an animation first.',
      },
      cameraUi: {
        title: 'Camera',
        follow: 'Follow the player',
        stiffness: 'Follow softness',
        lookahead: 'Look ahead',
        deadzoneX: 'Deadzone X',
        deadzoneY: 'Deadzone Y',
        bounds: 'Clamp to scene',
        zoom: 'Base zoom',
        pixelPerfect: 'Pixel-perfect (no shimmer)',
        shakeDecay: 'Shake decay',
        zoomZones: 'Zoom zones',
        addZone: 'Add zoom zone',
        removeZone: 'Remove zone',
        zoneX: 'Zone X',
        zoneY: 'Zone Y',
        zoneWidth: 'Zone width',
        zoneHeight: 'Zone height',
        zoneZoom: 'Zone zoom',
        previewLabel: 'Camera frame',
        targetTitle: 'Camera target',
        addTarget: 'Add camera target',
        weight: 'Weight',
        targetLookahead: 'Lookahead',
      },
      tilemapUi: {
        layerSettings: 'Layer settings',
        tileProperties: 'Tile properties',
        autotileRules: 'Autotile rules',
        layer: 'Layer',
        opacity: 'Opacity',
        locked: 'Locked',
        parallaxX: 'Parallax X',
        parallaxY: 'Parallax Y',
        autotile: 'Autotile',
        autotileNone: 'None',
        autotileFull: '256-state',
        autotileBlob: '47-tile blob',
        solid: 'Solid',
        oneWay: 'One-way',
        slope: 'Slope',
        slopeNone: 'None',
        slopeUpRight: 'Up to the right',
        slopeUpLeft: 'Up to the left',
        hazard: 'Hazard',
        trigger: 'Trigger',
        ladder: 'Ladder',
        ice: 'Ice',
        conveyor: 'Conveyor',
        resetProperties: 'Reset to default',
        autotileNote: 'Click neighbours to change the live tile shape.',
        maskLabel: 'Mask',
        variantLabel: 'Variant',
        blobSet: '47-tile blob set',
        minimap: 'Scene minimap',
        lockedHint: 'This layer is locked — unlock it to paint.',
      },
      behaviourPreview: 'When you jump, play the jump sound',
      editorHint: 'Drag to pan; scroll to zoom.',
      undoEmpty: 'Nothing to undo yet.',
      redoEmpty: 'Nothing to redo yet.',
      saveStub: 'Project saving turns on in a later stage.',
      playStub: 'The game runtime lands in the next stage.',
      exportStub: 'Export turns on in the next stage.',
      savedToast: 'Project saved.',
      saveFailed: 'Could not save — try again.',
      autosavedToast: 'Autosaved.',
      agentCursor: 'Assistant',
      agentUi: {
        title: 'Assistant',
        subtitle: 'Builds beside you with your own key, step by step.',
        comingNote: '',
        chatPlaceholder: 'Tell me what to build… e.g. "make a platform and add three coins"',
        send: 'Send',
        stop: 'Stop',
        settings: 'Connection settings',
        providerUrl: 'Provider URL (HTTPS)',
        model: 'Model',
        apiKey: 'API key',
        keyPlaceholder: 'Key stays in the OS keyring only',
        saveKey: 'Save key',
        clearKey: 'Clear key',
        keySavedKeyring: 'Key saved in the OS keyring.',
        keySavedMemory: 'Browser preview keeps the key in memory until the tab closes.',
        keyCleared: 'Key cleared.',
        costCap: 'Per-session cost cap (USD)',
        costSpent: 'This session spent',
        checklist: 'Steps',
        log: 'Work log',
        logEmpty: 'Nothing done yet.',
        confirmTitle: 'Confirmation needed',
        confirmYes: 'Confirm and run',
        confirmNo: 'Cancel',
        undoStep: 'Undo',
        playtestPassed: 'Playtest passed',
        playtestFailed: 'Playtest found a problem',
        playtestDetail: 'ticks',
        coins: 'coins',
        goal: 'goal reached',
        stopped: 'Stopped.',
        costCapReached: 'This session hit its cost cap; I stopped.',
        errorPrefix: 'Could not do that: ',
        screenshot: 'Screenshot captured',
        providerReply: 'Reply',
        keyMissing: 'No API key set — using the built-in planner now.',
        offlineNote: 'The built-in planner handles common requests even without a key.',
        toolNames: {
          read: 'Read project',
          create: 'Create',
          modify: 'Modify',
          delete: 'Delete',
          paint: 'Paint tiles',
          behaviour: 'Behaviour',
          playtest: 'Playtest',
          screenshot: 'Screenshot',
          export: 'Export',
          variable: 'Variable',
          deleteConfirm: 'Delete (needs confirmation)',
        },
      },
      exportUi: {
        dialogTitle: 'HTML5 export',
        dialogSubtitle: 'Build a standalone game that runs offline by double-clicking index.html.',
        targetWeb: 'Web (HTML5)',
        targetDesktop: 'Desktop',
        targetAndroid: 'Android',
        soon: 'Soon',
        nameLabel: 'Output file name',
        iconLabel: 'Game icon',
        start: 'Export HTML5',
        steps: ['Validate project', 'Pack images and audio', 'Build final files'],
        exporting: 'Building…',
        done: 'Ready!',
        totalSize: 'Total size',
        zipSize: 'Zip size',
        runNow: 'Run now',
        downloadZip: 'Download zip',
        close: 'Close',
        strippedTitle: 'Unused items stripped',
        strippedNone: 'Everything is used.',
        filesTitle: 'Exported files',
        warningsTitle: 'Notes',
        errorPrefix: 'Export failed: ',
        runBlocked: 'The browser blocked the game window — download the zip instead.',
        projectZipTitle: 'Full project',
        projectZipExport: 'Export project zip',
        projectZipImport: 'Import project zip',
        projectZipImported: 'Project imported.',
        projectZipError: 'That project zip was not valid: ',
        category: {
          shell: 'Game shell',
          wasm: 'Simulation core',
          data: 'Compiled data',
          atlas: 'Image atlas',
          audio: 'Audio',
          fonts: 'Fonts',
          docs: 'Docs & licences',
        },
      },
      runtimeLoading: 'Getting your game ready…',
      runtimeError: 'The game could not start — hit Play again.',
      runtimeHint: 'Arrow keys or WASD to move, Space to jump, Shift to run, Esc to stop.',
      runtimeOverlayTitle: 'Performance',
      fpsLabel: 'FPS',
      tickMsLabel: 'Sim ms',
      drawCallsLabel: 'Draw calls',
      tickLabel: 'Tick',
      runtimeGoal: 'Goal reached!',
      runtimeStartSubtitle: 'Two short levels — grab the coins and reach the flag.',
      runtimeStart: 'Start game',
      runtimeStartHint: 'Tap to start',
      runtimeWatchTitle: 'Variable watch',
      runtimeWatchHint: 'F8 to toggle',
      runtimeScriptErrorTitle: 'Game script error',
      runtimeScriptErrorHint: 'The game paused safely. Fix the code and play again.',
      runtimeScriptLine: 'Line',
      runtimeConsoleTitle: 'Console',
      runtimeConsoleClear: 'Clear',
      runtimeControls: 'Run with ← → or A/D, jump with Space, hold Shift to sprint.',
      runtimeWinTitle: 'You win!',
      runtimeWinSubtitle: 'You cleared both levels.',
      runtimeReplay: 'Play again',
      hudCoins: 'Coins',
      templateName: 'Tiny Platformer',
      emptyName: 'Empty game',
      tools: {
        select: 'Select',
        brush: 'Brush',
        fill: 'Bucket fill',
        rect: 'Rectangle',
        eraser: 'Eraser',
        eyedropper: 'Eyedropper',
      },
      toolsTitle: 'Tools',
      layers: {
        ground: 'Ground',
        decoration: 'Decoration',
        collision: 'Collision',
        foreground: 'Foreground',
      },
      tilesTitle: 'Tiles',
      layersTitle: 'Layers',
      snap: 'Snap to grid',
      dragHint: 'Drag and drop onto the scene',
      tileGrass: 'Grass',
      tileSpike: 'Spikes',
      tileGem: 'Gem',
      tileFloor: 'Floor',
      tileWall: 'Wall',
      tileDoor: 'Door',
      tileTarget: 'Target',
      tileSwitch: 'Switch',
      tileSpring: 'Spring',
      tileWater: 'Water',
      tileLadder: 'Ladder',
      tileSlope: 'Slope',
      emptySelection: 'Select something on the scene to tune its settings here.',
      selectionTitle: 'Selected',
      fieldX: 'X',
      fieldY: 'Y',
      fieldRotation: 'Rotation',
      fieldScaleX: 'Scale X',
      fieldScaleY: 'Scale Y',
      fieldOpacity: 'Opacity',
      undoDone: 'Undone.',
      redoDone: 'Redone.',
      nothingToUndo: 'Nothing to undo yet.',
      nothingToRedo: 'Nothing to redo yet.',
      commandFailed: 'That did not work — try again.',
      entityLabel: 'Object',
      dragToPlace: 'Drop onto the scene to place it',
      cmdMove: 'Move',
      cmdResize: 'Resize',
      cmdRotate: 'Rotate',
      cmdPaint: 'Paint tiles',
      cmdErase: 'Erase tiles',
      cmdFill: 'Fill area',
      cmdPlace: 'Place on scene',
      cmdDelete: 'Delete',
      motorTitle: 'Platformer motor',
      addMotor: 'Add platformer motor',
      motorFeel: 'Movement feel',
      motorPresets: { snappy: 'Snappy', floaty: 'Floaty', heavy: 'Heavy' },
      addBody: 'Add collision body',
      bodyTitle: 'Collision body',
      cameraTargetTitle: 'Camera target',
      addCameraTarget: 'Add camera target',
      cameraTargetWeight: 'Weight',
      cameraTargetLookahead: 'Lookahead',
      soundEmitterTitle: 'Sound emitter',
      addSoundEmitter: 'Add sound emitter',
      emitterClip: 'Clip',
      emitterVolume: 'Volume',
      emitterLoop: 'Looping',
      emitterSpatial: 'Spatial (pans with camera)',
      effectsUi: {
        title: 'Particles & juice',
        subtitle: 'Keep particles, weather and juice effects alive and light.',
        qualityTitle: 'Particle quality',
        qualityHigh: 'High',
        qualityLow: 'Low (half counts)',
        qualityHint: 'Low tier halves particle counts so weak PCs stay smooth.',
        stress: '2000-particle stress test',
        stressHint: 'Turns on a 2000-particle burst to measure frame cost.',
        fps: 'FPS',
        particleCount: 'Particles',
        presetsTitle: 'Preset library',
        presetsHint: 'Pick one to see its live preview.',
        presets: {
          explosion: 'Explosion',
          sparkle: 'Sparkle',
          dust: 'Dust',
          rain: 'Rain',
          snow: 'Snow',
          fireflies: 'Fireflies',
        },
        previewTitle: 'Live preview',
        previewHint: 'The same particles run in-game and in exports through the Rust runtime.',
        emitterTitle: 'Entity emitter',
        emitterHint: 'Attach a continuous emitter to the selected entity.',
        addEmitter: 'Add emitter',
        emitterPreset: 'Particle preset',
        rate: 'Rate (per second)',
        lifetime: 'Lifetime (s)',
        speed: 'Speed',
        spread: 'Spread (deg)',
        size: 'Size',
        color: 'Colour',
        active: 'Active',
        visualOnly: 'Visual only (never affects gameplay)',
        weatherTitle: 'Scene weather',
        weatherHint: 'Rain, snow or fireflies across the whole scene; visual-only and deterministic.',
        weatherKind: 'Weather kind',
        weatherIntensity: 'Intensity',
        weatherWind: 'Wind',
        weatherKinds: {
          none: 'No weather',
          rain: 'Rain',
          snow: 'Snow',
          fireflies: 'Fireflies',
        },
      },
      storyUi: {
        title: 'Story and inventory',
        subtitle: 'Write branching dialogue with conditions, build quests and organise the inventory; every change is one Undo step.',
        tabs: {
          dialogue: 'Dialogue',
          quests: 'Quests',
          inventory: 'Inventory',
          save: 'Save & map',
        },
        newDialogue: 'New dialogue',
        deleteDialogue: 'Remove dialogue',
        dialogueName: 'Dialogue name',
        startNode: 'Start node',
        addNode: 'New node',
        deleteNode: 'Remove node',
        speaker: 'Speaker',
        textFa: 'Persian text',
        textEn: 'English text',
        nextNode: 'Next node',
        noNext: 'End dialogue',
        choices: 'Choices',
        addChoice: 'New choice',
        deleteChoice: 'Remove choice',
        choiceFa: 'Persian choice text',
        choiceEn: 'English choice text',
        condition: 'Show when',
        conditionNone: 'Always',
        conditionVariable: 'Variable reaches value',
        conditionItem: 'Has enough items',
        conditionThreshold: 'Minimum value',
        conditionCount: 'Required count',
        effects: 'Effects',
        addEffect: 'New effect',
        removeEffect: 'Remove effect',
        effectVariable: 'Variable',
        effectItem: 'Item',
        effectQuest: 'Quest',
        effectAmount: 'Add amount',
        effectCount: 'Count',
        effectValue: 'Exact value',
        effectAddVariable: 'Add to variable',
        effectSetVariable: 'Set variable',
        effectGiveItem: 'Give item',
        effectStartQuest: 'Start quest',
        effectCompleteQuest: 'Complete quest',
        previewTitle: 'Live preview',
        previewHint: 'Text types out on screen; click choices to follow the branch.',
        previewRestart: 'Restart',
        previewDoneLabel: 'The end',
        warningsTitle: 'Dialogue warnings',
        noWarnings: 'Dialogue path is healthy: no dead ends or unreachable nodes.',
        npcTitle: 'NPC interaction',
        npcHint: 'Attach an NPC so the player can face it and press interact to talk.',
        npcNoEntity: 'Select an entity on the canvas first.',
        npcAdd: 'Add NPC to selection',
        npcRemove: 'Remove NPC',
        npcDialogue: 'NPC dialogue',
        npcPromptFa: 'Persian prompt',
        npcPromptEn: 'English prompt',
        npcRange: 'Interact range',
        npcAttached: 'This entity is now an NPC.',
        questsTitle: 'Quests',
        questsHint: 'Each quest has steps; when a step variable reaches its target the quest pays its variable and item reward.',
        newQuest: 'New quest',
        deleteQuest: 'Remove quest',
        questNameFa: 'Persian name',
        questNameEn: 'English name',
        stepsTitle: 'Steps',
        addStep: 'New step',
        deleteStep: 'Remove step',
        stepFa: 'Persian step text',
        stepEn: 'English step text',
        stepVariable: 'Step variable',
        stepTarget: 'Numeric target',
        rewardTitle: 'Completion reward',
        rewardVariable: 'Reward variable',
        rewardAmount: 'Reward amount',
        rewardItem: 'Reward item',
        rewardItemNone: 'No item',
        rewardItemCount: 'Reward item count',
        questEmpty: 'No quests yet.',
        inventoryTitle: 'Inventory',
        inventoryHint: 'Define consumables, equipment and keys; the in-game grid uses them right away.',
        newItem: 'New item',
        deleteItem: 'Remove item',
        itemNameFa: 'Persian name',
        itemNameEn: 'English name',
        itemDescFa: 'Persian description',
        itemDescEn: 'English description',
        itemKind: 'Item kind',
        itemStack: 'Stack size',
        itemUseVariable: 'Use variable',
        itemUseNone: 'No variable',
        itemUseAmount: 'Use effect amount',
        itemEmpty: 'No items yet.',
        gridTitle: 'Inventory grid',
        gridEmpty: 'The bag is empty; create an item to see it here.',
        use: 'Use',
        equip: 'Equip',
        equipped: 'Equipped',
        stackLabel: 'Count',
        kinds: {
          consumable: 'Consumable',
          equip: 'Equip',
          key: 'Key',
        },
        runtimeQuestTitle: 'Quests',
        runtimeInventoryTitle: 'Inventory',
        runtimePromptKey: 'Talk',
        runtimeDialogueNext: 'Continue',
        runtimeDialogueClose: 'Close',
        runtimeUse: 'Use',
        runtimeEquip: 'Equip',
        runtimeEquipped: 'Equipped',
        saveUi: {
          title: 'Saves and level map',
          subtitle: 'Set up autosave checkpoints, save slots and the level map; every change is one Undo step.',
          slotsTitle: 'Save slots',
          slotsHint: 'Players can save into these slots and continue later; the previous save stays as a backup copy.',
          persistScene: 'Keep scene state',
          persistSceneHint: 'Hero position, health, enemies and coins stay in the save.',
          persistStory: 'Keep quests and inventory',
          persistStoryHint: 'Started quests, bag items and equipment stay in the save.',
          autosave: 'Autosave at checkpoints',
          autosaveHint: 'Touching a checkpoint saves automatically so players can continue after closing.',
          saveSlots: 'Slot count',
          saveSlotsHint: 'Between 1 and 5 slots; three suits most games.',
          mapTitle: 'Level map',
          mapHint: 'Each level becomes a card on the map; earning stars unlocks the next level.',
          mapNameFa: 'Map title (Persian)',
          mapNameEn: 'Map title (English)',
          createMap: 'Create level map',
          nodesTitle: 'Map levels',
          addNode: 'Add level',
          removeNode: 'Remove',
          nodeScene: 'Scene',
          nodeTitleFa: 'Persian name',
          nodeTitleEn: 'English name',
          unlockVariable: 'Unlocks with variable',
          unlockNone: 'Open from the start',
          starsVariable: 'Stars from variable',
          starsNone: 'No stars',
          previewTitle: 'Map preview',
          previewLocked: 'Locked',
          previewStars: 'stars',
          mapEmpty: 'No levels on the map yet; add a scene.',
        },
      },
      enemyUi: {
        title: 'Enemy brains',
        subtitle: 'Give each enemy a behaviour recipe, tune the numbers and draw its patrol path on the canvas.',
        globalDifficulty: 'Whole-game difficulty',
        difficultyHint: 'Multiplies speed and attack timing for every enemy.',
        brainsTitle: 'Scene enemies',
        noEnemy: 'Pick an enemy on the canvas to tune its brain.',
        addBrain: 'Add brain to selection',
        addBoss: 'Add boss pattern',
        selectedHint: 'Selected: {name}',
        presetTitle: 'Behaviour recipe',
        presetHint: 'Pick one — the sentence explains what it does.',
        presets: {
          patrol: 'Patrol',
          chase: 'Chase',
          flee: 'Flee',
          guard: 'Guard',
          shoot: 'Shoot',
          leap: 'Leap',
        },
        sentences: {
          patrol: 'Walks between waypoints; when the player enters radius {radius} it gives chase.',
          chase: 'Sees the player within radius {radius} and chases at speed {speed}.',
          flee: 'Runs away from the player inside radius {radius}.',
          guard: 'Guards its home spot and returns after the player leaves.',
          shoot: 'Fires at the player within radius {radius} and range {range}, one shot every {cooldown} ticks.',
          leap: 'Leaps at the player inside radius {radius} for a fast strike.',
        },
        tuningTitle: 'Tuning',
        perception: 'Perception radius',
        speed: 'Speed',
        enemyDifficulty: 'This enemy difficulty',
        attackRange: 'Attack range',
        cooldown: 'Shot interval (ticks)',
        projectileSpeed: 'Projectile speed',
        lineOfSight: 'Walls block sight',
        projectile: 'Projectile',
        none: 'No projectile',
        waypointsTitle: 'Patrol path',
        waypointsHint: 'Turn on canvas editing, then click the scene to add waypoints.',
        waypointEdit: 'Edit path on canvas',
        waypointDone: 'Done',
        waypointClear: 'Clear path',
        waypointCount: '{n} points',
        bossTitle: 'Boss phases',
        bossHint: 'Each phase is a card stack that activates as boss health drops; cards run in order.',
        phaseName: 'Phase name',
        phaseHp: 'Health cap',
        phaseInterval: 'Card interval (ticks)',
        addPhase: 'Add phase',
        removePhase: 'Remove phase',
        addBossCard: 'Add card',
        removeCard: 'Remove',
        action: 'Action',
        targetEntity: 'Target',
        seconds: 'Seconds',
        speedValue: 'Speed',
        strength: 'Strength',
        duration: 'Duration',
        spread: 'Spread',
        clip: 'Sound clip',
        volume: 'Volume',
        actions: {
          shootAtPlayer: 'Shoot at player',
          spawn: 'Spawn entity',
          playSound: 'Play sound',
          wait: 'Wait',
          patrol: 'Patrol',
          chasePlayer: 'Chase player',
          cameraShake: 'Camera shake',
        },
        applyFailed: 'That change was not applied.',
        difficultyLabel: 'Difficulty',
        waypointHintCanvas: 'Click the canvas to add a waypoint.',
      },
      soundUi: {
        title: 'Sound & music',
        subtitle: 'Tune the game audio here; every change is one Undo step.',
        busesTitle: 'Audio buses',
        master: 'Master',
        music: 'Music',
        sfx: 'Effects',
        ui: 'Menu UI',
        mutedOnBlur: 'Mute when the game loses focus',
        crossfade: 'Music crossfade (s)',
        loopStart: 'Music loop start (s)',
        loopEnd: 'Music loop end (s)',
        sceneMusic: 'Music for this scene',
        sceneMusicNone: 'No music',
        libraryTitle: 'CC0 sound library',
        libraryNote: 'Every sound in this library is recorded as CC0 and shipped in the project.',
        play: 'Play',
        stop: 'Stop',
        synthTitle: 'SFX synth',
        synthNote: 'Shape jump, coin, explosion and more with pitch and length; Rust renders a real WAV.',
        pitch: 'Pitch',
        length: 'Length (s)',
        addToProject: 'Add to project',
        adding: 'Adding…',
        waveform: 'Waveform',
        savedToast: 'SFX rendered and added to the project.',
        presets: {
          jump: 'Jump',
          coin: 'Coin',
          hit: 'Hit',
          explosion: 'Explosion',
          powerup: 'Power-up',
          laser: 'Laser',
          click: 'Click',
          step: 'Step',
          checkpoint: 'Checkpoint',
          select: 'Select',
        },
      },
      motor: {
        moveSpeed: 'Run speed',
        jumpPower: 'Jump power',
        coyoteTime: 'Coyote time',
        jumpBuffer: 'Jump buffer',
        maxFall: 'Max fall speed',
        gravity: 'Gravity',
        fallMultiplier: 'Fall multiplier',
        apexHang: 'Apex hang',
      },
      body: {
        width: 'Width',
        height: 'Height',
        trigger: 'Trigger zone (events only)',
      },
      behaviourUi: {
        targetGlobal: 'Global behaviour',
        globalName: 'Global rules',
        rulesSuffix: 'rules',
        create: 'Create behaviour',
        builderTitle: 'Sentence builder',
        noCards: 'No cards yet — build one with the sentence builder.',
        addCard: 'Add card',
        when: 'When',
        then: 'Then',
        cardError: 'Card {n} has a problem — fill in the missing slots.',
        dragHint: 'Drag to reorder',
        keyAction: 'Key',
        tag: 'Tag',
        speed: 'Speed',
        power: 'Power',
        variable: 'Variable',
        amount: 'Amount',
        scene: 'Scene',
        clip: 'Sound',
        volume: 'Volume',
        crossfade: 'Crossfade (s)',
        strength: 'Shake strength',
        duration: 'Duration (s)',
        panX: 'Target X',
        panY: 'Target Y',
        zoom: 'Zoom',
        followTarget: 'Follow target',
        x: 'X',
        y: 'Y',
        timerSeconds: 'Seconds',
        eventName: 'Event name',
        varOp: 'Operation',
        value: 'Value',
        valueMax: 'Up to',
        waitSeconds: 'Wait (seconds)',
        tweenDuration: 'Duration (seconds)',
        spawnEntity: 'Entity to spawn',
        consumeKey: 'Consume the key',
        spawnSpread: 'Random spread',
        variablesTitle: 'Variables',
        variableName: 'Variable name',
        variableType: 'Type',
        variableScope: 'Scope',
        variableValue: 'Initial value',
        persistent: 'Keep in save data',
        addVariable: 'New variable',
        deleteVariable: 'Delete variable',
        scopeGlobal: 'Whole game',
        scopeScene: 'This scene',
        varOps: { set: 'set to', add: 'add', sub: 'subtract', mul: 'multiply by', div: 'divide by', random: 'random between' },
        varTypes: { number: 'Number', bool: 'True / false', text: 'Text', list: 'Number list' },
        codeMode: 'Code',
        codeTitle: 'Behaviour code',
        codeLanguage: 'Language',
        codeJs: 'JavaScript',
        codeTs: 'TypeScript',
        codeApply: 'Save code',
        codeClear: 'Clear code',
        codeClose: 'Close',
        codeHint: 'Code and cards run together; press F8 in Play to watch variables.',
        codeHasScript: 'has code',
        codeNoScript: 'no code',
        triggers: {
          onStart: 'the game starts',
          onUpdate: 'every tick',
          onKeyPressed: 'a key is pressed',
          onCollide: 'it hits something',
          onTriggerEnter: 'it enters a zone',
          onTriggerExit: 'it leaves a zone',
          onCollect: 'a coin is collected',
          onBlockOnTarget: 'a block lands on a target',
          onHealthZero: 'health reaches zero',
          onVariableChanged: 'a variable changes',
          onTimer: 'the timer rings',
          onEvent: 'an event arrives',
        },
        actions: {
          moveWithKeys: 'move with the keys',
          jump: 'jump',
          addToVariable: 'add to a variable',
          takeDamage: 'take damage',
          changeScene: 'go to a scene',
          reachGoal: 'reach the goal',
          playSound: 'play a sound',
          stopSound: 'stop the sound',
          playMusic: 'play music',
          destroySelf: 'remove itself',
          patrol: 'patrol back and forth',
          cameraShake: 'shake the camera',
          cameraPan: 'pan the camera there',
          cameraZoom: 'zoom the camera',
          cameraFollow: 'follow that target',
          changeVariable: 'change a variable',
          wait: 'wait a moment',
          tweenTo: 'glide to a point',
          spawn: 'spawn an entity',
          broadcastEvent: 'send an event',
          chasePlayer: 'chase the player',
          wander: 'wander around',
          shootAtPlayer: 'shoot at the player',
          changeSceneIf: 'go to a scene if a variable is enough',
          burst: 'burst particles',
          hitStop: 'freeze time for a beat',
          flash: 'flash a colour',
          squash: 'squash and stretch',
          tweenScale: 'tween scale',
          tweenOpacity: 'tween opacity',
        },
      },
    },
  },
};

const PERSIAN_DIGITS = ['۰', '۱', '۲', '۳', '۴', '۵', '۶', '۷', '۸', '۹'] as const;

/** Persian UI prose uses Persian digits; numeric fields and code stay Latin. */
export function toPersianDigits(value: string | number): string {
  return String(value).replace(/[0-9]/g, (digit) => PERSIAN_DIGITS[Number(digit)] ?? digit);
}

export function isLang(value: unknown): value is Lang {
  return value === 'fa' || value === 'en';
}
