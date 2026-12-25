import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { CHOICES, COPY, isLang, toPersianDigits } from './i18n';

const EMOJI = /[\u{1F300}-\u{1FAFF}\u{2600}-\u{27BF}\u{FE0F}]/u;

describe('i18n copy', () => {
  it('has all three primary choices in both languages', () => {
    expect(CHOICES).toEqual(['template', 'continue', 'empty']);
    for (const lang of ['fa', 'en'] as const) {
      expect(Object.keys(COPY[lang].choices).sort()).toEqual([...CHOICES].sort());
    }
  });

  it('keeps fa and en copy structurally in sync and free of emoji', () => {
    const fa = COPY.fa;
    const en = COPY.en;
    expect(Object.keys(fa).sort()).toEqual(Object.keys(en).sort());
    expect(Object.keys(fa.choices).sort()).toEqual(Object.keys(en.choices).sort());
    for (const id of CHOICES) {
      expect(Object.keys(fa.choices[id]).sort()).toEqual(Object.keys(en.choices[id]).sort());
      expect(Object.keys(fa.toast).sort()).toEqual(Object.keys(en.toast).sort());
      for (const text of Object.values(fa.choices[id])) {
        expect(text.trim().length).toBeGreaterThan(0);
        expect(EMOJI.test(text)).toBe(false);
      }
      for (const text of Object.values(en.choices[id])) {
        expect(text.trim().length).toBeGreaterThan(0);
        expect(EMOJI.test(text)).toBe(false);
      }
    }
  });

  it('keeps the locked creator corner in Persian', () => {
    expect(COPY.fa.creator).toBe('ساختهٔ امین');
    expect(COPY.en.creator).toBe('ساختهٔ امین');
  });

  it('formats Persian digits for UI prose', () => {
    expect(toPersianDigits(1280)).toBe('۱۲۸۰');
    expect(toPersianDigits('Pixia 2')).toBe('Pixia ۲');
  });

  it('validates language tags', () => {
    expect(isLang('fa')).toBe(true);
    expect(isLang('en')).toBe(true);
    expect(isLang('de')).toBe(false);
    expect(isLang(null)).toBe(false);
  });
});

describe('design tokens', () => {
  it('matches docs/02 exact colour and motion tokens', () => {
    const css = readFileSync(join(process.cwd(), 'src/app.css'), 'utf8');
    for (const [token, value] of [
      ['--bg', '#14161d'],
      ['--surface', '#1d2029'],
      ['--surface-2', '#262a36'],
      ['--border', '#343947'],
      ['--text', '#f2f3f7'],
      ['--muted', '#a6abc0'],
      ['--accent', '#ffb020'],
      ['--accent-ink', '#1a1405'],
      ['--good', '#3ecf6e'],
      ['--bad', '#ff5d5d'],
      ['--info', '#4da3ff'],
      ['--ai', '#b78cff'],
    ] as const) {
      expect(css).toMatch(new RegExp(`${token}:\\s*${value};`));
    }
  });
});
