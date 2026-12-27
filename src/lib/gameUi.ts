// Data-driven runtime UI renderer (stage 17): draws IR UiScreen widget trees
// (menu / HUD / pause / win / lose / settings) with anchors + safe area,
// fa RTL mirroring, deterministic bindings from Rust/WASM, and keyboard/gamepad
// focus navigation. DOM is only the presentation layer; widget truth is IR.
import type {
  AssetDto,
  IdDto,
  UiActionDto,
  UiBindingDto,
  UiScreenDto,
  UiScreenKindDto,
  UiWidgetDto,
} from './bridge';
import type { Lang } from './i18n';

export const UI_FRAME_WIDTH = 1600;
export const UI_FRAME_HEIGHT = 900;

export interface UiCopy {
  projectName: string;
  start: string;
  startSubtitle: string;
  startHint: string;
  controls: string;
  coins: string;
  hearts: string;
  timer: string;
  winTitle: string;
  winSubtitle: string;
  replay: string;
  goal: string;
  language: string;
  settings: string;
  back: string;
  resume: string;
  restart: string;
  pauseTitle: string;
  loseTitle: string;
  mainMenu: string;
  volumeUp: string;
  volumeDown: string;
}

export interface UiBindingValue {
  id: number;
  text: string;
  value: number;
  max: number;
  visible: boolean;
}

export interface UiBindingsState {
  screens: Array<{ id: number; widgets: UiBindingValue[] }>;
  paused: boolean;
  tick: number;
  goal: boolean;
  health: number;
  maxHealth: number;
}

export interface GameUiCallbacks {
  getLang: () => Lang;
  getCopy: () => UiCopy;
  getBindings: () => string;
  engineAction: (widgetId: number) => number;
  onMenuStart: () => void;
  onReplay: () => void;
  onGoMenu: () => void;
  onToggleLanguage: () => void;
  onAdjustVolume: (delta: number) => void;
  resolveImage?: (assetId: IdDto) => string | undefined;
  resolveVariableIndex?: (variableId: IdDto) => number;
  variableIds?: IdDto[];
}

interface WidgetRuntime {
  widget: UiWidgetDto;
  element: HTMLElement;
  valueElement: HTMLElement | null;
  heartElements: HTMLElement[];
  barFill: HTMLElement | null;
}

const HEART_SVG =
  '<svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 21s-7.5-4.6-9.6-9.1C.9 8.3 3 5 6.4 5c2 0 3.7 1.1 4.6 2.6h2C13.9 6.1 15.6 5 17.6 5 21 5 23.1 8.3 21.6 11.9 19.5 16.4 12 21 12 21z"/></svg>';
const COIN_SVG =
  '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M12 7v10M9.5 9.5h4a1.5 1.5 0 0 1 0 3h-3a1.5 1.5 0 0 0 0 3h4"/></svg>';

