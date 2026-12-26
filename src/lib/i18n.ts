export type Lang = 'fa' | 'en';
export type ChoiceId = 'template' | 'continue' | 'empty';
export type ToastId = ChoiceId;
export type RailSection = 'scene' | 'assets' | 'behaviour' | 'sound' | 'ai';
export type ToolId = 'select' | 'brush' | 'fill' | 'rect' | 'eraser' | 'eyedropper';

export interface ChoiceCopy {
  badge: string;
  title: string;
  desc: string;
  action: string;
}

export interface EditorCopy {
  projectLabel: string;
  sceneFallback: string;
  homeLabel: string;
  backHomeHint: string;
  undo: string;
  redo: string;
  play: string;
  stop: string;
  export: string;
  close: string;
  rail: Record<RailSection, string>;
  panels: Record<RailSection, string>;
  comingSoon: string;
  sceneSizeLabel: string;
  sceneSizeValue: string;
  zoomIn: string;
  zoomOut: string;
  resetView: string;
  grid: string;
  statusDraft: string;
  statusPlaying: string;
  rendererLabel: string;
  webglLabel: string;
  canvas2dLabel: string;
  assetsPreviewNote: string;
  behaviourPreview: string;
  editorHint: string;
  undoEmpty: string;
  redoEmpty: string;
  saveStub: string;
  playStub: string;
  exportStub: string;
  runtimeLoading: string;
  runtimeError: string;
  runtimeHint: string;
  runtimeOverlayTitle: string;
  fpsLabel: string;
  tickMsLabel: string;
  drawCallsLabel: string;
  tickLabel: string;
  templateName: string;
  emptyName: string;
  tools: Record<ToolId, string>;
  toolsTitle: string;
  layers: Record<'ground' | 'decoration' | 'collision' | 'foreground', string>;
  tilesTitle: string;
  layersTitle: string;
  snap: string;
  dragHint: string;
  tileGrass: string;
  tileSpike: string;
  tileGem: string;
  emptySelection: string;
  selectionTitle: string;
  fieldX: string;
  fieldY: string;
  fieldRotation: string;
  fieldScaleX: string;
  fieldScaleY: string;
  fieldOpacity: string;
  undoDone: string;
  redoDone: string;
  nothingToUndo: string;
  nothingToRedo: string;
  commandFailed: string;
  entityLabel: string;
  dragToPlace: string;
  cmdMove: string;
  cmdResize: string;
  cmdRotate: string;
  cmdPaint: string;
  cmdErase: string;
  cmdFill: string;
  cmdPlace: string;
  cmdDelete: string;
  motorTitle: string;
  addMotor: string;
  addBody: string;
  bodyTitle: string;
  motor: Record<
    | 'moveSpeed'
    | 'jumpPower'
    | 'coyoteTime'
    | 'jumpBuffer'
    | 'maxFall'
    | 'gravity'
    | 'fallMultiplier'
    | 'apexHang',
    string
  >;
  body: Record<'width' | 'height' | 'trigger', string>;
}

export interface Copy {
  langSwitch: string;
  languageLabel: string;
  brandTagline: string;
  eyebrow: string;
  hero: string;
  subtitle: string;
  previewAlt: string;
  creator: string;
  choices: Record<ChoiceId, ChoiceCopy>;
  toast: Record<ToastId, string>;
  editor: EditorCopy;
}

export const CHOICES: readonly ChoiceId[] = ['template', 'continue', 'empty'];

