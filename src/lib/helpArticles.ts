export interface HelpArticle {
  id: string;
  system: string;
  titleFa: string;
  titleEn: string;
  bodyFa: string;
  bodyEn: string;
  keywordsFa: string[];
  keywordsEn: string[];
}
export const HELP_ARTICLES: HelpArticle[] = [
  { id: 'jump-coyote', system: 'behaviour', titleFa: 'پرش و کویوتی', titleEn: 'Jump and coyote time',
    bodyFa: 'در کارت «وقتی … آن‌وقت» پرش را با کویوتی‌تایم تنظیم کن تا اگر کمی دیر زدی هم قهرمان بپره.',
    bodyEn: 'Use the When/Then Jump card with coyote time so the hero still jumps shortly after leaving a ledge.',
    keywordsFa: ['پرش', 'کویوتی', 'جهش'], keywordsEn: ['jump', 'coyote', 'ledge'] },
  { id: 'ground-tiles', system: 'scene', titleFa: 'کشیدن زمین', titleEn: 'Painting ground',
    bodyFa: 'از پالت کاشی، لایهٔ زمین را انتخاب کن و با قلم بکش؛ لایهٔ برخورد جدا از لایهٔ تصویری است.',
    bodyEn: 'Pick the ground layer in the tile palette and paint; the collision layer stays separate from visuals.',
    keywordsFa: ['زمین', 'کاشی', 'قلم'], keywordsEn: ['ground', 'tile', 'paint'] },
  { id: 'behaviour-cards', system: 'behaviour', titleFa: 'کارت‌های رفتار', titleEn: 'Behaviour cards',
    bodyFa: 'هر رفتار جمله‌ای است: وقتی رویداد رخ داد، آن‌وقت کار انجام بده. کارت‌ها را جابه‌جا کن تا ترتیب عوض شود.',
    bodyEn: 'A behaviour is a sentence: when the trigger fires, do the action. Reorder cards to change priority.',
    keywordsFa: ['رفتار', 'رویداد', 'کارت'], keywordsEn: ['behaviour', 'event', 'card'] },
  { id: 'agent-key', system: 'agent', titleFa: 'کلید دستیار', titleEn: 'Assistant key',
    bodyFa: 'کلید API خودت را در تنظیمات دستیار وارد کن؛ در مرورگر فقط در حافظه می‌ماند و در نسخهٔ دسکتاپ در keyring سیستم ذخیره می‌شود.',
    bodyEn: 'Paste your own API key in assistant settings; it stays in memory in the browser and in the OS keyring on desktop.',
    keywordsFa: ['دستیار', 'کلید', 'ای‌پی‌آی'], keywordsEn: ['assistant', 'key', 'api'] },
  { id: 'export-html5', system: 'export', titleFa: 'خروجی HTML5', titleEn: 'HTML5 export',
    bodyFa: 'از دکمهٔ خروجی، وب را انتخاب کن تا یک بازی مستقل آفلاین بگیری که با دوبار کلیک روی index.html اجرا می‌شود.',
    bodyEn: 'Pick Web in Export to get a standalone offline game that runs by double-clicking index.html.',
    keywordsFa: ['خروجی', 'وب', 'آفلاین'], keywordsEn: ['export', 'web', 'offline'] },
];
export function searchHelp(query: string, lang: 'fa' | 'en'): HelpArticle[] {
  const q = query.trim().toLowerCase();
  if (q === '') return HELP_ARTICLES;
  return HELP_ARTICLES.filter((a) => {
    const hay = lang === 'fa'
      ? [a.titleFa, a.bodyFa, ...a.keywordsFa]
      : [a.titleEn, a.bodyEn, ...a.keywordsEn];
    return hay.some((text) => text.toLowerCase().includes(q));
  });
}
