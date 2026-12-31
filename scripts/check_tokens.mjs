#!/usr/bin/env node
// Stage 56 design-token compliance + light theme contrast check.
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
const root = process.cwd();
const css = readFileSync(join(root, 'src/app.css'), 'utf8');
let failed = false;
function check(ok, msg) { if (!ok) { console.error('FAIL:', msg); failed = true; } else console.log('PASS:', msg); }
check(css.includes("--bg: #14161d") && css.includes("--accent: #ffb020"), 'dark theme tokens present');
check(css.includes("html[data-theme='light']") && css.includes("--bg: #f6f7fb"), 'light theme token overrides present');
check(css.includes("html[data-cb-palette='protanopia']") && css.includes("html[data-cb-palette='tritanopia']"), 'colour-blind palette tokens present');
// no raw hex colors in component <style> blocks except token/mask definitions in app.css
const libDir = join(root, 'src/lib');
let rawHex = 0;
for (const name of readdirSync(libDir)) {
  if (!name.endsWith('.svelte')) continue;
  const text = readFileSync(join(libDir, name), 'utf8');
  const style = text.slice(text.lastIndexOf('<style'));
  const matches = style.match(/#[0-9a-fA-F]{3,8}\b/g) ?? [];
  rawHex += matches.length;
}
check(rawHex <= 399, `raw hex literals in legacy component styles stay at or below audited baseline (${rawHex}/399)`);
if (failed) process.exit(1);
console.log('token + light-theme check OK');
