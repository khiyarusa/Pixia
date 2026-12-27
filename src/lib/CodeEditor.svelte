<script lang="ts">
  // Lazy-loaded CodeMirror 6 surface for direct-code behaviour scripts
  // (stage 19). Loaded only when the user opens code mode; never in home.
  import { onDestroy, onMount } from 'svelte';
  import { minimalSetup } from 'codemirror';
  import { EditorState, StateEffect } from '@codemirror/state';
  import {
    EditorView,
    highlightActiveLine,
    highlightActiveLineGutter,
    hoverTooltip,
    lineNumbers,
    placeholder,
  } from '@codemirror/view';
  import { GAME_API_DOCS } from './scriptApi';
  import type { ScriptLanguageDto } from './bridge';

  interface Props {
    value: string;
    language: ScriptLanguageDto;
    lang: 'fa' | 'en';
    onChange: (source: string) => void;
  }

  let { value, language, lang, onChange }: Props = $props();

  let host: HTMLDivElement | null = $state(null);
  let view: EditorView | null = null;

  const docs = new Map(GAME_API_DOCS.map((doc) => [doc.name, doc]));

  function docTooltip() {
    return hoverTooltip((editorView, pos) => {
      const line = editorView.state.doc.lineAt(pos);
      const text = line.text;
      const offset = pos - line.from;
      let start = offset;
      let end = offset;
      while (start > 0 && /[\w.]/.test(text[start - 1] ?? '')) start -= 1;
      while (end < text.length && /[\w.]/.test(text[end] ?? '')) end += 1;
      const word = text.slice(start, end);
      if (word === '') return null;
      const doc = docs.get(word) ?? docs.get(word.split('.')[0] ?? '');
      if (!doc) return null;
      return {
        pos: line.from + start,
        end: line.from + end,
        above: true,
        create: () => {
          const dom = document.createElement('div');
          dom.className = 'pixia-api-hover';
          const title = document.createElement('strong');
          title.textContent = doc.signature;
          const body = document.createElement('p');
          body.textContent = lang === 'fa' ? doc.fa : doc.en;
          dom.append(title, body);
          return { dom };
        },
      };
    });
  }

  const theme = EditorView.theme(
    {
      '&': {
        backgroundColor: '#12141b',
        color: '#e7eaf3',
        fontSize: '12px',
        height: '100%',
        direction: 'ltr',
        textAlign: 'left',
      },
      '.cm-content': {
        caretColor: '#ffd166',
        fontFamily: 'ui-monospace, SFMono-Regular, Menlo, monospace',
        padding: '8px 0',
        direction: 'ltr',
        textAlign: 'left',
      },
      '.cm-scroller': { overflow: 'auto', fontFamily: 'inherit' },
      '.cm-gutters': {
        backgroundColor: '#12141b',
        color: '#5d6577',
        border: 'none',
        borderInlineEnd: '1px solid #262a36',
      },
      '.cm-activeLine': { backgroundColor: 'rgba(255, 209, 102, 0.06)' },
      '.cm-activeLineGutter': { backgroundColor: 'rgba(255, 209, 102, 0.08)' },
      '&.cm-focused .cm-selectionBackground, .cm-selectionBackground': {
        backgroundColor: 'rgba(111, 183, 255, 0.28)',
      },
      '.cm-cursor': { borderLeftColor: '#ffd166' },
      '.cm-tooltip': {
        backgroundColor: '#1b1f2a',
        color: '#e7eaf3',
        border: '1px solid #333949',
        borderRadius: '8px',
        padding: '4px 8px',
        maxWidth: '320px',
      },
      '.cm-tooltip p': { margin: '4px 0 0', color: '#aab2c5', lineHeight: '1.6' },
    },
    { dark: true },
  );

  onMount(() => {
    if (!host) return;
    view = new EditorView({
      parent: host,
      state: EditorState.create({
        doc: value,
        extensions: [
          minimalSetup,
          lineNumbers(),
          highlightActiveLineGutter(),
          highlightActiveLine(),
          EditorView.lineWrapping,
          theme,
          docTooltip(),
          placeholder(lang === 'fa' ? 'کد بازی را این‌جا بنویس…' : 'Write game code here…'),
          EditorView.updateListener.of((update) => {
            if (update.docChanged) onChange(update.state.doc.toString());
          }),
        ],
      }),
    });
    // Language grammar lives in its own lazy chunk so every chunk stays
    // inside the docs/10 120 KB gzip budget.
    void import('@codemirror/lang-javascript')
      .then(({ javascript }) => {
        if (!view) return;
        view.dispatch({
          effects: StateEffect.appendConfig.of(javascript({ typescript: language === 'ts' })),
        });
      })
      .catch(() => {
        /* editor stays usable as plain text */
      });
    return () => {
      view?.destroy();
      view = null;
    };
  });

  onDestroy(() => {
    view?.destroy();
    view = null;
  });
</script>

<div class="code-editor-host" bind:this={host} data-testid="code-editor" data-language={language}></div>

<style>
  .code-editor-host {
    width: 100%;
    height: 100%;
    overflow: hidden;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: #12141b;
    direction: ltr;
    text-align: left;
  }
  .code-editor-host :global(.cm-editor) {
    height: 100%;
    outline: none;
  }
</style>
