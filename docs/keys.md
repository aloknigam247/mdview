# Keys

## Desktop window

Press `?` to list the shortcut actions and their keys; `?` or `Esc` closes the list.
Hold `Ctrl` and turn the mouse wheel to zoom. `Esc` also closes an open table of contents.

Other shortcuts are off until you bind them in the `[keymap]` section of `config.toml`
([where that file lives](themes.md#choose-a-preset)):

```toml
[keymap]
quit = "Ctrl+Q"
toggle-theme = "Ctrl+T"
toggle-toc = "Ctrl+G"
```

A binding is optional modifiers (`Ctrl`, `Shift`, `Alt`, `Super`) and one key joined by `+`. Keys are `A`-`Z`,
`0`-`9`, punctuation such as `;` (but not `+`, which joins the parts), `Down`, `Up`, `Left`, `Right`, `Enter`, `Tab`,
`Esc`, `Space`, `Backspace`, `Delete`, `Home`, `End`, `PageUp`, `PageDown` and `F1`-`F12`. For a shifted character,
write the character the key produces, such as `Shift+!` rather than `Shift+1` on a US keyboard. Leave `?` and `Esc`
unbound: `?` already opens the shortcut list and `Esc` closes the table of contents, so a binding on either would do
two things at once.

| Action | What it does |
|--------|--------------|
| `quit` | Close the window |
| `toggle-bionic` | Turn bionic reading on or off |
| `toggle-codemap` | Show or hide the minimap at the right edge; a narrow window always hides it |
| `toggle-theme` | Switch between light and dark |
| `toggle-toc` | Show or hide the table of contents |

Every action is also in the right-click menu. Restart mdview after you edit `config.toml`.

## Terminal pager

Press `?` in the pager to see the default keys:

| Keys | What they do |
|------|--------------|
| `j` / `k` / `Down` / `Up` | Scroll one line |
| `Space` / `b` / `PgDn` / `PgUp` | Scroll one page |
| `gg` / `G` | Go to the top or bottom |
| `/` | Search; `Enter` runs it, `n` / `N` move between matches |
| `F` | Turn follow mode on (jumps to the end) or off; it does not show later edits to the file |
| `q` / `Ctrl-C` | Quit |

To change them, create `mdview/keymap.toml` in your user config folder (`%APPDATA%` on Windows; `$XDG_CONFIG_HOME`,
or `~/.config` when it is not set, on Linux; `~/Library/Application Support` on macOS):

```toml
[bindings]
"x" = "quit"
"d" = "page_down"
```

Actions: `bottom`, `help`, `line_down`, `line_up`, `page_down`, `page_up`, `quit`, `search_next`, `search_prev`,
`search_start`, `toggle_follow` and `top`. Write keys as single characters (`x`, `G`, `/`), `space`, `C-` plus a letter
for `Ctrl` (`C-c`), `Up`, `Down`, `PgUp`, `PgDn`, `Home` or `End`; names are case-sensitive, and other names never
match. A binding for a new key adds to the defaults above; a binding for a default key replaces it. `gg` always goes
to the top, and `g` cannot be rebound. The `?` list always shows the defaults, not your changes.

If the file has an unknown action or is not valid TOML, the pager does not start and prints the error; fix or remove
the file.
