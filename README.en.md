# Dotwake

**Turn a photo into ink dots. Brush past them and they wake.** · [中文](README.md)

Dotwake is a Codex skill for interactive halftone printmaking. It picks out the shapes that make a subject recognizable, leaves quiet areas unprinted, and redraws the image in dots. The default palette is blue ink on cream paper. Brush across the print with a mouse or a finger: nearby dots scatter into characters and settle back into place.

![A blue halftone paper boat. Dots scatter across the hull and a ripple spreads through the water.](examples/paper-boat/preview.gif)

*Paper Wake* is an original geometric illustration made for this repository. Compare the [input](examples/paper-boat/source.png), [value study](examples/paper-boat/values.png), and [halftone print](examples/paper-boat/print.png). To try it, download the repository and open [interactive.html](examples/paper-boat/interactive.html) in a browser. It works offline. Focus the canvas with Tab; Enter demonstrates the effect and Space pauses it. The page starts paused if reduced motion is enabled.

## Try your own photo

Open the extracted repository in Codex and ask: “Install the skill in `skills/dotwake` as a personal skill.” Start a new chat, attach a photo, and try:

> Use $dotwake to make an interactive halftone print from this photo. Keep the silhouette and the space around it. Show me the value study first.

You can ask for a static PNG only, change the ink and paper colors, or limit motion to a particular part of the scene. Each photo needs its own composition recipe; the included coordinates only fit the paper boat.

## Reproduce the example

From the repository root (Python 3, Pillow, NumPy):

```sh
python3 -m venv .venv
. .venv/bin/activate
python3 -m pip install -r requirements.txt
python3 skills/dotwake/scripts/render.py examples/paper-boat/source.png examples/paper-boat/recipe.json build/paper-boat --mode interactive
```

On Windows PowerShell, activate the environment with `.\.venv\Scripts\Activate.ps1` and use `python` in place of `python3`. Choose a fresh or empty output directory. The command writes two PNGs and one standalone HTML file. Use `--mode static` for PNGs only.

Optional GIF export requires Node.js 18+ and the Canvas package. Run these at the repository root:

```sh
npm install
python3 skills/dotwake/scripts/preview.py build/paper-boat/interactive.html build/paper-boat/preview.gif --width 560 --fps 15
```

[Example recipe](examples/paper-boat/recipe.json) · [Recipe reference (Chinese)](skills/dotwake/references/recipe.md)

Visual inspiration: the halftone landscape at [RicoUI Blocks](https://blocks.ricoui.com/). The paper boat illustration was drawn for this project.
