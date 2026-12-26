// Canvas renderer: WebGL2 batched renderer first, Canvas2D fallback second.
// Rendering is GPU/DOM-bound UI glue (docs/01); project truth stays in Rust.
import type { CameraState } from './viewport';
import { worldToScreen } from './viewport';

export type RendererKind = 'webgl2' | 'canvas2d';

export interface WorldRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface RenderSprite {
  url: string;
  x: number;
  y: number;
  width: number;
  height: number;
  rotation?: number; // degrees
  opacity?: number;
  tint?: string; // #rrggbb
  /** Normalized source crop (sprite-sheet frame); defaults to the full image. */
  cropX?: number;
  cropY?: number;
  cropW?: number;
  cropH?: number;
}

export interface RenderOverlayFill {
  rect: WorldRect;
  color: string; // #rrggbb
  alpha: number;
}

export interface RenderOverlayLine {
  x1: number;
  y1: number;
  x2: number;
  y2: number;
  color: string;
  alpha: number;
}

export interface SceneViewState {
  camera: CameraState;
  gridVisible: boolean;
  sceneWidth: number;
  sceneHeight: number;
  images: ReadonlyMap<string, HTMLImageElement>;
  tiles: RenderSprite[];
  foregroundTiles?: RenderSprite[];
  sprites: RenderSprite[];
  overlayFills: RenderOverlayFill[];
  overlayLines: RenderOverlayLine[];
  dirtyWorld: WorldRect | null;
}

const LINE_FLOATS = 6; // x, y, r, g, b, a
const TEX_FLOATS = 8; // x, y, u, v, r, g, b, a
const MAX_LINE_VERTICES = 2048;
const MAX_FILL_VERTICES = 32768;
const MAX_TEX_VERTICES = 24000;

const BACKGROUND: readonly [number, number, number, number] = [20 / 255, 22 / 255, 29 / 255, 1];
const SHADOW: readonly [number, number, number, number] = [0, 0, 0, 0.35];
const PAGE: readonly [number, number, number, number] = [25 / 255, 28 / 255, 38 / 255, 1];
const GRID_MINOR: readonly [number, number, number, number] = [52 / 255, 57 / 255, 72 / 255, 0.72];
const GRID_MAJOR: readonly [number, number, number, number] = [72 / 255, 80 / 255, 100 / 255, 0.9];
const BORDER: readonly [number, number, number, number] = [92 / 255, 102 / 255, 126 / 255, 1];
const ORIGIN_X: readonly [number, number, number, number] = [77 / 255, 163 / 255, 1, 0.95];
const ORIGIN_Y: readonly [number, number, number, number] = [1, 176 / 255, 32 / 255, 0.95];

const GRID_SIZE = 32;
const MAJOR_EVERY = 4;

interface LineBatch {
  data: Float32Array;
  count: number;
}

function createLineBatch(): LineBatch {
  return { data: new Float32Array(MAX_LINE_VERTICES * LINE_FLOATS), count: 0 };
}

function pushLineVertex(
  batch: LineBatch,
  x: number,
  y: number,
  color: readonly [number, number, number, number],
): void {
  if (batch.count >= MAX_LINE_VERTICES) return;
  const o = batch.count * LINE_FLOATS;
  batch.data[o] = x;
  batch.data[o + 1] = y;
  batch.data[o + 2] = color[0];
  batch.data[o + 3] = color[1];
  batch.data[o + 4] = color[2];
  batch.data[o + 5] = color[3];
  batch.count += 1;
}

function pushLine(
  batch: LineBatch,
  x1: number,
  y1: number,
  x2: number,
  y2: number,
  color: readonly [number, number, number, number],
): void {
  pushLineVertex(batch, x1, y1, color);
  pushLineVertex(batch, x2, y2, color);
}

function parseColor(value: string): [number, number, number] {
  if (value.length === 7 && value.startsWith('#')) {
    const r = Number.parseInt(value.slice(1, 3), 16);
    const g = Number.parseInt(value.slice(3, 5), 16);
    const b = Number.parseInt(value.slice(5, 7), 16);
    if (Number.isFinite(r) && Number.isFinite(g) && Number.isFinite(b)) {
      return [r / 255, g / 255, b / 255];
    }
  }
  return [1, 1, 1];
}

