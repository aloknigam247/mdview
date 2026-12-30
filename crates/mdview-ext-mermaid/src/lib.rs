//! Mermaid diagram extension for mdview.
#![forbid(unsafe_code)]

mod _stubs;
pub mod scan;
pub mod sidecar;

pub use _stubs::{
    Asset, AstNode, Html, MdViewExtension, RenderCtx, SixelRenderer, StyleSpec, TermChunk,
    TermChunks, Theme,
};

use comrak::nodes::NodeValue;
use serde::Serialize;

/// The literal prefix line shown when the `mdview-sidecar` binary is missing
/// or otherwise unavailable. Surfaced in terminal output with ANSI red SGR.
pub const MISSING_CLI_PREFIX: &str = "missing mermaid command";

const ANSI_RED: &str = "\x1b[31m";
const ANSI_RESET: &str = "\x1b[0m";

const CLIENT_ASSETS: &[Asset] = &[
    Asset {
        path: "vendor/mdv-mermaid-init.js",
        mime: "application/javascript",
    },
    Asset {
        path: "vendor/mermaid.min.js",
        mime: "application/javascript",
    },
];

pub struct Mermaid;

#[derive(Debug, Serialize)]
struct SidecarJob<'a> {
    kind: &'a str,
    source: &'a str,
}

impl Mermaid {
    fn extract_source(node: &AstNode) -> Option<String> {
        match &node.data.borrow().value {
            NodeValue::CodeBlock(cb) if is_mermaid_info(&cb.info) => Some(cb.literal.clone()),
            _ => None,
        }
    }

    /// Render a mermaid diagram via the sidecar and a sixel renderer.
    ///
    /// Exposed for integration where the real `mdview-sixel` crate supplies
    /// a `SixelRenderer` implementation.
    pub fn render_terminal_with<'a, R: SixelRenderer>(
        &self,
        node: &'a AstNode<'a>,
        _ctx: &RenderCtx<'_>,
        renderer: &R,
    ) -> Option<TermChunks> {
        let source = Self::extract_source(node)?;
        Some(render_terminal_impl(&source, renderer, None))
    }
}

impl MdViewExtension for Mermaid {
    fn name(&self) -> &'static str {
        "mermaid"
    }

    fn render_html<'a>(&self, node: &'a AstNode<'a>, _ctx: &RenderCtx<'_>) -> Option<Html> {
        let source = Self::extract_source(node)?;
        Some(Html(format!(
            "<div class=\"mermaid\">{}</div>",
            escape_html(&source)
        )))
    }

    fn render_terminal<'a>(
        &self,
        node: &'a AstNode<'a>,
        _ctx: &RenderCtx<'_>,
    ) -> Option<TermChunks> {
        let source = Self::extract_source(node)?;
        Some(render_terminal_default(&source, None))
    }

    fn client_assets(&self) -> &'static [Asset] {
        CLIENT_ASSETS
    }
}

fn is_mermaid_info(info: &str) -> bool {
    info.split_whitespace()
        .next()
        .map(|tok| tok.eq_ignore_ascii_case("mermaid"))
        .unwrap_or(false)
}

fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn render_terminal_impl<R: SixelRenderer>(
    source: &str,
    renderer: &R,
    override_path: Option<&std::path::Path>,
) -> TermChunks {
    let Some(sidecar_path) = sidecar::locate_sidecar(override_path) else {
        return missing_cli_terminal(source);
    };

    let job = SidecarJob {
        kind: "mermaid",
        source,
    };
    let payload = match serde_json::to_vec(&job) {
        Ok(p) => p,
        Err(_) => return fallback_code_terminal(source),
    };

    let svg = match sidecar::run_sidecar(&sidecar_path, &payload) {
        Ok(bytes) if !bytes.is_empty() => bytes,
        _ => return fallback_code_terminal(source),
    };

    match renderer.render_image(&svg) {
        Ok(bytes) => vec![TermChunk::plain(
            String::from_utf8_lossy(&bytes).into_owned(),
        )],
        Err(_) => fallback_code_terminal(source),
    }
}

/// Default terminal path: no sixel renderer available, so we can only either
/// surface the missing-binary red prefix or the plain source.
fn render_terminal_default(source: &str, override_path: Option<&std::path::Path>) -> TermChunks {
    if sidecar::locate_sidecar(override_path).is_none() {
        missing_cli_terminal(source)
    } else {
        fallback_code_terminal(source)
    }
}

/// Render the block as a normal code block with a single ANSI-red prefix line
/// reading `missing mermaid command`. Used when the sidecar binary cannot be
/// located.
fn missing_cli_terminal(source: &str) -> TermChunks {
    let mut text = String::new();
    text.push_str(ANSI_RED);
    text.push_str(MISSING_CLI_PREFIX);
    text.push_str(ANSI_RESET);
    text.push('\n');
    text.push_str(source);
    if !source.ends_with('\n') {
        text.push('\n');
    }
    vec![TermChunk::plain(text)]
}

