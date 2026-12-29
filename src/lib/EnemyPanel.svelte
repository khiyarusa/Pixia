<script lang="ts">
  import { COPY, type AiPresetId, type Lang } from './i18n';
  import type {
    AiWaypointDto,
    BehaviourActionDto,
    BehaviourCardDto,
    BossPhaseDto,
    CommandDto,
    ComponentDto,
    EnemyAiDto,
    EntityDto,
    ProjectDto,
  } from './bridge';

  interface Props {
    lang: Lang;
    project: ProjectDto;
    selectedEntityId: number | null;
    activeSceneId: number | null;
    waypointEditing: boolean;
    onWaypointEditing: (value: boolean) => void;
    onSelectEntity: (id: number) => void;
    onApply: (commands: CommandDto[], labelFa: string, labelEn: string) => Promise<void>;
  }

  let {
    lang,
    project,
    selectedEntityId,
    activeSceneId,
    waypointEditing,
    onWaypointEditing,
    onSelectEntity,
    onApply,
  }: Props = $props();

  const t = $derived(COPY[lang].editor);
  const copy = $derived(t.enemyUi);
  const PRESETS: readonly AiPresetId[] = ['patrol', 'chase', 'flee', 'guard', 'shoot', 'leap'];
  const BOSS_ACTIONS = [
    'shootAtPlayer',
    'spawn',
    'playSound',
    'wait',
    'patrol',
    'chasePlayer',
    'cameraShake',
  ] as const;
  type BossActionType = (typeof BOSS_ACTIONS)[number];

  const allEntities = $derived(project.scenes.flatMap((scene) => scene.entities));
  const taggedEnemies = $derived(
    allEntities.filter((entity) =>
      entity.components.some(
        (component) => component.type === 'enemyAi' || component.type === 'bossPattern',
      ),
    ),
  );

  function findAi(entity: EntityDto | null): EnemyAiDto | null {
    const component = entity?.components.find((item) => item.type === 'enemyAi');
    return component && component.type === 'enemyAi' ? component : null;
  }

  function findBoss(entity: EntityDto | null) {
    const component = entity?.components.find((item) => item.type === 'bossPattern');
    return component && component.type === 'bossPattern' ? component : null;
  }

  const enemyChips = $derived(
    taggedEnemies.map((entity) => ({ entity, ai: findAi(entity), boss: findBoss(entity) })),
  );
  const selected = $derived(allEntities.find((entity) => entity.id === selectedEntityId) ?? null);
  const inActiveScene = $derived(
    activeSceneId !== null &&
      (project.scenes.find((scene) => scene.id === activeSceneId)?.entities.some(
        (entity) => entity.id === selectedEntityId,
      ) ??
        false),
  );
  const ai = $derived(findAi(selected));
  const boss = $derived(findBoss(selected));
  const globalDifficulty = $derived(project.difficulty ?? 1);

  function send(commands: CommandDto[], labelFa: string, labelEn: string): void {
    void onApply(commands, labelFa, labelEn).catch(() => undefined);
  }

  function defaultAi(): EnemyAiDto {
    return {
      type: 'enemyAi',
      preset: 'patrol',
      perceptionRadius: 180,
      speed: 60,
      difficulty: 1,
      attackRange: 32,
      attackCooldownTicks: 60,
      projectileSpeed: 220,
      lineOfSight: true,
      waypoints: [],
    };
  }

  function defaultAction(type: BossActionType, ownerId: number): BehaviourActionDto {
    const target = allEntities.find((entity) => entity.id !== ownerId)?.id ?? ownerId;
    switch (type) {
      case 'shootAtPlayer':
        return { type: 'shootAtPlayer', entity: target, speed: 220 };
      case 'spawn':
        return { type: 'spawn', entity: target, x: 0, y: 0, spread: 0 };
      case 'playSound':
        return { type: 'playSound', clip: 'hit', volume: 0.8 };
      case 'wait':
        return { type: 'wait', seconds: 0.25 };
      case 'patrol':
        return { type: 'patrol', speed: 60 };
      case 'chasePlayer':
        return { type: 'chasePlayer', speed: 60 };
      case 'cameraShake':
        return { type: 'cameraShake', strength: 0.25, duration: 0.2 };
    }
  }

  function numbered(event: Event): number | null {
    const value = Number((event.currentTarget as HTMLInputElement).value);
    return Number.isFinite(value) ? value : null;
  }

  function setGlobalDifficulty(event: Event): void {
    const value = numbered(event);
    if (value === null) return;
    const clamped = Math.min(3, Math.max(0.25, Math.round(value * 100) / 100));
    if (Math.abs(clamped - globalDifficulty) < 1e-6) return;
    send(
      [{ type: 'setDifficulty', difficulty: clamped }],
      'تنظیم سختی بازی',
      'Adjust game difficulty',
    );
  }

  function addBrain(): void {
    if (!selected || ai) return;
    send(
      [{ type: 'addComponent', entity: selected.id, component: defaultAi() }],
      'افزودن مغز دشمن',
      'Add enemy brain',
    );
  }

  function addBoss(): void {
    if (!selected || boss) return;
    const phase: BossPhaseDto = {
      name: lang === 'fa' ? 'مرحلهٔ ۱' : 'Phase 1',
      hpRatio: 1,
      intervalTicks: 45,
      cards: [
        {
          trigger: { type: 'onUpdate' },
          action: defaultAction('playSound', selected.id),
        },
      ],
    };
    send(
      [
        {
          type: 'addComponent',
          entity: selected.id,
          component: { type: 'bossPattern', phases: [phase] } as ComponentDto,
        },
      ],
      'افزودن الگوی رئیس',
      'Add boss pattern',
    );
  }

  function updateAi(patch: Partial<EnemyAiDto>): void {
    if (!selected || !ai) return;
    send(
      [{ type: 'setEnemyAi', entity: selected.id, ai: { ...ai, ...patch } }],
      'تنظیم مغز دشمن',
      'Tune enemy brain',
    );
  }

  function setAiNumber(field: keyof EnemyAiDto, event: Event, min: number, max: number): void {
    const value = numbered(event);
    if (value === null) return;
    if (field === 'perceptionRadius') {
      updateAi({ perceptionRadius: Math.min(max, Math.max(min, value)) });
    } else if (field === 'speed') {
      updateAi({ speed: Math.min(max, Math.max(min, value)) });
    } else if (field === 'difficulty') {
      updateAi({ difficulty: Math.min(max, Math.max(min, value)) });
    } else if (field === 'attackRange') {
      updateAi({ attackRange: Math.min(max, Math.max(min, value)) });
    } else if (field === 'projectileSpeed') {
      updateAi({ projectileSpeed: Math.min(max, Math.max(min, value)) });
    }
  }

  function setCooldown(event: Event): void {
    const value = numbered(event);
    if (value === null) return;
    updateAi({ attackCooldownTicks: Math.min(600, Math.max(1, Math.round(value))) });
  }

  function setProjectile(event: Event): void {
    const raw = (event.currentTarget as HTMLSelectElement).value;
    updateAi({ projectile: raw === '' ? undefined : Number(raw) });
  }

  function clearWaypoints(): void {
    if (!selected || !ai) return;
    send(
      [{ type: 'setAiWaypoints', entity: selected.id, waypoints: [] }],
      'پاک کردن مسیر گشت',
      'Clear patrol path',
    );
  }

  function updateBoss(phases: BossPhaseDto[]): void {
    if (!selected || !boss) return;
    send(
      [{ type: 'setBossPattern', entity: selected.id, phases }],
      'ویرایش مراحل رئیس',
      'Edit boss phases',
    );
  }

  function phaseName(index: number, phase: BossPhaseDto, event: Event): void {
    if (!boss) return;
    const name = (event.currentTarget as HTMLInputElement).value.trim();
    if (!name || name.length > 60) return;
    updateBoss(boss.phases.map((item, i) => (i === index ? { ...phase, name } : item)));
  }

  function patchPhase(index: number, patch: Partial<BossPhaseDto>): void {
    if (!boss) return;
    updateBoss(boss.phases.map((phase, i) => (i === index ? { ...phase, ...patch } : phase)));
  }

  function setPhaseRatio(index: number, event: Event): void {
    const value = numbered(event);
    if (value === null) return;
    patchPhase(index, { hpRatio: Math.min(1, Math.max(0.05, value)) });
  }

  function setPhaseInterval(index: number, event: Event): void {
    const value = numbered(event);
    if (value === null) return;
    patchPhase(index, { intervalTicks: Math.min(1200, Math.max(2, Math.round(value))) });
  }

  function addPhase(): void {
    if (!boss || boss.phases.length >= 6) return;
    const last = boss.phases[boss.phases.length - 1];
    if (!last || last.hpRatio <= 0.06) return;
    const ratio = Math.max(0.05, Math.round(last.hpRatio * 50) / 100);
    const phase: BossPhaseDto = {
      name: lang === 'fa' ? `مرحلهٔ ${boss.phases.length + 1}` : `Phase ${boss.phases.length + 1}`,
      hpRatio: ratio,
      intervalTicks: 45,
      cards: [
        {
          trigger: { type: 'onUpdate' },
          action: defaultAction('playSound', selected?.id ?? 0),
        },
      ],
    };
    updateBoss([...boss.phases, phase]);
  }

  function removePhase(index: number): void {
    if (!boss || boss.phases.length <= 1) return;
    updateBoss(boss.phases.filter((_, i) => i !== index));
  }

  function updateCard(phaseIndex: number, cardIndex: number, next: BehaviourCardDto): void {
    if (!boss) return;
    const phase = boss.phases[phaseIndex];
    if (!phase) return;
    patchPhase(phaseIndex, {
      cards: phase.cards.map((card, i) => (i === cardIndex ? next : card)),
    });
  }

  function setCardAction(phaseIndex: number, cardIndex: number, type: BossActionType): void {
    if (!boss || !selected) return;
    updateCard(phaseIndex, cardIndex, {
      trigger: { type: 'onUpdate' },
      action: defaultAction(type, selected.id),
    });
  }

  function patchAction(
    phaseIndex: number,
    cardIndex: number,
    patch: Record<string, number | string>,
  ): void {
    if (!boss) return;
    const card = boss.phases[phaseIndex]?.cards[cardIndex];
    if (!card) return;
    updateCard(phaseIndex, cardIndex, {
      trigger: card.trigger,
      action: { ...card.action, ...patch } as BehaviourActionDto,
    });
  }

  function appendBossCard(phaseIndex: number): void {
    if (!boss || !selected) return;
    const phase = boss.phases[phaseIndex];
    if (!phase) return;
    updateBoss(
      boss.phases.map((item, i) =>
        i === phaseIndex
          ? {
              ...item,
              cards: [
                ...item.cards,
                {
                  trigger: { type: 'onUpdate' as const },
                  action: defaultAction('playSound', selected.id),
                },
              ],
            }
          : item,
      ),
    );
  }

  function removeBossCard(phaseIndex: number, cardIndex: number): void {
    if (!boss) return;
    const phase = boss.phases[phaseIndex];
    if (!phase) return;
    updateBoss(
      boss.phases.map((item, i) =>
        i === phaseIndex
          ? { ...item, cards: item.cards.filter((_, c) => c !== cardIndex) }
          : item,
      ),
    );
  }

  function actionNumber(
    phaseIndex: number,
    cardIndex: number,
    field: string,
    event: Event,
    min: number,
    max: number,
  ): void {
    const value = numbered(event);
    if (value === null) return;
    patchAction(phaseIndex, cardIndex, { [field]: Math.min(max, Math.max(min, value)) });
  }

  function actionEntity(phaseIndex: number, cardIndex: number, event: Event): void {
    const value = Number((event.currentTarget as HTMLSelectElement).value);
    if (!Number.isFinite(value)) return;
    patchAction(phaseIndex, cardIndex, { entity: value });
  }

  function actionClip(phaseIndex: number, cardIndex: number, event: Event): void {
    const clip = (event.currentTarget as HTMLInputElement).value.trim();
    if (!clip) return;
    patchAction(phaseIndex, cardIndex, { clip });
  }

  function actionSentence(type: BossActionType): string {
    return copy.actions[type];
  }

  function fill(template: string, values: Record<string, string | number>): string {
    return template.replace(/\{(\w+)\}/g, (_, key: string) =>
      key in values ? String(values[key]) : `{${key}}`,
    );
  }

  const waypointCount = $derived(ai?.waypoints?.length ?? 0);