export const COPY: Record<Lang, Copy> = {
  fa: {
    langSwitch: 'English',
    languageLabel: 'تغییر زبان',
    brandTagline: 'بازی‌ساز دوبعدی',
    eyebrow: 'آماده‌ای بسازی؟',
    hero: 'بازی‌تو بساز',
    subtitle: 'با کشیدن و چیدن، بازی دوبعدی‌ت رو بساز و همون‌جا امتحانش کن.',
    previewAlt: 'پیش‌نمایش قالب پلتفرمر',
    creator: 'ساختهٔ امین',
    choices: {
      template: {
        badge: 'قالب آماده',
        title: 'پلتفرمر کوچولو',
        desc: 'یه مرحلهٔ کوتاه با سکو، سکه و پرش‌های نرم.',
        action: 'باز کردن قالب',
      },
      continue: {
        badge: 'ادامه',
        title: 'ادامهٔ بازی قبلی',
        desc: 'از همون‌جایی که ول کردی ادامه بده.',
        action: 'ادامه بده',
      },
      empty: {
        badge: 'از صفر',
        title: 'بازی خالی',
        desc: 'صفحه‌ای سفید، برای هر بازی‌ای که توی ذهنته.',
        action: 'شروع کن',
      },
    },
    toast: {
      template: 'قالب پلتفرمر توی مرحلهٔ بعد باز می‌شه.',
      continue: 'هنوز بازی ذخیره‌شده‌ای نداری.',
      empty: 'بازی خالی توی مرحلهٔ بعد ساخته می‌شه.',
    },
    editor: {
      projectLabel: 'پروژه',
      sceneFallback: 'صحنهٔ تازه',
      homeLabel: 'برگشت به خانه',
      backHomeHint: 'برگشت به صفحهٔ اول',
      undo: 'واگرد',
      redo: 'دوباره',
      play: 'اجرا کن',
      stop: 'توقف',
      export: 'خروجی بگیر',
      close: 'بستن',
      rail: {
        scene: 'صحنه',
        assets: 'دارایی',
        behaviour: 'رفتار',
        sound: 'صدا',
        ai: 'دستیار',
      },
      panels: {
        scene: 'اندازهٔ صحنه و تنظیمات چیزی که انتخاب کردی این‌جاست.',
        assets: 'اسپرایت‌ها رو از این‌جا بکش و بذار روی صحنه؛ یا روشون کلیک کن تا وسط صحنه بیان.',
        behaviour: 'کارت‌های رفتاری «وقتی … آن‌وقت …» توی مرحلهٔ بعد میان تا بدون کد بازیت رو زنده کنی.',
        sound: 'افکت‌های صوتی و موسیقی بازی به‌زودی این‌جا جمع می‌شن.',
        ai: 'دستیار هنوز راه نیفتاده. وقتی بیاد، با کلید خودت کنار تو بازی می‌سازه.',
      },
      comingSoon: 'به‌زودی',
      sceneSizeLabel: 'اندازهٔ صحنه',
      sceneSizeValue: '۹۶۰ × ۵۴۰ پیکسل',
      zoomIn: 'بزرگ‌نمایی',
      zoomOut: 'کوچک‌نمایی',
      resetView: 'برگشت به وسط',
      grid: 'شبکه',
      statusDraft: 'پیش‌نویس',
      statusPlaying: 'در حال اجرا',
      rendererLabel: 'رندر',
      webglLabel: 'WebGL2',
      canvas2dLabel: 'Canvas2D',
      assetsPreviewNote: 'همه CC0 هستن؛ منبع و مجوزشون ثبت شده.',
      behaviourPreview: 'وقتی پریدی، صدای پرش پخش کن',
      editorHint: 'با کشیدن صحنه جابه‌جا کن؛ با چرخ ماوس زوم کن.',
      undoEmpty: 'چیزی برای واگرد نیست.',
      redoEmpty: 'چیزی برای دوباره نیست.',
      saveStub: 'ذخیرهٔ پروژه توی مرحله‌های بعد فعال می‌شه.',
      playStub: 'موتور بازی توی مرحلهٔ بعد راه می‌افته.',
      exportStub: 'خروجی گرفتن توی مرحلهٔ بعد فعال می‌شه.',
      runtimeLoading: 'داریم بازی رو آماده می‌کنیم…',
      runtimeError: 'بازی بالا نیومد؛ دوباره «اجرا کن» رو بزن.',
      runtimeHint: 'با کلیدهای جهت‌نما یا WASD حرکت کن؛ Space بپر، Shift بدو، Esc برگرد.',
      runtimeOverlayTitle: 'عملکرد',
      fpsLabel: 'فریم بر ثانیه',
      tickMsLabel: 'میلی‌ثانیهٔ شبیه‌سازی',
      drawCallsLabel: 'فراخوان رسم',
      tickLabel: 'تیک',
      templateName: 'پلتفرمر کوچولو',
      emptyName: 'بازی خالی',
      tools: {
        select: 'انتخاب',
        brush: 'قلم',
        fill: 'سطل رنگ',
        rect: 'مستطیل',
        eraser: 'پاک‌کن',
        eyedropper: 'قطره‌چکان',
      },
      toolsTitle: 'ابزارها',
      layers: {
        ground: 'زمین',
        decoration: 'تزئین',
        collision: 'برخورد',
        foreground: 'پیش‌زمینه',
      },
      tilesTitle: 'کاشی‌ها',
      layersTitle: 'لایه‌ها',
      snap: 'چسبیدن به شبکه',
      dragHint: 'بکش و بذار روی صحنه',
      tileGrass: 'چمن',
      tileSpike: 'خار',
      tileGem: 'جواهر',
      emptySelection: 'یه چیزی روی صحنه انتخاب کن تا تنظیماتش این‌جا بیاد.',
      selectionTitle: 'انتخاب‌شده',
      fieldX: 'افقی',
      fieldY: 'عمودی',
      fieldRotation: 'چرخش',
      fieldScaleX: 'مقیاس افقی',
      fieldScaleY: 'مقیاس عمودی',
      fieldOpacity: 'شفافیت',
      undoDone: 'واگرد شد.',
      redoDone: 'دوباره انجام شد.',
      nothingToUndo: 'چیزی برای واگرد نیست.',
      nothingToRedo: 'چیزی برای دوباره نیست.',
      commandFailed: 'این کار انجام نشد؛ دوباره امتحان کن.',
      entityLabel: 'شیء',
      dragToPlace: 'برای گذاشتن روی صحنه رها کن',
      cmdMove: 'جابه‌جایی',
      cmdResize: 'تغییر اندازه',
      cmdRotate: 'چرخش',
      cmdPaint: 'نقاشی کاشی‌ها',
      cmdErase: 'پاک کردن کاشی‌ها',
      cmdFill: 'پر کردن محدوده',
      cmdPlace: 'گذاشتن روی صحنه',
      cmdDelete: 'حذف',
      motorTitle: 'حرکت پلتفرمر',
      addMotor: 'افزودن حرکت پلتفرمر',
      addBody: 'افزودن بدنهٔ برخورد',
      bodyTitle: 'بدنهٔ برخورد',
      motor: {
        moveSpeed: 'سرعت دویدن',
        jumpPower: 'قدرت پرش',
        coyoteTime: 'فرصت لبه',
        jumpBuffer: 'صبر پرش',
        maxFall: 'حداکثر سقوط',
        gravity: 'گرانش',
        fallMultiplier: 'ضریب سقوط',
        apexHang: 'مکث اوج',
      },
      body: {
        width: 'عرض',
        height: 'ارتفاع',
        trigger: 'ناحیهٔ محرک (فقط رویداد)',
      },
    },
  },
  en: {
    langSwitch: 'فارسی',
    languageLabel: 'Switch language',
    brandTagline: '2D game maker',
    eyebrow: 'Ready to make something?',
    hero: 'Build your game',
    subtitle: 'Drag, paint, and play — no code needed.',
    previewAlt: 'Platformer template preview',
    creator: 'ساختهٔ امین',
    choices: {
      template: {
        badge: 'Template',
        title: 'Tiny Platformer',
        desc: 'A short level with platforms, gems, and smooth jumps.',
        action: 'Open template',
      },
      continue: {
        badge: 'Pick up',
        title: 'Continue last game',
        desc: 'Jump back in right where you stopped.',
        action: 'Keep going',
      },
      empty: {
        badge: 'Blank',
        title: 'Empty game',
        desc: 'A clean page for whatever is in your head.',
        action: 'Start fresh',
      },
    },
    toast: {
      template: 'The platformer template opens in the next stage.',
      continue: 'No saved game yet.',
      empty: 'Empty games arrive in the next stage.',
    },
    editor: {
      projectLabel: 'Project',
      sceneFallback: 'New scene',
      homeLabel: 'Back to home',
      backHomeHint: 'Back to the home screen',
      undo: 'Undo',
      redo: 'Redo',
      play: 'Play',
      stop: 'Stop',
      export: 'Export',
      close: 'Close',
      rail: {
        scene: 'Scene',
        assets: 'Assets',
        behaviour: 'Behaviour',
        sound: 'Sound',
        ai: 'Assistant',
      },
      panels: {
        scene: 'Scene size and the settings for whatever you select live here.',
        assets: 'Drag sprites from here onto the scene, or click one to drop it in the middle.',
        behaviour: 'When/then behaviour cards arrive in the next stage to bring your game to life — no code.',
        sound: 'Sound effects and game music will gather here soon.',
        ai: 'The assistant is not wired up yet. When it arrives, it builds beside you with your own key.',
      },
      comingSoon: 'Coming soon',
      sceneSizeLabel: 'Scene size',
      sceneSizeValue: '960 × 540 px',
      zoomIn: 'Zoom in',
      zoomOut: 'Zoom out',
      resetView: 'Reset view',
      grid: 'Grid',
      statusDraft: 'Draft',
      statusPlaying: 'Playing',
      rendererLabel: 'Renderer',
      webglLabel: 'WebGL2',
      canvas2dLabel: 'Canvas2D',
      assetsPreviewNote: 'All CC0 — source and licence recorded.',
      behaviourPreview: 'When you jump, play the jump sound',
      editorHint: 'Drag to pan; scroll to zoom.',
      undoEmpty: 'Nothing to undo yet.',
      redoEmpty: 'Nothing to redo yet.',
      saveStub: 'Project saving turns on in a later stage.',
      playStub: 'The game runtime lands in the next stage.',
      exportStub: 'Export turns on in the next stage.',
      runtimeLoading: 'Getting your game ready…',
      runtimeError: 'The game could not start — hit Play again.',
      runtimeHint: 'Arrow keys or WASD to move, Space to jump, Shift to run, Esc to stop.',
      runtimeOverlayTitle: 'Performance',
      fpsLabel: 'FPS',
      tickMsLabel: 'Sim ms',
      drawCallsLabel: 'Draw calls',
      tickLabel: 'Tick',
      templateName: 'Tiny Platformer',
      emptyName: 'Empty game',
      tools: {
        select: 'Select',
        brush: 'Brush',
        fill: 'Bucket fill',
        rect: 'Rectangle',
        eraser: 'Eraser',
        eyedropper: 'Eyedropper',
      },
      toolsTitle: 'Tools',
      layers: {
        ground: 'Ground',
        decoration: 'Decoration',
        collision: 'Collision',
        foreground: 'Foreground',
      },
      tilesTitle: 'Tiles',
      layersTitle: 'Layers',
      snap: 'Snap to grid',
      dragHint: 'Drag and drop onto the scene',
      tileGrass: 'Grass',
      tileSpike: 'Spikes',
      tileGem: 'Gem',
      emptySelection: 'Select something on the scene to tune its settings here.',
      selectionTitle: 'Selected',
      fieldX: 'X',
      fieldY: 'Y',
      fieldRotation: 'Rotation',
      fieldScaleX: 'Scale X',
      fieldScaleY: 'Scale Y',
      fieldOpacity: 'Opacity',
      undoDone: 'Undone.',
      redoDone: 'Redone.',
      nothingToUndo: 'Nothing to undo yet.',
      nothingToRedo: 'Nothing to redo yet.',
      commandFailed: 'That did not work — try again.',
      entityLabel: 'Object',
      dragToPlace: 'Drop onto the scene to place it',
      cmdMove: 'Move',
      cmdResize: 'Resize',
      cmdRotate: 'Rotate',
      cmdPaint: 'Paint tiles',
      cmdErase: 'Erase tiles',
      cmdFill: 'Fill area',
      cmdPlace: 'Place on scene',
      cmdDelete: 'Delete',
      motorTitle: 'Platformer motor',
      addMotor: 'Add platformer motor',
      addBody: 'Add collision body',
      bodyTitle: 'Collision body',
      motor: {
        moveSpeed: 'Run speed',
        jumpPower: 'Jump power',
        coyoteTime: 'Coyote time',
        jumpBuffer: 'Jump buffer',
        maxFall: 'Max fall speed',
        gravity: 'Gravity',
        fallMultiplier: 'Fall multiplier',
        apexHang: 'Apex hang',
      },
      body: {
        width: 'Width',
        height: 'Height',
        trigger: 'Trigger zone (events only)',
      },
    },
  },
};

const PERSIAN_DIGITS = ['۰', '۱', '۲', '۳', '۴', '۵', '۶', '۷', '۸', '۹'] as const;

/** Persian UI prose uses Persian digits; numeric fields and code stay Latin. */
export function toPersianDigits(value: string | number): string {
  return String(value).replace(/[0-9]/g, (digit) => PERSIAN_DIGITS[Number(digit)] ?? digit);
}

export function isLang(value: unknown): value is Lang {
  return value === 'fa' || value === 'en';
}
