# Dotwake · v0.1

[简体中文](README.zh-CN.md) · [Download the skill](#install-and-try-it) · [v0.1.2 release notes](https://github.com/jumpervern/dotwake/releases/tag/v0.1.2)

**An agent skill for turning photographs into interactive halftone prints.** A lighthouse reads from its silhouette; a face needs the line of an eyelid. Dotwake starts by deciding what a picture can leave out. It builds a value study, then redraws the remaining shapes in ink dots. Brush across the finished print and the dots briefly scatter into characters before settling back.

## Four photo studies

The GIFs preview the motion. Select a picture for the full-size print, or download the interactive HTML and open it in a browser. Each page works offline.

| Lighthouse | Leaf Shadow |
| :--- | :--- |
| [<img src="examples/lighthouse/preview.gif" alt="Lighthouse — animated halftone study" width="270">](examples/lighthouse/print.png) | [<img src="examples/leaf-shadow/preview.gif" alt="Leaf Shadow — animated halftone study" width="270">](examples/leaf-shadow/print.png) |
| The lantern windows and the edge of the breakwater carry the silhouette. Brush the tower to scatter its pale dots, or tap the sea to send a ripple across the water. | The gaps between the fingers and the tips of the leaf stay sharp. Wall grain drops away, and the leaf shadow sways around its stem. |
| [Value study](examples/lighthouse/values.png) · [Print](examples/lighthouse/print.png) · [Download interactive HTML](https://github.com/jumpervern/dotwake/releases/download/v0.1.2/lighthouse.html) | [Value study](examples/leaf-shadow/values.png) · [Print](examples/leaf-shadow/print.png) · [Download interactive HTML](https://github.com/jumpervern/dotwake/releases/download/v0.1.2/leaf-shadow.html) |

| Under the Brim | Under the Viaduct |
| :--- | :--- |
| [<img src="examples/under-the-brim/preview.gif" alt="Under the Brim — animated halftone study" width="270">](examples/under-the-brim/print.png) | [<img src="examples/viaduct-bend/preview.gif" alt="Under the Viaduct — animated halftone study" width="270">](examples/viaduct-bend/print.png) |
| The finest dots go to the eyes, nose, and mouth. The hat weave recedes; a trace of light crosses the brim and a few strands of hair shift. | Distant windows fade so the curve of the deck and the dark bus windows establish depth. A band of light travels along the viaduct. |
| [Value study](examples/under-the-brim/values.png) · [Print](examples/under-the-brim/print.png) · [Download interactive HTML](https://github.com/jumpervern/dotwake/releases/download/v0.1.2/under-the-brim.html) | [Value study](examples/viaduct-bend/values.png) · [Print](examples/viaduct-bend/print.png) · [Download interactive HTML](https://github.com/jumpervern/dotwake/releases/download/v0.1.2/viaduct-bend.html) |

Lighthouse is an earlier dark-paper prototype. The other three studies use the v0.1 skill’s default blue ink on cream paper and include a composition recipe. The four studies publish finished artwork only; the source photographs are not included.

[Download the Rust gallery: Leaf Shadow, Under the Brim, Under the Viaduct and Paper Wake](https://github.com/jumpervern/dotwake/releases/download/v0.1.2/dotwake-v0.1.2-four-studies.zip). Extract it and open `index.html` to try all four offline.

## Install and try it

[Download v0.1.2 from Releases](https://github.com/jumpervern/dotwake/releases/tag/v0.1.2). Choose the ZIP for the machine that runs your agent’s commands: macOS (Apple silicon or Intel), Linux (ARM64 or x64), or Windows (x64). Extract the asset named `dotwake-v0.1.2-PLATFORM.zip`. **The release needs no Python, Node.js, or Rust installation.** GitHub’s automatically generated Source code archives do not contain an executable.

Run this from the extracted location, using the project directory where you want to use the skill:

```sh
./dotwake/bin/dotwake install --agent claude-code --project "/path/to/project"
```

In Windows PowerShell:

```powershell
.\dotwake\bin\dotwake.exe install --agent claude-code --project "C:\Projects\art"
```

| Host | `--agent` value | Installed inside the project |
| --- | --- | --- |
| Claude Code | `claude-code` | `.claude/skills/dotwake/` |
| DeepSeek Harness (DSH) | `dsh` | `.dsh/skills/dotwake/` |
| Google Antigravity | `antigravity` | `.agents/skills/dotwake/` |
| Codex | `codex` | `.agents/skills/dotwake/` |

Open a new session in that project, attach a photograph, and try:

> Use Dotwake on this portrait. Keep the gaze and the curve of the brim, and simplify the background. Show me the value study first, then make an interactive blue-ink print.

Claude Code accepts `/dotwake`; in Codex you can use `$dotwake`. Other agents with local file and shell access can read the extracted `SKILL.md` and run the bundled executable. The installer preserves local edits; move an older copy aside before upgrading.

Ask for a static print if that is all you need. Both paper and ink colors are adjustable. On the interactive page, brush with a mouse or finger to scatter the dots. Tab to the canvas and press Enter for a demo, or Space to pause and resume. The page respects reduced-motion settings and offers Simplified Chinese in the footer.

## Reproduce the paper boat

[Paper Wake](examples/paper-boat/preview.gif) is a geometric drawing you can use to test the renderer without a private photo. It includes its [source drawing](examples/paper-boat/source.png) and [composition recipe](examples/paper-boat/recipe.json). Put the extracted `dotwake/` folder in the repository root, then run:

```sh
./dotwake/bin/dotwake render examples/paper-boat/source.png examples/paper-boat/recipe.json build/paper-boat
./dotwake/bin/dotwake preview build/paper-boat/interactive.html build/paper-boat/preview.gif --width 560 --fps 15
```

Use a new or empty output directory. The first command writes the value study, print and interactive page. For PNGs alone, add `--mode static` and skip the second command. Compose a fresh recipe when you change the subject. See the [recipe reference](skills/dotwake/references/recipe.en.md) and the [four-study Rust validation report](docs/validation-v0.1.1.md).

Building from source requires Rust and a C compiler: `cargo build --release --locked`. Run `cargo test --release --locked` for the public regression suite. The native renderer embeds its image decoders, animation engine and GIF exporter; the browser plays the resulting HTML directly.

Visual inspiration: the halftone landscape at [RicoUI Blocks](https://blocks.ricoui.com/).
