# Themes

## Choose a preset

`mdview` ships built-in Catppuccin presets. Theme selection is driven by the
`[theme]` section of `config.toml` — set `mode` (`auto` | `light` | `dark`) and
the `light` / `dark` preset names:

```toml
[theme]
mode = "auto"
light = "catppuccin-latte"
dark = "catppuccin-mocha"
```

`auto` reads the Windows app theme each time mdview renders a file. If it cannot read it, including on other systems,
it uses the `dark` preset; set `mode = "light"` to use the light one.

The built-in presets are `catppuccin-latte` and `catppuccin-mocha`.

mdview reads `config.toml` from `mdview/` in `XDG_CONFIG_HOME` when that variable is set and not empty. Otherwise it
uses `.config/mdview/` in your home folder (`HOME`, or `USERPROFILE` when `HOME` is not set). If none of these gives
a folder, or the file is missing, mdview uses the defaults.

Custom theme files are not supported.

## Switch between light and dark

In the desktop window, right-click and choose **Switch to Light theme** or **Switch to Dark theme**, or press the key
bound to `toggle-theme` in the `[keymap]` section of `config.toml`. This switches between your `light` and `dark`
presets in that window only; it does not change `config.toml`.

## Terminal colors

Terminal blockquote panels blend the selected preset's accent into its background, with themed muted text.
This follows mdview's configured light/dark selection rather than querying the terminal emulator's colors.
