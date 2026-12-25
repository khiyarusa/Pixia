import { describe, expect, it } from 'vitest';
import { render } from 'svelte/server';
import Home from './Home.svelte';

const noop = () => undefined;

describe('Home screen (SSR markup)', () => {
  it('renders the fa home with 3 choices, SVG icons and creator corner', () => {
    const { body } = render(Home, {
      props: { lang: 'fa', onToggleLang: noop },
    });
    expect(body).toContain('بازی‌تو بساز');
    expect(body).toContain('ساختهٔ امین');
    expect(body).toContain('پلتفرمر کوچولو');
    expect(body).toContain('ادامهٔ بازی قبلی');
    expect(body).toContain('بازی خالی');
    expect(body.match(/data-choice=/g)?.length).toBe(3);
    expect(body.match(/<svg/g)?.length ?? 0).toBeGreaterThanOrEqual(4);
    expect(body).not.toMatch(/[\u{1F300}-\u{1FAFF}\u{2600}-\u{27BF}]/u);
  });

  it('renders the en home copy', () => {
    const { body } = render(Home, {
      props: { lang: 'en', onToggleLang: noop },
    });
    expect(body).toContain('Build your game');
    expect(body).toContain('Tiny Platformer');
    expect(body).toContain('Continue last game');
    expect(body).toContain('Empty game');
    expect(body).toContain('ساختهٔ امین');
  });
});
