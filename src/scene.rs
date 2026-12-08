use crate::raster;
use anyhow::{Context, Result, bail, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use image::{DynamicImage, ImageDecoder, ImageReader};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};
pub type Pt = [f64; 2];
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Recipe {
    title: Option<String>,
    space: Option<Pt>,
    width: Option<usize>,
    paper: Option<String>,
    ink: Option<String>,
    period: Option<f64>,
    layers: Vec<Layer>,
    marks: Vec<Mark>,
    demo: Option<[Pt; 2]>,
    #[serde(rename = "waterDemo")]
    water_demo: Option<Pt>,
}
#[derive(Deserialize, Default)]
#[serde(default)]
struct Layer {
    poly: Option<Vec<Pt>>,
    tone: Option<[f64; 5]>,
    step: Option<f64>,
    blur: Option<f32>,
    bands: Option<usize>,
    angle: Option<f64>,
    aspect: Option<f64>,
    motion: Option<String>,
    amp: Option<f64>,
    pivot: Option<Pt>,
    direction: Option<f64>,
    phase: Option<f64>,
}
#[derive(Deserialize, Default)]
#[serde(default)]
struct Mark {
    path: Vec<Pt>,
    strength: Option<f64>,
    step: Option<f64>,
    radius: Option<f64>,
    layer: Option<usize>,
}
#[derive(Serialize, Deserialize)]
pub struct Group {
    m: String,
    a: f64,
    p: Pt,
    d: f64,
    ph: f64,
}
#[derive(Serialize, Deserialize)]
pub struct Scene {
    pub w: usize,
    pub h: usize,
    pub paper: [u8; 3],
    pub ink: [u8; 3],
    pub period: f64,
    groups: Vec<Group>,
    pub dots: String,
    demo: [Pt; 2],
    #[serde(rename = "waterDemo")]
    water_demo: Option<Pt>,
    runs: Vec<(usize, Vec<usize>)>,
}
fn color(s: &str) -> Result<[u8; 3]> {
    ensure!(
        s.len() == 7 && s.starts_with('#') && s.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit),
        "expected #RRGGBB"
    );
    Ok([
        u8::from_str_radix(&s[1..3], 16)?,
        u8::from_str_radix(&s[3..5], 16)?,
        u8::from_str_radix(&s[5..7], 16)?,
    ])
}
pub fn palette(p: [u8; 3], i: [u8; 3]) -> Vec<u8> {
    (0..256)
        .flat_map(|j| {
            (0..3).map(move |k| {
                (p[k] as f64 + (i[k] as f64 - p[k] as f64) * j as f64 / 255.).round_ties_even()
                    as u8
            })
        })
        .collect()
}
fn rgb(indices: &[u8], p: &[u8]) -> Vec<u8> {
    let mut r = Vec::with_capacity(indices.len() * 3);
    for &i in indices {
        r.extend_from_slice(&p[3 * i as usize..3 * i as usize + 3]);
    }
    r
}
fn byte(x: f64) -> u8 {
    (x * 255.).round_ties_even().clamp(0., 255.) as u8
}
struct Print {
    w: usize,
    h: usize,
    indices: Vec<u8>,
    dots: Vec<u8>,
}
impl Print {
    fn point(&mut self, x: f64, y: f64, rx: f64, ry: f64, strength: f64, group: usize) {
        if x < 0. || x >= self.w as f64 || y < 0. || y >= self.h as f64 || strength <= 0. {
            return;
        }
        for n in [
            (x * 8.).round_ties_even() as u16,
            (y * 8.).round_ties_even() as u16,
            (rx * 20.).round_ties_even().clamp(1., 65535.) as u16,
            (ry * 20.).round_ties_even().clamp(1., 65535.) as u16,
        ] {
            self.dots.extend(n.to_le_bytes())
        }
        let j = byte(strength);
        self.dots.extend([j, group as u8]);
        raster::ellipse(
            &mut self.indices,
            3 * self.w,
            [
                ((x - rx) * 3.) as i32,
                ((y - ry) * 3.) as i32,
                ((x + rx) * 3.) as i32,
                ((y + ry) * 3.) as i32,
            ],
            j,
        )
    }
}
fn save(path: &Path, bytes: &[u8], w: usize, h: usize) -> Result<()> {
    image::save_buffer(path, bytes, w as u32, h as u32, image::ColorType::Rgb8)?;
    Ok(())
}
pub fn render(photo: &Path, recipe: &Path, out: &Path, interactive: bool) -> Result<()> {
    ensure!(
        !out.exists() || out.is_dir() && fs::read_dir(out)?.next().is_none(),
        "choose a new or empty output directory"
    );
    let a: Recipe = serde_json::from_slice(&fs::read(recipe).context("read recipe")?)?;
    let paperstr = a.paper.as_deref().unwrap_or("#F8F3E8");
    let inkstr = a.ink.as_deref().unwrap_or("#194D99");
    let paper = color(paperstr)?;
    let ink = color(inkstr)?;
    ensure!(paper != ink, "paper and ink must differ");
    let mut decoder = ImageReader::open(photo)?
        .with_guessed_format()?
        .into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut im = DynamicImage::from_decoder(decoder)?;
    im.apply_orientation(orientation);
    let (iw, ih) = (im.width() as usize, im.height() as usize);
    let [sw, sh] = a.space.unwrap_or([iw as f64, ih as f64]);
    let w = a.width.unwrap_or(720);
    let h = (w as f64 * sh / sw).round_ties_even() as usize;
    ensure!(
        (240..=1400).contains(&w)
            && (100..=3200).contains(&h)
            && sw > 0.
            && sh > 0.
            && (sw / sh / (iw as f64 / ih as f64) - 1.).abs() <= 0.02,
        "check oriented photo aspect ratio and design dimensions"
    );
    let xy = |p: Pt| [p[0] * (w as f64 / sw), p[1] * (h as f64 / sh)];
    let n = a.layers.len();
    ensure!((1..=120).contains(&n), "supply 1–120 layers");
    let mut ids = vec![0; w * h];
    let valid = |p: Pt| p.iter().all(|x| x.is_finite() && x.abs() < 1e7);
    for (i, l) in a.layers.iter().enumerate() {
        if let Some(poly) = &l.poly {
            ensure!(
                poly.len() >= 3 && poly.iter().all(|p| valid(xy(*p))),
                "invalid polygon"
            );
            let ps: Vec<_> = poly.iter().map(|p| xy(*p).map(|v| v as i32)).collect();
            raster::polygon(&mut ids, w, &ps, (i + 1) as u8)
        } else {
            ids.fill((i + 1) as u8)
        }
    }
    let gray: Vec<_> = im
        .to_rgba8()
        .pixels()
        .map(|p| {
            let alpha = p[3] as u32;
            let c = |i: usize| (p[i] as u32 * alpha + paper[i] as u32 * (255 - alpha) + 127) / 255;
            ((19595 * c(0) + 38470 * c(1) + 7471 * c(2) + 32768) >> 16) as u8
        })
        .collect();
    let gray = raster::resize(&gray, iw, ih, w, h, 1);
    let pal = palette(paper, ink);
    let mut values = vec![0u8; w * h];
    let mut art = Print {
        w,
        h,
        indices: vec![0; 9 * w * h],
        dots: Vec::new(),
    };
    let mut groups = Vec::new();
    let mut wet_layers = vec![false; n + 1];
    let period = a.period.unwrap_or(8.);
    ensure!((3. ..=20.).contains(&period), "period must be 3–20 seconds");
    for (i, l) in a.layers.iter().enumerate() {
        let motion = l.motion.as_deref().unwrap_or("none");
        ensure!(
            matches!(motion, "none" | "flow" | "pulse" | "sweep" | "sway"),
            "invalid motion"
        );
        groups.push(Group {
            m: motion.into(),
            a: l.amp.unwrap_or(3.),
            p: xy(l.pivot.unwrap_or([sw / 2., sh / 2.])),
            d: l.direction.unwrap_or(0.).to_radians(),
            ph: l.phase.unwrap_or(0.),
        });
        wet_layers[i + 1] = motion == "flow";
        let [lo, hi, v0, v1, g] = l.tone.unwrap_or([10., 225., 0., 0.92, 1.2]);
        let step = l.step.unwrap_or(5.);
        let bl = l.blur.unwrap_or(2.);
        let aspect = l.aspect.unwrap_or(1.);
        let bands = l.bands.unwrap_or(0);
        ensure!(
            lo >= 0.
                && lo < hi
                && hi <= 255.
                && v0 >= 0.
                && v0 <= v1
                && v1 <= 1.
                && g > 0.
                && g <= 6.
                && (1.5..=40.).contains(&step)
                && (0. ..=50.).contains(&bl)
                && (0.35..=3.).contains(&aspect)
                && (bands == 0 || (2..=32).contains(&bands)),
            "invalid properties on layer {}",
            i + 1
        );
        let mut bounds = [w, h, 0, 0];
        for (k, &id) in ids.iter().enumerate() {
            if id as usize == i + 1 {
                let (x, y) = (k % w, k / w);
                bounds = [
                    bounds[0].min(x),
                    bounds[1].min(y),
                    bounds[2].max(x),
                    bounds[3].max(y),
                ]
            }
        }
        if bounds[0] == w {
            continue;
        }
        let lut: Vec<f32> = (0..256)
            .map(|lum| {
                let mut t =
                    (((hi as f32 - lum as f32) / (hi - lo) as f32).clamp(0., 1.)).powf(g as f32);
                if bands > 0 {
                    let b = (bands - 1) as f32;
                    t = (t * b).round_ties_even() / b
                }
                v0 as f32 + (v1 - v0) as f32 * t
            })
            .collect();
        let lum = raster::blur(&gray, w, h, bl);
        for (k, &id) in ids.iter().enumerate() {
            if id as usize == i + 1 {
                values[k] = (lut[lum[k] as usize] * 255.).round_ties_even() as u8
            }
        }
        let (s, c) = l.angle.unwrap_or(0.).to_radians().sin_cos();
        let mut ext = [
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ];
        for x in [bounds[0], bounds[2]] {
            for y in [bounds[1], bounds[3]] {
                let (u, v) = (x as f64 * c + y as f64 * s, -(x as f64) * s + y as f64 * c);
                ext = [ext[0].min(u), ext[1].max(u), ext[2].min(v), ext[3].max(v)]
            }
        }
        let pitch = step * 0.90;
        let asp = aspect.sqrt();
        for row in (ext[2] / pitch).floor() as i32 - 1..(ext[3] / pitch).ceil() as i32 + 2 {
            let v = (row as f64 + 0.5) * pitch;
            for col in (ext[0] / step).floor() as i32 - 2..(ext[1] / step).ceil() as i32 + 2 {
                let u = (col as f64 + 0.35 + row.rem_euclid(2) as f64 * 0.5) * step;
                let (x, y) = (u * c - v * s, u * s + v * c);
                if x < 0. || y < 0. || x >= w as f64 || y >= h as f64 {
                    continue;
                }
                let k = y as usize * w + x as usize;
                if ids[k] as usize != i + 1 {
                    continue;
                }
                let val = lut[lum[k] as usize] as f64;
                if val < 0.045 {
                    continue;
                }
                let r = step * (0.085 + 0.41 * val.powf(0.73));
                art.point(x, y, r * asp, r / asp, 0.26 + 0.74 * val.powf(0.55), i)
            }
        }
    }
    groups.push(Group {
        m: "none".into(),
        a: 0.,
        p: [0., 0.],
        d: 0.,
        ph: 0.,
    });
    for m in &a.marks {
        let step = m.step.unwrap_or(3.);
        let r = m.radius.unwrap_or(0.9);
        let q = m.strength.unwrap_or(0.65);
        let group = m.layer.unwrap_or(n);
        ensure!(
            m.path.len() >= 2
                && m.path.iter().all(|p| valid(xy(*p)))
                && (1. ..=40.).contains(&step)
                && r > 0.
                && r <= 10.
                && (0. ..=1.).contains(&q)
                && group <= n,
            "invalid accent"
        );
        let mut at = 0.;
        for pair in m.path.windows(2) {
            let a = xy(pair[0]);
            let b = xy(pair[1]);
            raster::line(
                &mut values,
                w,
                a.map(|v| v as i32),
                b.map(|v| v as i32),
                (r * 1.7).round_ties_even().max(1.) as i32,
                byte(q),
            );
            let dx = b[0] - a[0];
            let dy = b[1] - a[1];
            let len = dx.hypot(dy);
            if len == 0. {
                continue;
            }
            while at <= len {
                art.point(a[0] + dx * at / len, a[1] + dy * at / len, r, r, q, group);
                at += step
            }
            at -= len;
        }
    }
    ensure!(
        !art.dots.is_empty(),
        "no visible ink; inspect the masks and tones"
    );
    let mut runs = Vec::new();
    if wet_layers.contains(&true) {
        for (y, row) in ids.chunks(w).enumerate() {
            let mut wet = false;
            let mut r = Vec::new();
            for (x, &v) in row.iter().enumerate() {
                if wet != wet_layers[v as usize] {
                    r.push(x);
                    wet = !wet
                }
            }
            if wet {
                r.push(w)
            }
            if runs.last().is_none_or(|k: &(usize, Vec<usize>)| k.1 != r) {
                runs.push((y, r))
            }
        }
    }
    let wd = a.water_demo.map(xy);
    if let Some([x, y]) = wd {
        ensure!(
            x >= 0.
                && x < w as f64
                && y >= 0.
                && y < h as f64
                && wet_layers[ids[y as usize * w + x as usize] as usize],
            "waterDemo must be on visible water"
        )
    }
    let demo = a
        .demo
        .unwrap_or([[sw * 0.45, sh * 0.47], [sw * 0.55, sh * 0.52]])
        .map(xy);
    let scene = Scene {
        w,
        h,
        paper,
        ink,
        period,
        groups,
        dots: STANDARD.encode(&art.dots),
        demo,
        water_demo: wd,
        runs,
    };
    fs::create_dir_all(out)?;
    save(&out.join("values.png"), &rgb(&values, &pal), w, h)?;
    save(
        &out.join("print.png"),
        &raster::resize(&rgb(&art.indices, &pal), w * 3, h * 3, w * 2, h * 2, 3),
        w * 2,
        h * 2,
    )?;
    if interactive {
        let title = a
            .title
            .as_deref()
            .unwrap_or("半调点阵")
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&#x27;");
        let html = include_str!("../skills/dotwake/assets/page.html")
            .replace("%%ENGINE%%", ENGINE)
            .replace("%%DATA%%", &serde_json::to_string(&scene)?)
            .replace("%%PAPER%%", paperstr)
            .replace("%%INK%%", inkstr)
            .replace("%%RATIO%%", &(w as f64 / h as f64).to_string())
            .replace("%%TITLE%%", &title);
        fs::write(out.join("interactive.html"), html)?;
    }
    Ok(())
}
pub const ENGINE: &str = include_str!("../skills/dotwake/assets/scene.js");
pub fn read_scene(p: &Path) -> Result<Scene> {
    ensure!(
        fs::metadata(p)?.len() <= 112_000_000,
        "scene file is too large"
    );
    let page = fs::read_to_string(p)?;
    let Some((_, rest)) = page.split_once("<script id=\"art\" type=\"application/json\">") else {
        bail!("missing Dotwake scene")
    };
    let (raw, _) = rest
        .split_once("</script>")
        .context("incomplete Dotwake scene")?;
    let a: Scene = serde_json::from_str(raw)?;
    ensure!(
        (240..=1400).contains(&a.w)
            && (100..=3200).contains(&a.h)
            && (3.0..=20.0).contains(&a.period)
            && !a.groups.is_empty()
            && a.groups.len() <= 256
            && a.dots.len() <= 80_000_000,
        "invalid scene geometry"
    );
    let points = STANDARD.decode(&a.dots).context("invalid packed dots")?;
    ensure!(
        points.len() % 10 == 0
            && points
                .chunks_exact(10)
                .all(|p| (p[9] as usize) < a.groups.len()),
        "invalid packed dot or layer index"
    );
    ensure!(
        a.runs.len() <= a.h
            && a.runs.windows(2).all(|pair| pair[0].0 < pair[1].0)
            && a.runs.iter().all(|(y, spans)| *y < a.h
                && spans.len() % 2 == 0
                && spans.len() <= 2 * a.w
                && spans.iter().all(|&x| x <= a.w)
                && spans.windows(2).all(|x| x[0] <= x[1])),
        "invalid water mask"
    );
    Ok(a)
}
