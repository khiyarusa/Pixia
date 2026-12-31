// Typed Tauri <-> Rust bridge projection (docs/01, stage 01).
//
// These DTOs are read-only projections of the Rust-owned IR; TypeScript never
// owns project truth and never mutates these shapes except through commands
// sent back over the versioned bridge. No `any` anywhere.
import { invoke } from '@tauri-apps/api/core';

export const BRIDGE_SCHEMA_VERSION = 1;
export const IR_SCHEMA_VERSION = 19;

export type IdDto = number;
export type ActorDto = 'user' | 'ai' | 'system';

export type ComponentKindDto =
  | 'transform'
  | 'sprite'
  | 'body'
  | 'platformerMotor'
  | 'topDownMotor'
  | 'runnerMotor'
  | 'gridMotor'
  | 'movingPlatform'
  | 'crumble'
  | 'health'
  | 'damage'
  | 'collectible'
  | 'tag'
  | 'cameraTarget'
  | 'soundEmitter'
  | 'enemyAi'
  | 'bossPattern'
  | 'particleEmitter'
  | 'npc';

export interface TransformDto {
  type: 'transform';
  x: number;
  y: number;
  rotation: number;
  scaleX: number;
  scaleY: number;
  flipX: boolean;
  flipY: boolean;
}

export interface SpriteDto {
  type: 'sprite';
  asset: IdDto | null;
  frame: number;
  tint: string;
  opacity: number;
  sortingLayer: number;
  orderInLayer: number;
}

export interface BodyDto {
  type: 'body';
  kind: 'static' | 'kinematic' | 'dynamic';
  shape: 'aabb' | 'circle' | 'capsule';
  width: number;
  height: number;
  offsetX: number;
  offsetY: number;
  layer: number;
  mask: number;
  trigger: boolean;
}

export interface PlatformerMotorDto {
  type: 'platformerMotor';
  moveSpeed: number;
  jumpPower: number;
  coyoteTime: number;
  jumpBuffer: number;
  maxFall: number;
  gravity: number;
  fallMultiplier: number;
  apexHang: number;
  apexThreshold: number;
  groundAccel: number;
  airAccel: number;
  friction: number;
  wallJumpPower: number;
  wallSlideSpeed: number;
  dashSpeed: number;
  dashTicks: number;
  dashCooldown: number;
}

export interface TopDownMotorDto {
  type: 'topDownMotor';
  moveSpeed: number;
  acceleration: number;
  friction: number;
  pushStrength: number;
}

export interface RunnerMotorDto {
  type: 'runnerMotor';
  baseSpeed: number;
  maxSpeed: number;
  speedRamp: number;
  jumpPower: number;
  gravity: number;
  slideSeconds: number;
}

export interface GridMotorDto {
  type: 'gridMotor';
  parMoves: number;
}

export interface MovingPlatformDto {
  type: 'movingPlatform';
  amplitudeX: number;
  amplitudeY: number;
  periodTicks: number;
  phaseTicks: number;
}

export interface CrumbleDto {
  type: 'crumble';
  delayTicks: number;
  respawnTicks: number;
}

export interface RunnerChunkDto {
  id: IdDto;
  name: string;
  widthTiles: number;
  difficulty: number;
  gapStart: number;
  gapTiles: number;
  obstacleTile: number;
  obstacleHeight: number;
  slideTile: number;
  slideClearance: number;
  coins: number;
}

export type AiPresetDto = 'patrol' | 'chase' | 'flee' | 'guard' | 'shoot' | 'leap';

export interface AiWaypointDto {
  x: number;
  y: number;
}

export interface EnemyAiDto {
  type: 'enemyAi';
  preset: AiPresetDto;
  perceptionRadius: number;
  speed: number;
  difficulty: number;
  attackRange: number;
  attackCooldownTicks: number;
  projectileSpeed: number;
  lineOfSight: boolean;
  projectile?: IdDto | null;
  waypoints?: AiWaypointDto[];
}

export interface BossPhaseDto {
  name: string;
  hpRatio: number;
  intervalTicks: number;
  cards: BehaviourCardDto[];
}

export interface BossPatternDto {
  type: 'bossPattern';
  phases: BossPhaseDto[];
}

export type ParticlePresetDto = 'explosion' | 'sparkle' | 'dust' | 'rain' | 'snow' | 'fireflies';
export type WeatherKindDto = 'none' | 'rain' | 'snow' | 'fireflies';

export interface ParticleEmitterDto {
  type: 'particleEmitter';
  preset: ParticlePresetDto;
  rate: number;
  lifetime: number;
  speed: number;
  spread: number;
  size: number;
  color: string;
  active: boolean;
  visualOnly: boolean;
}

export interface WeatherSettingsDto {
  kind: WeatherKindDto;
  intensity: number;
  wind: number;
}

export interface PersistenceSettingsDto {
  persistSceneState: boolean;
  persistQuestsInventory: boolean;
  autosaveCheckpoints: boolean;
  saveSlots: number;
}

export interface LevelMapNodeDto {
  scene: IdDto;
  titleFa: string;
  titleEn: string;
  unlockVariable?: IdDto | null;
  starsVariable?: IdDto | null;
}

/** Metadata read from a game save slot (stage 28). */
export interface GameSaveMeta {
  saveVersion: number;
  slot: number;
  timestampMs: number;
  sceneName: string;
  thumbnail: string | null;
  checkpoint: boolean;
}

export interface LevelMapDto {
  titleFa: string;
  titleEn: string;
  nodes: LevelMapNodeDto[];
}

export type MobileOrientationDto = 'auto' | 'landscape' | 'portrait';
export type TouchControlKindDto = 'joystick' | 'button';
export type TouchActionDto = 'move' | 'jump' | 'dash' | 'fire' | 'pause' | 'interact';

export interface MobileSettingsDto {
  orientation: MobileOrientationDto;
  safeAreaInset: number;
  defaultLowTier: boolean;
}

export interface TouchControlDto {
  key: string;
  kind: TouchControlKindDto;
  action: TouchActionDto;
  x: number;
  y: number;
  width: number;
  height: number;
  labelFa: string;
  labelEn: string;
}

export interface LocaleEntryDto {
  key: string;
  fa: string;
  en: string;
}

export interface NpcDto {
  type: 'npc';
  dialogue: IdDto;
  promptFa: string;
  promptEn: string;
  range: number;
}

export type ItemKindDto = 'consumable' | 'equip' | 'key';

export interface ItemDefDto {
  id: IdDto;
  nameFa: string;
  nameEn: string;
  descriptionFa?: string;
  descriptionEn?: string;
  kind?: ItemKindDto;
  stackMax?: number;
  useVariable?: IdDto | null;
  useAmount?: number;
}

export type DialogueConditionDto =
  | { type: 'variableAtLeast'; variable: IdDto; atLeast: number }
  | { type: 'hasItem'; item: IdDto; count: number };

export type DialogueEffectDto =
  | { type: 'addVariable'; variable: IdDto; amount: number }
  | { type: 'setVariable'; variable: IdDto; value: number }
  | { type: 'giveItem'; item: IdDto; count: number }
  | { type: 'startQuest'; quest: IdDto }
  | { type: 'completeQuest'; quest: IdDto };

export interface DialogueChoiceDto {
  id: IdDto;
  textFa: string;
  textEn: string;
  next?: IdDto | null;
  condition?: DialogueConditionDto | null;
  effects?: DialogueEffectDto[];
}

export interface DialogueNodeDto {
  id: IdDto;
  speaker?: string;
  textFa: string;
  textEn: string;
  choices?: DialogueChoiceDto[];
  next?: IdDto | null;
}

export interface DialogueDto {
  id: IdDto;
  name: string;
  start?: IdDto | null;
  nodes: DialogueNodeDto[];
}

export interface QuestStepDto {
  textFa: string;
  textEn: string;
  variable: IdDto;
  target: number;
}

export interface QuestDto {
  id: IdDto;
  nameFa: string;
  nameEn: string;
  steps: QuestStepDto[];
  rewardVariable: IdDto;
  rewardAmount?: number;
  rewardItem?: IdDto | null;
  rewardItemCount?: number;
}

export interface StoryDialoguePayload {
  dialogueId: number;
  dialogueName: string;
  nodeId: number;
  speaker: string;
  textFa: string;
  textEn: string;
  choices: Array<{ index: number; textFa: string; textEn: string }>;
  hasNext: boolean;
}

export interface StoryStateDto {
  dialogue: StoryDialoguePayload | null;
  prompt: { npcId: number; promptFa: string; promptEn: string } | null;
  quests: Array<{
    index: number;
    id: number;
    nameFa: string;
    nameEn: string;
    state: 'inactive' | 'active' | 'done';
    steps: Array<{
      textFa: string;
      textEn: string;
      current: number;
      target: number;
      done: boolean;
    }>;
  }>;
  inventory: Array<{
    index: number;
    itemId: number;
    nameFa: string;
    nameEn: string;
    descriptionFa: string;
    descriptionEn: string;
    kind: ItemKindDto;
    count: number;
    stackMax: number;
    equipped: boolean;
    usable: boolean;
    equippable: boolean;
  }>;
  activeQuests: number;
  ownedItems: number;
}

export interface HealthDto {
  type: 'health';
  max: number;
  current: number;
  invincibleTime: number;
}

export interface DamageDto {
  type: 'damage';
  amount: number;
  knockback: number;
  team: string;
}