export class SceneRenderer {
  readonly kind: RendererKind;
  private readonly canvas: HTMLCanvasElement;
  private readonly gl: WebGL2RenderingContext | null = null;
  private readonly ctx2d: CanvasRenderingContext2D | null = null;

  private lineProgram: WebGLProgram | null = null;
  private fillProgram: WebGLProgram | null = null;
  private textureProgram: WebGLProgram | null = null;
  private fillColorLocation: WebGLUniformLocation | null = null;
  private textureSamplerLocation: WebGLUniformLocation | null = null;

  private lineVao: WebGLVertexArrayObject | null = null;
  private lineBuffer: WebGLBuffer | null = null;
  private fillVao: WebGLVertexArrayObject | null = null;
  private fillBuffer: WebGLBuffer | null = null;
  private overlayVao: WebGLVertexArrayObject | null = null;
  private overlayBuffer: WebGLBuffer | null = null;
  private texVao: WebGLVertexArrayObject | null = null;
  private texBuffer: WebGLBuffer | null = null;

  private readonly lineBatch = createLineBatch();
  private readonly overlayLineBatch = createLineBatch();
  private readonly fillRectData = new Float32Array(12);
  private readonly overlayData = new Float32Array(MAX_FILL_VERTICES * LINE_FLOATS);
  private readonly texData = new Float32Array(MAX_TEX_VERTICES * TEX_FLOATS);
  private readonly textures = new Map<string, WebGLTexture>();

  private cssWidth = 1;
  private cssHeight = 1;
  private dpr = 1;
  private destroyed = false;

  constructor(canvas: HTMLCanvasElement, forceCanvas2d: boolean) {
    this.canvas = canvas;
    if (!forceCanvas2d) {
      const gl = canvas.getContext('webgl2', {
        antialias: false,
        alpha: false,
        depth: false,
        stencil: false,
        powerPreference: 'low-power',
        preserveDrawingBuffer: true,
      });
      if (gl && this.initWebGL(gl)) {
        this.gl = gl;
        this.kind = 'webgl2';
        return;
      }
    }
    const ctx = canvas.getContext('2d');
    if (!ctx) {
      throw new Error('No WebGL2 or Canvas2D context available');
    }
    this.ctx2d = ctx;
    this.kind = 'canvas2d';
  }

