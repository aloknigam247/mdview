# Install

## Requirements

You need Rust with Cargo; [rustup](https://rustup.rs/) installs both.

On Windows, the build also needs the MSVC build tools and the Windows SDK, which the Visual Studio Build Tools
installer provides. The desktop window needs the Microsoft Edge WebView2 Runtime, which current Windows versions
usually include.

On Linux, the build also needs GTK and WebKitGTK development packages, even if you only use the terminal;
see [wry's platform notes](https://github.com/tauri-apps/wry#linux-dependencies).

## Install with cargo

```sh
git clone https://github.com/aloknigam247/mdview
cd mdview
cargo install --locked --path apps/mdview
```

This puts `mdview` in Cargo's bin folder, which is usually on your `PATH`.

## Build without installing

From the same clone:

```sh
cargo build --release --locked -p mdview
```

The resulting binary is `target/release/mdview` (`.exe` on Windows). Run it by that path, or add the folder to your
`PATH`.
