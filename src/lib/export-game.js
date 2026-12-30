/* Pixia standalone HTML5 game shell (stage 08).
 * Same Rust/WASM simulation core as the editor preview; classic script so the
 * exported folder runs offline from file:// with no fetch/module CORS. */
(function () {
  'use strict';
  var B = window.__PIXIA_BUNDLE__;
  if (!B) return;
  var data = B.data;
  var ABI = 18;
  var SCRIPT_WORKER_SOURCE = /*__PIXIA_SCRIPT_WORKER__*/ '';
  var FIXED_DT = 1 / 60;
  var MAX_VERTICES = 16384;
  var VERTEX_FLOATS = 8;
  var QUAD = [[0, 0], [1, 0], [0, 1], [1, 0], [1, 1], [0, 1]];
  var T = {
    fa: {
      loading: 'در حال بارگذاری…',
      subtitle: 'دو مرحلهٔ کوتاه؛ سکه‌ها رو جمع کن و به پرچم برس.',
      start: 'شروع بازی',
      startHint: 'برای شروع بزن',
      settings: 'تنظیمات',
      back: 'برگشت',
      resume: 'ادامه',
      restart: 'از اول',
      pauseTitle: 'مکث',
      loseTitle: 'باختی!',
      mainMenu: 'منوی اصلی',
      volumeUp: 'صدای بیشتر',
      volumeDown: 'صدای کمتر',
      controls: 'با کلیدهای جهت‌ها یا A/D برو، Space برای پرش، Shift برای دویدن.',
      coins: 'سکه',
      winTitle: 'بردی!',
      winSubtitle: 'هر دو مرحله رو تموم کردی.',
      replay: 'دوباره بازی کن',
      hint: 'با جهت‌ها یا A/D برو، Space پرش، Shift دویدن',
      lang: 'English',
      quests: 'مأموریت‌ها',
      inventory: 'کیف وسایل',
      interactHint: 'برای صحبت بزن',
      dialogueNext: 'ادامه',
      dialogueClose: 'بستن',
      use: 'مصرف',
      equip: 'تجهیز',
      equipped: 'تجهیز شده',
      kinds: { consumable: 'مصرفی', equip: 'قابل تجهیز', key: 'کلید' },
      emptyBag: 'کیف خالیه؛ هنوز وسیله‌ای نداری.',
      saves: 'ذخیره',
      map: 'نقشهٔ مراحل',
      saveHere: 'ذخیره کن',
      load: 'بارگذاری',
      exportSave: 'خروجی فایل',
      importSave: 'آوردن فایل ذخیره',
      emptySlot: 'این خانه خالیه؛ اول بازی رو ذخیره کن.',
      savedMsg: 'بازی توی این خانه ذخیره شد.',
      loadedMsg: 'بازی از همین جا ادامه پیدا کرد.',
      migratedMsg: 'این ذخیره از نسخهٔ قدیمی‌تر بازی درست شد.',
      corruptMsg: 'این فایل ذخیره خراب است.',
      recoverBackupMsg: 'ذخیرهٔ خراب بود؛ نسخهٔ پشتیبان قبلی بارگذاری شد.',
      recoverAutoMsg: 'ذخیرهٔ خراب بود؛ آخرین ذخیرهٔ خودکار بارگذاری شد.',
      recoverOtherMsg: 'ذخیرهٔ خراب بود؛ از خانهٔ سالم دیگه‌ای ادامه دادیم.',
      corruptLostMsg: 'ذخیره خراب بود و نسخهٔ سالمی پیدا نشد.',
      saveFailMsg: 'ذخیره نشد؛ حافظهٔ مرورگر در دسترس نیست.',
      importFailMsg: 'این فایل ذخیره خونده نشد؛ فایل خراب یا نسخهٔ ناشناسه.',
      checkpoint: 'چک‌پوینت خودکار',
      locked: 'قفله',
      stars: 'ستاره',
      legacy: 'ذخیرهٔ قدیمی',
      close: 'بستن',
      slotLabel: 'خانهٔ ذخیره',
      install: 'نصب بازی',
      installDone: 'نصب شد',
      qualityLow: 'کیفیت: کم',
      qualityHigh: 'کیفیت: زیاد',
    },
    en: {
      loading: 'Loading…',
      subtitle: 'Two short levels — grab the coins and reach the flag.',
      start: 'Start game',
      startHint: 'Tap to start',
      settings: 'Settings',
      back: 'Back',
      resume: 'Resume',
      restart: 'Restart',
      pauseTitle: 'Paused',
      loseTitle: 'Game over',
      mainMenu: 'Main menu',
      volumeUp: 'Volume up',
      volumeDown: 'Volume down',
      controls: 'Arrow keys or WASD to move, Space to jump, Shift to run.',
      coins: 'Coins',
      winTitle: 'You win!',
      winSubtitle: 'You cleared both levels.',
      replay: 'Play again',
      hint: 'Arrows/WASD move · Space jump · Shift run',
      lang: 'فارسی',
      quests: 'Quests',
      inventory: 'Inventory',
      interactHint: 'Press to talk',
      dialogueNext: 'Continue',
      dialogueClose: 'Close',
      use: 'Use',
      equip: 'Equip',
      equipped: 'Equipped',
      kinds: { consumable: 'Consumable', equip: 'Equip', key: 'Key' },
      emptyBag: 'Your bag is empty — no items yet.',
      saves: 'Saves',
      map: 'Level map',
      saveHere: 'Save here',
      load: 'Load',
      exportSave: 'Export file',
      importSave: 'Import save file',
      emptySlot: 'This slot is empty; save the game first.',
      savedMsg: 'Game saved in this slot.',
      loadedMsg: 'Game resumed from this slot.',
      migratedMsg: 'This older save was upgraded to the current format.',
      corruptMsg: 'This save file is corrupt.',
      recoverBackupMsg: 'That save was corrupt; the previous backup was loaded.',
      recoverAutoMsg: 'That save was corrupt; the last autosave checkpoint was loaded.',
      recoverOtherMsg: 'That save was corrupt; we continued from another healthy slot.',
      corruptLostMsg: 'The save was corrupt and no healthy copy was found.',
      saveFailMsg: 'Could not save; browser storage is unavailable.',
      importFailMsg: 'That save file could not be read; it is corrupt or from an unknown version.',
      checkpoint: 'Autosave checkpoint',
      locked: 'Locked',
      stars: 'stars',
      legacy: 'Old save',
      close: 'Close',
      slotLabel: 'Save slot',
      install: 'Install game',
      installDone: 'Installed',
      qualityLow: 'Quality: Low',
      qualityHigh: 'Quality: High',
    },
  };
  var lang = 'fa';
  try {
    var q = new URLSearchParams(window.location.search).get('lang');
    if (q === 'fa' || q === 'en') lang = q;
    else if (B.lang === 'fa' || B.lang === 'en') lang = B.lang;
  } catch (e) { /* default fa */ }
  var root = document.getElementById('game-root');
  if (!root) return;

  var hasPlayer2 = (data.scenes || []).some(function (scene) {
    return (scene.entities || []).some(function (entity) {
      return (entity.components || []).some(function (component) {
        return component.type === 'tag' && (component.tags || []).some(function (tag) { return tag === 'player2' || tag === 'player_2'; });
      });
    });
  });
  var P2_DEFAULT_KEYS = { left: ['KeyA'], right: ['KeyD'], up: ['KeyW'], down: ['KeyS'], jump: ['KeyF'], run: ['KeyQ'], dash: ['KeyG'], fire: ['KeyF'], interact: ['KeyH'], pause: ['KeyP'] };
  var p2Keys = JSON.parse(JSON.stringify(P2_DEFAULT_KEYS));
  var DEFAULT_A11Y = { reduceFlash: false, reduceShake: false, highContrast: false, largeText: false, captions: false, splitScreen: false, palette: 'default' };
  var DEFAULT_KEYS = hasPlayer2
    ? {
        left: ['ArrowLeft'], right: ['ArrowRight'], up: ['ArrowUp'], down: ['ArrowDown'],
        jump: ['Space', 'KeyZ'], run: ['ShiftLeft', 'ShiftRight'], dash: ['KeyX', 'KeyC'], fire: ['Space'], interact: ['KeyE'], pause: ['KeyP']
      }
    : {
        left: ['ArrowLeft', 'KeyA'], right: ['ArrowRight', 'KeyD'], up: ['ArrowUp', 'KeyW'], down: ['ArrowDown', 'KeyS'],
        jump: ['Space', 'KeyZ', 'ArrowUp', 'KeyW'], run: ['ShiftLeft', 'ShiftRight'], dash: ['KeyX', 'KeyC'], fire: ['Space'], interact: ['KeyE'], pause: ['KeyP']
      };
  var A11Y_TEXT = {
    fa: {
      button: 'دسترسی و کلیدها', title: 'دسترسی و کنترل‌ها', close: 'بستن',
      reduceFlash: 'کم کردن چشمک و فلش', reduceShake: 'کم کردن لرزش صفحه', highContrast: 'کنتراست بالای نوار بازی',
      largeText: 'متن بزرگ‌تر', captions: 'زیرنویس صداها', splitScreen: 'نمایش دونفره (صفحهٔ تقسیم‌شده)', palette: 'رنگ‌های مناسب کوررنگی',
      palettes: { default: 'عادی', protanopia: 'سرخ‌کوری', deuteranopia: 'سبزکوری', tritanopia: 'آبی‌کوری' },
      keys: 'تغییر کلیدها', rebind: 'عوض کن', pressKey: 'یک کلید بزن…', reset: 'برگردون به پیش‌فرض',
      actions: { left: 'چپ', right: 'راست', up: 'بالا', down: 'پایین', jump: 'پرش', run: 'دویدن', dash: 'جهش', fire: 'شلیک', interact: 'گفت‌وگو', pause: 'مکث' },
      captionPrefix: 'صدا: '
    },
    en: {
      button: 'Accessibility & controls', title: 'Accessibility & controls', close: 'Close',
      reduceFlash: 'Reduce flash / flicker', reduceShake: 'Reduce screen shake', highContrast: 'High-contrast HUD',
      largeText: 'Larger text', captions: 'Audio captions', splitScreen: 'Two-player split layout', palette: 'Colour-blind safe palette',
      palettes: { default: 'Default', protanopia: 'Protanopia', deuteranopia: 'Deuteranopia', tritanopia: 'Tritanopia' },
      keys: 'Remap controls', rebind: 'Rebind', pressKey: 'Press a key…', reset: 'Reset defaults',
      actions: { left: 'Left', right: 'Right', up: 'Up', down: 'Down', jump: 'Jump', run: 'Run', dash: 'Dash', fire: 'Fire', interact: 'Interact', pause: 'Pause' },
      captionPrefix: 'Sound: '
    }
  };
  function playerSettingsKey() { return 'pixia.settings.' + (data.projectName || 'Pixia Game'); }
  var a11ySettings = JSON.parse(JSON.stringify(DEFAULT_A11Y));
  var keyBindings = JSON.parse(JSON.stringify(DEFAULT_KEYS));
  (function loadPlayerSettings() {
    try {
      var raw = window.localStorage.getItem(playerSettingsKey());
      if (!raw) return;
      var parsed = JSON.parse(raw);
      if (parsed && typeof parsed === 'object') {
        if (parsed.a11y && typeof parsed.a11y === 'object') {
          for (var k in DEFAULT_A11Y) {
            if (Object.prototype.hasOwnProperty.call(parsed.a11y, k)) a11ySettings[k] = parsed.a11y[k];
          }
          if (!A11Y_TEXT.fa.palettes[a11ySettings.palette]) a11ySettings.palette = 'default';
        }
        if (parsed.keys && typeof parsed.keys === 'object') {
          for (var action in DEFAULT_KEYS) {
            if (Array.isArray(parsed.keys[action]) && parsed.keys[action].length > 0) {
              var clean = parsed.keys[action].filter(function (code) { return typeof code === 'string' && code.length > 0; }).slice(0, 3);
              if (clean.length > 0) keyBindings[action] = clean;
            }
          }
        }
      }
    } catch (e) { /* keep defaults on corrupt local settings */ }
  })();
  function savePlayerSettings() {
    try {
      window.localStorage.setItem(playerSettingsKey(), JSON.stringify({ a11y: a11ySettings, keys: keyBindings }));
    } catch (e) { /* storage may be unavailable */ }
  }
  function anyBound(action) {
    var list = keyBindings[action] || [];
    for (var i = 0; i < list.length; i += 1) if (keys[list[i]]) return true;
    return false;
  }
  function effectiveFxAlpha(alpha) {
    return a11ySettings.reduceFlash ? Math.min(alpha, 0.12) : alpha;
  }
  function applyA11y() {
    root.classList.toggle('a11y-reduce-flash', !!a11ySettings.reduceFlash);
    root.classList.toggle('a11y-reduce-shake', !!a11ySettings.reduceShake);
    root.classList.toggle('a11y-high-contrast', !!a11ySettings.highContrast);
    root.classList.toggle('a11y-large-text', !!a11ySettings.largeText);
    root.classList.toggle('split-screen', !!a11ySettings.splitScreen && hasPlayer2);
    root.setAttribute('data-cb-palette', a11ySettings.palette || 'default');
    root.setAttribute('data-a11y-reduce-flash', a11ySettings.reduceFlash ? 'true' : 'false');
    root.setAttribute('data-a11y-reduce-shake', a11ySettings.reduceShake ? 'true' : 'false');
    root.setAttribute('data-a11y-high-contrast', a11ySettings.highContrast ? 'true' : 'false');
    root.setAttribute('data-a11y-large-text', a11ySettings.largeText ? 'true' : 'false');
    root.setAttribute('data-a11y-captions', a11ySettings.captions ? 'true' : 'false');
    root.setAttribute('data-split-screen', a11ySettings.splitScreen && hasPlayer2 ? 'true' : 'false');
    if (wasm && wasm.pixia_runtime_set_flash_limiter) wasm.pixia_runtime_set_flash_limiter(a11ySettings.reduceFlash ? 1 : 0);
  }
  root.setAttribute('role', 'application');
  root.setAttribute('aria-label', (data.projectName || 'Pixia Game') + ' — Pixia');
  function stringEntry(key) {
    var list = data.strings || [];
    for (var i = 0; i < list.length; i += 1) {
      if (list[i] && list[i].key === key) return list[i];
    }
    return null;
  }
  function localizeText(fa, en) {
    var textFa = fa == null ? '' : String(fa);
    var textEn = en == null ? '' : String(en);
    var entry = stringEntry(textFa) || (textEn ? stringEntry(textEn) : null);
    if (entry) {
      var preferred = lang === 'fa' ? entry.fa : entry.en;
      var fallback = lang === 'fa' ? entry.en : entry.fa;
      return preferred && preferred.trim() !== '' ? preferred : (fallback || textFa || textEn);
    }
    if (lang === 'en') return textEn !== '' ? textEn : textFa;
    return textFa !== '' ? textFa : textEn;
  }
  function localizeKey(key, fa, en) {
    var entry = key ? stringEntry(key) : null;
    if (entry) {
      var preferred = lang === 'fa' ? entry.fa : entry.en;
      var fallback = lang === 'fa' ? entry.en : entry.fa;
      if (preferred && preferred.trim() !== '') return preferred;
      if (fallback && fallback.trim() !== '') return fallback;
    }
    return localizeText(fa, en);
  }
  function formatNumber(value, tryLang) {
    var num = Number(value);
    if (!isFinite(num)) return String(value);
    var rounded = Math.abs(num - Math.round(num)) < 0.005 ? String(Math.round(num)) : num.toFixed(2).replace(/0+$/, '').replace(/\.$/, '');
    var parts = rounded.split('.');
    parts[0] = parts[0].replace(/\B(?=(\d{3})+(?!\d))/g, (tryLang || lang) === 'fa' ? '٬' : ',');
    var out = parts.join((tryLang || lang) === 'fa' ? '٫' : '.');
    if ((tryLang || lang) === 'fa') out = out.replace(/[0-9]/g, function (d) { return '۰۱۲۳۴۵۶۷۸۹'[Number(d)]; });
    return out;
  }
  function localizedPlural(count, one, many, tryLang) {
    var n = Number(count) || 0;
    return formatNumber(n, tryLang) + ' ' + (n === 1 ? one : many);
  }
  function bidiIsolate(text) {
    return '\u2066' + String(text == null ? '' : text) + '\u2069';
  }
  root.setAttribute('data-language', lang);
  root.setAttribute('data-locale-entries', String((data.strings || []).length));

  function el(tag, attrs, html) {
    var node = document.createElement(tag);
    if (attrs) {
      for (var k in attrs) {
        if (Object.prototype.hasOwnProperty.call(attrs, k)) node.setAttribute(k, attrs[k]);
      }
    }
    if (html !== undefined) node.innerHTML = html;
    return node;
  }
  var HEART_SVG = '<svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 21s-7.5-4.6-9.6-9.1C.9 8.3 3 5 6.4 5c2 0 3.7 1.1 4.6 2.6h2C13.9 6.1 15.6 5 17.6 5 21 5 23.1 8.3 21.6 11.9 19.5 16.4 12 21 12 21z"/></svg>';
  var COIN_SVG = '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M12 7v10M9.5 9.5h4a1.5 1.5 0 0 1 0 3h-3a1.5 1.5 0 0 0 0 3h4"/></svg>';
  var INSTALL_SVG = '<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 3v11"/><path d="M8 10l4 4 4-4"/><path d="M5 18h14"/></svg>';
  var PLAY_SVG = '<svg width="17" height="17" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M7 4.5v15l12-7.5-12-7.5z"/></svg>';
  var RESET_SVG = '<svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true"><path d="M4 12a8 8 0 1 0 2.3-5.7L4 8.6"/><path d="M4 4v4.6h4.6"/></svg>';
  var SPARK_SVG = '<svg width="18" height="18" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 2l1.8 6.2L20 10l-6.2 1.8L12 18l-1.8-6.2L4 10l6.2-1.8L12 2z"/></svg>';

  var canvas = el('canvas', { id: 'game-canvas', role: 'img', 'aria-label': (data.projectName || 'Pixia Game') + ' — game canvas' });
  var badge = el('div', { class: 'export-badge', html: '<i></i>Pixia' });
  var langBtn = el('button', { class: 'lang-btn', type: 'button', 'data-testid': 'export-lang' });
  var qualityBtn = el('button', { class: 'lang-btn quality-btn', type: 'button', 'data-testid': 'export-quality' });
  var A11Y_SVG = '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 7h10M18 7h2M4 17h2M10 17h10"/><circle cx="16" cy="7" r="2"/><circle cx="8" cy="17" r="2"/></svg>';
  var a11yBtn = el('button', { class: 'lang-btn a11y-btn', type: 'button', 'data-testid': 'export-a11y' }, A11Y_SVG + '<span></span>');
  var a11yPanel = el('div', { class: 'a11y-panel', 'data-testid': 'a11y-panel', role: 'dialog' });
  a11yPanel.style.display = 'none';
  var TROPHY_SVG = '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 4h8v5a4 4 0 0 1-8 0V4Z"/><path d="M8 6H5v2a3 3 0 0 0 3 3M16 6h3v2a3 3 0 0 1-3 3"/><path d="M12 13v4M9 20h6"/></svg>';
  var leaderboardBtn = el('button', { class: 'lang-btn leaderboard-btn', type: 'button', 'data-testid': 'export-leaderboard' }, TROPHY_SVG + '<span></span>');
  var leaderboardPanel = el('div', { class: 'a11y-panel leaderboard-panel', 'data-testid': 'leaderboard-panel', role: 'dialog' });
  leaderboardPanel.style.display = 'none';
  var PUZZLE_SVG = '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 4h4v3a2 2 0 1 0 4 0V4h3v5h-3a2 2 0 1 0 0 4h3v5h-5v-3a2 2 0 1 0-4 0v3H6v-5h3a2 2 0 1 0 0-4H6V4Z"/></svg>';
  var modsBtn = el('button', { class: 'lang-btn mods-btn', type: 'button', 'data-testid': 'export-mods' }, PUZZLE_SVG + '<span></span>');
  var modsPanel = el('div', { class: 'a11y-panel mods-panel', 'data-testid': 'mods-panel', role: 'dialog' });
  modsPanel.style.display = 'none';
  var captionEl = el('div', { class: 'audio-caption', 'data-testid': 'audio-caption', role: 'status', 'aria-live': 'polite' });
  captionEl.style.display = 'none';
  var captionTimer = null;
  var hud = el('div', { class: 'runtime-hud', 'data-testid': 'runtime-hud' });
  var hint = el('div', { class: 'runtime-hint' });
  var creator = el('div', { class: 'creator-corner', html: 'ساختهٔ امین' });
  var layer = el('div', { id: 'screen-layer' });
  var uiLayer = el('div', { class: 'game-ui-layer', 'data-testid': 'runtime-ui' });
  root.appendChild(canvas);
  root.appendChild(badge);
  root.appendChild(langBtn);
  root.appendChild(qualityBtn);
  root.appendChild(a11yBtn);
  root.appendChild(a11yPanel);
  root.appendChild(leaderboardBtn);
  root.appendChild(leaderboardPanel);
  root.appendChild(modsBtn);
  root.appendChild(modsPanel);
  root.appendChild(captionEl);
  root.appendChild(hud);
  root.appendChild(hint);
  root.appendChild(creator);
  root.appendChild(layer);
  root.appendChild(uiLayer);
  var storyQuests = el('div', { class: 'export-quests', 'data-testid': 'runtime-quests' });
  var storyPrompt = el('button', { type: 'button', class: 'export-prompt', 'data-testid': 'runtime-interact' });
  var storyDialogue = el('div', { class: 'export-dialogue', 'data-testid': 'runtime-dialogue', role: 'log', 'aria-live': 'polite' });
  var storyInventoryBtn = el('button', { type: 'button', class: 'export-inventory-btn', 'data-testid': 'runtime-inventory-toggle' });
  var storyInventory = el('div', { class: 'export-inventory', 'data-testid': 'runtime-inventory' });
  root.appendChild(storyQuests);
  root.appendChild(storyPrompt);
  root.appendChild(storyDialogue);
  root.appendChild(storyInventoryBtn);
  root.appendChild(storyInventory);
  var LOCK_SVG = '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><rect x="5" y="10.5" width="14" height="9.5" rx="2"/><path d="M8.5 10.5V8a3.5 3.5 0 0 1 7 0v2.5"/></svg>';
  var STAR_SVG = '<svg width="12" height="12" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 3.6l2.6 5.3 5.8.8-4.2 4.1 1 5.8L12 16.9l-5.2 2.7 1-5.8-4.2-4.1 5.8-.8L12 3.6Z"/></svg>';
  var SAVE_SVG = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="12" cy="12" r="8.5"/><path d="M12 7.5V12l3 2"/></svg>';
  var MAP_SVG = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 6.5 9 4l6 2.5L20 4v13.5L15 20l-6-2.5L4 20V6.5Z"/><path d="M9 4v13.5M15 6.5V20"/></svg>';
  var saveTools = el('div', { class: 'export-tools', 'data-testid': 'runtime-tools' });
  var saveToggleBtn = el('button', { class: 'export-tool-btn', type: 'button', 'data-testid': 'runtime-save-toggle' });
  var mapToggleBtn = el('button', { class: 'export-tool-btn', type: 'button', 'data-testid': 'runtime-map-toggle' });
  saveToggleBtn.innerHTML = SAVE_SVG + '<span>' + '</span>';
  mapToggleBtn.innerHTML = MAP_SVG + '<span>' + '</span>';
  saveTools.appendChild(saveToggleBtn);
  saveTools.appendChild(mapToggleBtn);
  var savePanel = el('div', { class: 'export-saves', 'data-testid': 'runtime-saves' });
  var mapPanel = el('div', { class: 'export-map', 'data-testid': 'runtime-level-map' });
  var importInput = el('input', { type: 'file', accept: '.json,application/json', 'data-testid': 'runtime-import-input' });
  importInput.style.display = 'none';
  root.appendChild(saveTools);
  root.appendChild(savePanel);
  root.appendChild(mapPanel);
  root.appendChild(importInput);
  saveTools.style.display = 'none';
  savePanel.style.display = 'none';
  mapPanel.style.display = 'none';
  storyQuests.style.display = 'none';
  storyPrompt.style.display = 'none';
  storyDialogue.style.display = 'none';
  storyInventoryBtn.style.display = 'none';
  storyInventory.style.display = 'none';
  hud.style.display = 'none';
  hint.style.display = 'none';
  initSaveScope();

  /* ---------------- Direct-code scripts (sandboxed worker, stage 19) ---------------- */
  var SCRIPT_BUDGET_MS = 50;
  var scriptHost = null, scriptReady = false, scriptBusy = false, scriptFailed = false, scriptDeadline = 0;
  var scriptError = null;
  var scriptLogs = [];
  var scriptConsoleEl = el('div', { class: 'export-console', 'data-testid': 'runtime-console' });
  var scriptErrorEl = el('div', { class: 'export-script-error', 'data-testid': 'runtime-script-error', role: 'alert' });
  scriptConsoleEl.style.display = 'none';
  scriptErrorEl.style.display = 'none';
  root.appendChild(scriptConsoleEl);
  root.appendChild(scriptErrorEl);
  var minimapCanvas = el('canvas', { class: 'export-minimap', 'data-testid': 'runtime-minimap', width: '144', height: '94', 'aria-hidden': 'true' });
  var minimapCtx = minimapCanvas.getContext('2d');
  root.appendChild(minimapCanvas);
  function drawMinimap() {
    if (!renderer || !wasm || state !== 'play' || !renderer.showMinimap || !minimapCtx) {
      minimapCanvas.style.display = 'none';
      return;
    }
    var scene = data.scenes[wasm.pixia_runtime_active_scene()];
    if (!scene || !scene.rooms || !scene.rooms.length) {
      minimapCanvas.style.display = 'none';
      return;
    }
    minimapCanvas.style.display = 'block';
    var w = 144, h = 94, pad = 8;
    minimapCtx.clearRect(0, 0, w, h);
    minimapCtx.fillStyle = 'rgba(12,14,20,0.82)';
    minimapCtx.fillRect(0, 0, w, h);
    var scale = Math.min((w - pad * 2) / scene.width, (h - pad * 2) / scene.height);
    var ox = (w - scene.width * scale) / 2, oy = (h - scene.height * scale) / 2;
    var playerIdx = -1;
    for (var i = 0; i < scene.entities.length; i += 1) {
      var comps = scene.entities[i].components || [];
      for (var k = 0; k < comps.length; k += 1) {
        if (comps[k].type === 'tag' && (comps[k].tags || []).indexOf('player') >= 0) { playerIdx = i; break; }
      }
      if (playerIdx >= 0) break;
    }
    var px = playerIdx >= 0 && stateView ? stateView[playerIdx * 8 + 1] : 0;
    var py = playerIdx >= 0 && stateView ? stateView[playerIdx * 8 + 2] : 0;
    var activeName = '';
    for (var r = 0; r < scene.rooms.length; r += 1) {
      var room = scene.rooms[r];
      var rx = ox + room.x * scale, ry = oy + room.y * scale, rw = room.width * scale, rh = room.height * scale;
      var active = px >= room.x && px <= room.x + room.width && py >= room.y && py <= room.y + room.height;
      if (active) activeName = room.name;
      minimapCtx.fillStyle = active ? 'rgba(77,163,255,0.36)' : 'rgba(77,163,255,0.14)';
      minimapCtx.strokeStyle = active ? '#7cc0ff' : '#4da3ff';
      minimapCtx.lineWidth = 1.5;
      minimapCtx.fillRect(rx, ry, rw, rh);
      minimapCtx.strokeRect(rx + 0.75, ry + 0.75, rw - 1.5, rh - 1.5);
    }
    minimapCtx.fillStyle = '#ffd24a';
    minimapCtx.beginPath();
    minimapCtx.arc(ox + Math.max(0, Math.min(scene.width, px)) * scale, oy + Math.max(0, Math.min(scene.height, py)) * scale, 3.4, 0, Math.PI * 2);
    minimapCtx.fill();
    minimapCanvas.setAttribute('data-minimap-rooms', String(scene.rooms.length));
    minimapCanvas.setAttribute('data-minimap-active-room', activeName);
    minimapCanvas.setAttribute('data-minimap-visible', 'true');
  }

  function readWasmJson(ptrFn, freeFn) {
    var ptr = ptrFn();
    if (!ptr) return '';
    var view = new DataView(wasm.memory.buffer);
    var len = view.getUint32(ptr, true);
    var bytes = new Uint8Array(wasm.memory.buffer, ptr + 4, len);
    var text = new TextDecoder().decode(bytes);
    freeFn(ptr, 4 + len);
    return text;
  }
  function parseVars(json) {
    try { var parsed = JSON.parse(json); return parsed && parsed.variables ? parsed.variables : []; }
    catch (e) { return []; }
  }

  /* ---------------- Story systems: dialogue, quests, inventory (stage 27) ---------------- */
  var storyState = { dialogue: null, prompt: null, quests: [], inventory: [], activeQuests: 0, ownedItems: 0 };
  var storySignature = '';
  var storyDialogueKey = '';
  var storyDialogueFull = '';
  var storyTyped = 0;
  var storyTypedDone = true;
  var storyTypeTimer = 0;
  var storyInventoryOpen = false;

  function storyIcon(kind) {
    if (kind === 'equip') {
      return '<svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M19 5 9 15M14 5h5v5M7 13l4 4M5 19l3-3"/></svg>';
    }
    if (kind === 'key') {
      return '<svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="8" cy="12" r="3.5"/><path d="M11.5 12H21M17 12v3M20 12v2.5"/></svg>';
    }
    return '<svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M10 4h4M11 4v4l-4.5 6.5A3.5 3.5 0 0 0 9.4 20h5.2a3.5 3.5 0 0 0 2.9-5.5L13 8V4"/><path d="M8.5 14h7"/></svg>';
  }
  function storyFullText(dialogue) {
    if (!dialogue) return '';
    var key = dialogue.dialogueId != null && dialogue.nodeId != null ? 'dialogue.' + dialogue.dialogueId + '.node.' + dialogue.nodeId : '';
    return localizeKey(key, dialogue.textFa, dialogue.textEn);
  }
  function clearNode(node) {
    while (node.firstChild) node.removeChild(node.firstChild);
  }
  function clearStoryTyping() {
    if (storyTypeTimer) { clearInterval(storyTypeTimer); storyTypeTimer = 0; }
  }
  function updateStoryTyping() {
    var textEl = storyDialogue.querySelector('[data-testid="runtime-dialogue-text"]');
    if (!textEl) return;
    var full = storyDialogueFull;
    textEl.textContent = storyTypedDone ? full : full.slice(0, storyTyped);
    textEl.setAttribute('data-typed-complete', storyTypedDone ? 'true' : 'false');
    var choices = storyDialogue.querySelector('.export-dialogue-choices');
    if (choices) choices.style.display = storyTypedDone ? 'flex' : 'none';
    var next = storyDialogue.querySelector('.export-dialogue-next');
    if (next) next.style.display = storyTypedDone ? 'inline-flex' : 'none';
  }
  function startStoryTyping(key, full) {
    clearStoryTyping();
    storyDialogueKey = key;
    storyDialogueFull = full;
    storyTyped = 0;
    storyTypedDone = full.length === 0;
    if (storyTypedDone) return;
    var reduced = false;
    try { reduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches; } catch (e) { reduced = false; }
    if (reduced) { storyTyped = full.length; storyTypedDone = true; return; }
    storyTypeTimer = setInterval(function () {
      storyTyped = Math.min(full.length, storyTyped + 1);
      if (storyTyped >= full.length) {
        storyTypedDone = true;
        clearStoryTyping();
        renderStory(true);
      } else {
        updateStoryTyping();
      }
    }, 14);
  }
  function refreshStory() {
    if (!wasm || !wasm.pixia_runtime_story_json) return;
    try {
      var parsed = JSON.parse(readWasmJson(wasm.pixia_runtime_story_json, wasm.pixia_runtime_story_free));
      if (parsed && typeof parsed === 'object') storyState = parsed;
    } catch (e) { /* keep last story payload */ }
    renderStory(false);
  }
  function storyInteract() {
    if (!wasm || !wasm.pixia_runtime_interact) return;
    wasm.pixia_runtime_interact();
    refreshStory();
  }
  function storyAdvance() {
    if (!wasm || !wasm.pixia_runtime_dialogue_advance) return;
    if (!storyTypedDone) {
      storyTyped = storyDialogueFull.length;
      storyTypedDone = true;
      clearStoryTyping();
      renderStory(true);
      return;
    }
    wasm.pixia_runtime_dialogue_advance();
    refreshStory();
  }
  function storyChoose(index) {
    if (!wasm || !wasm.pixia_runtime_dialogue_choose) return;
    if (!storyTypedDone) return;
    wasm.pixia_runtime_dialogue_choose(index);
    refreshStory();
  }
  function storyClose() {
    if (!wasm || !wasm.pixia_runtime_dialogue_close) return;
    wasm.pixia_runtime_dialogue_close();
    refreshStory();
  }
  function storyUseItem(index) {
    if (!wasm || !wasm.pixia_runtime_item_use) return;
    wasm.pixia_runtime_item_use(index);
    refreshStory();
  }
  function storyEquipItem(index) {
    if (!wasm || !wasm.pixia_runtime_item_equip) return;
    wasm.pixia_runtime_item_equip(index);
    refreshStory();
  }
  function renderStoryQuests() {
    var quests = (storyState.quests || []).filter(function (q) { return q.state === 'active'; });
    storyQuests.setAttribute('dir', lang === 'fa' ? 'rtl' : 'ltr');
    clearNode(storyQuests);
    if (state !== 'play' || !quests.length) { storyQuests.style.display = 'none'; return; }
    storyQuests.style.display = 'flex';
    storyQuests.appendChild(el('strong', null, tr().quests));
    quests.forEach(function (quest) {
      var row = el('div', { class: 'export-quest-row', 'data-testid': 'runtime-quest-' + quest.id });
      row.appendChild(el('span', { class: 'export-quest-name' }, localizeKey('quest.' + quest.id + '.name', quest.nameFa, quest.nameEn)));
      (quest.steps || []).forEach(function (step, stepIndex) {
        var line = el('div', { class: 'export-quest-step' + (step.done ? ' done' : '') });
        line.appendChild(el('span', null, localizeKey('quest.' + quest.id + '.step.' + (stepIndex + 1), step.textFa, step.textEn)));
        line.appendChild(el('span', { class: 'export-quest-num' }, bidiIsolate(formatNumber(Math.floor(step.current)) + '/' + formatNumber(step.target))));
        row.appendChild(line);
      });
      storyQuests.appendChild(row);
    });
  }
  function renderStoryPrompt() {
    var prompt = storyState.prompt;
    storyPrompt.setAttribute('dir', lang === 'fa' ? 'rtl' : 'ltr');
    clearNode(storyPrompt);
    if (state !== 'play' || !prompt || storyState.dialogue) { storyPrompt.style.display = 'none'; return; }
    storyPrompt.style.display = 'inline-flex';
    storyPrompt.appendChild(el('kbd', null, 'E'));
    storyPrompt.appendChild(el('span', null, localizeKey(prompt.npcId != null ? 'npc.' + prompt.npcId + '.prompt' : '', prompt.promptFa, prompt.promptEn)));
    storyPrompt.appendChild(el('em', null, tr().interactHint));
  }
  function renderStoryDialogue() {
    var dialogue = storyState.dialogue;
    clearNode(storyDialogue);
    if (state !== 'play' || !dialogue) {
      storyDialogue.style.display = 'none';
      if (storyDialogueKey) {
        storyDialogueKey = '';
        clearStoryTyping();
      }
      return;
    }
    storyDialogue.style.display = 'block';
    storyDialogue.setAttribute('dir', lang === 'fa' ? 'rtl' : 'ltr');
    storyDialogue.setAttribute('data-dialogue-node', String(dialogue.nodeId));
    var key = dialogue.dialogueId + ':' + dialogue.nodeId + ':' + lang;
    var full = storyFullText(dialogue);
    if (key !== storyDialogueKey) startStoryTyping(key, full);
    var card = el('div', { class: 'export-dialogue-card' });
    var head = el('div', { class: 'export-dialogue-head' });
    head.appendChild(el('span', { class: 'export-dialogue-speaker' }, dialogue.speaker ? bidiIsolate(localizeText(dialogue.speaker, dialogue.speaker)) : ''));
    var close = el('button', { type: 'button', class: 'export-dialogue-close', 'data-testid': 'runtime-dialogue-close', 'aria-label': tr().dialogueClose }, '×');
    close.addEventListener('click', storyClose);
    head.appendChild(close);
    card.appendChild(head);
    var textEl = el('p', { class: 'export-dialogue-text', 'data-testid': 'runtime-dialogue-text', 'data-typed-complete': storyTypedDone ? 'true' : 'false' }, storyTypedDone ? full : full.slice(0, storyTyped));
    card.appendChild(textEl);
    var choices = el('div', { class: 'export-dialogue-choices' });
    choices.style.display = storyTypedDone ? 'flex' : 'none';
    (dialogue.choices || []).forEach(function (choice) {
      var choiceKey = dialogue.dialogueId != null && choice.id != null ? 'dialogue.' + dialogue.dialogueId + '.choice.' + choice.id : '';
      var btn = el('button', { type: 'button', class: 'export-dialogue-choice', 'data-testid': 'runtime-dialogue-choice-' + choice.index }, localizeKey(choiceKey, choice.textFa, choice.textEn));
      btn.addEventListener('click', function () { storyChoose(choice.index); });
      choices.appendChild(btn);
    });
    if (choices.childNodes.length) card.appendChild(choices);
    var next = el('button', { type: 'button', class: 'export-dialogue-next', 'data-testid': 'runtime-dialogue-next' }, dialogue.hasNext ? tr().dialogueNext : tr().dialogueClose);
    next.style.display = storyTypedDone && !(dialogue.choices || []).length ? 'inline-flex' : 'none';
    next.addEventListener('click', function () {
      if (dialogue.hasNext) storyAdvance(); else storyClose();
    });
    if (!(dialogue.choices || []).length) card.appendChild(next);
    storyDialogue.appendChild(card);
  }
  function renderStoryInventory() {
    var items = storyState.inventory || [];
    var owned = items.filter(function (item) { return item.count > 0; });
    storyInventoryBtn.setAttribute('dir', lang === 'fa' ? 'rtl' : 'ltr');
    clearNode(storyInventoryBtn);
    if (state !== 'play' || storyState.dialogue) {
      storyInventoryBtn.style.display = 'none';
    } else {
      storyInventoryBtn.style.display = 'inline-flex';
      storyInventoryBtn.setAttribute('aria-pressed', storyInventoryOpen ? 'true' : 'false');
      storyInventoryBtn.innerHTML = '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 3 3 8l9 5 9-5-9-5Z"/><path d="M3 12.5 12 17.5l9-5"/><path d="M3 17 12 22l9-5"/></svg><span>' + tr().inventory + '</span><b>' + owned.length + '</b>';
    }
    storyInventory.setAttribute('dir', lang === 'fa' ? 'rtl' : 'ltr');
    clearNode(storyInventory);
    if (state !== 'play' || !storyInventoryOpen || storyState.dialogue) {
      storyInventory.style.display = 'none';
      return;
    }
    storyInventory.style.display = 'flex';
    var head = el('div', { class: 'export-inventory-head' });
    head.appendChild(el('strong', null, tr().inventory));
    var close = el('button', { type: 'button', class: 'export-dialogue-close', 'aria-label': tr().dialogueClose }, '×');
    close.addEventListener('click', function () { storyInventoryOpen = false; renderStory(true); });
    head.appendChild(close);
    storyInventory.appendChild(head);
    if (!owned.length) {
      storyInventory.appendChild(el('p', { class: 'export-inventory-empty' }, tr().emptyBag));
      return;
    }
    var grid = el('div', { class: 'export-inv-grid' });
    items.forEach(function (item) {
      var slot = el('div', { class: 'export-inv-slot' + (item.count === 0 ? ' empty' : ''), 'data-testid': 'runtime-inv-slot-' + item.index, 'data-item-count': String(item.count), 'data-equipped': item.equipped ? 'true' : 'false' });
      var glyph = el('span', { class: 'export-inv-glyph kind-' + item.kind });
      glyph.innerHTML = storyIcon(item.kind);
      slot.appendChild(glyph);
      slot.appendChild(el('span', { class: 'export-inv-title', title: localizeKey('item.' + item.itemId + '.desc', item.descriptionFa, item.descriptionEn) }, localizeKey('item.' + item.itemId + '.name', item.nameFa, item.nameEn)));
      slot.appendChild(el('span', { class: 'export-inv-count' }, '×' + bidiIsolate(formatNumber(item.count))));
      if (item.usable) {
        var use = el('button', { type: 'button', class: 'export-inv-action', 'data-testid': 'runtime-item-use-' + item.index }, tr().use);
        use.addEventListener('click', function () { storyUseItem(item.index); });
        slot.appendChild(use);
      } else if (item.equippable) {
        var equip = el('button', { type: 'button', class: 'export-inv-action' + (item.equipped ? ' on' : ''), 'data-testid': 'runtime-item-equip-' + item.index }, item.equipped ? tr().equipped : tr().equip);
        equip.addEventListener('click', function () { storyEquipItem(item.index); });
        slot.appendChild(equip);
      } else {
        slot.appendChild(el('span', { class: 'export-inv-note' }, tr().kinds[item.kind] || item.kind));
      }
      grid.appendChild(slot);
    });
    storyInventory.appendChild(grid);
  }
  function renderStory(force) {
    root.setAttribute('data-dialogue-active', storyState.dialogue ? 'true' : 'false');
    root.setAttribute('data-dialogue-node', storyState.dialogue ? String(storyState.dialogue.nodeId) : '0');
    root.setAttribute('data-quest-active', String(storyState.activeQuests || 0));
    root.setAttribute('data-owned-items', String(storyState.ownedItems || 0));
    root.setAttribute('data-prompt', storyState.prompt && !storyState.dialogue ? 'true' : 'false');
    var signature = JSON.stringify(storyState);
    if (!force && signature === storySignature) return;
    storySignature = signature;
    if (storyState.dialogue) {
      storyInventoryOpen = false;
      storyPrompt.style.display = 'none';
      storyQuests.style.display = 'none';
      storyInventoryBtn.style.display = 'none';
      storyInventory.style.display = 'none';
    }
    renderStoryQuests();
    renderStoryPrompt();
    renderStoryDialogue();
    renderStoryInventory();
  }
  storyPrompt.addEventListener('click', storyInteract);
  storyInventoryBtn.addEventListener('click', function () {
    storyInventoryOpen = !storyInventoryOpen;
    renderStory(true);
  });
  /* ---------------- Saves, checkpoints, persistent vars, level map (stage 28) ---------------- */
  var saveMem = {};
  var saveScope = '';
  var savePanelOpen = false;
  var mapPanelOpen = false;
  var lastPersistJson = '';
  var lastCheckpointSerial = 0;
  var checkpointPending = false;
  var saveMessage = '';
  var saveMessageError = false;

  function initSaveScope() {
    var name = String(data.projectName || data.name || 'pixia');
    var hash = 2166136261;
    for (var i = 0; i < name.length; i += 1) {
      hash ^= name.charCodeAt(i);
      hash = Math.imul(hash, 16777619);
    }
    saveScope = 'game-' + ((hash >>> 0).toString(16));
  }
  function gameKey(part) { return 'pixia.game.' + saveScope + '.' + part; }
  function desktopSaves() {
    if (!window.__PIXIA_DESKTOP__ || !window.__PIXIA_DESKTOP_SAVES__) return null;
    if (typeof window.__PIXIA_DESKTOP_SAVES__ !== 'object') return null;
    return window.__PIXIA_DESKTOP_SAVES__;
  }
  function desktopInvoke(command, key, value) {
    var internals = window.__TAURI_INTERNALS__;
    if (!internals || typeof internals.invoke !== 'function') return;
    var args = { key: key };
    if (value !== undefined) args.content = value;
    try { internals.invoke(command, args).catch(function () {}); } catch (e) { /* web build */ }
  }
  function saveRead(part) {
    var key = gameKey(part);
    var desk = desktopSaves();
    if (desk && Object.prototype.hasOwnProperty.call(desk, key)) return desk[key];
    try {
      var value = window.localStorage.getItem(key);
      if (value !== null) return value;
    } catch (e) { /* fall through to memory */ }
    return Object.prototype.hasOwnProperty.call(saveMem, key) ? saveMem[key] : null;
  }
  function saveWrite(part, value) {
    var key = gameKey(part);
    saveMem[key] = value;
    var desk = desktopSaves();
    if (desk) desk[key] = value;
    desktopInvoke('game_save_write', key, value);
    try { window.localStorage.setItem(key, value); } catch (e) { /* session-only fallback */ }
    return true;
  }
  function saveSlotCount() {
    var p = data.persistence || {};
    var n = Number(p.saveSlots || 3);
    return Math.max(1, Math.min(5, Math.floor(n)));
  }
  function writeSlot(slot, raw) {
    var key = 'slot.' + slot;
    var old = saveRead(key);
    if (old && old !== raw) saveWrite(key + '.bak', old);
    return saveWrite(key, raw);
  }
  function wasmSaveImport(text) {
    if (!wasm || !wasm.pixia_runtime_save_import) return 0;
    try {
      var bytes = new TextEncoder().encode(text);
      var ptr = wasm.pixia_alloc(bytes.length);
      new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);
      return wasm.pixia_runtime_save_import(ptr, bytes.length);
    } catch (e) { return 0; }
  }
  function wasmSaveExport(slot, checkpoint) {
    if (!wasm || !wasm.pixia_runtime_save_export) return '';
    try {
      var meta = JSON.stringify({ slot: slot, timestampMs: Date.now(), thumbnail: null, checkpoint: !!checkpoint });
      var bytes = new TextEncoder().encode(meta);
      var ptr = wasm.pixia_alloc(bytes.length);
      new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);
      var out = wasm.pixia_runtime_save_export(ptr, bytes.length);
      if (!out) return '';
      var view = new DataView(wasm.memory.buffer);
      var len = view.getUint32(out, true);
      var text = new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, out + 4, len));
      wasm.pixia_runtime_story_free(out, 4 + len);
      return text;
    } catch (e) { return ''; }
  }
  function saveMeta(raw) {
    try {
      var v = JSON.parse(raw);
      if (!v || typeof v !== 'object' || Array.isArray(v)) return null;
      var version = typeof v.saveVersion === 'number' ? v.saveVersion : 1;
      if (version !== 1 && version !== 2) return null;
      return {
        saveVersion: version,
        slot: typeof v.slot === 'number' ? v.slot : 0,
        timestampMs: typeof v.timestampMs === 'number' ? v.timestampMs : 0,
        sceneName: typeof v.sceneName === 'string' ? v.sceneName : '',
        checkpoint: v.checkpoint === true
      };
    } catch (e) { return null; }
  }
  function formatSaveTime(ms) {
    if (!isFinite(ms) || ms <= 0) return '—';
    try {
      return new Intl.DateTimeFormat(lang === 'fa' ? 'fa-IR' : 'en-US', {
        month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit'
      }).format(new Date(ms));
    } catch (e) { return '—'; }
  }
  function faNum(value) {
    if (lang !== 'fa') return String(value);
    return String(value).replace(/[0-9]/g, function (d) { return '۰۱۲۳۴۵۶۷۸۹'[Number(d)]; });
  }
  function syncAfterSaveLoad() {
    if (!wasm || !renderer) return;
    var active = wasm.pixia_runtime_active_scene ? wasm.pixia_runtime_active_scene() : 0;
    if (renderer.sceneIndex !== active) renderer.setScene(active);
    lastScene = active;
    readState();
    prev.set(current);
    resetCamera();
    syncCamera(0);
    lastCoin = wasm.pixia_runtime_variable_count() > 0 ? wasm.pixia_runtime_variable_value(0) : 0;
    root.setAttribute('data-goal', 'false');
    ui.settingsOpen = false;
    uiSync();
    syncPersistProfile();
    updateStats();
    refreshStory();
  }
  function syncPersistProfile() {
    if (!wasm || !wasm.pixia_runtime_persistent_vars_json) return;
    try {
      var json = readWasmJson(wasm.pixia_runtime_persistent_vars_json, wasm.pixia_runtime_story_free);
      if (json && json !== lastPersistJson) {
        lastPersistJson = json;
        saveWrite('persist', json);
      }
    } catch (e) { /* best effort */ }
  }
  function loadPersistProfile() {
    lastPersistJson = '';
    if (!wasm || !wasm.pixia_runtime_persistent_vars_load) return;
    var raw = saveRead('persist');
    if (!raw) return;
    try {
      var bytes = new TextEncoder().encode(raw);
      var ptr = wasm.pixia_alloc(bytes.length);
      new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);
      wasm.pixia_runtime_persistent_vars_load(ptr, bytes.length);
    } catch (e) { /* ignore corrupt profile */ }
  }
  function setSaveMessage(message, isError) {
    saveMessage = message || '';
    saveMessageError = !!isError;
  }
  function loadSlotWithRecovery(slot) {
    var primary = saveRead('slot.' + slot);
    if (primary === null) return { ok: false, source: 'empty' };
    var code = wasmSaveImport(primary);
    if (code !== 0) return { ok: true, source: 'slot', migrated: code === 2 };
    var backup = saveRead('slot.' + slot + '.bak');
    if (backup !== null) {
      code = wasmSaveImport(backup);
      if (code !== 0) {
        saveWrite('slot.' + slot, backup);
        return { ok: true, source: 'backup', migrated: code === 2 };
      }
    }
    var auto = saveRead('autosave');
    if (auto !== null) {
      code = wasmSaveImport(auto);
      if (code !== 0) return { ok: true, source: 'autosave', migrated: code === 2 };
    }
    var count = saveSlotCount();
    for (var other = 1; other <= count; other += 1) {
      if (other === slot) continue;
      var raw = saveRead('slot.' + other);
      if (raw === null) continue;
      code = wasmSaveImport(raw);
      if (code !== 0) return { ok: true, source: 'other', migrated: code === 2, slot: other };
    }
    return { ok: false, source: 'corrupt' };
  }
  function saveToSlot(slot) {
    if (!wasm || state !== 'play') return;
    var raw = wasmSaveExport(slot, false);
    if (!raw) { setSaveMessage(tr().saveFailMsg, true); renderSavePanel(); return; }
    writeSlot(slot, raw);
    setSaveMessage(tr().savedMsg, false);
    syncPersistProfile();
    renderSavePanel();
  }
  function loadFromSlot(slot) {
    if (!wasm || state !== 'play') return;
    var result = loadSlotWithRecovery(slot);
    if (!result.ok) {
      setSaveMessage(result.source === 'empty' ? tr().emptySlot : tr().corruptLostMsg, true);
      renderSavePanel();
      return;
    }
    if (result.source === 'slot') setSaveMessage(result.migrated ? tr().migratedMsg : tr().loadedMsg, false);
    else if (result.source === 'backup') setSaveMessage(tr().recoverBackupMsg, false);
    else if (result.source === 'autosave') setSaveMessage(tr().recoverAutoMsg, false);
    else setSaveMessage(tr().recoverOtherMsg, false);
    syncAfterSaveLoad();
    renderSavePanel();
  }
  function loadAutosave() {
    if (!wasm || state !== 'play') return;
    var raw = saveRead('autosave');
    if (!raw) { setSaveMessage(tr().emptySlot, true); renderSavePanel(); return; }
    var code = wasmSaveImport(raw);
    if (code === 0) { setSaveMessage(tr().corruptLostMsg, true); renderSavePanel(); return; }
    setSaveMessage(code === 2 ? tr().migratedMsg : tr().loadedMsg, false);
    syncAfterSaveLoad();
    renderSavePanel();
  }
  function exportSaveFile(slot) {
    var raw = saveRead('slot.' + slot);
    if (!raw) { setSaveMessage(tr().emptySlot, true); renderSavePanel(); return; }
    try {
      var blob = new Blob([raw], { type: 'application/json' });
      var url = URL.createObjectURL(blob);
      var a = document.createElement('a');
      a.href = url;
      a.download = 'pixia-save-' + slot + '.json';
      document.body.appendChild(a);
      a.click();
      a.remove();
      window.setTimeout(function () { URL.revokeObjectURL(url); }, 4000);
    } catch (e) { setSaveMessage(tr().saveFailMsg, true); renderSavePanel(); }
  }
  function openImportPicker() { importInput.value = ''; importInput.click(); }
  importInput.addEventListener('change', function () {
    var file = importInput.files && importInput.files[0];
    if (!file) return;
    if (file.size > 2 * 1024 * 1024) { setSaveMessage(tr().importFailMsg, true); renderSavePanel(); return; }
    file.text().then(function (text) {
      var code = wasmSaveImport(text);
      if (code === 0) { setSaveMessage(tr().importFailMsg, true); renderSavePanel(); return; }
      var target = 1;
      for (var s = 1; s <= saveSlotCount(); s += 1) {
        if (saveRead('slot.' + s) === null) { target = s; break; }
      }
      writeSlot(target, text);
      setSaveMessage(code === 2 ? tr().migratedMsg : tr().loadedMsg, false);
      syncAfterSaveLoad();
      renderSavePanel();
    }).catch(function () {
      setSaveMessage(tr().importFailMsg, true);
      renderSavePanel();
    });
  });
  function queueCheckpointAutosave() {
    var p = data.persistence || {};
    if (checkpointPending || p.autosaveCheckpoints === false || state !== 'play') return;
    checkpointPending = true;
    window.setTimeout(function () {
      checkpointPending = false;
      if (!wasm || state !== 'play') return;
      var raw = wasmSaveExport(0, true);
      if (raw) saveWrite('autosave', raw);
      if (savePanelOpen) renderSavePanel();
    }, 0);
  }
  function makeButton(className, testId, label, handler) {
    var btn = el('button', { type: 'button', class: className, 'data-testid': testId }, label);
    btn.addEventListener('click', function (event) { event.stopPropagation(); handler(); });
    return btn;
  }
  function renderSavePanel() {
    savePanel.innerHTML = '';
    savePanel.style.display = savePanelOpen ? 'flex' : 'none';
    savePanel.setAttribute('dir', lang === 'fa' ? 'rtl' : 'ltr');
    savePanel.setAttribute('data-open', savePanelOpen ? 'true' : 'false');
    if (!savePanelOpen) return;
    var head = el('div', { class: 'export-saves-head' });
    head.appendChild(el('strong', null, tr().saves));
    head.appendChild(makeButton('export-panel-close', 'runtime-save-close', tr().close, function () {
      savePanelOpen = false; renderSavePanel();
    }));
    savePanel.appendChild(head);
    if (saveMessage) {
      savePanel.appendChild(el('p', { class: 'export-save-msg' + (saveMessageError ? ' error' : ''), 'data-testid': 'runtime-save-message' }, saveMessage));
    }
    var auto = saveRead('autosave');
    var autoMeta = auto ? saveMeta(auto) : null;
    if (auto) {
      var autoCard = el('div', { class: 'export-save-card autosave', 'data-testid': 'runtime-autosave-card' });
      var autoInfo = el('span', { class: 'export-save-info' });
      autoInfo.appendChild(el('strong', null, tr().checkpoint));
      autoInfo.appendChild(el('em', null, (autoMeta && (autoMeta.sceneName || tr().legacy)) || tr().legacy));
      autoInfo.appendChild(el('small', null, formatSaveTime(autoMeta ? autoMeta.timestampMs : 0)));
      autoCard.appendChild(autoInfo);
      autoCard.appendChild(makeButton('export-save-action primary', 'runtime-autosave-load', tr().load, loadAutosave));
      savePanel.appendChild(autoCard);
    }
    var count = saveSlotCount();
    for (var slot = 1; slot <= count; slot += 1) {
      var raw = saveRead('slot.' + slot);
      var meta = raw ? saveMeta(raw) : null;
      var corrupt = raw !== null && meta === null;
      var card = el('div', {
        class: 'export-save-card' + (corrupt ? ' corrupt' : ''),
        'data-testid': 'runtime-save-slot-' + slot,
        'data-empty': raw === null ? 'true' : 'false',
        'data-corrupt': corrupt ? 'true' : 'false'
      });
      var info = el('span', { class: 'export-save-info' });
      info.appendChild(el('strong', null, tr().slotLabel + ' ' + faNum(slot)));
      if (corrupt) info.appendChild(el('em', { class: 'bad' }, tr().corruptMsg));
      else if (meta) {
        info.appendChild(el('em', null, meta.sceneName || tr().legacy));
        info.appendChild(el('small', null, formatSaveTime(meta.timestampMs) + (meta.saveVersion === 1 ? ' · ' + tr().legacy : '')));
      } else info.appendChild(el('em', null, tr().emptySlot));
      card.appendChild(info);
      var actions = el('span', { class: 'export-save-actions' });
      actions.appendChild(makeButton('export-save-action primary', 'runtime-save-slot-btn-' + slot, tr().saveHere, function (s) { return function () { saveToSlot(s); }; }(slot)));
      var loadBtn = makeButton('export-save-action', 'runtime-load-slot-' + slot, tr().load, function (s) { return function () { loadFromSlot(s); }; }(slot));
      if (raw === null) loadBtn.disabled = true;
      actions.appendChild(loadBtn);
      var exportBtn = makeButton('export-save-action', 'runtime-export-slot-' + slot, tr().exportSave, function (s) { return function () { exportSaveFile(s); }; }(slot));
      if (raw === null) exportBtn.disabled = true;
      actions.appendChild(exportBtn);
      card.appendChild(actions);
      savePanel.appendChild(card);
    }
    var importBtn = makeButton('export-import-btn', 'runtime-import-btn', tr().importSave, openImportPicker);
    savePanel.appendChild(importBtn);
  }
  function levelMapData() {
    return data.levelMap && data.levelMap.nodes && data.levelMap.nodes.length ? data.levelMap : null;
  }
  function variableValueById(id) {
    if (id === null || id === undefined || !wasm) return 0;
    for (var i = 0; i < data.variables.length; i += 1) {
      if (data.variables[i].id === id) return wasm.pixia_runtime_variable_value(i);
    }
    return 0;
  }
  function nodeUnlocked(node) {
    if (node.unlockVariable === null || node.unlockVariable === undefined) return true;
    return variableValueById(node.unlockVariable) >= 1;
  }
  function nodeStars(node) {
    if (node.starsVariable === null || node.starsVariable === undefined) return 0;
    return Math.max(0, Math.min(3, Math.round(variableValueById(node.starsVariable))));
  }
  function openSceneFromMap(sceneId) {
    if (!wasm || !wasm.pixia_runtime_start_scene) return;
    if (wasm.pixia_runtime_start_scene(sceneId)) {
      mapPanelOpen = false;
      renderMapPanel();
      syncAfterSaveLoad();
    }
  }
  function renderMapPanel() {
    mapPanel.innerHTML = '';
    mapPanel.style.display = mapPanelOpen ? 'flex' : 'none';
    mapPanel.setAttribute('dir', lang === 'fa' ? 'rtl' : 'ltr');
    if (!mapPanelOpen) return;
    var lm = levelMapData();
    if (!lm) { mapPanelOpen = false; mapPanel.style.display = 'none'; return; }
    var head = el('div', { class: 'export-saves-head' });
    head.appendChild(el('strong', null, localizeText(lm.titleFa, lm.titleEn)));
    head.appendChild(makeButton('export-panel-close', 'runtime-map-close', tr().close, function () {
      mapPanelOpen = false; renderMapPanel();
    }));
    mapPanel.appendChild(head);
    var grid = el('div', { class: 'export-level-grid' });
    for (var i = 0; i < lm.nodes.length; i += 1) {
      var node = lm.nodes[i];
      var unlocked = nodeUnlocked(node);
      var stars = nodeStars(node);
      var card = el('button', {
        type: 'button',
        class: 'export-level-card ' + (unlocked ? 'open' : 'locked'),
        'data-testid': 'runtime-level-node-' + i,
        'data-locked': unlocked ? 'false' : 'true',
        'data-stars': String(stars)
      });
      card.disabled = !unlocked;
      var art = el('span', { class: 'export-level-art' });
      art.appendChild(el('span', { class: 'export-level-num' }, faNum(i + 1)));
      if (!unlocked) art.appendChild(el('span', { class: 'export-level-lock' }, LOCK_SVG + ' ' + tr().locked));
      card.appendChild(art);
      card.appendChild(el('span', { class: 'export-level-name' }, localizeText(node.titleFa, node.titleEn)));
      var row = el('span', { class: 'export-level-stars' });
      for (var st = 0; st < 3; st += 1) {
        row.appendChild(el('span', { class: 'export-level-star' + (st < stars ? ' on' : '') }, STAR_SVG));
      }
      card.appendChild(row);
      (function (sceneId) {
        card.addEventListener('click', function () { openSceneFromMap(sceneId); });
      })(node.scene);
      grid.appendChild(card);
    }
    mapPanel.appendChild(grid);
  }
  function syncSaveTools() {
    var playing = state === 'play' && !!wasm;
    saveTools.style.display = playing ? 'flex' : 'none';
    saveTools.setAttribute('dir', lang === 'fa' ? 'rtl' : 'ltr');
    saveToggleBtn.querySelector('span').textContent = tr().saves;
    mapToggleBtn.querySelector('span').textContent = tr().map;
    mapToggleBtn.style.display = levelMapData() ? 'inline-flex' : 'none';
    if (!playing) {
      if (savePanelOpen) { savePanelOpen = false; renderSavePanel(); }
      if (mapPanelOpen) { mapPanelOpen = false; renderMapPanel(); }
    }
  }
  saveToggleBtn.addEventListener('click', function () {
    savePanelOpen = !savePanelOpen;
    mapPanelOpen = false;
    saveMessage = '';
    saveMessageError = false;
    renderMapPanel();
    renderSavePanel();
  });
  mapToggleBtn.addEventListener('click', function () {
    mapPanelOpen = !mapPanelOpen;
    savePanelOpen = false;
    renderSavePanel();
    renderMapPanel();
  });

  function renderScriptError() {
    if (!scriptError) { scriptErrorEl.style.display = 'none'; return; }
    var fa = lang === 'fa';
    scriptErrorEl.setAttribute('dir', fa ? 'rtl' : 'ltr');
    var title = fa ? 'خطای کد بازی' : 'Game script error';
    var hint = fa ? 'بازی امن متوقف شد. کد را درست کن و دوباره اجرا کن.' : 'The game paused safely. Fix the code and play again.';
    var lineText = scriptError.line ? ((fa ? 'خط ' : 'Line ') + scriptError.line + ':' + (scriptError.column || 1)) : '';
    scriptErrorEl.innerHTML = '';
    var card = el('div', { class: 'export-script-card' });
    card.appendChild(el('span', { class: 'export-script-mark' }, 'Pixia'));
    card.appendChild(el('strong', null, title));
    if (scriptError.behaviourName) card.appendChild(el('span', { class: 'export-script-where' }, scriptError.behaviourName));
    card.appendChild(el('code', { class: 'export-script-message' }, String(scriptError.message || 'script error')));
    if (lineText) card.appendChild(el('span', { class: 'export-script-line', 'data-testid': 'runtime-script-error-line' }, lineText));
    card.appendChild(el('p', null, hint));
    var ok = el('button', { type: 'button', class: 'export-script-ok', 'data-testid': 'script-error-close' }, fa ? 'باشه' : 'OK');
    ok.addEventListener('click', function () { scriptErrorEl.style.display = 'none'; });
    card.appendChild(ok);
    scriptErrorEl.appendChild(card);
    scriptErrorEl.style.display = 'grid';
  }
  function renderScriptConsole() {
    if (!scriptLogs.length) { scriptConsoleEl.style.display = 'none'; return; }
    var fa = lang === 'fa';
    scriptConsoleEl.setAttribute('dir', fa ? 'rtl' : 'ltr');
    scriptConsoleEl.innerHTML = '';
    var head = el('div', { class: 'export-console-head' });
    head.appendChild(el('strong', null, fa ? 'کنسول' : 'Console'));
    var clear = el('button', { type: 'button', 'data-testid': 'runtime-console-clear' }, fa ? 'پاک کردن' : 'Clear');
    clear.addEventListener('click', function () { scriptLogs = []; renderScriptConsole(); });
    head.appendChild(clear);
    scriptConsoleEl.appendChild(head);
    for (var i = 0; i < scriptLogs.length; i += 1) {
      var entry = scriptLogs[i];
      var line = el('div', { class: 'export-console-line level-' + (entry.level || 'log') });
      line.appendChild(el('span', { class: 'export-console-tick' }, String(entry.tick || 0)));
      line.appendChild(el('span', { class: 'export-console-msg' }, String(entry.message || '')));
      scriptConsoleEl.appendChild(line);
    }
    scriptConsoleEl.style.display = 'grid';
  }
  function appendScriptLogs(logs) {
    for (var i = 0; i < logs.length; i += 1) scriptLogs.push(logs[i]);
    if (scriptLogs.length > 50) scriptLogs = scriptLogs.slice(-50);
    root.setAttribute('data-script-console-count', String(scriptLogs.length));
    renderScriptConsole();
  }
  function disposeScriptHost() {
    if (scriptDeadline) { clearTimeout(scriptDeadline); scriptDeadline = 0; }
    if (scriptHost) { try { scriptHost.terminate(); } catch (e) {} }
    scriptHost = null; scriptReady = false; scriptBusy = false; scriptFailed = false; scriptError = null;
    scriptErrorEl.style.display = 'none';
  }
  function failScript(error) {
    if (scriptFailed) return;
    scriptFailed = true; scriptReady = false; scriptBusy = false;
    if (scriptDeadline) { clearTimeout(scriptDeadline); scriptDeadline = 0; }
    if (scriptHost) { try { scriptHost.terminate(); } catch (e) {} scriptHost = null; }
    scriptError = error || { code: 'worker', message: 'unknown script error' };
    state = 'script-error';
    if (raf) { cancelAnimationFrame(raf); raf = 0; }
    root.setAttribute('data-script-error', 'true');
    root.setAttribute('data-script-error-line', scriptError.line ? String(scriptError.line) : '');
    renderScriptError();
  }
  function applyScriptActions(actions) {
    try {
      var encoded = new TextEncoder().encode(JSON.stringify(actions));
      var ptr = wasm.pixia_alloc(encoded.length);
      new Uint8Array(wasm.memory.buffer, ptr, encoded.length).set(encoded);
      wasm.pixia_runtime_script_actions(ptr, encoded.length);
      readState();
      prev.set(current);
    } catch (e) { failScript({ code: 'worker', message: String(e && e.message ? e.message : e) }); }
  }
  function onScriptMessage(msg) {
    if (!msg || scriptFailed) return;
    if (msg.logs && msg.logs.length) appendScriptLogs(msg.logs);
    if (msg.type === 'ready') { scriptReady = true; return; }
    if (scriptDeadline) { clearTimeout(scriptDeadline); scriptDeadline = 0; }
    scriptBusy = false;
    if (msg.type === 'error') { failScript(msg.error); return; }
    if (msg.type === 'actions' && msg.actions && msg.actions.length) applyScriptActions(msg.actions);
  }
  function initScriptHost() {
    disposeScriptHost();
    root.setAttribute('data-script-error', 'false');
    root.setAttribute('data-script-error-line', '');
    root.setAttribute('data-script-console-count', '0');
    scriptLogs = [];
    renderScriptConsole();
    var scripts = [];
    var behaviours = data.behaviours || [];
    for (var i = 0; i < behaviours.length; i += 1) {
      var behaviour = behaviours[i];
      if (behaviour.script && behaviour.script.code) scripts.push({ id: behaviour.id, owner: behaviour.owner, name: behaviour.name, code: behaviour.script.code });
    }
    if (!scripts.length || typeof Worker === 'undefined') return;
    var entities = [], scenes = [];
    var allScenes = data.scenes || [];
    for (var s = 0; s < allScenes.length; s += 1) {
      scenes.push({ id: allScenes[s].id, name: allScenes[s].name });
      var list = allScenes[s].entities || [];
      for (var e = 0; e < list.length; e += 1) entities.push({ id: list[e].id, name: list[e].name });
    }
    try {
      var blob = new Blob([SCRIPT_WORKER_SOURCE], { type: 'text/javascript' });
      var url = URL.createObjectURL(blob);
      var worker = new Worker(url);
      URL.revokeObjectURL(url);
      scriptHost = worker;
      worker.onmessage = function (ev) { onScriptMessage(ev.data); };
      worker.onerror = function (ev) { failScript({ code: 'worker', message: (ev && ev.message) || 'script worker crashed' }); };
      worker.postMessage({
        type: 'init',
        apiVersion: data.gameApiVersion || 1,
        scripts: scripts,
        entities: entities,
        scenes: scenes,
        variables: parseVars(readWasmJson(wasm.pixia_runtime_variables_json, wasm.pixia_runtime_variables_free))
      });
    } catch (e) { failScript({ code: 'worker', message: String(e && e.message ? e.message : e) }); }
  }
  function pumpScripts(tick) {
    if (!scriptHost || !scriptReady || scriptBusy || scriptFailed) return;
    var eventsText = readWasmJson(wasm.pixia_runtime_script_events, wasm.pixia_runtime_script_events_free);
    if (!eventsText || eventsText === '[]') return;
    var events;
    try { events = JSON.parse(eventsText); } catch (e) { return; }
    if (!events.length) return;
    scriptBusy = true;
    scriptDeadline = setTimeout(function () {
      failScript({ code: 'timeout', message: 'script exceeded the ' + SCRIPT_BUDGET_MS + ' ms per-tick CPU budget and was stopped' });
    }, SCRIPT_BUDGET_MS);
    scriptHost.postMessage({
      type: 'frame',
      tick: Number(tick) || 0,
      events: events,
      variables: parseVars(readWasmJson(wasm.pixia_runtime_variables_json, wasm.pixia_runtime_variables_free))
    });
  }

  function tr() { return T[lang]; }
  var qualityLow = false;
  var qualityAutoTier = 'high';
  var qualityResolved = false;
  function detectAutoTier() {
    var weak = forceTouch || ('ontouchstart' in window) || ((navigator.maxTouchPoints || 0) > 0);
    if (typeof navigator.deviceMemory === 'number' && navigator.deviceMemory <= 4) weak = true;
    if (typeof navigator.hardwareConcurrency === 'number' && navigator.hardwareConcurrency > 0 && navigator.hardwareConcurrency <= 4) weak = true;
    try { if (navigator.connection && navigator.connection.saveData) weak = true; } catch (e) {}
    try {
      var probe = document.createElement('canvas');
      var gl = probe.getContext('webgl2') || probe.getContext('webgl');
      if (gl) {
        var ext = gl.getExtension('WEBGL_debug_renderer_info');
        var rendererName = ext ? gl.getParameter(ext.UNMASKED_RENDERER_WEBGL) : '';
        if (/swiftshader|llvmpipe|software|basic render/i.test(String(rendererName))) weak = true;
      }
    } catch (e) {}
    var cfg = data.mobile || {};
    if (cfg.defaultLowTier === false) weak = false;
    return weak ? 'low' : 'high';
  }
  function updateQualityBtn() {
    if (!qualityBtn) return;
    qualityBtn.textContent = qualityLow ? tr().qualityLow : tr().qualityHigh;
    qualityBtn.setAttribute('aria-pressed', qualityLow ? 'true' : 'false');
  }
  function applyQuality(low, source) {
    qualityLow = !!low;
    if (wasm && wasm.pixia_runtime_set_quality) wasm.pixia_runtime_set_quality(qualityLow ? 1 : 0);
    root.setAttribute('data-quality', qualityLow ? 'low' : 'high');
    root.setAttribute('data-auto-tier', qualityAutoTier);
    if (source) root.setAttribute('data-quality-source', source);
    updateQualityBtn();
  }
  function resolveInitialQuality() {
    qualityAutoTier = detectAutoTier();
    if (qualityResolved) return { low: qualityLow, source: root.getAttribute('data-quality-source') || 'auto' };
    qualityResolved = true;
    var param = null;
    try { param = new URLSearchParams(window.location.search).get('quality'); } catch (e) {}
    if (param === 'low' || param === 'high') return { low: param === 'low', source: 'query' };
    var stored = null;
    try { stored = window.localStorage.getItem('pixia.quality.' + (data.projectName || 'Pixia Game')); } catch (e) {}
    if (stored === 'low' || stored === 'high') return { low: stored === 'low', source: 'user' };
    return { low: qualityAutoTier === 'low', source: 'auto' };
  }
  qualityBtn.addEventListener('click', function (event) {
    event.stopPropagation();
    var next = !qualityLow;
    try { window.localStorage.setItem('pixia.quality.' + (data.projectName || 'Pixia Game'), next ? 'low' : 'high'); } catch (e) {}
    applyQuality(next, 'user');
  });
  var a11yOpen = false;
  var rebindAction = null;
  function toggleA11y(open) {
    a11yOpen = open;
    a11yPanel.style.display = open ? 'grid' : 'none';
    if (open) renderA11yPanel();
    root.setAttribute('data-a11y-panel', open ? 'open' : 'closed');
  }
  function showCaption(clip) {
    if (!clip) return;
    var t = A11Y_TEXT[lang];
    captionEl.textContent = t.captionPrefix + clip;
    captionEl.style.display = 'block';
    if (captionTimer) clearTimeout(captionTimer);
    captionTimer = setTimeout(function () { captionEl.style.display = 'none'; captionTimer = null; }, 1400);
  }
  var LEADERBOARD_TEXT = {
    fa: { button: 'جدول امتیازها', title: 'جدول امتیازهای محلی', empty: 'هنوز رکوردی ثبت نشده.', name: 'اسم بازیکن', score: 'امتیاز', save: 'ثبت امتیاز', close: 'بستن', invalid: 'اسم را پر کن و امتیاز باید عدد سالم باشه.', tampered: 'رکوردهای دست‌کاری‌شده حذف شدند.' },
    en: { button: 'Leaderboard', title: 'Local leaderboard', empty: 'No scores saved yet.', name: 'Player name', score: 'Score', save: 'Save score', close: 'Close', invalid: 'Enter a name; score must be a valid number.', tampered: 'Tampered entries were rejected.' }
  };
  var leaderboardOpen = false;
  function leaderboardStorageKey() { return 'pixia.leaderboard.' + (data.projectName || 'Pixia Game'); }
  function leaderboardHash(name, score) {
    var text = name + '|' + score + '|pixia-v1';
    var hash = 0x811c9dc5;
    for (var i = 0; i < text.length; i += 1) {
      hash ^= text.charCodeAt(i);
      hash = (hash * 0x01000193) >>> 0;
    }
    return hash.toString(16);
  }
  var leaderboardTampered = false;
  function loadLeaderboard() {
    var result = [];
    leaderboardTampered = false;
    try {
      var raw = window.localStorage.getItem(leaderboardStorageKey());
      if (!raw) return result;
      var parsed = JSON.parse(raw);
      if (!Array.isArray(parsed)) return result;
      for (var i = 0; i < parsed.length; i += 1) {
        var entry = parsed[i];
        if (!entry || typeof entry.name !== 'string' || typeof entry.score !== 'number' || typeof entry.hash !== 'string') {
          leaderboardTampered = true;
          continue;
        }
        var name = entry.name.trim().slice(0, 24);
        var score = Math.floor(entry.score);
        if (name.length === 0 || !isFinite(score) || score < 0 || score > 99999999 || entry.hash !== leaderboardHash(name, score)) {
          leaderboardTampered = true;
          continue;
        }
        result.push({ name: name, score: score, hash: entry.hash });
      }
      result.sort(function (a, b) { return b.score - a.score || a.name.localeCompare(b.name); });
      return result.slice(0, 10);
    } catch (e) { return result; }
  }
  function currentGameScore() {
    if (!wasm || !wasm.pixia_runtime_variable_count) return 0;
    var total = 0;
    var found = false;
    var vars = data.variables || [];
    for (var i = 0; i < vars.length; i += 1) {
      if (vars[i].name === 'p1_score' || vars[i].name === 'p2_score') {
        total += wasm.pixia_runtime_variable_value(i);
        found = true;
      }
    }
    if (!found && vars.length > 0) total = wasm.pixia_runtime_variable_value(0);
    return Math.max(0, Math.floor(total));
  }
  function saveLeaderboardEntry(name, score) {
    var cleanName = String(name || '').replace(/[\u0000-\u001f]/g, '').trim().slice(0, 24);
    var cleanScore = Math.floor(Number(score));
    if (cleanName.length === 0 || !isFinite(cleanScore) || cleanScore < 0 || cleanScore > 99999999) return null;
    var entries = loadLeaderboard();
    entries.push({ name: cleanName, score: cleanScore, hash: leaderboardHash(cleanName, cleanScore) });
    entries.sort(function (a, b) { return b.score - a.score || a.name.localeCompare(b.name); });
    entries = entries.slice(0, 10);
    try { window.localStorage.setItem(leaderboardStorageKey(), JSON.stringify(entries)); } catch (e) {}
    root.setAttribute('data-leaderboard-count', String(entries.length));
    return entries;
  }
  function toggleLeaderboard(open) {
    leaderboardOpen = open;
    leaderboardPanel.style.display = open ? 'grid' : 'none';
    if (open) renderLeaderboardPanel();
    root.setAttribute('data-leaderboard-open', open ? 'true' : 'false');
  }
  function renderLeaderboardPanel() {
    var t = LEADERBOARD_TEXT[lang];
    leaderboardPanel.innerHTML = '';
    leaderboardPanel.setAttribute('dir', lang === 'fa' ? 'rtl' : 'ltr');
    leaderboardPanel.setAttribute('aria-label', t.title);
    var head = el('div', { class: 'a11y-head' });
    head.appendChild(el('strong', null, t.title));
    var closeBtn = el('button', { type: 'button', class: 'a11y-close', 'data-testid': 'leaderboard-close', 'aria-label': t.close }, '×');
    closeBtn.addEventListener('click', function () { toggleLeaderboard(false); });
    head.appendChild(closeBtn);
    leaderboardPanel.appendChild(head);
    var entries = loadLeaderboard();
    if (leaderboardTampered) leaderboardPanel.appendChild(el('p', { class: 'a11y-note', 'data-testid': 'leaderboard-tamper' }, t.tampered));
    var list = el('div', { class: 'leaderboard-list', 'data-testid': 'leaderboard-list' });
    if (!entries.length) list.appendChild(el('p', { class: 'a11y-note' }, t.empty));
    entries.forEach(function (entry, index) {
      var row = el('div', { class: 'leaderboard-row', 'data-testid': 'leaderboard-row-' + index });
      row.appendChild(el('span', { class: 'leaderboard-rank' }, '#' + (index + 1)));
      row.appendChild(el('span', { class: 'leaderboard-name' }, entry.name));
      row.appendChild(el('strong', null, formatNumber(entry.score)));
      list.appendChild(row);
    });
    leaderboardPanel.appendChild(list);
    var scoreLine = el('p', { class: 'a11y-note', 'data-testid': 'leaderboard-current-score' }, t.score + ': ' + formatNumber(currentGameScore()));
    leaderboardPanel.appendChild(scoreLine);
    var row = el('div', { class: 'leaderboard-save-row' });
    var input = el('input', { type: 'text', maxlength: '24', placeholder: t.name, 'data-testid': 'leaderboard-name', 'aria-label': t.name });
    row.appendChild(input);
    var save = el('button', { type: 'button', class: 'a11y-reset', 'data-testid': 'leaderboard-save' }, t.save);
    var message = el('p', { class: 'a11y-note', 'data-testid': 'leaderboard-message' });
    save.addEventListener('click', function () {
      var saved = saveLeaderboardEntry(input.value, currentGameScore());
      if (!saved) {
        message.textContent = t.invalid;
        root.setAttribute('data-leaderboard-status', 'invalid');
      } else {
        message.textContent = '';
        root.setAttribute('data-leaderboard-status', 'saved');
        renderLeaderboardPanel();
      }
    });
    row.appendChild(save);
    leaderboardPanel.appendChild(row);
    leaderboardPanel.appendChild(message);
  }
  leaderboardBtn.addEventListener('click', function (event) {
    event.stopPropagation();
    toggleLeaderboard(!leaderboardOpen);
  });
  var MODS_TEXT = {
    fa: { button: 'مادها', title: 'مادهای بازی (فقط داده)', load: 'بارگذاری فایل ماد', clear: 'پاک کردن مادها', empty: 'مادی نصب نشده.', close: 'بستن', installed: 'نصب‌شده', errSize: 'فایل ماد از ۵۱۲ کیلوبایت بزرگ‌تره.', errJson: 'فایل ماد JSON سالمی نیست.', errVersion: 'این ماد با نسخهٔ بازی سازگار نیست.', errLicence: 'ماد مجوز مشخصی نداره؛ نصب نشد.', errCode: 'ماد نمی‌تونه کد یا اسکریپت اجرا کنه.', errPath: 'مسیر فایل داخل ماد امن نیست.', errFormat: 'فرمت ماد پشتیبانی نمی‌شه.' },
    en: { button: 'Mods', title: 'Game mods (data-only)', load: 'Load mod file', clear: 'Clear mods', empty: 'No mods installed.', close: 'Close', installed: 'installed', errSize: 'Mod file is larger than 512 KB.', errJson: 'That mod file is not valid JSON.', errVersion: 'This mod is not compatible with this game version.', errLicence: 'The mod has no licence; not installed.', errCode: 'Mods cannot contain executable code or scripts in v1.', errPath: 'The mod contains an unsafe file path.', errFormat: 'Unsupported mod format.' }
  };
  var modsOpen = false;
  function modsStorageKey() { return 'pixia.mods.' + (data.projectName || 'Pixia Game'); }
  function modHasForbiddenKey(value) {
    if (Array.isArray(value)) return value.some(modHasForbiddenKey);
    if (value && typeof value === 'object') {
      return Object.keys(value).some(function (key) {
        var lower = key.toLowerCase();
        return lower === 'script' || lower === 'code' || lower === 'sourcecode' || lower === 'exec' || lower === 'eval' || modHasForbiddenKey(value[key]);
      });
    }
    return false;
  }
  function modHasUnsafePath(value) {
    if (Array.isArray(value)) return value.some(modHasUnsafePath);
    if (value && typeof value === 'object') {
      return Object.keys(value).some(function (key) {
        if (key === 'path' && typeof value[key] === 'string') {
          var path = value[key];
          if (path.indexOf('..') >= 0 || path.indexOf('\\') >= 0 || path.charAt(0) === '/') return true;
        }
        return modHasUnsafePath(value[key]);
      });
    }
    return false;
  }
  function cachedMods() {
    try {
      var raw = window.localStorage.getItem(modsStorageKey());
      var parsed = raw ? JSON.parse(raw) : [];
      return Array.isArray(parsed) ? parsed : [];
    } catch (e) { return []; }
  }
  function applyModVariables(mod) {
    var vars = mod && mod.data && Array.isArray(mod.data.variables) ? mod.data.variables : [];
    for (var i = 0; i < vars.length; i += 1) {
      var incoming = vars[i];
      if (!incoming || typeof incoming.name !== 'string') continue;
      for (var vi = 0; vi < (data.variables || []).length; vi += 1) {
        if (data.variables[vi].name !== incoming.name) continue;
        data.variables[vi].value = incoming.value;
        if (wasm && wasm.pixia_runtime_set_variable && incoming.value && typeof incoming.value.value === 'number') {
          wasm.pixia_runtime_set_variable(vi, incoming.value.value);
        }
        if (wasm && wasm.pixia_runtime_set_variable && incoming.value && typeof incoming.value.value === 'boolean') {
          wasm.pixia_runtime_set_variable(vi, incoming.value.value ? 1 : 0);
        }
      }
    }
  }
  function applyInstalledMods() {
    var mods = cachedMods();
    for (var i = 0; i < mods.length; i += 1) applyModVariables(mods[i]);
    root.setAttribute('data-mod-count', String(mods.length));
    if (renderer && wasm) updateStats();
  }
  function setModError(message) {
    root.setAttribute('data-mod-error', message ? 'true' : 'false');
    var elErr = modsPanel.querySelector('[data-testid="mod-error"]');
    if (elErr) elErr.textContent = message || '';
  }
  function validateMod(object) {
    var t = MODS_TEXT[lang];
    if (!object || typeof object !== 'object' || Array.isArray(object)) return t.errFormat;
    if (object.formatVersion !== 1) return t.errFormat;
    if (typeof object.id !== 'string' || object.id.length < 1 || !/^[A-Za-z0-9_-]+$/.test(object.id)) return t.errFormat;
    if (typeof object.name !== 'string' || object.name.length < 1) return t.errFormat;
    if (typeof object.licence !== 'string' || object.licence.trim().length < 3) return t.errLicence;
    if (typeof object.minGameVersion !== 'string' || object.minGameVersion.indexOf('1.') !== 0) return t.errVersion;
    var maxV = typeof object.maxGameVersion === 'string' ? object.maxGameVersion : '1.x';
    if (maxV.indexOf('1.') !== 0 && maxV !== '1.x') return t.errVersion;
    if ((object.gameApiVersion || 1) !== 1) return t.errVersion;
    if (modHasForbiddenKey(object)) return t.errCode;
    if (modHasUnsafePath(object)) return t.errPath;
    return '';
  }
  function toggleMods(open) {
    modsOpen = open;
    modsPanel.style.display = open ? 'grid' : 'none';
    if (open) renderModsPanel();
    root.setAttribute('data-mods-open', open ? 'true' : 'false');
  }
  function renderModsPanel() {
    var t = MODS_TEXT[lang];
    modsPanel.innerHTML = '';
    modsPanel.setAttribute('dir', lang === 'fa' ? 'rtl' : 'ltr');
    modsPanel.setAttribute('aria-label', t.title);
    var head = el('div', { class: 'a11y-head' });
    head.appendChild(el('strong', null, t.title));
    var closeBtn = el('button', { type: 'button', class: 'a11y-close', 'data-testid': 'mods-close', 'aria-label': t.close }, '×');
    closeBtn.addEventListener('click', function () { toggleMods(false); });
    head.appendChild(closeBtn);
    modsPanel.appendChild(head);
    var mods = cachedMods();
    var list = el('div', { class: 'leaderboard-list', 'data-testid': 'mods-list' });
    if (!mods.length) list.appendChild(el('p', { class: 'a11y-note' }, t.empty));
    mods.forEach(function (mod, index) {
      var row = el('div', { class: 'leaderboard-row', 'data-testid': 'mod-row-' + index });
      row.appendChild(el('span', { class: 'leaderboard-rank' }, 'M' + (index + 1)));
      row.appendChild(el('span', { class: 'leaderboard-name' }, String(mod.name || mod.id || '')));
      row.appendChild(el('span', { class: 'a11y-note' }, String(mod.licence || '')));
      list.appendChild(row);
    });
    modsPanel.appendChild(list);
    var input = el('input', { type: 'file', accept: '.json,application/json', 'data-testid': 'mod-file-input', 'aria-label': t.load });
    input.style.display = 'none';
    input.addEventListener('change', function () {
      var file = input.files && input.files[0];
      if (!file) return;
      if (file.size > 512 * 1024) { setModError(t.errSize); input.value = ''; return; }
      var reader = new FileReader();
      reader.onload = function () {
        var text = String(reader.result || '');
        var parsed = null;
        try { parsed = JSON.parse(text); } catch (e) { setModError(t.errJson); input.value = ''; return; }
        var err = validateMod(parsed);
        if (err) { setModError(err); root.setAttribute('data-mod-status', 'error'); input.value = ''; return; }
        var next = cachedMods().filter(function (item) { return item.id !== parsed.id; });
        next.push(parsed);
        try { window.localStorage.setItem(modsStorageKey(), JSON.stringify(next)); } catch (e) {}
        setModError('');
        root.setAttribute('data-mod-status', 'installed');
        applyInstalledMods();
        renderModsPanel();
        input.value = '';
      };
      reader.readAsText(file);
    });
    modsPanel.appendChild(input);
    var row = el('div', { class: 'leaderboard-save-row' });
    var loadBtn = el('button', { type: 'button', class: 'a11y-reset', 'data-testid': 'mods-load' }, t.load);
    loadBtn.addEventListener('click', function () { input.click(); });
    row.appendChild(loadBtn);
    var clearBtn = el('button', { type: 'button', class: 'a11y-reset', 'data-testid': 'mods-clear' }, t.clear);
    clearBtn.addEventListener('click', function () {
      try { window.localStorage.removeItem(modsStorageKey()); } catch (e) {}
      root.setAttribute('data-mod-count', '0');
      root.setAttribute('data-mod-status', 'cleared');
      setModError('');
      renderModsPanel();
    });
    row.appendChild(clearBtn);
    modsPanel.appendChild(row);
    modsPanel.appendChild(el('p', { class: 'a11y-note', 'data-testid': 'mod-error' }, ''));
  }
  modsBtn.addEventListener('click', function (event) {
    event.stopPropagation();
    toggleMods(!modsOpen);
  });
  function renderA11yPanel() {
    var t = A11Y_TEXT[lang];
    a11yPanel.innerHTML = '';
    a11yPanel.setAttribute('dir', lang === 'fa' ? 'rtl' : 'ltr');
    a11yPanel.setAttribute('aria-label', t.title);
    var head = el('div', { class: 'a11y-head' });
    head.appendChild(el('strong', null, t.title));
    var closeBtn = el('button', { type: 'button', class: 'a11y-close', 'data-testid': 'a11y-close', 'aria-label': t.close }, '×');
    closeBtn.addEventListener('click', function () { toggleA11y(false); });
    head.appendChild(closeBtn);
    a11yPanel.appendChild(head);
    var toggles = [
      ['a11y-reduce-flash', 'reduceFlash', t.reduceFlash],
      ['a11y-reduce-shake', 'reduceShake', t.reduceShake],
      ['a11y-high-contrast', 'highContrast', t.highContrast],
      ['a11y-large-text', 'largeText', t.largeText],
      ['a11y-captions', 'captions', t.captions],
      ['a11y-split-screen', 'splitScreen', t.splitScreen]
    ];
    for (var ti = 0; ti < toggles.length; ti += 1) {
      (function (entry) {
        var row = el('label', { class: 'a11y-row' });
        var input = el('input', { type: 'checkbox', 'data-testid': entry[0] });
        input.checked = !!a11ySettings[entry[1]];
        input.addEventListener('change', function () {
          a11ySettings[entry[1]] = input.checked;
          savePlayerSettings();
          applyA11y();
        });
        row.appendChild(input);
        row.appendChild(el('span', null, entry[2]));
        a11yPanel.appendChild(row);
      })(toggles[ti]);
    }
    var paletteRow = el('label', { class: 'a11y-row a11y-col' });
    paletteRow.appendChild(el('span', null, t.palette));
    var select = el('select', { 'data-testid': 'a11y-palette' });
    ['default', 'protanopia', 'deuteranopia', 'tritanopia'].forEach(function (key) {
      var option = el('option', { value: key }, t.palettes[key]);
      if ((a11ySettings.palette || 'default') === key) option.selected = true;
      select.appendChild(option);
    });
    select.addEventListener('change', function () {
      a11ySettings.palette = select.value;
      savePlayerSettings();
      applyA11y();
    });
    paletteRow.appendChild(select);
    a11yPanel.appendChild(paletteRow);
    a11yPanel.appendChild(el('strong', { class: 'a11y-section' }, t.keys));
    for (var action in DEFAULT_KEYS) {
      if (!Object.prototype.hasOwnProperty.call(DEFAULT_KEYS, action)) continue;
      (function (act) {
        var row = el('div', { class: 'a11y-key-row' });
        row.appendChild(el('span', null, t.actions[act] || act));
        var binding = keyBindings[act] && keyBindings[act][0] ? keyBindings[act][0] : '';
        var btn = el('button', { type: 'button', class: 'a11y-rebind', 'data-testid': 'rebind-' + act, 'data-binding': binding }, rebindAction === act ? t.pressKey : (t.rebind + ': ' + binding));
        btn.addEventListener('click', function (event) {
          event.preventDefault();
          rebindAction = act;
          root.setAttribute('data-rebind-action', act);
          renderA11yPanel();
        });
        row.appendChild(btn);
        a11yPanel.appendChild(row);
      })(action);
    }
    var resetBtn = el('button', { type: 'button', class: 'a11y-reset', 'data-testid': 'a11y-reset' }, t.reset);
    resetBtn.addEventListener('click', function () {
      a11ySettings = JSON.parse(JSON.stringify(DEFAULT_A11Y));
      keyBindings = JSON.parse(JSON.stringify(DEFAULT_KEYS));
      savePlayerSettings();
      applyA11y();
      renderA11yPanel();
    });
    a11yPanel.appendChild(resetBtn);
  }
  window.addEventListener('keydown', function (event) {
    if (!rebindAction) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    var action = rebindAction;
    if (event.code === 'Escape') {
      rebindAction = null;
      root.removeAttribute('data-rebind-action');
      renderA11yPanel();
      return;
    }
    keyBindings[action] = [event.code];
    rebindAction = null;
    root.removeAttribute('data-rebind-action');
    root.setAttribute('data-rebound', action + ':' + event.code);
    keys = {};
    savePlayerSettings();
    renderA11yPanel();
  }, true);
  a11yBtn.addEventListener('click', function (event) {
    event.stopPropagation();
    toggleA11y(!a11yOpen);
  });
  function applyLangDom() {
    touchRelabel();
    updatePwaLabel();
    document.documentElement.lang = lang;
    document.documentElement.dir = lang === 'fa' ? 'rtl' : 'ltr';
    root.setAttribute('data-language', lang);
    langBtn.textContent = tr().lang;
    updateQualityBtn();
    var a11yLabel = A11Y_TEXT[lang].button;
    var a11ySpan = a11yBtn.querySelector('span');
    if (a11ySpan) a11ySpan.textContent = a11yLabel;
    a11yBtn.setAttribute('aria-label', a11yLabel);
    a11yBtn.setAttribute('title', a11yLabel);
    var lbLabel = LEADERBOARD_TEXT[lang].button;
    var lbSpan = leaderboardBtn.querySelector('span');
    if (lbSpan) lbSpan.textContent = lbLabel;
    leaderboardBtn.setAttribute('aria-label', lbLabel);
    leaderboardBtn.setAttribute('title', lbLabel);
    if (leaderboardOpen) renderLeaderboardPanel();
    var modsLabel = MODS_TEXT[lang].button;
    var modsSpan = modsBtn.querySelector('span');
    if (modsSpan) modsSpan.textContent = modsLabel;
    modsBtn.setAttribute('aria-label', modsLabel);
    modsBtn.setAttribute('title', modsLabel);
    if (modsOpen) renderModsPanel();
    if (a11yOpen) renderA11yPanel();
    hint.textContent = tr().hint;
    hud.setAttribute('dir', lang === 'fa' ? 'rtl' : 'ltr');
    var loadingText = document.querySelector('.loading-text');
    if (loadingText) loadingText.textContent = tr().loading;
    if (typeof renderScriptError === 'function') renderScriptError();
    if (typeof renderScriptConsole === 'function') renderScriptConsole();
    if (typeof syncSaveTools === 'function') syncSaveTools();
    if (typeof renderSavePanel === 'function' && savePanelOpen) renderSavePanel();
    if (typeof renderMapPanel === 'function' && mapPanelOpen) renderMapPanel();
  }
  langBtn.addEventListener('click', function () {
    lang = lang === 'fa' ? 'en' : 'fa';
    applyLangDom();
    if (typeof uiResetKey === 'function') { uiResetKey(); uiSync(); }
  });
  applyLangDom();

  function b64ToBytes(text) {
    var bin = atob(text);
    var out = new Uint8Array(bin.length);
    for (var i = 0; i < bin.length; i += 1) out[i] = bin.charCodeAt(i);
    return out;
  }
  function hexRgb(value) {
    if (typeof value === 'string' && value.length === 7 && value[0] === '#') {
      var r = parseInt(value.slice(1, 3), 16);
      var g = parseInt(value.slice(3, 5), 16);
      var b = parseInt(value.slice(5, 7), 16);
      if (!isNaN(r) && !isNaN(g) && !isNaN(b)) return [r / 255, g / 255, b / 255];
    }
    return [1, 1, 1];
  }

  /* ---------------- Renderer (WebGL2 batch + Canvas2D fallback) ---------------- */
  function GameRenderer(canvasEl, atlasCanvas) {
    this.canvas = canvasEl;
    this.atlas = atlasCanvas;
    this.gl = null;
    this.ctx2d = null;
    this.kind = 'canvas2d';
    this.cssWidth = 1;
    this.cssHeight = 1;
    this.deviceWidth = 1;
    this.deviceHeight = 1;
    this.sceneWidth = 960;
    this.sceneHeight = 540;
    this.sceneBackground = [12 / 255, 14 / 255, 20 / 255];
    this.tiles = [];
    this.entities = [];
    this.animationFrames = {};
    this.tileMap = {};
    this.backgroundRect = null;
    this.playerStateIndex = null;
    this.sceneIndex = -1;
    this.cameraX = 0;
    this.cameraY = 0;
    this.cameraZoom = 1;
    this.externalCamera = null;
    this.lastPlayerVy = 0;
    this.drawCalls = 0;
    this.vertexData = new Float32Array(MAX_VERTICES * VERTEX_FLOATS);
    this.engineParticles = new Float32Array(0);
    this.engineParticleCount = 0;
    this.engineFx = new Float32Array(0);
    var gl = null;
    try {
      gl = canvasEl.getContext('webgl2', { antialias: false, alpha: false, depth: false, stencil: false, powerPreference: 'low-power' });
    } catch (e) { gl = null; }
    if (gl && this.initWebGL(gl)) {
      this.gl = gl;
      this.kind = 'webgl2';
    } else {
      this.ctx2d = canvasEl.getContext('2d');
      if (!this.ctx2d) throw new Error('No renderer context');
      this.kind = 'canvas2d';
    }
  }
  GameRenderer.prototype.initWebGL = function (gl) {
    var vs = '#version 300 es\nin vec2 a_position; in vec2 a_uv; in vec4 a_color; out vec2 v_uv; out vec4 v_color;\nvoid main(){ gl_Position = vec4(a_position, 0.0, 1.0); v_uv = a_uv; v_color = a_color; }';
    var fs = '#version 300 es\nprecision mediump float; uniform sampler2D u_texture; in vec2 v_uv; in vec4 v_color; out vec4 o;\nvoid main(){ o = v_color.a < 0.0 ? vec4(v_color.rgb, -v_color.a) : texture(u_texture, v_uv) * v_color; }';
    function compile(type, src) {
      var sh = gl.createShader(type);
      if (!sh) return null;
      gl.shaderSource(sh, src);
      gl.compileShader(sh);
      if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) return null;
      return sh;
    }
    var vsh = compile(gl.VERTEX_SHADER, vs);
    var fsh = compile(gl.FRAGMENT_SHADER, fs);
    if (!vsh || !fsh) return false;
    var prog = gl.createProgram();
    gl.attachShader(prog, vsh);
    gl.attachShader(prog, fsh);
    gl.linkProgram(prog);
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) return false;
    this.program = prog;
    this.vao = gl.createVertexArray();
    this.vbo = gl.createBuffer();
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.vbo);
    gl.bufferData(gl.ARRAY_BUFFER, this.vertexData.byteLength, gl.DYNAMIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, VERTEX_FLOATS * 4, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 2, gl.FLOAT, false, VERTEX_FLOATS * 4, 8);
    gl.enableVertexAttribArray(2);
    gl.vertexAttribPointer(2, 4, gl.FLOAT, false, VERTEX_FLOATS * 4, 16);
    gl.bindVertexArray(null);
    this.texture = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, this.texture);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, this.atlas);
    gl.useProgram(prog);
    gl.uniform1i(gl.getUniformLocation(prog, 'u_texture'), 0);
    return true;
  };
  GameRenderer.prototype.resize = function (w, h, dpr) {
    var d = Math.min(2, dpr || 1);
    var width = Math.max(1, Math.round(w * d));
    var height = Math.max(1, Math.round(h * d));
    if (this.canvas.width !== width || this.canvas.height !== height) {
      this.canvas.width = width;
      this.canvas.height = height;
    }
    this.cssWidth = Math.max(1, w);
    this.cssHeight = Math.max(1, h);
    this.deviceWidth = width;
    this.deviceHeight = height;
    if (this.gl) this.gl.viewport(0, 0, width, height);
  };
  GameRenderer.prototype.setScene = function (index) {
    var scene = data.scenes[index] || data.scenes[0];
    this.sceneIndex = index;
    this.sceneWidth = Math.max(1, (scene && scene.width) || 960);
    this.sceneHeight = Math.max(1, (scene && scene.height) || 540);
    this.sceneBackground = scene && scene.background ? hexRgb(scene.background) : [12 / 255, 14 / 255, 20 / 255];
    this.ySort = !!(scene && scene.ySort);
    this.runnerMode = !!(scene && scene.runner);
    this.lastPlayerVx = 0;
    this.rooms = (scene && scene.rooms) || [];
    this.showMinimap = !!(scene && scene.showMinimap && this.rooms.length > 0);
    this.tiles = [];
    this.entities = [];
    this.tileMap = {};
    this.backgroundRect = null;
    this.playerStateIndex = null;
    this.cameraX = 0;
    this.lastPlayerVy = 0;
    var rectByAsset = {};
    var framesByAsset = {};
    for (var i = 0; i < data.assets.length; i += 1) {
      var asset = data.assets[i];
      if (asset.atlas) rectByAsset[asset.id] = asset.atlas;
      framesByAsset[asset.id] = asset.frames || 1;
      if (asset.path && /background\.png$/.test(asset.path) && asset.atlas) this.backgroundRect = asset.atlas;
    }
    for (var t = 0; t < data.tileAssets.length; t += 1) {
      var ta = data.tileAssets[t];
      var tr = rectByAsset[ta.assetId];
      if (tr) this.tileMap[ta.tile] = tr;
    }
    if (!scene) return;
    for (var l = 0; l < scene.layers.length; l += 1) {
      var layer = scene.layers[l];
      if (!layer.visible || layer.kind === 'collision') continue;
      for (var c = 0; c < layer.cells.length; c += 1) {
        var cell = layer.cells[c];
        if (cell.tile === 0) continue;
        var rect = this.tileMap[cell.tile];
        if (!rect) continue;
        this.tiles.push({ x: cell.x * layer.tileSize, y: cell.y * layer.tileSize, size: layer.tileSize, rect: rect, opacity: layer.opacity === undefined ? 1 : layer.opacity, parallaxX: layer.parallaxX === undefined ? 1 : layer.parallaxX, foreground: layer.kind === 'foreground' });
      }
    }
    var stateIndex = 0;
    var visuals = [];
    for (var e = 0; e < scene.entities.length; e += 1) {
      var entity = scene.entities[e];
      var transform = null;
      var sprite = null;
      var tags = [];
      for (var k = 0; k < entity.components.length; k += 1) {
        var comp = entity.components[k];
        if (comp.type === 'transform') transform = comp;
        else if (comp.type === 'sprite') sprite = comp;
        else if (comp.type === 'tag') tags = comp.tags || [];
      }
      if (!transform) continue;
      var er = sprite && sprite.asset !== null && sprite.asset !== undefined ? rectByAsset[sprite.asset] : null;
      if (sprite && er) {
        var isPlayer = tags.indexOf('player') >= 0;
        var isEnemy = tags.indexOf('enemy') >= 0;
        if (isPlayer && this.playerStateIndex === null) this.playerStateIndex = stateIndex;
        visuals.push({
          stateIndex: stateIndex,
          entityId: entity.id,
          rect: er,
          x: transform.x,
          y: transform.y,
          opacity: Math.min(1, Math.max(0, sprite.opacity)),
          rotation: transform.rotation,
          scaleX: transform.scaleX,
          scaleY: transform.scaleY,
          tint: hexRgb(sprite.tint),
          order: sprite.sortingLayer * 1000 + sprite.orderInLayer,
          layer: sprite.sortingLayer,
          frames: (sprite.asset !== null ? framesByAsset[sprite.asset] : 1) || 1,
          isPlayer: isPlayer,
          isEnemy: isEnemy,
        });
      }
      stateIndex += 1;
    }
    visuals.sort(function (a, b) { return a.order - b.order || a.stateIndex - b.stateIndex; });
    this.entities = visuals;
  };
  GameRenderer.prototype.toClipX = function (x, scale, offsetX) {
    return ((x * scale + offsetX) / this.cssWidth) * 2 - 1;
  };
  GameRenderer.prototype.toClipY = function (y, scale, offsetY) {
    return 1 - ((y * scale + offsetY) / this.cssHeight) * 2;
  };
  GameRenderer.prototype.frameFor = function (visual, prev, cur, alpha, tick) {
    if (visual.frames <= 1) return 0;
    var engineFrame = this.animationFrames ? this.animationFrames[visual.entityId] : undefined;
    if (typeof engineFrame === 'number' && engineFrame < visual.frames) return engineFrame;
    var o = visual.stateIndex * 8;
    var vx = (prev[o + 3] || 0) + ((cur[o + 3] || 0) - (prev[o + 3] || 0)) * alpha;
    var vy = (prev[o + 4] || 0) + ((cur[o + 4] || 0) - (prev[o + 4] || 0)) * alpha;
    if (visual.isPlayer && visual.frames >= 5) {
      if (vy < -30) return 3;
      if (vy > 40) return 4;
      if (Math.abs(vx) > 15) return 1 + (Math.floor(tick / 6) % 2);
      return 0;
    }
    if (visual.isEnemy && visual.frames >= 2) return Math.floor(tick / 10) % 2;
    return 0;
  };
  GameRenderer.prototype.burst = function () {};
  GameRenderer.prototype.spawnCollectBurst = function () {};
  GameRenderer.prototype.render = function (prev, cur, alpha, tick) {
    if (typeof syncFrameEffects === 'function') syncFrameEffects();
    var scale, offsetX, offsetY;
    var cam = this.externalCamera;
    var camActive = !!cam && (this.sceneWidth > 960 || cam.x !== 0 || cam.y !== 0 || Math.abs(cam.zoom - 1) > 0.001 || cam.shakeX !== 0 || cam.shakeY !== 0);
    if (camActive) {
      this.cameraX = cam.x;
      this.cameraY = cam.y;
      this.cameraZoom = cam.zoom;
      scale = (this.cssHeight / this.sceneHeight) * cam.zoom;
      offsetX = -(cam.x + cam.shakeX) * scale;
      offsetY = -(cam.y + cam.shakeY) * scale;
    } else {
      scale = Math.min(this.cssWidth / this.sceneWidth, this.cssHeight / this.sceneHeight);
      offsetX = (this.cssWidth - this.sceneWidth * scale) / 2;
      offsetY = (this.cssHeight - this.sceneHeight * scale) / 2;
      this.cameraX = 0;
      this.cameraY = 0;
    }
    var bgOffset = this.backgroundRect ? -this.cameraX * 0.35 : 0;
    if (this.playerStateIndex !== null) {
      var po = this.playerStateIndex * 8;
      var pvy = (prev[po + 4] || 0) + ((cur[po + 4] || 0) - (prev[po + 4] || 0)) * alpha;
      this.lastPlayerVy = pvy;
      var pvxEx = (prev[po + 3] || 0) + ((cur[po + 3] || 0) - (prev[po + 3] || 0)) * alpha;
      this.lastPlayerVx = pvxEx;
    }
    if (this.ySort && this.entities.length > 1) {
      var feetFor = function (visual) {
        var o = visual.stateIndex * 8;
        var py = prev[o + 2] !== undefined ? prev[o + 2] : visual.y;
        var cy = cur[o + 2] !== undefined ? cur[o + 2] : py;
        var y = py + (cy - py) * alpha;
        var psy = prev[o + 7] !== undefined ? prev[o + 7] : visual.scaleY;
        var csy = cur[o + 7] !== undefined ? cur[o + 7] : psy;
        return y + visual.rect.height * (psy + (csy - psy) * alpha);
      };
      var decorated = this.entities.map(function (visual, index) {
        return { visual: visual, index: index, foot: feetFor(visual) };
      });
      decorated.sort(function (a, b) {
        return a.visual.layer - b.visual.layer ||
          a.foot - b.foot ||
          a.visual.entityId - b.visual.entityId ||
          a.index - b.index;
      });
      this.entities = decorated.map(function (entry) { return entry.visual; });
    }
    if (this.gl) this.renderWebGL(prev, cur, alpha, tick, scale, offsetX, offsetY, bgOffset);
    else this.renderCanvas2D(prev, cur, alpha, tick, scale, offsetX, offsetY, bgOffset);
  };
  GameRenderer.prototype.renderWebGL = function (prev, cur, alpha, tick, scale, offsetX, offsetY, bgOffset) {
    var gl = this.gl;
    if (!gl) return;
    gl.viewport(0, 0, this.deviceWidth, this.deviceHeight);
    gl.clearColor(this.sceneBackground[0], this.sceneBackground[1], this.sceneBackground[2], 1);
    gl.clear(gl.COLOR_BUFFER_BIT);
    var arr = this.vertexData;
    var vc = 0;
    var aw = this.atlas.width, ah = this.atlas.height;
    if (this.backgroundRect) {
      var bg = this.backgroundRect;
      var viewW = this.cssWidth / scale;
      var startK = Math.floor((this.cameraX - bgOffset) / this.sceneWidth) - 1;
      var endK = Math.ceil((this.cameraX + viewW - bgOffset) / this.sceneWidth) + 1;
      var u1 = bg.x / aw, v1 = bg.y / ah, u2 = (bg.x + bg.width) / aw, v2 = (bg.y + bg.height) / ah;
      for (var k = startK; k <= endK && vc + 6 <= MAX_VERTICES; k += 1) {
        var bx = bgOffset + k * this.sceneWidth;
        var bx1 = this.toClipX(bx, scale, offsetX), bx2 = this.toClipX(bx + this.sceneWidth, scale, offsetX);
        var by1 = this.toClipY(0, scale, offsetY), by2 = this.toClipY(this.sceneHeight, scale, offsetY);
        for (var q = 0; q < 6; q += 1) {
          var ux = QUAD[q][0], uy = QUAD[q][1];
          var oo = vc * VERTEX_FLOATS;
          arr[oo] = ux === 0 ? bx1 : bx2; arr[oo + 1] = uy === 0 ? by1 : by2;
          arr[oo + 2] = ux === 0 ? u1 : u2; arr[oo + 3] = uy === 0 ? v1 : v2;
          arr[oo + 4] = 0.55; arr[oo + 5] = 0.55; arr[oo + 6] = 0.62; arr[oo + 7] = 1;
          vc += 1;
        }
      }
    }
    var self = this;
    var emitTiles = function (foreground) {
      for (var t = 0; t < self.tiles.length && vc + 6 <= MAX_VERTICES; t += 1) {
        var tile = self.tiles[t];
        if (tile.foreground !== foreground) continue;
        var tileX = tile.x + self.cameraX * (1 - tile.parallaxX);
        var tx1 = self.toClipX(tileX, scale, offsetX), tx2 = self.toClipX(tileX + tile.size, scale, offsetX);
        var ty1 = self.toClipY(tile.y, scale, offsetY), ty2 = self.toClipY(tile.y + tile.size, scale, offsetY);
        var tu1 = tile.rect.x / aw, tv1 = tile.rect.y / ah, tu2 = (tile.rect.x + tile.rect.width) / aw, tv2 = (tile.rect.y + tile.rect.height) / ah;
        for (var q2 = 0; q2 < 6; q2 += 1) {
          var ux2 = QUAD[q2][0], uy2 = QUAD[q2][1], o2 = vc * VERTEX_FLOATS;
          arr[o2] = ux2 === 0 ? tx1 : tx2; arr[o2 + 1] = uy2 === 0 ? ty1 : ty2;
          arr[o2 + 2] = ux2 === 0 ? tu1 : tu2; arr[o2 + 3] = uy2 === 0 ? tv1 : tv2;
          arr[o2 + 4] = 1; arr[o2 + 5] = 1; arr[o2 + 6] = 1; arr[o2 + 7] = tile.opacity;
          vc += 1;
        }
      }
    };
    emitTiles(false);
    for (var i = 0; i < this.entities.length && vc + 6 <= MAX_VERTICES; i += 1) {
      var visual = this.entities[i];
      var eo = visual.stateIndex * 8;
      var px = prev[eo + 1] !== undefined ? prev[eo + 1] : visual.x;
      var py = prev[eo + 2] !== undefined ? prev[eo + 2] : visual.y;
      var cx = cur[eo + 1] !== undefined ? cur[eo + 1] : px;
      var cy = cur[eo + 2] !== undefined ? cur[eo + 2] : py;
      var x = px + (cx - px) * alpha, y = py + (cy - py) * alpha;
      var pr = prev[eo + 5] !== undefined ? prev[eo + 5] : visual.rotation;
      var cr = cur[eo + 5] !== undefined ? cur[eo + 5] : pr;
      var rot = pr + (cr - pr) * alpha;
      var sx = (prev[eo + 6] !== undefined ? prev[eo + 6] : visual.scaleX) + ((cur[eo + 6] !== undefined ? cur[eo + 6] : visual.scaleX) - (prev[eo + 6] !== undefined ? prev[eo + 6] : visual.scaleX)) * alpha;
      var sy = (prev[eo + 7] !== undefined ? prev[eo + 7] : visual.scaleY) + ((cur[eo + 7] !== undefined ? cur[eo + 7] : visual.scaleY) - (prev[eo + 7] !== undefined ? prev[eo + 7] : visual.scaleY)) * alpha;
      var w = (visual.rect.width / visual.frames) * sx, h = visual.rect.height * sy;
      var frame = this.frameFor(visual, prev, cur, alpha, tick);
      var fw = visual.rect.width / visual.frames;
      var rx = visual.rect.x + frame * fw;
      var su1 = rx / aw, sv1 = visual.rect.y / ah, su2 = (rx + fw) / aw, sv2 = (visual.rect.y + visual.rect.height) / ah;
      var cenX = x + w / 2, cenY = y + h / 2;
      var cos = Math.cos((rot * Math.PI) / 180), sin = Math.sin((rot * Math.PI) / 180);
      var fxOff = visual.stateIndex * 5;
      var fxOpacity = this.engineFx[fxOff] !== undefined ? this.engineFx[fxOff] : 1;
      var fxAlpha = this.engineFx[fxOff + 4] || 0;
      for (var q3 = 0; q3 < 6; q3 += 1) {
        var ux3 = QUAD[q3][0], uy3 = QUAD[q3][1];
        var wx = ux3 === 0 ? x : x + w, wy = uy3 === 0 ? y : y + h;
        var dx = wx - cenX, dy = wy - cenY;
        var rpx = rot === 0 ? wx : cenX + dx * cos - dy * sin;
        var rpy = rot === 0 ? wy : cenY + dx * sin + dy * cos;
        var o3 = vc * VERTEX_FLOATS;
        arr[o3] = this.toClipX(rpx, scale, offsetX); arr[o3 + 1] = this.toClipY(rpy, scale, offsetY);
        arr[o3 + 2] = ux3 === 0 ? su1 : su2; arr[o3 + 3] = uy3 === 0 ? sv1 : sv2;
        arr[o3 + 4] = visual.tint[0]; arr[o3 + 5] = visual.tint[1]; arr[o3 + 6] = visual.tint[2]; arr[o3 + 7] = visual.opacity * fxOpacity;
        vc += 1;
      }
      if (fxAlpha > 0.001 && vc + 6 <= MAX_VERTICES) {
        for (var q3b = 0; q3b < 6; q3b += 1) {
          var uxb = QUAD[q3b][0], uyb = QUAD[q3b][1];
          var wxb = uxb === 0 ? x : x + w, wyb = uyb === 0 ? y : y + h;
          var dxb = wxb - cenX, dyb = wyb - cenY;
          var rxpb = rot === 0 ? wxb : cenX + dxb * cos - dyb * sin;
          var rypb = rot === 0 ? wyb : cenY + dxb * sin + dyb * cos;
          var ob = vc * VERTEX_FLOATS;
          arr[ob] = this.toClipX(rxpb, scale, offsetX); arr[ob + 1] = this.toClipY(rypb, scale, offsetY);
          arr[ob + 2] = 0; arr[ob + 3] = 0;
          arr[ob + 4] = this.engineFx[fxOff + 1] || 1; arr[ob + 5] = this.engineFx[fxOff + 2] || 1; arr[ob + 6] = this.engineFx[fxOff + 3] || 1;
          arr[ob + 7] = -effectiveFxAlpha(fxAlpha);
          vc += 1;
        }
      }
    }
    emitTiles(true);
    var pdata = this.engineParticles;
    for (var pi = 0; pi < this.engineParticleCount && vc + 6 <= MAX_VERTICES; pi += 1) {
      var po = pi * 7;
      var ppx = pdata[po] || 0, ppy = pdata[po + 1] || 0;
      var size = Math.max(0.5, pdata[po + 2] || 2);
      var x1 = this.toClipX(ppx - size / 2, scale, offsetX), x2 = this.toClipX(ppx + size / 2, scale, offsetX);
      var y1 = this.toClipY(ppy - size / 2, scale, offsetY), y2 = this.toClipY(ppy + size / 2, scale, offsetY);
      for (var q4 = 0; q4 < 6; q4 += 1) {
        var ux4 = QUAD[q4][0], uy4 = QUAD[q4][1], o4 = vc * VERTEX_FLOATS;
        arr[o4] = ux4 === 0 ? x1 : x2; arr[o4 + 1] = uy4 === 0 ? y1 : y2;
        arr[o4 + 2] = 0; arr[o4 + 3] = 0;
        arr[o4 + 4] = pdata[po + 3] !== undefined ? pdata[po + 3] : 1;
        arr[o4 + 5] = pdata[po + 4] !== undefined ? pdata[po + 4] : 1;
        arr[o4 + 6] = pdata[po + 5] !== undefined ? pdata[po + 5] : 1;
        arr[o4 + 7] = -(pdata[po + 6] !== undefined ? pdata[po + 6] : 1);
        vc += 1;
      }
    }
    if (this.runnerMode && Math.abs(this.lastPlayerVx) > 180 && vc + 12 * 6 <= MAX_VERTICES) {
      var speedRatio = Math.min(1, (Math.abs(this.lastPlayerVx) - 180) / 160);
      var lineAlpha = -(0.1 + 0.16 * speedRatio);
      for (var sl = 0; sl < 12 && vc + 6 <= MAX_VERTICES; sl += 1) {
        var ly = (((sl * 37) % 100) / 100) * 2 - 1;
        var lphase = ((tick * 0.055 * (0.6 + speedRatio) + sl * 0.173) % 1.3) - 1.25;
        var llen = 0.1 + 0.18 * speedRatio + (sl % 3) * 0.03;
        var lx1 = lphase, lx2 = lphase + llen, ly1 = ly, ly2 = ly + 0.006;
        for (var q5 = 0; q5 < 6; q5 += 1) {
          var ux5 = QUAD[q5][0], uy5 = QUAD[q5][1], o5 = vc * VERTEX_FLOATS;
          arr[o5] = ux5 === 0 ? lx1 : lx2; arr[o5 + 1] = uy5 === 0 ? ly1 : ly2;
          arr[o5 + 2] = 0; arr[o5 + 3] = 0;
          arr[o5 + 4] = 0.86; arr[o5 + 5] = 0.94; arr[o5 + 6] = 1; arr[o5 + 7] = lineAlpha;
          vc += 1;
        }
      }
    }
    if (vc === 0) { this.drawCalls = 0; return; }
    gl.useProgram(this.program);
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.vbo);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, arr.subarray(0, vc * VERTEX_FLOATS));
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.texture);
    gl.drawArrays(gl.TRIANGLES, 0, vc);
    gl.bindVertexArray(null);
    this.drawCalls = 1;
  };
  GameRenderer.prototype.renderCanvas2D = function (prev, cur, alpha, tick, scale, offsetX, offsetY, bgOffset) {
    var ctx = this.ctx2d;
    if (!ctx) return;
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.clearRect(0, 0, this.deviceWidth, this.deviceHeight);
    ctx.fillStyle = 'rgb(' + Math.round(this.sceneBackground[0] * 255) + ',' + Math.round(this.sceneBackground[1] * 255) + ',' + Math.round(this.sceneBackground[2] * 255) + ')';
    ctx.fillRect(0, 0, this.deviceWidth, this.deviceHeight);
    var ratio = this.deviceWidth / this.cssWidth;
    ctx.setTransform(ratio, 0, 0, ratio, offsetX * ratio, offsetY * ratio);
    ctx.imageSmoothingEnabled = false;
    var calls = 0;
    if (this.backgroundRect) {
      var bg = this.backgroundRect;
      var viewW = this.cssWidth / scale;
      var startK = Math.floor((this.cameraX - bgOffset) / this.sceneWidth) - 1;
      var endK = Math.ceil((this.cameraX + viewW - bgOffset) / this.sceneWidth) + 1;
      ctx.globalAlpha = 0.55;
      for (var k = startK; k <= endK; k += 1) {
        var bx = bgOffset + k * this.sceneWidth;
        ctx.drawImage(this.atlas, bg.x, bg.y, bg.width, bg.height, bx * scale, 0, this.sceneWidth * scale, this.sceneHeight * scale);
        calls += 1;
      }
      ctx.globalAlpha = 1;
    }
    var self2 = this;
    var drawTiles = function (foreground) {
      for (var t = 0; t < self2.tiles.length; t += 1) {
        var tile = self2.tiles[t];
        if (tile.foreground !== foreground) continue;
        var r = tile.rect;
        var tileX = tile.x + self2.cameraX * (1 - tile.parallaxX);
        ctx.globalAlpha = tile.opacity;
        ctx.drawImage(self2.atlas, r.x, r.y, r.width, r.height, tileX * scale, tile.y * scale, tile.size * scale, tile.size * scale);
        calls += 1;
      }
      ctx.globalAlpha = 1;
    };
    drawTiles(false);
    for (var i = 0; i < this.entities.length; i += 1) {
      var v = this.entities[i], eo = v.stateIndex * 8;
      var px = prev[eo + 1] !== undefined ? prev[eo + 1] : v.x;
      var py = prev[eo + 2] !== undefined ? prev[eo + 2] : v.y;
      var cx = cur[eo + 1] !== undefined ? cur[eo + 1] : px;
      var cy = cur[eo + 2] !== undefined ? cur[eo + 2] : py;
      var x = px + (cx - px) * alpha, y = py + (cy - py) * alpha;
      var pr = prev[eo + 5] !== undefined ? prev[eo + 5] : v.rotation;
      var cr = cur[eo + 5] !== undefined ? cur[eo + 5] : pr;
      var rot = pr + (cr - pr) * alpha;
      var sx = (prev[eo + 6] !== undefined ? prev[eo + 6] : v.scaleX) + ((cur[eo + 6] !== undefined ? cur[eo + 6] : v.scaleX) - (prev[eo + 6] !== undefined ? prev[eo + 6] : v.scaleX)) * alpha;
      var sy = (prev[eo + 7] !== undefined ? prev[eo + 7] : v.scaleY) + ((cur[eo + 7] !== undefined ? cur[eo + 7] : v.scaleY) - (prev[eo + 7] !== undefined ? prev[eo + 7] : v.scaleY)) * alpha;
      var w = (v.rect.width / v.frames) * sx, h = v.rect.height * sy;
      var frame = this.frameFor(v, prev, cur, alpha, tick);
      var fw = v.rect.width / v.frames, rx = v.rect.x + frame * fw;
      var fxOff2 = v.stateIndex * 5;
      var fxOpacity2 = this.engineFx[fxOff2] !== undefined ? this.engineFx[fxOff2] : 1;
      var fxAlpha2 = this.engineFx[fxOff2 + 4] || 0;
      ctx.save();
      ctx.globalAlpha = v.opacity * fxOpacity2;
      ctx.translate((x + w / 2) * scale, (y + h / 2) * scale);
      if (rot !== 0) ctx.rotate((rot * Math.PI) / 180);
      ctx.drawImage(this.atlas, rx, v.rect.y, fw, v.rect.height, (-w * scale) / 2, (-h * scale) / 2, w * scale, h * scale);
      if (fxAlpha2 > 0.001) {
        ctx.globalAlpha = effectiveFxAlpha(fxAlpha2);
        ctx.fillStyle = 'rgb(' + Math.round((this.engineFx[fxOff2 + 1] || 1) * 255) + ',' + Math.round((this.engineFx[fxOff2 + 2] || 1) * 255) + ',' + Math.round((this.engineFx[fxOff2 + 3] || 1) * 255) + ')';
        ctx.fillRect((-w * scale) / 2, (-h * scale) / 2, w * scale, h * scale);
      }
      ctx.restore();
      calls += 1;
    }
    drawTiles(true);
    var pdata2 = this.engineParticles;
    for (var pi2 = 0; pi2 < this.engineParticleCount; pi2 += 1) {
      var po2 = pi2 * 7;
      var ppx2 = pdata2[po2] || 0, ppy2 = pdata2[po2 + 1] || 0;
      var size2 = Math.max(0.5, pdata2[po2 + 2] || 2);
      ctx.globalAlpha = Math.max(0, Math.min(1, pdata2[po2 + 6] !== undefined ? pdata2[po2 + 6] : 1));
      ctx.fillStyle = 'rgb(' + Math.round((pdata2[po2 + 3] !== undefined ? pdata2[po2 + 3] : 1) * 255) + ',' + Math.round((pdata2[po2 + 4] !== undefined ? pdata2[po2 + 4] : 1) * 255) + ',' + Math.round((pdata2[po2 + 5] !== undefined ? pdata2[po2 + 5] : 1) * 255) + ')';
      ctx.fillRect((ppx2 - size2 / 2) * scale, (ppy2 - size2 / 2) * scale, size2 * scale, size2 * scale);
    }
    ctx.globalAlpha = 1;
    if (this.runnerMode && Math.abs(this.lastPlayerVx) > 180) {
      var sRatio = Math.min(1, (Math.abs(this.lastPlayerVx) - 180) / 160);
      ctx.save();
      ctx.strokeStyle = 'rgba(220,238,255,' + (0.14 + 0.22 * sRatio).toFixed(3) + ')';
      ctx.lineWidth = 1.5;
      for (var s2 = 0; s2 < 12; s2 += 1) {
        var sy = (((s2 * 41) % 100) / 100) * this.cssHeight;
        var sPhase = ((tick * 0.055 * (0.6 + sRatio) + s2 * 0.193) % 1.3) - 1.25;
        var sx = sPhase * this.cssWidth;
        var sLen = (0.08 + 0.14 * sRatio) * this.cssWidth;
        ctx.beginPath();
        ctx.moveTo(sx, sy);
        ctx.lineTo(sx + sLen, sy);
        ctx.stroke();
      }
      ctx.restore();
    }
    this.drawCalls = calls;
  };

  /* ---------------- Runtime bridge ---------------- */
  var wasm = null;
  var statePtr = 0, stateLen = 0, stateView = null;
  var particleView = null, fxView = null;
  function syncFrameEffects() {
    if (!renderer || !wasm) return;
    var pPtr = wasm.pixia_runtime_particle_ptr ? wasm.pixia_runtime_particle_ptr() : 0;
    var pCount = wasm.pixia_runtime_particle_count ? wasm.pixia_runtime_particle_count() : 0;
    if (pPtr && (!particleView || particleView.buffer !== wasm.memory.buffer || particleView.byteOffset !== pPtr)) {
      particleView = new Float32Array(wasm.memory.buffer, pPtr, 2048 * 7);
    }
    var fPtr = wasm.pixia_runtime_fx_ptr ? wasm.pixia_runtime_fx_ptr() : 0;
    var fCount = wasm.pixia_runtime_fx_count ? wasm.pixia_runtime_fx_count() : 0;
    if (fPtr && fCount && (!fxView || fxView.buffer !== wasm.memory.buffer || fxView.byteOffset !== fPtr || fxView.length !== fCount * 5)) {
      fxView = new Float32Array(wasm.memory.buffer, fPtr, fCount * 5);
    }
    renderer.engineParticles = particleView || new Float32Array(0);
    renderer.engineParticleCount = pCount;
    renderer.engineFx = fxView || new Float32Array(0);
  }
  var prev = null, current = null;
  var renderer = null;
  var state = 'loading';
  var keys = {};
  var lastCoin = 0;
  var lastSoundSerial = 0;
  var raf = 0, lastTime = 0, accumulator = 0;
  var fpsFrames = 0, fpsElapsed = 0, frameWorkTotal = 0, fps = 0, frameMs = 0, statsLast = 0;
  var lastScene = -1;
  var bestVarIndex = -1, bestKey = '', lastBest = 0;

  function readState() {
    if (wasm && wasm.pixia_runtime_state_ptr && wasm.pixia_runtime_state_len) {
      statePtr = wasm.pixia_runtime_state_ptr();
      stateLen = wasm.pixia_runtime_state_len();
    }
    if (
      !stateView ||
      stateView.buffer !== wasm.memory.buffer ||
      stateView.byteOffset !== statePtr ||
      stateView.length !== stateLen
    ) {
      stateView = new Float32Array(wasm.memory.buffer, statePtr, stateLen);
    }
    current.set(stateView);
  }
  function loadEngine() {
    var bytes = new TextEncoder().encode(JSON.stringify(data));
    var ptr = wasm.pixia_alloc(bytes.length);
    new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);
    var vars = data.variables || [];
    var templateSeed = 0;
    bestVarIndex = -1;
    for (var vi = 0; vi < vars.length; vi += 1) {
      if (vars[vi].name === 'seed' && vars[vi].value && vars[vi].value.type === 'number') templateSeed = vars[vi].value.value;
      if (vars[vi].name === 'best') bestVarIndex = vi;
    }
    var querySeed = Number(new URLSearchParams(window.location.search).get('seed') || '');
    var runSeed = Number.isFinite(querySeed) && querySeed > 0 ? Math.floor(querySeed) % 16777216 : (templateSeed > 0 ? Math.floor(templateSeed) % 16777216 : 0x50495849);
    var out = wasm.pixia_runtime_load_baked_seed
      ? wasm.pixia_runtime_load_baked_seed(ptr, bytes.length, runSeed)
      : wasm.pixia_runtime_load_baked(ptr, bytes.length);
    var view = new DataView(wasm.memory.buffer);
    var len = view.getUint32(out, true);
    var text = new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, out + 4, len));
    wasm.pixia_free(out, 4 + len);
    var res = JSON.parse(text);
    if (!res.ok) throw new Error((res.error && res.error.message) || 'load failed');
    bestKey = 'pixia.runner.best.' + (data.projectName || 'Pixia Game');
    lastBest = 0;
    if (bestVarIndex >= 0 && wasm.pixia_runtime_set_variable) {
      try {
        var storedBest = Number(window.localStorage.getItem(bestKey) || '0');
        if (Number.isFinite(storedBest) && storedBest > 0) {
          lastBest = storedBest;
          wasm.pixia_runtime_set_variable(bestVarIndex, storedBest);
        }
      } catch (e) { lastBest = 0; }
    }
    var resolvedQuality = resolveInitialQuality();
    applyQuality(resolvedQuality.low, resolvedQuality.source);
    applyA11y();
    applyInstalledMods();
    statePtr = wasm.pixia_runtime_state_ptr();
    stateLen = wasm.pixia_runtime_state_len();
    stateView = null;
    if (!current || current.length !== stateLen || !prev || prev.length !== stateLen) {
      current = new Float32Array(stateLen);
      prev = new Float32Array(stateLen);
    }
    readState();
    prev.set(current);
    lastCoin = wasm.pixia_runtime_variable_count() > 0 ? wasm.pixia_runtime_variable_value(0) : 0;
    lastSoundSerial = 0;
    lastStopSerial = 0;
    lastAudioScene = -1;
    lastSceneMusicClip = null;
    lastScene = -1;
    accumulator = 0;
    loadPersistProfile();
    lastCheckpointSerial = 0;
  }
  function syncAnimations() {
    if (!wasm || !renderer || !wasm.pixia_runtime_animation_count) return;
    var frames = {};
    var count = wasm.pixia_runtime_animation_count();
    for (var i = 0; i < count; i += 1) {
      var owner = wasm.pixia_runtime_animation_owner(i);
      if (owner > 0) frames[owner] = wasm.pixia_runtime_animation_frame(i);
    }
    renderer.animationFrames = frames;
  }
  var prevCam = { x: 0, y: 0, zoom: 1, shakeX: 0, shakeY: 0 };
  var curCam = { x: 0, y: 0, zoom: 1, shakeX: 0, shakeY: 0 };
  function readCamera() {
    if (!wasm || !wasm.pixia_runtime_camera_x) return null;
    return {
      x: wasm.pixia_runtime_camera_x(),
      y: wasm.pixia_runtime_camera_y(),
      zoom: wasm.pixia_runtime_camera_zoom(),
      shakeX: wasm.pixia_runtime_camera_shake_x(),
      shakeY: wasm.pixia_runtime_camera_shake_y(),
    };
  }
  function resetCamera() {
    var cam = readCamera();
    if (!cam) return;
    prevCam = { x: cam.x, y: cam.y, zoom: cam.zoom, shakeX: cam.shakeX, shakeY: cam.shakeY };
    curCam = { x: cam.x, y: cam.y, zoom: cam.zoom, shakeX: cam.shakeX, shakeY: cam.shakeY };
  }
  function syncCamera(alpha) {
    if (!wasm || !renderer || !wasm.pixia_runtime_camera_x) return;
    var t = typeof alpha === 'number' ? alpha : 0;
    var cam = {
      x: prevCam.x + (curCam.x - prevCam.x) * t,
      y: prevCam.y + (curCam.y - prevCam.y) * t,
      zoom: prevCam.zoom + (curCam.zoom - prevCam.zoom) * t,
      shakeX: prevCam.shakeX + (curCam.shakeX - prevCam.shakeX) * t,
      shakeY: prevCam.shakeY + (curCam.shakeY - prevCam.shakeY) * t,
    };
    var scene = data.scenes[wasm.pixia_runtime_active_scene()];
    var pixelPerfect = !scene || !scene.camera || scene.camera.pixelPerfect !== false;
    if (pixelPerfect) {
      cam.x = Math.round(cam.x);
      cam.y = Math.round(cam.y);
    }
    renderer.externalCamera = cam;
  }
  /* ---------------- WebAudio engine: buses, pool 32, crossfade, emitters ---------------- */
  var MAX_VOICES = 32;
  var audioDefaults = { masterVolume: 1, musicVolume: 0.8, sfxVolume: 0.9, uiVolume: 0.8, mutedOnBlur: true, crossfade: 0.6, loopStart: 0, loopEnd: 0 };
  var audioSettings = Object.assign({}, audioDefaults, data.audio || {});
  var audioState = {
    ctx: null, master: null, musicBus: null, sfxBus: null, uiBus: null, compressor: null,
    buffers: {}, loading: {}, music: null, outgoing: [], voices: [], emitters: {},
    unlocked: false, blurred: false, listeners: false
  };
  var lastSoundSerial = 0, lastStopSerial = 0, lastAudioScene = -1, lastSceneMusicClip = null;
  var emitterScratch = [];
  function audioMuted() { return audioState.blurred && audioSettings.mutedOnBlur; }
  function audioClamp01(value, fallback) { var n = Number(value); if (!isFinite(n)) return fallback || 0; return Math.max(0, Math.min(1, n)); }
  function audioGains() {
    if (!audioState.ctx) return;
    audioState.master.gain.value = audioMuted() ? 0 : audioClamp01(audioSettings.masterVolume, 1);
    audioState.musicBus.gain.value = audioClamp01(audioSettings.musicVolume, 0.8);
    audioState.sfxBus.gain.value = audioClamp01(audioSettings.sfxVolume, 0.9);
    audioState.uiBus.gain.value = audioClamp01(audioSettings.uiVolume, 0.8);
  }
  function audioUnlock() {
    if (!audioState.ctx) {
      var Ctor = window.AudioContext || window.webkitAudioContext;
      if (!Ctor) { updateAudioDebug(); return; }
      try {
        var ctx = new Ctor();
        audioState.ctx = ctx;
        audioState.compressor = ctx.createDynamicsCompressor();
        audioState.compressor.threshold.value = -6;
        audioState.compressor.knee.value = 6;
        audioState.compressor.ratio.value = 12;
        audioState.compressor.attack.value = 0.003;
        audioState.compressor.release.value = 0.12;
        audioState.master = ctx.createGain();
        audioState.musicBus = ctx.createGain();
        audioState.sfxBus = ctx.createGain();
        audioState.uiBus = ctx.createGain();
        audioState.musicBus.connect(audioState.master);
        audioState.sfxBus.connect(audioState.master);
        audioState.uiBus.connect(audioState.master);
        audioState.master.connect(audioState.compressor);
        audioState.compressor.connect(ctx.destination);
        audioGains();
      } catch (e) { audioState.ctx = null; }
    }
    audioState.unlocked = true;
    if (audioState.ctx && audioState.ctx.state === 'suspended') {
      try { audioState.ctx.resume(); } catch (e) {}
    }
    if (!audioState.listeners && typeof window !== 'undefined') {
      audioState.listeners = true;
      window.addEventListener('blur', function () {
        if (!audioSettings.mutedOnBlur) return;
        audioState.blurred = true;
        audioGains();
        updateAudioDebug();
      });
      window.addEventListener('focus', function () {
        audioState.blurred = false;
        audioGains();
        if (audioState.ctx && audioState.ctx.state === 'suspended' && audioState.unlocked) {
          try { audioState.ctx.resume(); } catch (e) {}
        }
        updateAudioDebug();
      });
    }
    updateAudioDebug();
  }
  function audioFindClip(name) {
    if (!B.audio) return null;
    if (B.audio[name]) return B.audio[name];
    var lower = String(name).toLowerCase();
    for (var key in B.audio) {
      if (Object.prototype.hasOwnProperty.call(B.audio, key) && key.toLowerCase() === lower) return B.audio[key];
    }
    return null;
  }
  function audioLoadClip(name, done) {
    var key = String(name).toLowerCase();
    if (audioState.buffers[key]) { done(audioState.buffers[key]); return; }
    if (audioState.loading[key]) { audioState.loading[key].push(done); return; }
    if (!audioState.ctx) { done(null); return; }
    var b64 = audioFindClip(name);
    if (!b64) { done(null); return; }
    audioState.loading[key] = [done];
    try {
      var bytes = b64ToBytes(b64);
      var bufferPromise = audioState.ctx.decodeAudioData(bytes.buffer);
      bufferPromise.then(function (buffer) {
        audioState.buffers[key] = buffer;
        var waiters = audioState.loading[key] || [];
        delete audioState.loading[key];
        for (var i = 0; i < waiters.length; i += 1) waiters[i](buffer);
      }).catch(function () {
        var waiters = audioState.loading[key] || [];
        delete audioState.loading[key];
        for (var i = 0; i < waiters.length; i += 1) waiters[i](null);
      });
    } catch (e) {
      delete audioState.loading[key];
      done(null);
    }
  }
  function audioLoopStart(buffer) {
    var start = isFinite(audioSettings.loopStart) ? Math.max(0, audioSettings.loopStart) : 0;
    return Math.min(start, buffer.duration || start);
  }
  function audioLoopEnd(buffer) {
    var start = audioLoopStart(buffer);
    var end = isFinite(audioSettings.loopEnd) ? Math.max(0, audioSettings.loopEnd) : 0;
    if (end > start) return Math.min(end, buffer.duration || end);
    return buffer.duration || 0;
  }
  function audioStartVoice(clip, buffer, volume, pan, bus, loop) {
    if (!audioState.ctx || !audioState.unlocked) return;
    var ctx = audioState.ctx;
    try {
      if (!loop) {
        if (audioState.voices.length >= MAX_VOICES) {
          var old = audioState.voices.shift();
          if (old) { try { old.source.stop(); } catch (e) {} }
        }
      }
      var source = ctx.createBufferSource();
      source.buffer = buffer;
      source.loop = !!loop;
      if (loop) {
        source.loopStart = audioLoopStart(buffer);
        source.loopEnd = audioLoopEnd(buffer);
      }
      var gain = ctx.createGain();
      gain.gain.value = audioClamp01(volume, 1);
      var panner = null;
      var p = isFinite(pan) ? Math.max(-1, Math.min(1, pan)) : 0;
      if (p !== 0 && typeof ctx.createStereoPanner === 'function') {
        panner = ctx.createStereoPanner();
        panner.pan.value = p;
        gain.connect(panner);
        panner.connect(bus === 'ui' ? audioState.uiBus : audioState.sfxBus);
      } else {
        gain.connect(bus === 'ui' ? audioState.uiBus : audioState.sfxBus);
      }
      var voice = { clip: clip, source: source, gain: gain };
      source.onended = function () {
        var idx = audioState.voices.indexOf(voice);
        if (idx >= 0) audioState.voices.splice(idx, 1);
        updateAudioDebug();
      };
      source.connect(gain);
      source.start();
      if (!loop) {
        audioState.voices.push(voice);
        updateAudioDebug();
      }
      return { source: source, gain: gain, panner: panner };
    } catch (e) { return null; }
  }
  function audioPlaySfx(clip, volume, pan, bus) {
    if (!audioState.ctx || !audioState.unlocked || !clip) return;
    if (audioMuted()) return;
    audioLoadClip(clip, function (buffer) {
      if (buffer) audioStartVoice(clip, buffer, volume, pan || 0, bus || 'sfx', false);
    });
  }
  function audioPlayMusic(clip, crossfade) {
    if (!audioState.ctx || !audioState.unlocked || !clip) return;
    var key = String(clip).toLowerCase();
    if (audioState.music && audioState.music.name.toLowerCase() === key) return;
    audioState.musicRequest = (audioState.musicRequest || 0) + 1;
    var request = audioState.musicRequest;
    audioLoadClip(clip, function (buffer) {
      if (!buffer || request !== audioState.musicRequest || !audioState.ctx) return;
      if (audioState.music && audioState.music.name.toLowerCase() === key) return;
      var fade = isFinite(crossfade) ? Math.max(0, Math.min(5, crossfade)) : audioSettings.crossfade;
      var started = audioStartVoice(clip, buffer, 1, 0, 'music', true);
      if (!started) return;
      if (fade > 0.001 && started.gain.gain.linearRampToValueAtTime) {
        var now = audioState.ctx.currentTime;
        started.gain.gain.setValueAtTime(0.0001, now);
        started.gain.gain.linearRampToValueAtTime(1, now + fade);
      }
      if (audioState.music) audioFadeOutMusic(audioState.music, fade);
      audioState.music = { name: clip, source: started.source, gain: started.gain };
      updateAudioDebug();
    });
  }
  function audioFadeOutMusic(channel, fade) {
    if (!audioState.ctx || !channel) return;
    try {
      if (fade > 0.001 && channel.gain.gain.linearRampToValueAtTime) {
        var now = audioState.ctx.currentTime;
        channel.gain.gain.setValueAtTime(channel.gain.gain.value || 1, now);
        channel.gain.gain.linearRampToValueAtTime(0.0001, now + fade);
        audioState.outgoing.push(channel);
        window.setTimeout(function () {
          try { channel.source.stop(); } catch (e) {}
          var idx = audioState.outgoing.indexOf(channel);
          if (idx >= 0) audioState.outgoing.splice(idx, 1);
        }, Math.ceil(fade * 1000) + 20);
      } else {
        channel.source.stop();
      }
    } catch (e) {}
  }
  function audioStopMusic(crossfade) {
    audioState.musicRequest = (audioState.musicRequest || 0) + 1;
    if (!audioState.music) return;
    var channel = audioState.music;
    audioState.music = null;
    audioFadeOutMusic(channel, crossfade || 0);
    updateAudioDebug();
  }
  function audioStopSfx(clip) {
    var key = String(clip || '').trim().toLowerCase();
    if (key === 'music') { audioStopMusic(audioSettings.crossfade); return; }
    for (var i = audioState.voices.length - 1; i >= 0; i -= 1) {
      if (key === '' || key === '*' || audioState.voices[i].clip.toLowerCase() === key) {
        var voice = audioState.voices.splice(i, 1)[0];
        try { voice.source.stop(); } catch (e) {}
      }
    }
    updateAudioDebug();
  }
  function audioStopEmitter(id) {
    var channel = audioState.emitters[id];
    if (!channel) return;
    delete audioState.emitters[id];
    try { if (channel.source) channel.source.stop(); } catch (e) {}
    try { channel.gain.disconnect(); } catch (e) {}
  }
  function audioSyncEmitters(list) {
    if (!audioState.ctx || !audioState.unlocked) return;
    var alive = {};
    for (var i = 0; i < list.length; i += 1) {
      var item = list[i];
      if (!item.clip || item.volume <= 0.001) continue;
      alive[item.id] = true;
      var channel = audioState.emitters[item.id];
      if (channel && channel.clip !== item.clip) { audioStopEmitter(item.id); channel = null; }
      if (!channel) {
        var ctx = audioState.ctx;
        var gain = ctx.createGain();
        gain.gain.value = audioClamp01(item.volume, 1);
        var panner = typeof ctx.createStereoPanner === 'function' ? ctx.createStereoPanner() : null;
        if (panner) { panner.pan.value = Math.max(-1, Math.min(1, item.pan)); gain.connect(panner); panner.connect(audioState.sfxBus); }
        else gain.connect(audioState.sfxBus);
        var created = { clip: item.clip, source: null, gain: gain, panner: panner, loop: item.loop, started: false };
        audioState.emitters[item.id] = created;
        (function (entityId, entry, itemRef) {
          audioLoadClip(itemRef.clip, function (buffer) {
            if (!buffer || audioState.emitters[entityId] !== entry || entry.started) return;
            var started = audioStartVoice(itemRef.clip, buffer, itemRef.volume, itemRef.pan, 'sfx', itemRef.loop);
            if (started) { entry.source = started.source; entry.started = true; updateAudioDebug(); }
          });
        })(item.id, created, item);
      } else {
        try {
          channel.gain.gain.value = audioClamp01(item.volume, 1);
          if (channel.panner) channel.panner.pan.value = Math.max(-1, Math.min(1, item.pan));
        } catch (e) {}
      }
    }
    for (var id in audioState.emitters) {
      if (Object.prototype.hasOwnProperty.call(audioState.emitters, id) && !alive[id]) audioStopEmitter(id);
    }
  }
  function updateAudioDebug() {
    var ctxState = 'unavailable';
    if (audioState.ctx) ctxState = audioState.ctx.state || 'unavailable';
    root.setAttribute('data-audio-context', ctxState);
    root.setAttribute('data-audio-unlocked', audioState.unlocked ? 'true' : 'false');
    root.setAttribute('data-audio-music', audioState.music ? audioState.music.name : '');
    root.setAttribute('data-audio-voices', String(audioState.voices.length));
    var emitterCount = 0;
    for (var k in audioState.emitters) if (Object.prototype.hasOwnProperty.call(audioState.emitters, k)) emitterCount += 1;
    root.setAttribute('data-audio-emitters', String(emitterCount));
    root.setAttribute('data-audio-buses', [
      audioMuted() ? 0 : audioClamp01(audioSettings.masterVolume, 1),
      audioClamp01(audioSettings.musicVolume, 0.8),
      audioClamp01(audioSettings.sfxVolume, 0.9),
      audioClamp01(audioSettings.uiVolume, 0.8)
    ].map(function (v) { return v.toFixed(2); }).join(','));
  }
  function wasmText(ptr, len) {
    if (!wasm || !ptr || !len) return '';
    return new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, ptr, len));
  }
  function clipNameForAsset(assetId) {
    for (var i = 0; i < data.assets.length; i += 1) {
      if (data.assets[i].id === assetId) {
        var file = (data.assets[i].path || '').split('/').pop() || '';
        var dot = file.lastIndexOf('.');
        return (dot > 0 ? file.slice(0, dot) : file).toLowerCase();
      }
    }
    return '';
  }
  function syncAudio() {
    if (!wasm || !audioState.ctx || !audioState.unlocked) return;
    var sceneIndex = wasm.pixia_runtime_active_scene();
    if (sceneIndex !== lastAudioScene) {
      var wasFirst = lastAudioScene < 0;
      lastAudioScene = sceneIndex;
      var scene = data.scenes[sceneIndex];
      var sceneClip = scene && scene.music ? clipNameForAsset(scene.music) : '';
      lastSceneMusicClip = sceneClip || null;
      if (sceneClip) audioPlayMusic(sceneClip, audioSettings.crossfade);
      else if (!wasFirst) audioStopMusic(audioSettings.crossfade);
    }
    var serial = wasm.pixia_runtime_sound_serial();
    if (serial !== lastSoundSerial) {
      lastSoundSerial = serial;
      if (serial > 0) {
        var clip = wasmText(wasm.pixia_runtime_last_sound_ptr(), wasm.pixia_runtime_last_sound_len());
        var kind = wasm.pixia_runtime_last_sound_kind ? wasm.pixia_runtime_last_sound_kind() : 0;
        if (clip) {
          if (kind === 1) audioPlayMusic(clip, wasm.pixia_runtime_last_sound_crossfade());
          else {
            audioPlaySfx(clip, wasm.pixia_runtime_last_sound_volume(), wasm.pixia_runtime_last_sound_pan(), 'sfx');
            if (a11ySettings.captions) showCaption(clip);
          }
        }
      }
    }
    var stopSerial = wasm.pixia_runtime_sound_stop_serial ? wasm.pixia_runtime_sound_stop_serial() : 0;
    if (stopSerial !== lastStopSerial) {
      lastStopSerial = stopSerial;
      if (stopSerial > 0) audioStopSfx(wasmText(wasm.pixia_runtime_last_stop_ptr(), wasm.pixia_runtime_last_stop_len()));
    }
    var emitterCount = wasm.pixia_runtime_sound_emitter_count ? wasm.pixia_runtime_sound_emitter_count() : 0;
    emitterScratch.length = emitterCount;
    for (var e = 0; e < emitterCount; e += 1) {
      emitterScratch[e] = {
        id: wasm.pixia_runtime_sound_emitter_id(e),
        clip: wasmText(wasm.pixia_runtime_sound_emitter_clip_ptr(e), wasm.pixia_runtime_sound_emitter_clip_len(e)),
        volume: wasm.pixia_runtime_sound_emitter_volume(e),
        pan: wasm.pixia_runtime_sound_emitter_pan(e),
        loop: wasm.pixia_runtime_sound_emitter_loop(e) !== 0
      };
    }
    audioSyncEmitters(emitterScratch);
  }
  function resetAudioPlayback() {
    for (var i = audioState.voices.length - 1; i >= 0; i -= 1) { try { audioState.voices[i].source.stop(); } catch (e) {} }
    audioState.voices = [];
    for (var id in audioState.emitters) { if (Object.prototype.hasOwnProperty.call(audioState.emitters, id)) audioStopEmitter(id); }
    audioStopMusic(0.15);
    lastSoundSerial = 0;
    lastStopSerial = 0;
    lastAudioScene = -1;
    lastSceneMusicClip = null;
    updateAudioDebug();
  }
  var touchState = { root: null, controls: [], pointers: {}, actions: {}, moveX: 0, moveY: 0, nodes: {}, lastLang: '' };
  var forceTouch = (function () {
    try {
      var q = new URLSearchParams(window.location.search).get('touch');
      return q === '1' || !!window.__PIXIA_ANDROID__;
    } catch (e) { return false; }
  })();
  function touchText(control) {
    return lang === 'fa' ? (control.labelFa || '') : (control.labelEn || control.labelFa || '');
  }
  function touchLayout() {
    if (!touchState || !touchState.root) return;
    var width = Math.max(1, root.clientWidth || window.innerWidth);
    var height = Math.max(1, root.clientHeight || window.innerHeight);
    var scale = Math.min(width / 960, height / 540);
    var fw = 960 * scale, fh = 540 * scale;
    var offX = (width - fw) / 2, offY = (height - fh) / 2;
    var cfg = data.mobile || {};
    var inset = Math.max(0, Math.min(64, Number(cfg.safeAreaInset) || 0));
    for (var i = 0; i < touchState.controls.length; i += 1) {
      var c = touchState.controls[i];
      var node = touchState.nodes[c.key];
      if (!node) continue;
      var x = Math.max(inset, Math.min(960 - inset - c.width, c.x));
      var y = Math.max(inset, Math.min(540 - inset - c.height, c.y));
      node.style.left = (offX + x * scale) + 'px';
      node.style.top = (offY + y * scale) + 'px';
      node.style.width = (c.width * scale) + 'px';
      node.style.height = (c.height * scale) + 'px';
      node.style.fontSize = Math.max(9, 15 * scale) + 'px';
    }
  }
  function touchRecomputeActions() {
    var prev = touchState.actions;
    var next = {};
    for (var pid in touchState.pointers) {
      if (!Object.prototype.hasOwnProperty.call(touchState.pointers, pid)) continue;
      var item = touchState.pointers[pid];
      if (item && item.action && item.action !== 'move') next[item.action] = true;
    }
    touchState.actions = next;
    if (JSON.stringify(prev) !== JSON.stringify(next)) {
      touchState.root && touchState.root.setAttribute('data-touch-active', Object.keys(next).join(','));
      syncShooterFire && syncShooterFire();
    }
  }
  function touchSetVisible(visible) {
    if (!touchState || !touchState.root) return;
    touchState.root.classList.toggle('touch-hidden', !visible);
    root.setAttribute('data-touch-visible', visible ? 'true' : 'false');
  }
  function initTouchControls() {
    var controls = Array.isArray(data.touchControls) ? data.touchControls : [];
    var cfg = data.mobile || {};
    var touchCapable = forceTouch || ('ontouchstart' in window) || ((navigator.maxTouchPoints || 0) > 0);
    root.setAttribute('data-touch-enabled', touchCapable ? 'true' : 'false');
    root.setAttribute('data-orientation', cfg.orientation || 'landscape');
    root.setAttribute('data-safe-area', String(cfg.safeAreaInset == null ? 16 : cfg.safeAreaInset));
    if (!touchCapable || controls.length === 0) return;
    var overlay = el('div', { class: 'touch-overlay touch-hidden', 'data-testid': 'touch-controls', 'aria-label': lang === 'fa' ? 'دکمه‌های لمسی' : 'Touch controls' });
    overlay.style.setProperty('--safe-area', String(cfg.safeAreaInset == null ? 16 : cfg.safeAreaInset) + 'px');
    touchState.root = overlay;
    touchState.controls = controls.slice().sort(function (a, b) { return String(a.key).localeCompare(String(b.key)); });
    function updateJoystick(c, node, knob, ev) {
      var rect = node.getBoundingClientRect();
      var cx = rect.left + rect.width / 2;
      var cy = rect.top + rect.height / 2;
      var r = Math.max(8, rect.width / 2);
      var dx = (ev.clientX - cx) / r;
      var dy = (ev.clientY - cy) / r;
      var len = Math.hypot(dx, dy);
      if (len > 1) { dx /= len; dy /= len; }
      knob.style.transform = 'translate(' + (dx * r * 0.55).toFixed(1) + 'px,' + (dy * r * 0.55).toFixed(1) + 'px)';
      touchState.moveX = dx;
      touchState.moveY = dy;
      root.setAttribute('data-touch-move', dx.toFixed(2) + ',' + dy.toFixed(2));
    }
    function resetJoystick(node, knob) {
      touchState.moveX = 0; touchState.moveY = 0;
      knob.style.transform = 'translate(0px,0px)';
      node.classList.remove('active');
      root.setAttribute('data-touch-move', '0.00,0.00');
    }
    for (var i = 0; i < touchState.controls.length; i += 1) {
      (function (c) {
        var isStick = c.kind === 'joystick';
        var node = el('div', {
          class: 'touch-control ' + (isStick ? 'touch-joystick' : 'touch-button') + (c.action === 'jump' ? ' primary' : ''),
          'data-key': c.key,
          'data-kind': c.kind,
          'data-action': c.action,
          'data-testid': 'touch-' + c.key,
          role: isStick ? 'slider' : 'button',
          'aria-label': touchText(c),
          dir: lang === 'fa' ? 'rtl' : 'ltr'
        });
        var label = el('span', { class: 'touch-label' }, touchText(c));
        if (isStick) node.appendChild(el('span', { class: 'touch-stick-ring' }));
        else node.appendChild(label);
        var knob = isStick ? el('span', { class: 'touch-stick-knob' }) : null;
        if (knob) node.appendChild(knob);
        node.addEventListener('pointerdown', function (ev) {
          ev.preventDefault();
          ev.stopPropagation();
          if (state !== 'play') return;
          try { node.setPointerCapture(ev.pointerId); } catch (e) {}
          touchState.pointers[ev.pointerId] = { key: c.key, action: c.action };
          node.classList.add('active');
          if (isStick) updateJoystick(c, node, knob, ev);
          else {
            if (!touchState.actions[c.action]) root.setAttribute('data-touch-active', c.action);
            if (c.action === 'pause' && wasm && wasm.pixia_runtime_toggle_pause) { wasm.pixia_runtime_toggle_pause(); uiSync(); }
            if (c.action === 'interact') {
              if (storyState.dialogue) { if (!(storyState.dialogue.choices || []).length) storyAdvance(); else storyInteract(); }
              else storyInteract();
            }
          }
          touchRecomputeActions();
        });
        node.addEventListener('pointermove', function (ev) {
          if (touchState.pointers[ev.pointerId] && touchState.pointers[ev.pointerId].key === c.key && isStick) {
            ev.preventDefault();
            updateJoystick(c, node, knob, ev);
          }
        });
        function end(ev) {
          if (!touchState.pointers[ev.pointerId]) return;
          delete touchState.pointers[ev.pointerId];
          node.classList.remove('active');
          if (isStick) resetJoystick(node, knob);
          touchRecomputeActions();
        }
        node.addEventListener('pointerup', end);
        node.addEventListener('pointercancel', end);
        node.addEventListener('lostpointercapture', end);
        touchState.nodes[c.key] = node;
        overlay.appendChild(node);
      })(touchState.controls[i]);
    }
    root.appendChild(overlay);
    touchLayout();
    root.setAttribute('data-touch-controls', String(touchState.controls.length));
  }
  function touchRelabel() {
    if (!touchState || !touchState.root) return;
    for (var i = 0; i < touchState.controls.length; i += 1) {
      var c = touchState.controls[i];
      var node = touchState.nodes[c.key];
      if (!node) continue;
      node.setAttribute('aria-label', touchText(c));
      var label = node.querySelector('.touch-label');
      if (label) label.textContent = touchText(c);
      node.dir = lang === 'fa' ? 'rtl' : 'ltr';
    }
  }
  function inputMask() {
    var mask = 0;
    if (anyBound('left') || padMoveX < -0.35) mask |= 1;
    if (anyBound('right') || padMoveX > 0.35) mask |= 2;
    if (anyBound('up') || padMoveY < -0.35) mask |= 4;
    if (anyBound('down') || padMoveY > 0.35) mask |= 8;
    if (anyBound('jump') || anyBound('up') || padJump) mask |= 16;
    if (anyBound('run')) mask |= 32;
    if (anyBound('dash') || padDash) mask |= 64;
    if (touchState.moveX < -0.3) mask |= 1;
    if (touchState.moveX > 0.3) mask |= 2;
    if (touchState.moveY < -0.3) mask |= 4;
    if (touchState.moveY > 0.3) mask |= 8;
    if (touchState.actions.jump) mask |= 16;
    if (touchState.actions.dash) mask |= 64;
    return mask;
  }
  function isGameCode(code) {
    for (var action in keyBindings) {
      if (keyBindings[action] && keyBindings[action].indexOf(code) >= 0) return true;
    }
    if (hasPlayer2) {
      for (var p2action in p2Keys) {
        if (p2Keys[p2action] && p2Keys[p2action].indexOf(code) >= 0) return true;
      }
    }
    return false;
  }
  function inputMaskP2() {
    if (!hasPlayer2) return 0;
    function on(action) {
      var list = p2Keys[action] || [];
      for (var i = 0; i < list.length; i += 1) if (keys[list[i]]) return true;
      return false;
    }
    var mask = 0;
    if (on('left')) mask |= 1;
    if (on('right')) mask |= 2;
    if (on('up')) mask |= 4;
    if (on('down')) mask |= 8;
    if (on('jump')) mask |= 16;
    if (on('run')) mask |= 32;
    if (on('dash')) mask |= 64;
    if (pad2MoveX < -0.35) mask |= 1;
    if (pad2MoveX > 0.35) mask |= 2;
    if (pad2MoveY < -0.35) mask |= 4;
    if (pad2MoveY > 0.35) mask |= 8;
    if (pad2Jump) mask |= 16;
    if (pad2Dash) mask |= 64;
    return mask;
  }
  window.addEventListener('keydown', function (e) {
    if (isGameCode(e.code)) { keys[e.code] = true; if (state === 'play') e.preventDefault(); }
    if (e.code === 'Space' || (keyBindings.fire && keyBindings.fire.indexOf(e.code) >= 0)) { keyFire = true; syncShooterFire(); }
    if (state === 'play' && wasm) {
      if (e.code === 'KeyI') {
        e.preventDefault();
        if (!storyState.dialogue) {
          storyInventoryOpen = !storyInventoryOpen;
          renderStory(true);
        }
      } else if (e.code === 'KeyE') {
        e.preventDefault();
        if (storyState.dialogue) {
          if (!(storyState.dialogue.choices || []).length) storyAdvance();
          else if (!storyTypedDone) {
            storyTyped = storyDialogueFull.length;
            storyTypedDone = true;
            clearStoryTyping();
            renderStory(true);
          }
        } else {
          storyInteract();
        }
      } else if (e.code === 'KeyM' && levelMapData()) {
        e.preventDefault();
        mapPanelOpen = !mapPanelOpen;
        savePanelOpen = false;
        renderSavePanel();
        renderMapPanel();
      } else if (e.code === 'KeyO') {
        e.preventDefault();
        savePanelOpen = !savePanelOpen;
        mapPanelOpen = false;
        saveMessage = '';
        saveMessageError = false;
        renderMapPanel();
        renderSavePanel();
      } else if (e.code === 'Escape' && (savePanelOpen || mapPanelOpen)) {
        e.preventDefault();
        savePanelOpen = false;
        mapPanelOpen = false;
        renderSavePanel();
        renderMapPanel();
      } else if (e.code === 'Escape' && storyState.dialogue) {
        e.preventDefault();
        storyClose();
      }
    }
  });
  window.addEventListener('keyup', function (e) {
    if (isGameCode(e.code)) keys[e.code] = false;
    if (e.code === 'Space' || (keyBindings.fire && keyBindings.fire.indexOf(e.code) >= 0)) { keyFire = false; syncShooterFire(); }
  });
  window.addEventListener('blur', function () { keys = {}; pointerDown = false; keyFire = false; padFire = false; padMoveX = 0; padMoveY = 0; padJump = false; padDash = false; syncShooterFire(); });
  var pointerDown = false, keyFire = false, padFire = false;
  var padMoveX = 0, padMoveY = 0, padJump = false, padDash = false, padPausePrev = false, padInteractPrev = false;
  var pad2MoveX = 0, pad2MoveY = 0, pad2Jump = false, pad2Dash = false;
  function syncShooterFire() {
    if (wasm && wasm.pixia_runtime_set_fire) wasm.pixia_runtime_set_fire(pointerDown || keyFire || padFire || !!touchState.actions.fire ? 1 : 0);
  }
  function shooterPointerAim(e) {
    if (!wasm || !renderer || !wasm.pixia_runtime_aim_at) return;
    var sceneIndex = wasm.pixia_runtime_active_scene ? wasm.pixia_runtime_active_scene() : 0;
    var scene = data.scenes[sceneIndex];
    if (!scene) return;
    var rect = canvas.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;
    var px = e.clientX - rect.left;
    var py = e.clientY - rect.top;
    var camX = wasm.pixia_runtime_camera_x ? wasm.pixia_runtime_camera_x() : 0;
    var camY = wasm.pixia_runtime_camera_y ? wasm.pixia_runtime_camera_y() : 0;
    var zoom = wasm.pixia_runtime_camera_zoom ? wasm.pixia_runtime_camera_zoom() : 1;
    var wx, wy;
    if (camX !== 0 || camY !== 0 || Math.abs(zoom - 1) > 0.001) {
      var scaleH = (rect.height / Math.max(1, scene.height)) * zoom;
      wx = (px + camX * scaleH) / scaleH;
      wy = (py + camY * scaleH) / scaleH;
    } else {
      var fit = Math.min(rect.width / Math.max(1, scene.width), rect.height / Math.max(1, scene.height));
      wx = (px - (rect.width - scene.width * fit) / 2) / fit;
      wy = (py - (rect.height - scene.height * fit) / 2) / fit;
    }
    wasm.pixia_runtime_aim_at(wx, wy);
  }
  window.addEventListener('pointermove', function (e) {
    if (state === 'play') shooterPointerAim(e);
  });
  window.addEventListener('pointerdown', function (e) {
    if (state !== 'play') return;
    if (e.pointerType === 'mouse' && e.button !== 0) return;
    shooterPointerAim(e);
    pointerDown = true;
    syncShooterFire();
  });
  window.addEventListener('pointerup', function () { pointerDown = false; syncShooterFire(); });
  window.addEventListener('pointercancel', function () { pointerDown = false; syncShooterFire(); });
  window.setInterval(function () {
    if (typeof navigator === 'undefined' || typeof navigator.getGamepads !== 'function') return;
    var pads = [];
    try { pads = navigator.getGamepads() || []; } catch (e) { pads = []; }
    var pad = null;
    var pad2 = null;
    for (var i = 0; i < pads.length; i += 1) {
      if (!pads[i]) continue;
      if (!pad) { pad = pads[i]; continue; }
      if (!pad2) { pad2 = pads[i]; }
    }
    if (!pad) {
      if (padFire) { padFire = false; syncShooterFire(); }
      return;
    }
    if (pad2) {
      var l2x = pad2.axes[0] || 0, l2y = pad2.axes[1] || 0;
      pad2MoveX = Math.abs(l2x) > 0.35 ? l2x : ((pad2.buttons[15] && pad2.buttons[15].pressed) ? 1 : ((pad2.buttons[14] && pad2.buttons[14].pressed) ? -1 : 0));
      pad2MoveY = Math.abs(l2y) > 0.35 ? l2y : ((pad2.buttons[13] && pad2.buttons[13].pressed) ? 1 : ((pad2.buttons[12] && pad2.buttons[12].pressed) ? -1 : 0));
      pad2Jump = !!(pad2.buttons[0] && pad2.buttons[0].pressed);
      pad2Dash = !!((pad2.buttons[2] && pad2.buttons[2].pressed) || (pad2.buttons[1] && pad2.buttons[1].pressed));
    } else {
      pad2MoveX = 0; pad2MoveY = 0; pad2Jump = false; pad2Dash = false;
    }
    var ax = pad.axes[2] || 0;
    var ay = pad.axes[3] || 0;
    if (ax * ax + ay * ay > 0.09 && wasm && wasm.pixia_runtime_set_aim) wasm.pixia_runtime_set_aim(ax, ay);
    var trigger = pad.buttons[7];
    var fire = !!((trigger && trigger.value > 0.25) || (trigger && trigger.pressed) || (pad.buttons[5] && pad.buttons[5].pressed));
    if (fire !== padFire) { padFire = fire; syncShooterFire(); }
    var lx = pad.axes[0] || 0;
    var ly = pad.axes[1] || 0;
    padMoveX = Math.abs(lx) > 0.35 ? lx : ((pad.buttons[15] && pad.buttons[15].pressed) ? 1 : ((pad.buttons[14] && pad.buttons[14].pressed) ? -1 : 0));
    padMoveY = Math.abs(ly) > 0.35 ? ly : ((pad.buttons[13] && pad.buttons[13].pressed) ? 1 : ((pad.buttons[12] && pad.buttons[12].pressed) ? -1 : 0));
    padJump = !!(pad.buttons[0] && pad.buttons[0].pressed);
    padDash = !!((pad.buttons[2] && pad.buttons[2].pressed) || (pad.buttons[1] && pad.buttons[1].pressed));
    var pauseNow = !!(pad.buttons[9] && pad.buttons[9].pressed);
    if (pauseNow && !padPausePrev && state === 'play' && wasm && wasm.pixia_runtime_toggle_pause) { wasm.pixia_runtime_toggle_pause(); uiSync(); }
    padPausePrev = pauseNow;
    var interactNow = !!(pad.buttons[3] && pad.buttons[3].pressed);
    if (interactNow && !padInteractPrev && state === 'play') {
      if (storyState.dialogue) { if (!(storyState.dialogue.choices || []).length) storyAdvance(); else if (!storyTypedDone) { storyTyped = storyDialogueFull.length; storyTypedDone = true; clearStoryTyping(); renderStory(true); } }
      else storyInteract();
    }
    padInteractPrev = interactNow;
  }, 120);
  window.addEventListener('resize', function () {
    if (renderer) syncSize();
    uiLayout();
    touchLayout();
  });
  function syncSize() {
    var w = window.innerWidth, h = window.innerHeight;
    renderer.resize(w, h, window.devicePixelRatio || 1);
  }

  function updateHud() {
    if (!wasm) return;
    var maxHp = Math.round(wasm.pixia_runtime_player_max_health());
    var hp = wasm.pixia_runtime_player_health();
    hud.innerHTML = '';
    var vc = wasm.pixia_runtime_variable_count();
    var vars = [];
    for (var v = 0; v < vc; v += 1) vars.push(wasm.pixia_runtime_variable_value(v));
    var goal = wasm.pixia_runtime_goal_reached() !== 0;
    root.setAttribute('data-player-health', hp.toFixed(1));
    root.setAttribute('data-player-max-health', wasm.pixia_runtime_player_max_health().toFixed(1));
    root.setAttribute('data-active-scene', String(wasm.pixia_runtime_active_scene()));
    root.setAttribute('data-variables', vars.join(','));
    root.setAttribute('data-goal', goal ? 'true' : 'false');
    root.setAttribute('data-tick', String(Math.round(wasm.pixia_runtime_tick_count())));
    root.setAttribute('data-input-mask', String(inputMask()));
    root.setAttribute('data-input-mask-p2', String(inputMaskP2()));
    root.setAttribute('data-dual-player', hasPlayer2 ? 'true' : 'false');
  }
  function updateStats() {
    var vc = wasm.pixia_runtime_variable_count();
    var vars = [];
    for (var i = 0; i < vc; i += 1) vars.push(wasm.pixia_runtime_variable_value(i));
    root.setAttribute('data-fps', fps.toFixed(1));
    root.setAttribute('data-frame-ms', frameMs.toFixed(3));
    root.setAttribute('data-draw-calls', String(renderer.drawCalls));
    if (wasm && wasm.pixia_runtime_camera_x) {
      root.setAttribute('data-camera-x', wasm.pixia_runtime_camera_x().toFixed(2));
      root.setAttribute('data-camera-y', wasm.pixia_runtime_camera_y().toFixed(2));
      root.setAttribute('data-camera-zoom', wasm.pixia_runtime_camera_zoom().toFixed(3));
      var shake = Math.hypot(wasm.pixia_runtime_camera_shake_x(), wasm.pixia_runtime_camera_shake_y());
      root.setAttribute('data-camera-shake', shake.toFixed(3));
    }
    root.setAttribute('data-renderer', renderer.kind);
    root.setAttribute('data-active-scene', String(wasm.pixia_runtime_active_scene()));
    root.setAttribute('data-variables', vars.join(','));
    root.setAttribute('data-player-health', wasm.pixia_runtime_player_health().toFixed(1));
    root.setAttribute('data-player-max-health', wasm.pixia_runtime_player_max_health().toFixed(1));
    root.setAttribute('data-goal', wasm.pixia_runtime_goal_reached() !== 0 ? 'true' : 'false');
    root.setAttribute('data-shooter-bullets', String(wasm.pixia_runtime_shooter_bullets ? wasm.pixia_runtime_shooter_bullets() : 0));
    root.setAttribute('data-shooter-wave', String(wasm.pixia_runtime_shooter_wave ? wasm.pixia_runtime_shooter_wave() : 0));
    root.setAttribute('data-shooter-boss-phase', String(wasm.pixia_runtime_shooter_boss_phase ? wasm.pixia_runtime_shooter_boss_phase() : 0));
    root.setAttribute('data-ai-count', String(wasm.pixia_runtime_ai_count ? wasm.pixia_runtime_ai_count() : 0));
    root.setAttribute('data-ai-x', (wasm.pixia_runtime_ai_x ? wasm.pixia_runtime_ai_x() : 0).toFixed(3));
    root.setAttribute('data-ai-y', (wasm.pixia_runtime_ai_y ? wasm.pixia_runtime_ai_y() : 0).toFixed(3));
    root.setAttribute('data-boss-phase', String(wasm.pixia_runtime_boss_phase ? wasm.pixia_runtime_boss_phase() : 0));
    root.setAttribute('data-particle-count', String(wasm.pixia_runtime_particle_count ? wasm.pixia_runtime_particle_count() : 0));
    root.setAttribute('data-hit-stop', String(wasm.pixia_runtime_hit_stop_ticks ? wasm.pixia_runtime_hit_stop_ticks() : 0));
    root.setAttribute('data-tick', String(Math.round(wasm.pixia_runtime_tick_count())));
    root.setAttribute('data-checkpoint-serial', String(wasm.pixia_runtime_checkpoint_serial ? wasm.pixia_runtime_checkpoint_serial() : 0));
    root.setAttribute('data-save-open', savePanelOpen ? 'true' : 'false');
    root.setAttribute('data-map-open', mapPanelOpen ? 'true' : 'false');
    updateAudioDebug();
    updateHud();
    refreshStory();
    syncPersistProfile();
    syncSaveTools();
  }

  /* ---------------- Data-driven UI screens (stage 17) ---------------- */
  var HEART_SVG = '<svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 21s-7.5-4.6-9.6-9.1C.9 8.3 3 5 6.4 5c2 0 3.7 1.1 4.6 2.6h2C13.9 6.1 15.6 5 17.6 5 21 5 23.1 8.3 21.6 11.9 19.5 16.4 12 21 12 21z"/></svg>';
  var COIN_SVG = '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M12 7v10M9.5 9.5h4a1.5 1.5 0 0 1 0 3h-3a1.5 1.5 0 0 0 0 3h4"/></svg>';
  var UI_W = 1600, UI_H = 900;
  var ui = {
    phase: 'menu', settingsOpen: false, paused: false, goal: false, health: 0, maxHealth: 0,
    key: '', runtimes: {}, buttons: [], focused: -1, bindings: null, frame: null, root: null,
    gamepadPrev: [], lastSync: 0
  };
  function uiCopy() {
    var t = tr();
    return {
      projectName: data.projectName || 'Pixia Game', start: t.start, startSubtitle: t.subtitle,
      startHint: t.startHint, controls: t.controls, coins: t.coins, winTitle: t.winTitle,
      winSubtitle: t.winSubtitle, replay: t.replay, settings: t.settings, back: t.back,
      resume: t.resume, restart: t.restart, pauseTitle: t.pauseTitle, loseTitle: t.loseTitle,
      mainMenu: t.mainMenu, volumeUp: t.volumeUp, volumeDown: t.volumeDown
    };
  }
  function uiFallbackScreens() {
    var c = uiCopy();
    var id = 900000;
    function w(name, kind, x, y, width, height, anchor, text, action, style, fontSize, binding, maxValue) {
      id += 1;
      return { id: id, name: name, kind: kind, x: x, y: y, width: width, height: height, anchor: anchor,
        text: text, textEn: text, action: action || { type: 'none' }, style: style || 'secondary',
        fontSize: fontSize || 16, visible: true, binding: binding || null, maxValue: maxValue || null };
    }
    return [
      { id: 1, name: 'Main Menu', kind: 'mainMenu', widgets: [
        w('menu-title', 'text', 0, 200, 640, 64, 'topCenter', c.projectName, null, 'primary', 40),
        w('menu-subtitle', 'text', 0, 280, 700, 34, 'topCenter', c.startSubtitle, null, 'secondary', 18),
        w('start', 'button', 0, 400, 250, 56, 'topCenter', c.start, { type: 'startGame' }, 'primary', 20)
      ]},
      { id: 2, name: 'HUD', kind: 'hud', widgets: [
        w('hearts', 'bar', 24, 22, 132, 28, 'topLeft', '', null, 'secondary', 16, { type: 'hearts' }, 3),
        w('coins', 'text', 24, 22, 150, 28, 'topRight', c.coins, null, 'primary', 18, { type: 'variable', variable: (data.variables[0] ? data.variables[0].id : 0) })
      ]},
      { id: 3, name: 'Win', kind: 'win', widgets: [
        w('win-title', 'text', 0, 210, 520, 62, 'topCenter', c.winTitle, null, 'primary', 44),
        w('win-coins', 'text', 0, 340, 280, 40, 'topCenter', c.coins, null, 'secondary', 22, { type: 'variable', variable: (data.variables[0] ? data.variables[0].id : 0) }),
        w('replay', 'button', 0, 420, 250, 54, 'topCenter', c.replay, { type: 'startGame' }, 'primary', 18)
      ]}
    ];
  }
  function uiScreens() {
    if (data.uiScreens && data.uiScreens.length) return data.uiScreens;
    return uiFallbackScreens();
  }
  function uiVarIndex(variableId) {
    for (var i = 0; i < data.variables.length; i += 1) if (data.variables[i].id === variableId) return i;
    return variableId;
  }
  function uiBindings() {
    if (!wasm || !wasm.pixia_runtime_ui_bindings) return null;
    try {
      var ptr = wasm.pixia_runtime_ui_bindings();
      if (!ptr) return null;
      var view = new DataView(wasm.memory.buffer);
      var len = view.getUint32(ptr, true);
      var text = new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, ptr + 4, len));
      if (wasm.pixia_runtime_ui_free) wasm.pixia_runtime_ui_free(ptr, 4 + len);
      return JSON.parse(text);
    } catch (e) { return null; }
  }
  function uiText(widget) {
    var textEn = widget.textEn !== undefined && widget.textEn !== null ? widget.textEn : widget.text;
    var screens = uiScreens();
    for (var si = 0; si < screens.length; si += 1) {
      var widgets = screens[si].widgets || [];
      for (var wi = 0; wi < widgets.length; wi += 1) {
        if (widgets[wi].id === widget.id) {
          return localizeKey('ui.' + screens[si].id + '.' + widget.id, widget.text || '', textEn);
        }
      }
    }
    return localizeText(widget.text || '', textEn);
  }
  function uiTestId(screen, widget) {
    if (widget.name === 'start') return 'runtime-start';
    if (widget.name === 'audio-start-hint') return 'audio-start-hint';
    if (widget.name === 'replay') return 'runtime-replay';
    if (screen.kind === 'win' && widget.name === 'win-coins') return 'runtime-win-coins';
    if (screen.kind === 'hud' && widget.name === 'hearts') return 'hud-hearts';
    if (screen.kind === 'hud' && widget.name === 'coins') {
      if (widget.binding && widget.binding.type === 'variable') return 'hud-var-' + uiVarIndex(widget.binding.variable);
      return 'hud-var-0';
    }
    if (widget.kind === 'button') return 'ui-' + widget.name;
    return 'ui-widget-' + widget.name;
  }
  function uiActiveScreen() {
    var screens = uiScreens();
    function byKind(kind) {
      for (var i = 0; i < screens.length; i += 1) if (screens[i].kind === kind) return screens[i];
      return null;
    }
    if (ui.settingsOpen) {
      var settings = byKind('settings');
      if (settings) return settings;
      ui.settingsOpen = false;
    }
    if (ui.phase === 'menu') return byKind('mainMenu') || byKind('hud');
    if (ui.goal) return byKind('win') || byKind('hud');
    if (ui.maxHealth > 0 && ui.health <= 0.001) return byKind('lose') || byKind('pause') || byKind('hud');
    if (ui.paused) return byKind('pause') || byKind('hud');
    return byKind('hud');
  }
  function uiLogicalRect(widget, mirror) {
    var anchor = widget.anchor || 'topLeft';
    if (mirror) {
      if (anchor === 'topLeft') anchor = 'topRight';
      else if (anchor === 'topRight') anchor = 'topLeft';
      else if (anchor === 'middleLeft') anchor = 'middleRight';
      else if (anchor === 'middleRight') anchor = 'middleLeft';
      else if (anchor === 'bottomLeft') anchor = 'bottomRight';
      else if (anchor === 'bottomRight') anchor = 'bottomLeft';
    }
    var x = widget.x || 0;
    if (mirror && (anchor === 'topCenter' || anchor === 'center' || anchor === 'bottomCenter')) x = -x;
    var left;
    if (anchor === 'topLeft' || anchor === 'middleLeft' || anchor === 'bottomLeft') left = x;
    else if (anchor === 'topRight' || anchor === 'middleRight' || anchor === 'bottomRight') left = UI_W - x - widget.width;
    else left = UI_W / 2 + x - widget.width / 2;
    var top;
    if (anchor === 'topLeft' || anchor === 'topCenter' || anchor === 'topRight') top = widget.y;
    else if (anchor === 'bottomLeft' || anchor === 'bottomCenter' || anchor === 'bottomRight') top = UI_H - widget.y - widget.height;
    else top = UI_H / 2 + widget.y - widget.height / 2;
    return { left: left, top: top, width: widget.width, height: widget.height };
  }
  function uiPlace(elNode, widget, mirror) {
    var rect = uiLogicalRect(widget, mirror);
    elNode.style.position = 'absolute';
    elNode.style.left = (rect.left / UI_W * 100) + '%';
    elNode.style.top = (rect.top / UI_H * 100) + '%';
    elNode.style.width = (rect.width / UI_W * 100) + '%';
    elNode.style.height = (rect.height / UI_H * 100) + '%';
    elNode.style.fontSize = 'calc(var(--ui-scale, 1) * ' + (widget.fontSize || 16) + 'px)';
  }
  function uiResetKey() { ui.key = ''; }
  function uiRenderScreen(screen) {
    uiLayer.innerHTML = '';
    ui.frame = null; ui.root = null; ui.runtimes = {}; ui.buttons = []; ui.focused = -1;
    if (!screen) return;
    var frame = el('div', { class: 'game-ui-frame' });
    var rootEl = el('div', { class: 'game-ui-screen gui-kind-' + screen.kind });
    rootEl.setAttribute('dir', lang === 'fa' ? 'rtl' : 'ltr');
    if (screen.kind === 'hud') { rootEl.classList.add('runtime-hud'); rootEl.setAttribute('data-testid', 'runtime-hud'); }
    else if (screen.kind === 'mainMenu') { rootEl.classList.add('runtime-screen', 'start-screen'); rootEl.setAttribute('data-testid', 'runtime-start-screen'); }
    else if (screen.kind === 'win') { rootEl.classList.add('runtime-screen', 'win-screen'); rootEl.setAttribute('data-testid', 'runtime-win'); }
    else if (screen.kind === 'pause') { rootEl.classList.add('runtime-screen', 'pause-screen'); rootEl.setAttribute('data-testid', 'runtime-pause'); }
    else if (screen.kind === 'lose') { rootEl.classList.add('runtime-screen', 'lose-screen'); rootEl.setAttribute('data-testid', 'runtime-lose'); }
    else if (screen.kind === 'settings') { rootEl.classList.add('runtime-screen', 'settings-screen'); rootEl.setAttribute('data-testid', 'runtime-settings'); }
    frame.appendChild(rootEl);
    uiLayer.appendChild(frame);
    ui.frame = frame; ui.root = rootEl;
    var mirror = lang === 'fa';
    for (var i = 0; i < screen.widgets.length; i += 1) {
      var widget = screen.widgets[i];
      if (!widget.visible) continue;
      var node = null;
      var runtime = { widget: widget, element: null, value: null, hearts: [], fill: null };
      if (widget.kind === 'button') {
        node = el('button', { type: 'button', class: 'gui-btn ' + (widget.style || 'secondary') });
        var testId = uiTestId(screen, widget);
        if (testId) node.setAttribute('data-testid', testId);
        node.textContent = uiText(widget);
        node.setAttribute('aria-label', uiText(widget));
        uiPlace(node, widget, mirror);
        (function (widgetRef) {
          node.addEventListener('click', function (event) { event.stopPropagation(); uiActivate(widgetRef); });
        })(widget);
        runtime.element = node;
        rootEl.appendChild(node);
        ui.buttons.push(node);
      } else if (widget.kind === 'text') {
        node = el('div', { class: 'gui-widget gui-text-widget gui-text ' + (widget.style || 'secondary') });
        if (widget.name.indexOf('-title') >= 0 && widget.name.lastIndexOf('-title') === widget.name.length - 6) {
          node.classList.add('gui-heading');
        }
        var testIdText = uiTestId(screen, widget);
        if (testIdText) node.setAttribute('data-testid', testIdText);
        if (widget.binding) {
          node.classList.add('gui-bound');
          if (widget.name === 'coins' || widget.name === 'win-coins') {
            var icon = el('span', { class: 'gui-coin-icon' }, COIN_SVG);
            node.appendChild(icon);
          }
          var label = el('span', { class: 'gui-text-label' }, uiText(widget));
          var val = el('strong', { class: 'gui-text-value' });
          node.appendChild(label);
          node.appendChild(val);
          runtime.value = val;
        } else if (widget.name.lastIndexOf('-title') === widget.name.length - 6) {
          var h2 = el('h2', null, uiText(widget));
          node.appendChild(h2);
          runtime.value = h2;
        } else {
          node.textContent = uiText(widget);
          runtime.value = node;
        }
        uiPlace(node, widget, mirror);
        runtime.element = node;
        rootEl.appendChild(node);
      } else if (widget.kind === 'bar' && widget.binding && widget.binding.type === 'hearts') {
        node = el('div', { class: 'gui-widget hud-hearts gui-hearts-widget' });
        var testIdHearts = uiTestId(screen, widget);
        if (testIdHearts) node.setAttribute('data-testid', testIdHearts);
        var count = Math.max(1, Math.round(widget.maxValue || 3));
        for (var h = 0; h < count; h += 1) {
          var pip = el('span', { class: 'hud-heart on' }, HEART_SVG);
          node.appendChild(pip);
          runtime.hearts.push(pip);
        }
        uiPlace(node, widget, mirror);
        runtime.element = node;
        rootEl.appendChild(node);
      } else if (widget.kind === 'bar') {
        node = el('div', { class: 'gui-widget gui-bar-widget' });
        var track = el('div', { class: 'gui-bar-track' });
        var fill = el('div', { class: 'gui-bar-fill' });
        track.appendChild(fill); node.appendChild(track);
        uiPlace(node, widget, mirror);
        runtime.element = node; runtime.fill = fill;
        rootEl.appendChild(node);
      } else if (widget.kind === 'image') {
        node = el('div', { class: 'gui-widget gui-image-widget gui-image-placeholder' });
        uiPlace(node, widget, mirror);
        runtime.element = node; rootEl.appendChild(node);
      } else {
        node = el('div', { class: 'gui-widget gui-joystick-widget' }, '<span class="gui-joystick-knob"></span>');
        uiPlace(node, widget, mirror);
        runtime.element = node; rootEl.appendChild(node);
      }
      if (runtime.element && widget.id !== undefined) ui.runtimes[widget.id] = runtime;
    }
    uiLayout();
    if (ui.buttons.length > 0) {
      ui.focused = 0;
      try { ui.buttons[0].focus({ preventScroll: true }); } catch (e) {}
    }
  }
  function uiDynamic() {
    if (!ui.bindings || !ui.bindings.screens) return;
    var map = {};
    for (var s = 0; s < ui.bindings.screens.length; s += 1) {
      var widgets = ui.bindings.screens[s].widgets || [];
      for (var w = 0; w < widgets.length; w += 1) map[widgets[w].id] = widgets[w];
    }
    for (var id in ui.runtimes) {
      if (!Object.prototype.hasOwnProperty.call(ui.runtimes, id)) continue;
      var runtime = ui.runtimes[id];
      var value = map[id];
      if (!value) continue;
      runtime.element.style.display = value.visible ? '' : 'none';
      var widget = runtime.widget;
      if (widget.kind === 'text') {
        if (!widget.binding) continue;
        if (runtime.value) {
          var shownValue = /^-?\d+(\.\d+)?$/.test(String(value.text)) ? formatNumber(value.text) : value.text;
          if (widget.name === 'win-coins') runtime.value.textContent = uiText(widget) + ': ' + shownValue;
          else runtime.value.textContent = shownValue;
        }
      } else if (widget.kind === 'bar' && widget.binding && widget.binding.type === 'hearts') {
        var current = Math.ceil(value.value);
        for (var i = 0; i < runtime.hearts.length; i += 1) runtime.hearts[i].classList.toggle('on', i < current);
      } else if (widget.kind === 'bar' && runtime.fill) {
        var max = value.max > 0 ? value.max : 1;
        runtime.fill.style.width = (Math.max(0, Math.min(1, value.value / max)) * 100).toFixed(1) + '%';
      }
    }
  }
  function uiLayout() {
    if (!ui.frame) return;
    var width = Math.max(1, root.clientWidth || window.innerWidth);
    var height = Math.max(1, root.clientHeight || window.innerHeight);
    var scale = Math.min(width / UI_W, height / UI_H);
    var fw = UI_W * scale, fh = UI_H * scale;
    ui.frame.style.width = fw + 'px';
    ui.frame.style.height = fh + 'px';
    ui.frame.style.left = ((width - fw) / 2) + 'px';
    ui.frame.style.top = ((height - fh) / 2) + 'px';
    ui.frame.style.setProperty('--ui-scale', scale.toFixed(4));
  }
  function uiSync() {
    var bindings = uiBindings();
    ui.bindings = bindings;
    ui.paused = !!(bindings && bindings.paused);
    ui.goal = !!(bindings && bindings.goal);
    ui.health = bindings ? bindings.health : 0;
    ui.maxHealth = bindings ? bindings.maxHealth : 0;
    if (ui.phase === 'menu') { ui.paused = false; ui.goal = false; }
    if (ui.phase === 'play' && ui.goal) ui.settingsOpen = false;
    var screen = uiActiveScreen();
    var key = screen ? (screen.id + ':' + lang + ':' + (ui.settingsOpen ? 'settings' : screen.kind)) : 'none';
    if (key !== ui.key) {
      ui.key = key;
      uiRenderScreen(screen);
      if (screen) root.setAttribute('data-ui-screen', screen.kind);
    }
    uiDynamic();
  }
  function uiEngineResult(code) {
    if (code === 7) { startGame(); return; }
    if (code === 1 || code === 2) {
      var active = wasm && wasm.pixia_runtime_active_scene ? wasm.pixia_runtime_active_scene() : 0;
      if (renderer.sceneIndex !== active) renderer.setScene(active);
      readState();
      prev.set(current);
      resetCamera();
      lastCoin = wasm.pixia_runtime_variable_count() > 0 ? wasm.pixia_runtime_variable_value(0) : 0;
    }
    ui.settingsOpen = false;
    uiSync();
  }
  function uiActivate(widget) {
    var action = widget.action || { type: 'none' };
    if (action.type === 'none') return;
    if (action.type === 'startGame') {
      if (ui.phase === 'menu') startGame(); else replay();
      return;
    }
    if (action.type === 'openScreen') {
      var screens = uiScreens();
      var target = null;
      for (var i = 0; i < screens.length; i += 1) if (screens[i].id === action.screen) target = screens[i];
      if (target && target.kind === 'settings') { ui.settingsOpen = true; uiSync(); }
      else if (target && target.kind === 'mainMenu') { ui.settingsOpen = false; goMenu(); }
      return;
    }
    if (action.type === 'closeScreen') { ui.settingsOpen = false; uiSync(); return; }
    if (action.type === 'toggleLanguage') {
      lang = lang === 'fa' ? 'en' : 'fa';
      applyLangDom();
      uiResetKey();
      uiSync();
      return;
    }
    if (action.type === 'volumeUp' || action.type === 'volumeDown') {
      audioSettings.masterVolume = audioClamp01((audioSettings.masterVolume || 1) + (action.type === 'volumeUp' ? 0.1 : -0.1), 1);
      audioGains();
      updateAudioDebug();
      return;
    }
    if (!wasm || !wasm.pixia_runtime_ui_action) return;
    uiEngineResult(wasm.pixia_runtime_ui_action(widget.id));
  }
  function uiOverlayActive() {
    var screen = uiActiveScreen();
    return !!screen && screen.kind !== 'hud';
  }
  function uiFindWidgetByButton(button) {
    for (var id in ui.runtimes) {
      if (Object.prototype.hasOwnProperty.call(ui.runtimes, id) && ui.runtimes[id].element === button) return ui.runtimes[id].widget;
    }
    return null;
  }
  function uiMoveFocus(delta) {
    if (!ui.buttons.length) return;
    ui.focused = (ui.focused + delta + ui.buttons.length) % ui.buttons.length;
    try { ui.buttons[ui.focused].focus({ preventScroll: true }); } catch (e) {}
  }
  window.addEventListener('keydown', function (event) {
    if ((event.code === 'KeyP' || event.key === 'p' || event.key === 'P') && state === 'play' && wasm && wasm.pixia_runtime_toggle_pause) {
      event.preventDefault();
      wasm.pixia_runtime_toggle_pause();
      uiSync();
      return;
    }
    if (!uiOverlayActive() || !ui.buttons.length) return;
    if (event.key === 'Tab' || event.key === 'ArrowDown' || event.key === 'ArrowRight') {
      event.preventDefault(); uiMoveFocus(1);
    } else if (event.key === 'ArrowUp' || event.key === 'ArrowLeft') {
      event.preventDefault(); uiMoveFocus(-1);
    } else if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      var button = ui.buttons[ui.focused];
      if (button) { var widget = uiFindWidgetByButton(button); if (widget) uiActivate(widget); }
    }
  });
  window.setInterval(function () {
    if (!uiOverlayActive() || typeof navigator === 'undefined' || typeof navigator.getGamepads !== 'function') return;
    var pads = [];
    try { pads = navigator.getGamepads() || []; } catch (e) { pads = []; }
    var pad = null;
    for (var i = 0; i < pads.length; i += 1) if (pads[i]) { pad = pads[i]; break; }
    if (!pad) return;
    var pressed = [];
    for (var b = 0; b < pad.buttons.length; b += 1) pressed.push(!!pad.buttons[b].pressed);
    function edge(idx) { return pressed[idx] && !ui.gamepadPrev[idx]; }
    if (edge(14) || edge(15) || edge(13)) uiMoveFocus(1);
    if (edge(12)) uiMoveFocus(-1);
    if (edge(0) && ui.buttons[ui.focused]) {
      var widget = uiFindWidgetByButton(ui.buttons[ui.focused]);
      if (widget) uiActivate(widget);
    }
    ui.gamepadPrev = pressed;
  }, 120);
  function goMenu() {
    try {
      loadEngine();
      renderer.setScene(0);
      readState();
      prev.set(current);
    } catch (e) {}
    state = 'start';
    touchSetVisible(false);
    root.setAttribute('data-started', 'false');
    root.setAttribute('data-goal', 'false');
    resetAudioPlayback();
    resetCamera();
    syncCamera(0);
    renderer.render(prev, current, 0, 0);
    ui.phase = 'menu';
    ui.settingsOpen = false;
    uiResetKey();
    uiSync();
    updateStats();
  }
  function clearScreens() { layer.innerHTML = ''; }
  var deferredInstall = null;
  var pwaInstallButton = null;
  function ensurePwaButton() {
    if (pwaInstallButton) return pwaInstallButton;
    pwaInstallButton = el('button', { class: 'pwa-install-btn', type: 'button', 'data-testid': 'pwa-install' }, INSTALL_SVG + '<span>' + tr().install + '</span>');
    pwaInstallButton.style.display = 'none';
    pwaInstallButton.addEventListener('click', function (event) {
      event.preventDefault();
      event.stopPropagation();
      if (!deferredInstall) return;
      var promptEvent = deferredInstall;
      deferredInstall = null;
      if (root) root.setAttribute('data-pwa-install-prompted', 'true');
      try {
        promptEvent.prompt();
        if (promptEvent.userChoice && promptEvent.userChoice.then) {
          promptEvent.userChoice.then(function () { pwaInstallButton.style.display = 'none'; });
        }
      } catch (e) {}
      pwaInstallButton.style.display = 'none';
    });
    root.appendChild(pwaInstallButton);
    return pwaInstallButton;
  }
  function updatePwaLabel() {
    if (pwaInstallButton) pwaInstallButton.innerHTML = INSTALL_SVG + '<span>' + tr().install + '</span>';
  }
  window.addEventListener('beforeinstallprompt', function (event) {
    event.preventDefault();
    deferredInstall = event;
    var btn = ensurePwaButton();
    btn.style.display = '';
    root.setAttribute('data-pwa-install-ready', 'true');
  });
  window.addEventListener('appinstalled', function () {
    deferredInstall = null;
    if (pwaInstallButton) pwaInstallButton.style.display = 'none';
    root.setAttribute('data-pwa-installed', 'true');
  });
  function renderStart() {
    clearScreens();
    var card = el('div', { class: 'screen-card' });
    card.appendChild(el('span', { class: 'logo' }, 'Pixia'));
    card.appendChild(el('h2', null, data.projectName || 'Pixia Game'));
    card.appendChild(el('p', null, tr().subtitle));
    card.appendChild(el('p', { class: 'audio-start-hint', 'data-testid': 'audio-start-hint' }, tr().startHint));
    var btn = el('button', { class: 'screen-btn', type: 'button', 'data-testid': 'runtime-start' }, PLAY_SVG + '<span>' + tr().start + '</span>');
    btn.addEventListener('click', startGame);
    card.appendChild(btn);
    card.appendChild(el('p', { class: 'screen-controls' }, tr().controls));
    var screen = el('div', { class: 'screen start-screen', 'data-testid': 'runtime-start-screen' });
    screen.appendChild(card);
    layer.appendChild(screen);
  }
  function renderWin() {
    clearScreens();
    var card = el('div', { class: 'screen-card win-card' });
    card.appendChild(el('span', { class: 'logo win-mark' }, SPARK_SVG + ' Pixia'));
    card.appendChild(el('h2', null, tr().winTitle));
    card.appendChild(el('p', null, tr().winSubtitle));
    var coins = wasm.pixia_runtime_variable_count() > 0 ? wasm.pixia_runtime_variable_value(0) : 0;
    card.appendChild(el('span', { class: 'win-coins', 'data-testid': 'runtime-win-coins' }, COIN_SVG + '<strong>' + bidiIsolate(formatNumber(Math.round(coins * 100) / 100)) + '</strong><span>' + tr().coins + '</span>'));
    var btn = el('button', { class: 'screen-btn', type: 'button', 'data-testid': 'runtime-replay' }, RESET_SVG + '<span>' + tr().replay + '</span>');
    btn.addEventListener('click', replay);
    card.appendChild(btn);
    var screen = el('div', { class: 'screen win-screen', 'data-testid': 'runtime-win' });
    screen.appendChild(card);
    layer.appendChild(screen);
  }
  function startGame() {
    if (state !== 'start') return;
    state = 'play';
    root.setAttribute('data-started', 'true');
    ui.phase = 'play';
    ui.settingsOpen = false;
    uiResetKey();
    storySignature = '';
    refreshStory();
    audioUnlock();
    touchSetVisible(true);
    var active = wasm && wasm.pixia_runtime_active_scene ? wasm.pixia_runtime_active_scene() : 0;
    if (renderer.sceneIndex !== active) renderer.setScene(active);
    readState();
    prev.set(current);
    syncAnimations();
    resetCamera();
    syncCamera(0);
    syncAudio();
    renderer.render(prev, current, 0, wasm.pixia_runtime_tick_count());
    uiSync();
    updateStats();
    startLoop();
  }
  function replay() {
    try {
      loadEngine();
      initScriptHost();
      renderer.setScene(0);
      readState();
      prev.set(current);
    } catch (e) { /* keep last state */ }
    state = 'play';
    ui.phase = 'play';
    ui.settingsOpen = false;
    root.setAttribute('data-goal', 'false');
    resetAudioPlayback();
    resetCamera();
    uiResetKey();
    storySignature = '';
    refreshStory();
    uiSync();
    touchSetVisible(true);
    startLoop();
    refreshStory();
  }
  function finishWin() {
    state = 'win';
    touchSetVisible(false);
    if (raf) { cancelAnimationFrame(raf); raf = 0; }
    audioStopMusic(0.35);
    uiSync();
    updateStats();
  }

  function frame(now) {
    if (state !== 'play') { raf = 0; return; }
    var frameStart = performance.now();
    var elapsed = Math.min(100, Math.max(0, now - lastTime));
    lastTime = now;
    accumulator += elapsed / 1000;
    var steps = 0;
    while (accumulator >= FIXED_DT && steps < 5) {
      prev.set(current);
      var camBefore = readCamera();
      if (camBefore) prevCam = camBefore;
      wasm.pixia_runtime_set_input(inputMask());
      if (wasm.pixia_runtime_set_input_p2) wasm.pixia_runtime_set_input_p2(inputMaskP2());
      wasm.pixia_runtime_step();
      var camAfter = readCamera();
      if (camAfter) curCam = camAfter;
      readState();
      accumulator -= FIXED_DT;
      steps += 1;
    }
    if (accumulator > FIXED_DT * 5) accumulator = 0;
    if (wasm.pixia_runtime_checkpoint_serial && state === 'play') {
      var serial = wasm.pixia_runtime_checkpoint_serial();
      if (serial > lastCheckpointSerial) {
        lastCheckpointSerial = serial;
        queueCheckpointAutosave();
      }
    }
    var sceneIdx = wasm.pixia_runtime_active_scene();
    if (sceneIdx !== lastScene) {
      lastScene = sceneIdx;
      renderer.setScene(sceneIdx);
      readState();
      prev.set(current);
      resetCamera();
      lastCoin = wasm.pixia_runtime_variable_count() > 0 ? wasm.pixia_runtime_variable_value(0) : 0;
    }
    var tick = wasm.pixia_runtime_tick_count();
    pumpScripts(tick);
    if (steps > 0 && wasm.pixia_runtime_variable_count() > 0) {
      var coins = wasm.pixia_runtime_variable_value(0);
      lastCoin = coins;
    }
    if (steps > 0 && bestVarIndex >= 0 && bestVarIndex < wasm.pixia_runtime_variable_count()) {
      var bestNow = wasm.pixia_runtime_variable_value(bestVarIndex);
      if (bestNow > lastBest + 0.001) {
        lastBest = bestNow;
        try { window.localStorage.setItem(bestKey, String(Math.floor(bestNow * 100) / 100)); } catch (e) { /* best effort */ }
      }
    }
    var alpha = Math.min(1, Math.max(0, accumulator / FIXED_DT));
    if (wasm.pixia_runtime_goal_reached() !== 0) {
      syncAnimations();
      syncCamera(1);
      syncAudio();
      renderer.render(prev, current, 1, tick);
      drawMinimap();
      finishWin();
      return;
    }
    syncAnimations();
    syncCamera(alpha);
    syncAudio();
    renderer.render(prev, current, alpha, tick);
    drawMinimap();
    if (now - ui.lastSync >= 100) {
      ui.lastSync = now;
      uiSync();
    }
    fpsFrames += 1;
    fpsElapsed += elapsed;
    frameWorkTotal += performance.now() - frameStart;
    if (now - statsLast >= 250) {
      fps = fpsElapsed > 0 ? (fpsFrames * 1000) / fpsElapsed : 0;
      frameMs = fpsFrames > 0 ? frameWorkTotal / fpsFrames : 0;
      fpsFrames = 0; fpsElapsed = 0; frameWorkTotal = 0; statsLast = now;
      updateStats();
    }
    raf = requestAnimationFrame(frame);
  }
  function startLoop() {
    if (raf) cancelAnimationFrame(raf);
    var freezeOnce = false;
    try { freezeOnce = new URLSearchParams(window.location.search).get('freeze') === '1'; } catch (e) {}
    if (freezeOnce) {
      state = 'play';
      renderer.render(prev, current, 0, wasm.pixia_runtime_tick_count());
      uiSync();
      updateStats();
      return;
    }
    lastTime = performance.now();
    statsLast = lastTime;
    accumulator = 0;
    fpsFrames = 0; fpsElapsed = 0; frameWorkTotal = 0;
    state = 'play';
    raf = requestAnimationFrame(frame);
  }

  async function boot() {
    try {
      var bytes = b64ToBytes(B.wasm);
      var instantiated = await WebAssembly.instantiate(bytes, {});
      wasm = instantiated.instance ? instantiated.instance.exports : instantiated.exports;
      if (wasm.pixia_abi_version() !== ABI) throw new Error('ABI mismatch');
      loadEngine();
      initScriptHost();
      var img = new Image();
      img.src = B.atlas;
      await new Promise(function (resolve, reject) {
        img.onload = resolve;
        img.onerror = reject;
      });
      var atlasCanvas = document.createElement('canvas');
      atlasCanvas.width = img.naturalWidth;
      atlasCanvas.height = img.naturalHeight;
      var actx = atlasCanvas.getContext('2d');
      actx.imageSmoothingEnabled = false;
      actx.drawImage(img, 0, 0);
      renderer = new GameRenderer(canvas, atlasCanvas);
      syncSize();
      renderer.setScene(0);
      readState();
      prev.set(current);
      syncAnimations();
      resetCamera();
      syncCamera(0);
      renderer.render(prev, current, 0, 0);
      var loading = document.getElementById('loading-screen');
      if (loading && loading.parentNode) loading.parentNode.removeChild(loading);
      state = 'start';
      root.setAttribute('data-export-ready', 'true');
      root.setAttribute('data-leaderboard-count', String(loadLeaderboard().length));
      root.setAttribute('data-mod-count', String(cachedMods().length));
      root.setAttribute('data-mod-error', 'false');
      root.setAttribute('data-dual-player', hasPlayer2 ? 'true' : 'false');
      root.setAttribute('data-started', 'false');
      root.setAttribute('data-renderer', renderer.kind);
      updateAudioDebug();
      updateHud();
      ui.phase = 'menu';
      uiResetKey();
      uiSync();
      uiLayout();
      ensurePwaButton();
      applyA11y();
      initTouchControls();
      updateStats();
    } catch (err) {
      var loadingEl = document.getElementById('loading-screen');
      if (loadingEl) {
        loadingEl.innerHTML = '<div class="screen-card"><div class="logo">Pixia</div><p>خطا در بارگذاری بازی / Game failed to load</p><p style="font-size:12px">' + String(err && err.message ? err.message : err) + '</p></div>';
      }
      root.setAttribute('data-export-error', 'true');
    }
  }
  boot();
})();
