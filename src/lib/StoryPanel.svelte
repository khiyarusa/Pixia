<script lang="ts">
  import { COPY, type ItemKindId, type Lang, type StoryTabId } from './i18n';
  import type {
    CommandDto,
    DialogueChoiceDto,
    DialogueConditionDto,
    DialogueDto,
    DialogueEffectDto,
    DialogueNodeDto,
    IdDto,
    ItemDefDto,
    NpcDto,
    ProjectDto,
    QuestDto,
    QuestStepDto,
  } from './bridge';
  import Icon from './Icon.svelte';
  import SaveTab from './SaveTab.svelte';

  interface Props {
    lang: Lang;
    project: ProjectDto;
    activeSceneId: number | null;
    selectedEntityId: number | null;
    onApply: (commands: CommandDto[], labelFa: string, labelEn: string) => Promise<void>;
  }

  let { lang, project, activeSceneId, selectedEntityId, onApply }: Props = $props();
  const t = $derived(COPY[lang].editor);
  const s = $derived(t.storyUi);
  const dialogues = $derived(project.dialogues ?? []);
  const quests = $derived(project.quests ?? []);
  const items = $derived(project.items ?? []);
  const numericVariables = $derived(
    project.variables.filter((variable) => variable.value.type === 'number'),
  );

  const TABS: readonly StoryTabId[] = ['dialogue', 'quests', 'inventory', 'save'];
  let tab = $state<StoryTabId>('dialogue');
  let selectedDialogueId = $state<number | null>(null);
  let selectedNodeId = $state<number | null>(null);
  let selectedQuestId = $state<number | null>(null);
  let selectedItemId = $state<number | null>(null);
  let previewNodeId = $state<number | null>(null);
  let previewChars = $state(0);
  let previewEnded = $state(false);

  const activeDialogue = $derived<DialogueDto | null>(
    dialogues.find((dialogue) => dialogue.id === selectedDialogueId) ?? dialogues[0] ?? null,
  );
  const activeNode = $derived<DialogueNodeDto | null>(
    activeDialogue?.nodes.find((node) => node.id === selectedNodeId) ??
      activeDialogue?.nodes.find((node) => node.id === activeDialogue.start) ??
      activeDialogue?.nodes[0] ??
      null,
  );
  const activeQuest = $derived<QuestDto | null>(
    quests.find((quest) => quest.id === selectedQuestId) ?? quests[0] ?? null,
  );
  const activeItem = $derived<ItemDefDto | null>(
    items.find((item) => item.id === selectedItemId) ?? items[0] ?? null,
  );
  const previewNode = $derived<DialogueNodeDto | null>(
    activeDialogue?.nodes.find((node) => node.id === previewNodeId) ??
      activeDialogue?.nodes.find((node) => node.id === activeDialogue.start) ??
      activeDialogue?.nodes[0] ??
      null,
  );
  const previewFullText = $derived(
    !previewNode ? '' : lang === 'fa' ? previewNode.textFa : previewNode.textEn,
  );
  const previewShown = $derived(previewFullText.slice(0, previewChars));
  const previewComplete = $derived(previewChars >= previewFullText.length);

  const activeScene = $derived(project.scenes.find((scene) => scene.id === activeSceneId) ?? null);
  const selectedEntity = $derived(
    activeScene?.entities.find((entity) => entity.id === selectedEntityId) ?? null,
  );
  const selectedNpc = $derived.by<NpcDto | null>(() => {
    const component = selectedEntity?.components.find((item) => item.type === 'npc');
    return component && component.type === 'npc' ? component : null;
  });

  const activeWarnings = $derived.by(() => {
    const dialogue = activeDialogue;
    if (!dialogue) return [] as string[];
    const ids = new Set(dialogue.nodes.map((node) => node.id));
    const reachable = new Set<number>();
    const stack: number[] = dialogue.start != null ? [dialogue.start] : [];
    while (stack.length > 0) {
      const current = stack.pop();
      if (current === undefined || !ids.has(current) || reachable.has(current)) continue;
      reachable.add(current);
      const node = dialogue.nodes.find((item) => item.id === current);
      if (!node) continue;
      if (node.next != null) stack.push(node.next);
      for (const choice of node.choices ?? []) {
        if (choice.next != null) stack.push(choice.next);
      }
    }
    const out: string[] = [];
    for (const node of dialogue.nodes) {
      if (!reachable.has(node.id)) {
        out.push(
          lang === 'fa'
            ? `گرهٔ ${node.speaker || node.id} از شروع قابل دسترسی نیست.`
            : `Node ${node.speaker || node.id} is unreachable from the start.`,
        );
      }
      if (node.next == null && (node.choices ?? []).length === 0) {
        out.push(
          lang === 'fa'
            ? `گرهٔ ${node.speaker || node.id} بن‌بست است.`
            : `Node ${node.speaker || node.id} is a dead end.`,
        );
      }
    }
    return out;
  });

  $effect(() => {
    if (selectedDialogueId != null && !dialogues.some((d) => d.id === selectedDialogueId)) {
      selectedDialogueId = dialogues[0]?.id ?? null;
    }
    if (selectedNodeId != null && !activeDialogue?.nodes.some((n) => n.id === selectedNodeId)) {
      selectedNodeId = activeNode?.id ?? null;
    }
  });

  $effect(() => {
    const full = previewFullText;
    const nodeKey = `${previewNode?.id ?? 0}:${activeDialogue?.id ?? 0}:${lang}`;
    void nodeKey;
    previewEnded = false;
    previewChars = 0;
    if (typeof window === 'undefined') {
      previewChars = full.length;
      return;
    }
    const timer = window.setInterval(() => {
      previewChars = Math.min(full.length, previewChars + 1);
      if (previewChars >= full.length) window.clearInterval(timer);
    }, 16);
    return () => window.clearInterval(timer);
  });

  function send(commands: CommandDto[], labelFa: string, labelEn: string): void {
    void onApply(commands, labelFa, labelEn).catch(() => undefined);
  }

  function num(event: Event): number | null {
    const value = Number((event.currentTarget as HTMLInputElement | HTMLSelectElement).value);
    return Number.isFinite(value) ? value : null;
  }

  function text(event: Event): string {
    return (event.currentTarget as HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement).value;
  }

  function saveDialogue(next: DialogueDto): void {
    send([{ type: 'setDialogue', dialogue: next }], 'ویرایش گفت‌وگو', 'Edit dialogue');
  }

  function saveQuest(next: QuestDto): void {
    send([{ type: 'setQuest', quest: next }], 'ویرایش مأموریت', 'Edit quest');
  }

  function saveItem(next: ItemDefDto): void {
    send([{ type: 'setItem', item: next }], 'ویرایش آیتم', 'Edit item');
  }

  function createDialogue(): void {
    const id = project.nextId;
    const nodeId = id + 1;
    const dialogue: DialogueDto = {
      id,
      name: lang === 'fa' ? `گفت‌وگوی ${dialogues.length + 1}` : `Dialogue ${dialogues.length + 1}`,
      start: nodeId,
      nodes: [
        {
          id: nodeId,
          speaker: lang === 'fa' ? 'راوی' : 'Narrator',
          textFa: 'سلام! این‌جا می‌تونی گفت‌وگو رو ادامه بدی.',
          textEn: 'Hello! Continue your story from here.',
          choices: [],
          next: null,
        },
      ],
    };
    send([{ type: 'addDialogue', dialogue }], 'ساختن گفت‌وگو', 'Create dialogue');
    selectedDialogueId = id;
    selectedNodeId = nodeId;
    previewNodeId = nodeId;
  }

  function deleteDialogue(): void {
    if (!activeDialogue) return;
    send(
      [{ type: 'removeDialogue', dialogue: activeDialogue }],
      'برداشتن گفت‌وگو',
      'Remove dialogue',
    );
    selectedDialogueId = null;
    selectedNodeId = null;
  }

  function patchDialogue(patch: Partial<DialogueDto>): void {
    if (!activeDialogue) return;
    saveDialogue({ ...activeDialogue, ...patch });
  }

  function patchNode(patch: Partial<DialogueNodeDto>): void {
    const dialogue = activeDialogue;
    const node = activeNode;
    if (!dialogue || !node) return;
    saveDialogue({
      ...dialogue,
      nodes: dialogue.nodes.map((item) => (item.id === node.id ? { ...item, ...patch } : item)),
    });
  }

  function addNode(): void {
    const dialogue = activeDialogue;
    if (!dialogue) return;
    const nodeId = project.nextId;
    const node: DialogueNodeDto = {
      id: nodeId,
      speaker: lang === 'fa' ? 'گوینده' : 'Speaker',
      textFa: 'متن تازه',
      textEn: 'New line',
      choices: [],
      next: null,
    };
    const nextDialogue: DialogueDto = {
      ...dialogue,
      start: dialogue.start ?? nodeId,
      nodes: [...dialogue.nodes, node],
    };
    saveDialogue(nextDialogue);
    selectedNodeId = nodeId;
  }

  function deleteNode(): void {
    const dialogue = activeDialogue;
    const node = activeNode;
    if (!dialogue || !node || dialogue.nodes.length <= 1) return;
    const remaining = dialogue.nodes
      .filter((item) => item.id !== node.id)
      .map((item) => ({
        ...item,
        next: item.next === node.id ? null : item.next,
        choices: (item.choices ?? []).map((choice) =>
          choice.next === node.id ? { ...choice, next: null } : choice,
        ),
      }));
    saveDialogue({
      ...dialogue,
      start: dialogue.start === node.id ? (remaining[0]?.id ?? null) : dialogue.start,
      nodes: remaining,
    });
    selectedNodeId = remaining[0]?.id ?? null;
    if (previewNodeId === node.id) previewNodeId = null;
  }

  function patchChoice(index: number, patch: Partial<DialogueChoiceDto>): void {
    const node = activeNode;
    if (!node) return;
    const choices = (node.choices ?? []).map((choice, i) =>
      i === index ? { ...choice, ...patch } : choice,
    );
    patchNode({ choices, next: null });
  }

  function addChoice(): void {
    const node = activeNode;
    if (!node) return;
    const choice: DialogueChoiceDto = {
      id: project.nextId,
      textFa: 'انتخاب تازه',
      textEn: 'New choice',
      next: null,
      condition: null,
      effects: [],
    };
    patchNode({ choices: [...(node.choices ?? []), choice], next: null });
  }

  function deleteChoice(index: number): void {
    const node = activeNode;
    if (!node) return;
    patchNode({ choices: (node.choices ?? []).filter((_, i) => i !== index) });
  }

  function setCondition(index: number, kind: string): void {
    const node = activeNode;
    const choice = node?.choices?.[index];
    if (!choice) return;
    if (kind === 'none') {
      patchChoice(index, { condition: null });
      return;
    }
    if (kind === 'variableAtLeast') {
      const variable = numericVariables[0]?.id ?? 0;
      patchChoice(index, { condition: { type: 'variableAtLeast', variable, atLeast: 1 } });
      return;
    }
    const item = items[0]?.id ?? 0;
    patchChoice(index, { condition: { type: 'hasItem', item, count: 1 } });
  }

  function patchCondition(index: number, patch: Partial<DialogueConditionDto>): void {
    const choice = activeNode?.choices?.[index];
    if (!choice?.condition) return;
    patchChoice(index, {
      condition: { ...choice.condition, ...patch } as DialogueConditionDto,
    });
  }

  function addEffect(index: number): void {
    const choice = activeNode?.choices?.[index];
    if (!choice) return;
    const effect: DialogueEffectDto =
      items[0] && quests[0]
        ? { type: 'giveItem', item: items[0].id, count: 1 }
        : { type: 'addVariable', variable: numericVariables[0]?.id ?? 0, amount: 1 };
    patchChoice(index, { effects: [...(choice.effects ?? []), effect] });
  }

  function setEffect(index: number, effectIndex: number, type: string): void {
    const choice = activeNode?.choices?.[index];
    if (!choice) return;
    let next: DialogueEffectDto;
    if (type === 'addVariable') {
      next = { type: 'addVariable', variable: numericVariables[0]?.id ?? 0, amount: 1 };
    } else if (type === 'setVariable') {
      next = { type: 'setVariable', variable: numericVariables[0]?.id ?? 0, value: 0 };
    } else if (type === 'giveItem') {
      next = { type: 'giveItem', item: items[0]?.id ?? 0, count: 1 };
    } else if (type === 'startQuest') {
      next = { type: 'startQuest', quest: quests[0]?.id ?? 0 };
    } else {
      next = { type: 'completeQuest', quest: quests[0]?.id ?? 0 };
    }
    patchChoice(index, {
      effects: (choice.effects ?? []).map((effect, i) => (i === effectIndex ? next : effect)),
    });
  }

  function patchEffect(index: number, effectIndex: number, patch: Partial<DialogueEffectDto>): void {
    const choice = activeNode?.choices?.[index];
    const effect = choice?.effects?.[effectIndex];
    if (!choice || !effect) return;
    patchChoice(index, {
      effects: (choice.effects ?? []).map((item, i) =>
        i === effectIndex ? ({ ...item, ...patch } as DialogueEffectDto) : item,
      ),
    });
  }

  function removeEffect(index: number, effectIndex: number): void {
    const choice = activeNode?.choices?.[index];
    if (!choice) return;
    patchChoice(index, {
      effects: (choice.effects ?? []).filter((_, i) => i !== effectIndex),
    });
  }

  function addNpc(): void {
    const entity = selectedEntity;
    const dialogue = dialogues[0];
    if (!entity || !dialogue) return;
    const npc: NpcDto = {
      type: 'npc',
      dialogue: dialogue.id,
      promptFa: 'صحبت کن',
      promptEn: 'Talk',
      range: 120,
    };
    send([{ type: 'addComponent', entity: entity.id, component: npc }], 'افزودن NPC', 'Add NPC');
  }

  function removeNpc(): void {
    const entity = selectedEntity;
    if (!entity) return;
    send(
      [{ type: 'removeComponent', entity: entity.id, kind: 'npc' }],
      'برداشتن NPC',
      'Remove NPC',
    );
  }

  function setNpc(patch: Partial<NpcDto>): void {
    const entity = selectedEntity;
    const npc = selectedNpc;
    if (!entity || !npc) return;
    send(
      [{ type: 'setNpc', entity: entity.id, npc: { ...npc, ...patch } }],
      'تنظیم NPC',
      'Tune NPC',
    );
  }

  function createQuest(): void {
    if (numericVariables.length === 0) return;
    const id = project.nextId;
    const variable = numericVariables[0]?.id ?? 0;
    const quest: QuestDto = {
      id,
      nameFa: lang === 'fa' ? `مأموریت ${quests.length + 1}` : `Quest ${quests.length + 1}`,
      nameEn: lang === 'fa' ? `Quest ${quests.length + 1}` : `Quest ${quests.length + 1}`,
      steps: [
        {
          textFa: 'قدم تازه',
          textEn: 'New step',
          variable,
          target: 1,
        },
      ],
      rewardVariable: variable,
      rewardAmount: 10,
      rewardItem: null,
      rewardItemCount: 1,
    };
    send([{ type: 'addQuest', quest }], 'ساختن مأموریت', 'Create quest');
    selectedQuestId = id;
  }

  function deleteQuest(): void {
    if (!activeQuest) return;
    send([{ type: 'removeQuest', quest: activeQuest }], 'برداشتن مأموریت', 'Remove quest');
    selectedQuestId = null;
  }

  function patchQuest(patch: Partial<QuestDto>): void {
    if (!activeQuest) return;
    saveQuest({ ...activeQuest, ...patch });
  }

  function patchStep(index: number, patch: Partial<QuestStepDto>): void {
    if (!activeQuest) return;
    patchQuest({
      steps: activeQuest.steps.map((step, i) => (i === index ? { ...step, ...patch } : step)),
    });
  }

  function addStep(): void {
    if (!activeQuest || numericVariables.length === 0) return;
    const step: QuestStepDto = {
      textFa: 'قدم تازه',
      textEn: 'New step',
      variable: numericVariables[0]?.id ?? 0,
      target: 1,
    };
    patchQuest({ steps: [...activeQuest.steps, step] });
  }

  function deleteStep(index: number): void {
    if (!activeQuest || activeQuest.steps.length <= 1) return;
    patchQuest({ steps: activeQuest.steps.filter((_, i) => i !== index) });
  }

  function createItem(): void {
    const id = project.nextId;
    const item: ItemDefDto = {
      id,
      nameFa: lang === 'fa' ? `آیتم ${items.length + 1}` : `Item ${items.length + 1}`,
      nameEn: lang === 'fa' ? `Item ${items.length + 1}` : `Item ${items.length + 1}`,
      descriptionFa: 'توضیح کوتاه',
      descriptionEn: 'Short description',
      kind: 'consumable',
      stackMax: 9,
      useVariable: numericVariables[0]?.id ?? null,
      useAmount: 1,
    };
    send([{ type: 'addItem', item }], 'ساختن آیتم', 'Create item');
    selectedItemId = id;
  }

  function deleteItem(): void {
    if (!activeItem) return;
    send([{ type: 'removeItem', item: activeItem }], 'برداشتن آیتم', 'Remove item');
    selectedItemId = null;
  }

  function patchItem(patch: Partial<ItemDefDto>): void {
    if (!activeItem) return;
    saveItem({ ...activeItem, ...patch });
  }

  function itemIcon(kind: string): 'potion' | 'sword' | 'key' {
    if (kind === 'equip') return 'sword';
    if (kind === 'key') return 'key';
    return 'potion';
  }

  function nodeLabel(node: DialogueNodeDto): string {
    return `${node.speaker || '#' + node.id} — ${
      (lang === 'fa' ? node.textFa : node.textEn).slice(0, 26) || '#'
    }`;
  }
