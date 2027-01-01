# mdview

> Read Markdown, code and diagrams in a desktop window, or stay in your terminal to page through a file.

![mdview screenshot](docs/screenshots/hero.png)

See [Markdown syntax](docs/markdown_syntax.md) for supported features and
[surface limits](docs/markdown_syntax.md#surface-limits) for diagrams and editor integration.

## Start

### Install with cargo

```sh
git clone https://github.com/aloknigam247/mdview
cd mdview
cargo install --locked --path apps/mdview
```

This puts `mdview` in Cargo's bin folder, which is usually on your `PATH`.

### Build from source

From the same clone, to build without installing:

```sh
cargo build --workspace --release
```

The resulting binary is `target/release/mdview` (`.exe` on Windows). Run it by that path, or add the folder to your
`PATH`.

### Optional: terminal diagrams

In the terminal, Draw.io and Plotly blocks use a separate `mdview-sidecar` program. Build it with
[Bun](https://bun.sh) from the clone:

```sh
cd sidecar
bun install
bun build --compile ./src/index.ts --outfile ../target/release/mdview-sidecar
cd ..
```

mdview looks for `mdview-sidecar` on your `PATH`, so add `target/release` to it. Terminal Mermaid stays source text;
see [surface limits](docs/markdown_syntax.md#surface-limits).

### Open a file

```sh
# Desktop (default)
mdview README.md

# Terminal pager
mdview --terminal README.md

# Pipe-friendly (no pager)
mdview --terminal --no-pager README.md | less -R

# Watch a file for changes in the terminal
mdview --terminal --no-pager --watch README.md
```

`--watch` works only with `--terminal`. With the pager, mdview starts watching after you close it and opens it again
when the file changes; with `--no-pager`, mdview prints the file again after each change. If the file cannot be read,
mdview stops watching. In the desktop window, right-click and choose **Reload** to show changes to the file.

## Gallery

All of the following are rendered from a single file —
[`fixtures/showcase.md`](./fixtures/showcase.md) — which you can open with
`mdview fixtures/showcase.md` to see them live.

### GFM core

| | |
|---|---|
| **Inline styles** — bold, italic, strikethrough, inline code, links, autolinks, `<sub>` / `<sup>` | ![inline styles](docs/screenshots/inline-styles.png) |
| **Lists** — bullet, ordered, deeply nested, task-list checkboxes | ![lists](docs/screenshots/lists.png) |
| **Tables** — GFM with left / center / right alignment and rounded corners | ![tables](docs/screenshots/tables.png) |
| **Blockquote** — accent bar + rounded container | ![blockquote](docs/screenshots/blockquote.png) |

### Extensions

| | |
|---|---|
| **Syntax highlight** — via `syntect`, server-rendered into inline-styled spans | ![code highlight](docs/screenshots/code-highlight.png) |
| **Math** — `$…$` inline, `$$…$$` display, ` ```math ` fenced blocks — rendered by KaTeX | ![math](docs/screenshots/math.png) |
| **Mermaid** — flowcharts, sequence, class, state diagrams | ![mermaid](docs/screenshots/mermaid.png) |
| **Draw.io** — embedded `<mxfile>` XML in a fenced block | ![drawio](docs/screenshots/drawio.png) |
| **Plotly** — JSON chart specs in a fenced block, interactive | ![plotly](docs/screenshots/plotly.png) |

### Layout

No fixed page width — mdview grows horizontally for long lines / wide content:

![wide content](docs/screenshots/wide-content.png)


## More

- [Markdown syntax](docs/markdown_syntax.md): supported features and surface limits
- [Themes](docs/themes.md): presets, light and dark switching, and terminal colors
- [Neovim plugin](docs/neovim.md): setup, commands, and options
- [Contributing](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md): how to change mdview

## License

MIT © mdview contributors. See [LICENSE](./LICENSE).