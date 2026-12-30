<script lang="ts">
  import { COPY, type Lang } from './i18n';
  import type {
    CommandDto,
    LevelMapDto,
    LevelMapNodeDto,
    PersistenceSettingsDto,
    ProjectDto,
  } from './bridge';
  import Icon from './Icon.svelte';

  interface Props {
    lang: Lang;
    project: ProjectDto;
    onApply: (commands: CommandDto[], labelFa: string, labelEn: string) => Promise<void>;
  }

  let { lang, project, onApply }: Props = $props();
  const s = $derived(COPY[lang].editor.storyUi.saveUi);
  const scenes = $derived(project.scenes);
  const numericVariables = $derived(
    project.variables.filter((variable) => variable.value.type === 'number'),
  );
  const DEFAULT_PERSISTENCE: PersistenceSettingsDto = {
    persistSceneState: true,
    persistQuestsInventory: true,
    autosaveCheckpoints: true,
    saveSlots: 3,
  };
  const persistence = $derived(project.persistence ?? DEFAULT_PERSISTENCE);
  const levelMap = $derived(project.levelMap ?? null);
  const usedScenes = $derived(new Set((levelMap?.nodes ?? []).map((node) => node.scene)));
  const availableScene = $derived(scenes.find((scene) => !usedScenes.has(scene.id)) ?? null);

  function send(commands: CommandDto[], labelFa: string, labelEn: string): void {
    void onApply(commands, labelFa, labelEn).catch(() => undefined);
  }

  function text(event: Event): string {
    return (event.currentTarget as HTMLInputElement | HTMLSelectElement).value;
  }

  function num(event: Event): number | null {
    const value = Number((event.currentTarget as HTMLInputElement | HTMLSelectElement).value);
    return Number.isFinite(value) ? value : null;
  }

  function patchPersistence(patch: Partial<PersistenceSettingsDto>): void {
    const next = { ...persistence, ...patch };
    if (next.saveSlots < 1 || next.saveSlots > 5) return;
    send(
      [{ type: 'setPersistence', settings: next }],
      'تنظیم ذخیرهٔ بازی',
      'Tune game save options',
    );
  }

  function sendMap(next: LevelMapDto | null, labelFa: string, labelEn: string): void {
    send([{ type: 'setLevelMap', levelMap: next }], labelFa, labelEn);
  }

  function defaultNode(sceneId: number): LevelMapNodeDto {
    const scene = scenes.find((item) => item.id === sceneId);
    return {
      scene: sceneId,
      titleFa: 'مرحله',
      titleEn: scene?.name ?? 'Level',
      unlockVariable: null,
      starsVariable: null,
    };
  }

  function createMap(): void {
    const first = scenes[0];
    if (!first) return;
    const nodes = scenes.map((scene, index) => {
      const node = defaultNode(scene.id);
      if (index === 0) return { ...node, titleFa: 'سطح ۱', titleEn: 'Level 1' };
      return {
        ...node,
        titleFa: `سطح ${index + 1}`,
        titleEn: `Level ${index + 1}`,
        unlockVariable: null,
      };
    });
    sendMap(
      { titleFa: 'نقشهٔ مراحل', titleEn: 'Level map', nodes },
      'ساختن نقشهٔ مراحل',
      'Create level map',
    );
  }

  function patchMap(patch: Partial<LevelMapDto>): void {
    if (!levelMap) return;
    sendMap({ ...levelMap, ...patch }, 'ویرایش نقشهٔ مراحل', 'Edit level map');
  }

  function patchNode(index: number, patch: Partial<LevelMapNodeDto>): void {
    if (!levelMap) return;
    const nodes = levelMap.nodes.map((node, i) => (i === index ? { ...node, ...patch } : node));
    patchMap({ nodes });
  }

  function addNode(): void {
    if (!levelMap || !availableScene) return;
    const node = defaultNode(availableScene.id);
    const index = levelMap.nodes.length;
    patchMap({
      nodes: [
        ...levelMap.nodes,
        {
          ...node,
          titleFa: `سطح ${index + 1}`,
          titleEn: `Level ${index + 1}`,
          unlockVariable:
            index > 0 ? (levelMap.nodes[index - 1]?.starsVariable ?? null) : null,
        },
      ],
    });
  }

  function removeNode(index: number): void {
    if (!levelMap) return;
    patchMap({ nodes: levelMap.nodes.filter((_, i) => i !== index) });
  }

  function sceneName(sceneId: number): string {
    return scenes.find((scene) => scene.id === sceneId)?.name ?? `#${sceneId}`;
  }
</script>

