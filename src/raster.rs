//! Reference-compatible 8-bit ink rasterization. See docs/THIRD-PARTY.txt.
use std::f64::consts::PI;

fn taps(src: usize, dst: usize) -> Vec<(usize, Vec<i32>)> {
    let scale = src as f64 / dst as f64;
    let radius = scale.max(1.0);
    (0..dst)
        .map(|i| {
            let c = (i as f64 + 0.5) * scale;
            let l = ((c - 3. * radius + 0.5) as isize).max(0) as usize;
            let r = (((c + 3. * radius + 0.5) as usize).min(src)).max(l);
            let ws: Vec<_> = (l..r)
                .map(|k| {
                    let x = (k as f64 - c + 0.5) / radius;
                    if x == 0. {
                        1.
                    } else if x.abs() >= 3. {
                        0.
                    } else {
                        let a = x * PI;
                        (a.sin() / a) * ((a / 3.).sin() / (a / 3.))
                    }
                })
                .collect();
            let sum: f64 = ws.iter().sum();
            (
                l,
                ws.iter()
                    .map(|v| (v / sum * 4194304.).round() as i32)
                    .collect(),
            )
        })
        .collect()
}
pub fn resize(src: &[u8], w: usize, h: usize, nw: usize, nh: usize, ch: usize) -> Vec<u8> {
    let mut tmp = vec![0; nw * h * ch];
    if w == nw {
        tmp.copy_from_slice(src)
    } else {
        let t = taps(w, nw);
        for y in 0..h {
            for (x, (lo, ws)) in t.iter().enumerate() {
                for k in 0..ch {
                    let start = (y * w + lo) * ch + k;
                    let s = ws
                        .iter()
                        .enumerate()
                        .fold(1 << 21, |acc, (j, v)| acc + src[start + j * ch] as i32 * v);
                    tmp[(y * nw + x) * ch + k] = (s >> 22).clamp(0, 255) as u8;
                }
            }
        }
    }
    if h == nh {
        return tmp;
    }
    let mut out = vec![0; nw * nh * ch];
    let stride = nw * ch;
    for (y, (lo, ws)) in taps(h, nh).iter().enumerate() {
        for x in 0..stride {
            let s = ws.iter().enumerate().fold(1 << 21, |acc, (j, v)| {
                acc + tmp[(lo + j) * stride + x] as i32 * v
            });
            out[y * stride + x] = (s >> 22).clamp(0, 255) as u8;
        }
    }
    out
}
pub fn blur(src: &[u8], w: usize, h: usize, sigma: f32) -> Vec<u8> {
    if sigma == 0. {
        return src.to_vec();
    }
    let s = sigma * sigma / 3.;
    let l = ((((12. * s as f64 + 1.).sqrt() - 1.) / 2.).floor()) as f32;
    let a = (2. * l + 1.) * (l * (l + 1.) - 3. * s) / (6. * (s - (l + 1.) * (l + 1.)));
    let rad = l + a;
    let r = rad as isize;
    let ww = (16777216f32 / (rad * 2. + 1.)) as u32;
    let fw = (16777216 - (2 * r as u32 + 1) * ww) / 2;
    let mut v = src.to_vec();
    let mut next = vec![0; v.len()];
    for (n, lines, stride, step) in [(w, h, w, 1), (h, w, 1, w)] {
        for _ in 0..3 {
            for line in 0..lines {
                let base = line * stride;
                let at = |q: isize| v[base + q.clamp(0, n as isize - 1) as usize * step] as i64;
                let mut sum: i64 = (-r..=r).map(at).sum();
                for x in 0..n as isize {
                    let (left, right) = (at(x - r - 1), at(x + r + 1));
                    next[base + x as usize * step] =
                        ((sum * ww as i64 + (left + right) * fw as i64 + (1 << 23)) >> 24) as u8;
                    sum += right - at(x - r);
                }
            }
            std::mem::swap(&mut v, &mut next);
        }
    }
    v
}
pub fn span(buf: &mut [u8], w: usize, x0: i32, x1: i32, y: i32, v: u8) {
    if y < 0 || y as usize >= buf.len() / w {
        return;
    }
    let l = x0.max(0) as usize;
    let r = (x1 + 1).clamp(0, w as i32) as usize;
    if l < r {
        let off = y as usize * w;
        buf[off + l..off + r].fill(v)
    }
}
pub fn polygon(buf: &mut [u8], w: usize, pts: &[[i32; 2]], val: u8) {
    if pts.len() < 2 {
        return;
    }
    let mut edges = Vec::new();
    let ymax = pts.iter().map(|p| p[1]).max().unwrap();
    let ymin = pts.iter().map(|p| p[1]).min().unwrap().max(0);
    for (a, b) in pts.iter().zip(pts.iter().cycle().skip(1)).take(pts.len()) {
        if a[1] == b[1] {
            span(buf, w, a[0].min(b[0]), a[0].max(b[0]), a[1], val)
        } else {
            edges.push((
                a[0],
                a[1],
                a[1].min(b[1]),
                a[1].max(b[1]),
                (b[0] - a[0]) as f32 / (b[1] - a[1]) as f32,
            ))
        }
    }
    let mut xs = Vec::new();
    for y in ymin..=ymax.min((buf.len() / w) as i32 - 1) {
        xs.clear();
        for (i, &(x0, y0, lo, hi, dx)) in edges.iter().enumerate() {
            if y < lo || y > hi {
                continue;
            }
            let mut x = (y - y0) as f32 * dx + x0 as f32;
            if y == hi && y < ymax {
                xs.push(x)
            } else if (y == lo || y == hi) && dx != 0. {
                for &(ox, oy, ol, oh, od) in &edges[..i] {
                    if od == 0.
                        || (y != ol && y != oh)
                        || x.round() != ((y - oy) as f32 * od + ox as f32).round()
                    {
                        continue;
                    }
                    let ny = if y == hi { y - 1 } else { y + 1 };
                    if ny < ol || ny > oh {
                        continue;
                    }
                    let u = (ny - y0) as f32 * dx + x0 as f32;
                    let v = (ny - oy) as f32 * od + ox as f32;
                    if x > u + 1. && x > v + 1. {
                        x = u.max(v).round() + 1.
                    } else if x < u - 1. && x < v - 1. {
                        x = u.min(v).round() - 1.
                    }
                    break;
                }
            }
            xs.push(x)
        }
        xs.sort_unstable_by(f32::total_cmp);
        for p in xs.chunks_exact(2) {
            span(
                buf,
                w,
                p[0].round() as i32,
                if p[1] < 0. {
                    (p[1] + 0.5).floor() as i32
                } else {
                    (p[1] - 0.5).ceil() as i32
                },
                y,
                val,
            )
        }
    }
}
pub fn ellipse(buf: &mut [u8], w: usize, bb: [i32; 4], val: u8) {
    let [l, t, r, b] = bb;
    let a = r - l;
    let h = b - t;
    if a < 0 || h < 0 {
        return;
    }
    let (aa, hh) = (a as i64 * a as i64, h as i64 * h as i64);
    let delta =
        |x: i32, y: i32| (aa * y as i64 * y as i64 + hh * x as i64 * x as i64 - aa * hh).abs();
    let (mut x, mut y) = (a, h % 2);
    let mut seen = -1;
    loop {
        if y != seen {
            let x0 = l + (a - x) / 2;
            let x1 = l + (a + x) / 2;
            span(buf, w, x0, x1, t + (h - y) / 2, val);
            span(buf, w, x0, x1, t + (h + y) / 2, val);
            seen = y;
        }
        if x == a % 2 && y == h {
            break;
        }
        let (mut nx, mut ny) = (x, y + 2);
        let mut d = delta(nx, ny);
        if x > 1 {
            let diag = delta(x - 2, y + 2);
            if d > diag {
                nx = x - 2;
                d = diag
            }
            if d > delta(x - 2, y) {
                nx = x - 2;
                ny = y
            }
        }
        x = nx;
        y = ny;
    }
}
pub fn line(buf: &mut [u8], w: usize, a: [i32; 2], b: [i32; 2], width: i32, val: u8) {
    let (mut x, mut y) = (a[0], a[1]);
    let dx = b[0] - x;
    let dy = b[1] - y;
    if width > 1 && (dx != 0 || dy != 0) {
        let len = (dx as f64).hypot(dy as f64);
        let half = (width - 1) as f64 / 2.;
        let ru = |x: f64| x.signum() * (x.abs() + 0.5).floor();
        let rd = |x: f64| x.signum() * (x.abs() - 0.5).ceil();
        let max = ru(half) / len;
        let min = rd(half) / len;
        let (ax, ay, bx, by) = (
            rd(max * dy as f64) as i32,
            rd(max * dx as f64) as i32,
            rd(min * dy as f64) as i32,
            rd(min * dx as f64) as i32,
        );
        polygon(
            buf,
            w,
            &[
                [x - bx, y + ay],
                [b[0] - bx, b[1] + ay],
                [b[0] + ax, b[1] - by],
                [x + ax, y - by],
            ],
            val,
        );
        return;
    }
    let (sx, sy) = (dx.signum(), dy.signum());
    let (dx, dy) = (dx.abs(), dy.abs());
    if dx > dy {
        let mut e = 2 * dy - dx;
        for _ in 0..dx {
            span(buf, w, x, x, y, val);
            if e >= 0 {
                y += sy;
                e -= 2 * dx
            }
            e += 2 * dy;
            x += sx
        }
    } else {
        let mut e = 2 * dx - dy;
        for _ in 0..dy {
            span(buf, w, x, x, y, val);
            if e >= 0 {
                x += sx;
                e -= 2 * dy
            }
            e += 2 * dx;
            y += sy
        }
    }
    span(buf, w, b[0], b[0], b[1], val)
}
