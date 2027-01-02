# mdview

> Read Markdown with its code, math and diagrams in a clean desktop window, or page through it without leaving your
> terminal.

![mdview screenshot](docs/screenshots/hero.png)

## Features

- **See the whole document rendered:** tables, highlighted code, math, Mermaid, Draw.io and Plotly in the desktop
  window, as in the gallery below.
- **Stay in your terminal:** page and search through a file, or print it in color for other tools.
- **Find your way in long files:** a table of contents and a minimap at the right edge.
- **Read comfortably in light or dark:** Catppuccin themes that follow the Windows app theme and switch from the
  right-click menu.
- **See your edits:** reload the window, or let the terminal follow the file as you save.
- **Fit wide content:** wide code and tables widen the page instead of being squeezed.
- **Make it yours:** zoom with `Ctrl` and the mouse wheel, bionic reading from the right-click menu, and your own
  shortcuts.

### Gallery

Each image below comes from [`fixtures/showcase.md`](fixtures/showcase.md), which you can open after the steps in
[Start](#start).
Math, Mermaid, Draw.io and Plotly load from the internet, so they need a connection. The terminal does not draw
diagrams; see [surface limits](docs/markdown_syntax.md#surface-limits) for what it shows instead.

| | |
|---|---|
| **Inline styles:** bold, italic, strikethrough, inline code, links, `<sub>` / `<sup>` | ![inline styles](docs/screenshots/inline-styles.png) |
| **Lists:** bullets, numbers, nesting and task checkboxes | ![lists](docs/screenshots/lists.png) |
| **Tables:** left, center and right alignment with rounded corners | ![tables](docs/screenshots/tables.png) |
| **Quotes:** an accent bar in a rounded box | ![blockquote](docs/screenshots/blockquote.png) |
| **Code:** syntax highlighting for many languages | ![code highlight](docs/screenshots/code-highlight.png) |
| **Math:** inline `$…$`, display `$$…$$` and `math` blocks | ![math](docs/screenshots/math.png) |
| **Mermaid:** flowcharts, sequence, class and state diagrams | ![mermaid](docs/screenshots/mermaid.png) |
| **Draw.io:** diagrams from `drawio` blocks | ![drawio](docs/screenshots/drawio.png) |
| **Plotly:** interactive charts from JSON | ![plotly](docs/screenshots/plotly.png) |
| **Wide content:** no fixed page width | ![wide content](docs/screenshots/wide-content.png) |

## Start

Install [Rust](https://rustup.rs/), then build and install mdview. On Windows and Linux, first add the build tools
listed in [Install](docs/install.md#requirements).

```sh
git clone https://github.com/aloknigam247/mdview
cd mdview
cargo install --locked --path apps/mdview
```

From the clone, open the showcase to see what mdview can do:

```sh
mdview fixtures/showcase.md
```

## Usage

### Open a file

Pass the file name; mdview opens it in its own window and gives your terminal back.

```sh
mdview notes.md
```

### Read in the terminal

Add `--terminal` to page through the file. Use the arrow keys or `Space` to move, `/` to search, `n` for the next
match and `q` to quit.

```sh
mdview --terminal notes.md
```

### Send the output to another tool

Add `--no-pager` to print the rendered file and exit.

```sh
mdview --terminal --no-pager notes.md | less -R
```

### See changes after you save

`--watch` works only with `--terminal`. In the desktop window, right-click and choose **Reload** to show changes.

```sh
mdview --terminal --no-pager --watch notes.md
```

### Switch between light and dark

Right-click the window and choose **Switch to Light theme** or **Switch to Dark theme**. To choose the theme mdview
starts with, see [Themes](docs/themes.md).

### Jump to a heading

Right-click and choose **Show TOC**, then click a heading. The table of contents appears when the file has at least
two headings of levels 1 to 3, by default.

### Find the keys

In the pager, press `?` to list its keys. In the window, press `?` to list the shortcut actions; they have no keys
until you set them in the settings file, as shown in [Keys](docs/keys.md).

## More

- [Install](docs/install.md): requirements and building without installing
- [Keys](docs/keys.md): window shortcuts and pager keys, and how to change them
- [Markdown syntax](docs/markdown_syntax.md): everything you can write, and what each view shows
- [Themes](docs/themes.md): presets, the settings file, and terminal colors
- [Neovim plugin](docs/neovim.md): work in progress; it does not show a preview
- [Contributing](CONTRIBUTING.md): how to change mdview

## License

MIT © mdview contributors. See [LICENSE](./LICENSE).
