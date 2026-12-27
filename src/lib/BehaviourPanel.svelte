<script lang="ts">
  import Icon from './Icon.svelte';
  import {
    COPY,
    type BehaviourActionId,
    type BehaviourTriggerId,
    type Lang,
  } from './i18n';
  import type {
    BehaviourActionDto,
    BehaviourCardDto,
    BehaviourDto,
    BehaviourTriggerDto,
    CommandDto,
    ProjectDto,
  } from './bridge';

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

  const TRIGGER_IDS: readonly BehaviourTriggerId[] = [
    'onStart',
    'onUpdate',
    'onKeyPressed',
    'onCollide',
    'onTriggerEnter',
    'onTriggerExit',
    'onCollect',
    'onHealthZero',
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
    ],
    onUpdate: [
      'moveWithKeys',
      'patrol',
      'addToVariable',
      'takeDamage',
      'destroySelf',
      'cameraShake',
      'cameraZoom',
      'cameraFollow',
    ],
    onKeyPressed: ['jump', 'moveWithKeys', 'playSound', 'stopSound', 'destroySelf', 'cameraShake'],
    onCollide: [
      'takeDamage',
      'playSound',
      'stopSound',
      'addToVariable',
      'changeScene',
      'destroySelf',
      'cameraShake',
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
    ],
    onTriggerExit: ['playSound', 'stopSound', 'changeScene', 'addToVariable', 'destroySelf', 'cameraShake'],
    onCollect: [
      'addToVariable',
      'playSound',
      'stopSound',
      'playMusic',
      'reachGoal',
      'destroySelf',
      'cameraShake',
    ],
    onHealthZero: ['changeScene', 'playSound', 'playMusic', 'reachGoal', 'destroySelf', 'cameraShake'],
  };

  const behaviour = $derived<BehaviourDto | null>(
    project.behaviours.find((item) => item.owner === selectedEntityId) ?? null,
  );
  const numericVariables = $derived(
    project.variables.filter((variable) => variable.value.type === 'number'),
  );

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
  let errorText = $state('');
  let dragIndex = $state<number | null>(null);

  function availableActions(trigger: BehaviourTriggerId): readonly BehaviourActionId[] {
    return COMPATIBLE[trigger].filter((action) => {
      if (action === 'addToVariable' && numericVariables.length === 0) return false;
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
      default:
        return { type: builderTrigger };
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
    return { type };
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
      case 'cameraShake':
        return { type, strength: 0.6, duration: 0.4 };
      case 'cameraPan':
        return { type, x: 640, y: 270, duration: 0.6 };
      case 'cameraZoom':
        return { type, zoom: 1.2, duration: 0.4 };
      case 'cameraFollow':
        return { type, target: 'player' };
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
    patch: Record<string, number | string>,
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
</style>