  private initWebGL(gl: WebGL2RenderingContext): boolean {
    const lineVs = `#version 300 es
      in vec2 a_position; in vec4 a_color; out vec4 v_color;
      void main(){ gl_Position = vec4(a_position, 0.0, 1.0); v_color = a_color; }`;
    const lineFs = `#version 300 es
      precision mediump float; in vec4 v_color; out vec4 o;
      void main(){ o = v_color; }`;
    const fillVs = `#version 300 es
      in vec2 a_position;
      void main(){ gl_Position = vec4(a_position, 0.0, 1.0); }`;
    const fillFs = `#version 300 es
      precision mediump float; uniform vec4 u_color; out vec4 o;
      void main(){ o = u_color; }`;
    const texVs = `#version 300 es
      in vec2 a_position; in vec2 a_uv; in vec4 a_color;
      out vec2 v_uv; out vec4 v_color;
      void main(){ gl_Position = vec4(a_position, 0.0, 1.0); v_uv = a_uv; v_color = a_color; }`;
    const texFs = `#version 300 es
      precision mediump float; uniform sampler2D u_texture;
      in vec2 v_uv; in vec4 v_color; out vec4 o;
      void main(){ o = texture(u_texture, v_uv) * v_color; }`;

    const compile = (type: number, source: string): WebGLShader | null => {
      const shader = gl.createShader(type);
      if (!shader) return null;
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) {
        gl.deleteShader(shader);
        return null;
      }
      return shader;
    };
    const link = (vsSource: string, fsSource: string, attribs: string[]): WebGLProgram | null => {
      const vs = compile(gl.VERTEX_SHADER, vsSource);
      const fs = compile(gl.FRAGMENT_SHADER, fsSource);
      if (!vs || !fs) {
        if (vs) gl.deleteShader(vs);
        if (fs) gl.deleteShader(fs);
        return null;
      }
      const program = gl.createProgram();
      if (!program) {
        gl.deleteShader(vs);
        gl.deleteShader(fs);
        return null;
      }
      gl.attachShader(program, vs);
      gl.attachShader(program, fs);
      attribs.forEach((name, index) => gl.bindAttribLocation(program, index, name));
      gl.linkProgram(program);
      gl.deleteShader(vs);
      gl.deleteShader(fs);
      if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
        gl.deleteProgram(program);
        return null;
      }
      return program;
    };

    const lineProgram = link(lineVs, lineFs, ['a_position', 'a_color']);
    const fillProgram = link(fillVs, fillFs, ['a_position']);
    const textureProgram = link(texVs, texFs, ['a_position', 'a_uv', 'a_color']);
    if (!lineProgram || !fillProgram || !textureProgram) {
      return false;
    }

    const setupVao = (
      floatsPerVertex: number,
      byteLength: number,
      withColor: boolean,
    ) => {
      const vao = gl.createVertexArray();
      const buffer = gl.createBuffer();
      if (!vao || !buffer) return null;
      gl.bindVertexArray(vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
      gl.bufferData(gl.ARRAY_BUFFER, byteLength, gl.DYNAMIC_DRAW);
      const strideBytes = floatsPerVertex * 4;
      gl.enableVertexAttribArray(0);
      gl.vertexAttribPointer(0, 2, gl.FLOAT, false, strideBytes, 0);
      if (withColor) {
        gl.enableVertexAttribArray(1);
        gl.vertexAttribPointer(1, 4, gl.FLOAT, false, strideBytes, 2 * 4);
      }
      gl.bindVertexArray(null);
      return { vao, buffer };
    };

    const line = setupVao(LINE_FLOATS, this.lineBatch.data.byteLength, true);
    const fill = setupVao(2, this.fillRectData.byteLength, false);
    const overlay = setupVao(LINE_FLOATS, this.overlayData.byteLength, true);
    if (!line || !fill || !overlay) return false;
    this.lineVao = line.vao;
    this.lineBuffer = line.buffer;
    this.fillVao = fill.vao;
    this.fillBuffer = fill.buffer;
    this.overlayVao = overlay.vao;
    this.overlayBuffer = overlay.buffer;

    // Texture VAO: pos(2) + uv(2) + color(4) = 8 floats.
    this.texVao = gl.createVertexArray();
    this.texBuffer = gl.createBuffer();
    if (!this.texVao || !this.texBuffer) return false;
    gl.bindVertexArray(this.texVao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.texBuffer);
    gl.bufferData(gl.ARRAY_BUFFER, this.texData.byteLength, gl.DYNAMIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, TEX_FLOATS * 4, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 2, gl.FLOAT, false, TEX_FLOATS * 4, 2 * 4);
    gl.enableVertexAttribArray(2);
    gl.vertexAttribPointer(2, 4, gl.FLOAT, false, TEX_FLOATS * 4, 4 * 4);
    gl.bindVertexArray(null);

    this.lineProgram = lineProgram;
    this.fillProgram = fillProgram;
    this.textureProgram = textureProgram;
    this.fillColorLocation = gl.getUniformLocation(fillProgram, 'u_color');
    this.textureSamplerLocation = gl.getUniformLocation(textureProgram, 'u_texture');
    gl.disable(gl.DEPTH_TEST);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
    return true;
  }

  resize(cssWidth: number, cssHeight: number, dpr: number): void {
    const ratio = Math.min(2, Math.max(1, dpr));
    const width = Math.max(1, Math.round(cssWidth * ratio));
    const height = Math.max(1, Math.round(cssHeight * ratio));
    this.cssWidth = Math.max(1, cssWidth);
    this.cssHeight = Math.max(1, cssHeight);
    this.dpr = ratio;
    if (this.canvas.width !== width || this.canvas.height !== height) {
      this.canvas.width = width;
      this.canvas.height = height;
    }
    if (this.gl) {
      this.gl.viewport(0, 0, width, height);
    }
  }

  private toClipX(x: number): number {
    return (x / this.cssWidth) * 2 - 1;
  }

  private toClipY(y: number): number {
    return 1 - (y / this.cssHeight) * 2;
  }

  render(state: SceneViewState): void {
    if (this.destroyed) return;
    const { camera, gridVisible, sceneWidth, sceneHeight } = state;
    const width = this.cssWidth;
    const height = this.cssHeight;

    const topLeft = worldToScreen(camera, width, height, sceneWidth, sceneHeight, 0, 0);
    const bottomRight = worldToScreen(
      camera,
      width,
      height,
      sceneWidth,
      sceneHeight,
      sceneWidth,
      sceneHeight,
    );
    const pageX1 = topLeft.x;
    const pageY1 = topLeft.y;
    const pageX2 = bottomRight.x;
    const pageY2 = bottomRight.y;

    // Grid + border + origin line batch (CSS pixel coordinates).
    const batch = this.lineBatch;
    batch.count = 0;
    if (gridVisible) {
      for (let x = 0, i = 0; x <= sceneWidth; x += GRID_SIZE, i += 1) {
        const color = i % MAJOR_EVERY === 0 ? GRID_MAJOR : GRID_MINOR;
        const p = worldToScreen(camera, width, height, sceneWidth, sceneHeight, x, 0);
        const q = worldToScreen(camera, width, height, sceneWidth, sceneHeight, x, sceneHeight);
        pushLine(batch, p.x, p.y, q.x, q.y, color);
      }
      for (let y = 0, i = 0; y <= sceneHeight; y += GRID_SIZE, i += 1) {
        const color = i % MAJOR_EVERY === 0 ? GRID_MAJOR : GRID_MINOR;
        const p = worldToScreen(camera, width, height, sceneWidth, sceneHeight, 0, y);
        const q = worldToScreen(camera, width, height, sceneWidth, sceneHeight, sceneWidth, y);
        pushLine(batch, p.x, p.y, q.x, q.y, color);
      }
    }
    pushLine(batch, pageX1, pageY1, pageX2, pageY1, BORDER);
    pushLine(batch, pageX2, pageY1, pageX2, pageY2, BORDER);
    pushLine(batch, pageX2, pageY2, pageX1, pageY2, BORDER);
    pushLine(batch, pageX1, pageY2, pageX1, pageY1, BORDER);
    const axisWorld = 46 / camera.zoom;
    const origin = worldToScreen(camera, width, height, sceneWidth, sceneHeight, 0, 0);
    const axisXEnd = worldToScreen(
      camera,
      width,
      height,
      sceneWidth,
      sceneHeight,
      0,
      Math.min(sceneHeight, axisWorld),
    );
    const axisYEnd = worldToScreen(
      camera,
      width,
      height,
      sceneWidth,
      sceneHeight,
      Math.min(sceneWidth, axisWorld),
      0,
    );
    pushLine(batch, origin.x, origin.y, axisYEnd.x, axisYEnd.y, ORIGIN_X);
    pushLine(batch, origin.x, origin.y, axisXEnd.x, axisXEnd.y, ORIGIN_Y);

    // Overlay line batch (selection handles, rotation stem, etc.) in CSS pixels.
    const overlayLines = this.overlayLineBatch;
    overlayLines.count = 0;
    for (const line of state.overlayLines) {
      const a = worldToScreen(camera, width, height, sceneWidth, sceneHeight, line.x1, line.y1);
      const b = worldToScreen(camera, width, height, sceneWidth, sceneHeight, line.x2, line.y2);
      const rgb = parseColor(line.color);
      pushLine(overlayLines, a.x, a.y, b.x, b.y, [rgb[0], rgb[1], rgb[2], line.alpha]);
    }

    // Overlay fill batch (colored triangles) in CSS pixels.
    let overlayVertexCount = 0;
    const pushOverlayQuad = (
      x1: number,
      y1: number,
      x2: number,
      y2: number,
      color: string,
      alpha: number,
    ): void => {
      if (overlayVertexCount + 6 > MAX_FILL_VERTICES) return;
      const rgb = parseColor(color);
      const corners: Array<[number, number]> = [
        [x1, y1],
        [x2, y1],
        [x1, y2],
        [x2, y1],
        [x2, y2],
        [x1, y2],
      ];
      for (const [cx, cy] of corners) {
        const o = overlayVertexCount * LINE_FLOATS;
        this.overlayData[o] = cx;
        this.overlayData[o + 1] = cy;
        this.overlayData[o + 2] = rgb[0];
        this.overlayData[o + 3] = rgb[1];
        this.overlayData[o + 4] = rgb[2];
        this.overlayData[o + 5] = alpha;
        overlayVertexCount += 1;
      }
    };
    for (const fill of state.overlayFills) {
      const a = worldToScreen(
        camera,
        width,
        height,
        sceneWidth,
        sceneHeight,
        fill.rect.x,
        fill.rect.y,
      );
      const b = worldToScreen(
        camera,
        width,
        height,
        sceneWidth,
        sceneHeight,
        fill.rect.x + fill.rect.width,
        fill.rect.y + fill.rect.height,
      );
      pushOverlayQuad(a.x, a.y, b.x, b.y, fill.color, fill.alpha);
    }

    const dirty = state.dirtyWorld
      ? (() => {
          const a = worldToScreen(
            camera,
            width,
            height,
            sceneWidth,
            sceneHeight,
            state.dirtyWorld.x,
            state.dirtyWorld.y,
          );
          const b = worldToScreen(
            camera,
            width,
            height,
            sceneWidth,
            sceneHeight,
            state.dirtyWorld.x + state.dirtyWorld.width,
            state.dirtyWorld.y + state.dirtyWorld.height,
          );
          return {
            x: Math.floor(Math.min(a.x, b.x)) - 3,
            y: Math.floor(Math.min(a.y, b.y)) - 3,
            width: Math.ceil(Math.abs(b.x - a.x)) + 6,
            height: Math.ceil(Math.abs(b.y - a.y)) + 6,
          };
        })()
      : null;

    if (this.gl) {
      this.renderWebGL(state, pageX1, pageY1, pageX2, pageY2, overlayVertexCount, dirty);
    } else {
      this.renderCanvas2D(state, pageX1, pageY1, pageX2, pageY2, overlayVertexCount, dirty);
    }
  }

  private uploadLines(gl: WebGL2RenderingContext, batch: LineBatch): void {
    const data = batch.data;
    for (let i = 0; i < batch.count; i += 1) {
      const o = i * LINE_FLOATS;
      data[o] = this.toClipX(data[o] ?? 0);
      data[o + 1] = this.toClipY(data[o + 1] ?? 0);
    }
    gl.bindVertexArray(this.lineVao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.lineBuffer);
    gl.bufferSubData(
      gl.ARRAY_BUFFER,
      0,
      data.subarray(0, batch.count * LINE_FLOATS),
    );
  }

  private fillRect(
    gl: WebGL2RenderingContext,
    x1: number,
    y1: number,
    x2: number,
    y2: number,
    color: readonly [number, number, number, number],
  ): void {
    const l = this.toClipX(x1);
    const r = this.toClipX(x2);
    const t = this.toClipY(y1);
    const b = this.toClipY(y2);
    const data = this.fillRectData;
    data[0] = l;
    data[1] = t;
    data[2] = r;
    data[3] = t;
    data[4] = l;
    data[5] = b;
    data[6] = r;
    data[7] = t;
    data[8] = r;
    data[9] = b;
    data[10] = l;
    data[11] = b;
    gl.bindVertexArray(this.fillVao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.fillBuffer);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, data);
    gl.uniform4f(this.fillColorLocation, color[0], color[1], color[2], color[3]);
    gl.drawArrays(gl.TRIANGLES, 0, 6);
  }

  private textureFor(
    gl: WebGL2RenderingContext,
    url: string,
    image: HTMLImageElement,
  ): WebGLTexture | null {
    const existing = this.textures.get(url);
    if (existing) return existing;
    const texture = gl.createTexture();
    if (!texture) return null;
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texImage2D(
      gl.TEXTURE_2D,
      0,
      gl.RGBA,
      gl.RGBA,
      gl.UNSIGNED_BYTE,
      image,
    );
    this.textures.set(url, texture);
    return texture;
  }

  private drawSpritesWebGL(
    gl: WebGL2RenderingContext,
    items: RenderSprite[],
    images: ReadonlyMap<string, HTMLImageElement>,
    state: SceneViewState,
  ): void {
    if (items.length === 0) return;
    const groups = new Map<string, RenderSprite[]>();
    for (const item of items) {
      const group = groups.get(item.url);
      if (group) group.push(item);
      else groups.set(item.url, [item]);
    }
    const textureProgram = this.textureProgram;
    if (!textureProgram) return;
    gl.useProgram(textureProgram);
    gl.uniform1i(this.textureSamplerLocation, 0);
    gl.activeTexture(gl.TEXTURE0);

    for (const [url, group] of groups) {
      const image = images.get(url);
      if (!image) continue;
      const texture = this.textureFor(gl, url, image);
      if (!texture) continue;
      let vertexCount = 0;
      for (const item of group) {
        if (vertexCount + 6 > MAX_TEX_VERTICES) break;
        const cx = item.x + item.width / 2;
        const cy = item.y + item.height / 2;
        const angle = ((item.rotation ?? 0) * Math.PI) / 180;
        const cos = Math.cos(angle);
        const sin = Math.sin(angle);
        const u0 = item.cropX ?? 0;
        const v0 = item.cropY ?? 0;
        const u1 = u0 + (item.cropW ?? 1);
        const v1 = v0 + (item.cropH ?? 1);
        const corners: Array<[number, number, number, number]> = [
          [item.x, item.y, u0, v0],
          [item.x + item.width, item.y, u1, v0],
          [item.x, item.y + item.height, u0, v1],
          [item.x + item.width, item.y, u1, v0],
          [item.x + item.width, item.y + item.height, u1, v1],
          [item.x, item.y + item.height, u0, v1],
        ];
        const tint = parseColor(item.tint ?? '#ffffff');
        const opacity = item.opacity ?? 1;
        for (const [wx, wy, u, v] of corners) {
          const dx = wx - cx;
          const dy = wy - cy;
          const rx = cx + dx * cos - dy * sin;
          const ry = cy + dx * sin + dy * cos;
          const s = worldToScreen(
            state.camera,
            this.cssWidth,
            this.cssHeight,
            state.sceneWidth,
            state.sceneHeight,
            rx,
            ry,
          );
          const o = vertexCount * TEX_FLOATS;
          this.texData[o] = this.toClipX(s.x);
          this.texData[o + 1] = this.toClipY(s.y);
          this.texData[o + 2] = u;
          this.texData[o + 3] = v;
          this.texData[o + 4] = tint[0];
          this.texData[o + 5] = tint[1];
          this.texData[o + 6] = tint[2];
          this.texData[o + 7] = opacity;
          vertexCount += 1;
        }
      }
      if (vertexCount === 0) continue;
      gl.bindVertexArray(this.texVao);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.texBuffer);
      gl.bufferSubData(
        gl.ARRAY_BUFFER,
        0,
        this.texData.subarray(0, vertexCount * TEX_FLOATS),
      );
      gl.bindTexture(gl.TEXTURE_2D, texture);
      gl.drawArrays(gl.TRIANGLES, 0, vertexCount);
    }
    gl.bindVertexArray(null);
  }

  private renderWebGL(
    state: SceneViewState,
    pageX1: number,
    pageY1: number,
    pageX2: number,
    pageY2: number,
    overlayVertexCount: number,
    dirty: { x: number; y: number; width: number; height: number } | null,
  ): void {
    const gl = this.gl;
    const fillProgram = this.fillProgram;
    if (!gl || !fillProgram) return;

    const deviceW = this.canvas.width;
    const deviceH = this.canvas.height;
    gl.viewport(0, 0, deviceW, deviceH);
    if (dirty) {
      gl.enable(gl.SCISSOR_TEST);
      const sx = Math.max(0, Math.floor(dirty.x * this.dpr));
      const sy = Math.max(
        0,
        Math.floor((this.cssHeight - (dirty.y + dirty.height)) * this.dpr),
      );
      const sw = Math.max(1, Math.ceil(dirty.width * this.dpr));
      const sh = Math.max(1, Math.ceil(dirty.height * this.dpr));
      gl.scissor(sx, sy, sw, sh);
    } else {
      gl.disable(gl.SCISSOR_TEST);
    }

    gl.clearColor(BACKGROUND[0], BACKGROUND[1], BACKGROUND[2], BACKGROUND[3]);
    gl.clear(gl.COLOR_BUFFER_BIT);

    gl.useProgram(fillProgram);
    this.fillRect(gl, pageX1 + 10, pageY1 + 12, pageX2 + 10, pageY2 + 12, SHADOW);
    this.fillRect(gl, pageX1, pageY1, pageX2, pageY2, PAGE);

    const lineProgram = this.lineProgram;
    if (lineProgram && this.lineBatch.count > 0) {
      this.uploadLines(gl, this.lineBatch);
      gl.useProgram(lineProgram);
      gl.drawArrays(gl.LINES, 0, this.lineBatch.count);
    }

    this.drawSpritesWebGL(gl, state.tiles, state.images, state);
    this.drawSpritesWebGL(gl, state.sprites, state.images, state);
    if (state.foregroundTiles && state.foregroundTiles.length > 0) {
      this.drawSpritesWebGL(gl, state.foregroundTiles, state.images, state);
    }

    if (overlayVertexCount > 0) {
      // Convert overlay vertices to clip space in place, upload, draw once.
      for (let i = 0; i < overlayVertexCount; i += 1) {
        const o = i * LINE_FLOATS;
        this.overlayData[o] = this.toClipX(this.overlayData[o] ?? 0);
        this.overlayData[o + 1] = this.toClipY(this.overlayData[o + 1] ?? 0);
      }
      gl.bindVertexArray(this.overlayVao);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.overlayBuffer);
      gl.bufferSubData(
        gl.ARRAY_BUFFER,
        0,
        this.overlayData.subarray(0, overlayVertexCount * LINE_FLOATS),
      );
      if (lineProgram) {
        gl.useProgram(lineProgram);
        gl.drawArrays(gl.TRIANGLES, 0, overlayVertexCount);
      }
    }

    if (lineProgram && this.overlayLineBatch.count > 0) {
      this.uploadLines(gl, this.overlayLineBatch);
      gl.useProgram(lineProgram);
      gl.drawArrays(gl.LINES, 0, this.overlayLineBatch.count);
    }

    gl.bindVertexArray(null);
    if (dirty) gl.disable(gl.SCISSOR_TEST);
  }

  private renderCanvas2D(
    state: SceneViewState,
    pageX1: number,
    pageY1: number,
    pageX2: number,
    pageY2: number,
    overlayVertexCount: number,
    dirty: { x: number; y: number; width: number; height: number } | null,
  ): void {
    const ctx = this.ctx2d;
    if (!ctx) return;
    const width = this.cssWidth;
    const height = this.cssHeight;
    ctx.save();
    ctx.setTransform(this.dpr, 0, 0, this.dpr, 0, 0);
    if (dirty) {
      ctx.beginPath();
      ctx.rect(dirty.x, dirty.y, dirty.width, dirty.height);
      ctx.clip();
    }
    ctx.clearRect(0, 0, width, height);
    ctx.fillStyle = `rgb(${Math.round(BACKGROUND[0] * 255)}, ${Math.round(BACKGROUND[1] * 255)}, ${Math.round(BACKGROUND[2] * 255)})`;
    ctx.fillRect(0, 0, width, height);
    ctx.fillStyle = 'rgba(0, 0, 0, 0.35)';
    ctx.fillRect(pageX1 + 10, pageY1 + 12, pageX2 - pageX1, pageY2 - pageY1);
    ctx.fillStyle = `rgb(${Math.round(PAGE[0] * 255)}, ${Math.round(PAGE[1] * 255)}, ${Math.round(PAGE[2] * 255)})`;
    ctx.fillRect(pageX1, pageY1, pageX2 - pageX1, pageY2 - pageY1);

    const drawLines = (batch: LineBatch): void => {
      ctx.lineWidth = 1;
      for (let i = 0; i + 1 < batch.count; i += 2) {
        const a = i * LINE_FLOATS;
        const b = (i + 1) * LINE_FLOATS;
        const r = Math.round((batch.data[a + 2] ?? 1) * 255);
        const g = Math.round((batch.data[a + 3] ?? 1) * 255);
        const bl = Math.round((batch.data[a + 4] ?? 1) * 255);
        const alpha = batch.data[a + 5] ?? 1;
        ctx.strokeStyle = `rgba(${r}, ${g}, ${bl}, ${alpha})`;
        ctx.beginPath();
        ctx.moveTo((batch.data[a] ?? 0) + 0.5, (batch.data[a + 1] ?? 0) + 0.5);
        ctx.lineTo((batch.data[b] ?? 0) + 0.5, (batch.data[b + 1] ?? 0) + 0.5);
        ctx.stroke();
      }
    };
    drawLines(this.lineBatch);

    const drawSprites = (items: RenderSprite[]): void => {
      ctx.imageSmoothingEnabled = false;
      for (const item of items) {
        const image = state.images.get(item.url);
        if (!image) continue;
        const centerWorldX = item.x + item.width / 2;
        const centerWorldY = item.y + item.height / 2;
        const center = worldToScreen(
          state.camera,
          width,
          height,
          state.sceneWidth,
          state.sceneHeight,
          centerWorldX,
          centerWorldY,
        );
        const scale = state.camera.zoom;
        ctx.save();
        ctx.globalAlpha = item.opacity ?? 1;
        ctx.translate(center.x, center.y);
        ctx.rotate((((item.rotation ?? 0) * Math.PI) / 180));
        const sx = (item.cropX ?? 0) * image.naturalWidth;
        const sy = (item.cropY ?? 0) * image.naturalHeight;
        const sw = (item.cropW ?? 1) * image.naturalWidth;
        const sh = (item.cropH ?? 1) * image.naturalHeight;
        ctx.drawImage(
          image,
          sx,
          sy,
          sw,
          sh,
          (-item.width / 2) * scale,
          (-item.height / 2) * scale,
          item.width * scale,
          item.height * scale,
        );
        ctx.restore();
      }
    };
    drawSprites(state.tiles);
    drawSprites(state.sprites);
    if (state.foregroundTiles && state.foregroundTiles.length > 0) {
      drawSprites(state.foregroundTiles);
    }

    // Overlay fill/lines were already converted to CSS px into overlayData before render?
    // We kept them in CSS px only for WebGL; for Canvas2D use the same converted data.
    for (let i = 0; i < overlayVertexCount; i += 3) {
      const a = i * LINE_FLOATS;
      const b = (i + 1) * LINE_FLOATS;
      const c = (i + 2) * LINE_FLOATS;
      const x1 = this.overlayData[a] ?? 0;
      const y1 = this.overlayData[a + 1] ?? 0;
      const x2 = this.overlayData[b] ?? 0;
      const y2 = this.overlayData[b + 1] ?? 0;
      const x3 = this.overlayData[c] ?? 0;
      const y3 = this.overlayData[c + 1] ?? 0;
      const r = Math.round((this.overlayData[a + 2] ?? 1) * 255);
      const g = Math.round((this.overlayData[a + 3] ?? 1) * 255);
      const bl = Math.round((this.overlayData[a + 4] ?? 1) * 255);
      const alpha = this.overlayData[a + 5] ?? 1;
      ctx.fillStyle = `rgba(${r}, ${g}, ${bl}, ${alpha})`;
      ctx.beginPath();
      ctx.moveTo(x1, y1);
      ctx.lineTo(x2, y2);
      ctx.lineTo(x3, y3);
      ctx.closePath();
      ctx.fill();
    }
    drawLines(this.overlayLineBatch);
    ctx.restore();
  }

  destroy(): void {
    this.destroyed = true;
    const gl = this.gl;
    if (gl) {
      for (const texture of this.textures.values()) gl.deleteTexture(texture);
      this.textures.clear();
      if (this.lineProgram) gl.deleteProgram(this.lineProgram);
      if (this.fillProgram) gl.deleteProgram(this.fillProgram);
      if (this.textureProgram) gl.deleteProgram(this.textureProgram);
      if (this.lineBuffer) gl.deleteBuffer(this.lineBuffer);
      if (this.fillBuffer) gl.deleteBuffer(this.fillBuffer);
      if (this.overlayBuffer) gl.deleteBuffer(this.overlayBuffer);
      if (this.texBuffer) gl.deleteBuffer(this.texBuffer);
      if (this.lineVao) gl.deleteVertexArray(this.lineVao);
      if (this.fillVao) gl.deleteVertexArray(this.fillVao);
      if (this.overlayVao) gl.deleteVertexArray(this.overlayVao);
      if (this.texVao) gl.deleteVertexArray(this.texVao);
    }
  }
}

export function createRenderer(
  canvas: HTMLCanvasElement,
  forceCanvas2d = false,
): SceneRenderer {
  return new SceneRenderer(canvas, forceCanvas2d);
}