function defaultScreens(
  copy: UiCopy,
  assets: readonly AssetDto[],
  project: { nextId: number; assets: AssetDto[] },
  variableIds: number[],
): UiScreenDto[] {
  // Fallback for legacy projects without IR UI screens (keeps old runnable
  // projects alive; new projects/templates carry real UiScreen trees).
  let id = project.nextId + 10000;
  const next = () => id++;
  const mainMenuId = id++;
  const hudId = id++;
  const winId = id++;
  const menuWidgets: UiWidgetDto[] = [
    {
      id: next(),
      name: 'menu-title',
      kind: 'text',
      x: 0,
      y: 200,
      width: 640,
      height: 64,
      anchor: 'topCenter',
      text: copy.start,
      textEn: copy.start,
      action: { type: 'none' },
      style: 'primary',
      fontSize: 40,
      visible: true,
    },
  ];
  if (copy.startSubtitle) {
    menuWidgets.push({
      id: next(),
      name: 'menu-subtitle',
      kind: 'text',
      x: 0,
      y: 280,
      width: 700,
      height: 34,
      anchor: 'topCenter',
      text: copy.startSubtitle,
      textEn: copy.startSubtitle,
      action: { type: 'none' },
      style: 'secondary',
      fontSize: 18,
      visible: true,
    });
  }
  menuWidgets.push({
    id: next(),
    name: 'start',
    kind: 'button',
    x: 0,
    y: 400,
    width: 250,
    height: 56,
    anchor: 'topCenter',
    text: copy.start,
    textEn: copy.start,
    action: { type: 'startGame' },
    style: 'primary',
    fontSize: 20,
    visible: true,
  });
  const hudWidgets: UiWidgetDto[] = [];
  const hasHearts = assets.some((asset) => asset.name === 'Heart') || copy.hearts !== '';
  if (hasHearts) {
    hudWidgets.push({
      id: next(),
      name: 'hearts',
      kind: 'bar',
      x: 24,
      y: 22,
      width: 132,
      height: 28,
      anchor: 'topLeft',
      text: '',
      binding: { type: 'hearts' },
      action: { type: 'none' },
      style: 'secondary',
      fontSize: 16,
      visible: true,
      maxValue: 3,
    });
  }
  hudWidgets.push({
    id: next(),
    name: 'coins',
    kind: 'text',
    x: 24,
    y: 22,
    width: 150,
    height: 28,
    anchor: 'topRight',
    text: copy.coins,
    textEn: copy.coins,
    binding: { type: 'variable', variable: variableIds[0] ?? 0 },
    action: { type: 'none' },
    style: 'primary',
    fontSize: 18,
    visible: true,
  });
  return [
    {
      id: mainMenuId,
      name: 'Main Menu',
      kind: 'mainMenu',
      widgets: menuWidgets,
    },
    {
      id: hudId,
      name: 'HUD',
      kind: 'hud',
      widgets: hudWidgets,
    },
    {
      id: winId,
      name: 'Win',
      kind: 'win',
      widgets: [
        {
          id: next(),
          name: 'win-title',
          kind: 'text',
          x: 0,
          y: 210,
          width: 520,
          height: 62,
          anchor: 'topCenter',
          text: copy.winTitle,
          textEn: copy.winTitle,
          action: { type: 'none' },
          style: 'primary',
          fontSize: 44,
          visible: true,
        },
        {
          id: next(),
          name: 'win-coins',
          kind: 'text',
          x: 0,
          y: 340,
          width: 280,
          height: 40,
          anchor: 'topCenter',
          text: copy.coins,
          textEn: copy.coins,
          binding: { type: 'variable', variable: variableIds[0] ?? 0 },
          action: { type: 'none' },
          style: 'secondary',
          fontSize: 22,
          visible: true,
        },
        {
          id: next(),
          name: 'replay',
          kind: 'button',
          x: 0,
          y: 420,
          width: 250,
          height: 54,
          anchor: 'topCenter',
          text: copy.replay,
          textEn: copy.replay,
          action: { type: 'startGame' },
          style: 'primary',
          fontSize: 18,
          visible: true,
        },
      ],
    },
  ];
}

export class GameUiController {
  private readonly container: HTMLElement;
  private readonly screens: UiScreenDto[];
  private readonly callbacks: GameUiCallbacks;
  private readonly layer: HTMLElement;
  private frame: HTMLElement | null = null;
  private root: HTMLElement | null = null;
  private readonly widgetRuntimes = new Map<number, WidgetRuntime>();
  private buttons: HTMLButtonElement[] = [];
  private focused = -1;
  private currentScreenKey = '';
  private phase: 'menu' | 'play' = 'menu';
  private settingsOpen = false;
  private paused = false;
  private goal = false;
  private health = 0;
  private maxHealth = 0;
  private lastBindings: UiBindingsState | null = null;
  private lang: Lang = 'fa';
  private disposed = false;
  private gamepadPrevious: boolean[] = [];
  private readonly onKeyDown: (event: KeyboardEvent) => void;
  private readonly onResize: () => void;
  private gamepadTimer: number | null = null;

