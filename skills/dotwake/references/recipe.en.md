# Composition recipe

[中文](recipe.md)

Write one UTF-8 JSON file per source image. Give coordinates in the oriented image’s pixel space, or in another space of the same aspect ratio. The renderer does not find subjects: the skill chooses what to keep and draws the masks.

```json
{
  "title": "Leaf by the window",
  "space": [600, 800],
  "width": 720,
  "paper": "#F8F3E8",
  "ink": "#194D99",
  "period": 8,
  "layers": [
    {"name":"sill", "poly":[[0,640],[600,605],[600,800],[0,800]], "tone":[20,210,0.04,0.42,1.4], "step":7, "blur":5},
    {"name":"leaf", "poly":[[130,210],[460,210],[460,536],[130,536]], "tone":[35,165,0,0.96,1.15], "step":4.5, "blur":2, "motion":"sway", "amp":3, "pivot":[290,520]}
  ],
  "marks": [{"path":[[0,640],[600,605]], "strength":0.45, "step":5, "radius":0.8}],
  "demo": [[290,350],[300,380]]
}
```

- **Canvas.** The entire source is used. If cropping is necessary, crop a copy before drawing the masks. `width` is the design width (240–1400); the print is exported at twice that width. The generated HTML stores point data, not the original photo.
- **Layer order.** List `layers` from back to front. A later polygon replaces the layer below throughout its footprint. Omit `poly` to cover the whole frame. Areas outside the masks remain paper. Use `tone: [0,255,0,0,1]` to cut a hole.
- **Tone.** `tone: [black,white,min,max,gamma]` maps blurred luminance to ink coverage: at or below `black` you get `max`; at or above `white` you get `min`. Coverage runs from 0 to 1. Larger gamma values lighten the midtones. Optional `bands` quantizes the tonal range; try 4–12.
- **Grid.** `step` is dot spacing; use a finer grid locally for an eye or lantern window. `blur` suppresses texture before sampling. `angle` rotates the grid in degrees. `aspect` stretches the dots horizontally (1 = circular). `step`, `blur`, dot radius, and animation amplitude use design pixels; polygon and pivot coordinates use `space`.
- **Accents.** Each entry in `marks` is a dotted path. Its `strength` is 0–1. Set optional `layer` to a zero-based layer index if the accent should inherit its motion.
- **Motion.** Choose `none` (default), `sway` around a pivot, `sweep` for moving light, `flow` for water, or `pulse` for a small change in the dots. `amp` controls intensity, `direction` gives the sweep angle in degrees, and `phase` offsets a layer by a fraction of one cycle. A cycle (`period`) is 3–20 seconds. Only a visible `flow` layer responds to ripples.
- **Demonstration.** Optional `demo` sets the two endpoints for a keyboard or GIF brush stroke. For water scenes, `waterDemo` must fall inside a visible water layer. Check playback on the actual subject, both while brushing and after release.

From the skill directory, run:

```sh
python3 scripts/render.py INPUT.png recipe.json NEW_OUTPUT_DIR --mode interactive
```

Use an empty or new output directory. Static mode writes a value study and a print; interactive mode also writes an offline HTML file. To export a GIF, run this with Pillow and Node 18+ with a resolvable `@napi-rs/canvas`:

```sh
python3 scripts/preview.py NEW_OUTPUT_DIR/interactive.html NEW_OUTPUT_DIR/preview.gif --width 400 --fps 15
```

If the host supplies Node separately, set `HALFTONE_NODE` to its executable and add the module root to `NODE_PATH`. The GIF uses the same drawing code as the HTML.
