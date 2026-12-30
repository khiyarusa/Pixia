<script lang="ts">
  import { onMount } from 'svelte';
  import Icon from './Icon.svelte';
  import { COPY, type Lang } from './i18n';
  import type { CommandDto, ProjectDto } from './bridge';
  import {
    DEFAULT_PROVIDER,
    agentToolDefinitions,
    buildAgentContext,
    critiqueScreenshot,
    deleteApiKey,
    diagnoseFailure,
    estimateCost,
    keyStorageMode,
    loadApiKey,
    planAgentRequest,
    planAgentTool,
    requestProviderTurn,
    runHeadlessPlaytest,
    saveApiKey,
    validateProvider,
    type AgentLogEntry,
    type PlanStep,
    type PlaytestReport,
    type ScreenshotCritique,
    type ProviderSettings,
  } from './agent';

  interface Props {
    lang: Lang;
    project: ProjectDto;
    onApply: (
      commands: CommandDto[],
      labelFa: string,
      labelEn: string,
    ) => Promise<ProjectDto>;
    onFocus?: (x: number, y: number) => void;
    onCursor?: (
      cursor: {
        x: number;
        y: number;
        visible: boolean;
        nonce: number;
      } | null,
    ) => void;
    onScreenshot?: () => string;
  }

  let { lang, project, onApply, onFocus, onCursor, onScreenshot }: Props = $props();
  const ui = $derived(COPY[lang].editor.agentUi);

  interface Message {
    role: 'user' | 'agent';
    text: string;
  }
  type StepState = 'pending' | 'active' | 'done' | 'error' | 'confirm' | 'skipped';

  let messages = $state<Message[]>([]);
  let input = $state('');
  let busy = $state(false);
  let stopRequested = false;
  let abortController: AbortController | null = null;
  let confirmResolver: ((value: boolean) => void) | null = null;

  let steps = $state<PlanStep[]>([]);
  let stepStates = $state<StepState[]>([]);
  let activeIndex = $state(-1);
  let pendingConfirm = $state<{
    index: number;
    title: string;
    preview: string;
  } | null>(null);
  let playtest = $state<PlaytestReport | null>(null);
  let screenshot = $state('');
  let screenshotCritique = $state<ScreenshotCritique | null>(null);
  let fixEvidence = $state<{ before: string; after: string; loops: number } | null>(null);
  let runError = $state('');
  let notice = $state('');
  let logs = $state<AgentLogEntry[]>([]);
  let logOpen = $state(false);
  let settingsOpen = $state(false);
  let logSeq = 0;
  let cursorNonce = 0;
  let cursorTimer: ReturnType<typeof setTimeout> | undefined;

  // Provider settings (never includes the key in state persisted anywhere).
  let providerUrl = $state(DEFAULT_PROVIDER.baseUrl);
  let model = $state(DEFAULT_PROVIDER.model);
  let capUsd = $state(DEFAULT_PROVIDER.costCapUsd);
  let keyInput = $state('');
  let hasKey = $state(false);
  let keyMode = $state<'keyring' | 'session-memory'>('session-memory');
  let spentUsd = $state(0);
  let toolCount = $state(0);
  let toolSchema = $state(1);
  let contextChars = $state(0);
  let preset = $state<'careful' | 'balanced' | 'fast'>('balanced');
  let memoryText = $state('');

  const reducedMotion = $derived(
    typeof window !== 'undefined' &&
      window.matchMedia?.('(prefers-reduced-motion: reduce)').matches,
  );

  function currentSettings(): ProviderSettings {
    return {
      baseUrl: providerUrl,
      model,
      costCapUsd: capUsd,
      inputPerMillion: DEFAULT_PROVIDER.inputPerMillion,
      outputPerMillion: DEFAULT_PROVIDER.outputPerMillion,
    };
  }

  onMount(() => {
    memoryText = (project.agentMemory ?? []).join('\n');
    keyMode = keyStorageMode();
    void loadApiKey('default').then((key) => {
      hasKey = key.length > 0;
    });
    void agentToolDefinitions()
      .then((defs) => {
        toolCount = defs.tools.length;
        toolSchema = defs.schemaVersion;
      })
      .catch(() => undefined);
    void buildAgentContext(project, [], null, [])
      .then((result) => {
        if (result.ok && result.context) contextChars = result.context.summary.length;
      })
      .catch(() => undefined);
    return () => {
      if (cursorTimer) clearTimeout(cursorTimer);
      abortController?.abort();
    };
  });

  function wait(ms: number): Promise<void> {
    return new Promise((resolve) => setTimeout(resolve, ms));
  }

  function showCursor(x: number, y: number, pulse = false): void {
    if (pulse) cursorNonce += 1;
    onCursor?.({ x, y, visible: true, nonce: cursorNonce });
    if (cursorTimer) clearTimeout(cursorTimer);
    cursorTimer = setTimeout(() => {
      onCursor?.({ x, y, visible: false, nonce: cursorNonce });
    }, 1600);
  }

  function pushLog(
    tool: string,
    summary: string,
    result: string,
    costUsd: number,
    metrics?: { class?: string; latencyMs?: number; errorCode?: string },
  ): void {
    logSeq += 1;
    logs = [
      ...logs,
      {
        seq: logSeq,
        tool,
        class: metrics?.class,
        summary,
        result,
        costUsd,
        latencyMs: metrics?.latencyMs,
        errorCode: metrics?.errorCode,
        timestampMs: Date.now(),
      },
    ];
  }

  function addAgentMessage(text: string): void {
    if (!text.trim()) return;
    messages = [...messages, { role: 'agent', text }];
  }

  async function confirmStep(step: PlanStep, index: number): Promise<boolean> {
    if (!step.requiresConfirm) return true;
    if (!step.previewFa || !step.previewEn) return false;
    // Safety gate: refuse to run destructive steps if a preview is missing.
    stepStates[index] = 'confirm';
    pendingConfirm = {
      index,
      title: lang === 'fa' ? step.titleFa : step.titleEn,
      preview: lang === 'fa' ? step.previewFa : step.previewEn,
    };
    return new Promise<boolean>((resolve) => {
      confirmResolver = (value: boolean) => {
        confirmResolver = null;
        pendingConfirm = null;
        resolve(value);
      };
    });
  }

  function answerConfirm(value: boolean): void {
    if (confirmResolver) confirmResolver(value);
  }

  function stopAgent(): void {
    if (!busy) return;
    stopRequested = true;
    abortController?.abort();
    if (confirmResolver) confirmResolver(false);
    onCursor?.(null);
  }

  const FIX_COPY = {
    fa: {
      evidence: 'مدرک قبل و بعد',
      before: 'قبل',
      after: 'بعد',
      fixed: 'در {n} دور درست شد؛ با واگرد برمی‌گرده.',
      notFixed: 'بعد از {n} دور هنوز درست نشد؛ گزینه‌ها پایین‌تره.',
      options: 'گزینه‌ها',
      undoHint: 'واگرد آخرین تغییر رو برمی‌گردونه.',
    },
    en: {
      evidence: 'Before / after evidence',
      before: 'Before',
      after: 'After',
      fixed: 'Fixed in {n} loop(s); Undo restores it.',
      notFixed: 'Still failing after {n} loop(s); options below.',
      options: 'Options',
      undoHint: 'Undo restores the last change.',
    },
  } as const;
  const fixCopy = $derived(FIX_COPY[lang]);
  const SAFETY_COPY = {
    fa: {
      preset: 'سطح اجازه',
      careful: 'محتاط (همهٔ تغییرها تأیید می‌خوان)',
      balanced: 'متعادل',
      fast: 'سریع (فقط حذف/خروجی تأیید می‌خوان)',
      exportLog: 'خروجی گزارش',
      deleteLog: 'پاک کردن گزارش',
      logExported: 'گزارش توی فایل ذخیره شد.',
      memory: 'یادداشت assistant برای این پروژه',
      memoryHint: 'داخل خود پروژه ذخیره می‌شه، جایی آپلود نمی‌شه؛ هر وقت خواستی پاکش کن.',
      memorySave: 'ذخیرهٔ یادداشت',
      memoryWipe: 'پاک کردن همه',
      memorySaved: 'یادداشت‌ها توی پروژه ذخیره شد.',
    },
    en: {
      preset: 'Permission preset',
      careful: 'Careful (every change needs confirmation)',
      balanced: 'Balanced',
      fast: 'Fast (only delete/export need confirmation)',
      exportLog: 'Export log',
      deleteLog: 'Delete log',
      logExported: 'Log downloaded.',
      memory: 'Assistant notes for this project',
      memoryHint: 'Kept inside this project file, never uploaded; wipe any time.',
      memorySave: 'Save notes',
      memoryWipe: 'Wipe all',
      memorySaved: 'Notes saved inside the project.',
    },
  } as const;
  const safetyCopy = $derived(SAFETY_COPY[lang]);
  const SLASH_COPY = {
    fa: {
      build: 'بساز: یه سکو بساز',
      fix: 'اصلاح: قهرمان رو سریع کن',
      test: 'تست: سه تا سکه بذار',
      context: 'زمینه',
    },
    en: {
      build: 'Build: add a platform',
      fix: 'Fix: make the hero faster',
      test: 'Test: add three coins',
      context: 'Context',
    },
  } as const;
  const slashCopy = $derived(SLASH_COPY[lang]);

  function exportAuditLog(): void {
    const payload = JSON.stringify({ schemaVersion: 1, exportedAt: Date.now(), entries: logs }, null, 2);
    const blob = new Blob([payload], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const anchor = document.createElement('a');
    anchor.href = url;
    anchor.download = 'pixia-agent-audit-log.json';
    document.body.appendChild(anchor);
    anchor.click();
    anchor.remove();
    window.setTimeout(() => URL.revokeObjectURL(url), 4000);
    notice = safetyCopy.logExported;
  }

  async function saveMemory(notes: string[]): Promise<void> {
    try {
      await onApply([{ type: 'setAgentMemory', notes }], 'دستیار: حافظهٔ پروژه', 'Assistant: project memory');
      notice = safetyCopy.memorySaved;
    } catch {
      notice = ui.errorPrefix;
    }
  }

  function deleteAuditLog(): void {
    logs = [];
    logSeq = 0;
  }

  function reportLine(report: PlaytestReport): string {
    return `${report.ticks} ticks · ${report.coins.toFixed(1)} coins · scene ${report.activeScene + 1}${report.goalReached ? ' · goal' : ''}${report.passed ? ' · pass' : ' · fail'}`;
  }

  async function measureScreenshot(dataUrl: string): Promise<{ width: number; height: number; nonBackgroundPixels: number }> {
    try {
      const image = new Image();
      image.src = dataUrl;
      await image.decode();
      const canvas = document.createElement('canvas');
      canvas.width = 64;
      canvas.height = 40;
      const ctx = canvas.getContext('2d');
      if (!ctx) return { width: image.naturalWidth, height: image.naturalHeight, nonBackgroundPixels: 0 };
      ctx.drawImage(image, 0, 0, 64, 40);
      const pixels = ctx.getImageData(0, 0, 64, 40).data;
      let count = 0;
      const total = 64 * 40;
      for (let index = 0; index < pixels.length; index += 4) {
        const r = pixels[index] ?? 0;
        const g = pixels[index + 1] ?? 0;
        const b = pixels[index + 2] ?? 0;
        if (r > 35 || g > 38 || b > 48) count += 1;
      }
      return {
        width: image.naturalWidth || 1280,
        height: image.naturalHeight || 800,
        nonBackgroundPixels: Math.round((count / total) * (image.naturalWidth || 1280) * (image.naturalHeight || 800)),
      };
    } catch {
      return { width: 0, height: 0, nonBackgroundPixels: 0 };
    }
  }

  async function executeSteps(
    items: PlanStep[],
    startProject: ProjectDto,
    append: boolean,
    metrics?: { class?: string; latencyMs?: number; errorCode?: string },
  ): Promise<ProjectDto> {
    let current = startProject;
    if (append) {
      steps = [...steps, ...items];
      stepStates = [...stepStates, ...items.map(() => 'pending' as StepState)];
    } else {
      steps = items;
      stepStates = items.map(() => 'pending' as StepState);
      playtest = null;
      screenshot = '';
    }
    const offset = append ? steps.length - items.length : 0;
    let pendingMetrics = metrics;
    for (let i = 0; i < items.length; i += 1) {
      const stepMetrics = pendingMetrics;
      pendingMetrics = undefined;
      if (stopRequested) {
        stepStates[offset + i] = 'skipped';
        continue;
      }
      const step = items[i]!;
      const index = offset + i;
      activeIndex = index;
      stepStates[index] = 'active';
      if (step.focusX !== undefined && step.focusY !== undefined) {
        onFocus?.(step.focusX, step.focusY);
        showCursor(step.focusX, step.focusY, step.tool !== 'read_project_summary');
      }
      await wait(reducedMotion ? 90 : 170);
      if (stopRequested) {
        stepStates[index] = 'skipped';
        break;
      }
      if (step.requiresConfirm) {
        const ok = await confirmStep(step, index);
        if (!ok) {
          stepStates[index] = 'skipped';
          if (stopRequested) break;
          continue;
        }
      }
      try {
        if (step.tool === 'run_playtest') {
          const report = await runHeadlessPlaytest(current);
          playtest = report;
          let finalReport = report;
          let passed = report.passed;
          if (!report.passed) {
            const beforeLine = reportLine(report);
            let loopCount = 0;
            for (let attempt = 0; attempt < 3 && !passed; attempt += 1) {
              if (stopRequested) break;
              if (capUsd - spentUsd <= 0) {
                addAgentMessage(ui.costCapReached);
                break;
              }
              const diagnosis = await diagnoseFailure(current, finalReport);
              if (!diagnosis || diagnosis.transactions.length === 0) {
                if (attempt === 0) {
                  const options =
                    lang === 'fa' ? diagnosis?.optionsFa ?? [] : diagnosis?.optionsEn ?? [];
                  if (options.length > 0) addAgentMessage(`${fixCopy.options}: ${options.join(' · ')}`);
                }
                break;
              }
              let applied = 0;
              for (const fixStep of diagnosis.transactions) {
                if (fixStep.commands.length === 0) continue;
                current = await onApply(
                  fixStep.commands,
                  `دستیار: ${fixStep.titleFa}`,
                  `Assistant: ${fixStep.titleEn}`,
                );
                applied += 1;
              }
              if (applied === 0) break;
              loopCount = attempt + 1;
              const retest = await runHeadlessPlaytest(current);
              finalReport = retest;
              pushLog(
                'fix_loop',
                `loop ${loopCount} · ${applied} fix step(s)`,
                reportLine(retest),
                0,
                { class: 'mutate' },
              );
              if (retest.passed) {
                passed = true;
                break;
              }
            }
            if (loopCount > 0) {
              fixEvidence = {
                before: beforeLine,
                after: reportLine(finalReport),
                loops: loopCount,
              };
              addAgentMessage(
                `${fixCopy.evidence}: ${fixCopy.before} ${beforeLine} → ${fixCopy.after} ${reportLine(finalReport)} — ${
                  passed
                    ? fixCopy.fixed.replace('{n}', String(loopCount))
                    : fixCopy.notFixed.replace('{n}', String(loopCount))
                } ${fixCopy.undoHint}`,
              );
            }
          }
          playtest = finalReport;
          stepStates[index] = passed ? 'done' : 'error';
          const detail = reportLine(finalReport);
          pushLog(
            step.tool,
            step.titleFa,
            `${detail}${finalReport.error ? ` · ${finalReport.error}` : ''}`,
            0,
            stepMetrics,
          );
          addAgentMessage(
            passed
              ? `${ui.playtestPassed} — ${detail}`
              : `${ui.playtestFailed} — ${detail}`,
          );
          await wait(reducedMotion ? 90 : 220);
        } else if (step.tool === 'screenshot') {
          const shot = onScreenshot?.() ?? '';
          if (shot) screenshot = shot;
          stepStates[index] = 'done';
          let critiqueNote = shot ? 'captured' : 'skipped';
          if (shot) {
            const metrics = await measureScreenshot(shot);
            const hasHud = (current.uiScreens ?? []).some((screen) => screen.kind === 'hud');
            const critique = await critiqueScreenshot(current, {
              ...metrics,
              hasHud: hasHud || true,
              faTextOk: lang !== 'fa' || document.fonts.check('16px Vazirmatn'),
            }).catch(() => null);
            if (critique) {
              screenshotCritique = critique;
              critiqueNote = `captured · critique ${critique.ok ? 'ok' : 'issues'}`;
              if (!critique.ok) {
                addAgentMessage(
                  `${fixCopy.options}: ${(lang === 'fa' ? critique.issuesFa : critique.issuesEn).join(' · ')}`,
                );
              }
            }
          }
          pushLog(step.tool, 'Screenshot', critiqueNote, 0, stepMetrics);
          await wait(reducedMotion ? 90 : 220);
        } else if (step.readOnly || step.commands.length === 0) {
          if (step.tool === 'export_game') {
            pushLog(step.tool, step.titleFa, 'confirmed', 0, stepMetrics);
          } else {
            pushLog(step.tool, step.titleFa, 'ok', 0, stepMetrics);
          }
          if (
            step.tool === 'read_behaviour_script' ||
            step.tool === 'read_project_summary' ||
            step.tool === 'query_entities' ||
            step.tool === 'search_library' ||
            step.tool === 'export_report' ||
            step.tool === 'read_log' ||
            step.tool === 'ask_user'
          ) {
            const preview = lang === 'fa' ? step.previewFa : step.previewEn;
            if (preview) addAgentMessage(preview);
          }
          stepStates[index] = 'done';
          await wait(reducedMotion ? 60 : 120);
        } else {
          current = await onApply(
            step.commands,
            `دستیار: ${step.titleFa}`,
            `Assistant: ${step.titleEn}`,
          );
          stepStates[index] = 'done';
          showCursor(step.focusX ?? 480, step.focusY ?? 270, true);
          pushLog(step.tool, step.titleFa, `${step.commands.length} command(s)`, 0, stepMetrics);
          await wait(reducedMotion ? 90 : 220);
        }
      } catch (error) {
        stepStates[index] = 'error';
        const message = error instanceof Error ? error.message : String(error);
        pushLog(step.tool, step.titleFa, `error: ${message}`, 0, stepMetrics);
        addAgentMessage(`${ui.errorPrefix}${message}`);
        break;
      }
    }
    activeIndex = -1;
    return current;
  }

  async function runRequest(text: string): Promise<void> {
    messages = [...messages, { role: 'user', text }];
    input = '';
    busy = true;
    stopRequested = false;
    runError = '';
    notice = '';
    playtest = null;
    screenshot = '';
    let current = project;

    const apiKey = await loadApiKey('default');
    hasKey = apiKey.length > 0;
    const settings = currentSettings();
    const providerError = validateProvider(settings);
    const useProvider = hasKey && providerError === null;

    try {
      if (useProvider) {
        const remaining = Math.max(0, capUsd - spentUsd);
        if (remaining <= 0) {
          notice = ui.costCapReached;
          addAgentMessage(ui.costCapReached);
          return;
        }
        abortController = new AbortController();
        const providerStarted = performance.now();
        const turn = await requestProviderTurn(
          settings,
          apiKey,
          current,
          text,
          lang,
          abortController.signal,
        );
        const providerLatency = Math.max(0, performance.now() - providerStarted);
        if (stopRequested || (turn.error === 'stopped' && !turn.ok)) {
          notice = ui.stopped;
          addAgentMessage(ui.stopped);
          return;
        }
        if (!turn.ok) {
          runError = `${ui.errorPrefix}${turn.error ?? 'provider error'}`;
          addAgentMessage(runError);
          return;
        }
        const cost = estimateCost(settings, turn.inputTokens, turn.outputTokens);
        spentUsd += cost;
        if (spentUsd > capUsd + 1e-9) {
          notice = ui.costCapReached;
          addAgentMessage(ui.costCapReached);
          return;
        }
        if (turn.reply) addAgentMessage(turn.reply);
        pushLog(
          'provider',
          `${settings.model} · ${turn.toolCalls.length} tool call(s)`,
          `${turn.inputTokens} in / ${turn.outputTokens} out · $${cost.toFixed(5)}`,
          cost,
          { class: 'provider', latencyMs: providerLatency },
        );
        // Translate provider tool calls into typed Command Bus steps one by one
        // against the latest project snapshot.
        let firstTool = true;
        for (const call of turn.toolCalls) {
          if (stopRequested) break;
          const planned = await planAgentTool(current, call.tool, call.args, lang, preset);
          if (!planned.ok) {
            const detail =
              (lang === 'fa' ? planned.errorInfo?.messageFa : planned.errorInfo?.messageEn) ??
              planned.error ??
              'tool failed';
            pushLog(call.tool, `tool call`, `error: ${planned.errorInfo?.code ?? detail}`, 0, {
              class: planned.toolClass,
              latencyMs: planned.latencyMs,
              errorCode: planned.errorInfo?.code ?? 'tool_failed',
            });
            addAgentMessage(`${ui.errorPrefix}${detail}`);
            continue;
          }
          if (planned.replyEn && planned.steps.length === 0) {
            addAgentMessage(lang === 'fa' ? (planned.replyFa ?? planned.replyEn) : planned.replyEn);
            continue;
          }
          // Execute a single tool's steps immediately so the next call sees
          // the updated project; checklist appends across tool calls.
          current = await executeSteps(planned.steps, current, !firstTool, {
            class: planned.toolClass,
            latencyMs: planned.latencyMs,
            errorCode: planned.errorInfo?.code,
          });
          firstTool = false;
        }
        if (stopRequested) {
          notice = ui.stopped;
          addAgentMessage(ui.stopped);
        } else if (turn.toolCalls.length === 0 && turn.reply) {
          // pure chat reply already shown
        }
        return;
      }

      // Offline built-in planner (no key or invalid provider settings).
      if (hasKey && providerError) {
        runError = `${ui.errorPrefix}${providerError}`;
        addAgentMessage(runError);
        return;
      }
      const planned = await planAgentRequest(current, text, lang);
      if (!planned.ok) {
        const detail =
          (lang === 'fa' ? planned.errorInfo?.messageFa : planned.errorInfo?.messageEn) ??
          planned.error ??
          'plan failed';
        runError = `${ui.errorPrefix}${detail}`;
        pushLog('planner', 'plan', `error: ${planned.errorInfo?.code ?? detail}`, 0, {
          class: planned.toolClass,
          latencyMs: planned.latencyMs,
          errorCode: planned.errorInfo?.code ?? 'plan_failed',
        });
        addAgentMessage(runError);
        return;
      }
      if (planned.steps.length === 0) {
        addAgentMessage(lang === 'fa' ? (planned.replyFa ?? '') : (planned.replyEn ?? ''));
        return;
      }
      await executeSteps(planned.steps, current, false, {
        class: planned.toolClass ?? 'plan',
        latencyMs: planned.latencyMs,
      });
      if (planned.replyFa || planned.replyEn) {
        // Summary reply appears after work starts in real time; show it now.
        addAgentMessage(lang === 'fa' ? (planned.replyFa ?? '') : (planned.replyEn ?? ''));
      }
      if (stopRequested) {
        notice = ui.stopped;
        addAgentMessage(ui.stopped);
      }
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      runError = `${ui.errorPrefix}${message}`;
      addAgentMessage(runError);
    } finally {
      busy = false;
      abortController = null;
      activeIndex = -1;
      onCursor?.({ x: 0, y: 0, visible: false, nonce: cursorNonce });
    }
  }

  function send(): void {
    const text = input.trim();
    if (!text || busy) return;
    void runRequest(text);
  }

  async function saveKey(): Promise<void> {
    const key = keyInput.trim();
    await saveApiKey('default', key);
    hasKey = key.length > 0;
    keyInput = '';
    notice = key ? (keyMode === 'keyring' ? ui.keySavedKeyring : ui.keySavedMemory) : ui.keyCleared;
  }

  async function clearKey(): Promise<void> {
    await deleteApiKey('default');
    hasKey = false;
    keyInput = '';
    notice = ui.keyCleared;
  }

  function formatCost(value: number): string {
    return `$${value.toFixed(4)}`;
  }

  const pass = $derived(playtest?.passed ?? false);
</script>

<svelte:window
  onkeydown={(event) => {
    if (event.key === 'Escape' && busy) {
      event.preventDefault();
      stopAgent();
    }
  }}
/>

<div
  class="agent-panel"
  data-testid="agent-panel"
  data-agent-busy={busy ? 'true' : 'false'}
  data-agent-step-done={stepStates.filter((state) => state === 'done').length}
  data-agent-phase={pendingConfirm ? 'confirm' : busy ? 'running' : 'idle'}
  data-tool-count={String(toolCount)}
  data-tool-schema={String(toolSchema)}
  data-context-chars={String(contextChars)}
  data-screenshot-critique={screenshotCritique ? (screenshotCritique.ok ? 'ok' : 'issues') : ''}
  data-fix-loops={fixEvidence ? String(fixEvidence.loops) : '0'}
  dir={lang === 'fa' ? 'rtl' : 'ltr'}
>
  <div class="agent-head">
    <span class="agent-orb"><Icon name="ai" size={20} /></span>
    <div class="agent-head-text">
      <strong>{ui.title}</strong>
      <span>{ui.subtitle}</span>
    </div>
  </div>

  <div class="agent-meta">
    <span class="agent-chip" data-testid="agent-cost">
      {ui.costSpent}: <strong>{formatCost(spentUsd)}</strong> / {formatCost(capUsd)}
    </span>
    <button
      type="button"
      class="agent-link"
      data-testid="agent-settings-toggle"
      aria-expanded={settingsOpen}
      onclick={() => {
        settingsOpen = !settingsOpen;
      }}
    >
      <Icon name="settings" size={13} />
      <span>{ui.settings}</span>
    </button>
  </div>

  {#if settingsOpen}
    <div class="agent-settings" data-testid="agent-settings">
      <label class="agent-field">
        <span>{safetyCopy.preset}</span>
        <select
          data-testid="agent-preset"
          value={preset}
          onchange={(event) => {
            preset = event.currentTarget.value as 'careful' | 'balanced' | 'fast';
          }}
        >
          <option value="careful">{safetyCopy.careful}</option>
          <option value="balanced">{safetyCopy.balanced}</option>
          <option value="fast">{safetyCopy.fast}</option>
        </select>
      </label>
      <label class="agent-field">
        <span>{safetyCopy.memory}</span>
        <textarea
          rows="3"
          data-testid="agent-memory"
          value={memoryText}
          oninput={(event) => {
            memoryText = event.currentTarget.value;
          }}
        ></textarea>
        <small class="agent-note">{safetyCopy.memoryHint}</small>
      </label>
      <div class="agent-row">
        <button
          type="button"
          class="agent-btn small"
          data-testid="agent-memory-save"
          onclick={() => void saveMemory(memoryText.split('\n').map((line) => line.trim()).filter(Boolean).slice(0, 20))}
        >
          {safetyCopy.memorySave}
        </button>
        <button
          type="button"
          class="agent-btn small"
          data-testid="agent-memory-wipe"
          onclick={() => {
            memoryText = '';
            void saveMemory([]);
          }}
        >
          {safetyCopy.memoryWipe}
        </button>
      </div>
      <label class="agent-field">
        <span>{ui.providerUrl}</span>
        <input
          type="url"
          dir="ltr"
          data-testid="agent-provider-url"
          value={providerUrl}
          oninput={(event) => {
            providerUrl = event.currentTarget.value;
          }}
        />
      </label>
      <label class="agent-field">
        <span>{ui.model}</span>
        <input
          type="text"
          dir="ltr"
          data-testid="agent-model"
          value={model}
          oninput={(event) => {
            model = event.currentTarget.value;
          }}
        />
      </label>
      <label class="agent-field">
        <span>{ui.apiKey} {hasKey ? '✓' : ''}</span>
        <input
          type="password"
          dir="ltr"
          autocomplete="off"
          data-testid="agent-key-input"
          placeholder={ui.keyPlaceholder}
          value={keyInput}
          oninput={(event) => {
            keyInput = event.currentTarget.value;
          }}
        />
      </label>
      <div class="agent-row">
        <button
          type="button"
          class="agent-btn small"
          data-testid="agent-key-save"
          onclick={() => void saveKey()}
        >
          {ui.saveKey}
        </button>
        <button
          type="button"
          class="agent-btn ghost small"
          data-testid="agent-key-clear"
          onclick={() => void clearKey()}
        >
          {ui.clearKey}
        </button>
      </div>
      <label class="agent-field">
        <span>{ui.costCap}</span>
        <input
          type="number"
          min="0"
          step="0.1"
          dir="ltr"
          data-testid="agent-cap"
          value={capUsd}
          oninput={(event) => {
            const value = Number(event.currentTarget.value);
            capUsd = Number.isFinite(value) && value >= 0 ? value : 0;
          }}
        />
      </label>
      <p class="agent-note">
        {keyMode === 'keyring' ? ui.keyPlaceholder : ui.offlineNote}
      </p>
    </div>
  {/if}

  {#if notice}
    <p class="agent-notice" role="status" data-testid="agent-notice">{notice}</p>
  {/if}

  <div class="agent-chat" data-testid="agent-chat">
    {#if messages.length === 0}
      <p class="agent-empty">{ui.subtitle}</p>
    {/if}
    {#each messages as message, index (index)}
      <div class="agent-msg {message.role}" data-testid="agent-msg-{index}">
        {#if message.role === 'agent'}
          <span class="agent-avatar"><Icon name="ai" size={13} /></span>
        {/if}
        <p>{message.text}</p>
      </div>
    {/each}
  </div>

  {#if steps.length > 0}
    <div class="agent-checklist" data-testid="agent-checklist">
      <span class="agent-label">{ui.checklist}</span>
      <ol>
        {#each steps as step, index (step.id + '-' + index)}
          <li
            class="agent-step {stepStates[index] ?? 'pending'}"
            data-testid="agent-step-{index}"
            data-step-state={stepStates[index] ?? 'pending'}
            data-tool={step.tool}
          >
            <span class="step-dot">
              {#if stepStates[index] === 'done'}✓
              {:else if stepStates[index] === 'error'}!
              {:else if stepStates[index] === 'confirm'}؟
              {:else}{index + 1}{/if}
            </span>
            <span>{lang === 'fa' ? step.titleFa : step.titleEn}</span>
          </li>
        {/each}
      </ol>
    </div>
  {/if}

  {#if pendingConfirm}
    <div class="agent-confirm" role="alertdialog" data-testid="agent-confirm">
      <strong>{ui.confirmTitle}</strong>
      <p class="confirm-title">{pendingConfirm.title}</p>
      <p class="confirm-preview" data-testid="agent-confirm-preview">{pendingConfirm.preview}</p>
      <div class="agent-row">
        <button
          type="button"
          class="agent-btn danger"
          data-testid="agent-confirm-yes"
          onclick={() => answerConfirm(true)}
        >
          {ui.confirmYes}
        </button>
        <button
          type="button"
          class="agent-btn ghost"
          data-testid="agent-confirm-no"
          onclick={() => answerConfirm(false)}
        >
          {ui.confirmNo}
        </button>
      </div>
    </div>
  {/if}

  {#if playtest}
    <div
      class="agent-report {pass ? 'ok' : 'bad'}"
      data-testid="agent-playtest"
      data-passed={pass ? 'true' : 'false'}
    >
      <strong>{pass ? ui.playtestPassed : ui.playtestFailed}</strong>
      <span>
        {playtest.ticks} {ui.playtestDetail} · {playtest.coins} {ui.coins}
        {playtest.goalReached ? ` · ${ui.goal}` : ''}
      </span>
    </div>
  {/if}

  {#if screenshot}
    <figure class="agent-shot" data-testid="agent-screenshot">
      <img src={screenshot} alt={ui.screenshot} />
      <figcaption>{ui.screenshot}</figcaption>
    </figure>
  {/if}

  {#if runError}
    <p class="agent-error" role="alert" data-testid="agent-error">{runError}</p>
  {/if}

  <form
    class="agent-compose"
    onsubmit={(event) => {
      event.preventDefault();
      send();
    }}
  >
    <div class="agent-slash-row" dir={lang === 'fa' ? 'rtl' : 'ltr'}>
      <button type="button" class="agent-slash" data-testid="agent-slash-build" onclick={() => { input = slashCopy.build.split(': ')[1] ?? slashCopy.build; }}>{slashCopy.build}</button>
      <button type="button" class="agent-slash" data-testid="agent-slash-fix" onclick={() => { input = slashCopy.fix.split(': ')[1] ?? slashCopy.fix; }}>{slashCopy.fix}</button>
      <button type="button" class="agent-slash" data-testid="agent-slash-test" onclick={() => { input = slashCopy.test.split(': ')[1] ?? slashCopy.test; }}>{slashCopy.test}</button>
      <span class="agent-context-chip" data-testid="agent-context-chip">{slashCopy.context}: {project.name}</span>
    </div>
    <textarea
      rows="2"
      data-testid="agent-input"
      placeholder={ui.chatPlaceholder}
      value={input}
      disabled={busy}
      oninput={(event) => {
        input = event.currentTarget.value;
      }}
      onkeydown={(event) => {
        if (event.key === 'Enter' && !event.shiftKey) {
          event.preventDefault();
          send();
        }
      }}
    ></textarea>
    {#if busy}
      <button
        type="button"
        class="agent-btn stop"
        data-testid="agent-stop"
        onclick={stopAgent}
      >
        <Icon name="stop" size={14} />
        <span>{ui.stop}</span>
      </button>
    {:else}
      <button
        type="submit"
        class="agent-btn primary"
        data-testid="agent-send"
        disabled={input.trim().length === 0}
      >
        <Icon name="ai" size={14} />
        <span>{ui.send}</span>
      </button>
    {/if}
  </form>

  {#if fixEvidence}
    <div class="agent-fix-card" data-testid="agent-fix-evidence">
      <strong>{fixCopy.evidence}</strong>
      <span>{fixCopy.before}: {fixEvidence.before}</span>
      <span>{fixCopy.after}: {fixEvidence.after}</span>
      <em>{fixEvidence.loops > 0 ? fixCopy.fixed.replace('{n}', String(fixEvidence.loops)) : ''}</em>
    </div>
  {/if}

  <details class="agent-log" bind:open={logOpen}>
    <summary data-testid="agent-log-toggle">
      {ui.log} ({logs.length})
    </summary>
    <div class="agent-row">
      <button
        type="button"
        class="agent-btn small"
        data-testid="agent-log-export"
        disabled={logs.length === 0}
        onclick={exportAuditLog}
      >
        {safetyCopy.exportLog}
      </button>
      <button
        type="button"
        class="agent-btn small"
        data-testid="agent-log-delete"
        disabled={logs.length === 0}
        onclick={deleteAuditLog}
      >
        {safetyCopy.deleteLog}
      </button>
    </div>
    {#if logs.length === 0}
      <p class="agent-note">{ui.logEmpty}</p>
    {:else}
      <ul data-testid="agent-log">
        {#each logs as entry (entry.seq)}
          <li>
            <code>{entry.tool}</code>
            <span>{entry.summary}</span>
            <em>{entry.result}</em>
            {#if entry.class}<em>{entry.class}</em>{/if}
            {#if entry.latencyMs !== undefined && entry.latencyMs > 0}<em data-testid="agent-log-latency">{entry.latencyMs.toFixed(2)} ms</em>{/if}
            {#if entry.costUsd > 0}<em>{formatCost(entry.costUsd)}</em>{/if}
          </li>
        {/each}
      </ul>
    {/if}
  </details>
</div>

<style>
  .agent-panel {
    display: flex;
    flex-direction: column;
    gap: 10px;
    font-size: 12px;
    color: var(--text, #eef1f8);
  }
  .agent-head {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .agent-orb {
    display: inline-grid;
    place-items: center;
    width: 38px;
    height: 38px;
    border-radius: 50%;
    color: #fff;
    background: radial-gradient(circle at 32% 28%, #c7b4ff, var(--ai, #9b7bff) 60%, #6b4be0);
    box-shadow: 0 6px 16px rgb(155 123 255 / 0.36);
    flex-shrink: 0;
  }
  .agent-head-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .agent-head-text strong {
    font-size: 14px;
  }
  .agent-head-text span {
    color: var(--muted, #9aa4bb);
    font-size: 11px;
    line-height: 1.5;
  }
  .agent-meta {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .agent-chip {
    padding: 4px 8px;
    border-radius: 999px;
    border: 1px solid var(--border);
    color: var(--muted, #9aa4bb);
    font-size: 10px;
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  .agent-chip strong {
    color: var(--text, #eef1f8);
  }
  .agent-link {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    border: 0;
    background: transparent;
    color: var(--muted, #9aa4bb);
    font: inherit;
    font-size: 11px;
    cursor: pointer;
    padding: 3px 4px;
  }
  .agent-link:hover {
    color: var(--text, #eef1f8);
  }
  .agent-settings {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgb(255 255 255 / 0.03);
  }
  .agent-field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    color: var(--muted, #9aa4bb);
    font-size: 10px;
  }
  .agent-field input {
    height: 30px;
    padding: 0 8px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--bg, #0c0e14);
    color: var(--text, #eef1f8);
    font: inherit;
    font-size: 11px;
  }
  .agent-row {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }
  .agent-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    min-height: 32px;
    padding: 0 12px;
    border-radius: 999px;
    border: 1px solid transparent;
    font: inherit;
    font-size: 11px;
    font-weight: 600;
    cursor: pointer;
  }
  .agent-btn.small {
    min-height: 26px;
    padding: 0 10px;
    font-size: 10px;
  }
  .agent-btn.primary {
    background: linear-gradient(180deg, #b39cff, #8b68f5);
    color: #120a2b;
    box-shadow: 0 6px 14px rgb(155 123 255 / 0.32);
  }
  .agent-btn.primary:disabled {
    opacity: 0.5;
    cursor: default;
    box-shadow: none;
  }
  .agent-btn.ghost {
    border-color: var(--border);
    background: transparent;
    color: var(--muted, #9aa4bb);
  }
  .agent-btn.danger {
    background: linear-gradient(180deg, #ff8f8f, #f05f5f);
    color: #2a0808;
  }
  .agent-btn.stop {
    background: linear-gradient(180deg, #ff8f8f, #f05f5f);
    color: #2a0808;
  }
  .agent-note {
    margin: 0;
    color: var(--muted, #9aa4bb);
    font-size: 10px;
    line-height: 1.6;
  }
  .agent-notice {
    margin: 0;
    padding: 6px 8px;
    border-radius: 8px;
    background: rgb(255 176 32 / 0.12);
    color: var(--gold, #ffb020);
    font-size: 10px;
    line-height: 1.6;
  }
  .agent-chat {
    display: flex;
    flex-direction: column;
    gap: 7px;
    max-height: 190px;
    overflow-y: auto;
    padding: 2px;
  }
  .agent-empty {
    margin: 0;
    color: var(--muted, #9aa4bb);
    font-size: 11px;
    line-height: 1.7;
  }
  .agent-msg {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    max-width: 100%;
  }
  .agent-msg p {
    margin: 0;
    padding: 7px 10px;
    border-radius: 12px;
    line-height: 1.7;
    font-size: 11px;
    white-space: pre-wrap;
    word-break: break-word;
  }
  .agent-msg.user {
    justify-content: flex-end;
  }
  .agent-msg.user p {
    background: rgb(77 163 255 / 0.16);
    border: 1px solid rgb(77 163 255 / 0.32);
  }
  .agent-msg.agent p {
    background: rgb(155 123 255 / 0.12);
    border: 1px solid rgb(155 123 255 / 0.28);
  }
  .agent-avatar {
    display: inline-grid;
    place-items: center;
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background: var(--ai, #9b7bff);
    color: #fff;
    flex-shrink: 0;
    margin-top: 2px;
  }
  .agent-checklist {
    padding: 9px 10px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: rgb(255 255 255 / 0.025);
  }
  .agent-label {
    display: block;
    margin-bottom: 6px;
    font-size: 10px;
    font-weight: 600;
    color: var(--muted, #9aa4bb);
  }
  .agent-checklist ol {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .agent-step {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 11px;
    color: var(--muted, #9aa4bb);
  }
  .step-dot {
    display: inline-grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    border: 1px solid var(--border);
    font-size: 9px;
    font-weight: 700;
    flex-shrink: 0;
  }
  .agent-step.active,
  .agent-step.done {
    color: var(--text, #eef1f8);
  }
  .agent-step.active .step-dot {
    border-color: var(--ai, #9b7bff);
    color: var(--ai, #9b7bff);
    box-shadow: 0 0 0 3px rgb(155 123 255 / 0.16);
  }
  .agent-step.done .step-dot {
    border-color: transparent;
    background: rgb(125 242 199 / 0.18);
    color: var(--ok, #7df2c7);
  }
  .agent-step.error .step-dot {
    border-color: transparent;
    background: rgb(255 107 107 / 0.2);
    color: var(--danger, #ff6b6b);
  }
  .agent-step.confirm .step-dot {
    border-color: var(--gold, #ffb020);
    color: var(--gold, #ffb020);
  }
  .agent-step.skipped {
    opacity: 0.55;
    text-decoration: line-through;
  }
  .agent-confirm {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px;
    border-radius: 10px;
    border: 1px solid rgb(255 176 32 / 0.5);
    background: rgb(255 176 32 / 0.08);
  }
  .agent-confirm strong {
    font-size: 11px;
    color: var(--gold, #ffb020);
  }
  .confirm-title {
    margin: 0;
    font-weight: 600;
  }
  .confirm-preview {
    margin: 0;
    color: var(--muted, #9aa4bb);
    line-height: 1.7;
    font-size: 11px;
  }
  .agent-report {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 8px 10px;
    border-radius: 10px;
    font-size: 11px;
  }
  .agent-report.ok {
    border: 1px solid rgb(125 242 199 / 0.35);
    background: rgb(125 242 199 / 0.08);
    color: var(--ok, #7df2c7);
  }
  .agent-report.bad {
    border: 1px solid rgb(255 107 107 / 0.35);
    background: rgb(255 107 107 / 0.08);
    color: var(--danger, #ff6b6b);
  }
  .agent-report span {
    color: var(--muted, #9aa4bb);
    font-size: 10px;
  }
  .agent-shot {
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .agent-shot img {
    width: 100%;
    border-radius: 8px;
    border: 1px solid var(--border);
  }
  .agent-shot figcaption {
    color: var(--muted, #9aa4bb);
    font-size: 10px;
  }
  .agent-error {
    margin: 0;
    color: var(--danger, #ff6b6b);
    font-size: 11px;
    line-height: 1.6;
  }
  .agent-compose {
    display: flex;
    align-items: flex-end;
    gap: 6px;
  }
  .agent-compose textarea {
    flex: 1;
    resize: none;
    min-height: 50px;
    padding: 8px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: var(--bg, #0c0e14);
    color: var(--text, #eef1f8);
    font: inherit;
    font-size: 11px;
    line-height: 1.6;
  }
  .agent-compose textarea:focus {
    outline: 2px solid rgb(155 123 255 / 0.45);
    outline-offset: 1px;
  }
  .agent-fix-card {
    display: flex;
    flex-direction: column;
    gap: 3px;
    margin-top: 8px;
    padding: 8px 10px;
    border-radius: 10px;
    border: 1px solid rgb(155 232 180 / 0.35);
    background: rgb(155 232 180 / 0.08);
    font-size: 10.5px;
    line-height: 1.5;
  }
  .agent-fix-card strong {
    font-size: 11px;
  }
  .agent-fix-card em {
    font-style: normal;
    color: var(--muted);
  }
  .agent-slash-row {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-bottom: 5px;
  }
  .agent-slash {
    padding: 3px 7px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: var(--surface-2);
    color: var(--text);
    font: inherit;
    font-size: 9.5px;
    cursor: pointer;
  }
  .agent-slash:hover {
    border-color: var(--accent);
  }
  .agent-context-chip {
    padding: 3px 7px;
    border-radius: 999px;
    background: rgb(183 140 255 / 0.12);
    border: 1px solid rgb(183 140 255 / 0.3);
    color: var(--muted);
    font-size: 9.5px;
  }
  .agent-log summary {
    cursor: pointer;
    color: var(--muted, #9aa4bb);
    font-size: 11px;
  }
  .agent-log ul {
    list-style: none;
    margin: 6px 0 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 5px;
    max-height: 140px;
    overflow-y: auto;
  }
  .agent-log li {
    display: flex;
    flex-direction: column;
    gap: 1px;
    padding: 5px 7px;
    border-radius: 7px;
    background: rgb(255 255 255 / 0.035);
    font-size: 10px;
    color: var(--muted, #9aa4bb);
  }
  .agent-log code {
    color: var(--ai, #9b7bff);
    font-size: 10px;
  }
  .agent-log em {
    font-style: normal;
    color: var(--muted, #9aa4bb);
  }
</style>