  constructor(
    container: HTMLElement,
    screens: UiScreenDto[],
    assets: AssetDto[],
    projectMeta: { nextId: number; assets: AssetDto[] },
    callbacks: GameUiCallbacks,
  ) {
    this.container = container;
    this.callbacks = callbacks;
    const copy = callbacks.getCopy();
    this.screens =
      screens.length > 0
        ? screens
        : defaultScreens(copy, assets, projectMeta, callbacks.variableIds ?? []);
    this.layer = document.createElement('div');
    this.layer.className = 'game-ui-layer';
    this.layer.setAttribute('data-testid', 'runtime-ui');
    container.appendChild(this.layer);
    this.onKeyDown = (event) => this.handleKey(event);
    this.onResize = () => this.layout();
    window.addEventListener('keydown', this.onKeyDown);
    window.addEventListener('resize', this.onResize);
    this.gamepadTimer = window.setInterval(() => this.pollGamepad(), 120);
    this.layout();
    this.refresh();
  }

  setPhase(phase: 'menu' | 'play'): void {
    this.phase = phase;
    if (phase === 'menu') this.settingsOpen = false;
    this.refresh();
  }

  setLanguage(lang: Lang): void {
    this.lang = lang;
    this.currentScreenKey = '';
    this.refresh();
  }

  refresh(): void {
    if (this.disposed) return;
    this.lang = this.callbacks.getLang();
    let parsed: UiBindingsState | null = null;
    try {
      parsed = JSON.parse(this.callbacks.getBindings()) as UiBindingsState;
    } catch {
      parsed = null;
    }
    this.lastBindings = parsed;
    this.paused = parsed?.paused ?? false;
    this.goal = parsed?.goal ?? false;
    this.health = parsed?.health ?? 0;
    this.maxHealth = parsed?.maxHealth ?? 0;
    if (this.phase === 'menu') {
      this.paused = false;
      this.goal = false;
    }
    if (this.phase === 'play' && this.goal) this.settingsOpen = false;
    const screen = this.activeScreen();
    const key = screen
      ? `${screen.id}:${this.lang}:${this.settingsOpen ? 'settings' : screen.kind}`
      : 'none';
    if (key !== this.currentScreenKey) {
      this.currentScreenKey = key;
      this.renderScreen(screen);
    }
    this.updateDynamic();
  }

  /** Called after an engine action to refresh pause/win/settings state. */
  handleEngineResult(code: number): void {
    if (code === 7) {
      this.callbacks.onMenuStart();
      return;
    }
    this.refresh();
  }

  private activeScreen(): UiScreenDto | null {
    const byKind = (kind: UiScreenKindDto): UiScreenDto | null =>
      this.screens.find((screen) => screen.kind === kind) ?? null;
    if (this.settingsOpen) {
      const settings = byKind('settings');
      if (settings) return settings;
      this.settingsOpen = false;
    }
    if (this.phase === 'menu') return byKind('mainMenu') ?? byKind('hud');
    if (this.goal) return byKind('win') ?? byKind('hud');
    if (this.maxHealth > 0 && this.health <= 0.001) {
      return byKind('lose') ?? byKind('pause') ?? byKind('hud');
    }
    if (this.paused) return byKind('pause') ?? byKind('hud');
    return byKind('hud');
  }

  private copyFor(widget: UiWidgetDto): string {
    if (this.lang === 'en' && widget.textEn !== undefined && widget.textEn !== '') {
      return widget.textEn;
    }
    return widget.text;
  }

  private testIdForWidget(screen: UiScreenDto, widget: UiWidgetDto): string | null {
    if (widget.name === 'start') return 'runtime-start';
    if (widget.name === 'audio-start-hint') return 'audio-start-hint';
    if (widget.name === 'replay') return 'runtime-replay';
    if (screen.kind === 'win' && widget.name === 'win-coins') return 'runtime-win-coins';
    if (screen.kind === 'hud' && widget.name === 'hearts') return 'hud-hearts';
    if (screen.kind === 'hud' && widget.name === 'coins') {
      const binding = widget.binding;
      if (binding && binding.type === 'variable') {
        const index = this.callbacks.resolveVariableIndex?.(binding.variable) ?? binding.variable;
        return `hud-var-${index}`;
      }
      return 'hud-var-0';
    }
    if (widget.kind === 'button') return `ui-${widget.name}`;
    return `ui-widget-${widget.name}`;
  }

