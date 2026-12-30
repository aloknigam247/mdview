import { JSDOM } from "jsdom";

let cached: JSDOM | null = null;

function installSvgShims(win: Record<string, unknown>): void {
  const proto = (win.SVGElement as { prototype: Record<string, unknown> } | undefined)?.prototype;
  if (!proto) return;

  const approxTextWidth = (text: string, fontSize: number): number => {
    return Math.max(1, text.length * fontSize * 0.6);
  };

  const getTextContent = (node: unknown): string => {
    const textNode = node as { textContent?: string | null };
    return (textNode.textContent ?? "").toString();
  };

  const getFontSize = (node: unknown): number => {
    const element = node as { getAttribute?: (k: string) => string | null };
    const raw = element.getAttribute?.("font-size") ?? null;
    const parsed = raw ? parseFloat(raw) : NaN;
    return Number.isFinite(parsed) && parsed > 0 ? parsed : 12;
  };

  proto.getBBox = function (): { x: number; y: number; width: number; height: number } {
    const self = this as { tagName?: string };
    const tag = (self.tagName ?? "").toLowerCase();
    const text = getTextContent(this);
    const fontSize = getFontSize(this);

    if (tag === "text" || tag === "tspan") {
      return { x: 0, y: 0, width: approxTextWidth(text, fontSize), height: fontSize * 1.2 };
    }
    return { x: 0, y: 0, width: 10, height: 10 };
  };

  proto.getComputedTextLength = function (): number {
    const text = getTextContent(this);
    const fontSize = getFontSize(this);
    return approxTextWidth(text, fontSize);
  };

  proto.getCTM = () => ({ a: 1, b: 0, c: 0, d: 1, e: 0, f: 0 });

  proto.getScreenCTM = () => ({
    a: 1,
    b: 0,
    c: 0,
    d: 1,
    e: 0,
    f: 0,
    inverse() {
      return this;
    },
    multiply(_: unknown) {
      return this;
    },
  });

  proto.createSVGMatrix = () => ({ a: 1, b: 0, c: 0, d: 1, e: 0, f: 0 });

  proto.createSVGPoint = () => ({
    x: 0,
    y: 0,
    matrixTransform() {
      return { x: this.x, y: this.y };
    },
  });
}

function installCanvasShim(win: Record<string, unknown>): void {
  const proto = (win.HTMLCanvasElement as { prototype: Record<string, unknown> } | undefined)?.prototype;
  if (!proto) return;
  const ctx2d = {
    canvas: null as unknown,
    fillStyle: "#000",
    strokeStyle: "#000",
    lineWidth: 1,
    font: "10px sans-serif",
    textAlign: "start",
    textBaseline: "alphabetic",
    globalAlpha: 1,
    fillRect: () => {},
    strokeRect: () => {},
    clearRect: () => {},
    beginPath: () => {},
    closePath: () => {},
    moveTo: () => {},
    lineTo: () => {},
    arc: () => {},
    arcTo: () => {},
    bezierCurveTo: () => {},
    quadraticCurveTo: () => {},
    rect: () => {},
    fill: () => {},
    stroke: () => {},
    clip: () => {},
    save: () => {},
    restore: () => {},
    translate: () => {},
    scale: () => {},
    rotate: () => {},
    transform: () => {},
    setTransform: () => {},
    resetTransform: () => {},
    drawImage: () => {},
    createLinearGradient: () => ({ addColorStop: () => {} }),
    createRadialGradient: () => ({ addColorStop: () => {} }),
    createPattern: () => ({}),
    fillText: () => {},
    strokeText: () => {},
    measureText: (s: string) => ({
      width: Math.max(1, (s?.length ?? 0) * 6),
      actualBoundingBoxAscent: 8,
      actualBoundingBoxDescent: 2,
    }),
    getImageData: () => ({ data: new Uint8ClampedArray(4), width: 1, height: 1 }),
    putImageData: () => {},
    createImageData: (w: number, h: number) => ({
      data: new Uint8ClampedArray(Math.max(1, w) * Math.max(1, h) * 4),
      width: w,
      height: h,
    }),
    setLineDash: () => {},
    getLineDash: () => [],
    isPointInPath: () => false,
    isPointInStroke: () => false,
  };
  proto.getContext = (kind: string) => {
    if (kind === "2d") return ctx2d;
    return null;
  };
  proto.toDataURL = () => "data:image/png;base64,";
  proto.toBlob = (cb: (b: unknown) => void) => {
    cb(null);
  };
}

export function getDom(): JSDOM {
  if (cached) return cached;
  cached = new JSDOM("<!DOCTYPE html><html><head></head><body></body></html>", {
    pretendToBeVisual: true,
    url: "http://localhost/",
  });

  const globals = globalThis as Record<string, unknown>;
  const win = cached.window as unknown as Record<string, unknown>;
  installSvgShims(win);
  installCanvasShim(win);

  globals.window = win;
  globals.document = win.document;
  globals.navigator = win.navigator;
  globals.HTMLElement = win.HTMLElement;
  globals.HTMLCanvasElement = win.HTMLCanvasElement;
  globals.Element = win.Element;
  globals.Node = win.Node;
  globals.DOMParser = win.DOMParser;
  globals.XMLSerializer = win.XMLSerializer;
  globals.SVGElement = win.SVGElement;
  globals.getComputedStyle = win.getComputedStyle;

  if (!globals.requestAnimationFrame) {
    globals.requestAnimationFrame = (cb: (t: number) => void) => {
      return setTimeout(() => cb(Date.now()), 0) as unknown as number;
    };
    globals.cancelAnimationFrame = (id: number) => clearTimeout(id as unknown as NodeJS.Timeout);
  }

  const ensureObjUrl = (obj: unknown) => {
    const urlApi = obj as { createObjectURL?: unknown; revokeObjectURL?: unknown } | undefined;
    if (!urlApi) return;
    if (typeof urlApi.createObjectURL !== "function") urlApi.createObjectURL = () => "blob:mdview";
    if (typeof urlApi.revokeObjectURL !== "function") urlApi.revokeObjectURL = () => {};
  };

  ensureObjUrl(globals.URL);
  ensureObjUrl((win as { URL?: unknown }).URL);
  return cached;
}
