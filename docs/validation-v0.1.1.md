# Dotwake 0.1.1 · validation

The Rust release was tested against the v0.1.0 artwork, using the three original photos and the public paper-boat drawing with their existing recipes. The original photos are private. The older Lighthouse prototype uses a separately composed scene and is not part of this comparison.

| Study | Packed ink dots | GIF frames | Duration | Mean RGB error vs. v0.1.0¹ |
| --- | ---: | ---: | ---: | ---: |
| Leaf Shadow | 7,159 | 120 | 8 s | 0.78 |
| Under the Brim | 28,412 | 120 | 8 s | 2.08 |
| Viaduct Bend | 27,415 | 120 | 8 s | 2.65 |
| Paper Wake | 4,253 | 90 | 6 s | 0.58 |

All eight PNGs, including the value studies, match the old version pixel for pixel after decoding. The four HTML files contain the same scene data, including every packed dot, layer, gesture coordinate and water mask, and use the original browser animation code. The HTML files need not be byte-identical: JSON can spell the same coordinate as either an integer or a decimal.

¹ Mean absolute difference per RGB channel on a 0–255 scale across every decoded GIF frame. Frame counts, dimensions and every frame delay match. GIF edges and small characters differ slightly from the original Canvas export because the new built-in rasterizer uses its own antialiasing and glyph shapes. In WebKit, all four pages animated, emitted characters on brushing, restored the drawing after pointer exit, paused and resumed, and requested no network resources.

## Native release archives

Every downloadable binary was extracted and used to render all four inputs, including the full GIFs. Compared across the five Rust builds, decoded PNG pixels, semantic scene data and even the **encoded GIF bytes** were identical on these four studies.

| Binary | Execution environment |
| --- | --- |
| macOS ARM64 | Apple silicon, native |
| macOS x64 | Rosetta on Apple silicon |
| Linux ARM64 | Alpine Linux VM on Apple silicon |
| Linux x64 | x86-64 QEMU user emulation inside the Alpine VM |
| Windows x64 | Wine Stable 11 on macOS; not tested on a physical Windows machine |

The macOS and Linux render tests ran with an empty executable search path. The macOS binary links only the system library; the Linux executables are statically linked. The Windows executable imports Windows system DLLs. None requires Wine, QEMU, Python, Node.js, Rust or a network service on its intended operating system.

## Agent discovery

| Host | What was checked |
| --- | --- |
| [DeepSeek Harness](https://github.com/deepseek-ai/deepseek-harness/blob/master/docs/subsystems/skills.md) | The official filesystem provider listed the project skill, read its instructions, resolved its resource directory, and the executable there returned its version. |
| [Claude Code](https://code.claude.com/docs/en/skills) | The real CLI initialization response included the project-local `dotwake` command. |
| [Codex](https://developers.openai.com/codex/skills) | The app server’s `skills/list` returned the installed project skill. |
| [Antigravity](https://antigravity.google/docs/skills) | Installed into the documented `.agents/skills/` workspace path. The CLI requires authentication to start an agent session; in-session discovery was not verified. |

These checks use actual host discovery interfaces where available; they do not evaluate a model’s artistic decisions on an unseen photograph. An agent with local filesystem and shell access can also read the extracted `SKILL.md` and invoke the same native CLI directly.

## Reproduce

Run `cargo test --release --locked` to compare the redistributable paper-boat drawing with the v0.1.0 gallery and exercise project installation, overwrite protection, static output and invalid input. To include the private fixtures, set `DOTWAKE_PHOTO_DIR` to a directory containing `image-1.png` (leaf), `image-2.png` (portrait) and `image-3.png` (viaduct). The integration tests check both PNGs, the complete parsed scene and the error and timing of each GIF frame. Golden files in `examples/` are the original published work; the release gallery contains freshly rendered Rust outputs.

**简体中文：** 三张原始照片和纸舟均用原画稿重新渲染。与 v0.1.0 相比，八张 PNG 逐像素相同，四个网页的点位、动画参数和水面遮罩相同。450 帧 GIF 的时序完全一致，抗锯齿边缘和细小字符略有差别。五个 Rust 发布程序之间，四组 PNG 像素、网页场景数据和 GIF 文件完全一致。Windows 通过 Wine 测试，Antigravity 验证了安装目录，未验证登录后的会话。

## v0.1.2 copy update

The v0.1.2 release changes editorial text, skill metadata and the offline page controls. The rasterizer and motion engine are unchanged. All four inputs were rendered again using the packaged macOS ARM64 command: both PNG files and each complete GIF were byte-for-byte identical to v0.1.1, and the parsed scene data matched. The four generated pages and the separate Lighthouse prototype were checked in WebKit for both English and Simplified Chinese, accessible controls, and retention of the playback state when switching language. The five platform archives were rebuilt; the execution environments listed above refer to the v0.1.1 platform comparison.
