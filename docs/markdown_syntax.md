# Markdown syntax

mdview supports [CommonMark](https://spec.commonmark.org/), GFM tables, task lists, strikethrough, and autolinks,
plus the built-ins below. Replace placeholder words such as `text`, `lang`, `TeX`, and `source` with your content.

## Headings

```markdown
# Level 1
## Level 2
### Level 3
#### Level 4
##### Level 5
###### Level 6

Level 1
========

Level 2
-------
```

## Inline text and breaks

| Syntax | Meaning |
|--------|---------|
| `*text*` or `_text_` | Emphasis |
| `**text**` or `__text__` | Strong emphasis |
| `***text***` | Combined emphasis |
| `~~text~~` | Strikethrough |
| `` `code` `` | Literal inline code |
| `` `#!lang code` `` | Syntax-highlighted inline code |
| `\*`, `\_`, `\$` | Escaped punctuation |
| `&amp;`, `&#65;` | HTML entities |

A blank line separates paragraphs. Two trailing spaces or a backslash before a newline create a hard break.
An ordinary newline is a soft break; terminal output turns both kinds into newlines.
Raw HTML such as `<sub>text</sub>` is allowed on the page, not sanitized; terminal output prints the tags.

For `#!lang code`, use a known language and nonempty code in a paragraph; highlighting removes the marker.
Heading, table-cell, and linked code stay ordinary inline code.

## Lists, quotes, and rules

```markdown
- Bullet
  - Nested bullet
1. Ordered item
- [ ] Open task
- [x] Finished task

> Quote
> > Nested quote

---
```

Bullet markers: `-`, `+`, or `*`. Indentation nests items; blank lines create loose lists.
The page preserves an ordered list's starting number; terminal numbering starts at one.

## Tables

```markdown
| Left | Centre | Right |
|:-----|:------:|------:|
| text | text | text |
```

Cells accept inline syntax. Escape a cell's pipe as `\|`.

## Links, images, and footnotes

```markdown
[text](https://example.com "title")
[text][ref]
<https://example.com>
https://example.com
![alt](picture.png)
text[^note]

[ref]: https://example.com
[^note]: Footnote text.
```

Reference definitions and footnote definitions belong on separate lines.
The native window resolves local images relative to the document; `--serve-only` lacks that native-file protocol.
Terminal images are text, and terminal links include their destination.

## Code blocks and highlighting

````markdown
```[lang] [hl_lines="l1 l2-l3"]
code
```
````

Bracketed header parts are optional: omit the brackets and substitute a language and line numbers.
`hl_lines` marks positive, one-based lines and inclusive ascending ranges; double quotes and lower-case spelling
are required. Invalid entries are ignored. The page uses line backgrounds; the terminal uses reverse video and a bar.

Tilde fences (`~~~`) and four-space indented blocks also work. Unknown or absent language hints use plain text.
Highlighting uses the shipped syntax set, not language validation.
Aliases: `csharp` = C#; `http` = HTTP request/response; `jsonc` = JSON; `powershell`, `ps1`, `pwsh` = PowerShell.
Alias matching ignores case.

Fences can nest inside lists/quotes. A `markdown` fence displays source, not a nested preview;
use a longer outer fence to include shorter fences literally.

## YAML frontmatter

```yaml
---
title: text
subtitle: text
author: name
date: YYYY-MM-DD
tags: [tag]
draft: true
---
```

Place an object between exact `---` lines at the document's start; LF and CRLF are accepted.
`title`, `date`, `author`, and `tags` populate the card. `author` can also be an object with `name`;
`subtitle` takes precedence over `description`. Metadata is not mdview configuration.
The page shows `draft` and extra fields/groups; the terminal omits the draft badge, unknown top-level scalars,
and top-level array groups. Invalid or non-object closed YAML can disappear without a card. No TOML `+++` form.

## Math

````markdown
$TeX$
$$TeX$$
$`TeX`$

```math
TeX
```
````

`math` matches the first fence token, ignoring case; trailing tokens are ignored. `latex` and `tex` are not aliases.
Use a `math` fence for multi-line TeX such as matrices. See [KaTeX syntax](https://katex.org/docs/supported.html).
The page typesets formulas; terminal inline/dollar math stays literal TeX. Fenced terminal math converts to Unicode
where possible, with a boxed-source fallback.

## Diagrams and charts

````markdown
```type
source
```
````

| `type` | `source` | Fence matching |
|--------|----------|----------------|
| `drawio` | [Draw.io XML](https://www.drawio.com/doc/faq/diagram-source-edit) | First token's colon-separated head; case-insensitive |
| `mermaid` | [Mermaid syntax](https://mermaid.js.org/intro/) | First token; case-insensitive |
| `plotly` | [Plotly JSON](https://plotly.com/javascript/reference/) with `data` and optional `layout` | Entire trimmed info string; case-insensitive |

`draw.io` is not an alias. `drawio:scale=...` does not guarantee visible scale control.
`plotly` accepts no extra header metadata; input `config` is not a general configuration interface.

## Surface limits

- Math, Mermaid, Draw.io, and Plotly need their external browser libraries; offline or invalid input may leave
  source, placeholders, or warnings.
- Terminal Mermaid is source text. Draw.io/Plotly depend on a sidecar, whose output is not guaranteed diagram graphics;
  a missing command falls back to source. The sidecar built from this repository does not currently give working
  diagrams, and the terminal can print its raw JSON instead, so leave `mdview-sidecar` off your `PATH`.
- Tables/code frames are rounded. Terminal task glyphs depend on the font; footnotes are textual.
- Heading anchors depend on the page's configured table of contents. The Neovim bridge has no connected renderer.
- Description lists, emoji shortcodes, greentext, heading attributes, spoilers, superscript/underline shorthand,
  and wikilinks are not enabled extensions.
