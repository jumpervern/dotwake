# 画稿格式

UTF-8 JSON，坐标单位由 `space` 定义，例如旋正后的原图像素。保持 space 与原图同一长宽比。下面是**示例形状**；每次按新照片画，不要复用示例坐标。先在原图缩略图上定位，再局部放大。
```json
{
 "title":"窗边的叶影","space":[600,800],"width":720,
 "paper":"#F8F3E8","ink":"#194D99","period":8,
 "layers":[
  {"name":"窗台","poly":[[0,640],[600,605],[600,800],[0,800]],"tone":[20,210,0.04,0.42,1.4],"step":7,"blur":5},
  {"name":"叶片","poly":[[130,210],[460,210],[460,536],[130,536]],"tone":[35,165,0,0.96,1.15],"step":4.5,"blur":2,"motion":"sway","amp":3,"pivot":[290,520]}
 ],
 "marks":[{"path":[[0,640],[600,605]],"strength":0.45,"step":5,"radius":0.8}],
 "demo":[[290,350],[300,380]]
}
```
- 坐标与裁切：画布覆盖整张照片；若决定裁切，请先另存裁切副本，再按新坐标画。照片本身不会嵌入 HTML。标题是纯文本。宽度 `width` 是点阵设计宽，240–1400；静态导出为设计宽的 2 倍。保留大致原比例，不要横向拉伸。
- 图层按从后到前排列，后画的多边形完全替代下面图层；若两形间要露出底图，应精确描边或拆成多个不相交形状。未包含的区域和 `tone` 的零覆盖处保留纸色。`poly` 省略代表整幅。可用 `tone:[0,255,0,0,1]` 刻出留白。
- `tone:[black,white,min,max,gamma]`：在模糊后的亮度中，小于 black 得到 max 墨量，大于 white 得到 min；中间按 gamma 过渡。min、max 在 0–1。提高 gamma 减淡中间调。可选 `bands:4` 至 `12` 合并明暗。blur、step、radius、amp 用**设计画布像素**，坐标和 pivot 用 **space 单位**。step 越小，能保留的眼形、窗格等细节越多；不要整张用细网。`angle` 是点网格相对水平的角度（度）。`aspect` 是点的横向伸长系数（1 为圆点）；宜只对水纹或桥面采用。背景适度弱化留白。
- `marks` 以独立点线补回照片上确有的轮廓。path 按 space 坐标；strength 在 0–1，radius、step 为设计像素。默认静止；可用 `layer`（从 0 数）继承指定图层的动作，否则平铺在图层上方。
- `motion`：none（默认）、sway（绕 pivot 轻摆，amp 控制侧向幅度）、sweep（亮度带沿图层路径方向掠过，不平移物件）、flow（横向流动，仅这类图层响应水波）、pulse（小幅呼吸变化）。`direction` 指扫光方向的度数，`phase` 为 0–1 周期偏移。period 为全景循环秒数 3–20。材质与动作应相符；若无需自动运动，交互仍可工作。`demo` 的两点用于键盘和 GIF 演示，可选 `waterDemo:[x,y]`，须位于真实的 flow 水面。颜色只由 paper/ink 的混色得到，可按要求覆盖。
- 输出目录须为空或不存在；迭代时选一个新目录。脚本读取本地图像，保留输入文件。在分发前实际离线打开 HTML；静态 PNG 不依赖浏览器，HTML 不依赖服务或字体下载。

## 动图导出

在已安装技能的目录运行（Windows 可执行文件名为 `dotwake.exe`）：

```sh
./bin/dotwake render INPUT.png recipe.json NEW_OUTPUT_DIR --mode interactive
./bin/dotwake preview NEW_OUTPUT_DIR/interactive.html NEW_PREVIEW.gif --width 400 --fps 15
```

只要静态图时，第一条命令改用 `--mode static`。动图与网页使用同一套动作逻辑，包括拨散、复位和限定在水面的涟漪。不需要另外安装语言运行时。