export interface CollectibleDto {
  type: 'collectible';
  variable: IdDto | null;
  amount: number;
  respawn: boolean;
}

export interface TagDto {
  type: 'tag';
  tags: string[];
}

export interface CameraTargetDto {
  type: 'cameraTarget';
  weight: number;
  lookahead: number;
}

export interface SoundEmitterDto {
  type: 'soundEmitter';
  clip: string;
  volume: number;
  loop: boolean;
  spatial: boolean;
}

export type ComponentDto =
  | TransformDto
  | SpriteDto
  | BodyDto
  | PlatformerMotorDto
  | TopDownMotorDto
  | RunnerMotorDto
  | GridMotorDto
  | MovingPlatformDto
  | CrumbleDto
  | HealthDto
  | DamageDto
  | CollectibleDto
  | TagDto
  | CameraTargetDto
  | SoundEmitterDto
  | EnemyAiDto
  | BossPatternDto
  | ParticleEmitterDto
  | NpcDto;

export interface EntityDto {
  id: IdDto;
  name: string;
  components: ComponentDto[];
}

export interface TileCellDto {
  x: number;
  y: number;
  tile: number;
}

export interface TileChunkDto {
  x: number;
  y: number;
  cells: TileCellDto[];
}

export type AutotileModeDto = 'none' | 'full256' | 'blob47';
export type SlopeKindDto = 'none' | 'upRight' | 'upLeft';

export interface TilePropertiesDto {
  solid: boolean;
  oneWay: boolean;
  slope: SlopeKindDto;
  hazard: boolean;
  trigger: boolean;
  ladder: boolean;
  ice: boolean;
  conveyor: number;
  spring?: boolean;
  springPower?: number;
  water?: boolean;
}

export interface TilePropertiesEntryDto {
  tile: number;
  properties: TilePropertiesDto;
}

export interface TileLayerDto {
  id: IdDto;
  name: string;
  kind: 'ground' | 'decoration' | 'collision' | 'foreground';
  tileSize: number;
  visible: boolean;
  opacity?: number;
  locked?: boolean;
  parallaxX?: number;
  parallaxY?: number;
  autotile?: AutotileModeDto;
  chunks: TileChunkDto[];
}

export interface ZoomZoneDto {
  x: number;
  y: number;
  width: number;
  height: number;
  zoom: number;
}

export interface CameraSettingsDto {
  follow: boolean;
  stiffness: number;
  lookahead: number;
  deadzoneX: number;
  deadzoneY: number;
  bounds: boolean;
  zoom: number;
  pixelPerfect: boolean;
  shakeDecay: number;
  zoomZones?: ZoomZoneDto[];
  roomMode?: boolean;
}

