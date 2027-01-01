# Neovim plugin

To read a buffer, save it and open the file with `mdview <file>`. The plugin streams text; it does not open
a preview. See [surface limits](markdown_syntax.md#surface-limits).

The current `mdview --nvim-socket` exits right after it opens the socket, so the plugin cannot keep a connection.
Buffer updates and `:Mdview refresh_cache` have no visible effect. The plugin also sends the theme's `version` as a
table, while mdview expects text and closes the connection on that frame, so the default setup would stop even with
a running listener. The setup below is a reference for work on the plugin and its transport.

## Install

This repository is itself a Neovim plugin: `lua/mdview/` ships alongside the
Rust crates and the binary. The plugin spawns `mdview --nvim-socket <path>` and
streams the current buffer over a Unix socket (Windows named pipe) using
length-prefixed msgpack frames, debounced ~100 ms on `TextChanged` /
`TextChangedI`. Colorscheme changes send the theme again.

Requirements: Neovim >= 0.10 and the `mdview` binary on `PATH`.

Commands are registered when you call `require("mdview").setup({})`. With
[lazy.nvim](https://github.com/folke/lazy.nvim), `opts` does that for you:

```lua
{
  "aloknigam247/mdview",
  build = "cargo install --locked --path apps/mdview",
  ft = { "markdown" },
  opts = {
    debounce_ms = 100,
    cmd = "mdview",
    theme_from_colorscheme = true,
  },
}
```

For local development, point `dir` at your checkout:

```lua
{
  dir = "~/code/mdview",
  ft = "markdown",
  opts = {},
}
```

Without a plugin manager, call `setup` yourself (e.g. in `init.lua`):

```lua
require("mdview").setup({})
```

## Commands

The current `mdview` does not receive what these commands send; see the note at the top.

```vim
:MdView [file]         " start or stop buffer streaming for the current (or given) buffer
:MdViewStop            " stop streaming
:Mdview refresh_cache  " send the theme again and ask mdview to rebuild its cached theme
```

## Options

| key | default | description |
|---|---|---|
| `debounce_ms` | `100` | Delay between buffer edits and the next update sent to mdview. |
| `cmd` | `"mdview"` | Path or name of the mdview binary. |
| `socket_path` | `nil` | Custom socket/pipe path. Auto-generated if unset. On Unix, mdview deletes any existing file at this path, so leave it unset or use a new path. |
| `theme_from_colorscheme` | `true` | Send your nvim colorscheme to mdview. |
