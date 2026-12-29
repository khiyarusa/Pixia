<script lang="ts">
  import type { Component } from 'svelte';
  import Icon from './Icon.svelte';
  import {
    COPY,
    type BehaviourActionId,
    type BehaviourTriggerId,
    type ParticlePresetId,
    type Lang,
  } from './i18n';
  import type {
    BehaviourActionDto,
    BehaviourCardDto,
    BehaviourDto,
    BehaviourScriptDto,
    BehaviourTriggerDto,
    CommandDto,
    ProjectDto,
    ScriptLanguageDto,
    VariableDto,
  } from './bridge';
  import { SCRIPT_STARTER } from './scriptApi';

  interface Props {
    lang: Lang;
    project: ProjectDto;
    selectedEntityId: number | null;
    selectedEntityName: string | null;
    onApply: (
      commands: CommandDto[],
      labelFa: string,
      labelEn: string,
    ) => Promise<void>;
  }

  let { lang, project, selectedEntityId, selectedEntityName, onApply }: Props =
    $props();

  const copy = $derived(COPY[lang].editor.behaviourUi);
  const fxCopy = $derived(COPY[lang].editor.effectsUi);

  const TRIGGER_IDS: readonly BehaviourTriggerId[] = [
    'onStart',
    'onUpdate',
    'onKeyPressed',
    'onCollide',
    'onTriggerEnter',
    'onTriggerExit',
    'onCollect',
    'onBlockOnTarget',
    'onHealthZero',
    'onVariableChanged',
    'onTimer',
    'onEvent',
  ];
  const KEY_ACTIONS = ['left', 'right', 'up', 'down', 'jump', 'run'] as const;
  const COMPATIBLE: Record<BehaviourTriggerId, readonly BehaviourActionId[]> = {
    onStart: [
      'addToVariable',
      'changeScene',
      'playSound',
      'stopSound',
      'playMusic',
      'destroySelf',
      'cameraShake',
      'cameraPan',
      'cameraZoom',
      'cameraFollow',
      'changeVariable',
      'wait',
      'tweenTo',
      'spawn',
      'broadcastEvent',
      'shootAtPlayer',
      'changeSceneIf',
    ],
    onUpdate: [
      'moveWithKeys',
      'patrol',
      'chasePlayer',
      'wander',
      'shootAtPlayer',
      'addToVariable',
      'takeDamage',
      'destroySelf',
      'cameraShake',
      'cameraZoom',
      'cameraFollow',
      'changeVariable',
      'wait',
      'tweenTo',
      'spawn',
      'broadcastEvent',
    ],
    onKeyPressed: [
      'jump',
      'moveWithKeys',
      'playSound',
      'stopSound',
      'destroySelf',
      'cameraShake',
      'changeVariable',
      'broadcastEvent',
    ],
    onCollide: [
      'takeDamage',
      'playSound',
      'stopSound',
      'addToVariable',
      'changeScene',
      'destroySelf',
      'cameraShake',
      'changeVariable',
      'broadcastEvent',
    ],
    onTriggerEnter: [
      'addToVariable',
      'reachGoal',
      'changeScene',
      'playSound',
      'stopSound',
      'playMusic',
      'takeDamage',
      'destroySelf',
      'cameraShake',
      'cameraPan',
      'cameraZoom',
      'cameraFollow',
      'changeVariable',
      'wait',
      'tweenTo',
      'spawn',
      'broadcastEvent',
      'changeSceneIf',
    ],
    onTriggerExit: ['playSound', 'stopSound', 'changeScene', 'addToVariable', 'destroySelf', 'cameraShake'],
    onCollect: [
      'addToVariable',
      'changeVariable',
      'playSound',
      'stopSound',
      'playMusic',
      'reachGoal',
      'destroySelf',
      'cameraShake',
      'broadcastEvent',
      'wait',
    ],
    onBlockOnTarget: [
      'playSound',
      'changeVariable',
      'addToVariable',
      'broadcastEvent',
      'cameraShake',
      'reachGoal',
    ],
    onHealthZero: [
      'changeScene',
      'playSound',
      'playMusic',
      'reachGoal',
      'destroySelf',
      'cameraShake',
      'changeVariable',
      'broadcastEvent',
    ],
    onVariableChanged: [
      'changeVariable',
      'addToVariable',
      'playSound',
      'changeScene',
      'broadcastEvent',
      'cameraShake',
      'destroySelf',
    ],
    onTimer: [
      'changeVariable',
      'addToVariable',
      'playSound',
      'changeScene',
      'spawn',
      'tweenTo',
      'broadcastEvent',
      'cameraShake',
      'destroySelf',
    ],
    onEvent: [
      'changeVariable',
      'addToVariable',
      'playSound',
      'changeScene',
      'spawn',
      'tweenTo',
      'broadcastEvent',
      'cameraShake',
      'destroySelf',
    ],
  };

  const BURST_PRESETS: readonly ParticlePresetId[] = [
    'explosion',
    'sparkle',
    'dust',
    'rain',
    'snow',
    'fireflies',
  ];

  const JUICE_ACTIONS: readonly BehaviourActionId[] = [
    'burst',
    'hitStop',
    'flash',
    'squash',
    'tweenScale',
    'tweenOpacity',
  ];

  const behaviour = $derived<BehaviourDto | null>(
    project.behaviours.find((item) => item.owner === selectedEntityId) ?? null,
  );
  const numericVariables = $derived(
    project.variables.filter((variable) => variable.value.type === 'number'),
  );
  const allEntities = $derived(project.scenes.flatMap((scene) => scene.entities));

  let builderTrigger = $state<BehaviourTriggerId>('onCollect');
  let builderAction = $state<BehaviourActionId>('addToVariable');
  let builderKey = $state<string>('jump');
  let builderTag = $state('goal');
  let builderVariable = $state<number | null>(null);
  let builderAmount = $state('1');
  let builderSpeed = $state('180');
  let builderPower = $state('420');
  let builderScene = $state<number | null>(null);
  let builderClip = $state('coin');
  let builderVolume = $state('0.7');
  let builderCrossfade = $state('0.6');
  let builderStrength = $state('0.6');
  let builderDuration = $state('0.4');
  let builderZoomValue = $state('1.2');
  let builderPanX = $state('640');
  let builderPanY = $state('270');
  let builderFollow = $state('player');
  let builderTimerSeconds = $state('1');
  let builderEvent = $state('opened');
  let builderVarOp = $state<'set' | 'add' | 'sub' | 'mul' | 'div' | 'random'>('add');
  let builderValue = $state('1');
  let builderValueMax = $state('5');
  let builderWait = $state('0.5');
  let builderTweenX = $state('320');
  let builderTweenY = $state('240');
  let builderTweenDuration = $state('0.6');
  let builderSpawnEntity = $state<number | null>(null);
  let builderSpawnX = $state('640');
  let builderSpawnY = $state('400');
  let builderSpawnSpread = $state('0');
  let builderSource = $state<'onUpdate' | 'onTimer' | 'onEvent'>('onUpdate');
  let builderBurstPreset = $state<ParticlePresetId>('explosion');
  let builderBurstCount = $state('24');
  let builderHitStopTicks = $state('6');
  let builderFlashColor = $state('#ffffff');
  let builderFlashTicks = $state('8');
  let builderSquashAmount = $state('0.3');
  let builderSquashTicks = $state('12');
  let builderScaleX = $state('1.4');
  let builderScaleY = $state('1.4');
  let builderTweenScaleDuration = $state('0.3');
  let builderOpacity = $state('0.5');
  let builderTweenOpacityDuration = $state('0.4');
  let errorText = $state('');
  let dragIndex = $state<number | null>(null);

  function availableActions(trigger: BehaviourTriggerId): readonly BehaviourActionId[] {
    return [...COMPATIBLE[trigger], ...(trigger === 'onKeyPressed' ? [] : JUICE_ACTIONS)].filter((action) => {
      if ((action === 'addToVariable' || action === 'changeVariable') && numericVariables.length === 0) return false;
      if (action === 'changeScene' && project.scenes.length === 0) return false;
      return true;
    });
  }

  function chooseTrigger(trigger: BehaviourTriggerId): void {
    builderTrigger = trigger;
    const available = availableActions(trigger);
    if (!available.includes(builderAction) && available[0]) {
      builderAction = available[0];
    }
    errorText = '';
  }

  function resolveVariable(): number {
    if (builderVariable !== null && numericVariables.some((v) => v.id === builderVariable)) {
      return builderVariable;
    }
    return numericVariables[0]?.id ?? 0;
  }

  function resolveScene(): number {
    if (builderScene !== null && project.scenes.some((scene) => scene.id === builderScene)) {
      return builderScene;
    }
    return project.scenes[0]?.id ?? 0;
  }

  function triggerFromBuilder(): BehaviourTriggerDto {
    switch (builderTrigger) {
      case 'onKeyPressed':
        return { type: 'onKeyPressed', action: builderKey };
      case 'onCollide':
      case 'onTriggerEnter':
      case 'onTriggerExit':
        return { type: builderTrigger, tag: builderTag.trim() };
      case 'onVariableChanged':
        return { type: 'onVariableChanged', variable: resolveVariable() };
      case 'onTimer':
        return { type: 'onTimer', seconds: Number(builderTimerSeconds) };
      case 'onEvent':
        return { type: 'onEvent', name: builderEvent.trim() };
      default:
        return { type: builderTrigger } as BehaviourTriggerDto;
    }
  }

  function actionFromBuilder(): BehaviourActionDto {
    switch (builderAction) {
      case 'moveWithKeys':
        return { type: 'moveWithKeys', speed: Number(builderSpeed) };
      case 'jump':
        return { type: 'jump', power: Number(builderPower) };
      case 'addToVariable':
        return {
          type: 'addToVariable',
          variable: resolveVariable(),
          amount: Number(builderAmount),
        };
      case 'takeDamage':
        return { type: 'takeDamage', amount: Number(builderAmount) };
      case 'changeScene':
        return { type: 'changeScene', scene: resolveScene() };
      case 'playSound':
        return { type: 'playSound', clip: builderClip.trim(), volume: Number(builderVolume) };
      case 'stopSound':
        return { type: 'stopSound', clip: builderClip.trim() };
      case 'playMusic':
        return { type: 'playMusic', clip: builderClip.trim(), crossfade: Number(builderCrossfade) };
      case 'reachGoal':
        return { type: 'reachGoal' };
      case 'destroySelf':
        return { type: 'destroySelf' };
      case 'patrol':
        return { type: 'patrol', speed: Number(builderSpeed) };
      case 'chasePlayer':
        return { type: 'chasePlayer', speed: Number(builderSpeed) };
      case 'wander':
        return { type: 'wander', speed: Number(builderSpeed) };
      case 'shootAtPlayer':
        return {
          type: 'shootAtPlayer',
          entity: resolveSpawnEntity(),
          speed: Number(builderSpeed),
        };
      case 'changeSceneIf':
        return {
          type: 'changeSceneIf',
          scene: resolveScene(),
          variable: resolveVariable(),
          atLeast: Number(builderAmount),
          consume: false,
        };
      case 'cameraShake':
        return {
          type: 'cameraShake',
          strength: Number(builderStrength),
          duration: Number(builderDuration),
        };
      case 'cameraPan':
        return {
          type: 'cameraPan',
          x: Number(builderPanX),
          y: Number(builderPanY),
          duration: Number(builderDuration),
        };
      case 'cameraZoom':
        return {
          type: 'cameraZoom',
          zoom: Number(builderZoomValue),
          duration: Number(builderDuration),
        };
      case 'cameraFollow':
        return { type: 'cameraFollow', target: builderFollow.trim() || 'player' };
      case 'changeVariable':
        return {
          type: 'changeVariable',
          variable: resolveVariable(),
          op: builderVarOp,
          value: Number(builderValue),
          ...(builderVarOp === 'random' ? { valueMax: Number(builderValueMax) } : {}),
        };
      case 'wait':
        return { type: 'wait', seconds: Number(builderWait) };
      case 'tweenTo':
        return {
          type: 'tweenTo',
          x: Number(builderTweenX),
          y: Number(builderTweenY),
          duration: Number(builderTweenDuration),
        };
      case 'spawn':
        return {
          type: 'spawn',
          entity: resolveSpawnEntity(),
          x: Number(builderSpawnX),
          y: Number(builderSpawnY),
          spread: Number(builderSpawnSpread),
        };
      case 'broadcastEvent':
        return { type: 'broadcastEvent', name: builderEvent.trim() };
      case 'burst':
        return {
          type: 'burst',
          preset: builderBurstPreset,
          count: Math.round(Number(builderBurstCount) || 1),
          speed: 220,
          lifetime: 0.8,
        };
      case 'hitStop':
        return { type: 'hitStop', ticks: Math.round(Number(builderHitStopTicks) || 1) };
      case 'flash':
        return {
          type: 'flash',
          color: builderFlashColor.trim() || '#ffffff',
          durationTicks: Math.round(Number(builderFlashTicks) || 1),
        };
      case 'squash':
        return {
          type: 'squash',
          amount: Number(builderSquashAmount) || 0.3,
          durationTicks: Math.round(Number(builderSquashTicks) || 2),
        };
      case 'tweenScale':
        return {
          type: 'tweenScale',
          scaleX: Number(builderScaleX) || 1,
          scaleY: Number(builderScaleY) || 1,
          duration: Number(builderTweenScaleDuration) || 0,
        };
      case 'tweenOpacity':
        return {
          type: 'tweenOpacity',
          opacity: Number(builderOpacity) || 0,
          duration: Number(builderTweenOpacityDuration) || 0,
        };
    }
  }

  function validateCard(card: BehaviourCardDto): boolean {
    const trigger = card.trigger;
    if (
      (trigger.type === 'onCollide' ||
        trigger.type === 'onTriggerEnter' ||
        trigger.type === 'onTriggerExit') &&
      trigger.tag.trim() === ''
    ) {
      return false;
    }
    if (
      trigger.type === 'onVariableChanged' &&
      !numericVariables.some((variable) => variable.id === trigger.variable)
    ) {
      return false;
    }
    if (
      trigger.type === 'onTimer' &&
      (!Number.isFinite(trigger.seconds) || trigger.seconds <= 0 || trigger.seconds > 3600)
    ) {
      return false;
    }
    if (trigger.type === 'onEvent' && trigger.name.trim() === '') {
      return false;
    }
    const action = card.action;
    switch (action.type) {
      case 'moveWithKeys':
        return Number.isFinite(action.speed) && action.speed >= 0;
      case 'jump':
        return Number.isFinite(action.power) && action.power >= 0;
      case 'addToVariable':
        return (
          project.variables.some((v) => v.id === action.variable) &&
          Number.isFinite(action.amount)
        );
      case 'takeDamage':
        return Number.isFinite(action.amount) && action.amount > 0;
      case 'changeScene':
        return project.scenes.some((scene) => scene.id === action.scene);
      case 'playSound':
        return (
          action.clip.trim() !== '' &&
          Number.isFinite(action.volume) &&
          action.volume >= 0 &&
          action.volume <= 1
        );
      case 'stopSound':
        return action.clip.length <= 80;
      case 'playMusic':
        return (
          action.clip.trim() !== '' &&
          Number.isFinite(action.crossfade) &&
          action.crossfade >= 0 &&
          action.crossfade <= 5
        );
      case 'patrol':
        return Number.isFinite(action.speed) && action.speed >= 0;
      case 'chasePlayer':
      case 'wander':
        return Number.isFinite(action.speed) && action.speed >= 0;
      case 'shootAtPlayer':
        return (
          allEntities.some((entity) => entity.id === action.entity) &&
          Number.isFinite(action.speed) &&
          action.speed > 0
        );
      case 'changeSceneIf':
        return (
          project.scenes.some((scene) => scene.id === action.scene) &&
          numericVariables.some((variable) => variable.id === action.variable) &&
          Number.isFinite(action.atLeast)
        );
      case 'cameraShake':
        return (
          Number.isFinite(action.strength) &&
          action.strength >= 0 &&
          action.strength <= 1 &&
          Number.isFinite(action.duration) &&
          action.duration >= 0
        );
      case 'cameraPan':
        return (
          Number.isFinite(action.x) &&
          Number.isFinite(action.y) &&
          Number.isFinite(action.duration) &&
          action.duration >= 0
        );
      case 'cameraZoom':
        return (
          Number.isFinite(action.zoom) &&
          action.zoom >= 0.25 &&
          action.zoom <= 4 &&
          Number.isFinite(action.duration) &&
          action.duration >= 0
        );
      case 'cameraFollow':
        return action.target.trim() !== '';
      case 'changeVariable':
        return (
          numericVariables.some((variable) => variable.id === action.variable) &&
          Number.isFinite(action.value) &&
          (action.op !== 'random' ||
            (Number.isFinite(action.valueMax ?? NaN) && (action.valueMax ?? 0) >= action.value)) &&
          (action.op !== 'div' || Math.abs(action.value) > 1e-9)
        );
      case 'wait':
        return Number.isFinite(action.seconds) && action.seconds >= 0 && action.seconds <= 3600;
      case 'tweenTo':
        return (
          Number.isFinite(action.x) &&
          Number.isFinite(action.y) &&
          Number.isFinite(action.duration) &&
          action.duration >= 0
        );
      case 'spawn':
        return (
          allEntities.some((entity) => entity.id === action.entity) &&
          Number.isFinite(action.x) &&
          Number.isFinite(action.y) &&
          Number.isFinite(action.spread) &&
          action.spread >= 0
        );
      case 'broadcastEvent':
        return action.name.trim() !== '';
      case 'burst':
        return (
          Number.isFinite(action.count) &&
          action.count >= 1 &&
          action.count <= 512 &&
          Number.isFinite(action.speed) &&
          action.speed >= 0 &&
          action.speed <= 2000 &&
          Number.isFinite(action.lifetime) &&
          action.lifetime >= 0.05 &&
          action.lifetime <= 10
        );
      case 'hitStop':
        return Number.isFinite(action.ticks) && action.ticks >= 1 && action.ticks <= 60;
      case 'flash':
        return /^#[0-9a-fA-F]{6}$/.test(action.color) && action.durationTicks >= 1 && action.durationTicks <= 120;
      case 'squash':
        return (
          Number.isFinite(action.amount) &&
          action.amount >= 0.05 &&
          action.amount <= 0.8 &&
          action.durationTicks >= 2 &&
          action.durationTicks <= 120
        );
      case 'tweenScale':
        return (
          Number.isFinite(action.scaleX) &&
          Number.isFinite(action.scaleY) &&
          action.scaleX >= 0.05 &&
          action.scaleX <= 10 &&
          action.scaleY >= 0.05 &&
          action.scaleY <= 10 &&
          Number.isFinite(action.duration) &&
          action.duration >= 0
        );
      case 'tweenOpacity':
        return (
          Number.isFinite(action.opacity) &&
          action.opacity >= 0 &&
          action.opacity <= 1 &&
          Number.isFinite(action.duration) &&
          action.duration >= 0
        );
      default:
        return true;
    }
  }

  async function createBehaviour(): Promise<void> {
    const owner = selectedEntityId;
    const ownerName = selectedEntityName?.trim() || copy.globalName;
    const name = owner
      ? `${ownerName} ${copy.rulesSuffix}`
      : copy.globalName;
    const next: BehaviourDto = {
      id: project.nextId,
      name,
      owner,
      cards: [],
    };
    await onApply(
      [{ type: 'attachBehaviour', behaviour: next }],
      `ساختن رفتار «${name}»`,
      `Create behaviour "${name}"`,
    );
  }

  async function saveCards(nextCards: BehaviourCardDto[]): Promise<void> {
    if (!behaviour) return;
    if (JSON.stringify(behaviour.cards) === JSON.stringify(nextCards)) return;
    await onApply(
      [
        {
          type: 'editBehaviourGraph',
          behaviour: behaviour.id,
          cards: nextCards,
        },
      ],
      COPY.fa.editor.behaviourUi.builderTitle,
      COPY.en.editor.behaviourUi.builderTitle,
    );
  }

  function updateCard(index: number, next: BehaviourCardDto): void {
    if (!behaviour) return;
    const cards = behaviour.cards.slice();
    cards[index] = next;
    void saveCards(cards);
  }

  function setCardTrigger(index: number, type: BehaviourTriggerId): void {
    if (!behaviour) return;
    const card = behaviour.cards[index];
    if (!card) return;
    const trigger = defaultTriggerFor(type);
    const available = availableActions(type);
    let action = card.action;
    if (!available.includes(action.type)) {
      action = defaultActionFor(available[0] ?? 'destroySelf');
    }
    updateCard(index, { trigger, action });
  }

  function defaultTriggerFor(type: BehaviourTriggerId): BehaviourTriggerDto {
    if (type === 'onKeyPressed') return { type, action: builderKey };
    if (type === 'onCollide' || type === 'onTriggerEnter' || type === 'onTriggerExit') {
      return { type, tag: builderTag.trim() || 'goal' };
    }
    if (type === 'onVariableChanged') {
      return { type, variable: resolveVariable() };
    }
    if (type === 'onTimer') return { type, seconds: 1 };
    if (type === 'onEvent') return { type, name: 'opened' };
    return { type };
  }

  function resolveSpawnEntity(): number {
    if (
      builderSpawnEntity !== null &&
      allEntities.some((entity) => entity.id === builderSpawnEntity)
    ) {
      return builderSpawnEntity;
    }
    return allEntities[0]?.id ?? 0;
  }

  function defaultActionFor(type: BehaviourActionId): BehaviourActionDto {
    switch (type) {
      case 'moveWithKeys':
        return { type, speed: 180 };
      case 'jump':
        return { type, power: 420 };
      case 'addToVariable':
        return { type, variable: resolveVariable(), amount: 1 };
      case 'takeDamage':
        return { type, amount: 1 };
      case 'changeScene':
        return { type, scene: resolveScene() };
      case 'playSound':
        return { type, clip: 'coin', volume: 0.7 };
      case 'stopSound':
        return { type, clip: 'coin' };
      case 'playMusic':
        return { type, clip: 'music', crossfade: 0.6 };
      case 'reachGoal':
        return { type };
      case 'destroySelf':
        return { type };
      case 'patrol':
        return { type, speed: 60 };
      case 'chasePlayer':
        return { type, speed: 55 };
      case 'wander':
        return { type, speed: 45 };
      case 'shootAtPlayer':
        return { type, entity: resolveSpawnEntity(), speed: 220 };
      case 'changeSceneIf':
        return { type, scene: resolveScene(), variable: resolveVariable(), atLeast: 1, consume: false };
      case 'cameraShake':
        return { type, strength: 0.6, duration: 0.4 };
      case 'cameraPan':
        return { type, x: 640, y: 270, duration: 0.6 };
      case 'cameraZoom':
        return { type, zoom: 1.2, duration: 0.4 };
      case 'cameraFollow':
        return { type, target: 'player' };
      case 'changeVariable':
        return { type, variable: resolveVariable(), op: 'add', value: 1 };
      case 'wait':
        return { type, seconds: 0.5 };
      case 'tweenTo':
        return { type, x: 320, y: 240, duration: 0.6 };
      case 'spawn':
        return { type, entity: resolveSpawnEntity(), x: 640, y: 400, spread: 0 };
      case 'broadcastEvent':
        return { type, name: 'opened' };
      case 'burst':
        return { type, preset: 'explosion', count: 24, speed: 220, lifetime: 0.8 };
      case 'hitStop':
        return { type, ticks: 6 };
      case 'flash':
        return { type, color: '#ffffff', durationTicks: 8 };
      case 'squash':
        return { type, amount: 0.3, durationTicks: 12 };
      case 'tweenScale':
        return { type, scaleX: 1.4, scaleY: 1.4, duration: 0.3 };
      case 'tweenOpacity':
        return { type, opacity: 0.5, duration: 0.4 };
    }
  }

  function setCardAction(index: number, type: BehaviourActionId): void {
    if (!behaviour) return;
    const card = behaviour.cards[index];
    if (!card) return;
    updateCard(index, { trigger: card.trigger, action: defaultActionFor(type) });
  }

  function setCardActionPatch(
    index: number,
    patch: Record<string, number | string | boolean>,
  ): void {
    if (!behaviour) return;
    const card = behaviour.cards[index];
    if (!card) return;
    updateCard(index, {
      trigger: card.trigger,
      action: { ...card.action, ...patch } as BehaviourActionDto,
    });
  }

  function setCardTag(index: number, tag: string): void {
    if (!behaviour) return;
    const card = behaviour.cards[index];
    if (!card) return;
    const trigger = card.trigger;
    if (
      trigger.type === 'onCollide' ||
      trigger.type === 'onTriggerEnter' ||
      trigger.type === 'onTriggerExit'
    ) {
      updateCard(index, { trigger: { type: trigger.type, tag }, action: card.action });
    }
  }

  function setCardKey(index: number, action: string): void {
    if (!behaviour) return;
    const card = behaviour.cards[index];
    if (!card) return;
    updateCard(index, {
      trigger: { type: 'onKeyPressed', action },
      action: card.action,
    });
  }

  function setCardTriggerPatch(index: number, patch: Record<string, number | string>): void {
    if (!behaviour) return;
    const card = behaviour.cards[index];
    if (!card) return;
    updateCard(index, {
      trigger: { ...card.trigger, ...patch } as BehaviourTriggerDto,
      action: card.action,
    });
  }

  function uniqueVariableName(): string {
    let index = project.variables.length + 1;
    while (project.variables.some((variable) => variable.name === `var${index}`)) index += 1;
    return `var${index}`;
  }

  function addVariable(): void {
    const variable: VariableDto = {
      id: project.nextId,
      name: uniqueVariableName(),
      scope: { kind: 'global' },
      value: { type: 'number', value: 0 },
      persistent: false,
    };
    void onApply(
      [{ type: 'setVariable', variable }],
      `ساختن متغیر «${variable.name}»`,
      `Create variable "${variable.name}"`,
    );
  }

  let codeOpen = $state(false);
  let codeDraft = $state('');
  let codeLanguage = $state<ScriptLanguageDto>('js');
  let codeLoading = $state(false);
  let codeLoadError = $state(false);
  type CodeEditorProps = {
    value: string;
    language: ScriptLanguageDto;
    lang: Lang;
    onChange: (source: string) => void;
  };
  let CodeEditor = $state<Component<CodeEditorProps> | null>(null);

  async function openCode(): Promise<void> {
    if (!behaviour) return;
    codeDraft = behaviour.script?.source ?? SCRIPT_STARTER;
    codeLanguage = behaviour.script?.language ?? 'js';
    codeOpen = true;
    if (!CodeEditor && !codeLoading) {
      codeLoading = true;
      codeLoadError = false;
      try {
        const mod = await import('./CodeEditor.svelte');
        CodeEditor = mod.default as Component<CodeEditorProps>;
      } catch {
        codeLoadError = true;
      } finally {
        codeLoading = false;
      }
    }
  }

  async function applyCode(): Promise<void> {
    if (!behaviour || codeDraft.trim() === '') return;
    const script: BehaviourScriptDto = { language: codeLanguage, source: codeDraft };
    await onApply(
      [{ type: 'setBehaviourScript', behaviour: behaviour.id, script }],
      `نوشتن کد «${behaviour.name}»`,
      `Write code "${behaviour.name}"`,
    );
    codeOpen = false;
  }

  async function clearCode(): Promise<void> {
    if (!behaviour) return;
    await onApply(
      [{ type: 'setBehaviourScript', behaviour: behaviour.id, script: null }],
      `پاک کردن کد «${behaviour.name}»`,
      `Clear code "${behaviour.name}"`,
    );
    codeOpen = false;
  }

  function updateVariable(variable: VariableDto, patch: Partial<VariableDto>, label: string): void {
    const next: VariableDto = { ...variable, ...patch };
    if (JSON.stringify(next) === JSON.stringify(variable)) return;
    void onApply(
      [{ type: 'setVariable', variable: next }],
      `تغییر ${label} «${next.name}»`,
      `Edit ${label} "${next.name}"`,
    );
  }

  function setVariableType(variable: VariableDto, type: VariableDto['value']['type']): void {
    const value =
      type === 'number'
        ? { type: 'number' as const, value: 0 }
        : type === 'bool'
          ? { type: 'bool' as const, value: false }
          : type === 'text'
            ? { type: 'text' as const, value: '' }
            : { type: 'list' as const, value: [] };
    updateVariable(variable, { value }, copy.variableType);
  }

  function listValue(variable: VariableDto): number[] {
    return variable.value.type === 'list' ? variable.value.value : [];
  }

  function parseListValue(raw: string): number[] | null {
    const parts = raw
      .split(/[,،\s]+/)
      .map((part) => part.trim())
      .filter((part) => part !== '');
    const values = parts.map(Number);
    if (values.some((value) => !Number.isFinite(value))) return null;
    return values.slice(0, 1000);
  }

  function deleteVariable(variable: VariableDto): void {
    void onApply(
      [{ type: 'removeVariable', variable }],
      `حذف متغیر «${variable.name}»`,
      `Delete variable "${variable.name}"`,
    );
  }

  function addBuilderCard(): void {
    if (!behaviour) return;
    const card: BehaviourCardDto = {
      trigger: triggerFromBuilder(),
      action: actionFromBuilder(),
    };
    if (!validateCard(card)) {
      errorText = copy.cardError.replace('{n}', String(behaviour.cards.length + 1));
      return;
    }
    errorText = '';
    void saveCards([...behaviour.cards, card]);
  }

  function removeCard(index: number): void {
    if (!behaviour) return;
    void saveCards(behaviour.cards.filter((_, i) => i !== index));
  }

  function onDragStart(event: DragEvent, index: number): void {
    dragIndex = index;
    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = 'move';
      event.dataTransfer.setData('text/plain', String(index));
    }
  }

  function onDrop(event: DragEvent, targetIndex: number): void {
    event.preventDefault();
    if (!behaviour) return;
    const from = dragIndex ?? Number(event.dataTransfer?.getData('text/plain') ?? -1);
    dragIndex = null;
    if (from < 0 || from === targetIndex || from >= behaviour.cards.length) return;
    const next = behaviour.cards.slice();
    const moved = next.splice(from, 1)[0];
    if (!moved) return;
    next.splice(targetIndex, 0, moved);
    void saveCards(next);
  }

  function updateBuilderNumber(
    assign: (value: string) => void,
    event: Event,
  ): void {
    const input = event.currentTarget as HTMLInputElement;
    const raw = Number(input.value);
    if (!Number.isFinite(raw)) {
      errorText = copy.cardError.replace('{n}', String((behaviour?.cards.length ?? 0) + 1));
      return;
    }
    errorText = '';
    assign(String(raw));
  }
