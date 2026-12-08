# Dotwake · 点醒 v0.1

[English](README.md) · [下载技能包](#安装并使用) · [v0.1.2 版本说明](https://github.com/jumpervern/dotwake/releases/tag/v0.1.2)

**点醒是一个把照片做成互动半调版画的 Agent 技能。**画灯塔，留下剪影就能认出；画人像，少不得一道眼睑线。点醒先判断照片里哪些细节可以舍去，分层做出明暗稿，再用疏密不同的墨点重画主体。手指划过，墨点散成字符，随即聚回原位。

## 四幅照片习作

下方动图预览每幅作品的动态。点图可看大幅静态版画；想亲手拨动墨点，下载对应的互动 HTML，用浏览器打开即可离线体验。

| 灯塔 | 掌上叶影 |
| :--- | :--- |
| [<img src="examples/lighthouse/preview.gif" alt="灯塔 — 半调动态习作" width="270">](examples/lighthouse/print.png) | [<img src="examples/leaf-shadow/preview.gif" alt="掌上叶影 — 半调动态习作" width="270">](examples/leaf-shadow/print.png) |
| 留住灯室的窗格与堤岸的轮廓，让大片暗空衬出塔身。划过塔身，亮点散成字符；轻点水面，涟漪只在海面展开。 | 指缝的空隙与叶缘的尖角留得最清楚。墙面颗粒被省去，叶影绕着叶柄轻轻摇动。 |
| [明暗稿](examples/lighthouse/values.png) · [静态版画](examples/lighthouse/print.png) · [下载互动 HTML](https://github.com/jumpervern/dotwake/releases/download/v0.1.2/lighthouse.html) | [明暗稿](examples/leaf-shadow/values.png) · [静态版画](examples/leaf-shadow/print.png) · [下载互动 HTML](https://github.com/jumpervern/dotwake/releases/download/v0.1.2/leaf-shadow.html) |

| 帽檐之下 | 高架回弯 |
| :--- | :--- |
| [<img src="examples/under-the-brim/preview.gif" alt="帽檐之下 — 半调动态习作" width="270">](examples/under-the-brim/print.png) | [<img src="examples/viaduct-bend/preview.gif" alt="高架回弯 — 半调动态习作" width="270">](examples/viaduct-bend/print.png) |
| 最细的网点留给眼睛、鼻翼与嘴角。帽子的编织纹理淡下去，只留一缕光掠过帽檐、几丝头发轻摆。 | 压低远处楼窗的对比，让桥面的弧弯与巴士的深色车窗带出纵深。一道亮带顺着高架掠过。 |
| [明暗稿](examples/under-the-brim/values.png) · [静态版画](examples/under-the-brim/print.png) · [下载互动 HTML](https://github.com/jumpervern/dotwake/releases/download/v0.1.2/under-the-brim.html) | [明暗稿](examples/viaduct-bend/values.png) · [静态版画](examples/viaduct-bend/print.png) · [下载互动 HTML](https://github.com/jumpervern/dotwake/releases/download/v0.1.2/viaduct-bend.html) |

《灯塔》是较早的深色纸面原型。其余三幅采用 v0.1 默认的奶白纸色与蓝墨，每幅均附有分层画稿。四幅习作仅发布处理后的作品，未附原始照片。

[下载 Rust 验证作品集：掌上叶影、帽檐之下、高架回弯和纸舟](https://github.com/jumpervern/dotwake/releases/download/v0.1.2/dotwake-v0.1.2-four-studies.zip)。解压后打开 `index.html` 即可离线体验。

## 安装并使用

[在 Releases 下载 v0.1.2](https://github.com/jumpervern/dotwake/releases/tag/v0.1.2)，选择实际运行命令的电脑系统和处理器：macOS（Apple 芯片 / Intel）、Linux（ARM64 / x64）或 Windows（x64）。下载名为 `dotwake-v0.1.2-平台.zip` 的附件并解压。**使用成品不需要安装 Python、Node.js 或 Rust。** GitHub 自动生成的 Source code 压缩包只有源码。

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

在这个项目里新开会话，附上一张照片。例如：

> 用 Dotwake 处理这张人像。保留眼神和帽檐弧度，简化背景。先给我看明暗稿，再做一张蓝墨互动版画。

Claude Code 可输入 `/dotwake`，Codex 可输入 `$dotwake`。其他能读文件和运行本地命令的 Agent 可直接读取解压后的 `SKILL.md`，调用随附程序。升级前先移开旧版本，安装器会保留已有修改。

只需要静态版画时，直接说明即可；纸色与墨色都能调整。互动页支持鼠标、触摸和键盘：划过主体拨散网点，Tab 聚焦画布，回车演示，空格暂停或继续。页面遵循系统的「减少动态」设置；右下角可切换简体中文。

## 复现纸舟

[《纸舟》](examples/paper-boat/preview.gif)是独立的几何习作，附有[原画](examples/paper-boat/source.png)和[画稿](examples/paper-boat/recipe.json)。用它试跑整个流程，无需提供个人照片。在源码仓库根目录放入解压后的 `dotwake/` 文件夹，然后运行：

```sh
./dotwake/bin/dotwake render examples/paper-boat/source.png examples/paper-boat/recipe.json build/paper-boat
./dotwake/bin/dotwake preview build/paper-boat/interactive.html build/paper-boat/preview.gif --width 560 --fps 15
```

使用新目录或空目录。第一条命令输出明暗稿、版画和互动页面；只要 PNG 时加 `--mode static` 并跳过第二条。换照片时也要换画稿。参见[画稿字段说明](skills/dotwake/references/recipe.md)和[四个案例的 Rust 迁移验证](docs/validation-v0.1.1.md)。

仅从源码开发时才需要 Rust 和 C 编译器：`cargo build --release --locked`，运行验证用 `cargo test --release --locked`。渲染器内置图像解码、动画引擎和 GIF 导出，浏览器直接播放 HTML。

视觉灵感来自 [RicoUI Blocks](https://blocks.ricoui.com/) 的半调山景。
