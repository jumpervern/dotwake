# Dotwake · v0.1

[简体中文](README.zh-CN.md) · [Download the skill](https://github.com/jumpervern/dotwake/releases/download/v0.1.0/dotwake-skill-v0.1.0.zip) · [Release notes](https://github.com/jumpervern/dotwake/releases/tag/v0.1.0)

**A Codex skill for turning photographs into interactive halftone prints.** A lighthouse reads from its silhouette; a face needs the line of an eyelid. Dotwake starts by deciding which details a picture can lose. It makes a value study, then redraws the remaining shapes in ink dots. Brush across the finished print and the dots briefly scatter into characters.

## Four photo studies

The GIFs show the motion. Select a picture for the full-size print, or download the interactive HTML and open it in a browser. Each page works offline.

| Lighthouse | Leaf Shadow |
| :--- | :--- |
| [<img src="examples/lighthouse/preview.gif" alt="Lighthouse — animated halftone study" width="270">](examples/lighthouse/print.png) | [<img src="examples/leaf-shadow/preview.gif" alt="Leaf Shadow — animated halftone study" width="270">](examples/leaf-shadow/print.png) |
| The lantern windows and the edge of the breakwater carry the silhouette. Brush the tower to scatter its pale dots, or tap the sea to make a ripple. | The gaps between the fingers and the tips of the leaf stay sharp. Wall grain drops away, and the leaf shadow sways around its stem. |
| [Value study](examples/lighthouse/values.png) · [Print](examples/lighthouse/print.png) · [Download interactive HTML](https://github.com/jumpervern/dotwake/releases/download/v0.1.0/lighthouse.html) | [Value study](examples/leaf-shadow/values.png) · [Print](examples/leaf-shadow/print.png) · [Download interactive HTML](https://github.com/jumpervern/dotwake/releases/download/v0.1.0/leaf-shadow.html) |

| Under the Brim | Under the Viaduct |
| :--- | :--- |
| [<img src="examples/under-the-brim/preview.gif" alt="Under the Brim — animated halftone study" width="270">](examples/under-the-brim/print.png) | [<img src="examples/viaduct-bend/preview.gif" alt="Under the Viaduct — animated halftone study" width="270">](examples/viaduct-bend/print.png) |
| The finest dots go to the eyes, nose and mouth. The hat weave recedes; a little light crosses the brim and a few strands of hair move. | Distant windows fade so the curve of the deck and the dark bus windows establish depth. A band of light travels along the viaduct. |
| [Value study](examples/under-the-brim/values.png) · [Print](examples/under-the-brim/print.png) · [Download interactive HTML](https://github.com/jumpervern/dotwake/releases/download/v0.1.0/under-the-brim.html) | [Value study](examples/viaduct-bend/values.png) · [Print](examples/viaduct-bend/print.png) · [Download interactive HTML](https://github.com/jumpervern/dotwake/releases/download/v0.1.0/viaduct-bend.html) |

*Lighthouse* is the original dark-paper prototype. The other three studies use the v0.1 skill’s standard blue ink on cream and include a composition recipe. The four studies share finished artwork; the source photographs are not included.

## Try it on your photo

In Codex, ask:

> Install the skill at `skills/dotwake` from the GitHub repository `jumpervern/dotwake`.

For this exact release, download the skill ZIP above, extract it, and ask Codex to install the enclosed `dotwake` folder. Start a new chat, attach a photo and try:

> Use $dotwake on this portrait. Keep the gaze and the shape of the brim, and simplify the background. Show me the value study first, then make an interactive blue-ink print.

Ask for a static print if that is all you need. Paper and ink colors are adjustable. The skill produces a value study and a PNG print; interactive HTML and a looping GIF are optional. On the interactive page, brush with a mouse or finger, or focus the canvas with Tab and press Enter for a demo. Space pauses or resumes. Reduced-motion preferences are respected.

## Reproduce the paper boat

[Paper Wake](examples/paper-boat/preview.gif) is a separate geometric example with both the [source drawing](examples/paper-boat/source.png) and its [recipe](examples/paper-boat/recipe.json). Use it to test the renderer without a private photo. For a different picture, the skill must first make a new recipe.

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

[Example recipe](examples/paper-boat/recipe.json) · [Recipe reference](skills/dotwake/references/recipe.en.md)

Visual inspiration: the halftone landscape at [RicoUI Blocks](https://blocks.ricoui.com/).
