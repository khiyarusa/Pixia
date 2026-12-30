<script lang="ts">
  import { onMount } from 'svelte';
  import Home from './lib/Home.svelte';
  import Editor from './lib/Editor.svelte';
  import { bridgeInfo } from './lib/bridge';
  import type { ChoiceId, Lang } from './lib/i18n';
  import type { ProjectDto } from './lib/bridge';

  interface Props {
    initialLang?: Lang;
  }

  let { initialLang = 'fa' }: Props = $props();
  // svelte-ignore state_referenced_locally
  let lang = $state<Lang>(initialLang);
  let screen = $state<'home' | 'editor'>('home');
  let editorChoice = $state<ChoiceId>('empty');
  let pendingProject = $state<ProjectDto | null>(null);
  let pendingProjectId = $state<string | null>(null);
  let editorTemplate = $state<string | null>(null);
  let editorRemix = $state(false);

  function toggleLang(): void {
    lang = lang === 'fa' ? 'en' : 'fa';
  }

  function openEditor(choice: ChoiceId): void {
    pendingProject = null;
    pendingProjectId = null;
    editorTemplate = null;
    editorRemix = false;
    editorChoice = choice;
    screen = 'editor';
  }

  function openTemplate(id: string, remix: boolean): void {
    pendingProject = null;
    pendingProjectId = null;
    editorTemplate = id;
    editorRemix = remix;
    editorChoice = 'template';
    screen = 'editor';
  }

  function openEditorWithProject(project: ProjectDto, id: string): void {
    pendingProject = project;
    pendingProjectId = id;
    editorTemplate = null;
    editorRemix = false;
    editorChoice = 'continue';
    screen = 'editor';
  }

  function goHome(): void {
    pendingProject = null;
    pendingProjectId = null;
    screen = 'home';
  }

  $effect(() => {
    if (typeof document !== 'undefined') {
      document.documentElement.lang = lang;
      document.documentElement.dir = lang === 'fa' ? 'rtl' : 'ltr';
    }
  });

  onMount(() => {
    // Touch the typed Tauri bridge on boot (browser preview has no Tauri host).
    void bridgeInfo().catch(() => undefined);
  });
</script>

{#if screen === 'home'}
  <Home
    {lang}
    onToggleLang={toggleLang}
    onOpen={openEditor}
    onOpenProject={openEditorWithProject}
    onOpenTemplate={openTemplate}
  />
{:else}
  <Editor
    {lang}
    choice={editorChoice}
    onToggleLang={toggleLang}
    onHome={goHome}
    initialProject={pendingProject}
    initialProjectId={pendingProjectId}
    initialTemplate={editorTemplate}
    remix={editorRemix}
  />
{/if}
