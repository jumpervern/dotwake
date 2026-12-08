# Dotwake · 点醒 v0.1

[English](README.md) · [下载技能包](https://github.com/jumpervern/dotwake/releases/tag/v0.1.1)

**一个把照片做成互动半调版画的 Agent 技能。** 画灯塔，留下剪影就能认出它；画人像，可能少不得一道眼睑线。点醒先判断照片里哪些细节可以舍去，画出简化的明暗稿，再用疏密不同的墨点重画主体。手指划过，墨点散成字符，随后聚回原位。

## 四张照片，四种取舍

下方动图演示每幅作品的动作。点图可看大幅静态版；想亲手拨动墨点，下载对应的互动 HTML，用浏览器打开即可离线体验。

| 灯塔 | 掌上叶影 |
| :--- | :--- |
| [<img src="examples/lighthouse/preview.gif" alt="灯塔 — 点阵动图" width="270">](examples/lighthouse/print.png) | [<img src="examples/leaf-shadow/preview.gif" alt="掌上叶影 — 点阵动图" width="270">](examples/leaf-shadow/print.png) |
| 保留灯室的窗格和堤岸的轮廓，让大片暗空衬出塔身。划过塔身，亮点散成字符；点水面，涟漪只在海里展开。 | 手指之间的空隙和叶缘的尖角留得最清楚。墙面颗粒被省掉，叶影绕着叶柄轻轻摇动。 |
| [明暗稿](examples/lighthouse/values.png) · [静态图](examples/lighthouse/print.png) · [下载互动版](https://github.com/jumpervern/dotwake/releases/download/v0.1.0/lighthouse.html) | [明暗稿](examples/leaf-shadow/values.png) · [静态图](examples/leaf-shadow/print.png) · [下载互动版](https://github.com/jumpervern/dotwake/releases/download/v0.1.1/leaf-shadow.html) |

| 帽檐之下 | 高架回弯 |
| :--- | :--- |
| [<img src="examples/under-the-brim/preview.gif" alt="帽檐之下 — 点阵动图" width="270">](examples/under-the-brim/print.png) | [<img src="examples/viaduct-bend/preview.gif" alt="高架回弯 — 点阵动图" width="270">](examples/viaduct-bend/print.png) |
| 细网点留给眼睛、鼻翼和嘴角。帽子的编织纹理淡下去，只让光掠过帽檐、几缕头发轻摆。 | 压低远处楼窗的对比，让桥底的弧线和巴士的深色车窗带出前后关系。一道亮带顺着桥梁掠过。 |
| [明暗稿](examples/under-the-brim/values.png) · [静态图](examples/under-the-brim/print.png) · [下载互动版](https://github.com/jumpervern/dotwake/releases/download/v0.1.1/under-the-brim.html) | [明暗稿](examples/viaduct-bend/values.png) · [静态图](examples/viaduct-bend/print.png) · [下载互动版](https://github.com/jumpervern/dotwake/releases/download/v0.1.1/viaduct-bend.html) |

《灯塔》是最早的深色纸面原型。另三幅使用 v0.1 默认的奶白纸与蓝墨，每幅都附有自己的分层画稿。这里展示四幅处理后的作品，未附原始照片。

[下载 Rust 版的四幅验证作品](https://github.com/jumpervern/dotwake/releases/download/v0.1.1/dotwake-v0.1.1-four-studies.zip)，解压后打开 `index.html` 即可离线体验。

## 安装并使用

[在 Releases 下载 v0.1.1](https://github.com/jumpervern/dotwake/releases/tag/v0.1.1)，选择实际运行命令的电脑系统和处理器：macOS（Apple 芯片 / Intel）、Linux（ARM64 / x64）或 Windows（x64）。下载名为 `dotwake-v0.1.1-平台.zip` 的附件并解压。**使用成品不需要安装 Python、Node.js 或 Rust。** GitHub 自动生成的 Source code 压缩包只有源码。

从解压位置运行下面这条命令，将路径换成你希望使用技能的项目目录：

```sh
./dotwake/bin/dotwake install --agent claude-code --project "/path/to/project"
```

Windows PowerShell 示例：

```powershell
.\dotwake\bin\dotwake.exe install --agent claude-code --project "C:\Projects\art"
```

| 宿主 | `--agent` 参数 | 安装到项目内的位置 |
| --- | --- | --- |
| Claude Code | `claude-code` | `.claude/skills/dotwake/` |
| DeepSeek Harness（DSH） | `dsh` | `.dsh/skills/dotwake/` |
| Google Antigravity | `antigravity` | `.agents/skills/dotwake/` |
| Codex | `codex` | `.agents/skills/dotwake/` |

在该项目里新开会话、附上照片，试试：「用 Dotwake 处理这张人像。保留眼神和帽檐，简化背景。先给我看明暗稿，再做一张蓝墨互动版画。」Claude Code 也可以输入 `/dotwake`。其他能读文件和运行本地命令的 Agent 可直接读取解压目录中的 `SKILL.md`，并调用同目录下的原生程序。安装器会保留已有修改；升级前先移开旧目录。

用鼠标或手指拨散墨点；Tab 聚焦画布后，按回车演示，空格暂停。系统开启「减少动态」时页面默认静止。互动 HTML 可直接离线打开、单独分享。

## 复现纸舟

[纸舟动图](examples/paper-boat/preview.gif)附有[原画](examples/paper-boat/source.png)和[画稿](examples/paper-boat/recipe.json)。在源码仓库根目录放入解压后的 `dotwake/` 文件夹，然后运行：

```sh
./dotwake/bin/dotwake render examples/paper-boat/source.png examples/paper-boat/recipe.json build/paper-boat
./dotwake/bin/dotwake preview build/paper-boat/interactive.html build/paper-boat/preview.gif --width 560 --fps 15
```

使用新目录或空目录。第一条命令输出明暗稿、版画和互动页面；只要 PNG 时加 `--mode static` 并跳过第二条。换照片时也要换画稿。参见[画稿字段说明](skills/dotwake/references/recipe.md)和[四个案例的 Rust 迁移验证](docs/validation-v0.1.1.md)。

仅从源码开发时才需要 Rust 和 C 编译器：`cargo build --release --locked`，运行验证用 `cargo test --release --locked`。渲染器内置图像解码、动画引擎和 GIF 导出，浏览器直接播放 HTML。

视觉灵感来自 [RicoUI Blocks](https://blocks.ricoui.com/) 的半调山景。
