---
name: dotwake
description: Simplify a supplied photo into a recognizable halftone print. Produce a static PNG or an offline interactive ASCII-particle scene, with an optional looping GIF. Use for photo-to-dot restyling, dot-matrix artwork, or animating a halftone study. Defaults to blue ink on cream paper; both colors are adjustable.
metadata:
  version: "0.1.2"
---
# Dotwake · 点醒

Work in the user's language. A photo and a new composition recipe are the inputs. The same skill and native command work in any agent with local file and shell access.

1. **Read the actual picture.** Choose one subject, two or three distinguishing features, and a region to leave empty. For a face, protect the eyes, mouth, and direction of gaze. Merge background texture instead of turning every detail into dots.
2. **Compose a value study.** Draw masks in the coordinate system of the oriented photo. Keep important negative spaces open; reserve the finest grid for features that would otherwise disappear. Use the [English recipe guide](references/recipe.en.md) or [简体中文画稿说明](references/recipe.md). A recipe belongs to one source image.
3. **Render locally.** Locate the native executable relative to this SKILL.md: `bin/dotwake` on macOS/Linux or `bin/dotwake.exe` on Windows. Resolve its absolute path before running. The release archive must match the computer that actually executes commands (including a remote agent’s OS and CPU). No Python, Node, Rust toolchain, external font, or network service is required for rendering.
   ```text
   <binary> render PHOTO RECIPE.json NEW_OUTPUT_DIR --mode interactive
   <binary> preview NEW_OUTPUT_DIR/interactive.html NEW_PREVIEW.gif --width 420 --fps 15
   ```
   Use a new or empty output directory. The first command produces `values.png`, `print.png` and the standalone `interactive.html`. For static-only requests, use `--mode static` and skip the preview. Render to working copies and leave the original photo untouched. If the source checkout has no binary, install the matching release archive; building from source is an alternative for developers.
4. **Give movement a reason.** Choose one or two effects that fit the picture: leaf shadows sway, a brim catches light, a bridge stays still while light travels along it. Ripples belong only on an explicitly masked water layer. Mouse, touch, keyboard controls and reduced-motion preferences are built into the page.
5. **Check the work.** Compare the original, value study and print as thumbnails. Inspect the important shapes at display size, then brush over the subject and check that it settles back. For a GIF, check timing and the loop. Revise the individual recipe if a picture needs adjustment.
