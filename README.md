# Dotwake · 点醒 v0.1

[English](README.en.md) · [下载技能包](https://github.com/jumpervern/dotwake/releases/download/v0.1.0/dotwake-skill-v0.1.0.zip) · [版本说明](https://github.com/jumpervern/dotwake/releases/tag/v0.1.0)

**一个把照片做成互动半调版画的 Codex 技能。** 画灯塔，留下剪影就能认出它；画人像，可能少不得一道眼睑线。点醒先判断照片里哪些细节可以舍去，画出简化的明暗稿，再用疏密不同的墨点重画主体。手指划过，墨点散成字符，随后聚回原位。

## 四张照片，四种取舍

下方动图演示每幅作品的动作。点图可看大幅静态版；想亲手拨动墨点，下载对应的互动 HTML，用浏览器打开即可离线体验。

| 灯塔 | 掌上叶影 |
| :--- | :--- |
| [<img src="examples/lighthouse/preview.gif" alt="灯塔 — 点阵动图" width="270">](examples/lighthouse/print.png) | [<img src="examples/leaf-shadow/preview.gif" alt="掌上叶影 — 点阵动图" width="270">](examples/leaf-shadow/print.png) |
| 保留灯室的窗格和堤岸的轮廓，让大片暗空衬出塔身。划过塔身，亮点散成字符；点水面，涟漪只在海里展开。 | 手指之间的空隙和叶缘的尖角留得最清楚。墙面颗粒被省掉，叶影绕着叶柄轻轻摇动。 |
| [明暗稿](examples/lighthouse/values.png) · [静态图](examples/lighthouse/print.png) · [下载互动版](https://github.com/jumpervern/dotwake/releases/download/v0.1.0/lighthouse.html) | [明暗稿](examples/leaf-shadow/values.png) · [静态图](examples/leaf-shadow/print.png) · [下载互动版](https://github.com/jumpervern/dotwake/releases/download/v0.1.0/leaf-shadow.html) |

| 帽檐之下 | 高架回弯 |
| :--- | :--- |
| [<img src="examples/under-the-brim/preview.gif" alt="帽檐之下 — 点阵动图" width="270">](examples/under-the-brim/print.png) | [<img src="examples/viaduct-bend/preview.gif" alt="高架回弯 — 点阵动图" width="270">](examples/viaduct-bend/print.png) |
| 细网点留给眼睛、鼻翼和嘴角。帽子的编织纹理淡下去，只让光掠过帽檐、几缕头发轻摆。 | 压低远处楼窗的对比，让桥底的弧线和巴士的深色车窗带出前后关系。一道亮带顺着桥梁掠过。 |
| [明暗稿](examples/under-the-brim/values.png) · [静态图](examples/under-the-brim/print.png) · [下载互动版](https://github.com/jumpervern/dotwake/releases/download/v0.1.0/under-the-brim.html) | [明暗稿](examples/viaduct-bend/values.png) · [静态图](examples/viaduct-bend/print.png) · [下载互动版](https://github.com/jumpervern/dotwake/releases/download/v0.1.0/viaduct-bend.html) |

《灯塔》是最早的深色纸面原型。另三幅使用 v0.1 默认的奶白纸与蓝墨，每幅都附有自己的分层画稿。这里展示四幅处理后的作品，未附原始照片。

## 用自己的照片试一次

在 Codex 中输入：

> 安装 GitHub 仓库 `jumpervern/dotwake` 中 `skills/dotwake` 目录下的技能。

想固定使用本次版本，可以下载上方技能包，解压后让 Codex 安装其中的 `dotwake` 文件夹。新开一个对话，附上照片，例如：

> 用 $dotwake 处理这张人像。保留眼神和帽檐，简化背景。先给我看明暗稿，再做一张蓝墨互动版画。

可以只要静态图，也可以换纸色和墨色。技能先输出明暗稿和点阵 PNG，按需制作离线互动 HTML 和循环 GIF。在互动页用鼠标或手指划过画面即可拨散墨点；键盘用 Tab 聚焦画布，回车演示，空格暂停或继续。系统选择「减少动态」时，页面默认静止。

## 复现纸舟

[纸舟动图](examples/paper-boat/preview.gif)是一张单独的几何练习，附有[原画](examples/paper-boat/source.png)和[画稿](examples/paper-boat/recipe.json)，可以拿来试跑整个流程。

从仓库根目录运行；需要 Python 3、Pillow、NumPy。以下命令把结果写入新的 `build/paper-boat`，请使用空目录：

```sh
python3 -m venv .venv
. .venv/bin/activate
python3 -m pip install -r requirements.txt
python3 skills/dotwake/scripts/render.py examples/paper-boat/source.png examples/paper-boat/recipe.json build/paper-boat --mode interactive
```

Windows PowerShell 的虚拟环境激活命令为 `.\.venv\Scripts\Activate.ps1`，之后可用 `python` 运行上面的 Python 命令。输出是两张 PNG 和一个自包含的 HTML。只看静态，将模式改成 `--mode static`。

只有导出循环 GIF 才需要 Node.js 18+。在仓库根目录执行：

```sh
npm install
python3 skills/dotwake/scripts/preview.py build/paper-boat/interactive.html build/paper-boat/preview.gif --width 560 --fps 15
```

换照片时也要换画稿：技能负责读图、取舍与圈定形状，脚本负责渲染。纸舟的坐标只适用于纸舟。[画稿字段说明](skills/dotwake/references/recipe.md) · [纸舟画稿](examples/paper-boat/recipe.json)

视觉灵感来自 [RicoUI Blocks](https://blocks.ricoui.com/) 的半调山景。
