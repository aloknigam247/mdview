import { getDom } from "../dom.js";

type MermaidLike = {
  initialize: (cfg: Record<string, unknown>) => void;
  render: (id: string, src: string) => Promise<{ svg: string }>;
};

let mermaidModule: MermaidLike | null = null;

async function loadMermaid(): Promise<MermaidLike> {
  if (mermaidModule) return mermaidModule;

  getDom();
  const mod = (await import("mermaid")) as unknown as { default: MermaidLike };
  const mermaid = mod.default;
  mermaid.initialize({ startOnLoad: false, securityLevel: "loose", theme: "default" });
  mermaidModule = mermaid;
  return mermaid;
}

export async function renderMermaid(source: string, opts?: Record<string, unknown>): Promise<string> {
  const mermaid = await loadMermaid();

  if (opts && typeof opts === "object") {
    try {
      mermaid.initialize({ startOnLoad: false, securityLevel: "loose", ...opts });
    } catch {
      /* ignore */
    }
  }

  const id = "mdview-mermaid-" + Math.random().toString(36).slice(2);
  const { svg } = await mermaid.render(id, source);
  return svg;
}
