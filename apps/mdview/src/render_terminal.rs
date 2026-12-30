use anyhow::{Context, Result};
use comrak::nodes::{AstNode, ListType, NodeValue, TableAlignment};
use comrak::Arena;
use mdview_core::{parse, Registry, RenderCtx, TermChunks, TerminalCaps, Theme};
use mdview_ext_highlight::Highlight;
use mdview_pager::search::strip_ansi;
use mdview_render_terminal::color::parse_hex;
use std::path::Path;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::builtins::builtin_extensions;

#[derive(Debug)]
struct QuotePalette {
    background: String,
    foreground: String,
    marker: String,
}

impl QuotePalette {
    fn new(theme: &Theme) -> Result<Self> {
        let blend =
            |accent: u8, background: u8| (u16::from(accent) + 9 * u16::from(background) + 5) / 10;
        let accent = quote_rgb(theme, "accent")?;
        let background = quote_rgb(theme, "bg")?;
        let foreground = quote_rgb(theme, "muted")?;
        Ok(Self {
            background: format!(
                "\x1b[48;2;{};{};{}m",
                blend(accent.0, background.0),
                blend(accent.1, background.1),
                blend(accent.2, background.2)
            ),
            foreground: format!(
                "\x1b[38;2;{};{};{}m",
                foreground.0, foreground.1, foreground.2
            ),
            marker: format!("\x1b[38;2;{};{};{}m", accent.0, accent.1, accent.2),
        })
    }
}

fn quote_rgb(theme: &Theme, key: &str) -> Result<(u8, u8, u8)> {
    let value = theme
        .color(key)
        .with_context(|| format!("theme {:?} is missing color {key:?}", theme.name))?;
    let rgb = if value.is_ascii() {
        parse_hex(value)
    } else {
        None
    };
    rgb.with_context(|| {
        format!(
            "theme {:?} color {key:?}: expected #RRGGBB, got {value:?}",
            theme.name
        )
    })
}

#[allow(dead_code)]
pub fn render_ansi(src: &str) -> Result<String> {
    render_ansi_with_source(src, None, 4, mdview_theme::themes::catppuccin_mocha::get())
}

pub fn render_ansi_with_source(
    src: &str,
    source_dir: Option<&Path>,
    tab_width: u8,
    quote_theme: &Theme,
) -> Result<String> {
    render_ansi_with_source_and_width(src, source_dir, tab_width, terminal_width(), quote_theme)
}

fn render_ansi_with_source_and_width(
    src: &str,
    source_dir: Option<&Path>,
    tab_width: u8,
    width: usize,
    quote_theme: &Theme,
) -> Result<String> {
    let mut registry = Registry::new();
    let quote_palette = QuotePalette::new(quote_theme)?;
    for ext in builtin_extensions() {
        registry.register(ext);
    }

    let mut src_owned = src.to_string();
    registry.apply_pre_parse(&mut src_owned);

    let arena = Arena::new();
    let ast = parse(&arena, &src_owned, &registry);
    registry.apply_transforms(ast);

    let theme = Theme::default();
    let mut ctx = RenderCtx::new(&theme);
    ctx.source_dir = source_dir.map(|p| p.to_path_buf());
    ctx.tab_width = tab_width;
    ctx.terminal_caps = Some(TerminalCaps {
        width: width.min(u16::MAX as usize) as u16,
        ..TerminalCaps::default()
    });

    let mut out = String::new();
    for ext in registry.terminal_renderers() {
        if let Some(chunks) = ext.pre_render_terminal(&ctx) {
            write_chunks(&chunks, &mut out);
        }
    }
    for child in ast.children() {
        render_block(
            child,
            &ctx,
            &registry,
            &mut out,
            0,
            tab_width,
            &quote_palette,
        );
        out.push('\n');
    }
    Ok(out)
}