<div class="save-tab" data-testid="save-tab">
  <div class="card">
    <strong class="card-title">{s.slotsTitle}</strong>
    <p class="hint">{s.slotsHint}</p>
    <label class="toggle-row">
      <input
        type="checkbox"
        data-testid="persist-scene"
        checked={persistence.persistSceneState}
        onchange={(event) =>
          patchPersistence({ persistSceneState: (event.currentTarget as HTMLInputElement).checked })}
      />
      <span>
        <strong>{s.persistScene}</strong>
        <em>{s.persistSceneHint}</em>
      </span>
    </label>
    <label class="toggle-row">
      <input
        type="checkbox"
        data-testid="persist-story"
        checked={persistence.persistQuestsInventory}
        onchange={(event) =>
          patchPersistence({
            persistQuestsInventory: (event.currentTarget as HTMLInputElement).checked,
          })}
      />
      <span>
        <strong>{s.persistStory}</strong>
        <em>{s.persistStoryHint}</em>
      </span>
    </label>
    <label class="toggle-row">
      <input
        type="checkbox"
        data-testid="autosave-checkpoints"
        checked={persistence.autosaveCheckpoints}
        onchange={(event) =>
          patchPersistence({
            autosaveCheckpoints: (event.currentTarget as HTMLInputElement).checked,
          })}
      />
      <span>
        <strong>{s.autosave}</strong>
        <em>{s.autosaveHint}</em>
      </span>
    </label>
    <label class="field">
      <span>{s.saveSlots}</span>
      <input
        type="number"
        min="1"
        max="5"
        data-testid="save-slot-count"
        value={persistence.saveSlots}
        onchange={(event) => {
          const value = num(event);
          if (value !== null) patchPersistence({ saveSlots: Math.min(5, Math.max(1, value)) });
        }}
      />
      <small class="hint">{s.saveSlotsHint}</small>
    </label>
  </div>

  <div class="card">
    <strong class="card-title">{s.mapTitle}</strong>
    <p class="hint">{s.mapHint}</p>
    {#if !levelMap}
      <button
        type="button"
        class="btn primary"
        data-testid="map-create-btn"
        disabled={scenes.length === 0}
        onclick={createMap}
      >
        <Icon name="plus" size={14} /> {s.createMap}
      </button>
    {:else}
      <div class="row2">
        <label class="field">
          <span>{s.mapNameFa}</span>
          <input
            dir="rtl"
            data-testid="map-title-fa"
            value={levelMap.titleFa}
            onchange={(event) => patchMap({ titleFa: text(event) })}
          />
        </label>
        <label class="field">
          <span>{s.mapNameEn}</span>
          <input
            dir="ltr"
            data-testid="map-title-en"
            value={levelMap.titleEn}
            onchange={(event) => patchMap({ titleEn: text(event) })}
          />
        </label>
      </div>
      <div class="section-row">
        <strong>{s.nodesTitle}</strong>
        <button
          type="button"
          class="btn small"
          data-testid="map-add-node"
          disabled={!availableScene}
          onclick={addNode}
        >
          <Icon name="plus" size={13} /> {s.addNode}
        </button>
      </div>
      {#if levelMap.nodes.length === 0}
        <p class="empty">{s.mapEmpty}</p>
      {/if}
      {#each levelMap.nodes as node, index (node.scene)}
        <div class="node-card" data-testid="map-node-{index}">
          <div class="node-head">
            <span class="node-index">{index + 1}</span>
            <strong>{lang === 'fa' ? node.titleFa : node.titleEn}</strong>
            <button
              type="button"
              class="btn small ghost danger"
              data-testid="map-node-remove-{index}"
              aria-label={s.removeNode}
              onclick={() => removeNode(index)}
            >
              <Icon name="trash" size={12} />
            </button>
          </div>
          <label class="field">
            <span>{s.nodeScene}</span>
            <select
              data-testid="map-node-scene-{index}"
              value={node.scene}
              onchange={(event) => {
                const value = num(event);
                if (value === null) return;
                if (levelMap.nodes.some((other, i) => i !== index && other.scene === value)) return;
                patchNode(index, { scene: value });
              }}
            >
              {#each scenes as scene (scene.id)}
                <option value={scene.id} disabled={usedScenes.has(scene.id) && scene.id !== node.scene}>
                  {scene.name}
                </option>
              {/each}
            </select>
          </label>
          <div class="row2">
            <label class="field">
              <span>{s.nodeTitleFa}</span>
              <input
                dir="rtl"
                data-testid="map-node-title-fa-{index}"
                value={node.titleFa}
                onchange={(event) => patchNode(index, { titleFa: text(event) })}
              />
            </label>
            <label class="field">
              <span>{s.nodeTitleEn}</span>
              <input
                dir="ltr"
                data-testid="map-node-title-en-{index}"
                value={node.titleEn}
                onchange={(event) => patchNode(index, { titleEn: text(event) })}
              />
            </label>
          </div>
          <div class="row2">
            <label class="field">
              <span>{s.unlockVariable}</span>
              <select
                data-testid="map-node-unlock-{index}"
                value={node.unlockVariable ?? ''}
                onchange={(event) => {
                  const value = num(event);
                  patchNode(index, { unlockVariable: value });
                }}
              >
                <option value="">{s.unlockNone}</option>
                {#each numericVariables as variable (variable.id)}
                  <option value={variable.id}>{variable.name}</option>
                {/each}
              </select>
            </label>
            <label class="field">
              <span>{s.starsVariable}</span>
              <select
                data-testid="map-node-stars-{index}"
                value={node.starsVariable ?? ''}
                onchange={(event) => {
                  const value = num(event);
                  patchNode(index, { starsVariable: value });
                }}
              >
                <option value="">{s.starsNone}</option>
                {#each numericVariables as variable (variable.id)}
                  <option value={variable.id}>{variable.name}</option>
                {/each}
              </select>
            </label>
          </div>
        </div>
      {/each}

      <div class="map-preview" data-testid="map-preview">
        <strong class="card-title">{s.previewTitle}</strong>
        <div class="map-track">
          {#each levelMap.nodes as node, index (node.scene)}
            <div
              class="map-card {node.unlockVariable != null && index > 0 ? 'locked' : 'open'}"
              data-testid="map-preview-node-{index}"
              data-locked={node.unlockVariable != null && index > 0 ? 'true' : 'false'}
            >
              <span class="map-thumb">{sceneName(node.scene)}</span>
              <span class="map-name">{lang === 'fa' ? node.titleFa : node.titleEn}</span>
              <span class="map-stars" aria-label={s.previewStars}>
                {#each [0, 1, 2] as star (star)}
                  <span class="star {star === 0 ? 'on' : ''}"><Icon name="star" size={12} /></span>
                {/each}
              </span>
              {#if node.unlockVariable != null && index > 0}
                <span class="map-lock"><Icon name="lock" size={12} /> {s.previewLocked}</span>
              {/if}
            </div>
          {/each}
        </div>
      </div>
    {/if}
  </div>
</div>

<style>
  .save-tab {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .card {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: var(--surface-2);
  }

  .card-title {
    font-size: 12px;
  }

  .hint {
    margin: 0;
    color: var(--muted);
    font-size: 11px;
    line-height: 1.5;
  }

  .toggle-row {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    font-size: 11.5px;
    cursor: pointer;
  }

  .toggle-row input {
    margin-top: 2px;
    accent-color: var(--accent);
  }

  .toggle-row span {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .toggle-row em {
    color: var(--muted);
    font-style: normal;
    font-size: 10.5px;
    line-height: 1.45;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 11px;
  }

  .field input,
  .field select {
    width: 100%;
    padding: 6px 8px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font-size: 11.5px;
  }

  .row2 {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }

  .section-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    font-size: 11.5px;
  }

  .node-card {
    display: flex;
    flex-direction: column;
    gap: 7px;
    padding: 8px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: var(--surface);
  }

  .node-head {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 11.5px;
  }

  .node-head strong {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .node-index {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    border-radius: 6px;
    background: var(--surface-2);
    color: var(--muted);
    font-size: 10.5px;
  }

  .empty {
    margin: 0;
    color: var(--muted);
    font-size: 11px;
  }

  .map-preview {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 8px;
    border-radius: 10px;
    background: linear-gradient(160deg, rgba(77, 163, 255, 0.1), transparent 70%);
    border: 1px solid var(--border);
  }

  .map-track {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(92px, 1fr));
    gap: 8px;
  }

  .map-card {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 6px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: var(--surface);
    font-size: 10px;
  }

  .map-card.locked {
    opacity: 0.78;
  }

  .map-thumb {
    display: block;
    height: 34px;
    border-radius: 6px;
    background:
      linear-gradient(135deg, rgba(77, 163, 255, 0.35), rgba(30, 40, 60, 0.9));
    color: #eaf1ff;
    font-size: 9px;
    padding: 4px 5px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .map-name {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .map-stars {
    display: flex;
    gap: 2px;
    color: var(--muted);
  }

  .star.on {
    color: #ffd24a;
  }

  .map-lock {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    color: var(--muted);
  }
</style>