  private renderScreen(screen: UiScreenDto | null): void {
    this.layer.innerHTML = '';
    this.frame = null;
    this.root = null;
    this.widgetRuntimes.clear();
    this.buttons = [];
    this.focused = -1;
    if (!screen) {
      const loading = document.createElement('div');
      loading.className = 'runtime-loading';
      this.layer.appendChild(loading);
      return;
    }
    const frame = document.createElement('div');
    frame.className = 'game-ui-frame';
    const root = document.createElement('div');
    root.className = `game-ui-screen gui-kind-${screen.kind}`;
    root.setAttribute('dir', this.lang === 'fa' ? 'rtl' : 'ltr');
    if (screen.kind === 'hud') {
      root.classList.add('runtime-hud');
      root.setAttribute('data-testid', 'runtime-hud');
    } else if (screen.kind === 'mainMenu') {
      root.classList.add('runtime-screen', 'start-screen');
      root.setAttribute('data-testid', 'runtime-start-screen');
    } else if (screen.kind === 'win') {
      root.classList.add('runtime-screen', 'win-screen');
      root.setAttribute('data-testid', 'runtime-win');
    } else if (screen.kind === 'pause') {
      root.classList.add('runtime-screen', 'pause-screen');
      root.setAttribute('data-testid', 'runtime-pause');
    } else if (screen.kind === 'lose') {
      root.classList.add('runtime-screen', 'lose-screen');
      root.setAttribute('data-testid', 'runtime-lose');
    } else if (screen.kind === 'settings') {
      root.classList.add('runtime-screen', 'settings-screen');
      root.setAttribute('data-testid', 'runtime-settings');
    }
    frame.appendChild(root);
    this.layer.appendChild(frame);
    this.frame = frame;
    this.root = root;
    const mirror = this.lang === 'fa';

    for (const widget of screen.widgets) {
      if (!widget.visible) continue;
      const element = this.createElementFor(screen, widget, mirror);
      if (!element) continue;
      root.appendChild(element);
    }
    this.layout();
    this.attachPointerHandlers(root);
    const buttons = [...root.querySelectorAll<HTMLButtonElement>('button.gui-btn')];
    this.buttons = buttons;
    if (buttons.length > 0) {
      this.focused = 0;
      buttons[0]?.focus({ preventScroll: true });
    }
  }