fn render_block<'a>(
    node: &'a AstNode<'a>,
    ctx: &RenderCtx<'_>,
    registry: &Registry,
    out: &mut String,
    depth: usize,
    tab_width: u8,
    quote_palette: &QuotePalette,
) {
    // Code blocks always get the rounded frame; the extension (if any) only
    // colors the interior. Every other node type is handled by the
    // extension dispatch first, then the built-in block formatter.
    if matches!(node.data.borrow().value, NodeValue::CodeBlock(_)) {
        render_code_block(node, ctx, registry, out, tab_width);
        return;
    }
    for ext in registry.terminal_renderers() {
        if let Some(chunks) = ext.render_terminal(node, ctx) {
            write_chunks(&chunks, out);
            return;
        }
    }

    let data = node.data.borrow();
    match &data.value {
        NodeValue::Document => {
            for c in node.children() {
                render_block(c, ctx, registry, out, depth, tab_width, quote_palette);
            }
        }
        NodeValue::Heading(h) => {
            let prefix = "#".repeat(h.level as usize);
            out.push_str(BOLD_ACCENT);
            out.push_str(&prefix);
            out.push(' ');
            render_inlines(node, None, out);
            out.push_str(RESET);
            out.push('\n');
        }
        NodeValue::Paragraph => {
            render_inlines(node, Some(ctx), out);
            out.push('\n');
        }
        NodeValue::BlockQuote => {
            let mut inner = String::new();
            let nested = std::iter::successors(node.parent(), |parent| parent.parent())
                .any(|parent| matches!(parent.data.borrow().value, NodeValue::BlockQuote));
            for c in node.children() {
                render_block(
                    c,
                    ctx,
                    registry,
                    &mut inner,
                    depth,
                    tab_width,
                    quote_palette,
                );
            }
            for line in inner.trim_end().split('\n') {
                let row_start = out.len();
                out.push_str(&quote_palette.background);
                out.push_str(&quote_palette.marker);
                out.push_str("▎ ");
                out.push_str(&quote_palette.foreground);
                for part in line.split_inclusive(RESET) {
                    out.push_str(part);
                    if part.ends_with(RESET) {
                        out.push_str(&quote_palette.background);
                        out.push_str(&quote_palette.foreground);
                    }
                }
                if !nested {
                    let plain = strip_ansi(&out[row_start..]);
                    let padding =
                        QUOTE_WIDTH.saturating_sub(UnicodeWidthStr::width(plain.as_str()));
                    for _ in 0..padding {
                        out.push(' ');
                    }
                }
                out.push_str(RESET);
                out.push('\n');
            }
        }
        NodeValue::List(_) => {
            let children: Vec<_> = node.children().collect();
            let total = children.len();
            for (i, c) in children.into_iter().enumerate() {
                render_list_item(
                    c,
                    ctx,
                    registry,
                    out,
                    depth,
                    i + 1,
                    total,
                    tab_width,
                    quote_palette,
                );
            }
        }
        NodeValue::ThematicBreak => {
            out.push_str(MUTED);
            out.push_str(&"─".repeat(60));
            out.push_str(RESET);
            out.push('\n');
        }
        NodeValue::Table(_) => render_table(node, out),
        NodeValue::HtmlBlock(h) => {
            out.push_str(MUTED);
            out.push_str(h.literal.trim_end());
            out.push_str(RESET);
            out.push('\n');
        }
        NodeValue::FootnoteDefinition(def) => {
            out.push_str(MUTED);
            out.push_str(&format!("[{}]: ", def.name));
            let mut inner = String::new();
            for c in node.children() {
                render_block(
                    c,
                    ctx,
                    registry,
                    &mut inner,
                    depth,
                    tab_width,
                    quote_palette,
                );
            }
            out.push_str(inner.trim_end());
            out.push_str(RESET);
            out.push('\n');
        }
        _ => {
            // Fallback: try inlines, then children
            render_inlines(node, None, out);
            if node.children().next().is_some() {
                for c in node.children() {
                    render_block(c, ctx, registry, out, depth, tab_width, quote_palette);
                }
            }
        }
    }
}

fn render_code_block<'a>(
    node: &'a AstNode<'a>,
    ctx: &RenderCtx<'_>,
    registry: &Registry,
    out: &mut String,
    tab_width: u8,
) {
    let data = node.data.borrow();
    let NodeValue::CodeBlock(cb) = &data.value else {
        return;
    };
    let lang = cb.info.split_whitespace().next().unwrap_or("").to_string();
    let literal = cb.literal.clone();
    drop(data);

    // Try to get colored content from an extension (e.g. highlight for known
    // languages, math for ```math fences). Fall back to the raw literal.
    let body = registry
        .terminal_renderers()
        .find_map(|ext| ext.render_terminal(node, ctx))
        .map(|chunks| chunks.into_iter().map(|c| c.text).collect::<String>())
        .unwrap_or(literal);

    let tab_spaces: String = " ".repeat(tab_width as usize);
    let body = body.replace('\t', &tab_spaces);

    let outer_width = ctx
        .terminal_caps
        .map(|caps| caps.width as usize)
        .unwrap_or(DEFAULT_TERMINAL_WIDTH)
        .max(MIN_CODE_FRAME_WIDTH);
    let inner_width = outer_width.saturating_sub(4).max(1);
    let label = code_frame_label(&lang, outer_width);
    let label_width = code_visible_width(&label);
    let top = format!(
        "╭{label}{}╮",
        "─".repeat(outer_width.saturating_sub(label_width + 2))
    );
    let bot = format!("╰{}╯", "─".repeat(outer_width.saturating_sub(2)));

    out.push_str(MUTED);
    out.push_str(&top);
    out.push_str(RESET);
    out.push('\n');
    for line in code_body_lines(&body) {
        for wrapped in wrap_ansi_code_line(line, inner_width) {
            out.push_str(MUTED);
            out.push_str("│ ");
            out.push_str(RESET);
            out.push_str(&wrapped);
            out.push_str(RESET);
            out.push_str(&" ".repeat(inner_width.saturating_sub(code_visible_width(&wrapped))));
            out.push_str(MUTED);
            out.push_str(" │");
            out.push_str(RESET);
            out.push('\n');
        }
    }
    out.push_str(MUTED);
    out.push_str(&bot);
    out.push_str(RESET);
    out.push('\n');
}

fn code_body_lines(body: &str) -> Vec<&str> {
    let mut lines: Vec<_> = body.split('\n').collect();
    while matches!(lines.last(), Some(line) if line.is_empty() || code_visible_width(line) == 0) {
        lines.pop();
    }
    if lines.is_empty() {
        lines.push("");
    }
    lines
}

fn code_frame_label(lang: &str, outer_width: usize) -> String {
    if lang.is_empty() {
        return String::new();
    }
    let label = format!("─ {lang} ");
    if code_visible_width(&label) <= outer_width.saturating_sub(2) {
        label
    } else {
        String::new()
    }
}

fn terminal_width() -> usize {
    crossterm::terminal::size()
        .map(|(width, _)| width as usize)
        .unwrap_or(DEFAULT_TERMINAL_WIDTH)
}

fn code_visible_width(s: &str) -> usize {
    let mut in_esc = false;
    let mut width = 0usize;

    for ch in s.chars() {
        if in_esc {
            if ch == 'm' {
                in_esc = false;
            }
            continue;
        }
        if ch == '\x1b' {
            in_esc = true;
            continue;
        }
        width += 1;
    }

    width
}

