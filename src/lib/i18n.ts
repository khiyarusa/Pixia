export type Lang = 'fa' | 'en';
export type ChoiceId = 'template' | 'continue' | 'empty';
export type ToastId = ChoiceId;

export interface ChoiceCopy {
  badge: string;
  title: string;
  desc: string;
  action: string;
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