  private createElementFor(
    screen: UiScreenDto,
    widget: UiWidgetDto,
    mirror: boolean,
  ): HTMLElement | null {
    const rect = this.logicalRect(widget, mirror);
    const style = (el: HTMLElement) => {
      el.style.position = 'absolute';
      el.style.left = `${(rect.left / UI_FRAME_WIDTH) * 100}%`;
      el.style.top = `${(rect.top / UI_FRAME_HEIGHT) * 100}%`;
      el.style.width = `${(rect.width / UI_FRAME_WIDTH) * 100}%`;
      el.style.height = `${(rect.height / UI_FRAME_HEIGHT) * 100}%`;
      el.style.fontSize = `calc(var(--ui-scale, 1) * ${widget.fontSize}px)`;
    };
    const runtime: WidgetRuntime = {
      widget,
      element: document.createElement('div'),
      valueElement: null,
      heartElements: [],
      barFill: null,
    };
    if (widget.kind === 'button') {
      const button = document.createElement('button');
      button.type = 'button';
      button.className = `gui-btn ${widget.style}`;
      const testId = this.testIdForWidget(screen, widget);
      if (testId) button.setAttribute('data-testid', testId);
      button.textContent = this.copyFor(widget);
      button.setAttribute('aria-label', this.copyFor(widget));
      style(button);
      button.addEventListener('click', (event) => {
        event.stopPropagation();
        this.activateWidget(widget);
      });
      runtime.element = button;
      this.widgetRuntimes.set(widget.id, runtime);
      return button;
    }
    const box = document.createElement('div');
    const testId = this.testIdForWidget(screen, widget);
    if (testId) box.setAttribute('data-testid', testId);
    if (widget.kind === 'text') {
      box.className = `gui-text ${widget.style}${widget.name === 'menu-title' || widget.name === 'win-title' || widget.name === 'pause-title' || widget.name === 'lose-title' || widget.name === 'settings-title' ? ' gui-heading' : ''}`;
      if (widget.name.endsWith('-title')) {
        const heading = document.createElement('h2');
        heading.textContent = this.copyFor(widget);
        box.appendChild(heading);
        runtime.valueElement = heading;
      } else {
        const label = document.createElement('span');
        label.className = 'gui-text-label';
        const value = document.createElement('strong');
        value.className = 'gui-text-value';
        if (widget.binding) {
          box.classList.add('gui-bound');
          if (widget.name === 'coins' || widget.name === 'win-coins') {
            const icon = document.createElement('span');
            icon.className = 'gui-coin-icon';
            icon.innerHTML = COIN_SVG;
            box.appendChild(icon);
          }
          box.appendChild(label);
          box.appendChild(value);
          label.textContent = this.copyFor(widget);
          runtime.valueElement = value;
        } else {
          box.textContent = this.copyFor(widget);
          runtime.valueElement = box;
        }
      }
      box.classList.add('gui-widget', 'gui-text-widget');
    } else if (widget.kind === 'bar' && widget.binding?.type === 'hearts') {
      box.className = 'gui-widget hud-hearts gui-hearts-widget';
      const max = Math.max(1, Math.round(widget.maxValue ?? 3));
      for (let i = 0; i < max; i += 1) {
        const pip = document.createElement('span');
        pip.className = 'hud-heart on';
        pip.innerHTML = HEART_SVG;
        box.appendChild(pip);
        runtime.heartElements.push(pip);
      }
    } else if (widget.kind === 'bar') {
      box.className = 'gui-widget gui-bar-widget';
      const track = document.createElement('div');
      track.className = 'gui-bar-track';
      const fill = document.createElement('div');
      fill.className = 'gui-bar-fill';
      track.appendChild(fill);
      box.appendChild(track);
      runtime.barFill = fill;
    } else if (widget.kind === 'image') {
      box.className = 'gui-widget gui-image-widget';
      const url = widget.image !== undefined ? this.callbacks.resolveImage?.(widget.image) : undefined;
      if (url) {
        const img = document.createElement('img');
        img.src = url;
        img.alt = '';
        img.draggable = false;
        box.appendChild(img);
      } else {
        box.classList.add('gui-image-placeholder');
      }
    } else {
      box.className = 'gui-widget gui-joystick-widget';
      const knob = document.createElement('span');
      knob.className = 'gui-joystick-knob';
      box.appendChild(knob);
    }
    style(box);
    runtime.element = box;
    this.widgetRuntimes.set(widget.id, runtime);
    return box;
  }

