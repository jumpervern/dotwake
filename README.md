# Dotwake · 点醒

**把照片画成墨点，划过时让它们醒来。** · [English](README.en.md)

Dotwake 是一个 Codex 技能。它先读图，决定哪些轮廓、明暗和留白值得保留，再用疏密不同的网点重新画出主体。默认是奶油纸色和蓝墨。停着看是一幅版画；鼠标或手指划过时，局部墨点散成字符，随后聚回原位。

![一只折纸船漂在水上。划过船身，蓝色网点短暂散成字符；一圈涟漪在水面展开。](examples/paper-boat/preview.gif)

*纸舟 / Paper Wake* 是专为本仓库绘制的几何示例。[原画](examples/paper-boat/source.png) → [简化明暗稿](examples/paper-boat/values.png) → [静态点阵](examples/paper-boat/print.png)。想亲手拨动墨点，下载仓库后用浏览器打开 [interactive.html](examples/paper-boat/interactive.html)，无需联网。

## 用自己的照片试一次

下载仓库，在 Codex 中打开解压后的文件夹，然后告诉它：

> 请把本仓库的 `skills/dotwake` 安装为我的个人技能。

新开一个对话，附上照片，输入：

> 用 $dotwake 把这张照片做成互动版画。保留主体最有辨识度的轮廓，背景能省就省。先给我看简化稿，再做成蓝色点阵。

也可以指定「只要静态 PNG」「换成砖红墨色」或「只让水面动」。在互动页中，划过画面可拨散墨点，点击水面可产生涟漪；用 Tab 聚焦画布，回车演示，空格暂停。系统选择减少动态时，页面默认静止。

## 复现纸舟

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

视觉灵感来自 [RicoUI Blocks](https://blocks.ricoui.com/) 的半调山景。本仓库配图为原创纸舟习作。