fn update_active_sgr(active: &mut String, sequence: &str) {
    if !sequence.ends_with('m') {
        return;
    }
    if sequence == RESET || sequence.contains("[0") {
        active.clear();
    } else {
        active.push_str(sequence);
    }
}

fn wrap_ansi_code_line(line: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut active_sgr = String::new();
    let mut chars = line.chars().peekable();
    let mut current = String::new();
    let mut current_width = 0usize;
    let mut rows = Vec::new();

    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            let sequence = read_ansi_sequence(&mut chars);
            current.push('\x1b');
            current.push_str(&sequence);
            update_active_sgr(&mut active_sgr, &format!("\x1b{sequence}"));
            continue;
        }

        let char_width = ch.width().unwrap_or(0);
        if char_width > 0 && current_width > 0 && current_width + char_width > width {
            rows.push(current);
            current = active_sgr.clone();
            current_width = 0;
        }
        current.push(ch);
        current_width += char_width;
    }

    rows.push(current);
    rows
}

fn read_ansi_sequence<I>(chars: &mut std::iter::Peekable<I>) -> String
where
    I: Iterator<Item = char>,
{
    let mut sequence = String::new();
    if chars.peek() != Some(&'[') {
        return sequence;
    }
    for ch in chars.by_ref() {
        sequence.push(ch);
        if ch.is_ascii_alphabetic() {
            break;
        }
    }
    sequence
}

#[allow(clippy::too_many_arguments)]
fn render_list_item<'a>(
    node: &'a AstNode<'a>,
    ctx: &RenderCtx<'_>,
    registry: &Registry,
    out: &mut String,
    depth: usize,
    index: usize,
    _total: usize,
    tab_width: u8,
    quote_palette: &QuotePalette,
) {
    let indent = "  ".repeat(depth);
    let data = node.data.borrow();
    let marker = match &data.value {
        NodeValue::Item(item) => match item.list_type {
            ListType::Bullet => match depth % 3 {
                0 => "•".to_string(),
                1 => "◦".to_string(),
                _ => "▪".to_string(),
            },
            ListType::Ordered => format!("{}.", index),
        },
        NodeValue::TaskItem(Some(ch)) if *ch != ' ' => "\u{F05E1}".to_string(),
        NodeValue::TaskItem(_) => "\u{F0130}".to_string(),
        _ => "•".to_string(),
    };
    drop(data);

    let mut first_line = true;
    let mut inner = String::new();
    for c in node.children() {
        render_block(
            c,
            ctx,
            registry,
            &mut inner,
            depth + 1,
            tab_width,
            quote_palette,
        );
    }
    for line in inner.trim_end().split('\n') {
        if first_line {
            out.push_str(&indent);
            out.push_str(ACCENT);
            out.push_str(&marker);
            out.push(' ');
            out.push_str(RESET);
            out.push_str(line);
            first_line = false;
        } else {
            out.push_str(&indent);
            out.push_str("  ");
            out.push_str(line);
        }
        out.push('\n');
    }
}

fn render_table<'a>(node: &'a AstNode<'a>, out: &mut String) {
    let alignments: Vec<TableAlignment> = match &node.data.borrow().value {
        NodeValue::Table(t) => t.alignments.clone(),
        _ => Vec::new(),
    };

    let rows: Vec<Vec<String>> = node
        .children()
        .map(|row| {
            row.children()
                .map(|cell| {
                    let mut cell_text = String::new();
                    render_inlines(cell, None, &mut cell_text);
                    cell_text
                })
                .collect()
        })
        .collect();
    if rows.is_empty() {
        return;
    }

    let widths = table_column_widths(&rows);
    let top = corners("╭", "┬", "╮", &widths);
    let divider = corners("├", "┼", "┤", &widths);
    let bottom = corners("╰", "┴", "╯", &widths);
    out.push_str(MUTED);
    out.push_str(&top);
    out.push_str(RESET);
    out.push('\n');

    for (row_index, row) in rows.iter().enumerate() {
        let is_header = row_index == 0;
        render_table_row(row, &widths, &alignments, is_header, out);

        if is_header {
            out.push_str(MUTED);
            out.push_str(&divider);
            out.push_str(RESET);
            out.push('\n');
        }
    }

    out.push_str(MUTED);
    out.push_str(&bottom);
    out.push_str(RESET);
    out.push('\n');
}

fn table_column_widths(rows: &[Vec<String>]) -> Vec<usize> {
    let column_count = rows.iter().map(|row| row.len()).max().unwrap_or(0);
    let mut widths = vec![0usize; column_count];

    for row in rows {
        for (column, cell) in row.iter().enumerate() {
            widths[column] = widths[column].max(visible_width(cell));
        }
    }

    widths
}

fn render_table_row(
    row: &[String],
    widths: &[usize],
    alignments: &[TableAlignment],
    is_header: bool,
    out: &mut String,
) {
    out.push_str(MUTED);
    out.push('│');
    out.push_str(RESET);

    for (column, cell) in row.iter().enumerate() {
        let gap = widths[column].saturating_sub(visible_width(cell));
        let alignment = alignments
            .get(column)
            .copied()
            .unwrap_or(TableAlignment::None);
        let (left_pad, right_pad) = match alignment {
            TableAlignment::Center => (gap / 2, gap - gap / 2),
            TableAlignment::Right => (gap, 0),
            _ => (0, gap),
        };

        out.push(' ');
        for _ in 0..left_pad {
            out.push(' ');
        }

        if is_header {
            out.push_str(BOLD);
            out.push_str(cell);
            out.push_str(RESET);
        } else {
            out.push_str(cell);
        }

        for _ in 0..right_pad {
            out.push(' ');
        }
        out.push(' ');
        out.push_str(MUTED);
        out.push('│');
        out.push_str(RESET);
    }

    out.push('\n');
}