  private logicalRect(
    widget: UiWidgetDto,
    mirror: boolean,
  ): { left: number; top: number; width: number; height: number } {
    let anchor = widget.anchor;
    if (mirror) {
      if (anchor === 'topLeft') anchor = 'topRight';
      else if (anchor === 'topRight') anchor = 'topLeft';
      else if (anchor === 'middleLeft') anchor = 'middleRight';
      else if (anchor === 'middleRight') anchor = 'middleLeft';
      else if (anchor === 'bottomLeft') anchor = 'bottomRight';
      else if (anchor === 'bottomRight') anchor = 'bottomLeft';
    }
    let x = widget.x;
    if (mirror && (anchor === 'topCenter' || anchor === 'center' || anchor === 'bottomCenter')) {
      x = -x;
    }
    let left = 0;
    if (anchor === 'topLeft' || anchor === 'middleLeft' || anchor === 'bottomLeft') {
      left = x;
    } else if (anchor === 'topRight' || anchor === 'middleRight' || anchor === 'bottomRight') {
      left = UI_FRAME_WIDTH - x - widget.width;
    } else {
      left = UI_FRAME_WIDTH / 2 + x - widget.width / 2;
    }
    let top = 0;
    if (anchor === 'topLeft' || anchor === 'topCenter' || anchor === 'topRight') {
      top = widget.y;
    } else if (anchor === 'bottomLeft' || anchor === 'bottomCenter' || anchor === 'bottomRight') {
      top = UI_FRAME_HEIGHT - widget.y - widget.height;
    } else {
      top = UI_FRAME_HEIGHT / 2 + widget.y - widget.height / 2;
    }
    return { left, top, width: widget.width, height: widget.height };
  }

  private attachPointerHandlers(root: HTMLElement): void {
    root.querySelectorAll<HTMLElement>('.gui-joystick-widget').forEach((el) => {
      el.addEventListener('pointermove', (event) => {
        if (event.buttons !== 1) return;
        const rect = el.getBoundingClientRect();
        const dx = Math.max(-1, Math.min(1, ((event.clientX - rect.left) / rect.width) * 2 - 1));
        const dy = Math.max(-1, Math.min(1, ((event.clientY - rect.top) / rect.height) * 2 - 1));
        const knob = el.querySelector<HTMLElement>('.gui-joystick-knob');
        if (knob) knob.style.transform = `translate(${dx * 30}%, ${dy * 30}%)`;
      });
      el.addEventListener('pointerup', () => {
        const knob = el.querySelector<HTMLElement>('.gui-joystick-knob');
        if (knob) knob.style.transform = '';
      });
    });
  }

  private updateDynamic(): void {
    if (!this.lastBindings || this.widgetRuntimes.size === 0) return;
    const values = new Map<number, UiBindingValue>();
    for (const screen of this.lastBindings.screens) {
      for (const widget of screen.widgets) values.set(widget.id, widget);
    }
    for (const [id, runtime] of this.widgetRuntimes) {
      const value = values.get(id);
      if (!value) continue;
      runtime.element.style.display = value.visible ? '' : 'none';
      const widget = runtime.widget;
      if (widget.kind === 'text') {
        if (!widget.binding) continue;
        if (runtime.valueElement) {
          if (widget.name === 'win-coins') {
            const label = this.lang === 'en' && widget.textEn ? widget.textEn : widget.text;
            runtime.valueElement.textContent = `${label}: ${value.text}`;
          } else {
            runtime.valueElement.textContent = value.text;
          }
        }
      } else if (widget.kind === 'bar' && widget.binding?.type === 'hearts') {
        const current = Math.ceil(value.value);
        for (let i = 0; i < runtime.heartElements.length; i += 1) {
          runtime.heartElements[i]?.classList.toggle('on', i < current);
        }
      } else if (widget.kind === 'bar' && runtime.barFill) {
        const max = value.max > 0 ? value.max : 1;
        const ratio = Math.max(0, Math.min(1, value.value / max));
        runtime.barFill.style.width = `${(ratio * 100).toFixed(1)}%`;
      }
    }
  }

  private activateWidget(widget: UiWidgetDto): void {
    const action: UiActionDto = widget.action;
    switch (action.type) {
      case 'none':
        return;
      case 'startGame':
        if (this.phase === 'menu') this.callbacks.onMenuStart();
        else this.callbacks.onReplay();
        return;
      case 'openScreen': {
        const target = this.screens.find((screen) => screen.id === action.screen);
        if (target?.kind === 'settings') {
          this.settingsOpen = true;
          this.refresh();
        } else if (target?.kind === 'mainMenu') {
          this.settingsOpen = false;
          this.callbacks.onGoMenu();
        }
        return;
      }
      case 'closeScreen':
        this.settingsOpen = false;
        this.refresh();
        return;
      case 'toggleLanguage':
        this.callbacks.onToggleLanguage();
        this.refresh();
        return;
      case 'volumeUp':
        this.callbacks.onAdjustVolume(0.1);
        return;
      case 'volumeDown':
        this.callbacks.onAdjustVolume(-0.1);
        return;
      default: {
        const code = this.callbacks.engineAction(widget.id);
        this.handleEngineResult(code);
      }
    }
  }

