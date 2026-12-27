// Loads the committed gzip-compressed WASM artifacts (docs/10 download budget).
// Raw .wasm copies stay in src/lib/wasm for Rust/Vitest tooling; the browser
// fetches .wasm.gz and inflates with the standard DecompressionStream API.

export async function fetchGzipBytes(url: string, label: string): Promise<ArrayBuffer> {
  const response = await fetch(url);
  if (!response.ok) {
    throw new Error(`${label} failed to load (${response.status})`);
  }
  const bytes = await response.arrayBuffer();
  const head = new Uint8Array(bytes, 0, Math.min(2, bytes.byteLength));
  // Some static hosts (and Vite preview) send `.gz` assets with
  // Content-Encoding: gzip, so the browser already inflated them. Only
  // gunzip when the raw bytes still carry the gzip magic header.
  if (head.length < 2 || head[0] !== 0x1f || head[1] !== 0x8b) {
    return bytes;
  }
  if (typeof DecompressionStream === 'undefined') {
    throw new Error(`${label} needs a browser with DecompressionStream support`);
  }
  const stream = new Response(bytes).body?.pipeThrough(new DecompressionStream('gzip'));
  if (!stream) throw new Error(`${label} could not open the gzip stream`);
  return new Response(stream).arrayBuffer();
}