fn corners(left: &str, sep: &str, right: &str, widths: &[usize]) -> String {
    let mut border = String::from(left);
    for (i, width) in widths.iter().enumerate() {
        border.push_str(&"─".repeat(width + 2));
        if i + 1 < widths.len() {
            border.push_str(sep);
        }
    }

    border.push_str(right);
    border
}

fn render_inlines<'a>(node: &'a AstNode<'a>, ctx: Option<&RenderCtx<'_>>, out: &mut String) {
    for c in node.children() {
        render_inline(c, ctx, out);
    }
}

fn render_inline<'a>(node: &'a AstNode<'a>, ctx: Option<&RenderCtx<'_>>, out: &mut String) {
    let data = node.data.borrow();
    match &data.value {
        NodeValue::Text(t) => out.push_str(t),
        NodeValue::SoftBreak | NodeValue::LineBreak => out.push('\n'),
        NodeValue::Code(c) => {
            let highlighted =
                ctx.and_then(|ctx| Highlight::render_inline_terminal_literal(&c.literal, ctx));
            out.push_str(CODE_BG);
            out.push(' ');
            match highlighted {
                Some(ansi) => out.push_str(&ansi),
                None => out.push_str(&c.literal),
            }
            out.push(' ');
            out.push_str(RESET);
        }
        NodeValue::Emph => {
            out.push_str(ITALIC);
            drop(data);
            render_inlines(node, ctx, out);
            out.push_str(RESET);
        }
        NodeValue::Strong => {
            out.push_str(BOLD);
            drop(data);
            render_inlines(node, ctx, out);
            out.push_str(RESET);
        }
        NodeValue::Strikethrough => {
            out.push_str(STRIKE);
            drop(data);
            render_inlines(node, ctx, out);
            out.push_str(RESET);
        }
        NodeValue::Link(l) => {
            let url = l.url.clone();
            drop(data);
            out.push_str(UNDERLINE);
            out.push_str(LINK);
            render_inlines(node, None, out);
            out.push_str(RESET);
            out.push_str(MUTED);
            out.push_str(" (");
            out.push_str(&url);
            out.push(')');
            out.push_str(RESET);
        }
        NodeValue::Image(i) => {
            let url = i.url.clone();
            drop(data);
            let alt = collect_text_from_children(node);
            let display = if alt.is_empty() {
                url.as_str()
            } else {
                alt.as_str()
            };
            out.push_str(MUTED);
            out.push_str("[image: ");
            out.push_str(display);
            out.push(']');
            out.push_str(RESET);
        }
        NodeValue::Math(m) => {
            out.push_str(ACCENT);
            out.push_str(&m.literal);
            out.push_str(RESET);
        }
        NodeValue::HtmlInline(h) => out.push_str(h),
        NodeValue::FootnoteReference(r) => {
            out.push_str(MUTED);
            out.push_str("[^");
            out.push_str(&r.name);
            out.push(']');
            out.push_str(RESET);
        }
        _ => {
            drop(data);
            render_inlines(node, ctx, out);
        }
    }
}

fn collect_text_from_children<'a>(node: &'a AstNode<'a>) -> String {
    let mut out = String::new();
    for c in node.children() {
        if let NodeValue::Text(t) = &c.data.borrow().value {
            out.push_str(t);
        }
    }
    out
}

fn write_chunks(chunks: &TermChunks, out: &mut String) {
    for c in chunks {
        out.push_str(&c.text);
    }
    out.push('\n');
}

fn visible_width(s: &str) -> usize {
    let mut in_esc = false;
    let mut visible = String::with_capacity(s.len());
    for ch in s.chars() {
        if in_esc {
            if ch.is_ascii_alphabetic() {
                in_esc = false;
            }
            continue;
        }
        if ch == '\x1b' {
            in_esc = true;
            continue;
        }
        visible.push(ch);
    }
    visible
        .graphemes(true)
        .map(|g| {
            if g.chars()
                .any(|c| UnicodeWidthChar::width(c).unwrap_or(0) >= 2)
            {
                2
            } else {
                g.chars()
                    .map(|c| UnicodeWidthChar::width(c).unwrap_or(0))
                    .sum()
            }
        })
        .sum()
}

const DEFAULT_TERMINAL_WIDTH: usize = 80;
const MIN_CODE_FRAME_WIDTH: usize = 12;

// ANSI SGR sequences (truecolor + attr combos).
const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const ITALIC: &str = "\x1b[3m";
const UNDERLINE: &str = "\x1b[4m";
const STRIKE: &str = "\x1b[9m";
const ACCENT: &str = "\x1b[38;2;108;124;255m"; // #6c7cff
const MUTED: &str = "\x1b[38;2;107;114;128m"; // #6b7280
const LINK: &str = "\x1b[38;2;37;99;235m"; // #2563eb
const CODE_BG: &str = "\x1b[48;2;246;248;250m\x1b[38;2;17;24;39m"; // #f6f8fa bg + dark fg
const BOLD_ACCENT: &str = "\x1b[1m\x1b[38;2;108;124;255m";

const QUOTE_WIDTH: usize = 60;

#[cfg(test)]
mod tests {
    use super::*;
    use mdview_theme::themes::{catppuccin_latte, catppuccin_mocha};

