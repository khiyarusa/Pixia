// Typed game API declarations + fa/en hover docs for direct-code mode (stage 19).
// Mirrors the sandboxed worker bridge in scriptRuntime.ts; API version 1.

export interface GameApiDoc {
  name: string;
  signature: string;
  fa: string;
  en: string;
}

export const GAME_API_VERSION = 1;

export const GAME_API_DTS = `// Pixia game API v1 — typed declarations (fa/en docs in editor hover)
interface GameApi {
  readonly apiVersion: number;
  /** ثبت شنونده برای رخداد بازی. / Register a handler for a game trigger. */
  on(trigger: 'start' | 'update' | 'collect' | 'healthZero', handler: (ctx: EventCtx) => void): void;
  on(trigger: 'key' | 'keyPressed', key: 'left' | 'right' | 'up' | 'down' | 'jump' | 'run', handler: (ctx: EventCtx) => void): void;
  on(trigger: 'collide' | 'enter' | 'exit', tag: string, handler: (ctx: EventCtx) => void): void;
  on(trigger: 'event', name: string, handler: (ctx: EventCtx) => void): void;
  on(trigger: 'variable', name: string, handler: (ctx: EventCtx) => void): void;
  on(trigger: 'timer', seconds: number, handler: (ctx: EventCtx) => void): void;
  variables: {
    /** خواندن مقدار متغیر / Read a variable value */
    get(name: string): number | boolean | string;
    /** مقدار عددی را می‌گذارد / Set a numeric variable */
    set(name: string, value: number): void;
    /** عدد را اضافه می‌کند / Add to a numeric variable */
    add(name: string, amount: number): void;
    sub(name: string, amount: number): void;
    mul(name: string, factor: number): void;
    div(name: string, divisor: number): void;
    /** عدد تصادفی معین بین کمینه و بیشینه / Deterministic random in [min, max] */
    random(name: string, min: number, max: number): void;
  };
  events: { broadcast(name: string): void };
  /** ساختن نمونه از موجودیت / Spawn an entity by name */
  spawn(name: string, x: number, y: number, spread?: number): void;
  self: {
    tweenTo(x: number, y: number, seconds: number): void;
    damage(amount: number): void;
    destroy(): void;
    moveWithKeys(speed: number): void;
    jump(power: number): void;
    patrol(speed: number): void;
  };
  sound: {
    play(clip: string, volume?: number): void;
    stop(clip: string): void;
    music(clip: string, crossfade?: number): void;
  };
  camera: {
    shake(strength: number, seconds: number): void;
    pan(x: number, y: number, seconds: number): void;
    zoom(zoom: number, seconds: number): void;
    follow(target: string): void;
  };
  reachGoal(): void;
  scene: { change(nameOrId: string | number): void };
  log(...args: unknown[]): void;
}
interface EventCtx {
  tick: number;
  behaviour: string;
  entity: number | null;
  other: number | null;
  key: string;
  name: string;
  value: number | boolean | string | undefined;
}
declare const game: GameApi;
`;

export const GAME_API_DOCS: GameApiDoc[] = [
  {
    name: 'on',
    signature: "game.on('start' | 'update' | 'collect' | 'healthZero', fn)",
    fa: 'شنونده برای رخداد بازی ثبت می‌کند: start، update هر فریم، collect، healthZero؛ یا با کلید/برچسب/نام رخداد و timer.',
    en: "Registers a handler: 'start', 'update' every tick, 'collect', 'healthZero', or keyed variants key/enter/exit/event/variable/timer.",
  },
  {
    name: 'variables',
    signature: 'game.variables.get/set/add/sub/mul/div/random',
    fa: 'خواندن یا تغییر متغیر عددی از راه دستورهای موتور (با واگرد و تکرارپذیر).',
    en: 'Read or change numeric variables through engine actions (undoable and deterministic).',
  },
  {
    name: 'events',
    signature: 'game.events.broadcast(name)',
    fa: 'رخداد سراسری می‌فرستد تا کارت‌ها و کدهای دیگر با OnEvent آن را بگیرند.',
    en: 'Broadcasts a global event so other cards and scripts listening with OnEvent receive it.',
  },
  {
    name: 'spawn',
    signature: 'game.spawn(name, x, y, spread?)',
    fa: 'یک نمونه از موجودیت هم‌نام را در مختصات صحنه می‌سازد.',
    en: 'Spawns an instance of the named entity at scene coordinates.',
  },
  {
    name: 'self',
    signature: 'game.self.tweenTo/damage/destroy/moveWithKeys/jump/patrol',
    fa: 'کارهای روی همین رفتار/موجودیت: حرکت نرم، آسیب، نابودی، حرکت با کلید، پرش و گشت.',
    en: 'Acts on this behaviour owner: tween, damage, destroy, keyboard movement, jump and patrol.',
  },
  {
    name: 'sound',
    signature: 'game.sound.play/stop/music',
    fa: 'پخش یا قطع جلوه صوتی و موسیقی از کتابخانهٔ پروژه.',
    en: 'Plays or stops SFX and music clips from the project sound library.',
  },
  {
    name: 'camera',
    signature: 'game.camera.shake/pan/zoom/follow',
    fa: 'لرزش، چرخش نگاه، زوم و دنبال‌کردن دوربین.',
    en: 'Camera shake, pan, zoom and follow targets.',
  },
  {
    name: 'reachGoal',
    signature: 'game.reachGoal()',
    fa: 'مرحله را برنده اعلام می‌کند.',
    en: 'Marks the current level as won.',
  },
  {
    name: 'scene',
    signature: 'game.scene.change(nameOrId)',
    fa: 'رفتن به صحنهٔ دیگر با نام یا شناسه.',
    en: 'Switches to another scene by name or id.',
  },
  {
    name: 'log',
    signature: 'game.log(...args)',
    fa: 'پیام در پنل کنسول بازی چاپ می‌کند.',
    en: 'Prints a message to the in-game console panel.',
  },
];

export const SCRIPT_STARTER = `// وقتی بازی شروع می‌شود، یک پیام در کنسول چاپ کن.
game.on('start', () => {
  game.log('ready');
});
`;