  layout(): void {
    if (!this.frame) return;
    const width = Math.max(1, this.container.clientWidth);
    const height = Math.max(1, this.container.clientHeight);
    const scale = Math.min(width / UI_FRAME_WIDTH, height / UI_FRAME_HEIGHT);
    const frameWidth = UI_FRAME_WIDTH * scale;
    const frameHeight = UI_FRAME_HEIGHT * scale;
    this.frame.style.width = `${frameWidth}px`;
    this.frame.style.height = `${frameHeight}px`;
    this.frame.style.left = `${(width - frameWidth) / 2}px`;
    this.frame.style.top = `${(height - frameHeight) / 2}px`;
    this.frame.style.setProperty('--ui-scale', scale.toFixed(4));
  }

  private overlayActive(): boolean {
    const screen = this.activeScreen();
    return !!screen && screen.kind !== 'hud';
  }

  private handleKey(event: KeyboardEvent): void {
    if (this.disposed || !this.overlayActive()) return;
    const target = event.target;
    if (target instanceof HTMLElement && ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName)) {
      return;
    }
    if (this.buttons.length === 0) return;
    if (event.key === 'Tab' || event.key === 'ArrowDown' || event.key === 'ArrowRight') {
      event.preventDefault();
      this.moveFocus(1);
    } else if (event.key === 'ArrowUp' || event.key === 'ArrowLeft') {
      event.preventDefault();
      this.moveFocus(-1);
    } else if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      const button = this.buttons[this.focused];
      if (button) {
        const widget = this.widgetForButton(button);
        if (widget) this.activateWidget(widget);
        else button.click();
      }
    }
  }

  private widgetForButton(button: HTMLButtonElement): UiWidgetDto | null {
    for (const runtime of this.widgetRuntimes.values()) {
      if (runtime.element === button) return runtime.widget;
    }
    return null;
  }

  private moveFocus(delta: number): void {
    if (this.buttons.length === 0) return;
    this.focused = (this.focused + delta + this.buttons.length) % this.buttons.length;
    this.buttons[this.focused]?.focus({ preventScroll: true });
  }

  private pollGamepad(): void {
    if (this.disposed || !this.overlayActive()) return;
    if (typeof navigator === 'undefined' || typeof navigator.getGamepads !== 'function') return;
    let pad: Gamepad | null = null;
    try {
      pad = [...navigator.getGamepads()].find((item): item is Gamepad => item !== null) ?? null;
    } catch {
      pad = null;
    }
    if (!pad) return;
    const pressed = pad.buttons.map((button) => button.pressed);
    const edge = (index: number): boolean =>
      Boolean(pressed[index]) && !this.gamepadPrevious[index];
    if (edge(14) || edge(15) || edge(13)) this.moveFocus(1);
    if (edge(12)) this.moveFocus(-1);
    if (edge(0)) {
      const button = this.buttons[this.focused];
      if (button) {
        const widget = this.widgetForButton(button);
        if (widget) this.activateWidget(widget);
      }
    }
    this.gamepadPrevious = pressed;
  }

  setSettingsOpen(open: boolean): void {
    this.settingsOpen = open;
    this.refresh();
  }

  dispose(): void {
    this.disposed = true;
    window.removeEventListener('keydown', this.onKeyDown);
    window.removeEventListener('resize', this.onResize);
    if (this.gamepadTimer !== null) window.clearInterval(this.gamepadTimer);
    this.layer.remove();
  }
}