    const QUOTE_BG: &str = "\x1b[48;2;41;45;66m";
    const QUOTE_FG: &str = "\x1b[38;2;166;173;200m";

    fn strip_ansi(s: &str) -> String {
        let mut out = String::new();
        let mut in_esc = false;
        for ch in s.chars() {
            if in_esc {
                if ch.is_ascii_alphabetic() {
                    in_esc = false;
                }
                continue;
            }
            if ch == '\x1b' {
                in_esc = true;
                continue;
            }
            out.push(ch);
        }
        out
    }

    #[test]
    fn inline_code_hashbang_highlights_in_terminal() {
        let out = render_ansi("Use `#!rust let x = 1;` now.\n").unwrap();
        assert!(
            out.contains("\x1b[38;2;"),
            "expected syntect truecolor ANSI: {out:?}"
        );
        assert!(strip_ansi(&out).contains("let x = 1;"), "{out:?}");
        assert!(!out.contains("#!rust"), "{out:?}");
    }

    #[test]
    fn inline_code_without_hashbang_keeps_existing_terminal_style() {
        let out = render_ansi("Use `let x = 1;` now.\n").unwrap();
        assert!(out.contains(CODE_BG), "{out:?}");
        assert!(out.contains("let x = 1;"), "{out:?}");
    }

    #[test]
    fn inline_code_in_link_text_not_highlighted_terminal() {
        let out = render_ansi("See [`#!rust let x = 1;`](https://e.x) now.\n").unwrap();
        assert!(out.contains("#!rust let x = 1;"), "{out:?}");
    }

    #[test]
    fn heading_is_bold_accented() {
        let out = render_ansi("# Hello\n").unwrap();
        assert!(out.contains("Hello"));
        assert!(out.contains("\x1b[1m"));
    }

    #[test]
    fn blockquote_has_bar_prefix() {
        let out = render_ansi("> quoted\n").unwrap();
        assert!(out.contains('▎'));
    }

    #[test]
    fn blockquote_background_covers_row() {
        let cases = [
            (">\n", vec![""]),
            ("> first\n> second\n", vec!["first", "second"]),
            ("> quoted line\n", vec!["quoted line"]),
        ];
        let prefix = "\x1b[48;2;41;45;66m\x1b[38;2;137;180;250m\u{258e} \x1b[38;2;166;173;200m";
        for (src, expected) in cases {
            let out = render_ansi(src).unwrap();
            let rows: Vec<_> = out.lines().filter(|row| row.contains('\u{258e}')).collect();
            assert_eq!(rows.len(), expected.len(), "{out:?}");
            for (row, text) in rows.iter().zip(expected) {
                let plain = strip_ansi(row);
                let text_prefix = format!("\u{258e} {text}");
                assert!(row.starts_with(prefix), "{row:?}");
                assert!(row.ends_with(RESET), "{row:?}");
                assert_eq!(row.matches(RESET).count(), 1, "{row:?}");
                assert_eq!(UnicodeWidthStr::width(plain.as_str()), 60, "{row:?}");
                assert!(plain.starts_with(&text_prefix), "{row:?}");
                assert!(
                    plain[text_prefix.len()..].chars().all(|ch| ch == ' '),
                    "{row:?}"
                );
            }
        }
    }

    #[test]
    fn blockquote_background_reopens_after_inline_resets() {
        let cases = [
            ("> before **bold** after\n", BOLD),
            ("> before `code` after\n", CODE_BG),
            ("> before *italic* after\n", ITALIC),
            ("> before `#!rust let x = 1;` after\n", CODE_BG),
            ("> before [link](https://e.x) after\n", LINK),
            ("> before ~~strike~~ after\n", STRIKE),
        ];
        let restore = format!("{QUOTE_BG}{QUOTE_FG}");
        for (src, style) in cases {
            let out = render_ansi(src).unwrap();
            let row = out.lines().find(|row| row.contains('\u{258e}')).unwrap();
            let plain = strip_ansi(row);
            assert!(row.starts_with(QUOTE_BG), "{row:?}");
            assert!(row.contains(style), "{row:?}");
            assert!(row.contains(" after"), "{row:?}");
            assert_eq!(UnicodeWidthStr::width(plain.as_str()), 60, "{row:?}");
            assert!(row.matches(RESET).count() > 1, "{row:?}");
            for (position, _) in row.match_indices(RESET) {
                let tail = &row[position + RESET.len()..];
                assert!(tail.is_empty() || tail.starts_with(&restore), "{row:?}");
            }
            assert!(row.ends_with(RESET), "{row:?}");
        }
    }

    #[test]
    fn blockquote_code_rows_keep_styles() {
        let expected_markers = ['╭', '│', '│', '│', '╰'];
        let src = "> ```rust hl_lines=\"2\"\n> let first = 1;\n> let second = 2;\n> let third = 3;\n> ```\n";
        let out =
            render_ansi_with_source_and_width(src, None, 4, 24, catppuccin_mocha::get()).unwrap();
        let plain = strip_ansi(&out);
        let rows: Vec<_> = out.lines().filter(|row| row.contains('\u{258e}')).collect();
        assert_eq!(rows.len(), expected_markers.len(), "{out:?}");
        for (row, marker) in rows.iter().zip(expected_markers) {
            let visible = strip_ansi(row);
            assert!(row.starts_with(QUOTE_BG), "{row:?}");
            assert!(row.ends_with(RESET), "{row:?}");
            assert!(
                visible.starts_with(&format!("\u{258e} {marker}")),
                "{row:?}"
            );
            assert_eq!(UnicodeWidthStr::width(visible.as_str()), 60, "{row:?}");
        }
        assert!(plain.contains("let first = 1;"), "{out:?}");
        assert!(plain.contains("let second = 2;"), "{out:?}");
        assert!(plain.contains("let third = 3;"), "{out:?}");
        assert!(out.contains("\x1b[7m"), "{out:?}");
        assert!(out.contains("\x1b[27m"), "{out:?}");
    }