</script>

<div class="behaviour-panel" data-testid="behaviour-panel">
  <div class="behaviour-target">
    <span class="target-dot" aria-hidden="true"></span>
    <span>{selectedEntityName ?? copy.targetGlobal}</span>
  </div>

  <section class="variable-editor" data-testid="variable-editor">
    <div class="variable-head">
      <h4>{copy.variablesTitle}</h4>
      <button type="button" class="variable-add" data-testid="variable-add" onclick={addVariable}>
        <Icon name="plus" size={13} />
        <span>{copy.addVariable}</span>
      </button>
    </div>
    {#each project.variables as variable, index (variable.id)}
      <div class="variable-row" data-testid="variable-row-{index}">
        <input
          type="text"
          value={variable.name}
          data-testid="variable-name-{index}"
          aria-label={copy.variableName}
          onchange={(event) => {
            const name = event.currentTarget.value.trim();
            if (name !== '' && name !== variable.name) {
              updateVariable(variable, { name }, copy.variableName);
            }
          }}
        />
        <select
          value={variable.value.type}
          data-testid="variable-type-{index}"
          aria-label={copy.variableType}
          onchange={(event) =>
            setVariableType(variable, event.currentTarget.value as VariableDto['value']['type'])}
        >
          {#each ['number', 'bool', 'text', 'list'] as const as type (type)}
            <option value={type}>{copy.varTypes[type]}</option>
          {/each}
        </select>
        <select
          value={variable.scope.kind === 'scene' ? `scene:${variable.scope.scene}` : 'global'}
          data-testid="variable-scope-{index}"
          aria-label={copy.variableScope}
          onchange={(event) => {
            const raw = event.currentTarget.value;
            if (raw === 'global') {
              updateVariable(variable, { scope: { kind: 'global' } }, copy.variableScope);
            } else {
              const scene = Number(raw.slice(6));
              if (project.scenes.some((item) => item.id === scene)) {
                updateVariable(variable, { scope: { kind: 'scene', scene } }, copy.variableScope);
              }
            }
          }}
        >
          <option value="global">{copy.scopeGlobal}</option>
          {#each project.scenes as scene (scene.id)}
            <option value="scene:{scene.id}">{scene.name}</option>
          {/each}
        </select>
        {#if variable.value.type === 'number'}
          <input
            type="number"
            value={variable.value.value}
            data-testid="variable-value-{index}"
            aria-label={copy.variableValue}
            onchange={(event) => {
              const value = Number(event.currentTarget.value);
              if (Number.isFinite(value)) {
                updateVariable(variable, { value: { type: 'number', value } }, copy.variableValue);
              }
            }}
          />
        {:else if variable.value.type === 'bool'}
          <label class="variable-bool">
            <input
              type="checkbox"
              checked={variable.value.value}
              data-testid="variable-value-{index}"
              onchange={(event) =>
                updateVariable(
                  variable,
                  { value: { type: 'bool', value: event.currentTarget.checked } },
                  copy.variableValue,
                )}
            />
            <span>{variable.value.value ? '✓' : '—'}</span>
          </label>
        {:else if variable.value.type === 'text'}
          <input
            type="text"
            value={variable.value.value}
            data-testid="variable-value-{index}"
            aria-label={copy.variableValue}
            onchange={(event) =>
              updateVariable(
                variable,
                { value: { type: 'text', value: event.currentTarget.value } },
                copy.variableValue,
              )}
          />
        {:else}
          <input
            type="text"
            value={listValue(variable).join(', ')}
            data-testid="variable-value-{index}"
            aria-label={copy.variableValue}
            onchange={(event) => {
              const parsed = parseListValue(event.currentTarget.value);
              if (parsed) {
                updateVariable(variable, { value: { type: 'list', value: parsed } }, copy.variableValue);
              } else {
                event.currentTarget.value = listValue(variable).join(', ');
              }
            }}
          />
        {/if}
        <label class="variable-persist">
          <input
            type="checkbox"
            checked={variable.persistent ?? false}
            data-testid="variable-persistent-{index}"
            onchange={(event) =>
              updateVariable(
                variable,
                { persistent: event.currentTarget.checked },
                copy.persistent,
              )}
            />
          <span>{copy.persistent}</span>
        </label>
        <button
          type="button"
          class="variable-delete"
          data-testid="variable-delete-{index}"
          aria-label={copy.deleteVariable}
          title={copy.deleteVariable}
          onclick={() => deleteVariable(variable)}
        >
          <Icon name="trash" size={12} />
        </button>
      </div>
    {/each}
  </section>

  {#if !behaviour}
    <button
      type="button"
      class="behaviour-create"
      data-testid="create-behaviour"
      onclick={() => void createBehaviour()}
    >
      <Icon name="plus" size={16} />
      <span>{copy.create}</span>
    </button>
  {:else}
    <div class="code-bar">
      <span class="code-state" data-script-present={behaviour.script ? 'true' : 'false'}>
        {behaviour.script ? copy.codeHasScript : copy.codeNoScript}
        {#if behaviour.script}
          <em>{behaviour.script.language === 'ts' ? copy.codeTs : copy.codeJs}</em>
        {/if}
      </span>
      <button
        type="button"
        class="code-toggle {codeOpen ? 'active' : ''}"
        data-testid="code-toggle"
        onclick={() => void (codeOpen ? (codeOpen = false) : openCode())}
      >
        <Icon name="code" size={14} />
        <span>{copy.codeMode}</span>
      </button>
    </div>
    {#if codeOpen}
      <section class="code-panel" data-testid="code-panel">
        <div class="code-head">
          <strong>{copy.codeTitle}</strong>
          <label class="code-lang">
            <span>{copy.codeLanguage}</span>
            <select
              data-testid="code-language"
              value={codeLanguage}
              onchange={(event) => {
                codeLanguage = event.currentTarget.value as ScriptLanguageDto;
              }}
            >
              <option value="js">{copy.codeJs}</option>
              <option value="ts">{copy.codeTs}</option>
            </select>
          </label>
          <button
            type="button"
            class="code-close"
            data-testid="code-close"
            aria-label={copy.codeClose}
            title={copy.codeClose}
            onclick={() => {
              codeOpen = false;
            }}
          >
            <Icon name="close" size={13} />
          </button>
        </div>
        <div class="code-surface">
          {#if codeLoading}
            <p class="code-note">…</p>
          {:else if codeLoadError}
            <p class="code-note">—</p>
          {:else if CodeEditor}
            {#key codeLanguage}
              <CodeEditor
                value={codeDraft}
                language={codeLanguage}
                {lang}
                onChange={(source) => (codeDraft = source)}
              />
            {/key}
          {:else}
            <textarea
              class="code-fallback"
              data-testid="code-fallback"
              spellcheck="false"
              value={codeDraft}
              oninput={(event) => (codeDraft = event.currentTarget.value)}
            ></textarea>
          {/if}
        </div>
        <p class="code-hint">{copy.codeHint}</p>
        <div class="code-actions">
          {#if behaviour.script}
            <button
              type="button"
              class="code-clear"
              data-testid="code-clear"
              onclick={() => void clearCode()}
            >
              {copy.codeClear}
            </button>
          {/if}
          <button
            type="button"
            class="code-apply"
            data-testid="code-apply"
            onclick={() => void applyCode()}
          >
            {copy.codeApply}
          </button>
        </div>
      </section>
    {/if}
    <div class="card-list" data-testid="behaviour-cards">
      {#if behaviour.cards.length === 0}
        <p class="panel-note" data-testid="behaviour-empty">{copy.noCards}</p>
      {/if}
      {#each behaviour.cards as card, index (index)}
        <article
          class="behaviour-card"
          data-testid="behaviour-card-{index}"
          draggable="true"
          ondragstart={(event) => onDragStart(event, index)}
          ondragover={(event) => event.preventDefault()}
          ondrop={(event) => onDrop(event, index)}
        >
          <div class="card-head">
            <span class="drag-handle" title={copy.dragHint} data-testid="card-drag-{index}">
              <Icon name="grid" size={13} />
            </span>
            <span class="card-index">{index + 1}</span>
            <button
              type="button"
              class="card-remove"
              data-testid="delete-card-{index}"
              aria-label="delete"
              title="delete"
              onclick={() => removeCard(index)}
            >
              <Icon name="trash" size={13} />
            </button>
          </div>
          <div class="sentence-row">
            <span class="slot-label">{copy.when}</span>
            <select
              data-testid="card-{index}-trigger"
              value={card.trigger.type}
              onchange={(event) =>
                setCardTrigger(index, event.currentTarget.value as BehaviourTriggerId)}
            >
              {#each TRIGGER_IDS as triggerId (triggerId)}
                <option value={triggerId}>{copy.triggers[triggerId]}</option>
              {/each}
            </select>
            {#if card.trigger.type === 'onKeyPressed'}
              <select
                data-testid="card-{index}-key"
                value={card.trigger.action}
                onchange={(event) => setCardKey(index, event.currentTarget.value)}
              >
                {#each KEY_ACTIONS as keyAction (keyAction)}
                  <option value={keyAction}>{keyAction}</option>
                {/each}
              </select>
            {:else if card.trigger.type === 'onCollide' || card.trigger.type === 'onTriggerEnter' || card.trigger.type === 'onTriggerExit'}
              <input
                type="text"
                value={card.trigger.tag}
                data-testid="card-{index}-tag"
                aria-label={copy.tag}
                placeholder={copy.tag}
                onchange={(event) => setCardTag(index, event.currentTarget.value)}
              />
            {:else if card.trigger.type === 'onVariableChanged'}
              <select
                data-testid="card-{index}-trigger-variable"
                value={card.trigger.variable}
                aria-label={copy.variable}
                onchange={(event) =>
                  setCardTriggerPatch(index, { variable: Number(event.currentTarget.value) })}
              >
                {#each numericVariables as variable (variable.id)}
                  <option value={variable.id}>{variable.name}</option>
                {/each}
              </select>
            {:else if card.trigger.type === 'onTimer'}
              <input
                type="number"
                min="0.05"
                step="0.1"
                value={card.trigger.seconds}
                data-testid="card-{index}-trigger-seconds"
                aria-label={copy.timerSeconds}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value > 0) {
                    setCardTriggerPatch(index, { seconds: value });
                  }
                }}
              />
            {:else if card.trigger.type === 'onEvent'}
              <input
                type="text"
                value={card.trigger.name}
                data-testid="card-{index}-trigger-event"
                aria-label={copy.eventName}
                placeholder={copy.eventName}
                onchange={(event) =>
                  setCardTriggerPatch(index, { name: event.currentTarget.value.trim() || 'opened' })}
              />
            {/if}
          </div>
          <div class="sentence-row">
            <span class="slot-label">{copy.then}</span>
            <select
              data-testid="card-{index}-action"
              value={card.action.type}
              onchange={(event) =>
                setCardAction(index, event.currentTarget.value as BehaviourActionId)}
            >
              {#each availableActions(card.trigger.type) as actionId (actionId)}
                <option value={actionId}>{copy.actions[actionId]}</option>
              {/each}
            </select>
            {#if card.action.type === 'moveWithKeys'}
              <input
                type="number"
                value={card.action.speed}
                data-testid="card-{index}-speed"
                aria-label={copy.speed}
                title={copy.speed}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0) {
                    setCardActionPatch(index, { speed: value });
                  }
                }}
              />
            {:else if card.action.type === 'jump'}
              <input
                type="number"
                value={card.action.power}
                data-testid="card-{index}-power"
                aria-label={copy.power}
                title={copy.power}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0) {
                    setCardActionPatch(index, { power: value });
                  }
                }}
              />
            {:else if card.action.type === 'addToVariable'}
              <select
                data-testid="card-{index}-variable"
                value={card.action.variable}
                aria-label={copy.variable}
                onchange={(event) =>
                  setCardActionPatch(index, { variable: Number(event.currentTarget.value) })}
              >
                {#each project.variables as variable (variable.id)}
                  <option value={variable.id}>{variable.name}</option>
                {/each}
              </select>
              <input
                type="number"
                value={card.action.amount}
                data-testid="card-{index}-amount"
                aria-label={copy.amount}
                title={copy.amount}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value)) setCardActionPatch(index, { amount: value });
                }}
              />
            {:else if card.action.type === 'takeDamage'}
              <input
                type="number"
                value={card.action.amount}
                data-testid="card-{index}-amount"
                aria-label={copy.amount}
                title={copy.amount}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value > 0) {
                    setCardActionPatch(index, { amount: value });
                  }
                }}
              />
            {:else if card.action.type === 'changeScene'}
              <select
                data-testid="card-{index}-scene"
                value={card.action.scene}
                aria-label={copy.scene}
                onchange={(event) =>
                  setCardActionPatch(index, { scene: Number(event.currentTarget.value) })}
              >
                {#each project.scenes as scene (scene.id)}
                  <option value={scene.id}>{scene.name}</option>
                {/each}
              </select>
            {:else if card.action.type === 'patrol'}
              <input
                type="number"
                min="0"
                value={card.action.speed}
                data-testid="card-{index}-speed"
                aria-label={copy.speed}
                title={copy.speed}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0) {
                    setCardActionPatch(index, { speed: value });
                  }
                }}
              />
            {:else if card.action.type === 'playSound'}
              <input
                type="text"
                value={card.action.clip}
                data-testid="card-{index}-clip"
                aria-label={copy.clip}
                placeholder={copy.clip}
                onchange={(event) => setCardActionPatch(index, { clip: event.currentTarget.value })}
              />
              <input
                type="number"
                step="0.05"
                min="0"
                max="1"
                value={card.action.volume}
                data-testid="card-{index}-volume"
                aria-label={copy.volume}
                title={copy.volume}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0 && value <= 1) {
                    setCardActionPatch(index, { volume: value });
                  }
                }}
              />
            {:else if card.action.type === 'stopSound'}
              <input
                type="text"
                value={card.action.clip}
                data-testid="card-{index}-clip"
                aria-label={copy.clip}
                placeholder={copy.clip}
                onchange={(event) => setCardActionPatch(index, { clip: event.currentTarget.value })}
              />
            {:else if card.action.type === 'playMusic'}
              <input
                type="text"
                value={card.action.clip}
                data-testid="card-{index}-clip"
                aria-label={copy.clip}
                placeholder={copy.clip}
                onchange={(event) => setCardActionPatch(index, { clip: event.currentTarget.value })}
              />
              <input
                type="number"
                step="0.1"
                min="0"
                max="5"
                value={card.action.crossfade}
                data-testid="card-{index}-crossfade"
                aria-label={copy.crossfade}
                title={copy.crossfade}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0 && value <= 5) {
                    setCardActionPatch(index, { crossfade: value });
                  }
                }}
              />
            {:else if card.action.type === 'changeVariable'}
              <select
                data-testid="card-{index}-cv-variable"
                value={card.action.variable}
                aria-label={copy.variable}
                onchange={(event) =>
                  setCardActionPatch(index, { variable: Number(event.currentTarget.value) })}
              >
                {#each numericVariables as variable (variable.id)}
                  <option value={variable.id}>{variable.name}</option>
                {/each}
              </select>
              <select
                data-testid="card-{index}-cv-op"
                value={card.action.op}
                aria-label={copy.varOp}
                onchange={(event) => setCardActionPatch(index, { op: event.currentTarget.value })}
              >
                {#each ['set', 'add', 'sub', 'mul', 'div', 'random'] as const as op (op)}
                  <option value={op}>{copy.varOps[op]}</option>
                {/each}
              </select>
              <input
                type="number"
                value={card.action.value}
                data-testid="card-{index}-cv-value"
                aria-label={copy.value}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value)) setCardActionPatch(index, { value });
                }}
              />
              {#if card.action.op === 'random'}
                <input
                  type="number"
                  value={card.action.valueMax ?? card.action.value}
                  data-testid="card-{index}-cv-max"
                  aria-label={copy.valueMax}
                  onchange={(event) => {
                    const value = Number(event.currentTarget.value);
                    if (Number.isFinite(value)) setCardActionPatch(index, { valueMax: value });
                  }}
                />
              {/if}
            {:else if card.action.type === 'wait'}
              <input
                type="number"
                min="0"
                step="0.1"
                value={card.action.seconds}
                data-testid="card-{index}-wait"
                aria-label={copy.waitSeconds}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0) setCardActionPatch(index, { seconds: value });
                }}
              />
            {:else if card.action.type === 'tweenTo'}
              <input
                type="number"
                value={card.action.x}
                data-testid="card-{index}-tween-x"
                aria-label={copy.x}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value)) setCardActionPatch(index, { x: value });
                }}
              />
              <input
                type="number"
                value={card.action.y}
                data-testid="card-{index}-tween-y"
                aria-label={copy.y}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value)) setCardActionPatch(index, { y: value });
                }}
              />
              <input
                type="number"
                min="0"
                step="0.1"
                value={card.action.duration}
                data-testid="card-{index}-tween-duration"
                aria-label={copy.tweenDuration}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0) setCardActionPatch(index, { duration: value });
                }}
              />
            {:else if card.action.type === 'spawn'}
              <select
                data-testid="card-{index}-spawn-entity"
                value={card.action.entity}
                aria-label={copy.spawnEntity}
                onchange={(event) =>
                  setCardActionPatch(index, { entity: Number(event.currentTarget.value) })}
              >
                {#each allEntities as entity (entity.id)}
                  <option value={entity.id}>{entity.name}</option>
                {/each}
              </select>
              <input
                type="number"
                value={card.action.x}
                data-testid="card-{index}-spawn-x"
                aria-label={copy.x}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value)) setCardActionPatch(index, { x: value });
                }}
              />
              <input
                type="number"
                value={card.action.y}
                data-testid="card-{index}-spawn-y"
                aria-label={copy.y}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value)) setCardActionPatch(index, { y: value });
                }}
              />
              <input
                type="number"
                min="0"
                value={card.action.spread}
                data-testid="card-{index}-spawn-spread"
                aria-label={copy.spawnSpread}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0) setCardActionPatch(index, { spread: value });
                }}
              />
            {:else if card.action.type === 'broadcastEvent'}
              <input
                type="text"
                value={card.action.name}
                data-testid="card-{index}-event-name"
                aria-label={copy.eventName}
                onchange={(event) =>
                  setCardActionPatch(index, { name: event.currentTarget.value.trim() || 'opened' })}
              />
            {:else if card.action.type === 'cameraShake'}
              <input
                type="number"
                min="0"
                max="1"
                step="0.05"
                value={card.action.strength}
                data-testid="card-{index}-strength"
                aria-label={copy.strength}
                title={copy.strength}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0 && value <= 1) {
                    setCardActionPatch(index, { strength: value });
                  }
                }}
              />
              <input
                type="number"
                min="0"
                step="0.1"
                value={card.action.duration}
                data-testid="card-{index}-duration"
                aria-label={copy.duration}
                title={copy.duration}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0) {
                    setCardActionPatch(index, { duration: value });
                  }
                }}
              />
            {:else if card.action.type === 'cameraPan'}
              <input
                type="number"
                value={card.action.x}
                data-testid="card-{index}-pan-x"
                aria-label={copy.panX}
                title={copy.panX}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value)) setCardActionPatch(index, { x: value });
                }}
              />
              <input
                type="number"
                value={card.action.y}
                data-testid="card-{index}-pan-y"
                aria-label={copy.panY}
                title={copy.panY}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value)) setCardActionPatch(index, { y: value });
                }}
              />
              <input
                type="number"
                min="0"
                step="0.1"
                value={card.action.duration}
                data-testid="card-{index}-duration"
                aria-label={copy.duration}
                title={copy.duration}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0) {
                    setCardActionPatch(index, { duration: value });
                  }
                }}
              />
            {:else if card.action.type === 'cameraZoom'}
              <input
                type="number"
                min="0.25"
                max="4"
                step="0.05"
                value={card.action.zoom}
                data-testid="card-{index}-zoom"
                aria-label={copy.zoom}
                title={copy.zoom}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0.25 && value <= 4) {
                    setCardActionPatch(index, { zoom: value });
                  }
                }}
              />
              <input
                type="number"
                min="0"
                step="0.1"
                value={card.action.duration}
                data-testid="card-{index}-duration"
                aria-label={copy.duration}
                title={copy.duration}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0) {
                    setCardActionPatch(index, { duration: value });
                  }
                }}
              />
            {:else if card.action.type === 'cameraFollow'}
              <input
                type="text"
                value={card.action.target}
                data-testid="card-{index}-follow"
                aria-label={copy.followTarget}
                title={copy.followTarget}
                onchange={(event) => {
                  const value = event.currentTarget.value.trim();
                  if (value !== '') setCardActionPatch(index, { target: value });
                }}
              />
            {:else if card.action.type === 'chasePlayer' || card.action.type === 'wander'}
              <input
                type="number"
                min="0"
                step="1"
                value={card.action.speed}
                data-testid="card-{index}-speed"
                aria-label={copy.speed}
                title={copy.speed}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0) setCardActionPatch(index, { speed: value });
                }}
              />
            {:else if card.action.type === 'shootAtPlayer'}
              <select
                data-testid="card-{index}-shoot-entity"
                value={card.action.entity}
                aria-label={copy.spawnEntity}
                onchange={(event) =>
                  setCardActionPatch(index, { entity: Number(event.currentTarget.value) })}
              >
                {#each allEntities as entity (entity.id)}
                  <option value={entity.id}>{entity.name}</option>
                {/each}
              </select>
              <input
                type="number"
                min="1"
                step="1"
                value={card.action.speed}
                data-testid="card-{index}-speed"
                aria-label={copy.speed}
                title={copy.speed}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value > 0) setCardActionPatch(index, { speed: value });
                }}
              />
            {:else if card.action.type === 'changeSceneIf'}
              <select
                data-testid="card-{index}-scene"
                value={card.action.scene}
                aria-label={copy.scene}
                onchange={(event) =>
                  setCardActionPatch(index, { scene: Number(event.currentTarget.value) })}
              >
                {#each project.scenes as scene (scene.id)}
                  <option value={scene.id}>{scene.name}</option>
                {/each}
              </select>
              <select
                data-testid="card-{index}-variable"
                value={card.action.variable}
                aria-label={copy.variable}
                onchange={(event) =>
                  setCardActionPatch(index, { variable: Number(event.currentTarget.value) })}
              >
                {#each numericVariables as variable (variable.id)}
                  <option value={variable.id}>{variable.name}</option>
                {/each}
              </select>
              <input
                type="number"
                step="1"
                value={card.action.atLeast}
                data-testid="card-{index}-atleast"
                aria-label={copy.amount}
                title={copy.amount}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value)) setCardActionPatch(index, { atLeast: value });
                }}
              />
              <input
                type="checkbox"
                checked={card.action.consume}
                data-testid="card-{index}-consume"
                aria-label={copy.consumeKey}
                title={copy.consumeKey}
                onchange={(event) =>
                  setCardActionPatch(index, { consume: event.currentTarget.checked })}
              />
            {:else if card.action.type === 'burst'}
              <select
                data-testid="card-{index}-burst-preset"
                value={card.action.preset}
                aria-label={fxCopy.emitterPreset}
                title={fxCopy.emitterPreset}
                onchange={(event) =>
                  setCardActionPatch(index, { preset: event.currentTarget.value })}
              >
                {#each BURST_PRESETS as preset (preset)}
                  <option value={preset}>{fxCopy.presets[preset]}</option>
                {/each}
              </select>
              <input
                type="number"
                min="1"
                max="512"
                step="1"
                value={card.action.count}
                data-testid="card-{index}-burst-count"
                aria-label={fxCopy.particleCount}
                title={fxCopy.particleCount}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 1 && value <= 512) {
                    setCardActionPatch(index, { count: Math.round(value) });
                  }
                }}
              />
              <input
                type="number"
                min="0"
                max="2000"
                step="10"
                value={card.action.speed}
                data-testid="card-{index}-speed"
                aria-label={copy.speed}
                title={copy.speed}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0 && value <= 2000) {
                    setCardActionPatch(index, { speed: value });
                  }
                }}
              />
              <input
                type="number"
                min="0.05"
                max="10"
                step="0.05"
                value={card.action.lifetime}
                data-testid="card-{index}-burstable"
                aria-label={fxCopy.lifetime}
                title={fxCopy.lifetime}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0.05 && value <= 10) {
                    setCardActionPatch(index, { lifetime: value });
                  }
                }}
              />
            {:else if card.action.type === 'hitStop'}
              <input
                type="number"
                min="1"
                max="60"
                step="1"
                value={card.action.ticks}
                data-testid="card-{index}-hitstop-ticks"
                aria-label={lang === 'fa' ? 'تیک' : 'Ticks'}
                title={lang === 'fa' ? 'تیک' : 'Ticks'}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 1 && value <= 60) {
                    setCardActionPatch(index, { ticks: Math.round(value) });
                  }
                }}
              />
            {:else if card.action.type === 'flash'}
              <input
                type="text"
                value={card.action.color}
                data-testid="card-{index}-flash-color"
                aria-label={fxCopy.color}
                title={fxCopy.color}
                onchange={(event) => {
                  const value = event.currentTarget.value.trim();
                  if (/^#[0-9a-fA-F]{6}$/.test(value)) setCardActionPatch(index, { color: value });
                }}
              />
              <input
                type="number"
                min="1"
                max="120"
                step="1"
                value={card.action.durationTicks}
                data-testid="card-{index}-flash-ticks"
                aria-label={lang === 'fa' ? 'تیک' : 'Ticks'}
                title={lang === 'fa' ? 'تیک' : 'Ticks'}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 1 && value <= 120) {
                    setCardActionPatch(index, { durationTicks: Math.round(value) });
                  }
                }}
              />
            {:else if card.action.type === 'squash'}
              <input
                type="number"
                min="0.05"
                max="0.8"
                step="0.05"
                value={card.action.amount}
                data-testid="card-{index}-squash-amount"
                aria-label={fxCopy.size}
                title={fxCopy.size}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0.05 && value <= 0.8) {
                    setCardActionPatch(index, { amount: value });
                  }
                }}
              />
              <input
                type="number"
                min="2"
                max="120"
                step="1"
                value={card.action.durationTicks}
                data-testid="card-{index}-squash-ticks"
                aria-label={lang === 'fa' ? 'تیک' : 'Ticks'}
                title={lang === 'fa' ? 'تیک' : 'Ticks'}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 2 && value <= 120) {
                    setCardActionPatch(index, { durationTicks: Math.round(value) });
                  }
                }}
              />
            {:else if card.action.type === 'tweenScale'}
              <input
                type="number"
                min="0.05"
                max="10"
                step="0.05"
                value={card.action.scaleX}
                data-testid="card-{index}-scale-x"
                aria-label="X"
                title="X"
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0.05 && value <= 10) {
                    setCardActionPatch(index, { scaleX: value });
                  }
                }}
              />
              <input
                type="number"
                min="0.05"
                max="10"
                step="0.05"
                value={card.action.scaleY}
                data-testid="card-{index}-scale-y"
                aria-label="Y"
                title="Y"
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0.05 && value <= 10) {
                    setCardActionPatch(index, { scaleY: value });
                  }
                }}
              />
              <input
                type="number"
                min="0"
                step="0.05"
                value={card.action.duration}
                data-testid="card-{index}-duration"
                aria-label={copy.duration}
                title={copy.duration}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0) {
                    setCardActionPatch(index, { duration: value });
                  }
                }}
              />
            {:else if card.action.type === 'tweenOpacity'}
              <input
                type="number"
                min="0"
                max="1"
                step="0.05"
                value={card.action.opacity}
                data-testid="card-{index}-opacity"
                aria-label={copy.volume}
                title={copy.volume}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0 && value <= 1) {
                    setCardActionPatch(index, { opacity: value });
                  }
                }}
              />
              <input
                type="number"
                min="0"
                step="0.05"
                value={card.action.duration}
                data-testid="card-{index}-duration"
                aria-label={copy.duration}
                title={copy.duration}
                onchange={(event) => {
                  const value = Number(event.currentTarget.value);
                  if (Number.isFinite(value) && value >= 0) {
                    setCardActionPatch(index, { duration: value });
                  }
                }}
              />
            {/if}
          </div>
        </article>
      {/each}
    </div>

    <section class="sentence-builder" data-testid="behaviour-builder">
      <h3>{copy.builderTitle}</h3>
      <div class="builder-block">
        <span class="slot-label">{copy.when}</span>
        <div class="chip-wrap">
          {#each TRIGGER_IDS as triggerId (triggerId)}
            <button
              type="button"
              class="sentence-chip {builderTrigger === triggerId ? 'active' : ''}"
              data-testid="builder-trigger-{triggerId}"
              aria-pressed={builderTrigger === triggerId}
              onclick={() => chooseTrigger(triggerId)}
            >
              {copy.triggers[triggerId]}
            </button>
          {/each}
        </div>
        {#if builderTrigger === 'onKeyPressed'}
          <label class="inline-field">
            <span>{copy.keyAction}</span>
            <select
              data-testid="builder-key"
              value={builderKey}
              onchange={(event) => {
                builderKey = event.currentTarget.value;
              }}
            >
              {#each KEY_ACTIONS as keyAction (keyAction)}
                <option value={keyAction}>{keyAction}</option>
              {/each}
            </select>
          </label>
        {:else if builderTrigger === 'onCollide' || builderTrigger === 'onTriggerEnter' || builderTrigger === 'onTriggerExit'}
          <label class="inline-field">
            <span>{copy.tag}</span>
            <input
              type="text"
              data-testid="builder-tag"
              value={builderTag}
              oninput={(event) => {
                builderTag = event.currentTarget.value;
              }}
            />
          </label>
        {:else if builderTrigger === 'onVariableChanged'}
          <label class="inline-field">
            <span>{copy.variable}</span>
            <select
              data-testid="builder-trigger-variable"
              value={resolveVariable()}
              onchange={(event) => {
                builderVariable = Number(event.currentTarget.value);
              }}
            >
              {#each numericVariables as variable (variable.id)}
                <option value={variable.id}>{variable.name}</option>
              {/each}
            </select>
          </label>
        {:else if builderTrigger === 'onTimer'}
          <label class="inline-field">
            <span>{copy.timerSeconds}</span>
            <input
              type="number"
              min="0.05"
              step="0.1"
              data-testid="builder-timer-seconds"
              value={builderTimerSeconds}
              oninput={(event) => updateBuilderNumber((v) => (builderTimerSeconds = v), event)}
            />
          </label>
        {:else if builderTrigger === 'onEvent'}
          <label class="inline-field">
            <span>{copy.eventName}</span>
            <input
              type="text"
              data-testid="builder-event"
              value={builderEvent}
              oninput={(event) => {
                builderEvent = event.currentTarget.value;
              }}
            />
          </label>
        {/if}
      </div>
      <div class="builder-block">
        <span class="slot-label">{copy.then}</span>
        <div class="chip-wrap">
          {#each availableActions(builderTrigger) as actionId (actionId)}
            <button
              type="button"
              class="sentence-chip {builderAction === actionId ? 'active' : ''}"
              data-testid="builder-action-{actionId}"
              aria-pressed={builderAction === actionId}
              onclick={() => {
                builderAction = actionId;
                errorText = '';
              }}
            >
              {copy.actions[actionId]}
            </button>
          {/each}
        </div>
        {#if builderAction === 'moveWithKeys'}
          <label class="inline-field">
            <span>{copy.speed}</span>
            <input
              type="number"
              min="0"
              data-testid="builder-speed"
              value={builderSpeed}
              oninput={(event) => updateBuilderNumber((v) => (builderSpeed = v), event)}
            />
          </label>
        {:else if builderAction === 'jump'}
          <label class="inline-field">
            <span>{copy.power}</span>
            <input
              type="number"
              min="0"
              data-testid="builder-power"
              value={builderPower}
              oninput={(event) => updateBuilderNumber((v) => (builderPower = v), event)}
            />
          </label>
        {:else if builderAction === 'addToVariable'}
          <label class="inline-field">
            <span>{copy.variable}</span>
            <select
              data-testid="builder-variable"
              value={resolveVariable()}
              onchange={(event) => {
                builderVariable = Number(event.currentTarget.value);
              }}
            >
              {#each numericVariables as variable (variable.id)}
                <option value={variable.id}>{variable.name}</option>
              {/each}
            </select>
          </label>
          <label class="inline-field">
            <span>{copy.amount}</span>
            <input
              type="number"
              data-testid="builder-amount"
              value={builderAmount}
              oninput={(event) => updateBuilderNumber((v) => (builderAmount = v), event)}
            />
          </label>
        {:else if builderAction === 'takeDamage'}
          <label class="inline-field">
            <span>{copy.amount}</span>
            <input
              type="number"
              min="0"
              step="1"
              data-testid="builder-amount"
              value={builderAmount}
              oninput={(event) => updateBuilderNumber((v) => (builderAmount = v), event)}
            />
          </label>
        {:else if builderAction === 'changeScene'}
          <label class="inline-field">
            <span>{copy.scene}</span>
            <select
              data-testid="builder-scene"
              value={resolveScene()}
              onchange={(event) => {
                builderScene = Number(event.currentTarget.value);
              }}
            >
              {#each project.scenes as scene (scene.id)}
                <option value={scene.id}>{scene.name}</option>
              {/each}
            </select>
          </label>
        {:else if builderAction === 'patrol'}
          <label class="inline-field">
            <span>{copy.speed}</span>
            <input
              type="number"
              min="0"
              data-testid="builder-speed"
              value={builderSpeed}
              oninput={(event) => updateBuilderNumber((v) => (builderSpeed = v), event)}
            />
          </label>
        {:else if builderAction === 'playSound'}
          <label class="inline-field">
            <span>{copy.clip}</span>
            <input
              type="text"
              data-testid="builder-clip"
              value={builderClip}
              oninput={(event) => {
                builderClip = event.currentTarget.value;
              }}
            />
          </label>
          <label class="inline-field">
            <span>{copy.volume}</span>
            <input
              type="number"
              min="0"
              max="1"
              step="0.05"
              data-testid="builder-volume"
              value={builderVolume}
              oninput={(event) => updateBuilderNumber((v) => (builderVolume = v), event)}
            />
          </label>
        {/if}
        {#if builderAction === 'stopSound' || builderAction === 'playMusic'}
          <label class="inline-field">
            <span>{copy.clip}</span>
            <input
              type="text"
              data-testid="builder-clip"
              value={builderClip}
              oninput={(event) => {
                builderClip = event.currentTarget.value;
              }}
            />
          </label>
        {/if}
        {#if builderAction === 'playMusic'}
          <label class="inline-field">
            <span>{copy.crossfade}</span>
            <input
              type="number"
              min="0"
              max="5"
              step="0.1"
              data-testid="builder-crossfade"
              value={builderCrossfade}
              oninput={(event) => updateBuilderNumber((v) => (builderCrossfade = v), event)}
            />
          </label>
        {/if}
        {#if builderAction === 'changeVariable'}
          <label class="inline-field">
            <span>{copy.variable}</span>
            <select
              data-testid="builder-cv-variable"
              value={resolveVariable()}
              onchange={(event) => {
                builderVariable = Number(event.currentTarget.value);
              }}
            >
              {#each numericVariables as variable (variable.id)}
                <option value={variable.id}>{variable.name}</option>
              {/each}
            </select>
          </label>
          <label class="inline-field">
            <span>{copy.varOp}</span>
            <select
              data-testid="builder-cv-op"
              value={builderVarOp}
              onchange={(event) => {
                builderVarOp = event.currentTarget.value as typeof builderVarOp;
              }}
            >
              {#each ['set', 'add', 'sub', 'mul', 'div', 'random'] as const as op (op)}
                <option value={op}>{copy.varOps[op]}</option>
              {/each}
            </select>
          </label>
          <label class="inline-field">
            <span>{copy.value}</span>
            <input
              type="number"
              data-testid="builder-cv-value"
              value={builderValue}
              oninput={(event) => updateBuilderNumber((v) => (builderValue = v), event)}
            />
          </label>
          {#if builderVarOp === 'random'}
            <label class="inline-field">
              <span>{copy.valueMax}</span>
              <input
                type="number"
                data-testid="builder-cv-max"
                value={builderValueMax}
                oninput={(event) => updateBuilderNumber((v) => (builderValueMax = v), event)}
              />
            </label>
          {/if}
        {/if}
        {#if builderAction === 'wait'}
          <label class="inline-field">
            <span>{copy.waitSeconds}</span>
            <input
              type="number"
              min="0"
              step="0.1"
              data-testid="builder-wait"
              value={builderWait}
              oninput={(event) => updateBuilderNumber((v) => (builderWait = v), event)}
            />
          </label>
        {/if}
        {#if builderAction === 'tweenTo'}
          <label class="inline-field">
            <span>{copy.x}</span>
            <input type="number" data-testid="builder-tween-x" value={builderTweenX} oninput={(event) => updateBuilderNumber((v) => (builderTweenX = v), event)} />
          </label>
          <label class="inline-field">
            <span>{copy.y}</span>
            <input type="number" data-testid="builder-tween-y" value={builderTweenY} oninput={(event) => updateBuilderNumber((v) => (builderTweenY = v), event)} />
          </label>
          <label class="inline-field">
            <span>{copy.tweenDuration}</span>
            <input type="number" min="0" step="0.1" data-testid="builder-tween-duration" value={builderTweenDuration} oninput={(event) => updateBuilderNumber((v) => (builderTweenDuration = v), event)} />
          </label>
        {/if}
        {#if builderAction === 'spawn'}
          <label class="inline-field">
            <span>{copy.spawnEntity}</span>
            <select
              data-testid="builder-spawn-entity"
              value={resolveSpawnEntity()}
              onchange={(event) => {
                builderSpawnEntity = Number(event.currentTarget.value);
              }}
            >
              {#each allEntities as entity (entity.id)}
                <option value={entity.id}>{entity.name}</option>
              {/each}
            </select>
          </label>
          <label class="inline-field">
            <span>{copy.x}</span>
            <input type="number" data-testid="builder-spawn-x" value={builderSpawnX} oninput={(event) => updateBuilderNumber((v) => (builderSpawnX = v), event)} />
          </label>
          <label class="inline-field">
            <span>{copy.y}</span>
            <input type="number" data-testid="builder-spawn-y" value={builderSpawnY} oninput={(event) => updateBuilderNumber((v) => (builderSpawnY = v), event)} />
          </label>
          <label class="inline-field">
            <span>{copy.spawnSpread}</span>
            <input type="number" min="0" data-testid="builder-spawn-spread" value={builderSpawnSpread} oninput={(event) => updateBuilderNumber((v) => (builderSpawnSpread = v), event)} />
          </label>
        {/if}
        {#if builderAction === 'broadcastEvent'}
          <label class="inline-field">
            <span>{copy.eventName}</span>
            <input
              type="text"
              data-testid="builder-event-name"
              value={builderEvent}
              oninput={(event) => {
                builderEvent = event.currentTarget.value;
              }}
            />
          </label>
        {/if}
        {#if builderAction === 'cameraShake'}
          <label class="inline-field">
            <span>{copy.strength}</span>
            <input
              type="number"
              min="0"
              max="1"
              step="0.05"
              data-testid="builder-strength"
              value={builderStrength}
              oninput={(event) => updateBuilderNumber((v) => (builderStrength = v), event)}
            />
          </label>
          <label class="inline-field">
            <span>{copy.duration}</span>
            <input
              type="number"
              min="0"
              step="0.1"
              data-testid="builder-duration"
              value={builderDuration}
              oninput={(event) => updateBuilderNumber((v) => (builderDuration = v), event)}
            />
          </label>
        {:else if builderAction === 'cameraPan'}
          <label class="inline-field">
            <span>{copy.panX}</span>
            <input
              type="number"
              data-testid="builder-pan-x"
              value={builderPanX}
              oninput={(event) => updateBuilderNumber((v) => (builderPanX = v), event)}
            />
          </label>
          <label class="inline-field">
            <span>{copy.panY}</span>
            <input
              type="number"
              data-testid="builder-pan-y"
              value={builderPanY}
              oninput={(event) => updateBuilderNumber((v) => (builderPanY = v), event)}
            />
          </label>
        {:else if builderAction === 'cameraZoom'}
          <label class="inline-field">
            <span>{copy.zoom}</span>
            <input
              type="number"
              min="0.25"
              max="4"
              step="0.05"
              data-testid="builder-zoom"
              value={builderZoomValue}
              oninput={(event) => updateBuilderNumber((v) => (builderZoomValue = v), event)}
            />
          </label>
        {:else if builderAction === 'cameraFollow'}
          <label class="inline-field">
            <span>{copy.followTarget}</span>
            <input
              type="text"
              data-testid="builder-follow"
              value={builderFollow}
              oninput={(event) => {
                builderFollow = event.currentTarget.value;
              }}
            />
          </label>
        {:else if builderAction === 'chasePlayer' || builderAction === 'wander' || builderAction === 'shootAtPlayer'}
          <label class="inline-field">
            <span>{copy.speed}</span>
            <input
              type="number"
              min="0"
              data-testid="builder-speed"
              value={builderSpeed}
              oninput={(event) => updateBuilderNumber((v) => (builderSpeed = v), event)}
            />
          </label>
          {#if builderAction === 'shootAtPlayer'}
            <label class="inline-field">
              <span>{copy.spawnEntity}</span>
              <select
                data-testid="builder-shoot-entity"
                value={builderSpawnEntity ?? resolveSpawnEntity()}
                onchange={(event) => {
                  builderSpawnEntity = Number(event.currentTarget.value);
                }}
              >
                {#each allEntities as entity (entity.id)}
                  <option value={entity.id}>{entity.name}</option>
                {/each}
              </select>
            </label>
          {/if}
        {:else if builderAction === 'changeSceneIf'}
          <label class="inline-field">
            <span>{copy.scene}</span>
            <select
              data-testid="builder-scene"
              value={builderScene ?? resolveScene()}
              onchange={(event) => {
                builderScene = Number(event.currentTarget.value);
              }}
            >
              {#each project.scenes as scene (scene.id)}
                <option value={scene.id}>{scene.name}</option>
              {/each}
            </select>
          </label>
          <label class="inline-field">
            <span>{copy.amount}</span>
            <input
              type="number"
              data-testid="builder-amount"
              value={builderAmount}
              oninput={(event) => updateBuilderNumber((v) => (builderAmount = v), event)}
            />
          </label>
        {:else if builderAction === 'burst'}
          <label class="inline-field">
            <span>{fxCopy.emitterPreset}</span>
            <select
              data-testid="builder-burst-preset"
              value={builderBurstPreset}
              onchange={(event) => {
                builderBurstPreset = event.currentTarget.value as typeof builderBurstPreset;
              }}
            >
              {#each BURST_PRESETS as preset (preset)}
                <option value={preset}>{fxCopy.presets[preset]}</option>
              {/each}
            </select>
          </label>
          <label class="inline-field">
            <span>{fxCopy.particleCount}</span>
            <input
              type="number"
              min="1"
              max="512"
              data-testid="builder-burst-count"
              value={builderBurstCount}
              oninput={(event) => updateBuilderNumber((v) => (builderBurstCount = v), event)}
            />
          </label>
        {:else if builderAction === 'hitStop'}
          <label class="inline-field">
            <span>{lang === 'fa' ? 'تیک' : 'Ticks'}</span>
            <input
              type="number"
              min="1"
              max="60"
              data-testid="builder-hitstop-ticks"
              value={builderHitStopTicks}
              oninput={(event) => updateBuilderNumber((v) => (builderHitStopTicks = v), event)}
            />
          </label>
        {:else if builderAction === 'flash'}
          <label class="inline-field">
            <span>{fxCopy.color}</span>
            <input
              type="text"
              data-testid="builder-flash-color"
              value={builderFlashColor}
              oninput={(event) => {
                builderFlashColor = event.currentTarget.value;
              }}
            />
          </label>
          <label class="inline-field">
            <span>{lang === 'fa' ? 'تیک' : 'Ticks'}</span>
            <input
              type="number"
              min="1"
              max="120"
              data-testid="builder-flash-ticks"
              value={builderFlashTicks}
              oninput={(event) => updateBuilderNumber((v) => (builderFlashTicks = v), event)}
            />
          </label>
        {:else if builderAction === 'squash'}
          <label class="inline-field">
            <span>{fxCopy.size}</span>
            <input
              type="number"
              min="0.05"
              max="0.8"
              step="0.05"
              data-testid="builder-squash-amount"
              value={builderSquashAmount}
              oninput={(event) => updateBuilderNumber((v) => (builderSquashAmount = v), event)}
            />
          </label>
          <label class="inline-field">
            <span>{lang === 'fa' ? 'تیک' : 'Ticks'}</span>
            <input
              type="number"
              min="2"
              max="120"
              data-testid="builder-squash-ticks"
              value={builderSquashTicks}
              oninput={(event) => updateBuilderNumber((v) => (builderSquashTicks = v), event)}
            />
          </label>
        {:else if builderAction === 'tweenScale'}
          <label class="inline-field">
            <span>X</span>
            <input
              type="number"
              step="0.05"
              data-testid="builder-scale-x"
              value={builderScaleX}
              oninput={(event) => updateBuilderNumber((v) => (builderScaleX = v), event)}
            />
          </label>
          <label class="inline-field">
            <span>Y</span>
            <input
              type="number"
              step="0.05"
              data-testid="builder-scale-y"
              value={builderScaleY}
              oninput={(event) => updateBuilderNumber((v) => (builderScaleY = v), event)}
            />
          </label>
          <label class="inline-field">
            <span>{copy.duration}</span>
            <input
              type="number"
              min="0"
              step="0.05"
              data-testid="builder-tween-duration"
              value={builderTweenScaleDuration}
              oninput={(event) =>
                updateBuilderNumber((v) => (builderTweenScaleDuration = v), event)}
            />
          </label>
        {:else if builderAction === 'tweenOpacity'}
          <label class="inline-field">
            <span>{copy.volume}</span>
            <input
              type="number"
              min="0"
              max="1"
              step="0.05"
              data-testid="builder-opacity"
              value={builderOpacity}
              oninput={(event) => updateBuilderNumber((v) => (builderOpacity = v), event)}
            />
          </label>
          <label class="inline-field">
            <span>{copy.duration}</span>
            <input
              type="number"
              min="0"
              step="0.05"
              data-testid="builder-tween-duration"
              value={builderTweenOpacityDuration}
              oninput={(event) =>
                updateBuilderNumber((v) => (builderTweenOpacityDuration = v), event)}
            />
          </label>
        {/if}
      </div>
      {#if errorText !== ''}
        <p class="card-error" role="alert" data-testid="behaviour-error">{errorText}</p>
      {/if}
      <button
        type="button"
        class="add-card"
        data-testid="add-card"
        onclick={addBuilderCard}
      >
        <Icon name="plus" size={15} />
        <span>{copy.addCard}</span>
      </button>
    </section>
  {/if}
</div>

<style>
  .behaviour-panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .behaviour-target {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 8px 10px;
    border-radius: 8px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    font-size: 12px;
    font-weight: 600;
  }

  .target-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--ai);
  }

  .behaviour-create,
  .add-card {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    min-height: 36px;
    padding-inline: 12px;
    border-radius: 9px;
    border: 1px solid rgb(77 163 255 / 0.5);
    background: rgb(77 163 255 / 0.1);
    color: var(--text);
    font: inherit;
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
  }

  .behaviour-create:hover,
  .add-card:hover {
    background: rgb(77 163 255 / 0.18);
  }

  .card-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .behaviour-card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 9px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: var(--surface-2);
  }

  .card-head {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .drag-handle {
    color: var(--muted);
    cursor: grab;
  }

  .card-index {
    flex: 1;
    font-size: 11px;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }

  .card-remove {
    width: 24px;
    height: 24px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--muted);
    cursor: pointer;
  }

  .card-remove:hover {
    background: rgb(255 93 93 / 0.14);
    color: var(--bad);
  }

  .sentence-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 5px;
  }

  .slot-label {
    font-size: 11px;
    font-weight: 700;
    color: var(--accent);
    white-space: nowrap;
  }

  .sentence-row select,
  .sentence-row input,
  .inline-field select,
  .inline-field input {
    height: 28px;
    min-width: 0;
    padding-inline: 6px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font: inherit;
    font-size: 11px;
  }

  .sentence-row select {
    flex: 1 1 110px;
  }

  .sentence-row input[type='number'] {
    width: 64px;
  }

  .sentence-row input[type='text'] {
    flex: 1 1 80px;
  }

  .sentence-builder {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 10px;
    border: 1px solid rgb(183 140 255 / 0.36);
    background: rgb(20 22 29 / 0.55);
  }

  .sentence-builder h3 {
    margin: 0;
    font-size: 12px;
    font-weight: 700;
  }

  .builder-block {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .chip-wrap {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }

  .sentence-chip {
    padding: 4px 8px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--muted);
    font: inherit;
    font-size: 11px;
    line-height: 1.5;
    cursor: pointer;
    transition:
      background var(--dur-hover) ease-out,
      color var(--dur-hover) ease-out,
      border-color var(--dur-hover) ease-out;
  }

  .sentence-chip:hover {
    color: var(--text);
    border-color: var(--muted);
  }

  .sentence-chip.active {
    color: var(--ai);
    border-color: rgb(183 140 255 / 0.7);
    background: rgb(183 140 255 / 0.12);
  }

  .inline-field {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    color: var(--muted);
  }

  .inline-field input,
  .inline-field select {
    flex: 1;
  }

  .card-error {
    margin: 0;
    padding: 6px 8px;
    border-radius: 7px;
    background: rgb(255 93 93 / 0.12);
    color: var(--bad);
    font-size: 11px;
  }

  .variable-editor {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-bottom: 10px;
    padding: 8px;
    border: 1px solid var(--border);
    border-radius: 10px;
    background: rgb(17 20 30 / 0.7);
  }
  .variable-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .variable-head h4 {
    margin: 0;
    font-size: 12px;
  }
  .variable-add,
  .variable-delete {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: #16233a;
    color: inherit;
    font: inherit;
    font-size: 10px;
    padding: 4px 7px;
    cursor: pointer;
  }
  .variable-delete {
    color: #ffb4c0;
  }
  .variable-row {
    display: grid;
    grid-template-columns: 1fr 0.9fr;
    gap: 4px;
    padding: 5px;
    border-radius: 8px;
    background: #0b1220;
    font-size: 11px;
  }
  .variable-row input[type='text'],
  .variable-row input[type='number'],
  .variable-row select {
    width: 100%;
    min-width: 0;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: #121a2b;
    color: var(--text);
    font: inherit;
    font-size: 11px;
    padding: 4px 5px;
  }
  .variable-persist {
    grid-column: 1 / 2;
    display: flex;
    align-items: center;
    gap: 4px;
    color: var(--muted);
    font-size: 10px;
  }
  .variable-bool {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .variable-delete {
    justify-self: end;
  }
  .code-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin: 8px 0 6px;
    padding: 6px 8px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: #0d1322;
    font-size: 11px;
  }
  .code-state {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--muted);
  }
  .code-state[data-script-present='true'] {
    color: #8fe3ff;
  }
  .code-state em {
    font-style: normal;
    font-size: 9px;
    padding: 1px 5px;
    border-radius: 5px;
    background: rgb(111 183 255 / 0.14);
    color: #9fc9ff;
    direction: ltr;
  }
  .code-toggle {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    border: 1px solid var(--border);
    background: #141c2e;
    color: var(--text);
    border-radius: 7px;
    padding: 4px 9px;
    font: inherit;
    font-size: 11px;
    cursor: pointer;
  }
  .code-toggle.active,
  .code-toggle:hover {
    border-color: var(--accent);
    color: var(--accent);
  }
  .code-panel {
    display: grid;
    gap: 6px;
    margin-bottom: 8px;
    padding: 8px;
    border-radius: 12px;
    border: 1px solid #2b3550;
    background: #0c1120;
  }
  .code-head {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
  }
  .code-head strong {
    color: var(--accent);
    margin-inline-end: auto;
  }
  .code-lang {
    display: flex;
    align-items: center;
    gap: 4px;
    color: var(--muted);
    font-size: 10px;
  }
  .code-lang select {
    border-radius: 6px;
    border: 1px solid var(--border);
    background: #121a2b;
    color: var(--text);
    font: inherit;
    font-size: 10px;
    padding: 2px 4px;
  }
  .code-close {
    display: inline-grid;
    place-items: center;
    width: 22px;
    height: 22px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--muted);
    cursor: pointer;
  }
  .code-surface {
    height: 170px;
    min-height: 140px;
  }
  .code-surface :global(.code-editor-host) {
    height: 100%;
  }
  .code-fallback {
    width: 100%;
    height: 100%;
    box-sizing: border-box;
    resize: none;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: #12141b;
    color: var(--text);
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
    font-size: 12px;
    padding: 8px;
    direction: ltr;
    text-align: left;
  }
  .code-hint {
    margin: 0;
    color: var(--muted);
    font-size: 10px;
    line-height: 1.6;
  }
  .code-actions {
    display: flex;
    justify-content: flex-end;
    gap: 6px;
  }
  .code-apply,
  .code-clear {
    border-radius: 7px;
    padding: 5px 10px;
    font: inherit;
    font-size: 11px;
    cursor: pointer;
  }
  .code-apply {
    border: 1px solid #ffd166;
    background: #ffd166;
    color: #171a22;
    font-weight: 700;
  }
  .code-clear {
    border: 1px solid #5a2b2b;
    background: transparent;
    color: #ff9c9c;
  }
  .code-note {
    margin: 0;
    padding: 16px;
    text-align: center;
    color: var(--muted);
  }
</style>
