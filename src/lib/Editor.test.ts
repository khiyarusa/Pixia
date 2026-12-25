import { describe, expect, it } from 'vitest';
import { render } from 'svelte/server';
import Editor from './Editor.svelte';

const noop = () => undefined;

describe('Editor shell (SSR markup)', () => {
  it('renders fa editor chrome with rail, status strip, inspector and creator corner', () => {
    const { body } = render(Editor, {
      props: { lang: 'fa', choice: 'template', onToggleLang: noop, onHome: noop },
    });
    expect(body).toContain('اجرا کن');
    expect(body).toContain('خروجی بگیر');
    expect(body).toContain('واگرد');
    expect(body).toContain('صحنه');
    expect(body).toContain('دارایی');
    expect(body).toContain('رفتار');
    expect(body).toContain('صدا');
    expect(body).toContain('دستیار');
    expect(body).toContain('پیش‌نویس');
    expect(body).toContain('ساختهٔ امین');
    expect(body).toContain('data-testid="inspector"');
    expect(body).toContain('data-testid="zoom-readout"');
    expect(body).not.toMatch(/[\u{1F300}-\u{1FAFF}\u{2600}-\u{27BF}]/u);
  });

  it('renders en editor chrome', () => {
    const { body } = render(Editor, {
      props: { lang: 'en', choice: 'empty', onToggleLang: noop, onHome: noop },
    });
    expect(body).toContain('Play');
    expect(body).toContain('Export');
    expect(body).toContain('Scene');
    expect(body).toContain('Assets');
    expect(body).toContain('Behaviour');
    expect(body).toContain('Sound');
    expect(body).toContain('Assistant');
    expect(body).toContain('Draft');
    expect(body).toContain('ساختهٔ امین');
  });
});