    #[test]
    fn blockquote_does_not_style_following_paragraph() {
        let out =
            render_ansi("> quoted\n\nOutside blockquote.\n\n\u{258e} literal marker\n").unwrap();
        let literal = out.lines().find(|row| row.contains("literal")).unwrap();
        let outside = out.lines().find(|row| row.contains("Outside")).unwrap();
        assert_eq!(outside, "Outside blockquote.");
        assert_eq!(literal, "\u{258e} literal marker");
    }

    #[test]
    fn blockquote_nested_rows_share_padding() {
        let expected = ["▎ outer", "▎ ▎ inner", "▎ ▎ ▎ deepest", "▎ final"];
        let src = "> outer\n>\n> > inner\n> >\n> > > deepest\n>\n> final\n";
        let out = render_ansi(src).unwrap();
        let rows: Vec<_> = out.lines().filter(|row| row.contains('\u{258e}')).collect();
        assert_eq!(rows.len(), expected.len(), "{out:?}");
        for (row, prefix) in rows.iter().zip(expected) {
            let plain = strip_ansi(row);
            assert_eq!(plain.trim_end(), prefix, "{row:?}");
            assert_eq!(UnicodeWidthStr::width(plain.as_str()), 60, "{row:?}");
        }

        let out = render_ansi("> - item\n>\n>   > nested\n").unwrap();
        let nested = out.lines().find(|row| row.contains("nested")).unwrap();
        let plain = strip_ansi(nested);
        assert_eq!(plain.matches('\u{258e}').count(), 2, "{nested:?}");
        assert_eq!(UnicodeWidthStr::width(plain.as_str()), 60, "{nested:?}");
    }

    #[test]
    fn blockquote_padding_respects_display_width() {
        let cases = [
            ("ascii", "x", 57),
            ("combining", "e\u{301}", 57),
            ("emoji", "\u{1f980}", 56),
            ("presentation", "\u{2764}\u{fe0f}", 56),
            ("wide", "\u{4e2d}", 56),
            (
                "zwj",
                "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{200d}\u{1f466}",
                56,
            ),
        ];
        for (name, text, padding) in cases {
            let out = render_ansi(&format!("> {text}\n")).unwrap();
            let row = out.lines().find(|row| row.contains('\u{258e}')).unwrap();
            assert_eq!(
                strip_ansi(row),
                format!("\u{258e} {text}{}", " ".repeat(padding)),
                "{name}"
            );
        }

        let text = "x".repeat(58);
        let out = render_ansi(&format!("> {text}\n")).unwrap();
        let row = out.lines().find(|row| row.contains('\u{258e}')).unwrap();
        assert_eq!(strip_ansi(row), format!("\u{258e} {text}"));
    }

    #[test]
    fn blockquote_preserves_long_lines() {
        let text = format!("start {} end", "x".repeat(80));
        let out = render_ansi(&format!("> {text}\n")).unwrap();
        let rows: Vec<_> = out.lines().filter(|row| row.contains('\u{258e}')).collect();
        assert_eq!(rows.len(), 1, "{out:?}");
        assert_eq!(strip_ansi(rows[0]), format!("\u{258e} {text}"));
        assert!(rows[0].starts_with(QUOTE_BG), "{out:?}");
        assert!(rows[0].ends_with(RESET), "{out:?}");
    }

    #[test]
    fn blockquote_uses_selected_theme_colors() {
        let src = "> before **bold** after\n\nplain\n";
        let cases = [
            (
                catppuccin_latte::get(),
                "\x1b[48;2;218;227;245m",
                "\x1b[38;2;108;111;133m",
                "\x1b[38;2;30;102;245m",
            ),
            (
                catppuccin_mocha::get(),
                "\x1b[48;2;41;45;66m",
                "\x1b[38;2;166;173;200m",
                "\x1b[38;2;137;180;250m",
            ),
        ];
        for (theme, background, foreground, marker) in cases {
            let out = render_ansi_with_source_and_width(src, None, 4, 80, theme).unwrap();
            let row = out.lines().find(|row| row.contains("before")).unwrap();
            assert!(
                row.starts_with(&format!("{background}{marker}\u{258e} {foreground}")),
                "{row:?}"
            );
            assert!(
                row.contains(&format!("{RESET}{background}{foreground} after")),
                "{row:?}"
            );
            assert_eq!(
                UnicodeWidthStr::width(strip_ansi(row).as_str()),
                60,
                "{row:?}"
            );
            assert!(row.ends_with(RESET), "{row:?}");
            assert_eq!(
                out.lines().find(|row| row.contains("plain")).unwrap(),
                "plain"
            );
        }
    }

    #[test]
    fn quote_palette_rejects_invalid_colors() {
        let invalid = ["#12", "#gg0000", "\u{1f49c}ab"];
        for key in ["accent", "bg", "muted"] {
            let mut theme = catppuccin_mocha::get().clone();
            theme.colors.remove(key);
            let error = QuotePalette::new(&theme).unwrap_err().to_string();
            assert!(
                error.contains(key) && error.contains(&theme.name),
                "{error}"
            );
            for value in invalid {
                theme.colors.insert(key.to_owned(), value.to_owned());
                let error = QuotePalette::new(&theme).unwrap_err().to_string();
                assert!(
                    error.contains(key) && error.contains(&theme.name),
                    "{error}"
                );
                assert!(error.contains("#RRGGBB"), "{error}");
            }
        }
    }

