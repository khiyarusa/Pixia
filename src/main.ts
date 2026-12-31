import { mount } from 'svelte';
import App from './App.svelte';
import './app.css';

try {
  const q = new URLSearchParams(window.location.search).get('theme');
  if (q === 'light' || q === 'dark') document.documentElement.dataset.theme = q;
} catch { /* ignore */ }

try {
  const savedPalette = window.localStorage.getItem('pixia.cbPalette');
  if (savedPalette && ['default', 'protanopia', 'deuteranopia', 'tritanopia'].includes(savedPalette)) {
    document.documentElement.dataset.cbPalette = savedPalette;
  }
} catch {
  // Storage is optional.
}

const target = document.getElementById('app');
if (!target) {
  throw new Error('Pixia root element #app is missing');
}

mount(App, { target });
