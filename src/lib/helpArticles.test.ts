import { describe, expect, it } from 'vitest';
import { HELP_ARTICLES, searchHelp } from './helpArticles';

describe('offline help', () => {
  it('search fa finds the jump/coyote article', () => {
    const results = searchHelp('کویوتی', 'fa');
    expect(results.some((article) => article.id === 'jump-coyote')).toBe(true);
  });
  it('search en finds jump and export articles', () => {
    expect(searchHelp('jump', 'en').some((a) => a.id === 'jump-coyote')).toBe(true);
    expect(searchHelp('export', 'en').some((a) => a.id === 'export-html5')).toBe(true);
  });
  it('every article has fa/en title, body and keywords', () => {
    for (const article of HELP_ARTICLES) {
      expect(article.titleFa.length).toBeGreaterThan(2);
      expect(article.titleEn.length).toBeGreaterThan(2);
      expect(article.bodyFa.length).toBeGreaterThan(10);
      expect(article.bodyEn.length).toBeGreaterThan(10);
      expect(article.keywordsFa.length).toBeGreaterThan(0);
      expect(article.keywordsEn.length).toBeGreaterThan(0);
    }
  });
});