    #[test]
    fn quote_palette_rounds_channel_blends() {
        let cases = [
            ("#000000", "#000000", "\x1b[48;2;0;0;0m"),
            ("#050505", "#000000", "\x1b[48;2;1;1;1m"),
            ("#ffffff", "#ffffff", "\x1b[48;2;255;255;255m"),
        ];
        for (accent, background, expected) in cases {
            let mut theme = catppuccin_mocha::get().clone();
            theme.colors.insert("accent".to_owned(), accent.to_owned());
            theme.colors.insert("bg".to_owned(), background.to_owned());
            assert_eq!(QuotePalette::new(&theme).unwrap().background, expected);
        }
    }

    #[test]
    fn unquoted_output_is_unchanged_across_quote_themes() {
        let src = concat!(
            "---\ntitle: Unquoted\n---\n# Heading\n\n",
            "Use `#!rust let value = 1;` with **bold** text.\n\n",
            "```rust\nlet value = 1;\n```\n\n",
            "| a | b |\n|---|---|\n| 1 | 2 |\n\n- item\n"
        );
        let dark =
            render_ansi_with_source_and_width(src, None, 4, 80, catppuccin_mocha::get()).unwrap();
        let light =
            render_ansi_with_source_and_width(src, None, 4, 80, catppuccin_latte::get()).unwrap();
        assert_eq!(dark, light);
    }

    #[test]
    fn nested_list_code_block_terminal_hl_lines() {
        let src = "- x\n\n    ```rust hl_lines=\"2\"\n    let a = 1;\n    let b = 2;\n    ```\n";
        let out = render_ansi(src).expect("render");
        assert_eq!(
            out.matches('\u{258e}').count(),
            1,
            "expected one hl bar in nested terminal block"
        );
    }

    #[test]
    fn rounded_table_borders() {
        let out = render_ansi("| a | b |\n|---|---|\n| 1 | 2 |\n").unwrap();
        assert!(out.contains('╭'));
        assert!(out.contains('╮'));
        assert!(out.contains('╰'));
        assert!(out.contains('╯'));
    }

    #[test]
    fn table_aligns_borders_for_wide_and_zwj_cells() {
        let src = "| a | b |\n|---|---|\n| 🦀 | 中 |\n| x | 👨‍👩‍👧‍👦 |\n";
        let out = render_ansi(src).unwrap();
        let lines: Vec<String> = out
            .lines()
            .map(strip_ansi_for_test)
            .filter(|l| l.contains('╭') || l.contains('│') || l.contains('├') || l.contains('╰'))
            .collect();
        assert_eq!(lines.len(), 6, "expected 6 table lines: {lines:#?}");

        let expected_w = display_width_for_test(&lines[0]);
        assert!(
            lines
                .iter()
                .all(|l| display_width_for_test(l) == expected_w),
            "all table lines must share one display width: {lines:#?}"
        );

        assert_eq!(border_columns_for_test(&lines[0], '╭'), vec![0]);
        assert_eq!(border_columns_for_test(&lines[0], '┬'), vec![5]);
        assert_eq!(border_columns_for_test(&lines[0], '╮'), vec![10]);
        assert_eq!(border_columns_for_test(&lines[1], '│'), vec![0, 5, 10]);
        assert_eq!(border_columns_for_test(&lines[2], '├'), vec![0]);
        assert_eq!(border_columns_for_test(&lines[2], '┼'), vec![5]);
        assert_eq!(border_columns_for_test(&lines[2], '┤'), vec![10]);
        assert_eq!(border_columns_for_test(&lines[3], '│'), vec![0, 5, 10]);
        assert_eq!(border_columns_for_test(&lines[4], '│'), vec![0, 5, 10]);
        assert_eq!(border_columns_for_test(&lines[5], '╰'), vec![0]);
        assert_eq!(border_columns_for_test(&lines[5], '┴'), vec![5]);
        assert_eq!(border_columns_for_test(&lines[5], '╯'), vec![10]);
    }

    #[test]
    fn task_list_markers() {
        let out = render_ansi("- [x] done\n- [ ] todo\n").unwrap();
        assert!(
            out.contains('\u{F05E1}'),
            "checked nerd-font icon U+F05E1 missing: {out:?}"
        );
        assert!(
            out.contains('\u{F0130}'),
            "unchecked nerd-font icon U+F0130 missing: {out:?}"
        );
        assert!(
            !out.contains('☒') && !out.contains('☐'),
            "legacy ballot box glyphs leaked: {out:?}"
        );
    }

    #[test]
    fn plain_bullet_list_not_decorated_with_task_icons() {
        let out = render_ansi("- alpha\n- beta\n").unwrap();
        assert!(out.contains('•'), "bullet missing: {out:?}");
        assert!(
            !out.contains('\u{F05E1}') && !out.contains('\u{F0130}'),
            "task icons should not appear for plain bullets: {out:?}"
        );
    }

    #[test]
    fn image_renders_alt_text_placeholder() {
        let out = render_ansi("![cover](./x.png)\n").unwrap();
        assert!(out.contains("[image: cover]"), "got: {out}");
    }

    #[test]
    fn fenced_code_has_rounded_frame() {
        let out = render_ansi("```rust\nfn main() {}\n```\n").unwrap();
        assert!(out.contains("╭"));
        assert!(out.contains("rust"));
        assert!(out.contains("╯"));
    }

