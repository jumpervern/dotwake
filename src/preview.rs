//! Stream the unmodified browser scene's draw commands into an in-process CPU canvas.
use crate::scene::{self, ENGINE};
use anyhow::{Context as _, Result, ensure};
use rquickjs::{Context, Function, Runtime, TypedArray};
use std::{
    borrow::Cow,
    fs::{self, OpenOptions},
    io::BufWriter,
    path::Path,
};
use tiny_skia::{Color, FillRule, Mask, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform};
fn js<T>(r: rquickjs::Result<T>) -> Result<T> {
    r.map_err(|e| anyhow::anyhow!("animation runtime: {e}"))
}
struct Canvas {
    fixed: Pixmap,
    frame: Pixmap,
    mask: Option<Mask>,
    pending: PathBuilder,
    sx: f32,
    sy: f32,
}
fn paint(v: u8) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(v, v, v, 255);
    p
}
impl Canvas {
    fn new(w: u16, h: u16, sw: usize, sh: usize) -> Result<Self> {
        let pix = || Pixmap::new(w.into(), h.into()).context("GIF canvas too large");
        Ok(Self {
            fixed: pix()?,
            frame: pix()?,
            mask: None,
            pending: PathBuilder::new(),
            sx: w as f32 / sw as f32,
            sy: h as f32 / sh as f32,
        })
    }
    fn run(&mut self, cmds: &[f32]) {
        for a in cmds.chunks_exact(6) {
            let op = a[0] as i32;
            match op {
                1 | 2 => {
                    let (x, y, rx, ry) = (
                        a[1] * self.sx,
                        a[2] * self.sy,
                        a[3] * self.sx,
                        a[4] * self.sy,
                    );
                    let dst = if op == 1 {
                        &mut self.fixed
                    } else {
                        &mut self.frame
                    };
                    oval(dst, self.mask.as_ref(), x, y, rx, ry, a[5] as u8);
                }
                3 | 4 => {
                    let v = a[1] as u8;
                    if op == 3 {
                        self.fixed.fill(Color::from_rgba8(v, v, v, 255))
                    } else if let Some(mask) = self.mask.as_ref() {
                        let rect = Rect::from_xywh(
                            0.,
                            0.,
                            self.frame.width() as f32,
                            self.frame.height() as f32,
                        )
                        .unwrap();
                        self.frame
                            .fill_rect(rect, &paint(v), Transform::identity(), Some(mask))
                    } else {
                        self.frame.fill(Color::from_rgba8(v, v, v, 255))
                    }
                }
                5 => self.frame.data_mut().copy_from_slice(self.fixed.data()),
                6 => self.pending = PathBuilder::new(),
                7 => {
                    if let Some(r) = Rect::from_ltrb(
                        (a[1] - a[3]) * self.sx,
                        (a[2] - a[3]) * self.sy,
                        (a[1] + a[3]) * self.sx,
                        (a[2] + a[3]) * self.sy,
                    ) {
                        self.pending.push_oval(r)
                    }
                }
                8 => {
                    let mut m = Mask::new(self.frame.width(), self.frame.height()).unwrap();
                    if let Some(p) =
                        std::mem::replace(&mut self.pending, PathBuilder::new()).finish()
                    {
                        m.fill_path(&p, FillRule::Winding, true, Transform::identity())
                    }
                    self.mask = Some(m)
                }
                9 => self.mask = None,
                10 => self.glyph(a[4] as u8, a[1], a[2], a[3], a[5] as u8),
                _ => unreachable!(),
            }
        }
    }
    // Built-in strokes for the seven transient monospace characters; no system font required.
    fn glyph(&mut self, c: u8, x: f32, y: f32, size: f32, level: u8) {
        let paths: &[&[(f32, f32)]] = match c {
            b'0' => &[
                &[
                    (1., 0.),
                    (3., 0.),
                    (4., 1.5),
                    (4., 5.5),
                    (3., 7.),
                    (1., 7.),
                    (0., 5.5),
                    (0., 1.5),
                    (1., 0.),
                ],
                &[(0.7, 5.5), (3.3, 1.5)],
            ],
            b'1' => &[&[(0.5, 1.5), (2., 0.), (2., 7.)], &[(0., 7.), (4., 7.)]],
            b'/' => &[&[(0., 7.), (4., 0.)]],
            b'=' => &[&[(0., 2.5), (4., 2.5)], &[(0., 4.5), (4., 4.5)]],
            b'+' => &[&[(0., 3.5), (4., 3.5)], &[(2., 1.5), (2., 5.5)]],
            b':' => &[&[(2., 2.), (2., 2.8)], &[(2., 5.5), (2., 6.3)]],
            _ => &[
                &[(0., 2.), (4., 5.)],
                &[(0., 5.), (4., 2.)],
                &[(2., 1.), (2., 6.)],
            ],
        };
        let sc = size / 10.;
        let mut b = PathBuilder::new();
        for line in paths {
            for (j, &(i, k)) in line.iter().enumerate() {
                let xx = (x + (i - 2.) * sc) * self.sx;
                let yy = (y + (k - 3.5) * sc) * self.sy;
                if j == 0 {
                    b.move_to(xx, yy)
                } else {
                    b.line_to(xx, yy)
                }
            }
        }
        if let Some(p) = b.finish() {
            let stroke = Stroke {
                width: (sc * self.sx).max(0.45),
                ..Default::default()
            };
            self.frame.stroke_path(
                &p,
                &paint(level),
                &stroke,
                Transform::identity(),
                self.mask.as_ref(),
            )
        }
    }
}
// Integrate each subpixel scanline horizontally. Small, densely packed dots
// need fractional coverage; a single pixel-center sample causes shimmer.
fn oval(dst: &mut Pixmap, mask: Option<&Mask>, cx: f32, cy: f32, rx: f32, ry: f32, value: u8) {
    if rx <= 0. || ry <= 0. {
        return;
    }
    let w = dst.width() as usize;
    let h = dst.height() as i32;
    let l = ((cx - rx).floor() as i32).clamp(0, w as i32);
    let r = ((cx + rx).ceil() as i32).clamp(0, w as i32);
    for y in ((cy - ry).floor() as i32).clamp(0, h)..((cy + ry).ceil() as i32).clamp(0, h) {
        let mut segments = [(0., 0.); 8];
        for (i, v) in segments.iter_mut().enumerate() {
            let yy = (y as f32 + (i as f32 + 0.5) / 8. - cy) / ry;
            if yy.abs() < 1. {
                let dx = (1. - yy * yy).sqrt() * rx;
                *v = (cx - dx, cx + dx)
            }
        }
        for x in l..r {
            let k = y as usize * w + x as usize;
            let cov = segments
                .iter()
                .map(|&(a, b)| (b.min(x as f32 + 1.) - a.max(x as f32)).max(0.))
                .sum::<f32>()
                / 8.;
            let maskv = mask.map_or(255, |m| m.data()[k]);
            let alpha = (cov * maskv as f32).round() as u32;
            if alpha != 0 {
                let p = &mut dst.data_mut()[k * 4..k * 4 + 4];
                let v = ((p[0] as u32 * (255 - alpha) + value as u32 * alpha + 127) / 255) as u8;
                p.copy_from_slice(&[v, v, v, 255])
            }
        }
    }
}
fn quantize(p: &[u8]) -> [u8; 256] {
    // v0.1's paletted GIF maps the lower six bits per channel to the nearest ink.
    std::array::from_fn(|i| {
        let c = &p[i * 3..i * 3 + 3];
        (0..256)
            .min_by_key(|j| {
                (0..3)
                    .map(|k| ((c[k] & 252) as i32 - p[j * 3 + k] as i32).pow(2))
                    .sum::<i32>()
            })
            .unwrap() as u8
    })
}
fn frame(
    indices: &[u8],
    previous: &[u8],
    w: u16,
    h: u16,
    delay: u16,
    transparent: Option<u8>,
) -> gif::Frame<'static> {
    let (mut l, mut t, mut r, mut b) = (w, h, 0, 0);
    if previous.is_empty() {
        l = 0;
        t = 0;
        r = w;
        b = h
    } else {
        for (i, (a, p)) in indices.iter().zip(previous).enumerate() {
            if a != p {
                let x = (i % w as usize) as u16;
                let y = (i / w as usize) as u16;
                l = l.min(x);
                t = t.min(y);
                r = r.max(x + 1);
                b = b.max(y + 1)
            }
        }
    }
    if l >= r {
        l = 0;
        t = 0;
        r = 1;
        b = 1
    }
    let mut rows = Vec::with_capacity((r - l) as usize * (b - t) as usize);
    for y in t..b {
        let range = y as usize * w as usize + l as usize..y as usize * w as usize + r as usize;
        if let Some(key) = transparent.filter(|_| !previous.is_empty()) {
            for i in range {
                rows.push(if indices[i] == previous[i] {
                    key
                } else {
                    indices[i]
                })
            }
        } else {
            rows.extend_from_slice(&indices[range])
        }
    }
    gif::Frame {
        transparent: transparent.filter(|_| !previous.is_empty()),
        left: l,
        top: t,
        width: r - l,
        height: b - t,
        delay,
        dispose: gif::DisposalMethod::Keep,
        buffer: Cow::Owned(rows),
        ..Default::default()
    }
}
pub fn export(page: &Path, dest: &Path, width: u16, fps: u8) -> Result<()> {
    ensure!(!dest.exists(), "choose an unused GIF destination");
    let art = scene::read_scene(page)?;
    let height = (width as f64 * art.h as f64 / art.w as f64).round() as u16;
    let n = (art.period * fps as f64).round_ties_even() as u32;
    let ticks = (100. * art.period).round_ties_even();
    let palette = scene::palette(art.paper, art.ink);
    let lut = quantize(&palette);
    let transparent = (0..=255u8).find(|k| !lut.contains(k));
    let data = serde_json::to_string(&art)?;
    let rt = js(Runtime::new())?;
    rt.set_memory_limit(384 * 1024 * 1024);
    let ctx = js(Context::full(&rt))?;
    if let Some(p) = dest.parent() {
        fs::create_dir_all(p)?
    }
    let file = OpenOptions::new().write(true).create_new(true).open(dest)?;
    let result = ctx.with(|cx| -> Result<()> {
        js(cx.globals().set("sceneJSON", data))?;
        js(cx.eval::<(), _>(ENGINE))?;
        js(cx.eval::<(), _>(include_str!("record.js")))?;
        let next: Function = js(cx.globals().get("nextFrame"))?;
        let mut canvas = Canvas::new(width, height, art.w, art.h)?;
        let mut enc = gif::Encoder::new(BufWriter::new(file), width, height, &palette)?;
        enc.set_repeat(gif::Repeat::Infinite)?;
        let mut prev = Vec::new();
        for i in 0..n {
            let arr: TypedArray<f32> = js(next.call((i, n, width, height)))?;
            canvas.run(arr.as_ref());
            let idx: Vec<u8> = canvas
                .frame
                .data()
                .chunks_exact(4)
                .map(|p| lut[p[0] as usize])
                .collect();
            let delay = (((i + 1) as f64 * ticks / n as f64).round_ties_even()
                - (i as f64 * ticks / n as f64).round_ties_even()) as u16;
            enc.write_frame(&frame(&idx, &prev, width, height, delay, transparent))?;
            prev = idx;
        }
        use std::io::Write;
        enc.into_inner()?.flush()?;
        Ok(())
    });
    if result.is_err() {
        let _ = fs::remove_file(dest);
    }
    result
}