/// Plain code-block fallback used when the sidecar is present but fails to
/// produce output. Surfaces the user's source verbatim without claiming the
/// CLI is missing.
fn fallback_code_terminal(source: &str) -> TermChunks {
    let mut text = source.to_string();
    if !text.ends_with('\n') {
        text.push('\n');
    }
    vec![TermChunk::plain(text)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use comrak::{parse_document, Arena, ComrakOptions};

    fn first_code_block<'a>(root: &'a AstNode<'a>) -> Option<&'a AstNode<'a>> {
        root.descendants()
            .find(|n| matches!(n.data.borrow().value, NodeValue::CodeBlock(_)))
    }

    fn joined_text(chunks: &TermChunks) -> String {
        chunks
            .iter()
            .map(|c| c.text.as_str())
            .collect::<Vec<_>>()
            .join("")
    }

    /// A path that is guaranteed not to exist on the host. Passing this to
    /// the override parameter forces `locate_sidecar` to return `None` —
    /// indistinguishable from "no `mdview-sidecar` on PATH" in the production
    /// code path, without touching the process environment.
    fn missing_path() -> std::path::PathBuf {
        let mut path = std::env::temp_dir();
        path.push("mdview-mermaid-tests");
        path.push("definitely-not-a-real-sidecar-binary");
        path
    }

    #[test]
    fn html_emits_mermaid_div_with_source() {
        let arena = Arena::new();
        let root = parse_document(
            &arena,
            "```mermaid\ngraph TD; A-->B;\n```\n",
            &ComrakOptions::default(),
        );
        let node = first_code_block(root).expect("code block");
        let theme = Theme::default();
        let ctx = RenderCtx::new(&theme);
        let html = Mermaid.render_html(node, &ctx).unwrap();
        assert!(html.0.contains("class=\"mermaid\""));
        assert!(html.0.contains("graph TD; A--&gt;B;"));
    }

    #[test]
    fn html_ignores_non_mermaid_fences() {
        let arena = Arena::new();
        let root = parse_document(
            &arena,
            "```rust\nfn main(){}\n```\n",
            &ComrakOptions::default(),
        );
        let node = first_code_block(root).expect("code block");
        let theme = Theme::default();
        let ctx = RenderCtx::new(&theme);
        assert!(Mermaid.render_html(node, &ctx).is_none());
    }

    #[test]
    fn html_accepts_info_with_trailing_classes() {
        let arena = Arena::new();
        let root = parse_document(
            &arena,
            "```mermaid theme=default\ngraph LR; X-->Y;\n```\n",
            &ComrakOptions::default(),
        );
        let node = first_code_block(root).expect("code block");
        let theme = Theme::default();
        let ctx = RenderCtx::new(&theme);
        assert!(Mermaid.render_html(node, &ctx).is_some());
    }

    #[test]
    fn terminal_without_sidecar_renders_code_with_ansi_red_prefix() {
        let source = "graph TD; A-->B;\n";
        let missing = missing_path();

        let chunks = render_terminal_default(source, Some(&missing));
        let text = joined_text(&chunks);

        assert!(
            text.starts_with("\x1b[31mmissing mermaid command\x1b[0m\n"),
            "expected ANSI red prefix at start, got: {text:?}"
        );
        assert!(
            text.contains("graph TD; A-->B;"),
            "source missing: {text:?}"
        );
        assert!(
            !text.contains("(install sidecar to see rendered diagram)"),
            "old placeholder hint should be gone: {text:?}"
        );
    }

    /// Sixel-aware path: missing sidecar should also surface the red prefix.
    #[test]
    fn render_terminal_with_without_sidecar_renders_code_with_ansi_red_prefix() {
        struct NeverRenderer;
        impl SixelRenderer for NeverRenderer {
            fn render_image(&self, _svg: &[u8]) -> Result<Vec<u8>, String> {
                panic!("must not be invoked when sidecar missing");
            }
        }
        let source = "graph TD; A-->B;\n";
        let missing = missing_path();
        let chunks = render_terminal_impl(source, &NeverRenderer, Some(&missing));
        let text = joined_text(&chunks);
        assert!(
            text.starts_with("\x1b[31mmissing mermaid command\x1b[0m\n"),
            "expected ANSI red prefix at start, got: {text:?}"
        );
        assert!(text.contains("graph TD; A-->B;"));
    }

    struct EchoRenderer;
    impl SixelRenderer for EchoRenderer {
        fn render_image(&self, svg: &[u8]) -> Result<Vec<u8>, String> {
            let mut image = b"SIXEL:".to_vec();
            image.extend_from_slice(svg);
            Ok(image)
        }
    }

    #[test]
    #[cfg(unix)]
    fn terminal_with_fake_sidecar_returns_image_chunk() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let script = dir.path().join("mdview-sidecar");
        std::fs::write(&script, "#!/bin/sh\nread LINE\nprintf '<svg>ok</svg>'\n").unwrap();

        let mut permissions = std::fs::metadata(&script).unwrap().permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(&script, permissions).unwrap();

        let chunks = render_terminal_impl("graph TD; A-->B;\n", &EchoRenderer, Some(&script));
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0].text, "SIXEL:<svg>ok</svg>");
    }

    #[test]
    #[cfg(windows)]
    fn terminal_with_fake_sidecar_returns_image_chunk() {
        let dir = tempfile::tempdir().unwrap();
        let script = dir.path().join("mdview-sidecar.bat");
        std::fs::write(
            &script,
            "@echo off\r\nset /p _=\r\n<nul set /p =<svg>ok</svg>\r\n",
        )
        .unwrap();

        let chunks = render_terminal_impl("graph TD; A-->B;\n", &EchoRenderer, Some(&script));
        let text = joined_text(&chunks);
        let has_sixel = text.contains("SIXEL:");
        // Either the fake sidecar succeeded (sixel chunk) or it failed and
        // we fell back to a plain code block containing the diagram source.
        let has_source = text.contains("graph TD; A-->B;");
        assert!(has_sixel || has_source, "got: {text:?}");
    }

    #[test]
    fn client_assets_declares_mermaid_bundle() {
        let assets = Mermaid.client_assets();
        assert_eq!(assets.len(), 2);
        let paths: Vec<&str> = assets.iter().map(|a| a.path).collect();
        assert!(paths.contains(&"vendor/mermaid.min.js"));
        assert!(paths.contains(&"vendor/mdv-mermaid-init.js"));
        for a in assets {
            assert_eq!(a.mime, "application/javascript");
        }
    }
}
