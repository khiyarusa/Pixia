// WAV parsing helpers for real waveforms in the sound library / synth panel.
// UI-only display math; audio synthesis itself lives in Rust (pixia-audio).

export interface WavPeaks {
  sampleRate: number;
  channels: number;
  frames: number;
  peaks: number[];
}

function readAscii(view: DataView, offset: number, length: number): string {
  let out = '';
  for (let i = 0; i < length; i += 1) out += String.fromCharCode(view.getUint8(offset + i));
  return out;
}

/** Finds the PCM `data` chunk (handles extra chunks before it). */
export function wavDataRange(bytes: Uint8Array): { offset: number; length: number } | null {
  if (bytes.length < 44) return null;
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  if (readAscii(view, 0, 4) !== 'RIFF' || readAscii(view, 8, 4) !== 'WAVE') return null;
  let cursor = 12;
  while (cursor + 8 <= bytes.length) {
    const id = readAscii(view, cursor, 4);
    const size = view.getUint32(cursor + 4, true);
    const body = cursor + 8;
    if (id === 'data') {
      return { offset: body, length: Math.min(size, bytes.length - body) };
    }
    cursor = body + size + (size % 2);
  }
  return null;
}

/** Computes normalized waveform peaks (0..1) for a 16-bit PCM WAV buffer. */
export function wavPeaks(bytes: Uint8Array, bars = 64): WavPeaks {
  const empty: WavPeaks = { sampleRate: 0, channels: 0, frames: 0, peaks: [] };
  if (bytes.length < 44) return empty;
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  if (readAscii(view, 0, 4) !== 'RIFF' || readAscii(view, 8, 4) !== 'WAVE') return empty;
  const channels = view.getUint16(22, true);
  const sampleRate = view.getUint32(24, true);
  const bits = view.getUint16(34, true);
  const range = wavDataRange(bytes);
  if (!range || channels === 0 || bits !== 16) return empty;
  const frames = Math.floor(range.length / (2 * channels));
  if (frames === 0) return empty;
  const count = Math.max(1, Math.min(256, Math.floor(bars)));
  const peaks: number[] = new Array(count).fill(0);
  const framesPerBar = Math.max(1, Math.ceil(frames / count));
  let cursor = range.offset;
  for (let frame = 0; frame < frames; frame += 1) {
    let peak = 0;
    for (let ch = 0; ch < channels; ch += 1) {
      const sample = view.getInt16(cursor, true);
      cursor += 2;
      peak = Math.max(peak, Math.abs(sample) / 32768);
    }
    const bar = Math.min(count - 1, Math.floor(frame / framesPerBar));
    if (peak > (peaks[bar] ?? 0)) peaks[bar] = peak;
  }
  return { sampleRate, channels, frames, peaks };
}

/** Draws waveform bars onto a 2D canvas (DPR-aware, deterministic). */
export function drawWaveform(canvas: HTMLCanvasElement, peaks: number[]): void {
  const width = Math.max(1, canvas.clientWidth || 260);
  const height = Math.max(1, canvas.clientHeight || 54);
  const dpr = Math.min(2, (typeof window !== 'undefined' && window.devicePixelRatio) || 1);
  if (canvas.width !== Math.round(width * dpr) || canvas.height !== Math.round(height * dpr)) {
    canvas.width = Math.round(width * dpr);
    canvas.height = Math.round(height * dpr);
  }
  const ctx = canvas.getContext('2d');
  if (!ctx) return;
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.clearRect(0, 0, width, height);
  ctx.fillStyle = 'rgba(95, 208, 255, 0.10)';
  ctx.fillRect(0, 0, width, height);
  ctx.strokeStyle = 'rgba(143, 227, 255, 0.55)';
  ctx.lineWidth = 1;
  ctx.beginPath();
  ctx.moveTo(0, height / 2);
  ctx.lineTo(width, height / 2);
  ctx.stroke();
  if (peaks.length === 0) return;
  const gap = peaks.length > 96 ? 0.6 : 1.4;
  const barWidth = Math.max(1, width / peaks.length - gap);
  ctx.fillStyle = '#7fe0ff';
  for (let i = 0; i < peaks.length; i += 1) {
    const value = Math.max(0.02, Math.min(1, peaks[i] ?? 0));
    const barHeight = Math.max(2, value * (height - 6));
    const x = (i / peaks.length) * width;
    ctx.fillRect(x, (height - barHeight) / 2, barWidth, barHeight);
  }
}
