export type Lang = 'fa' | 'en';
export type ChoiceId = 'template' | 'continue' | 'empty';
export type ToastId = ChoiceId;
export type RailSection = 'scene' | 'assets' | 'behaviour' | 'sound' | 'ai';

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
  templateName: string;
  emptyName: string;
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
        scene: 'صحنه‌ها و اندازه‌شون این‌جا مدیریت می‌شن. ابزار چیدن اسپرایت و کشیدن کاشی توی مرحلهٔ بعد می‌آد.',
        assets: 'کتابخانهٔ دارایی‌ها و کشیدن اسپرایت روی صحنه به‌زودی اضافه می‌شه.',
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
      rendererLabel: 'رندر',
      webglLabel: 'WebGL2',
      canvas2dLabel: 'Canvas2D',
      assetsPreviewNote: 'نمونه‌های CC0',
      behaviourPreview: 'وقتی پریدی، صدای پرش پخش کن',
      editorHint: 'با کشیدن صحنه جابه‌جا کن؛ با چرخ ماوس زوم کن.',
      undoEmpty: 'چیزی برای واگرد نیست.',
      redoEmpty: 'چیزی برای دوباره نیست.',
      saveStub: 'ذخیرهٔ پروژه توی مرحله‌های بعد فعال می‌شه.',
      playStub: 'موتور بازی توی مرحلهٔ بعد راه می‌افته.',
      exportStub: 'خروجی گرفتن توی مرحلهٔ بعد فعال می‌شه.',
      templateName: 'پلتفرمر کوچولو',
      emptyName: 'بازی خالی',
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
        scene: 'Scenes and their size live here. Sprite placement and tile painting arrive in the next stage.',
        assets: 'The asset library and dragging sprites onto the scene are coming soon.',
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
      rendererLabel: 'Renderer',
      webglLabel: 'WebGL2',
      canvas2dLabel: 'Canvas2D',
      assetsPreviewNote: 'CC0 samples',
      behaviourPreview: 'When you jump, play the jump sound',
      editorHint: 'Drag to pan; scroll to zoom.',
      undoEmpty: 'Nothing to undo yet.',
      redoEmpty: 'Nothing to redo yet.',
      saveStub: 'Project saving turns on in a later stage.',
      playStub: 'The game runtime lands in the next stage.',
      exportStub: 'Export turns on in the next stage.',
      templateName: 'Tiny Platformer',
      emptyName: 'Empty game',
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