</script>

<section class="story-panel" data-testid="story-panel" dir={lang === 'fa' ? 'rtl' : 'ltr'}>
  <div class="story-head">
    <h3>{s.title}</h3>
    <p>{s.subtitle}</p>
  </div>

  <div class="tabs" role="tablist">
    {#each TABS as id (id)}
      <button
        type="button"
        role="tab"
        class="tab {tab === id ? 'active' : ''}"
        aria-selected={tab === id}
        data-testid="story-tab-{id}"
        onclick={() => {
          tab = id;
        }}
      >
        {s.tabs[id]}
      </button>
    {/each}
  </div>

  {#if tab === 'dialogue'}
    <div class="card npc-card">
      <strong class="card-title">{s.npcTitle}</strong>
      <p class="hint">{s.npcHint}</p>
      {#if !selectedEntity}
        <p class="empty">{s.npcNoEntity}</p>
      {:else if !selectedNpc}
        <button
          type="button"
          class="btn primary"
          data-testid="add-npc-btn"
          disabled={dialogues.length === 0}
          onclick={addNpc}
        >
          <Icon name="plus" size={14} /> {s.npcAdd}
        </button>
      {:else}
        <div class="npc-status" data-testid="npc-attached">
          <span>{s.npcAttached}</span>
          <strong>{selectedEntity.name}</strong>
        </div>
        <label class="field">
          <span>{s.npcDialogue}</span>
          <select
            data-testid="npc-dialogue"
            value={selectedNpc.dialogue}
            onchange={(event) => {
              const value = num(event);
              if (value !== null) setNpc({ dialogue: value });
            }}
          >
            {#each dialogues as dialogue (dialogue.id)}
              <option value={dialogue.id}>{dialogue.name}</option>
            {/each}
          </select>
        </label>
        <div class="row2">
          <label class="field">
            <span>{s.npcPromptFa}</span>
            <input
              data-testid="npc-prompt-fa"
              dir="rtl"
              value={selectedNpc.promptFa}
              onchange={(event) => setNpc({ promptFa: text(event) })}
            />
          </label>
          <label class="field">
            <span>{s.npcPromptEn}</span>
            <input
              data-testid="npc-prompt-en"
              dir="ltr"
              value={selectedNpc.promptEn}
              onchange={(event) => setNpc({ promptEn: text(event) })}
            />
          </label>
        </div>
        <label class="field">
          <span>{s.npcRange}</span>
          <input
            type="number"
            min="8"
            max="512"
            value={selectedNpc.range}
            onchange={(event) => {
              const value = num(event);
              if (value !== null) setNpc({ range: Math.min(512, Math.max(8, value)) });
            }}
          />
        </label>
        <button type="button" class="btn ghost" data-testid="remove-npc-btn" onclick={removeNpc}>
          {s.npcRemove}
        </button>
      {/if}
    </div>

    <div class="section-row">
      <strong>{s.tabs.dialogue}</strong>
      <button
        type="button"
        class="btn primary"
        data-testid="new-dialogue-btn"
        onclick={createDialogue}
      >
        <Icon name="plus" size={14} /> {s.newDialogue}
      </button>
    </div>

    {#if dialogues.length > 0}
      <div class="chips">
        {#each dialogues as dialogue (dialogue.id)}
          <button
            type="button"
            class="chip {activeDialogue?.id === dialogue.id ? 'active' : ''}"
            data-testid="dialogue-chip-{dialogue.id}"
            onclick={() => {
              selectedDialogueId = dialogue.id;
              selectedNodeId = dialogue.nodes.find((node) => node.id === dialogue.start)?.id ?? null;
              previewNodeId = null;
            }}
          >
            {dialogue.name}
          </button>
        {/each}
      </div>
    {/if}

    {#if activeDialogue}
      <div class="card" data-testid="dialogue-editor">
        <div class="row2">
          <label class="field">
            <span>{s.dialogueName}</span>
            <input
              data-testid="dialogue-name"
              value={activeDialogue.name}
              onchange={(event) => patchDialogue({ name: text(event) })}
            />
          </label>
          <label class="field">
            <span>{s.startNode}</span>
            <select
              data-testid="dialogue-start"
              value={activeDialogue.start ?? ''}
              onchange={(event) => {
                const value = num(event);
                if (value !== null) patchDialogue({ start: value });
              }}
            >
              {#each activeDialogue.nodes as node (node.id)}
                <option value={node.id}>{nodeLabel(node)}</option>
              {/each}
            </select>
          </label>
        </div>
        <div class="section-row">
          <strong>{s.addNode}</strong>
          <div class="inline-actions">
            <button
              type="button"
              class="btn small"
              data-testid="add-node-btn"
              onclick={addNode}
            >
              <Icon name="plus" size={13} /> {s.addNode}
            </button>
            <button
              type="button"
              class="btn small ghost"
              data-testid="delete-node-btn"
              disabled={activeDialogue.nodes.length <= 1}
              onclick={deleteNode}
            >
              {s.deleteNode}
            </button>
            <button
              type="button"
              class="btn small ghost danger"
              data-testid="delete-dialogue-btn"
              onclick={deleteDialogue}
            >
              <Icon name="trash" size={13} />
            </button>
          </div>
        </div>
        <div class="node-tabs">
          {#each activeDialogue.nodes as node (node.id)}
            <button
              type="button"
              class="node-chip {activeNode?.id === node.id ? 'active' : ''}"
              data-testid="dialogue-node-{node.id}"
              onclick={() => {
                selectedNodeId = node.id;
                previewNodeId = node.id;
              }}
            >
              {node.speaker || `#${node.id}`}
            </button>
          {/each}
        </div>
        {#if activeNode}
          <label class="field">
            <span>{s.speaker}</span>
            <input
              data-testid="node-speaker"
              value={activeNode.speaker ?? ''}
              onchange={(event) => patchNode({ speaker: text(event) })}
            />
          </label>
          <label class="field">
            <span>{s.textFa}</span>
            <textarea
              data-testid="node-text-fa"
              dir="rtl"
              rows="2"
              value={activeNode.textFa}
              onchange={(event) => patchNode({ textFa: text(event) })}
            ></textarea>
          </label>
          <label class="field">
            <span>{s.textEn}</span>
            <textarea
              data-testid="node-text-en"
              dir="ltr"
              rows="2"
              value={activeNode.textEn}
              onchange={(event) => patchNode({ textEn: text(event) })}
            ></textarea>
          </label>
          <label class="field">
            <span>{s.nextNode}</span>
            <select
              data-testid="node-next"
              value={activeNode.next ?? ''}
              onchange={(event) => {
                const value = num(event);
                patchNode({ next: value, choices: value !== null ? [] : (activeNode.choices ?? []) });
              }}
            >
              <option value="">{s.noNext}</option>
              {#each activeDialogue.nodes.filter((node) => node.id !== activeNode.id) as node (node.id)}
                <option value={node.id}>{nodeLabel(node)}</option>
              {/each}
            </select>
          </label>
          <div class="section-row">
            <strong>{s.choices}</strong>
            <button type="button" class="btn small" data-testid="add-choice-btn" onclick={addChoice}>
              <Icon name="plus" size={13} /> {s.addChoice}
            </button>
          </div>
          {#if (activeNode.choices ?? []).length === 0}
            <p class="empty">{s.noNext}</p>
          {/if}
          {#each activeNode.choices ?? [] as choice, index (choice.id)}
            <div class="choice-card" data-testid="choice-card-{index}">
              <div class="choice-head">
                <span>#{index + 1}</span>
                <button
                  type="button"
                  class="btn small ghost danger"
                  data-testid="delete-choice-{index}"
                  onclick={() => deleteChoice(index)}
                >
                  <Icon name="trash" size={12} />
                </button>
              </div>
              <div class="row2">
                <label class="field">
                  <span>{s.choiceFa}</span>
                  <input
                    data-testid="choice-fa-{index}"
                    dir="rtl"
                    value={choice.textFa}
                    onchange={(event) => patchChoice(index, { textFa: text(event) })}
                  />
                </label>
                <label class="field">
                  <span>{s.choiceEn}</span>
                  <input
                    data-testid="choice-en-{index}"
                    dir="ltr"
                    value={choice.textEn}
                    onchange={(event) => patchChoice(index, { textEn: text(event) })}
                  />
                </label>
              </div>
              <label class="field">
                <span>{s.nextNode}</span>
                <select
                  data-testid="choice-next-{index}"
                  value={choice.next ?? ''}
                  onchange={(event) => {
                    const value = num(event);
                    patchChoice(index, { next: value });
                  }}
                >
                  <option value="">{s.noNext}</option>
                  {#each activeDialogue.nodes as node (node.id)}
                    <option value={node.id}>{nodeLabel(node)}</option>
                  {/each}
                </select>
              </label>
              <label class="field">
                <span>{s.condition}</span>
                <select
                  data-testid="choice-condition-{index}"
                  value={choice.condition?.type ?? 'none'}
                  onchange={(event) => setCondition(index, text(event))}
                >
                  <option value="none">{s.conditionNone}</option>
                  <option value="variableAtLeast">{s.conditionVariable}</option>
                  <option value="hasItem">{s.conditionItem}</option>
                </select>
              </label>
              {#if choice.condition?.type === 'variableAtLeast'}
                <div class="row2">
                  <label class="field">
                    <span>{s.conditionVariable}</span>
                    <select
                      data-testid="choice-cond-var-{index}"
                      value={choice.condition.variable}
                      onchange={(event) => {
                        const value = num(event);
                        if (value !== null) patchCondition(index, { variable: value });
                      }}
                    >
                      {#each numericVariables as variable (variable.id)}
                        <option value={variable.id}>{variable.name}</option>
                      {/each}
                    </select>
                  </label>
                  <label class="field">
                    <span>{s.conditionThreshold}</span>
                    <input
                      type="number"
                      value={choice.condition.atLeast}
                      onchange={(event) => {
                        const value = num(event);
                        if (value !== null) patchCondition(index, { atLeast: value });
                      }}
                    />
                  </label>
                </div>
              {:else if choice.condition?.type === 'hasItem'}
                <div class="row2">
                  <label class="field">
                    <span>{s.conditionItem}</span>
                    <select
                      value={choice.condition.item}
                      onchange={(event) => {
                        const value = num(event);
                        if (value !== null) patchCondition(index, { item: value });
                      }}
                    >
                      {#each items as item (item.id)}
                        <option value={item.id}>{lang === 'fa' ? item.nameFa : item.nameEn}</option>
                      {/each}
                    </select>
                  </label>
                  <label class="field">
                    <span>{s.conditionCount}</span>
                    <input
                      type="number"
                      min="1"
                      value={choice.condition.count}
                      onchange={(event) => {
                        const value = num(event);
                        if (value !== null) patchCondition(index, { count: Math.max(1, value) });
                      }}
                    />
                  </label>
                </div>
              {/if}
              <div class="section-row">
                <span class="mini-title">{s.effects}</span>
                <button
                  type="button"
                  class="btn small"
                  onclick={() => addEffect(index)}
                >
                  <Icon name="plus" size={12} /> {s.addEffect}
                </button>
              </div>
              {#each choice.effects ?? [] as effect, effectIndex (effectIndex)}
                <div class="effect-row">
                  <select
                    aria-label={s.effects}
                    value={effect.type}
                    onchange={(event) => setEffect(index, effectIndex, text(event))}
                  >
                    <option value="addVariable">{s.effectAddVariable}</option>
                    <option value="setVariable">{s.effectSetVariable}</option>
                    <option value="giveItem">{s.effectGiveItem}</option>
                    <option value="startQuest">{s.effectStartQuest}</option>
                    <option value="completeQuest">{s.effectCompleteQuest}</option>
                  </select>
                  {#if effect.type === 'addVariable'}
                    <select
                      value={effect.variable}
                      onchange={(event) => {
                        const value = num(event);
                        if (value !== null) patchEffect(index, effectIndex, { variable: value });
                      }}
                    >
                      {#each numericVariables as variable (variable.id)}
                        <option value={variable.id}>{variable.name}</option>
                      {/each}
                    </select>
                    <input
                      type="number"
                      value={effect.amount}
                      onchange={(event) => {
                        const value = num(event);
                        if (value !== null) patchEffect(index, effectIndex, { amount: value });
                      }}
                    />
                  {:else if effect.type === 'setVariable'}
                    <select
                      value={effect.variable}
                      onchange={(event) => {
                        const value = num(event);
                        if (value !== null) patchEffect(index, effectIndex, { variable: value });
                      }}
                    >
                      {#each numericVariables as variable (variable.id)}
                        <option value={variable.id}>{variable.name}</option>
                      {/each}
                    </select>
                    <input
                      type="number"
                      value={effect.value}
                      onchange={(event) => {
                        const value = num(event);
                        if (value !== null) patchEffect(index, effectIndex, { value });
                      }}
                    />
                  {:else if effect.type === 'giveItem'}
                    <select
                      value={effect.item}
                      onchange={(event) => {
                        const value = num(event);
                        if (value !== null) patchEffect(index, effectIndex, { item: value });
                      }}
                    >
                      {#each items as item (item.id)}
                        <option value={item.id}>{lang === 'fa' ? item.nameFa : item.nameEn}</option>
                      {/each}
                    </select>
                    <input
                      type="number"
                      min="1"
                      value={effect.count}
                      onchange={(event) => {
                        const value = num(event);
                        if (value !== null) {
                          patchEffect(index, effectIndex, { count: Math.max(1, value) });
                        }
                      }}
                    />
                  {:else}
                    <select
                      value={effect.quest}
                      onchange={(event) => {
                        const value = num(event);
                        if (value !== null) patchEffect(index, effectIndex, { quest: value });
                      }}
                    >
                      {#each quests as quest (quest.id)}
                        <option value={quest.id}>{lang === 'fa' ? quest.nameFa : quest.nameEn}</option>
                      {/each}
                    </select>
                  {/if}
                  <button
                    type="button"
                    class="btn small ghost danger"
                    onclick={() => removeEffect(index, effectIndex)}
                  >
                    <Icon name="trash" size={12} />
                  </button>
                </div>
              {/each}
            </div>
          {/each}
        {/if}
      </div>

      <div class="card preview-card" data-testid="dialogue-preview" data-preview-node={previewNode?.id ?? 0}>
        <div class="section-row">
          <strong>{s.previewTitle}</strong>
          <button
            type="button"
            class="btn small ghost"
            data-testid="preview-restart"
            onclick={() => {
              previewNodeId = activeDialogue.start ?? activeDialogue.nodes[0]?.id ?? null;
              previewEnded = false;
            }}
          >
            {s.previewRestart}
          </button>
        </div>
        <p class="hint">{s.previewHint}</p>
        {#if previewNode && !previewEnded}
          <div class="preview-bubble" dir={lang === 'fa' ? 'rtl' : 'ltr'}>
            <span class="speaker">{previewNode.speaker}</span>
            <p data-testid="preview-text" data-typed-complete={previewComplete ? 'true' : 'false'}>
              {previewShown}
            </p>
            {#if previewComplete}
              {#if (previewNode.choices ?? []).length > 0}
                <div class="preview-choices">
                  {#each previewNode.choices ?? [] as choice, index (choice.id)}
                    <button
                      type="button"
                      class="preview-choice"
                      data-testid="preview-choice-{index}"
                      onclick={() => {
                        if (choice.next == null) {
                          previewEnded = true;
                        } else {
                          previewNodeId = choice.next;
                        }
                      }}
                    >
                      {lang === 'fa' ? choice.textFa : choice.textEn}
                    </button>
                  {/each}
                </div>
              {:else if previewNode.next != null}
                <button
                  type="button"
                  class="btn small primary"
                  data-testid="preview-next"
                  onclick={() => {
                    previewNodeId = previewNode?.next ?? null;
                  }}
                >
                  {s.runtimeDialogueNext}
                </button>
              {:else}
                <button
                  type="button"
                  class="btn small ghost"
                  data-testid="preview-next"
                  onclick={() => {
                    previewEnded = true;
                  }}
                >
                  {s.previewDoneLabel}
                </button>
              {/if}
            {/if}
          </div>
        {:else if previewEnded}
          <p class="empty">{s.previewDoneLabel}</p>
        {/if}
      </div>

      <div class="card warnings-card" data-testid="dialogue-warnings">
        <strong class="card-title">{s.warningsTitle}</strong>
        {#if activeWarnings.length === 0}
          <p class="ok">{s.noWarnings}</p>
        {:else}
          <ul>
            {#each activeWarnings as warning (warning)}
              <li>{warning}</li>
            {/each}
          </ul>
        {/if}
      </div>
    {:else}
      <p class="empty">{s.newDialogue}</p>
    {/if}
  {:else if tab === 'quests'}
    <div class="card">
      <strong class="card-title">{s.questsTitle}</strong>
      <p class="hint">{s.questsHint}</p>
      <button
        type="button"
        class="btn primary"
        data-testid="new-quest-btn"
        disabled={numericVariables.length === 0}
        onclick={createQuest}
      >
        <Icon name="plus" size={14} /> {s.newQuest}
      </button>
    </div>
    {#if quests.length > 0}
      <div class="chips">
        {#each quests as quest (quest.id)}
          <button
            type="button"
            class="chip {activeQuest?.id === quest.id ? 'active' : ''}"
            data-testid="quest-chip-{quest.id}"
            onclick={() => {
              selectedQuestId = quest.id;
            }}
          >
            {lang === 'fa' ? quest.nameFa : quest.nameEn}
          </button>
        {/each}
      </div>
    {:else}
      <p class="empty">{s.questEmpty}</p>
    {/if}
    {#if activeQuest}
      <div class="card" data-testid="quest-editor">
        <div class="row2">
          <label class="field">
            <span>{s.questNameFa}</span>
            <input
              dir="rtl"
              data-testid="quest-name-fa"
              value={activeQuest.nameFa}
              onchange={(event) => patchQuest({ nameFa: text(event) })}
            />
          </label>
          <label class="field">
            <span>{s.questNameEn}</span>
            <input
              dir="ltr"
              data-testid="quest-name-en"
              value={activeQuest.nameEn}
              onchange={(event) => patchQuest({ nameEn: text(event) })}
            />
          </label>
        </div>
        <div class="section-row">
          <strong>{s.stepsTitle}</strong>
          <button type="button" class="btn small" data-testid="add-step-btn" onclick={addStep}>
            <Icon name="plus" size={13} /> {s.addStep}
          </button>
        </div>
        {#each activeQuest.steps as step, index (index)}
          <div class="choice-card" data-testid="quest-step-{index}">
            <div class="choice-head">
              <span>#{index + 1}</span>
              <button
                type="button"
                class="btn small ghost danger"
                disabled={activeQuest.steps.length <= 1}
                onclick={() => deleteStep(index)}
              >
                <Icon name="trash" size={12} />
              </button>
            </div>
            <label class="field">
              <span>{s.stepFa}</span>
              <input
                dir="rtl"
                value={step.textFa}
                onchange={(event) => patchStep(index, { textFa: text(event) })}
              />
            </label>
            <label class="field">
              <span>{s.stepEn}</span>
              <input
                dir="ltr"
                value={step.textEn}
                onchange={(event) => patchStep(index, { textEn: text(event) })}
              />
            </label>
            <div class="row2">
              <label class="field">
                <span>{s.stepVariable}</span>
                <select
                  value={step.variable}
                  onchange={(event) => {
                    const value = num(event);
                    if (value !== null) patchStep(index, { variable: value });
                  }}
                >
                  {#each numericVariables as variable (variable.id)}
                    <option value={variable.id}>{variable.name}</option>
                  {/each}
                </select>
              </label>
              <label class="field">
                <span>{s.stepTarget}</span>
                <input
                  type="number"
                  min="0.01"
                  value={step.target}
                  onchange={(event) => {
                    const value = num(event);
                    if (value !== null && value > 0) patchStep(index, { target: value });
                  }}
                />
              </label>
            </div>
          </div>
        {/each}
        <div class="section-row">
          <strong>{s.rewardTitle}</strong>
        </div>
        <div class="row2">
          <label class="field">
            <span>{s.rewardVariable}</span>
            <select
              data-testid="quest-reward-var"
              value={activeQuest.rewardVariable}
              onchange={(event) => {
                const value = num(event);
                if (value !== null) patchQuest({ rewardVariable: value });
              }}
            >
              {#each numericVariables as variable (variable.id)}
                <option value={variable.id}>{variable.name}</option>
              {/each}
            </select>
          </label>
          <label class="field">
            <span>{s.rewardAmount}</span>
            <input
              type="number"
              value={activeQuest.rewardAmount ?? 1}
              onchange={(event) => {
                const value = num(event);
                if (value !== null) patchQuest({ rewardAmount: value });
              }}
            />
          </label>
        </div>
        <div class="row2">
          <label class="field">
            <span>{s.rewardItem}</span>
            <select
              value={activeQuest.rewardItem ?? ''}
              onchange={(event) => {
                const value = num(event);
                patchQuest({ rewardItem: value, rewardItemCount: value === null ? 1 : activeQuest.rewardItemCount ?? 1 });
              }}
            >
              <option value="">{s.rewardItemNone}</option>
              {#each items as item (item.id)}
                <option value={item.id}>{lang === 'fa' ? item.nameFa : item.nameEn}</option>
              {/each}
            </select>
          </label>
          <label class="field">
            <span>{s.rewardItemCount}</span>
            <input
              type="number"
              min="1"
              value={activeQuest.rewardItemCount ?? 1}
              onchange={(event) => {
                const value = num(event);
                if (value !== null) patchQuest({ rewardItemCount: Math.max(1, value) });
              }}
            />
          </label>
        </div>
        <button
          type="button"
          class="btn ghost danger"
          data-testid="delete-quest-btn"
          onclick={deleteQuest}
        >
          <Icon name="trash" size={13} /> {s.deleteQuest}
        </button>
      </div>
    {/if}
  {:else if tab === 'inventory'}
    <div class="card">
      <strong class="card-title">{s.inventoryTitle}</strong>
      <p class="hint">{s.inventoryHint}</p>
      <button type="button" class="btn primary" data-testid="new-item-btn" onclick={createItem}>
        <Icon name="plus" size={14} /> {s.newItem}
      </button>
    </div>
    {#if items.length > 0}
      <div class="chips">
        {#each items as item (item.id)}
          <button
            type="button"
            class="chip {activeItem?.id === item.id ? 'active' : ''}"
            data-testid="item-chip-{item.id}"
            onclick={() => {
              selectedItemId = item.id;
            }}
          >
            {lang === 'fa' ? item.nameFa : item.nameEn}
          </button>
        {/each}
      </div>
    {:else}
      <p class="empty">{s.itemEmpty}</p>
    {/if}
    {#if activeItem}
      <div class="card" data-testid="item-editor">
        <div class="row2">
          <label class="field">
            <span>{s.itemNameFa}</span>
            <input
              dir="rtl"
              data-testid="item-name-fa"
              value={activeItem.nameFa}
              onchange={(event) => patchItem({ nameFa: text(event) })}
            />
          </label>
          <label class="field">
            <span>{s.itemNameEn}</span>
            <input
              dir="ltr"
              data-testid="item-name-en"
              value={activeItem.nameEn}
              onchange={(event) => patchItem({ nameEn: text(event) })}
            />
          </label>
        </div>
        <div class="row2">
          <label class="field">
            <span>{s.itemDescFa}</span>
            <input
              dir="rtl"
              value={activeItem.descriptionFa ?? ''}
              onchange={(event) => patchItem({ descriptionFa: text(event) })}
            />
          </label>
          <label class="field">
            <span>{s.itemDescEn}</span>
            <input
              dir="ltr"
              value={activeItem.descriptionEn ?? ''}
              onchange={(event) => patchItem({ descriptionEn: text(event) })}
            />
          </label>
        </div>
        <div class="row2">
          <label class="field">
            <span>{s.itemKind}</span>
            <select
              data-testid="item-kind"
              value={activeItem.kind ?? 'consumable'}
              onchange={(event) => patchItem({ kind: text(event) as ItemKindId })}
            >
              <option value="consumable">{s.kinds.consumable}</option>
              <option value="equip">{s.kinds.equip}</option>
              <option value="key">{s.kinds.key}</option>
            </select>
          </label>
          <label class="field">
            <span>{s.itemStack}</span>
            <input
              type="number"
              min="1"
              max="999"
              value={activeItem.stackMax ?? 9}
              onchange={(event) => {
                const value = num(event);
                if (value !== null) patchItem({ stackMax: Math.min(999, Math.max(1, value)) });
              }}
            />
          </label>
        </div>
        <div class="row2">
          <label class="field">
            <span>{s.itemUseVariable}</span>
            <select
              data-testid="item-use-variable"
              value={activeItem.useVariable ?? ''}
              onchange={(event) => {
                const value = num(event);
                patchItem({ useVariable: value });
              }}
            >
              <option value="">{s.itemUseNone}</option>
              {#each numericVariables as variable (variable.id)}
                <option value={variable.id}>{variable.name}</option>
              {/each}
            </select>
          </label>
          <label class="field">
            <span>{s.itemUseAmount}</span>
            <input
              type="number"
              value={activeItem.useAmount ?? 0}
              onchange={(event) => {
                const value = num(event);
                if (value !== null) patchItem({ useAmount: value });
              }}
            />
          </label>
        </div>
        <button
          type="button"
          class="btn ghost danger"
          data-testid="delete-item-btn"
          onclick={deleteItem}
        >
          <Icon name="trash" size={13} /> {s.deleteItem}
        </button>
      </div>
    {/if}

    <div class="card inventory-card" data-testid="inventory-grid" data-item-count={items.length}>
      <strong class="card-title">{s.gridTitle}</strong>
      {#if items.length === 0}
        <p class="empty">{s.gridEmpty}</p>
      {:else}
        <div class="inv-grid">
          {#each items as item (item.id)}
            <div class="inv-slot" data-testid="inv-slot-{item.id}">
              <span class="inv-icon kind-{item.kind ?? 'consumable'}">
                <Icon name={itemIcon(item.kind ?? 'consumable')} size={22} />
              </span>
              <span class="inv-name">{lang === 'fa' ? item.nameFa : item.nameEn}</span>
              <span class="inv-stack">
                {s.stackLabel} {(item.stackMax ?? 9) > 1 ? `×${item.stackMax ?? 9}` : '۱'}
              </span>
              <span class="inv-kind">{s.kinds[(item.kind ?? 'consumable') as ItemKindId]}</span>
            </div>
          {/each}
          {#each Array.from({ length: Math.max(0, 8 - items.length) }) as emptySlot, index (emptySlot ?? index)}
            <div class="inv-slot empty-slot" aria-hidden="true">
              <span class="inv-icon">·</span>
            </div>
          {/each}
        </div>
      {/if}
    </div>
  {:else}
    <SaveTab {lang} {project} {onApply} />
  {/if}
</section>

<style>
  .story-panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding-bottom: 18px;
    color: var(--text);
  }

  .story-head h3 {
    margin: 0 0 4px;
    font-size: 15px;
  }

  .story-head p,
  .hint {
    margin: 0;
    color: var(--muted);
    font-size: 11.5px;
    line-height: 1.55;
  }

  .tabs {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 4px;
    padding: 3px;
    border-radius: 10px;
    background: var(--surface-2);
    border: 1px solid var(--border);
  }

  .tab {
    border: 0;
    border-radius: 8px;
    padding: 6px 4px;
    font: inherit;
    font-size: 11.5px;
    background: transparent;
    color: var(--muted);
    cursor: pointer;
  }

  .tab.active {
    background: rgb(181 156 255 / 0.18);
    color: #e4dcff;
  }

  .card {
    display: flex;
    flex-direction: column;
    gap: 7px;
    padding: 9px;
    border-radius: 12px;
    background: rgb(18 21 29 / 0.72);
    border: 1px solid var(--border);
  }

  .card-title {
    font-size: 12.5px;
  }

  .row2 {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }

  .field span,
  .mini-title {
    font-size: 10.5px;
    color: var(--muted);
  }

  input,
  select,
  textarea {
    width: 100%;
    min-width: 0;
    box-sizing: border-box;
    padding: 5px 7px;
    border-radius: 7px;
    border: 1px solid var(--border);
    background: rgb(11 14 21 / 0.7);
    color: var(--text);
    font: inherit;
    font-size: 11.5px;
    line-height: 1.5;
  }

  textarea {
    resize: vertical;
  }

  .btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--surface-2);
    color: var(--text);
    font: inherit;
    font-size: 11.5px;
    padding: 5px 8px;
    cursor: pointer;
    white-space: nowrap;
  }

  .btn.primary {
    background: rgb(181 156 255 / 0.2);
    border-color: rgb(181 156 255 / 0.45);
    color: #efe9ff;
  }

  .btn.small {
    padding: 3px 6px;
    font-size: 10.5px;
  }

  .btn.ghost {
    background: transparent;
  }

  .btn.danger {
    color: #ffb3b3;
    border-color: rgb(255 120 120 / 0.32);
  }

  .btn:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  .section-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    font-size: 12px;
  }

  .inline-actions {
    display: flex;
    gap: 4px;
  }

  .chips,
  .node-tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }

  .chip,
  .node-chip {
    border: 1px solid var(--border);
    border-radius: 999px;
    padding: 3px 8px;
    font: inherit;
    font-size: 10.5px;
    background: rgb(18 21 29 / 0.6);
    color: var(--muted);
    cursor: pointer;
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .chip.active,
  .node-chip.active {
    color: #efe9ff;
    border-color: rgb(181 156 255 / 0.55);
    background: rgb(181 156 255 / 0.18);
  }

  .choice-card {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 7px;
    border-radius: 9px;
    background: rgb(255 255 255 / 0.025);
    border: 1px solid var(--border);
  }

  .choice-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 10.5px;
    color: var(--muted);
  }

  .effect-row {
    display: grid;
    grid-template-columns: 1.15fr 1fr 0.65fr auto;
    gap: 4px;
    align-items: center;
  }

  .effect-row select,
  .effect-row input {
    padding: 3px 4px;
    font-size: 10px;
  }

  .preview-bubble {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 8px;
    border-radius: 10px;
    background: linear-gradient(180deg, rgb(77 163 255 / 0.14), rgb(181 156 255 / 0.08));
    border: 1px solid rgb(181 156 255 / 0.25);
  }

  .speaker {
    font-size: 10.5px;
    color: #c9b9ff;
  }

  .preview-bubble p {
    margin: 0;
    font-size: 12.5px;
    line-height: 1.65;
    min-height: 20px;
  }

  .preview-choices {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .preview-choice {
    text-align: start;
    border: 1px solid rgb(181 156 255 / 0.3);
    border-radius: 8px;
    padding: 5px 7px;
    background: rgb(18 21 29 / 0.55);
    color: var(--text);
    font: inherit;
    font-size: 11px;
    cursor: pointer;
  }

  .warnings-card ul {
    margin: 0;
    padding-inline-start: 16px;
    color: #ffd38a;
    font-size: 10.5px;
    line-height: 1.55;
  }

  .ok {
    margin: 0;
    color: #9be8b4;
    font-size: 10.5px;
    line-height: 1.5;
  }

  .empty {
    margin: 0;
    color: var(--muted);
    font-size: 11px;
  }

  .npc-status {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 11px;
    color: #c9b9ff;
  }

  .inv-grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 5px;
  }

  .inv-slot {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    min-height: 76px;
    padding: 6px 3px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: rgb(11 14 21 / 0.55);
    text-align: center;
    overflow: hidden;
  }

  .inv-slot.empty-slot {
    justify-content: center;
    color: rgb(255 255 255 / 0.18);
  }

  .inv-icon {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 30px;
    height: 30px;
    border-radius: 8px;
    background: rgb(255 255 255 / 0.05);
    color: #d5c8ff;
  }

  .inv-icon.kind-consumable {
    color: #ff9aa8;
  }

  .inv-icon.kind-equip {
    color: #9fe8ff;
  }

  .inv-icon.kind-key {
    color: #ffd166;
  }

  .inv-name {
    font-size: 9.5px;
    line-height: 1.25;
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .inv-stack,
  .inv-kind {
    font-size: 8.5px;
    color: var(--muted);
  }
</style>