    #[test]
    fn fenced_code_rows_have_right_border_at_fixed_width() {
        let width = 24usize;
        let out = render_ansi_with_source_and_width(
            "```rust\nlet message = \"abcdefghijklmnopqrstuvwxyz\";\n```\n",
            None,
            4,
            width,
            catppuccin_mocha::get(),
        )
        .unwrap();
        let rows = code_frame_rows(&out);

        assert!(rows.len() > 3, "long code line should wrap: {out:?}");
        for (idx, row) in rows.iter().enumerate() {
            assert_eq!(code_visible_width(row), width, "row {idx} width: {row:?}");
            let visible = strip_ansi_for_test(row);
            let first = visible.chars().next().unwrap();
            let last = visible.chars().last().unwrap();
            match idx {
                0 => assert_eq!((first, last), ('╭', '╮'), "top row: {visible:?}"),
                n if n + 1 == rows.len() => {
                    assert_eq!((first, last), ('╰', '╯'), "bottom row: {visible:?}");
                }
                _ => assert_eq!((first, last), ('│', '│'), "body row: {visible:?}"),
            }
        }
    }

    #[test]
    fn fenced_code_soft_wraps_unbroken_tokens_inside_border() {
        let width = 20usize;
        let out = render_ansi_with_source_and_width(
            "```\nabcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ\n```\n",
            None,
            4,
            width,
            catppuccin_mocha::get(),
        )
        .unwrap();
        let body_rows: Vec<_> = code_frame_rows(&out)
            .into_iter()
            .filter(|row| strip_ansi_for_test(row).starts_with('│'))
            .collect();

        assert!(
            body_rows.len() >= 3,
            "unbroken token should hard-wrap: {out:?}"
        );
        for row in body_rows {
            let visible = strip_ansi_for_test(row);
            assert_eq!(code_visible_width(row), width, "wrapped row width: {row:?}");
            assert!(visible.starts_with('│'), "missing left border: {visible:?}");
            assert!(visible.ends_with('│'), "missing right border: {visible:?}");
        }
    }

    #[test]
    fn highlighted_fenced_code_reopens_body_sgr_on_wrapped_rows() {
        let width = 24usize;
        let out = render_ansi_with_source_and_width(
            "```rust\nlet message = \"abcdefghijklmnopqrstuvwxyz\";\n```\n",
            None,
            4,
            width,
            catppuccin_mocha::get(),
        )
        .unwrap();
        let body_rows: Vec<_> = code_frame_rows(&out)
            .into_iter()
            .filter(|row| strip_ansi_for_test(row).starts_with('│'))
            .collect();

        assert!(
            body_rows.len() >= 2,
            "highlighted line should wrap: {out:?}"
        );
        let body_sgr = first_non_frame_sgr(body_rows[0]).expect("syntect body SGR");
        assert_ne!(
            body_sgr, MUTED,
            "test must pin body styling, not frame styling"
        );

        for row in body_rows.iter().skip(1).filter(|row| {
            strip_ansi_for_test(row)
                .chars()
                .any(|c| c.is_alphanumeric())
        }) {
            assert!(
                row.contains(&body_sgr),
                "continuation row did not reopen body SGR {body_sgr:?}: {row:?}"
            );
        }
    }

    #[test]
    fn code_block_expands_tabs() {
        let src = "```\n\tindented\n```\n";
        let out = render_ansi_with_source(src, None, 4, catppuccin_mocha::get()).unwrap();
        assert!(out.contains("    indented"), "got: {out}");
        let out2 = render_ansi_with_source(src, None, 2, catppuccin_mocha::get()).unwrap();
        assert!(out2.contains("  indented"), "got: {out2}");
    }

    fn border_columns_for_test(line: &str, border: char) -> Vec<usize> {
        let mut cols = Vec::new();
        let mut col = 0usize;
        for g in line.graphemes(true) {
            if g.starts_with(border) && g.chars().count() == 1 {
                cols.push(col);
            }
            col += display_width_for_test(g);
        }
        cols
    }

    fn display_width_for_test(s: &str) -> usize {
        s.graphemes(true)
            .map(|g| {
                if g.chars()
                    .any(|c| UnicodeWidthChar::width(c).unwrap_or(0) >= 2)
                {
                    2
                } else {
                    g.chars()
                        .map(|c| UnicodeWidthChar::width(c).unwrap_or(0))
                        .sum()
                }
            })
            .sum()
    }

    fn ansi_sgrs_for_test(input: &str) -> Vec<String> {
        let mut sgrs = Vec::new();
        let mut chars = input.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch != '\x1b' || chars.next() != Some('[') {
                continue;
            }
            let mut sgr = String::from("\x1b[");
            for next in chars.by_ref() {
                sgr.push(next);
                if next == 'm' {
                    sgrs.push(sgr);
                    break;
                }
                if next.is_ascii_alphabetic() {
                    break;
                }
            }
        }
        sgrs
    }

    fn code_frame_rows(out: &str) -> Vec<&str> {
        out.lines()
            .filter(|line| {
                let visible = strip_ansi_for_test(line);
                visible.starts_with('╭') || visible.starts_with('│') || visible.starts_with('╰')
            })
            .collect()
    }

    fn first_non_frame_sgr(input: &str) -> Option<String> {
        ansi_sgrs_for_test(input)
            .into_iter()
            .find(|sgr| sgr != MUTED && sgr != RESET)
    }

    fn strip_ansi_for_test(input: &str) -> String {
        let mut out = String::new();
        let mut chars = input.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\x1b' && chars.next() == Some('[') {
                for next in chars.by_ref() {
                    if next.is_ascii_alphabetic() {
                        break;
                    }
                }
            } else {
                out.push(ch);
            }
        }
        out
    }
}
