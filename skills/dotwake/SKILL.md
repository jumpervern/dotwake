---
name: dotwake
description: Turn a supplied photo into a simplified, recognizable halftone illustration, static or as an offline interactive ASCII-particle scene. Use for photo-to-dot restyling, dot-matrix artwork, or animating an existing halftone study; default to cream paper and blue ink.
metadata:
  version: "0.1.0"
---
# Dotwake · 点醒

[English recipe reference](references/recipe.en.md) · [中文画稿格式](references/recipe.md)

先做取舍，再排点。默认纸色 `#F8F3E8`、墨色 `#194D99`；用户给的配色优先。用原照片约束外形，不把文字、标尺或虚构的物件当作“风格”强行加进去。

1. **读图。** 打开实际照片；选一个主体、2–3 个不可丢的辨认特征、一片应当留白的区域。确定哪些前后景可以合并。人物尤其要保住眼、鼻、嘴的位置和眼神方向；不要逐点搬运皮肤、织纹和背景噪声。
2. **做明暗稿。** 按[画稿格式](references/recipe.md)，在照片坐标里圈定形状，设置明暗阈值与层级。暗剪影靠外轮廓和负形，脸靠少数精细区域，建筑靠走势与遮挡。先让大形在缩略图也能读懂，再用局部细网格或断续点线找回丢失的特征。
3. **制版。** 用下面的脚本生成 `values.png`（简化稿）和 `print.png`（点阵）。原图已做 EXIF 旋正，因此坐标要按旋正后的图来画。使用新工作目录，复制作业成品到用户所需位置，勿动原照片。若用户只想先看小样，到静态版为止。
4. **编排动作。** 动态版建议只选一到两种有物理或视觉依据的运动，如叶影摇动、布边轻摆、扫光沿桥面移动。主要轮廓在停帧时仍要认得出。默认支持鼠标和触摸拨散字符、松开复位、播放与暂停、键盘触发和减少动态。涟漪只给实际有水且已圈出的图层。不要照搬灯塔、月球或水波。用户若明确要求静态，勿增加动态文件。
5. **验收。** 并排看原图、明暗稿和成品；按成品的实际展示尺寸再看一次，重点看负形有没有填死、五官有没有走样、背景有没有抢焦。动态版要在浏览器实际检查主体的拨散和复位、暂停/播放；检查动图首尾、颜色和无交互时的表现。修正作业画稿再渲染，不用修改全局技能来迁就一张照片。

在技能目录运行，或传入脚本的绝对路径。渲染需要 Python 3、Pillow、NumPy。桌面宿主可用其工作区依赖查找工具获取运行时；不依赖固定主机路径。
```sh
python3 scripts/render.py INPUT.png recipe.json NEW_OUTPUT_DIR --mode interactive
```
`--mode static` 仅产生两张 PNG；`interactive` 还产生一个自包含的 `interactive.html`。画稿、图层和当前配色均由同一套点位驱动。需要聊天内动图或循环预览时，见[动图导出](references/recipe.md#动图导出)。