export interface RoomDto {
  name: string;
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface AudioSettingsDto {
  masterVolume: number;
  musicVolume: number;
  sfxVolume: number;
  uiVolume: number;
  mutedOnBlur: boolean;
  crossfade: number;
  loopStart: number;
  loopEnd: number;
}

export interface SceneDto {
  id: IdDto;
  name: string;
  size: { width: number; height: number };
  background: string | null;
  entities: EntityDto[];
  layers: TileLayerDto[];
  camera?: CameraSettingsDto;
  music?: IdDto | null;
  rooms?: RoomDto[];
  ySort?: boolean;
  showMinimap?: boolean;
  weather?: WeatherSettingsDto | null;
}

export interface AssetDto {
  id: IdDto;
  name: string;
  kind: 'sprite' | 'tileset' | 'sound' | 'music' | 'font';
  path: string;
  source: string;
  licence: string;
  frames?: number;
}

export type VariableScopeDto =
  | { kind: 'global' }
  | { kind: 'scene'; scene: IdDto };

export type VariableValueDto =
  | { type: 'number'; value: number }
  | { type: 'bool'; value: boolean }
  | { type: 'text'; value: string }
  | { type: 'list'; value: number[] };

export interface VariableDto {
  id: IdDto;
  name: string;
  scope: VariableScopeDto;
  value: VariableValueDto;
  persistent?: boolean;
}

export type BehaviourTriggerDto =
  | { type: 'onStart' }
  | { type: 'onUpdate' }
  | { type: 'onKeyPressed'; action: string }
  | { type: 'onCollide'; tag: string }
  | { type: 'onTriggerEnter'; tag: string }
  | { type: 'onTriggerExit'; tag: string }
  | { type: 'onCollect' }
  | { type: 'onBlockOnTarget' }
  | { type: 'onHealthZero' }
  | { type: 'onVariableChanged'; variable: IdDto }
  | { type: 'onTimer'; seconds: number }
  | { type: 'onEvent'; name: string };

export type BehaviourActionDto =
  | { type: 'moveWithKeys'; speed: number }
  | { type: 'jump'; power: number }
  | { type: 'addToVariable'; variable: IdDto; amount: number }
  | { type: 'takeDamage'; amount: number }
  | { type: 'changeScene'; scene: IdDto }
  | { type: 'reachGoal' }
  | { type: 'playSound'; clip: string; volume: number }
  | { type: 'stopSound'; clip: string }
  | { type: 'playMusic'; clip: string; crossfade: number }
  | {
      type: 'changeVariable';
      variable: IdDto;
      op: 'set' | 'add' | 'sub' | 'mul' | 'div' | 'random';
      value: number;
      valueMax?: number;
    }
  | { type: 'wait'; seconds: number }
  | { type: 'tweenTo'; x: number; y: number; duration: number }
  | { type: 'spawn'; entity: IdDto; x: number; y: number; spread: number }
  | { type: 'broadcastEvent'; name: string }
  | { type: 'destroySelf' }
  | { type: 'patrol'; speed: number }
  | { type: 'cameraShake'; strength: number; duration: number }
  | { type: 'cameraPan'; x: number; y: number; duration: number }
  | { type: 'cameraZoom'; zoom: number; duration: number }
  | { type: 'cameraFollow'; target: string }
  | { type: 'chasePlayer'; speed: number }
  | { type: 'wander'; speed: number }
  | { type: 'shootAtPlayer'; entity: IdDto; speed: number }
  | {
      type: 'changeSceneIf';
      scene: IdDto;
      variable: IdDto;
      atLeast: number;
      consume: boolean;
    }
  | {
      type: 'burst';
      preset: ParticlePresetDto;
      count: number;
      speed: number;
      lifetime: number;
    }
  | { type: 'hitStop'; ticks: number }
  | { type: 'flash'; color: string; durationTicks: number }
  | { type: 'squash'; amount: number; durationTicks: number }
  | { type: 'tweenScale'; scaleX: number; scaleY: number; duration: number }
  | { type: 'tweenOpacity'; opacity: number; duration: number };

export interface BehaviourCardDto {
  trigger: BehaviourTriggerDto;
  action: BehaviourActionDto;
}

export type ScriptLanguageDto = 'js' | 'ts';

export interface BehaviourScriptDto {
  language?: ScriptLanguageDto;
  source: string;
}

export interface BehaviourDto {
  id: IdDto;
  name: string;
  owner: IdDto | null;
  cards: BehaviourCardDto[];
  script?: BehaviourScriptDto | null;
}

export type LoopModeDto = 'loop' | 'once' | 'pingPong';
export type AnimationBlendDto = 'snap' | 'crossfade';

export interface ConditionCatalogueEntryDto {
  id: string;
  labelFa: string;
  labelEn: string;
}

export interface FrameEventDto {
  frame: number;
  kind: string;
}

export interface AnimationDto {
  id: IdDto;
  name: string;
  asset: IdDto;
  frames: number[];
  fps: number;
  loopMode: LoopModeDto;
  blend?: AnimationBlendDto;
  events?: FrameEventDto[];
}

export type AnimationConditionDto =
  | { type: 'grounded' }
  | { type: 'airborne' }
  | { type: 'moving' }
  | { type: 'idle' }
  | { type: 'jumping' }
  | { type: 'falling' }
  | { type: 'always' }
  | { type: 'keyDown'; action: string }
  | { type: 'onEvent'; tag: string };

export interface AnimTransitionDto {
  to: string;
  condition: AnimationConditionDto;
}

export interface AnimStateDto {
  name: string;
  animation: IdDto;
  transitions: AnimTransitionDto[];
}

export interface StateMachineDto {
  id: IdDto;
  name: string;
  owner: IdDto | null;
  initial: string;
  states: AnimStateDto[];
}

export type UiAnchorDto =
  | 'topLeft'
  | 'topCenter'
  | 'topRight'
  | 'middleLeft'
  | 'center'
  | 'middleRight'
  | 'bottomLeft'
  | 'bottomCenter'
  | 'bottomRight';
export type UiWidgetKindDto = 'text' | 'button' | 'bar' | 'image' | 'joystick';
export type UiStyleDto = 'primary' | 'secondary' | 'ghost' | 'danger';
export type UiScreenKindDto = 'hud' | 'mainMenu' | 'pause' | 'win' | 'lose' | 'settings';

export type UiBindingDto =
  | { type: 'variable'; variable: IdDto }
  | { type: 'hearts' }
  | { type: 'timer' };

export type UiActionDto =
  | { type: 'none' }
  | { type: 'startGame' }
  | { type: 'pause' }
  | { type: 'resume' }
  | { type: 'restart' }
  | { type: 'win' }
  | { type: 'changeScene'; scene: IdDto }
  | { type: 'openScreen'; screen: IdDto }
  | { type: 'closeScreen' }
  | { type: 'toggleLanguage' }
  | { type: 'volumeUp' }
  | { type: 'volumeDown' }
  | { type: 'undo' }
  | { type: 'nextLevel' }
  | { type: 'startScene'; scene: IdDto };

export interface UiWidgetDto {
  id: IdDto;
  name: string;
  kind: UiWidgetKindDto;
  x: number;
  y: number;
  width: number;
  height: number;
  anchor: UiAnchorDto;
  text: string;
  textEn?: string;
  binding?: UiBindingDto;
  image?: IdDto;
  action: UiActionDto;
  style: UiStyleDto;
  fontSize: number;
  visible: boolean;
  maxValue?: number;
}

export interface UiScreenDto {
  id: IdDto;
  name: string;
  kind: UiScreenKindDto;
  widgets: UiWidgetDto[];
}

export interface ProjectDto {
  schemaVersion: number;
  pixiaVersion: string;
  gameApiVersion?: number;
  name: string;
  nextId: number;
  scenes: SceneDto[];
  assets: AssetDto[];
  variables: VariableDto[];
  behaviours: BehaviourDto[];
  animations?: AnimationDto[];
  stateMachines?: StateMachineDto[];
  tileProperties?: TilePropertiesEntryDto[];
  audio?: AudioSettingsDto;
  uiScreens?: UiScreenDto[];
  runnerChunks?: RunnerChunkDto[];
  dialogues?: DialogueDto[];
  quests?: QuestDto[];
  items?: ItemDefDto[];
  persistence?: PersistenceSettingsDto;
  levelMap?: LevelMapDto | null;
  mobile?: MobileSettingsDto;
  touchControls?: TouchControlDto[];
  agentMemory?: string[];
  strings?: LocaleEntryDto[];
  difficulty?: number;
}

export type FieldValueDto =
  | { type: 'number'; value: number }
  | { type: 'int'; value: number }
  | { type: 'bool'; value: boolean }
  | { type: 'text'; value: string }
  | { type: 'id'; value: IdDto | null };

export type CommandDto =
  | { type: 'createEntity'; scene: IdDto; entity: EntityDto }
  | {
      type: 'deleteEntity';
      scene: IdDto;
      entity: IdDto;
      restoreNextId?: number;
    }
  | { type: 'moveEntity'; entity: IdDto; x: number; y: number }
  | { type: 'renameEntity'; entity: IdDto; name: string }
  | { type: 'renameScene'; scene: IdDto; name: string }
  | { type: 'addComponent'; entity: IdDto; component: ComponentDto }
  | { type: 'removeComponent'; entity: IdDto; kind: ComponentKindDto }
  | {
      type: 'setComponentField';
      entity: IdDto;
      kind: ComponentKindDto;
      field: string;
      value: FieldValueDto;
    }
  | { type: 'paintTiles'; scene: IdDto; layer: IdDto; cells: TileCellDto[] }
  | {
      type: 'fillTiles';
      scene: IdDto;
      layer: IdDto;
      startX: number;
      startY: number;
      tile: number;
    }
  | { type: 'attachBehaviour'; behaviour: BehaviourDto }
  | { type: 'detachBehaviour'; behaviour: BehaviourDto }
  | { type: 'editBehaviourGraph'; behaviour: IdDto; cards: BehaviourCardDto[] }
  | {
      type: 'setBehaviourScript';
      behaviour: IdDto;
      script: BehaviourScriptDto | null;
    }
  | { type: 'addAsset'; asset: AssetDto }
  | { type: 'removeAsset'; asset: AssetDto; restoreNextId?: number }
  | { type: 'setDifficulty'; difficulty: number }
  | { type: 'setEnemyAi'; entity: IdDto; ai: EnemyAiDto }
  | { type: 'setAiWaypoints'; entity: IdDto; waypoints: AiWaypointDto[] }
  | { type: 'setBossPattern'; entity: IdDto; phases: BossPhaseDto[] }
  | { type: 'setParticleEmitter'; entity: IdDto; emitter: ParticleEmitterDto }
  | { type: 'setSceneWeather'; scene: IdDto; weather: WeatherSettingsDto | null }
  | { type: 'setNpc'; entity: IdDto; npc: NpcDto }
  | { type: 'setPersistence'; settings: PersistenceSettingsDto }
  | { type: 'setLevelMap'; levelMap: LevelMapDto | null }
  | { type: 'setAgentMemory'; notes: string[] }
  | { type: 'setMobileSettings'; settings: MobileSettingsDto }
  | { type: 'setTouchControls'; controls: TouchControlDto[] }
  | { type: 'setStrings'; entries: LocaleEntryDto[] }
  | { type: 'extractStrings' }
  | { type: 'addDialogue'; dialogue: DialogueDto }
  | { type: 'removeDialogue'; dialogue: DialogueDto; restoreNextId?: number }
  | { type: 'setDialogue'; dialogue: DialogueDto }
  | { type: 'addQuest'; quest: QuestDto }
  | { type: 'removeQuest'; quest: QuestDto; restoreNextId?: number }
  | { type: 'setQuest'; quest: QuestDto }
  | { type: 'addItem'; item: ItemDefDto }
  | { type: 'removeItem'; item: ItemDefDto; restoreNextId?: number }
  | { type: 'setItem'; item: ItemDefDto }
  | { type: 'createScene'; scene: SceneDto }
  | { type: 'deleteScene'; scene: SceneDto; restoreNextId?: number }
  | { type: 'addLayer'; scene: IdDto; layer: TileLayerDto }
  | { type: 'removeLayer'; scene: IdDto; layer: TileLayerDto; restoreNextId?: number }
  | { type: 'resizeScene'; scene: IdDto; width: number; height: number }
  | { type: 'setSceneBackground'; scene: IdDto; background: string | null }
  | { type: 'addAnimation'; animation: AnimationDto }
  | { type: 'removeAnimation'; animation: AnimationDto; restoreNextId?: number }
  | { type: 'setAnimation'; animation: AnimationDto }
  | { type: 'addStateMachine'; machine: StateMachineDto }
  | { type: 'removeStateMachine'; machine: StateMachineDto; restoreNextId?: number }
  | { type: 'setStateMachine'; machine: StateMachineDto }
  | {
      type: 'setLayerSettings';
      scene: IdDto;
      layer: IdDto;
      opacity: number;
      locked: boolean;
      parallaxX: number;
      parallaxY: number;
      autotile: AutotileModeDto;
    }
  | { type: 'setTileProperties'; tile: number; properties: TilePropertiesDto | null }
  | { type: 'setSceneCamera'; scene: IdDto; camera: CameraSettingsDto }
  | { type: 'setAudioSettings'; settings: AudioSettingsDto }
  | { type: 'setSceneMusic'; scene: IdDto; music: IdDto | null }
  | { type: 'addUiScreen'; screen: UiScreenDto }
  | { type: 'removeUiScreen'; screen: UiScreenDto; restoreNextId?: number }
  | { type: 'setUiScreen'; screen: UiScreenDto }
  | { type: 'setVariable'; variable: VariableDto }
  | { type: 'removeVariable'; variable: VariableDto; restoreNextId?: number };

export type ChangeKindDto =
  | 'entityCreated'
  | 'entityDeleted'
  | 'entityMoved'
  | 'entityRenamed'
  | 'sceneRenamed'
  | 'componentAdded'
  | 'componentRemoved'
  | 'fieldSet'
  | 'tilesPainted'
  | 'behaviourAttached'
  | 'behaviourDetached'
  | 'behaviourEdited'
  | 'assetAdded'
  | 'assetRemoved'
  | 'sceneCreated'
  | 'sceneDeleted'
  | 'layerAdded'
  | 'layerRemoved'
  | 'sceneResized'
  | 'sceneBackgroundSet'
  | 'animationAdded'
  | 'animationRemoved'
  | 'animationUpdated'
  | 'stateMachineAdded'
  | 'stateMachineRemoved'
  | 'stateMachineUpdated'
  | 'layerSettingsUpdated'
  | 'tilePropertiesUpdated'
  | 'sceneCameraUpdated'
  | 'audioSettingsUpdated'
  | 'sceneMusicUpdated'
  | 'uiScreenAdded'
  | 'uiScreenRemoved'
  | 'uiScreenUpdated'
  | 'variableAdded'
  | 'variableUpdated'
  | 'variableRemoved'
  | 'dialogueAdded'
  | 'dialogueRemoved'
  | 'dialogueUpdated'
  | 'questAdded'
  | 'questRemoved'
  | 'questUpdated'
  | 'itemAdded'
  | 'itemRemoved'
  | 'itemUpdated';

export interface ChangeEventDto {
  kind: ChangeKindDto;
  sceneId?: IdDto;
  entityId?: IdDto;
  componentKind?: ComponentKindDto;
  field?: string;
  layerId?: IdDto;
  behaviourId?: IdDto;
  tiles?: TileCellDto[];
  animationId?: IdDto;
  stateMachineId?: IdDto;
  uiScreenId?: IdDto;
  variableId?: IdDto;
  dialogueId?: IdDto;
  questId?: IdDto;
  itemId?: IdDto;
}

export interface TransactionDto {
  labelFa: string;
  labelEn: string;
  actor: ActorDto;
  timestampMs: number;
  commands: CommandDto[];
  inverses: CommandDto[];
  events: ChangeEventDto[];
}

export interface BridgeInfoDto {
  bridgeVersion: number;
  irSchemaVersion: number;
  historySchemaVersion: number;
  defaultHistoryLimit: number;
}

export interface ApplyResponseDto {
  project: ProjectDto;
  transaction: TransactionDto;
  undoDepth: number;
  redoDepth: number;
}

export interface BridgeErrorDto {
  code: string;
  message: string;
}

export interface SessionSnapshotDto {
  schemaVersion: number;
  project: ProjectDto;
  undoDepth: number;
  redoDepth: number;
  canUndo: boolean;
  canRedo: boolean;
  undoLabelFa: string | null;
  undoLabelEn: string | null;
  redoLabelFa: string | null;
  redoLabelEn: string | null;
  events: ChangeEventDto[];
  warnings?: string[];
  conditions?: ConditionCatalogueEntryDto[];
  blob47Table?: number[];
}

export type CoreRequestDto =
  | { method: 'bridgeInfo' }
  | { method: 'newProject'; name: string }
  | { method: 'newTemplateProject'; name: string; template?: string }
  | { method: 'importFormat'; format: string; content: string }
  | { method: 'useProject'; project: ProjectDto }
  | { method: 'snapshot' }
  | {
      method: 'applyCommands';
      actor: ActorDto;
      commands: CommandDto[];
      labelFa?: string | null;
      labelEn?: string | null;
    }
  | { method: 'undo' }
  | { method: 'redo' }
  | { method: 'historyJson' }
  | {
      method: 'placeEntity';
      scene: IdDto;
      name: string;
      assetId: IdDto;
      x: number;
      y: number;
      scale: number;
    };

export interface CoreResponseDto {
  ok: boolean;
  snapshot?: SessionSnapshotDto;
  bridgeInfo?: BridgeInfoDto;
  historyJson?: string;
  importReport?: Record<string, unknown>;
  error?: BridgeErrorDto;
}

// ---- Typed invocation wrappers ----

export function bridgeInfo(): Promise<BridgeInfoDto> {
  return invoke<BridgeInfoDto>('bridge_info');
}

export function newProject(name: string): Promise<ProjectDto> {
  return invoke<ProjectDto>('new_project', { name });
}

export function applyCommands(
  project: ProjectDto,
  actor: ActorDto,
  commands: CommandDto[],
): Promise<ApplyResponseDto> {
  return invoke<ApplyResponseDto>('apply_commands', { project, actor, commands });
}

// ---- Read-only structural guards (used by tests/workbench, never mutate) ----

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function isFiniteNumber(value: unknown): value is number {
  return typeof value === 'number' && Number.isFinite(value);
}

function isString(value: unknown): value is string {
  return typeof value === 'string';
}

function isBool(value: unknown): value is boolean {
  return typeof value === 'boolean';
}

const COMPONENT_KINDS: readonly string[] = [
  'transform',
  'sprite',
  'body',
  'platformerMotor',
  'topDownMotor',
  'runnerMotor',
  'gridMotor',
  'movingPlatform',
  'crumble',
  'health',
  'damage',
  'collectible',
  'tag',
  'cameraTarget',
  'soundEmitter',
  'enemyAi',
  'bossPattern',
  'particleEmitter',
  'npc',
];

export function isComponentDto(value: unknown): value is ComponentDto {
  if (!isRecord(value) || !isString(value.type)) return false;
  switch (value.type) {
    case 'transform':
      return (
        isFiniteNumber(value.x) &&
        isFiniteNumber(value.y) &&
        isFiniteNumber(value.rotation) &&
        isFiniteNumber(value.scaleX) &&
        isFiniteNumber(value.scaleY) &&
        isBool(value.flipX) &&
        isBool(value.flipY)
      );
    case 'sprite':
      return (
        (value.asset === null || isFiniteNumber(value.asset)) &&
        isFiniteNumber(value.frame) &&
        isString(value.tint) &&
        isFiniteNumber(value.opacity) &&
        isFiniteNumber(value.sortingLayer) &&
        isFiniteNumber(value.orderInLayer)
      );
    case 'body':
      return (
        ['static', 'kinematic', 'dynamic'].includes(String(value.kind)) &&
        ['aabb', 'circle', 'capsule'].includes(String(value.shape)) &&
        isFiniteNumber(value.width) &&
        isFiniteNumber(value.height) &&
        isFiniteNumber(value.offsetX) &&
        isFiniteNumber(value.offsetY) &&
        isFiniteNumber(value.layer) &&
        isFiniteNumber(value.mask) &&
        isBool(value.trigger)
      );
    case 'platformerMotor':
      return (
        isFiniteNumber(value.moveSpeed) &&
        isFiniteNumber(value.jumpPower) &&
        isFiniteNumber(value.coyoteTime) &&
        isFiniteNumber(value.jumpBuffer) &&
        isFiniteNumber(value.maxFall) &&
        isFiniteNumber(value.gravity) &&
        isFiniteNumber(value.fallMultiplier) &&
        isFiniteNumber(value.apexHang) &&
        isFiniteNumber(value.apexThreshold) &&
        isFiniteNumber(value.groundAccel) &&
        isFiniteNumber(value.airAccel) &&
        isFiniteNumber(value.friction) &&
        isFiniteNumber(value.wallJumpPower) &&
        isFiniteNumber(value.wallSlideSpeed) &&
        isFiniteNumber(value.dashSpeed) &&
        isFiniteNumber(value.dashTicks) &&
        isFiniteNumber(value.dashCooldown)
      );
    case 'topDownMotor':
      return (
        isFiniteNumber(value.moveSpeed) &&
        isFiniteNumber(value.acceleration) &&
        isFiniteNumber(value.friction) &&
        isFiniteNumber(value.pushStrength)
      );
    case 'runnerMotor':
      return (
        isFiniteNumber(value.baseSpeed) &&
        isFiniteNumber(value.maxSpeed) &&
        isFiniteNumber(value.speedRamp) &&
        isFiniteNumber(value.jumpPower) &&
        isFiniteNumber(value.gravity) &&
        isFiniteNumber(value.slideSeconds)
      );
    case 'gridMotor':
      return isFiniteNumber(value.parMoves);
    case 'movingPlatform':
      return (
        isFiniteNumber(value.amplitudeX) &&
        isFiniteNumber(value.amplitudeY) &&
        isFiniteNumber(value.periodTicks) &&
        isFiniteNumber(value.phaseTicks)
      );
    case 'crumble':
      return isFiniteNumber(value.delayTicks) && isFiniteNumber(value.respawnTicks);
    case 'health':
      return (
        isFiniteNumber(value.max) &&
        isFiniteNumber(value.current) &&
        isFiniteNumber(value.invincibleTime)
      );
    case 'damage':
      return (
        isFiniteNumber(value.amount) &&
        isFiniteNumber(value.knockback) &&
        isString(value.team)
      );
    case 'collectible':
      return (
        (value.variable === null || isFiniteNumber(value.variable)) &&
        isFiniteNumber(value.amount) &&
        isBool(value.respawn)
      );
    case 'tag':
      return Array.isArray(value.tags) && value.tags.every(isString);
    case 'cameraTarget':
      return isFiniteNumber(value.weight) && isFiniteNumber(value.lookahead);
    case 'soundEmitter':
      return (
        isString(value.clip) &&
        isFiniteNumber(value.volume) &&
        isBool(value.loop) &&
        isBool(value.spatial)
      );
    case 'enemyAi':
      return (
        ['patrol', 'chase', 'flee', 'guard', 'shoot', 'leap'].includes(String(value.preset)) &&
        isFiniteNumber(value.perceptionRadius) &&
        isFiniteNumber(value.speed) &&
        isFiniteNumber(value.difficulty) &&
        isFiniteNumber(value.attackRange) &&
        isFiniteNumber(value.attackCooldownTicks) &&
        isFiniteNumber(value.projectileSpeed) &&
        isBool(value.lineOfSight) &&
        (value.projectile === undefined ||
          value.projectile === null ||
          isFiniteNumber(value.projectile)) &&
        (value.waypoints === undefined ||
          (Array.isArray(value.waypoints) &&
            value.waypoints.every(
              (waypoint) =>
                isRecord(waypoint) && isFiniteNumber(waypoint.x) && isFiniteNumber(waypoint.y),
            )))
      );
    case 'bossPattern':
      return (
        Array.isArray(value.phases) &&
        value.phases.length >= 1 &&
        value.phases.length <= 6 &&
        value.phases.every(
          (phase) =>
            isRecord(phase) &&
            isString(phase.name) &&
            isFiniteNumber(phase.hpRatio) &&
            isFiniteNumber(phase.intervalTicks) &&
            Array.isArray(phase.cards) &&
            phase.cards.every(isBehaviourCardDto),
        )
      );
    case 'particleEmitter':
      return (
        ['explosion', 'sparkle', 'dust', 'rain', 'snow', 'fireflies'].includes(
          String(value.preset),
        ) &&
        isFiniteNumber(value.rate) &&
        isFiniteNumber(value.lifetime) &&
        isFiniteNumber(value.speed) &&
        isFiniteNumber(value.spread) &&
        isFiniteNumber(value.size) &&
        isString(value.color) &&
        isBool(value.active) &&
        isBool(value.visualOnly)
      );
    case 'npc':
      return (
        isFiniteNumber(value.dialogue) &&
        isString(value.promptFa) &&
        isString(value.promptEn) &&
        isFiniteNumber(value.range)
      );
    default:
      return false;
  }
}

export function isEntityDto(value: unknown): value is EntityDto {
  return (
    isRecord(value) &&
    isFiniteNumber(value.id) &&
    isString(value.name) &&
    Array.isArray(value.components) &&
    value.components.every(isComponentDto)
  );
}

export function isTileCellDto(value: unknown): value is TileCellDto {
  return (
    isRecord(value) &&
    isFiniteNumber(value.x) &&
    isFiniteNumber(value.y) &&
    isFiniteNumber(value.tile)
  );
}

export function isTileLayerDto(value: unknown): value is TileLayerDto {
  return (
    isRecord(value) &&
    isFiniteNumber(value.id) &&
    isString(value.name) &&
    ['ground', 'decoration', 'collision', 'foreground'].includes(String(value.kind)) &&
    isFiniteNumber(value.tileSize) &&
    isBool(value.visible) &&
    (value.opacity === undefined || isFiniteNumber(value.opacity)) &&
    (value.locked === undefined || isBool(value.locked)) &&
    (value.parallaxX === undefined || isFiniteNumber(value.parallaxX)) &&
    (value.parallaxY === undefined || isFiniteNumber(value.parallaxY)) &&
    (value.autotile === undefined ||
      ['none', 'full256', 'blob47'].includes(String(value.autotile))) &&
    Array.isArray(value.chunks) &&
    value.chunks.every(
      (chunk) =>
        isRecord(chunk) &&
        isFiniteNumber(chunk.x) &&
        isFiniteNumber(chunk.y) &&
        Array.isArray(chunk.cells) &&
        chunk.cells.every(isTileCellDto),
    )
  );
}

export function isZoomZoneDto(value: unknown): value is ZoomZoneDto {
  return (
    isRecord(value) &&
    isFiniteNumber(value.x) &&
    isFiniteNumber(value.y) &&
    isFiniteNumber(value.width) &&
    isFiniteNumber(value.height) &&
    isFiniteNumber(value.zoom)
  );
}

export function isCameraSettingsDto(value: unknown): value is CameraSettingsDto {
  return (
    isRecord(value) &&
    isBool(value.follow) &&
    isFiniteNumber(value.stiffness) &&
    isFiniteNumber(value.lookahead) &&
    isFiniteNumber(value.deadzoneX) &&
    isFiniteNumber(value.deadzoneY) &&
    isBool(value.bounds) &&
    isFiniteNumber(value.zoom) &&
    isBool(value.pixelPerfect) &&
    isFiniteNumber(value.shakeDecay) &&
    (value.zoomZones === undefined ||
      (Array.isArray(value.zoomZones) && value.zoomZones.every(isZoomZoneDto))) &&
    (value.roomMode === undefined || isBool(value.roomMode))
  );
}

export function isRoomDto(value: unknown): value is RoomDto {
  return (
    isRecord(value) &&
    isString(value.name) &&
    isFiniteNumber(value.x) &&
    isFiniteNumber(value.y) &&
    isFiniteNumber(value.width) &&
    isFiniteNumber(value.height)
  );
}

export function isAudioSettingsDto(value: unknown): value is AudioSettingsDto {
  return (
    isRecord(value) &&
    isFiniteNumber(value.masterVolume) &&
    isFiniteNumber(value.musicVolume) &&
    isFiniteNumber(value.sfxVolume) &&
    isFiniteNumber(value.uiVolume) &&
    isBool(value.mutedOnBlur) &&
    isFiniteNumber(value.crossfade) &&
    isFiniteNumber(value.loopStart) &&
    isFiniteNumber(value.loopEnd)
  );
}

export function isSceneDto(value: unknown): value is SceneDto {
  return (
    isRecord(value) &&
    isFiniteNumber(value.id) &&
    isString(value.name) &&
    isRecord(value.size) &&
    isFiniteNumber(value.size.width) &&
    isFiniteNumber(value.size.height) &&
    (value.background === null || isString(value.background)) &&
    Array.isArray(value.entities) &&
    value.entities.every(isEntityDto) &&
    Array.isArray(value.layers) &&
    value.layers.every(isTileLayerDto) &&
    (value.camera === undefined || isCameraSettingsDto(value.camera)) &&
    (value.music === undefined || value.music === null || isFiniteNumber(value.music)) &&
    (value.rooms === undefined ||
      (Array.isArray(value.rooms) && value.rooms.every(isRoomDto))) &&
    (value.ySort === undefined || isBool(value.ySort)) &&
    (value.showMinimap === undefined || isBool(value.showMinimap)) &&
    (value.weather === undefined ||
      value.weather === null ||
      (isRecord(value.weather) &&
        ['none', 'rain', 'snow', 'fireflies'].includes(String(value.weather.kind)) &&
        isFiniteNumber(value.weather.intensity) &&
        isFiniteNumber(value.weather.wind)))
  );
}

export function isAssetDto(value: unknown): value is AssetDto {
  return (
    isRecord(value) &&
    isFiniteNumber(value.id) &&
    isString(value.name) &&
    ['sprite', 'tileset', 'sound', 'music', 'font'].includes(String(value.kind)) &&
    isString(value.path) &&
    isString(value.source) &&
    isString(value.licence) &&
    (value.frames === undefined || isFiniteNumber(value.frames))
  );
}

export function isVariableDto(value: unknown): value is VariableDto {
  if (!isRecord(value) || !isFiniteNumber(value.id) || !isString(value.name)) {
    return false;
  }
  if (!isRecord(value.scope) || !isString(value.scope.kind)) return false;
  const scopeOk =
    value.scope.kind === 'global' ||
    (value.scope.kind === 'scene' && isFiniteNumber(value.scope.scene));
  if (!scopeOk || !isRecord(value.value) || !isString(value.value.type)) {
    return false;
  }
  const valueOk =
    (value.value.type === 'number' && isFiniteNumber(value.value.value)) ||
    (value.value.type === 'bool' && isBool(value.value.value)) ||
    (value.value.type === 'text' && isString(value.value.value)) ||
    (value.value.type === 'list' &&
      Array.isArray(value.value.value) &&
      value.value.value.every(isFiniteNumber));
  return valueOk && (value.persistent === undefined || isBool(value.persistent));
}

export function isBehaviourTriggerDto(value: unknown): value is BehaviourTriggerDto {
  if (!isRecord(value) || !isString(value.type)) return false;
  switch (value.type) {
    case 'onStart':
    case 'onUpdate':
    case 'onCollect':
    case 'onBlockOnTarget':
    case 'onHealthZero':
      return true;
    case 'onKeyPressed':
      return isString(value.action);
    case 'onCollide':
    case 'onTriggerEnter':
    case 'onTriggerExit':
      return isString(value.tag);
    case 'onVariableChanged':
      return isFiniteNumber(value.variable);
    case 'onTimer':
      return isFiniteNumber(value.seconds);
    case 'onEvent':
      return isString(value.name);
    default:
      return false;
  }
}

export function isBehaviourActionDto(value: unknown): value is BehaviourActionDto {
  if (!isRecord(value) || !isString(value.type)) return false;
  switch (value.type) {
    case 'moveWithKeys':
      return isFiniteNumber(value.speed);
    case 'jump':
      return isFiniteNumber(value.power);
    case 'addToVariable':
      return isFiniteNumber(value.variable) && isFiniteNumber(value.amount);
    case 'takeDamage':
      return isFiniteNumber(value.amount);
    case 'changeScene':
      return isFiniteNumber(value.scene);
    case 'reachGoal':
    case 'destroySelf':
      return true;
    case 'playSound':
      return isString(value.clip) && isFiniteNumber(value.volume);
    case 'stopSound':
      return isString(value.clip);
    case 'playMusic':
      return isString(value.clip) && isFiniteNumber(value.crossfade);
    case 'changeVariable':
      return (
        isFiniteNumber(value.variable) &&
        ['set', 'add', 'sub', 'mul', 'div', 'random'].includes(String(value.op)) &&
        isFiniteNumber(value.value) &&
        (value.valueMax === undefined || isFiniteNumber(value.valueMax))
      );
    case 'wait':
      return isFiniteNumber(value.seconds);
    case 'tweenTo':
      return (
        isFiniteNumber(value.x) && isFiniteNumber(value.y) && isFiniteNumber(value.duration)
      );
    case 'spawn':
      return (
        isFiniteNumber(value.entity) &&
        isFiniteNumber(value.x) &&
        isFiniteNumber(value.y) &&
        isFiniteNumber(value.spread)
      );
    case 'broadcastEvent':
      return isString(value.name);
    case 'patrol':
      return isFiniteNumber(value.speed);
    case 'cameraShake':
      return isFiniteNumber(value.strength) && isFiniteNumber(value.duration);
    case 'cameraPan':
      return (
        isFiniteNumber(value.x) && isFiniteNumber(value.y) && isFiniteNumber(value.duration)
      );
    case 'cameraZoom':
      return isFiniteNumber(value.zoom) && isFiniteNumber(value.duration);
    case 'cameraFollow':
      return isString(value.target);
    case 'chasePlayer':
    case 'wander':
      return isFiniteNumber(value.speed);
    case 'shootAtPlayer':
      return isFiniteNumber(value.entity) && isFiniteNumber(value.speed);
    case 'changeSceneIf':
      return (
        isFiniteNumber(value.scene) &&
        isFiniteNumber(value.variable) &&
        isFiniteNumber(value.atLeast) &&
        isBool(value.consume)
      );
    case 'burst':
      return (
        ['explosion', 'sparkle', 'dust', 'rain', 'snow', 'fireflies'].includes(
          String(value.preset),
        ) &&
        isFiniteNumber(value.count) &&
        isFiniteNumber(value.speed) &&
        isFiniteNumber(value.lifetime)
      );
    case 'hitStop':
      return isFiniteNumber(value.ticks);
    case 'flash':
      return isString(value.color) && isFiniteNumber(value.durationTicks);
    case 'squash':
      return isFiniteNumber(value.amount) && isFiniteNumber(value.durationTicks);
    case 'tweenScale':
      return (
        isFiniteNumber(value.scaleX) &&
        isFiniteNumber(value.scaleY) &&
        isFiniteNumber(value.duration)
      );
    case 'tweenOpacity':
      return isFiniteNumber(value.opacity) && isFiniteNumber(value.duration);
    default:
      return false;
  }
}

export function isBehaviourCardDto(value: unknown): value is BehaviourCardDto {
  return (
    isRecord(value) &&
    isBehaviourTriggerDto(value.trigger) &&
    isBehaviourActionDto(value.action)
  );
}

export function isScriptDto(value: unknown): value is BehaviourScriptDto {
  return (
    isRecord(value) &&
    isString(value.source) &&
    (value.language === undefined ||
      value.language === 'js' ||
      value.language === 'ts')
  );
}

export function isBehaviourDto(value: unknown): value is BehaviourDto {
  return (
    isRecord(value) &&
    isFiniteNumber(value.id) &&
    isString(value.name) &&
    (value.owner === null || isFiniteNumber(value.owner)) &&
    Array.isArray(value.cards) &&
    value.cards.every(isBehaviourCardDto) &&
    (value.script === undefined ||
      value.script === null ||
      isScriptDto(value.script))
  );
}

export function isAnimationConditionDto(value: unknown): value is AnimationConditionDto {
  if (!isRecord(value) || !isString(value.type)) return false;
  switch (value.type) {
    case 'grounded':
    case 'airborne':
    case 'moving':
    case 'idle':
    case 'jumping':
    case 'falling':
    case 'always':
      return true;
    case 'keyDown':
      return isString(value.action);
    case 'onEvent':
      return isString(value.tag);
    default:
      return false;
  }
}

export function isAnimationDto(value: unknown): value is AnimationDto {
  if (!isRecord(value)) return false;
  return (
    isFiniteNumber(value.id) &&
    isString(value.name) &&
    isFiniteNumber(value.asset) &&
    Array.isArray(value.frames) &&
    value.frames.every(isFiniteNumber) &&
    isFiniteNumber(value.fps) &&
    ['loop', 'once', 'pingPong'].includes(String(value.loopMode)) &&
    (value.blend === undefined || value.blend === 'snap' || value.blend === 'crossfade') &&
    (value.events === undefined ||
      (Array.isArray(value.events) &&
        value.events.every(
          (event) =>
            isRecord(event) && isFiniteNumber(event.frame) && isString(event.kind),
        )))
  );
}

export function isStateMachineDto(value: unknown): value is StateMachineDto {
  if (!isRecord(value)) return false;
  return (
    isFiniteNumber(value.id) &&
    isString(value.name) &&
    (value.owner === null || isFiniteNumber(value.owner)) &&
    isString(value.initial) &&
    Array.isArray(value.states) &&
    value.states.every(
      (state) =>
        isRecord(state) &&
        isString(state.name) &&
        isFiniteNumber(state.animation) &&
        Array.isArray(state.transitions) &&
        state.transitions.every(
          (transition) =>
            isRecord(transition) &&
            isString(transition.to) &&
            isAnimationConditionDto(transition.condition),
        ),
    )
  );
}

export function isUiWidgetDto(value: unknown): value is UiWidgetDto {
  if (!isRecord(value)) return false;
  if (
    !isFiniteNumber(value.id) ||
    !isString(value.name) ||
    !['text', 'button', 'bar', 'image', 'joystick'].includes(String(value.kind)) ||
    !isFiniteNumber(value.x) ||
    !isFiniteNumber(value.y) ||
    !isFiniteNumber(value.width) ||
    !isFiniteNumber(value.height) ||
    ![
      'topLeft',
      'topCenter',
      'topRight',
      'middleLeft',
      'center',
      'middleRight',
      'bottomLeft',
      'bottomCenter',
      'bottomRight',
    ].includes(String(value.anchor)) ||
    !isString(value.text) ||
    !['primary', 'secondary', 'ghost', 'danger'].includes(String(value.style)) ||
    !isFiniteNumber(value.fontSize) ||
    !isBool(value.visible)
  ) {
    return false;
  }
  if (value.textEn !== undefined && !isString(value.textEn)) return false;
  if (value.image !== undefined && !isFiniteNumber(value.image)) return false;
  if (value.maxValue !== undefined && !isFiniteNumber(value.maxValue)) return false;
  if (value.binding !== undefined) {
    if (!isRecord(value.binding) || !isString(value.binding.type)) return false;
    const ok =
      (value.binding.type === 'variable' && isFiniteNumber(value.binding.variable)) ||
      value.binding.type === 'hearts' ||
      value.binding.type === 'timer';
    if (!ok) return false;
  }
  if (!isRecord(value.action) || !isString(value.action.type)) return false;
  switch (value.action.type) {
    case 'none':
    case 'startGame':
    case 'pause':
    case 'resume':
    case 'restart':
    case 'win':
    case 'closeScreen':
    case 'toggleLanguage':
    case 'volumeUp':
    case 'volumeDown':
    case 'undo':
    case 'nextLevel':
      return true;
    case 'startScene':
      return isFiniteNumber(value.action.scene);
    case 'changeScene':
      return isFiniteNumber(value.action.scene);
    case 'openScreen':
      return isFiniteNumber(value.action.screen);
    default:
      return false;
  }
}

export function isUiScreenDto(value: unknown): value is UiScreenDto {
  return (
    isRecord(value) &&
    isFiniteNumber(value.id) &&
    isString(value.name) &&
    ['hud', 'mainMenu', 'pause', 'win', 'lose', 'settings'].includes(String(value.kind)) &&
    Array.isArray(value.widgets) &&
    value.widgets.every(isUiWidgetDto)
  );
}

export function isLocaleEntryDto(value: unknown): value is LocaleEntryDto {
  return isRecord(value) && isString(value.key) && isString(value.fa) && isString(value.en);
}

export function isNpcDto(value: unknown): value is NpcDto {
  return (
    isRecord(value) &&
    value.type === 'npc' &&
    isFiniteNumber(value.dialogue) &&
    isString(value.promptFa) &&
    isString(value.promptEn) &&
    isFiniteNumber(value.range)
  );
}

export function isPersistenceSettingsDto(value: unknown): value is PersistenceSettingsDto {
  return (
    isRecord(value) &&
    isBool(value.persistSceneState) &&
    isBool(value.persistQuestsInventory) &&
    isBool(value.autosaveCheckpoints) &&
    isFiniteNumber(value.saveSlots)
  );
}

export function isMobileSettingsDto(value: unknown): value is MobileSettingsDto {
  return (
    isRecord(value) &&
    ['auto', 'landscape', 'portrait'].includes(String(value.orientation)) &&
    isFiniteNumber(value.safeAreaInset) &&
    isBool(value.defaultLowTier)
  );
}

export function isTouchControlDto(value: unknown): value is TouchControlDto {
  return (
    isRecord(value) &&
    isString(value.key) &&
    ['joystick', 'button'].includes(String(value.kind)) &&
    ['move', 'jump', 'dash', 'fire', 'pause', 'interact'].includes(String(value.action)) &&
    isFiniteNumber(value.x) &&
    isFiniteNumber(value.y) &&
    isFiniteNumber(value.width) &&
    isFiniteNumber(value.height) &&
    isString(value.labelFa) &&
    isString(value.labelEn)
  );
}

export function isLevelMapDto(value: unknown): value is LevelMapDto {
  if (
    !isRecord(value) ||
    !isString(value.titleFa) ||
    !isString(value.titleEn) ||
    !Array.isArray(value.nodes)
  ) {
    return false;
  }
  return value.nodes.every(
    (node) =>
      isRecord(node) &&
      isFiniteNumber(node.scene) &&
      isString(node.titleFa) &&
      isString(node.titleEn) &&
      (node.unlockVariable === undefined ||
        node.unlockVariable === null ||
        isFiniteNumber(node.unlockVariable)) &&
      (node.starsVariable === undefined ||
        node.starsVariable === null ||
        isFiniteNumber(node.starsVariable)),
  );
}

export function isItemDefDto(value: unknown): value is ItemDefDto {
  if (
    !isRecord(value) ||
    !isFiniteNumber(value.id) ||
    !isString(value.nameFa) ||
    !isString(value.nameEn)
  ) {
    return false;
  }
  if (value.descriptionFa !== undefined && !isString(value.descriptionFa)) return false;
  if (value.descriptionEn !== undefined && !isString(value.descriptionEn)) return false;
  if (value.kind !== undefined && !['consumable', 'equip', 'key'].includes(String(value.kind))) {
    return false;
  }
  if (value.stackMax !== undefined && !isFiniteNumber(value.stackMax)) return false;
  if (
    value.useVariable !== undefined &&
    value.useVariable !== null &&
    !isFiniteNumber(value.useVariable)
  ) {
    return false;
  }
  if (value.useAmount !== undefined && !isFiniteNumber(value.useAmount)) return false;
  return true;
}

export function isDialogueConditionDto(value: unknown): value is DialogueConditionDto {
  if (!isRecord(value) || !isString(value.type)) return false;
  if (value.type === 'variableAtLeast') {
    return isFiniteNumber(value.variable) && isFiniteNumber(value.atLeast);
  }
  if (value.type === 'hasItem') {
    return isFiniteNumber(value.item) && isFiniteNumber(value.count);
  }
  return false;
}

export function isDialogueEffectDto(value: unknown): value is DialogueEffectDto {
  if (!isRecord(value) || !isString(value.type)) return false;
  switch (value.type) {
    case 'addVariable':
      return isFiniteNumber(value.variable) && isFiniteNumber(value.amount);
    case 'setVariable':
      return isFiniteNumber(value.variable) && isFiniteNumber(value.value);
    case 'giveItem':
      return isFiniteNumber(value.item) && isFiniteNumber(value.count);
    case 'startQuest':
    case 'completeQuest':
      return isFiniteNumber(value.quest);
    default:
      return false;
  }
}

export function isDialogueDto(value: unknown): value is DialogueDto {
  if (!isRecord(value) || !isFiniteNumber(value.id) || !isString(value.name)) return false;
  if (value.start !== undefined && value.start !== null && !isFiniteNumber(value.start)) {
    return false;
  }
  if (!Array.isArray(value.nodes)) return false;
  return value.nodes.every((node) => {
    if (
      !isRecord(node) ||
      !isFiniteNumber(node.id) ||
      !isString(node.textFa) ||
      !isString(node.textEn)
    ) {
      return false;
    }
    if (node.speaker !== undefined && !isString(node.speaker)) return false;
    if (node.next !== undefined && node.next !== null && !isFiniteNumber(node.next)) return false;
    if (node.choices !== undefined) {
      if (!Array.isArray(node.choices)) return false;
      const choicesOk = node.choices.every(
        (choice) =>
          isRecord(choice) &&
          isFiniteNumber(choice.id) &&
          isString(choice.textFa) &&
          isString(choice.textEn) &&
          (choice.next === undefined ||
            choice.next === null ||
            isFiniteNumber(choice.next)) &&
          (choice.condition === undefined ||
            choice.condition === null ||
            isDialogueConditionDto(choice.condition)) &&
          (choice.effects === undefined ||
            (Array.isArray(choice.effects) && choice.effects.every(isDialogueEffectDto))),
      );
      if (!choicesOk) return false;
    }
    return true;
  });
}

export function isQuestDto(value: unknown): value is QuestDto {
  if (
    !isRecord(value) ||
    !isFiniteNumber(value.id) ||
    !isString(value.nameFa) ||
    !isString(value.nameEn) ||
    !isFiniteNumber(value.rewardVariable) ||
    !Array.isArray(value.steps)
  ) {
    return false;
  }
  const stepsOk = value.steps.every(
    (step) =>
      isRecord(step) &&
      isString(step.textFa) &&
      isString(step.textEn) &&
      isFiniteNumber(step.variable) &&
      isFiniteNumber(step.target),
  );
  if (!stepsOk) return false;
  if (value.rewardAmount !== undefined && !isFiniteNumber(value.rewardAmount)) return false;
  if (
    value.rewardItem !== undefined &&
    value.rewardItem !== null &&
    !isFiniteNumber(value.rewardItem)
  ) {
    return false;
  }
  if (value.rewardItemCount !== undefined && !isFiniteNumber(value.rewardItemCount)) return false;
  return true;
}

export function isProjectDto(value: unknown): value is ProjectDto {
  return (
    isRecord(value) &&
    isFiniteNumber(value.schemaVersion) &&
    isString(value.pixiaVersion) &&
    (value.gameApiVersion === undefined || isFiniteNumber(value.gameApiVersion)) &&
    isString(value.name) &&
    isFiniteNumber(value.nextId) &&
    Array.isArray(value.scenes) &&
    value.scenes.every(isSceneDto) &&
    Array.isArray(value.assets) &&
    value.assets.every(isAssetDto) &&
    Array.isArray(value.variables) &&
    value.variables.every(isVariableDto) &&
    Array.isArray(value.behaviours) &&
    value.behaviours.every(isBehaviourDto) &&
    (value.animations === undefined ||
      (Array.isArray(value.animations) && value.animations.every(isAnimationDto))) &&
    (value.stateMachines === undefined ||
      (Array.isArray(value.stateMachines) &&
        value.stateMachines.every(isStateMachineDto))) &&
    (value.tileProperties === undefined ||
      (Array.isArray(value.tileProperties) &&
        value.tileProperties.every(isTilePropertiesEntryDto))) &&
    (value.audio === undefined || isAudioSettingsDto(value.audio)) &&
    (value.uiScreens === undefined ||
      (Array.isArray(value.uiScreens) && value.uiScreens.every(isUiScreenDto))) &&
    (value.difficulty === undefined || isFiniteNumber(value.difficulty)) &&
    (value.dialogues === undefined ||
      (Array.isArray(value.dialogues) && value.dialogues.every(isDialogueDto))) &&
    (value.quests === undefined ||
      (Array.isArray(value.quests) && value.quests.every(isQuestDto))) &&
    (value.items === undefined ||
      (Array.isArray(value.items) && value.items.every(isItemDefDto))) &&
    (value.persistence === undefined || isPersistenceSettingsDto(value.persistence)) &&
    (value.levelMap === undefined || value.levelMap === null || isLevelMapDto(value.levelMap)) &&
    (value.mobile === undefined || isMobileSettingsDto(value.mobile)) &&
    (value.touchControls === undefined ||
      (Array.isArray(value.touchControls) && value.touchControls.every(isTouchControlDto))) &&
    (value.strings === undefined ||
      (Array.isArray(value.strings) && value.strings.every(isLocaleEntryDto))) &&
    (value.agentMemory === undefined ||
      (Array.isArray(value.agentMemory) && value.agentMemory.every(isString))) &&
    (value.runnerChunks === undefined ||
      (Array.isArray(value.runnerChunks) &&
        value.runnerChunks.every(
          (chunk) =>
            isRecord(chunk) &&
            isFiniteNumber(chunk.id) &&
            isString(chunk.name) &&
            isFiniteNumber(chunk.widthTiles) &&
            isFiniteNumber(chunk.difficulty) &&
            isFiniteNumber(chunk.gapStart) &&
            isFiniteNumber(chunk.gapTiles) &&
            isFiniteNumber(chunk.obstacleTile) &&
            isFiniteNumber(chunk.obstacleHeight) &&
            isFiniteNumber(chunk.slideTile) &&
            isFiniteNumber(chunk.slideClearance) &&
            isFiniteNumber(chunk.coins),
        )))
  );
}

export function isTilePropertiesDto(value: unknown): value is TilePropertiesDto {
  if (
    !isRecord(value) ||
    !isBool(value.solid) ||
    !isBool(value.oneWay) ||
    !['none', 'upRight', 'upLeft'].includes(String(value.slope)) ||
    !isBool(value.hazard) ||
    !isBool(value.trigger) ||
    !isBool(value.ladder) ||
    !isBool(value.ice) ||
    !isFiniteNumber(value.conveyor)
  ) {
    return false;
  }
  if (value.spring !== undefined && !isBool(value.spring)) return false;
  if (value.springPower !== undefined && !isFiniteNumber(value.springPower)) return false;
  if (value.water !== undefined && !isBool(value.water)) return false;
  return true;
}

export function isTilePropertiesEntryDto(value: unknown): value is TilePropertiesEntryDto {
  return (
    isRecord(value) &&
    isFiniteNumber(value.tile) &&
    isTilePropertiesDto(value.properties)
  );
}

export function isFieldValueDto(value: unknown): value is FieldValueDto {
  if (!isRecord(value) || !isString(value.type)) return false;
  switch (value.type) {
    case 'number':
    case 'int':
      return isFiniteNumber(value.value);
    case 'bool':
      return isBool(value.value);
    case 'text':
      return isString(value.value);
    case 'id':
      return value.value === null || isFiniteNumber(value.value);
    default:
      return false;
  }
}

export function isCommandDto(value: unknown): value is CommandDto {
  if (!isRecord(value) || !isString(value.type)) return false;
  switch (value.type) {
    case 'createEntity':
      return isFiniteNumber(value.scene) && isEntityDto(value.entity);
    case 'deleteEntity':
      return (
        isFiniteNumber(value.scene) &&
        isFiniteNumber(value.entity) &&
        (value.restoreNextId === undefined || isFiniteNumber(value.restoreNextId))
      );
    case 'moveEntity':
      return (
        isFiniteNumber(value.entity) &&
        isFiniteNumber(value.x) &&
        isFiniteNumber(value.y)
      );
    case 'renameEntity':
      return isFiniteNumber(value.entity) && isString(value.name);
    case 'renameScene':
      return isFiniteNumber(value.scene) && isString(value.name);
    case 'addComponent':
      return isFiniteNumber(value.entity) && isComponentDto(value.component);
    case 'removeComponent':
      return (
        isFiniteNumber(value.entity) && COMPONENT_KINDS.includes(String(value.kind))
      );
    case 'setComponentField':
      return (
        isFiniteNumber(value.entity) &&
        COMPONENT_KINDS.includes(String(value.kind)) &&
        isString(value.field) &&
        isFieldValueDto(value.value)
      );
    case 'paintTiles':
      return (
        isFiniteNumber(value.scene) &&
        isFiniteNumber(value.layer) &&
        Array.isArray(value.cells) &&
        value.cells.every(isTileCellDto)
      );
    case 'fillTiles':
      return (
        isFiniteNumber(value.scene) &&
        isFiniteNumber(value.layer) &&
        isFiniteNumber(value.startX) &&
        isFiniteNumber(value.startY) &&
        isFiniteNumber(value.tile)
      );
    case 'attachBehaviour':
      return isBehaviourDto(value.behaviour);
    case 'detachBehaviour':
      return isBehaviourDto(value.behaviour);
    case 'editBehaviourGraph':
      return (
        isFiniteNumber(value.behaviour) &&
        Array.isArray(value.cards) &&
        value.cards.every(isBehaviourCardDto)
      );
    case 'setBehaviourScript':
      return (
        isFiniteNumber(value.behaviour) &&
        (value.script === null || isScriptDto(value.script))
      );
    case 'addAnimation':
      return isAnimationDto(value.animation);
    case 'removeAnimation':
      return (
        isAnimationDto(value.animation) &&
        (value.restoreNextId === undefined || isFiniteNumber(value.restoreNextId))
      );
    case 'setAnimation':
      return isAnimationDto(value.animation);
    case 'addStateMachine':
      return isStateMachineDto(value.machine);
    case 'removeStateMachine':
      return (
        isStateMachineDto(value.machine) &&
        (value.restoreNextId === undefined || isFiniteNumber(value.restoreNextId))
      );
    case 'setStateMachine':
      return isStateMachineDto(value.machine);
    case 'setLayerSettings':
      return (
        isFiniteNumber(value.scene) &&
        isFiniteNumber(value.layer) &&
        isFiniteNumber(value.opacity) &&
        isBool(value.locked) &&
        isFiniteNumber(value.parallaxX) &&
        isFiniteNumber(value.parallaxY) &&
        ['none', 'full256', 'blob47'].includes(String(value.autotile))
      );
    case 'setTileProperties':
      return (
        isFiniteNumber(value.tile) &&
        (value.properties === null || isTilePropertiesDto(value.properties))
      );
    case 'setSceneCamera':
      return isFiniteNumber(value.scene) && isCameraSettingsDto(value.camera);
    case 'setAudioSettings':
      return isAudioSettingsDto(value.settings);
    case 'setDifficulty':
      return isFiniteNumber(value.difficulty);
    case 'setEnemyAi':
      return (
        isFiniteNumber(value.entity) &&
        isRecord(value.ai) &&
        isComponentDto({ ...value.ai, type: 'enemyAi' })
      );
    case 'setAiWaypoints':
      return (
        isFiniteNumber(value.entity) &&
        Array.isArray(value.waypoints) &&
        value.waypoints.every(
          (waypoint) =>
            isRecord(waypoint) && isFiniteNumber(waypoint.x) && isFiniteNumber(waypoint.y),
        )
      );
    case 'setBossPattern':
      return (
        isFiniteNumber(value.entity) &&
        Array.isArray(value.phases) &&
        value.phases.every(
          (phase) =>
            isRecord(phase) &&
            isString(phase.name) &&
            isFiniteNumber(phase.hpRatio) &&
            isFiniteNumber(phase.intervalTicks) &&
            Array.isArray(phase.cards) &&
            phase.cards.every(isBehaviourCardDto),
        )
      );
    case 'setParticleEmitter':
      return (
        isFiniteNumber(value.entity) &&
        isRecord(value.emitter) &&
        isComponentDto({ ...value.emitter, type: 'particleEmitter' })
      );
    case 'setSceneWeather':
      return (
        isFiniteNumber(value.scene) &&
        (value.weather === null ||
          (isRecord(value.weather) &&
            ['none', 'rain', 'snow', 'fireflies'].includes(String(value.weather.kind)) &&
            isFiniteNumber(value.weather.intensity) &&
            isFiniteNumber(value.weather.wind)))
      );
    case 'setNpc':
      return isFiniteNumber(value.entity) && isNpcDto(value.npc);
    case 'setPersistence':
      return isPersistenceSettingsDto(value.settings);
    case 'setLevelMap':
      return value.levelMap === null || isLevelMapDto(value.levelMap);
    case 'setAgentMemory':
      return Array.isArray(value.notes) && value.notes.every(isString);
    case 'setMobileSettings':
      return isMobileSettingsDto(value.settings);
    case 'setTouchControls':
      return Array.isArray(value.controls) && value.controls.every(isTouchControlDto);
    case 'setStrings':
      return Array.isArray(value.entries) && value.entries.every(isLocaleEntryDto);
    case 'extractStrings':
      return true;
    case 'addDialogue':
      return isDialogueDto(value.dialogue);
    case 'removeDialogue':
      return (
        isDialogueDto(value.dialogue) &&
        (value.restoreNextId === undefined || isFiniteNumber(value.restoreNextId))
      );
    case 'setDialogue':
      return isDialogueDto(value.dialogue);
    case 'addQuest':
      return isQuestDto(value.quest);
    case 'removeQuest':
      return (
        isQuestDto(value.quest) &&
        (value.restoreNextId === undefined || isFiniteNumber(value.restoreNextId))
      );
    case 'setQuest':
      return isQuestDto(value.quest);
    case 'addItem':
      return isItemDefDto(value.item);
    case 'removeItem':
      return (
        isItemDefDto(value.item) &&
        (value.restoreNextId === undefined || isFiniteNumber(value.restoreNextId))
      );
    case 'setItem':
      return isItemDefDto(value.item);
    case 'setSceneMusic':
      return (
        isFiniteNumber(value.scene) &&
        (value.music === null || isFiniteNumber(value.music))
      );
    case 'addUiScreen':
      return isUiScreenDto(value.screen);
    case 'removeUiScreen':
      return (
        isUiScreenDto(value.screen) &&
        (value.restoreNextId === undefined || isFiniteNumber(value.restoreNextId))
      );
    case 'setUiScreen':
      return isUiScreenDto(value.screen);
    case 'setVariable':
      return isVariableDto(value.variable);
    case 'removeVariable':
      return (
        isVariableDto(value.variable) &&
        (value.restoreNextId === undefined || isFiniteNumber(value.restoreNextId))
      );
    default:
      return false;
  }
}

export function isTransactionDto(value: unknown): value is TransactionDto {
  return (
    isRecord(value) &&
    isString(value.labelFa) &&
    isString(value.labelEn) &&
    ['user', 'ai', 'system'].includes(String(value.actor)) &&
    isFiniteNumber(value.timestampMs) &&
    Array.isArray(value.commands) &&
    value.commands.every(isCommandDto) &&
    Array.isArray(value.inverses) &&
    value.inverses.every(isCommandDto) &&
    Array.isArray(value.events) &&
    value.events.every((event) => isRecord(event) && isString(event.kind)) &&
    (value.warnings === undefined ||
      (Array.isArray(value.warnings) && value.warnings.every(isString)))
  );
}

export function isApplyResponseDto(value: unknown): value is ApplyResponseDto {
  return (
    isRecord(value) &&
    isProjectDto(value.project) &&
    isTransactionDto(value.transaction) &&
    isFiniteNumber(value.undoDepth) &&
    isFiniteNumber(value.redoDepth)
  );
}

export function isBridgeInfoDto(value: unknown): value is BridgeInfoDto {
  return (
    isRecord(value) &&
    isFiniteNumber(value.bridgeVersion) &&
    isFiniteNumber(value.irSchemaVersion) &&
    isFiniteNumber(value.historySchemaVersion) &&
    isFiniteNumber(value.defaultHistoryLimit)
  );
}

export function isSessionSnapshotDto(value: unknown): value is SessionSnapshotDto {
  return (
    isRecord(value) &&
    isFiniteNumber(value.schemaVersion) &&
    isProjectDto(value.project) &&
    isFiniteNumber(value.undoDepth) &&
    isFiniteNumber(value.redoDepth) &&
    isBool(value.canUndo) &&
    isBool(value.canRedo) &&
    Array.isArray(value.events) &&
    (value.conditions === undefined ||
      (Array.isArray(value.conditions) &&
        value.conditions.every(
          (entry) =>
            isRecord(entry) &&
            isString(entry.id) &&
            isString(entry.labelFa) &&
            isString(entry.labelEn),
        )))
  );
}

export function isCoreResponseDto(value: unknown): value is CoreResponseDto {
  if (!isRecord(value) || !isBool(value.ok)) return false;
  if (value.snapshot !== undefined && !isSessionSnapshotDto(value.snapshot)) {
    return false;
  }
  if (value.bridgeInfo !== undefined && !isBridgeInfoDto(value.bridgeInfo)) {
    return false;
  }
  if (value.historyJson !== undefined && !isString(value.historyJson)) {
    return false;
  }
  if (value.error !== undefined) {
    if (
      !isRecord(value.error) ||
      !isString(value.error.code) ||
      !isString(value.error.message)
    ) {
      return false;
    }
  }
  return true;
}