</script>

<div class="enemy-panel" data-testid="enemy-panel">
  <section class="card global-card">
    <div class="row-head">
      <span class="field-label">{copy.globalDifficulty}</span>
      <span class="badge" data-testid="global-difficulty-value"
        >×{globalDifficulty.toFixed(2)}</span
      >
    </div>
    <input
      type="range"
      min="0.25"
      max="3"
      step="0.05"
      value={globalDifficulty}
      data-testid="global-difficulty"
      aria-label={copy.globalDifficulty}
      onchange={setGlobalDifficulty}
    />
    <p class="hint">{copy.difficultyHint}</p>
  </section>

  <section class="card">
    <h3>{copy.brainsTitle}</h3>
    {#if taggedEnemies.length === 0}
      <p class="hint">{copy.noEnemy}</p>
    {/if}
    <div class="enemy-list" data-testid="enemy-list">
      {#each enemyChips as chip (chip.entity.id)}
        <button
          type="button"
          class="enemy-chip {chip.entity.id === selectedEntityId ? 'active' : ''}"
          data-testid="enemy-chip-{chip.entity.id}"
          onclick={() => onSelectEntity(chip.entity.id)}
        >
          <span class="chip-name">{chip.entity.name}</span>
          <span class="chip-meta">
            {#if chip.ai}{copy.presets[chip.ai.preset]}{/if}
            {#if chip.ai && chip.boss} · {/if}
            {#if chip.boss}{copy.bossTitle}{/if}
          </span>
        </button>
      {/each}
    </div>
    {#if selected}
      <p class="selected-line" data-testid="enemy-selected">
        {fill(copy.selectedHint, { name: selected.name })}
      </p>
      <div class="add-row">
        {#if !ai}
          <button
            type="button"
            class="mini-btn primary"
            data-testid="add-enemy-brain"
            onclick={addBrain}
          >
            {copy.addBrain}
          </button>
        {/if}
        {#if !boss}
          <button type="button" class="mini-btn" data-testid="add-boss-pattern" onclick={addBoss}>
            {copy.addBoss}
          </button>
        {/if}
      </div>
    {:else}
      <p class="hint">{copy.noEnemy}</p>
    {/if}
  </section>

  {#if selected && ai}
    <section class="card">
      <h3>{copy.presetTitle}</h3>
      <p class="hint">{copy.presetHint}</p>
      <div class="preset-grid" data-testid="enemy-presets">
        {#each PRESETS as preset (preset)}
          <button
            type="button"
            class="preset-card {ai.preset === preset ? 'active' : ''}"
            data-testid="enemy-preset-{preset}"
            aria-pressed={ai.preset === preset}
            onclick={() => updateAi({ preset })}
          >
            <svg
              viewBox="0 0 24 24"
              width="18"
              height="18"
              fill="none"
              stroke="currentColor"
              stroke-width="1.8"
              stroke-linecap="round"
              stroke-linejoin="round"
              aria-hidden="true"
            >
              {#if preset === 'patrol'}
                <path d="M4 12a8 8 0 1 1 2.4 5.7" />
                <path d="M4 7v5h5" />
              {:else if preset === 'chase'}
                <circle cx="12" cy="12" r="7.5" />
                <circle cx="12" cy="12" r="2.5" />
                <path d="M12 4.5V2M12 22v-2.5M4.5 12H2M22 12h-2.5" />
              {:else if preset === 'flee'}
                <path d="M5 12h13" />
                <path d="M13 7l5 5-5 5" />
              {:else if preset === 'guard'}
                <path d="M12 3.5 19 6v5.5c0 4.4-3 7.6-7 9-4-1.4-7-4.6-7-9V6l7-2.5Z" />
              {:else if preset === 'shoot'}
                <path d="M4 12h9" />
                <circle cx="17" cy="12" r="2.5" />
                <path d="M9 8l3 4-3 4" />
              {:else}
                <path d="M4 17c2.5-5 5.5-8 8-8s5.5 3 8 8" />
                <path d="M9 6l3-2 3 2" />
              {/if}
            </svg>
            <span>{copy.presets[preset]}</span>
          </button>
        {/each}
      </div>
      <p class="sentence" data-testid="enemy-sentence">
        {fill(copy.sentences[ai.preset], {
          radius: Math.round(ai.perceptionRadius),
          speed: Math.round(ai.speed),
          range: Math.round(ai.attackRange),
          cooldown: ai.attackCooldownTicks,
        })}
      </p>
    </section>

    <section class="card">
      <h3>{copy.tuningTitle}</h3>
      <label class="field">
        <span>{copy.perception} <b>{Math.round(ai.perceptionRadius)}</b></span>
        <input
          type="range"
          min="0"
          max="800"
          step="10"
          value={ai.perceptionRadius}
          data-testid="ai-perception"
          onchange={(event) => setAiNumber('perceptionRadius', event, 0, 1600)}
        />
      </label>
      <label class="field">
        <span>{copy.speed} <b>{Math.round(ai.speed)}</b></span>
        <input
          type="range"
          min="0"
          max="400"
          step="5"
          value={ai.speed}
          data-testid="ai-speed"
          onchange={(event) => setAiNumber('speed', event, 0, 2000)}
        />
      </label>
      <label class="field">
        <span>{copy.enemyDifficulty} <b>×{ai.difficulty.toFixed(2)}</b></span>
        <input
          type="range"
          min="0.25"
          max="3"
          step="0.05"
          value={ai.difficulty}
          data-testid="ai-difficulty"
          onchange={(event) => setAiNumber('difficulty', event, 0.25, 3)}
        />
      </label>
      <div class="two-col">
        <label class="field">
          <span>{copy.attackRange}</span>
          <input
            type="number"
            min="0"
            max="800"
            value={ai.attackRange}
            data-testid="ai-attack-range"
            onchange={(event) => setAiNumber('attackRange', event, 0, 800)}
          />
        </label>
        <label class="field">
          <span>{copy.cooldown}</span>
          <input
            type="number"
            min="1"
            max="600"
            value={ai.attackCooldownTicks}
            data-testid="ai-cooldown"
            onchange={setCooldown}
          />
        </label>
      </div>
      <div class="two-col">
        <label class="field">
          <span>{copy.projectileSpeed}</span>
          <input
            type="number"
            min="0"
            max="4000"
            step="10"
            value={ai.projectileSpeed}
            data-testid="ai-projectile-speed"
            onchange={(event) => setAiNumber('projectileSpeed', event, 0, 4000)}
          />
        </label>
        <label class="field">
          <span>{copy.projectile}</span>
          <select
            value={ai.projectile ?? ''}
            data-testid="ai-projectile"
            onchange={setProjectile}
          >
            <option value="">{copy.none}</option>
            {#each allEntities as entity (entity.id)}
              <option value={entity.id}>{entity.name}</option>
            {/each}
          </select>
        </label>
      </div>
      <label class="check-row">
        <input
          type="checkbox"
          checked={ai.lineOfSight}
          data-testid="ai-line-of-sight"
          onchange={(event) =>
            updateAi({ lineOfSight: (event.currentTarget as HTMLInputElement).checked })}
        />
        <span>{copy.lineOfSight}</span>
      </label>
    </section>

    <section class="card">
      <div class="row-head">
        <h3>{copy.waypointsTitle}</h3>
        <span class="badge" data-testid="waypoint-count"
          >{fill(copy.waypointCount, { n: waypointCount })}</span
        >
      </div>
      <p class="hint">{waypointEditing ? copy.waypointHintCanvas : copy.waypointsHint}</p>
      <div class="add-row">
        <button
          type="button"
          class="mini-btn {waypointEditing ? 'primary' : ''}"
          data-testid="toggle-waypoint-editing"
          aria-pressed={waypointEditing}
          disabled={!inActiveScene}
          onclick={() => onWaypointEditing(!waypointEditing)}
        >
          {waypointEditing ? copy.waypointDone : copy.waypointEdit}
        </button>
        <button
          type="button"
          class="mini-btn"
          data-testid="clear-waypoints"
          disabled={waypointCount === 0 || !inActiveScene}
          onclick={clearWaypoints}
        >
          {copy.waypointClear}
        </button>
      </div>
      {#if waypointCount > 0}
        <ol class="waypoint-list" data-testid="waypoint-list">
          {#each ai.waypoints ?? [] as point, index (index)}
            <li>{Math.round(point.x)}, {Math.round(point.y)}</li>
          {/each}
        </ol>
      {/if}
    </section>
  {/if}

  {#if selected && boss}
    <section class="card">
      <h3>{copy.bossTitle}</h3>
      <p class="hint">{copy.bossHint}</p>
      <div class="phase-stack" data-testid="boss-phases">
        {#each boss.phases as phase, phaseIndex (phaseIndex)}
          <div class="phase-card" data-testid="boss-phase-{phaseIndex}">
            <div class="phase-head">
              <span class="phase-index">{phaseIndex + 1}</span>
              <input
                type="text"
                maxlength="60"
                value={phase.name}
                data-phase={phaseIndex}
                data-testid="boss-phase-name-{phaseIndex}"
                aria-label={copy.phaseName}
                onchange={(event) => phaseName(phaseIndex, phase, event)}
              />
              <button
                type="button"
                class="icon-x"
                title={copy.removePhase}
                data-testid="boss-phase-remove-{phaseIndex}"
                disabled={boss.phases.length <= 1}
                onclick={() => removePhase(phaseIndex)}
              >
                ×
              </button>
            </div>
            <div class="two-col">
              <label class="field">
                <span>{copy.phaseHp}</span>
                <input
                  type="number"
                  min="0.05"
                  max="1"
                  step="0.05"
                  value={phase.hpRatio}
                  data-testid="boss-phase-hp-{phaseIndex}"
                  onchange={(event) => setPhaseRatio(phaseIndex, event)}
                />
              </label>
              <label class="field">
                <span>{copy.phaseInterval}</span>
                <input
                  type="number"
                  min="2"
                  max="1200"
                  value={phase.intervalTicks}
                  data-testid="boss-phase-interval-{phaseIndex}"
                  onchange={(event) => setPhaseInterval(phaseIndex, event)}
                />
              </label>
            </div>
            <div class="boss-cards">
              {#each phase.cards as card, cardIndex (cardIndex)}
                <div class="boss-card" data-testid="boss-card-{phaseIndex}-{cardIndex}">
                  <div class="boss-card-head">
                    <span class="card-order"># {cardIndex + 1}</span>
                    <select
                      value={card.action.type}
                      data-testid="boss-card-action-{phaseIndex}-{cardIndex}"
                      aria-label={copy.action}
                      onchange={(event) =>
                        setCardAction(
                          phaseIndex,
                          cardIndex,
                          (event.currentTarget as HTMLSelectElement).value as BossActionType,
                        )}
                    >
                      {#each BOSS_ACTIONS as action (action)}
                        <option value={action}>{actionSentence(action)}</option>
                      {/each}
                    </select>
                    <button
                      type="button"
                      class="icon-x"
                      title={copy.removeCard}
                      data-testid="boss-card-remove-{phaseIndex}-{cardIndex}"
                      onclick={() => removeBossCard(phaseIndex, cardIndex)}
                    >
                      ×
                    </button>
                  </div>
                  <div class="card-fields">
                    {#if card.action.type === 'shootAtPlayer' || card.action.type === 'spawn'}
                      <label class="field">
                        <span>{copy.targetEntity}</span>
                        <select
                          value={card.action.entity}
                          data-testid="boss-card-entity-{phaseIndex}-{cardIndex}"
                          onchange={(event) => actionEntity(phaseIndex, cardIndex, event)}
                        >
                          {#each allEntities as entity (entity.id)}
                            <option value={entity.id}>{entity.name}</option>
                          {/each}
                        </select>
                      </label>
                    {/if}
                    {#if card.action.type === 'shootAtPlayer'}
                      <label class="field">
                        <span>{copy.speedValue}</span>
                        <input
                          type="number"
                          min="0"
                          max="4000"
                          value={card.action.speed}
                          data-testid="boss-card-speed-{phaseIndex}-{cardIndex}"
                          onchange={(event) =>
                            actionNumber(phaseIndex, cardIndex, 'speed', event, 0, 4000)}
                        />
                      </label>
                    {/if}
                    {#if card.action.type === 'spawn'}
                      <label class="field">
                        <span>{copy.spread}</span>
                        <input
                          type="number"
                          min="0"
                          max="400"
                          value={card.action.spread}
                          onchange={(event) =>
                            actionNumber(phaseIndex, cardIndex, 'spread', event, 0, 400)}
                        />
                      </label>
                    {/if}
                    {#if card.action.type === 'playSound'}
                      <label class="field">
                        <span>{copy.clip}</span>
                        <input
                          type="text"
                          maxlength="40"
                          value={card.action.clip}
                          data-testid="boss-card-clip-{phaseIndex}-{cardIndex}"
                          onchange={(event) => actionClip(phaseIndex, cardIndex, event)}
                        />
                      </label>
                      <label class="field">
                        <span>{copy.volume}</span>
                        <input
                          type="number"
                          min="0"
                          max="1"
                          step="0.05"
                          value={card.action.volume}
                          onchange={(event) =>
                            actionNumber(phaseIndex, cardIndex, 'volume', event, 0, 1)}
                        />
                      </label>
                    {/if}
                    {#if card.action.type === 'wait'}
                      <label class="field">
                        <span>{copy.seconds}</span>
                        <input
                          type="number"
                          min="0"
                          max="20"
                          step="0.05"
                          value={card.action.seconds}
                          data-testid="boss-card-seconds-{phaseIndex}-{cardIndex}"
                          onchange={(event) =>
                            actionNumber(phaseIndex, cardIndex, 'seconds', event, 0, 20)}
                        />
                      </label>
                    {/if}
                    {#if card.action.type === 'patrol' || card.action.type === 'chasePlayer'}
                      <label class="field">
                        <span>{copy.speedValue}</span>
                        <input
                          type="number"
                          min="0"
                          max="2000"
                          value={card.action.speed}
                          data-testid="boss-card-speed-{phaseIndex}-{cardIndex}"
                          onchange={(event) =>
                            actionNumber(phaseIndex, cardIndex, 'speed', event, 0, 2000)}
                        />
                      </label>
                    {/if}
                    {#if card.action.type === 'cameraShake'}
                      <label class="field">
                        <span>{copy.strength}</span>
                        <input
                          type="number"
                          min="0"
                          max="1"
                          step="0.05"
                          value={card.action.strength}
                          data-testid="boss-card-strength-{phaseIndex}-{cardIndex}"
                          onchange={(event) =>
                            actionNumber(phaseIndex, cardIndex, 'strength', event, 0, 1)}
                        />
                      </label>
                      <label class="field">
                        <span>{copy.duration}</span>
                        <input
                          type="number"
                          min="0"
                          max="5"
                          step="0.05"
                          value={card.action.duration}
                          data-testid="boss-card-duration-{phaseIndex}-{cardIndex}"
                          onchange={(event) =>
                            actionNumber(phaseIndex, cardIndex, 'duration', event, 0, 5)}
                        />
                      </label>
                    {/if}
                  </div>
                </div>
              {/each}
            </div>
            <button
              type="button"
              class="mini-btn"
              data-testid="boss-card-add-{phaseIndex}"
              onclick={() => appendBossCard(phaseIndex)}
            >
              + {copy.addBossCard}
            </button>
          </div>
        {/each}
      </div>
      <button
        type="button"
        class="mini-btn primary"
        data-testid="boss-phase-add"
        disabled={boss.phases.length >= 6 ||
          (boss.phases[boss.phases.length - 1]?.hpRatio ?? 0) <= 0.06}
        onclick={addPhase}
      >
        + {copy.addPhase}
      </button>
    </section>
  {/if}
</div>

<style>
  .enemy-panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
    font-size: 12px;
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid var(--border, #2a3348);
    background: rgb(255 255 255 / 0.025);
  }
  .global-card {
    background: linear-gradient(135deg, rgb(255 209 102 / 0.08), rgb(95 208 255 / 0.05));
  }
  h3 {
    margin: 0;
    font-size: 12.5px;
    font-weight: 700;
  }
  .row-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .field-label {
    color: var(--muted, #9aa9c4);
    font-size: 11px;
  }
  .badge {
    padding: 2px 7px;
    border-radius: 999px;
    background: rgb(255 209 102 / 0.16);
    color: #ffe3a3;
    font-size: 10.5px;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .hint {
    margin: 0;
    color: var(--muted, #9aa9c4);
    font-size: 10.5px;
    line-height: 1.55;
  }
  .selected-line {
    margin: 0;
    font-size: 11px;
    color: var(--text, #e8eefc);
  }
  .enemy-list {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .enemy-chip {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 1px;
    padding: 6px 8px;
    border-radius: 9px;
    border: 1px solid var(--border, #2a3348);
    background: rgb(255 255 255 / 0.03);
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .enemy-chip.active {
    border-color: #ffd166;
    background: rgb(255 209 102 / 0.12);
  }
  .chip-name {
    font-size: 11px;
    font-weight: 600;
  }
  .chip-meta {
    font-size: 9.5px;
    color: var(--muted, #9aa9c4);
  }
  .add-row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .mini-btn {
    flex: 1;
    min-width: 90px;
    padding: 6px 8px;
    border-radius: 9px;
    border: 1px solid var(--border, #2a3348);
    background: rgb(255 255 255 / 0.04);
    color: var(--text, #e8eefc);
    font: inherit;
    font-size: 10.5px;
    cursor: pointer;
  }
  .mini-btn:hover:not(:disabled) {
    border-color: #6c7ea3;
  }
  .mini-btn.primary {
    background: rgb(95 208 255 / 0.16);
    border-color: rgb(95 208 255 / 0.55);
    color: #d9f4ff;
    font-weight: 600;
  }
  .mini-btn:disabled,
  .icon-x:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  .preset-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 6px;
  }
  .preset-card {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 7px 4px;
    border-radius: 10px;
    border: 1px solid var(--border, #2a3348);
    background: rgb(255 255 255 / 0.03);
    color: var(--muted, #9aa9c4);
    font: inherit;
    font-size: 10.5px;
    cursor: pointer;
    transition:
      border-color 140ms ease-out,
      background 140ms ease-out,
      color 140ms ease-out;
  }
  .preset-card:hover {
    color: var(--text, #e8eefc);
    border-color: #5a6b8f;
  }
  .preset-card.active {
    border-color: #ffd166;
    background: rgb(255 209 102 / 0.14);
    color: #ffe3a3;
  }
  .sentence {
    margin: 0;
    padding: 7px 9px;
    border-radius: 9px;
    background: rgb(255 255 255 / 0.035);
    border-inline-start: 2px solid #ffd166;
    font-size: 10.5px;
    line-height: 1.6;
    color: var(--text, #e8eefc);
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: 10.5px;
    color: var(--muted, #9aa9c4);
    flex: 1;
    min-width: 0;
  }
  .field span {
    display: flex;
    justify-content: space-between;
    gap: 4px;
  }
  .field b {
    color: var(--text, #e8eefc);
    font-variant-numeric: tabular-nums;
  }
  .field input[type='number'],
  .field input[type='text'],
  .field select,
  .phase-head input,
  .boss-card-head select {
    width: 100%;
    box-sizing: border-box;
    padding: 5px 6px;
    border-radius: 8px;
    border: 1px solid var(--border, #2a3348);
    background: #0d1220;
    color: var(--text, #e8eefc);
    font: inherit;
    font-size: 10.5px;
  }
  .field input[type='range'] {
    width: 100%;
    accent-color: #ffd166;
  }
  .two-col {
    display: flex;
    gap: 6px;
  }
  .check-row {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 10.5px;
    color: var(--text, #e8eefc);
  }
  .check-row input {
    accent-color: #ffd166;
  }
  .waypoint-list {
    margin: 0;
    padding-inline-start: 18px;
    font-size: 10.5px;
    color: var(--muted, #9aa9c4);
    font-variant-numeric: tabular-nums;
  }
  .phase-stack {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .phase-card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px;
    border-radius: 10px;
    border: 1px solid var(--border, #2a3348);
    background: rgb(255 209 102 / 0.045);
  }
  .phase-head {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .phase-index {
    width: 18px;
    height: 18px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 999px;
    background: #ffd166;
    color: #221a04;
    font-size: 10px;
    font-weight: 800;
  }
  .phase-head input {
    flex: 1;
    min-width: 0;
  }
  .icon-x {
    width: 22px;
    height: 22px;
    flex: none;
    border-radius: 7px;
    border: 1px solid var(--border, #2a3348);
    background: transparent;
    color: var(--muted, #9aa9c4);
    font: inherit;
    cursor: pointer;
  }
  .icon-x:hover:not(:disabled) {
    color: #ff9b9b;
    border-color: #ff9b9b;
  }
  .boss-cards {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .boss-card {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 6px;
    border-radius: 8px;
    background: rgb(0 0 0 / 0.18);
    border-inline-start: 2px solid #5fd0ff;
  }
  .boss-card-head {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .card-order {
    font-size: 9.5px;
    color: var(--muted, #9aa9c4);
    font-variant-numeric: tabular-nums;
    flex: none;
  }
  .boss-card-head select {
    flex: 1;
    min-width: 0;
  }
  .card-fields {
    display: flex;
    gap: 5px;
    flex-wrap: wrap;
  }
</style>
