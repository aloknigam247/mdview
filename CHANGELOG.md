## [1.1.1](https://github.com/aloknigam247/mdview/compare/v1.1.0...v1.1.1) (2026-12-29)

### Fixed

* **ai:** prioritize correctness in logic reviews ([#104](https://github.com/aloknigam247/mdview/issues/104)) ([485d90c](https://github.com/aloknigam247/mdview/commit/485d90c221c1ed8da32bbe98b0bbfa7c6936aae6))
* **ai:** require review worktree ([#105](https://github.com/aloknigam247/mdview/issues/105)) ([13473cf](https://github.com/aloknigam247/mdview/commit/13473cf9ed449c66c2375662367f22beef1d40ec))
* **ai:** run code-review lenses as rubber-duck ([#101](https://github.com/aloknigam247/mdview/issues/101)) ([dac1283](https://github.com/aloknigam247/mdview/commit/dac1283bbbba5ff7b899d95b0489d7ded3dc65b7))

## [1.1.0](https://github.com/aloknigam247/mdview/compare/v1.0.3...v1.1.0) (2026-11-22)

### Added

* **ai:** add mdview code review workflow ([#100](https://github.com/aloknigam247/mdview/issues/100)) ([b9a7394](https://github.com/aloknigam247/mdview/commit/b9a7394da276894ee8aa2cda437891ac918ce594))

## [1.0.3](https://github.com/aloknigam247/mdview/compare/v1.0.2...v1.0.3) (2026-11-01)

### Fixed

* **terminal:** fill themed blockquote panels ([6e2698e](https://github.com/aloknigam247/mdview/commit/6e2698ef23b6ca3f3525a51be647378cd743811a)), closes [#19](https://github.com/aloknigam247/mdview/issues/19)

## [1.0.2](https://github.com/aloknigam247/mdview/compare/v1.0.1...v1.0.2) (2026-10-24)

### Fixed

* **ai:** bound triage source complexity ([#89](https://github.com/aloknigam247/mdview/issues/89)) ([5b1a416](https://github.com/aloknigam247/mdview/commit/5b1a416654e89ca338bba1886b019d912599125e))

## [1.0.1](https://github.com/aloknigam247/mdview/compare/v1.0.0...v1.0.1) (2026-10-19)

### Fixed

* **drawio:** preserve viewer container class ([8544ea2](https://github.com/aloknigam247/mdview/commit/8544ea2dfa22b9daf260d0d52ac03e58f6c4ad64)), closes [#6](https://github.com/aloknigam247/mdview/issues/6)

## 1.0.0 (2026-10-13)

### Added

* add triage skill for creating GitHub issues ([6873caa](https://github.com/aloknigam247/mdview/commit/6873caa22590543f853939fce3ed5c0247091a37))
* **app:** re-render on reload via swappable HtmlStore ([9766da5](https://github.com/aloknigam247/mdview/commit/9766da529f5d6a974acc53b339926e85aa6e2157))
* **app:** real render pipeline + wry GUI (drop Tauri) ([920273e](https://github.com/aloknigam247/mdview/commit/920273ed179ebc454ba4fa1dae30ec2074c94acd))
* **app:** Tauri v2 + CLI + webview bundle (Unit 15) ([5ca19f4](https://github.com/aloknigam247/mdview/commit/5ca19f48296fd5fad402c89186e0f3d4432e28e1))
* **app:** TOC element + Ctrl+Q dispatch + windows mdview:// scheme ([46cf602](https://github.com/aloknigam247/mdview/commit/46cf602dc58da00157c1b559beb7914f89ca346a))
* **app:** wire 5 built-in extensions via mdview-core ([f8d7280](https://github.com/aloknigam247/mdview/commit/f8d72804aa094a060d66fe983b12cf1df4199d38))
* **app:** wire Fluent task icons into the mdview app pipeline ([58e0e9f](https://github.com/aloknigam247/mdview/commit/58e0e9f1196bb983c232e1ebf851d78cb28d6730))
* **app:** wire frontmatter ext, icon build, app deps ([955146c](https://github.com/aloknigam247/mdview/commit/955146c8788bbeb606fbdc280efb65d9756d764b))
* **cli:** reject binary input files ([#65](https://github.com/aloknigam247/mdview/issues/65)) ([508cf1e](https://github.com/aloknigam247/mdview/commit/508cf1e296e9dfb1a2d56e2644414d2384a1ac8a)), closes [#15](https://github.com/aloknigam247/mdview/issues/15)
* **cli:** show help when no FILE and no --nvim-socket given ([ac3a0e8](https://github.com/aloknigam247/mdview/commit/ac3a0e86a9203fbedd87c865eb82bdee7d3ef8ba))
* **cli:** user-friendly error for missing or unreadable FILE ([eaddcdf](https://github.com/aloknigam247/mdview/commit/eaddcdf4b109feaf23157315c87a02f23139e551))
* **codeblock:** add language alias csharp -> C# ([1dcf944](https://github.com/aloknigam247/mdview/commit/1dcf9443ea8910d23ce467711f35cf90d3f5bbc0))
* **codeblock:** bundle PowerShell syntax (powershell/ps1/pwsh) ([fd52e67](https://github.com/aloknigam247/mdview/commit/fd52e67d0ca59dd29102dca7b0727e00155a0c05)), closes [#2](https://github.com/aloknigam247/mdview/issues/2) [#5](https://github.com/aloknigam247/mdview/issues/5)
* **codeblock:** copy-to-clipboard button on codeblocks ([91b88e1](https://github.com/aloknigam247/mdview/commit/91b88e19220010bff21c7dfaeaf9c221e9cebe63))
* **codeblock:** highlight lines via hl_lines attribute ([70e4577](https://github.com/aloknigam247/mdview/commit/70e45770dc10cdf57f78fddec44ff942f115ed0e)), closes [#1](https://github.com/aloknigam247/mdview/issues/1)
* **config:** add [code] tab_width setting for terminal and UI ([866f333](https://github.com/aloknigam247/mdview/commit/866f3334d2a7d3f24410a4954b7cdd6095bfeabe))
* **config:** add mdview-config crate with keymap + error reporting ([ba39ad0](https://github.com/aloknigam247/mdview/commit/ba39ad0d983537b9b3153aaf62fbff690c38f9a0))
* **config:** add toc.levels with hard-fail validation ([74d8771](https://github.com/aloknigam247/mdview/commit/74d87714ebab283303a85d9e38ef3b74fef7daef))
* **config:** hard-fail on config errors before launching UI ([3c6ab0e](https://github.com/aloknigam247/mdview/commit/3c6ab0e441e2cb46c2293433dada3db9824ef50a))
* **core:** pre_render trait methods + RenderCtx.frontmatter/source_dir ([a98ac49](https://github.com/aloknigam247/mdview/commit/a98ac49b70658b0d03cb45da07fb6f723519c660))
* **core:** scaffold workspace, mdview-core, fixtures, CLAUDE.md ([3326b36](https://github.com/aloknigam247/mdview/commit/3326b3610465502a85d4ca6a6276983649d8f243))
* **d2:** add d2 diagram extension via local d2 CLI ([2addc7d](https://github.com/aloknigam247/mdview/commit/2addc7dda26182c5ba7cde564d5337f2e5e3c632))
* **diagrams:** unify missing-tool fallback for mermaid/plotly/drawio ([5fd4ecc](https://github.com/aloknigam247/mdview/commit/5fd4ecc7f4f4782ef5d5495442647bb03032b7a7))
* **ext-drawio:** add drawio fenced-block extension ([d9765be](https://github.com/aloknigam247/mdview/commit/d9765be5fc172ed70f6526c6fcbea0df3ad750d9))
* **ext-frontmatter:** YAML frontmatter hero card ([6776e1b](https://github.com/aloknigam247/mdview/commit/6776e1b849a961fd47fbfccd8b0366ae05e5d56f))
* **ext-highlight:** add syntect-backed code highlighting extension ([3559185](https://github.com/aloknigam247/mdview/commit/3559185803dcc53fca9ff1d1e7b7a6f3fddcc031))
* **ext-math:** add math extension with KaTeX HTML + latex2mathml terminal ([704bf19](https://github.com/aloknigam247/mdview/commit/704bf19cece111984161bf1ba20328132e316553))
* **ext-mermaid:** add Mermaid diagram extension (unit 8) ([068068a](https://github.com/aloknigam247/mdview/commit/068068aa9f1ced2b4d08315a5b5cd646c005f872))
* **ext-plotly:** compile-in plotly fenced-block extension ([b1b6398](https://github.com/aloknigam247/mdview/commit/b1b63981d3e70f076afaab18d8f0209e8b5bf139))
* **help:** centered keymap help overlay (? toggles, Esc closes) ([63196de](https://github.com/aloknigam247/mdview/commit/63196de900ad20f85ed5e22f0f254a27c69c645f)), closes [#3](https://github.com/aloknigam247/mdview/issues/3)
* **highlight:** highlight `jsonc` fenced blocks (fall back to JSON) ([#33](https://github.com/aloknigam247/mdview/issues/33)) ([612a141](https://github.com/aloknigam247/mdview/commit/612a1412c26584139987e7194df6f19d320e7acb)), closes [#3](https://github.com/aloknigam247/mdview/issues/3)
* **highlight:** highlight inline code with #! prefix ([#77](https://github.com/aloknigam247/mdview/issues/77)) ([d42adb5](https://github.com/aloknigam247/mdview/commit/d42adb5def9827f3ac97a64a06859d28b3b356ef)), closes [#1](https://github.com/aloknigam247/mdview/issues/1)
* **highlight:** syntax-highlight `http` fenced code blocks ([#38](https://github.com/aloknigam247/mdview/issues/38)) ([3938a07](https://github.com/aloknigam247/mdview/commit/3938a0745f3cba684802441110a2bb7f4cfe68c7)), closes [#2](https://github.com/aloknigam247/mdview/issues/2)
* **nvim:** add bridge crate with msgpack pipe server + theme cache ([5b15b19](https://github.com/aloknigam247/mdview/commit/5b15b1905497ba7d0456996c313b2b8f984195ba))
* **nvim:** add Lua plugin for live markdown preview ([bd9fb25](https://github.com/aloknigam247/mdview/commit/bd9fb25d121dad6359b6f4ff85c5f34886d21cee))
* **nvim:** Lazy.nvim plugin at plugins/mdview.nvim ([943dbcd](https://github.com/aloknigam247/mdview/commit/943dbcd88bdb73d571ef8de2e93497ab20ba1040))
* **pager:** add ratatui + crossterm pager TUI ([7e918e8](https://github.com/aloknigam247/mdview/commit/7e918e88025c5fe4156b26d9da95fb9eda078cc7))
* **pager:** config error banner ([aab0d44](https://github.com/aloknigam247/mdview/commit/aab0d447c25acec193bde220244aa7a3a41ba509))
* **render-html:** add HTML renderer crate with registry overrides ([5eefd11](https://github.com/aloknigam247/mdview/commit/5eefd118bf5e689b0b448e9d5e38815c2197f1e6))
* **render-html:** image emission + rounded checkbox + base_stylesheet ([2049b19](https://github.com/aloknigam247/mdview/commit/2049b19c279fc4a7f93c067e771da203f46127e2))
* **render-html:** use Fluent SVG icons for GFM task list items ([ac3008e](https://github.com/aloknigam247/mdview/commit/ac3008e47d30fbd4c619b2555437228d6e8b5d2f))
* **render-terminal:** add ANSI terminal renderer (base) ([5543e47](https://github.com/aloknigam247/mdview/commit/5543e47f4188915045dd8d14e13e3c6a4f61be57))
* **render-terminal:** image sixel + sub/sup unicode + audit tests ([bbc143f](https://github.com/aloknigam247/mdview/commit/bbc143f2d36426f9ff4371dbb872c9a6b1b4027e))
* **render-terminal:** use Nerd Font icons for GFM task list items ([83a8e17](https://github.com/aloknigam247/mdview/commit/83a8e175c168127b442eb60823f30cd40b53f73f))
* **render:** real ANSI pipeline for --terminal mode ([dfbcc88](https://github.com/aloknigam247/mdview/commit/dfbcc882300d6c6c8c29d1c57d5250f5e53f69c2)), closes [#6c7cff](https://github.com/aloknigam247/mdview/issues/6c7cff) [#6b7280](https://github.com/aloknigam247/mdview/issues/6b7280) [#2563eb](https://github.com/aloknigam247/mdview/issues/2563eb) [#f6f8fa](https://github.com/aloknigam247/mdview/issues/f6f8fa)
* **render:** showcase fixture + math/list/table/subscript fixes ([b8a8867](https://github.com/aloknigam247/mdview/commit/b8a886730915c83b79cfa5345c1637a41ee0302c))
* **server:** add mdview-server crate with axum HTTP + WS live preview ([8d75b62](https://github.com/aloknigam247/mdview/commit/8d75b6238e89c49081548b8e2ad3d87d44af2443))
* **sidecar:** add Bun-compiled JSON-stdin/SVG-stdout diagram renderer ([c13e2d4](https://github.com/aloknigam247/mdview/commit/c13e2d4d525b11aadb3a824b703cbec8471a43c7))
* **sixel:** add mdview-sixel utilities crate ([d723699](https://github.com/aloknigam247/mdview/commit/d7236992b452bd997d4fb24e7b3d5ee9a54dc95b))
* **sixel:** raster module for image decode + PNG re-encode ([5c73f44](https://github.com/aloknigam247/mdview/commit/5c73f44eaf3e54b865fc38e63887f1cbc6f84781))
* **theme:** add Catppuccin Latte + Mocha presets ([7d6d1de](https://github.com/aloknigam247/mdview/commit/7d6d1de29d145a8f61a81e722dcaf6f9d88cbaf3))
* **theme:** codeblock palette via css vars; recolors on theme toggle ([f353a79](https://github.com/aloknigam247/mdview/commit/f353a794827a439b4845ffcb5a543067c8ef940c)), closes [#2](https://github.com/aloknigam247/mdview/issues/2)
* **theme:** presets, css/ansi emitters, nvim mapper, disk cache ([dc6c754](https://github.com/aloknigam247/mdview/commit/dc6c754dfe50ffbe3200e8f0fd3461e81ec92c60))
* **toc:** mauve "Table of Content" heading + indent from shallowest level ([773d84d](https://github.com/aloknigam247/mdview/commit/773d84d312e8770bddfb49b7fecd885dbe059835)), closes [#cba6f7](https://github.com/aloknigam247/mdview/issues/cba6f7)
* **ui:** app icon assets ([298cd38](https://github.com/aloknigam247/mdview/commit/298cd38f856c573d83a6280dba7f44aba76e1a55)), closes [#BD93F9](https://github.com/aloknigam247/mdview/issues/BD93F9)
* **ui:** paint window and webview with theme bg to remove startup flash ([621e683](https://github.com/aloknigam247/mdview/commit/621e683edc82600a1973d88b390b50cd60a323bf)), closes [#1e1e2e](https://github.com/aloknigam247/mdview/issues/1e1e2e)
* **ui:** restrict bionic-reading to paragraph prose ([2519acd](https://github.com/aloknigam247/mdview/commit/2519acd03cc0dbb5d6426b8b4cdcb5901feab0b4))
* **ui:** webview polish + code-map minimap ([84d5215](https://github.com/aloknigam247/mdview/commit/84d5215be5f86222bcc88323a9696990bbb12e05))
* **zoom:** scale images, plotly and drawio crisply on ctrl+wheel ([#64](https://github.com/aloknigam247/mdview/issues/64)) ([2f20c30](https://github.com/aloknigam247/mdview/commit/2f20c306ae679efd4f4dd8bdc1b97f9abe98db11))

### Fixed

* align terminal table borders for wide cells ([#67](https://github.com/aloknigam247/mdview/issues/67)) ([50cc9f9](https://github.com/aloknigam247/mdview/commit/50cc9f9d8c5ba7ea18a8faa701d6e627c6c79d9d)), closes [#21](https://github.com/aloknigam247/mdview/issues/21)
* **app:** highlight nested fenced code blocks in gui ([#79](https://github.com/aloknigam247/mdview/issues/79)) ([5c42b4d](https://github.com/aloknigam247/mdview/commit/5c42b4de0b20c1e6bb8579790397f0fa7b2484c9)), closes [#78](https://github.com/aloknigam247/mdview/issues/78)
* close terminal code block boxes ([#68](https://github.com/aloknigam247/mdview/issues/68)) ([225b5b6](https://github.com/aloknigam247/mdview/commit/225b5b6fa22b301b8d2bc7dab6062559459611b7)), closes [#22](https://github.com/aloknigam247/mdview/issues/22)
* **codemap:** defer mount until first toggle to eliminate startup flicker ([cba4192](https://github.com/aloknigam247/mdview/commit/cba4192a04ba1e9d3d8874c816e3cbdc2d59c1a9)), closes [#12](https://github.com/aloknigam247/mdview/issues/12)
* **codemap:** reveal codemap on first toggle-codemap press ([#57](https://github.com/aloknigam247/mdview/issues/57)) ([d09c099](https://github.com/aloknigam247/mdview/commit/d09c09970721676d3d8bde4a47be77561fa1e210)), closes [#56](https://github.com/aloknigam247/mdview/issues/56)
* **colorscheme:** recolor diagrams/plugins on theme change via a client event ([#66](https://github.com/aloknigam247/mdview/issues/66)) ([4acedd0](https://github.com/aloknigam247/mdview/commit/4acedd0f71de891f267ff2ba6295814668043f68)), closes [#16](https://github.com/aloknigam247/mdview/issues/16)
* **d2:** surface render errors and fix Windows tempfile lock ([f9392ff](https://github.com/aloknigam247/mdview/commit/f9392ff0ae6e7863f023f6150da09243b2e9e692)), closes [#f38ba8](https://github.com/aloknigam247/mdview/issues/f38ba8)
* **d2:** use --no-xml-tag (the actual d2 flag name) ([d1882a8](https://github.com/aloknigam247/mdview/commit/d1882a853074527436d733b23328b68a65850f95))
* **e2e:** add --serve-only so the Playwright suite can run ([#43](https://github.com/aloknigam247/mdview/issues/43)) ([ea5599a](https://github.com/aloknigam247/mdview/commit/ea5599acbb03aec9d4f4a1c8bd47d7574603ea5a)), closes [#39](https://github.com/aloknigam247/mdview/issues/39)
* **frontmatter:** scale hero card with ctrl+wheel zoom ([#76](https://github.com/aloknigam247/mdview/issues/76)) ([f9f09bb](https://github.com/aloknigam247/mdview/commit/f9f09bbdf7ca671a522268be61935b5725422b5f)), closes [#26](https://github.com/aloknigam247/mdview/issues/26)
* **highlight:** expand tabs and balance hl-line spans in HTML output ([e7b6524](https://github.com/aloknigam247/mdview/commit/e7b652412f07e1cbfcf10f9265b99799ed35a2f5))
* **highlight:** use is_none_or to satisfy clippy::unnecessary-map-or ([14929b1](https://github.com/aloknigam247/mdview/commit/14929b1b5c6672d02e7f8a5879600c673494ba39))
* **integration:** resolve cross-crate compile errors ([34ec632](https://github.com/aloknigam247/mdview/commit/34ec632bc244aad730f4232f1c38833fd3aa5602))
* **keymap:** dispatch at most one GUI action per keypress ([#51](https://github.com/aloknigam247/mdview/issues/51)) ([684c3b1](https://github.com/aloknigam247/mdview/commit/684c3b19987090f36087e69e29d8144c2bcd3fc0)), closes [#18](https://github.com/aloknigam247/mdview/issues/18)
* **keymap:** match shift-requiring punctuation bindings ([#58](https://github.com/aloknigam247/mdview/issues/58)) ([b3cf3f9](https://github.com/aloknigam247/mdview/commit/b3cf3f9a502f7c25a9db8d4feae658aefaa926cf)), closes [#18](https://github.com/aloknigam247/mdview/issues/18) [#53](https://github.com/aloknigam247/mdview/issues/53)
* **keymap:** remove hardcoded bare-`m` codemap shortcut ([#55](https://github.com/aloknigam247/mdview/issues/55)) ([609ae57](https://github.com/aloknigam247/mdview/commit/609ae57f9d4a1589d49660cc93258a25ec6072ad)), closes [#52](https://github.com/aloknigam247/mdview/issues/52)
* **reload:** persist theme + bionic + codemap + toc across reload ([a29c8d2](https://github.com/aloknigam247/mdview/commit/a29c8d2cc1392f622ccc770e8a1f564c3399c71b))
* remove redundant hint from file-not-found error ([87e8a16](https://github.com/aloknigam247/mdview/commit/87e8a1638119b583296578e39e79336382f93cfd))
* **render-html:** use outline-only Circle for unchecked task icon ([37f3dda](https://github.com/aloknigam247/mdview/commit/37f3ddac5634f1200e801c57e87f20a7a97fbd8f))
* scale mermaid diagrams with zoom ([#62](https://github.com/aloknigam247/mdview/issues/62)) ([1540528](https://github.com/aloknigam247/mdview/commit/1540528fab49e0ea39089d2b144ed80055aa471b)), closes [#7](https://github.com/aloknigam247/mdview/issues/7)
* **terminal:** resolve pager theme from config instead of removed dark preset ([#71](https://github.com/aloknigam247/mdview/issues/71)) ([7e1953c](https://github.com/aloknigam247/mdview/commit/7e1953c773016f343612b7e99d5e5e400b76c071))
* **test:** assert image-url rewrite against the platform protocol base ([#42](https://github.com/aloknigam247/mdview/issues/42)) ([0340810](https://github.com/aloknigam247/mdview/commit/03408108126796bf4f77a02967912e78ef579bf2)), closes [#40](https://github.com/aloknigam247/mdview/issues/40)
* **theme:** auto mode follows OS at launch on windows ([c0f16d1](https://github.com/aloknigam247/mdview/commit/c0f16d1a939e74675f6280208967672e92adb32a))
* **theme:** hl_lines mark uses surface 1 + mauve accent bar ([cc7a7ed](https://github.com/aloknigam247/mdview/commit/cc7a7ed20b16686c474fd89634520b75508dee95)), closes [#12](https://github.com/aloknigam247/mdview/issues/12) [#45475a](https://github.com/aloknigam247/mdview/issues/45475a) [#bcc0cc](https://github.com/aloknigam247/mdview/issues/bcc0cc) [#1f2937](https://github.com/aloknigam247/mdview/issues/1f2937) [#44475a](https://github.com/aloknigam247/mdview/issues/44475a) [#e2e8f0](https://github.com/aloknigam247/mdview/issues/e2e8f0)
* **theme:** lighter codeblock backgrounds in catppuccin mocha + latte ([ca8b0e3](https://github.com/aloknigam247/mdview/commit/ca8b0e30b275a54add4a7f99988711ecabfbc3c8)), closes [#45475a](https://github.com/aloknigam247/mdview/issues/45475a) [#313244](https://github.com/aloknigam247/mdview/issues/313244) [#bcc0cc](https://github.com/aloknigam247/mdview/issues/bcc0cc) [#ccd0da](https://github.com/aloknigam247/mdview/issues/ccd0da) [#4](https://github.com/aloknigam247/mdview/issues/4)
* **toc:** hide the table of contents on initial GUI load ([#41](https://github.com/aloknigam247/mdview/issues/41)) ([4a67281](https://github.com/aloknigam247/mdview/commit/4a67281bec8332106cc7486288fbc11111985736)), closes [#25](https://github.com/aloknigam247/mdview/issues/25)
* **toc:** reset horizontal scroll when clicking TOC entries ([#50](https://github.com/aloknigam247/mdview/issues/50)) ([72cb75e](https://github.com/aloknigam247/mdview/commit/72cb75e470b1c128d3649470ca247e748d437bdd)), closes [#23](https://github.com/aloknigam247/mdview/issues/23)
* **triage:** bind comma-separated labels and surface gh failures ([0572a86](https://github.com/aloknigam247/mdview/commit/0572a860a7d5dd3a700a578817fc719c597baa50))

### Changed

* **launch:** instrument launch path with MDV_PROFILE=1 timings ([bb6aada](https://github.com/aloknigam247/mdview/commit/bb6aada1600ee8c2f1aeb9bca6fa263b09604174)), closes [#14](https://github.com/aloknigam247/mdview/issues/14)
* **launch:** lazy <img> attrs + head whitespace minify ([efa3225](https://github.com/aloknigam247/mdview/commit/efa322528bc94cabe6faa227d2b4b6a5222dec85))
