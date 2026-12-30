//! Schemat narysowany przez procesor. Rusza tylko wtedy, gdy przegladarka odebrala grze karte graficzna: po dwoch awariach
//! grafiki Chrome przez dwie minuty nie daje ani WebGPU, ani WebGL, a zwykle plotno dziala zawsze.
//! To wzory z shape.wgsl i paint.wgsl. Ruiny i silnik rakietowy maja tu prostsze barwy.

use crate::flow::SHEET;
use crate::paint::{Frame, Paint, Shape, SIDE};

/// Ile punktow obrazu liczy sie w klatce na poczatek: tyle zdazy telefon. Wiekszy ekran dostaje obraz powiekszony, a szybki procesor
/// z czasem ostrzejszy.
const MOST: f32 = 700_000.0;

type C3 = [f32; 3];

fn fract(v: f32) -> f32 {
    v - v.floor()
}
fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}
fn mix3(a: C3, b: C3, k: f32) -> C3 {
    std::array::from_fn(|n| mix(a[n], b[n], k))
}
fn hash(x: f32, y: f32) -> f32 {
    let q = [fract(x * 0.1031), fract(y * 0.1031), fract(x * 0.1031)];
    let d = q[0] * (q[1] + 33.33) + q[1] * (q[2] + 33.33) + q[2] * (q[0] + 33.33);
    fract((q[0] + q[1] + 2.0 * d) * (q[2] + d))
}
/// Barwa wody i pary: 0 zimna, 1 goraca.
fn heat(t: f32) -> C3 {
    let k = t.clamp(0.0, 1.0) * 2.0;
    mix3(mix3([0.118, 0.482, 0.878], [0.604, 0.357, 0.816], k.min(1.0)), [1.0, 0.478, 0.235], (k - 1.0).max(0.0))
}
fn len(v: [f32; 2]) -> f32 {
    v[0].hypot(v[1])
}
fn cross(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[1] - a[1] * b[0]
}

/// Miejsce w rurze: x wzdluz osi, y w poprzek. Kolanko to cwiartka pierscienia.
fn along(s: &Shape, p: [f32; 2]) -> [f32; 2] {
    let v = [p[0] - s.ab[0], p[1] - s.ab[1]];
    if s.geo[0] == 8.0 {
        let (d, turn, r) = ([s.ab[2], s.ab[3]], s.geo[3].signum(), s.geo[3].abs());
        let from = [d[1] * turn, -d[0] * turn];
        return [(v[0] * d[0] + v[1] * d[1]).atan2(v[0] * from[0] + v[1] * from[1]) * r, (r - len(v)) * turn];
    }
    let w = [s.ab[2] - s.ab[0], s.ab[3] - s.ab[1]];
    let l = len(w).max(1.0e-3);
    let u = [w[0] / l, w[1] / l];
    [v[0] * u[0] + v[1] * u[1], cross(u, v)]
}

fn bite(s: f32, side: f32, r: f32) -> f32 {
    let q = r.abs();
    let h = (q - s.min(side - s)).clamp(0.0, q);
    (q - (q * q - h * h).max(0.0).sqrt()) * if r == 0.0 { 0.0 } else { r.signum() }
}

/// Odleglosc od krawedzi ksztaltu, ujemna w srodku.
fn dist(s: &Shape, p: [f32; 2]) -> f32 {
    let ([ax, ay, bx, by], [kind, r, z, w]) = (s.ab, s.geo);
    let (cx, cy, hx, hy) = ((ax + bx) / 2.0, (ay + by) / 2.0, (bx - ax) / 2.0, (by - ay) / 2.0);
    match kind as u32 {
        1 => {
            let l = len([bx - ax, by - ay]).max(1.0e-3);
            let [x, y] = along(s, p);
            let d = (y.abs() - r / 2.0).max((x - l / 2.0).abs() - l / 2.0);
            if w > 0.0 { d.max((fract(x / w) - 0.5).abs() * w - w * 0.28) } else { d }
        }
        3 => {
            let q = [[ax, ay], [bx, by], [s.alt[0], s.alt[1]]];
            let e: [[f32; 2]; 3] = std::array::from_fn(|n| [q[(n + 1) % 3][0] - q[n][0], q[(n + 1) % 3][1] - q[n][1]]);
            let side = cross(e[0], e[2]).signum();
            let (mut near, mut deep) = (f32::MAX, f32::MAX);
            for n in 0..3 {
                let v = [p[0] - q[n][0], p[1] - q[n][1]];
                let t = ((v[0] * e[n][0] + v[1] * e[n][1]) / (e[n][0] * e[n][0] + e[n][1] * e[n][1])).clamp(0.0, 1.0);
                near = near.min(len([v[0] - e[n][0] * t, v[1] - e[n][1] * t]));
                deep = deep.min(side * cross(v, e[n]));
            }
            -near * deep.signum()
        }
        4 => {
            let mut u = ((p[0] - ax) / (bx - ax)).clamp(0.0, 1.0);
            if s.alt[2] > 0.5 { u = 1.0 - u }
            let slope = hy * (1.0 - r) / (bx - ax);
            (((p[1] - cy).abs() - hy * mix(r, 1.0, u)) / (1.0 + slope * slope).sqrt()).max((ax - p[0]).max(p[0] - bx))
        }
        6 => {
            let v = (((p[1] - ay) / (by - ay)).clamp(0.0, 1.0) - 0.32) / 0.68;
            (((p[0] - cx).abs() - hx * (0.62 + 0.38 * v * v)) * 0.95).max((ay - p[1]).max(p[1] - by))
        }
        7 => len([p[0] - ax, p[1] - ay]) - r,
        8 => {
            let [x, y] = along(s, p);
            (y.abs() - r / 2.0).max((-x).max(x - w.abs() * std::f32::consts::FRAC_PI_2))
        }
        9 => {
            let (y, nose, t) = (p[1] - cy, ax + r - p[0], 1.0 - (bx - p[0]) / w.max(1.0e-3));
            let d = if nose > 0.0 {
                let (a, b) = (len([nose / r, y / hy]), len([nose / (r * r), y / (hy * hy)]));
                a * (a - 1.0) / b.max(1.0e-9)
            } else if t > 0.0 {
                let fall = (hy - s.alt[0]) * t.powf(0.8);
                ((y.abs() - hy + fall * t) / (1.0 + (1.8 * fall / w).powi(2)).sqrt()).max(p[0] - bx)
            } else { y.abs() - hy };
            if s.alt[1] > 0.5 { d.max(y) } else { d }
        }
        10 => {
            let l = len([bx - ax, by - ay]).max(1.0e-3);
            let ([x, y], back) = (along(s, p), s.alt[3] > 1.5);
            let (t, o) = (z + if back { -y } else { y }, if back { x - l } else { -x });
            (y.abs() - r / 2.0).max(o.max(-l - o - bite(t, w, s.alt[1]) + bite(z, w, s.alt[1])))
        }
        k => {
            let r = r.min(hx.min(hy));
            let (x, y) = ((p[0] - cx).abs() - hx + r, (p[1] - cy).abs() - hy + r);
            let d = len([x.max(0.0), y.max(0.0)]) + x.max(y).min(0.0) - r;
            // Lustro wody: wszystko nad nim jest wyciete.
            if k == 0 && w > 0.0 { d.max(w - p[1]) } else { d }
        }
    }
}

pub struct Soft {
    pub size: [usize; 2],
    most: f32,
    /// Czas ostatnich klatek [ms] i ile ich bylo przy tej wielkosci.
    pace: (f32, u32),
    /// Swiatlo w kazdym punkcie, liniowe jak na karcie.
    light: Vec<C3>,
    /// Gotowy obraz: punkty RGBA wierszami.
    pub rgba: Vec<u8>,
    /// Tablice zamiast potegowania: barwa na swiatlo, swiatlo na bajt i krycie liter.
    lin: Vec<f32>,
    byte: Vec<u8>,
    ink: Vec<f32>,
}

impl Default for Soft {
    fn default() -> Self {
        let lin = |v: f32| if v < 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
        let code = |v: f32| if v <= 0.0031308 { 12.92 * v } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
        Soft {
            size: [0; 2],
            most: MOST,
            pace: (0.0, 0),
            light: vec![],
            rgba: vec![],
            lin: (0..=1023).map(|n| lin(n as f32 / 1023.0)).collect(),
            byte: (0..=4095).map(|n| (255.0 * code(n as f32 / 4095.0) + 0.5) as u8).collect(),
            ink: (0..=1020).map(|n| (n as f32 / 1020.0).powf(0.85)).collect(),
        }
    }
}

impl Soft {
    fn lin(&self, c: C3) -> C3 {
        c.map(|v| self.lin[(v.clamp(0.0, 1.0) * 1023.0 + 0.5) as usize])
    }

    /// Barwa materialu w punkcie, liniowa, i krycie.
    fn material(&self, s: &Shape, f: &Frame, sheet: &[[u8; 4]], p: [f32; 2]) -> (C3, f32) {
        let id = s.mat[0] as u32;
        let at = [(p[0] - f.org[0]) / f.zoom, (p[1] - f.org[1]) / f.zoom];
        let (col, mut a) = ([s.col[0], s.col[1], s.col[2]], s.col[3]);
        if id == 23 {
            let cell = s.mat[3];
            let to = if s.alt[3] > 0.5 {
                let snap = |n: usize| ((at[n] / cell).floor() + 0.5) * cell * f.zoom + f.org[n];
                let l = along(s, [snap(0), snap(1)]);
                let wide = s.geo[1] / f.zoom;
                let rows = (wide / cell).round().max(1.0);
                [(l[0] / f.zoom + s.alt[0]) / cell, ((l[1] / f.zoom / wide + 0.5) * rows).floor().clamp(0.0, rows - 1.0)]
            } else {
                [((p[0] - s.alt[0]) / (cell * f.zoom)).floor(), ((p[1] - s.alt[1]) / (cell * f.zoom)).floor()]
            };
            let n = (s.mat[1] + to[0].max(0.0)).floor() as usize + (s.mat[2] + to[1].max(0.0)).floor() as usize * SHEET[0];
            let q = sheet.get(n).map_or([0.0; 4], |q| q.map(|v| v as f32 / 255.0));
            if q[0] > 0.5 {
                let c = if q[2] >= 0.004 { heat(q[2]) } else { [0.12, 0.44, 0.82] };
                return (self.lin(mix3(c.map(|v| v * (0.42 + 1.1 * q[3])), [0.90, 0.95, 1.0], q[1])), 1.0);
            }
            return (self.lin(mix3([0.72, 0.82, 0.90], [1.0, 0.91, 0.77], q[2])), (q[1] * a).min(1.0));
        }
        if id > 40 {
            // Wybuchy, ruiny i silnik: sama barwa, a obloki rozplywaja sie ku brzegom.
            let mid = [(s.ab[0] + s.ab[2]) / 2.0, (s.ab[1] + s.ab[3]) / 2.0];
            let half = [((s.ab[2] - s.ab[0]) / 2.0).abs().max(1.0), ((s.ab[3] - s.ab[1]) / 2.0).abs().max(1.0)];
            let fade = (1.0 - len([(p[0] - mid[0]) / half[0], (p[1] - mid[1]) / half[1]])).clamp(0.0, 1.0);
            return match id {
                50 | 51 | 55 => (self.lin([0.50, 0.54, 0.58]), a * fade * 0.8),
                54 | 42 => (self.lin([1.0, 0.55, 0.18]), a * fade),
                52 | 53 => (self.lin([0.10, 0.34, 0.50]), a * 0.6 * (at[1] * f.zoom + f.org[1] > s.alt[0]) as u8 as f32),
                49 => (self.lin(mix3([0.30, 0.33, 0.38], [1.0, 0.45, 0.10], ((s.mat[2] - 750.0) / 1500.0).clamp(0.0, 1.0))), a),
                45 => (self.lin([0.45, 0.65, 0.85]), a * 0.5),
                _ => (self.lin([0.46, 0.50, 0.56]), a),
            };
        }
        let side = if id == 9 { 10.0 } else { 2.5 };
        let c = [(at[0] / side).floor(), (at[1] / side).floor()];
        let deep = || ((at[1] - s.alt[0]) / (s.alt[1] - s.alt[0]).max(1.0)).clamp(0.0, 1.0);
        let beat = s.mat[3] * 10.0 / side;
        let mut c3 = col;
        match id {
            1 => c3 = if s.mat[1] >= 0.001 { heat(s.mat[1]) } else { [0.12, 0.44, 0.82] },
            2 => c3 = mix3([0.66, 0.78, 0.86], [1.0, 0.90, 0.75], s.mat[1]),
            4 => {
                let rise = c[1] + (f.time * 4.0 * (3.0 + 5.0 * hash(c[0], 3.0))).floor();
                c3 = if s.mat[1] * (1.15 - deep()) >= hash(c[0] + 5.0, rise + 5.0) { [0.82, 0.92, 1.0] } else if s.mat[2] >= 0.06 { heat(s.mat[2]) } else { [0.10, 0.40, 0.78] };
            }
            5 => {
                let tower = s.geo[0] == 6.0;
                c3 = [0.55, 0.68, 0.80];
                let there = s.mat[1] * (1.0 - if tower { 0.45 } else { 0.75 } * deep()) >= hash(c[0] + 9.0, c[1] + beat.floor() + 9.0);
                a *= (there && !(tower && at[1] > s.alt[1])) as u8 as f32;
            }
            8 => {
                let l = if s.geo[0] == 8.0 { s.geo[3].abs() * std::f32::consts::FRAC_PI_2 } else { len([s.ab[2] - s.ab[0], s.ab[3] - s.ab[1]]) };
                c3 = heat(mix(s.mat[1], s.mat[2], (along(s, p)[0] / l.max(1.0)).clamp(0.0, 1.0)));
            }
            10 => {
                a *= (s.mat[2] >= hash(c[0] + 31.0, c[1] - beat.floor() + 31.0)) as u8 as f32;
                c3 = heat(s.mat[1] * (1.0 - deep()));
            }
            9 => c3 = if fract((c[0] + c[1]) * 0.5) >= 0.5 { [0.72, 0.40, 0.16] } else { [0.88, 0.54, 0.24] },
            _ => {}
        }
        if matches!(id, 3 | 7 | 9) { return (self.lin(c3), a) }
        // Ziarno plynie z woda.
        let flow = if s.geo[0] == 1.0 {
            let v = [s.ab[2] - s.ab[0], s.ab[3] - s.ab[1]];
            let l = len(v).max(1.0e-3);
            [(v[0] / l * beat + 0.5).floor(), (v[1] / l * beat + 0.5).floor()]
        } else { [0.0; 2] };
        let k = 0.78 + 0.40 * hash(c[0] - flow[0] + 17.0, c[1] - flow[1] + 17.0);
        (self.lin(c3.map(|v| v * k)), a)
    }

    fn shape(&mut self, s: &Shape, p: &Paint, f: &Frame, k: f32) {
        let ([ax, ay, bx, by], [kind, r, stroke, w]) = (s.ab, s.geo);
        let id = kind as u32;
        let (mut lo, mut hi) = ([ax.min(bx), ay.min(by)], [ax.max(bx), ay.max(by)]);
        let grow = match id {
            1 => r,
            3 => {
                for n in 0..2 { (lo[n], hi[n]) = (lo[n].min(s.alt[n]), hi[n].max(s.alt[n])) }
                stroke
            }
            5 | 7 => r,
            8 => { (lo, hi) = ([ax, ay], [ax, ay]); w.abs() + r / 2.0 }
            10 => r + s.alt[1].abs(),
            _ => 0.0,
        } + 0.5 / k + 1.0;
        let [wide, high] = self.size;
        // Od ktorego punktu obrazu zaczyna sie to, co lezy dalej niz `v`.
        let px = |v: f32, most: usize| (v * k - 0.5).ceil().clamp(0.0, most as f32) as usize;
        let (x0, x1, y0, y1) = (px(lo[0] - grow, wide), px(hi[0] + grow, wide), px(lo[1] - grow, high), px(hi[1] + grow, high));
        if x0 >= x1 || y0 >= y1 || s.col[3] <= 0.001 { return }
        let flat = self.lin([s.col[0], s.col[1], s.col[2]]);
        let mut light = std::mem::take(&mut self.light);
        let put = |to: &mut C3, c: C3, a: f32| if a > 0.001 { for n in 0..3 { to[n] = c[n] * a + to[n] * (1.0 - a) } };
        let stroke = if id == 10 { 0.0 } else { stroke };
        let edge = stroke.max(0.0) + 0.5 / k;
        for y in y0..y1 {
            let row = &mut light[y * wide..(y + 1) * wide];
            let q = (y as f32 + 0.5) / k;
            // Srodek prostokata nie ma krawedzi, wiec odleglosc jest w nim niepotrzebna.
            let deep = (q - ay).min(by - q);
            let (mut from, mut to) = (x1, x1);
            if id == 0 && w <= 0.0 && deep >= edge {
                let r = r.min((bx - ax).min(by - ay) / 2.0);
                let pad = if deep > r { edge } else { edge.max(r) };
                (from, to) = (px(ax + pad, wide), px(bx - pad, wide));
                if from >= to { (from, to) = (x1, x1) }
            }
            let mut x = x0;
            while x < x1 {
                if x == from {
                    if stroke <= 0.0 {
                        for (n, c) in row[from..to].iter_mut().enumerate() {
                            let (col, a) = if s.mat[0] > 0.5 { self.material(s, f, &p.sheet, [((from + n) as f32 + 0.5) / k, q]) } else { (flat, s.col[3]) };
                            put(c, col, a);
                        }
                    }
                    x = to;
                    continue;
                }
                let at = [(x as f32 + 0.5) / k, q];
                let c = &mut row[x];
                x += 1;
                match id {
                    2 => {
                        // Cztery proby na punkt, bo na mniejszym obrazie litery tez sa mniejsze.
                        let (u, v) = ((s.alt[2] - s.alt[0]) * SIDE as f32 / (bx - ax), (s.alt[3] - s.alt[1]) * SIDE as f32 / (by - ay));
                        let mut sum = 0;
                        for n in 0..4 {
                            let o = 0.25 / k;
                            let (x, y) = (at[0] + if n & 1 == 0 { -o } else { o }, at[1] + if n & 2 == 0 { -o } else { o });
                            if x < ax || x >= bx || y < ay || y >= by { continue }
                            let (tx, ty) = ((s.alt[0] * SIDE as f32 + (x - ax) * u) as usize, (s.alt[1] * SIDE as f32 + (y - ay) * v) as usize);
                            sum += p.atlas[ty.min(SIDE - 1) * SIDE + tx.min(SIDE - 1)] as usize;
                        }
                        put(c, flat, s.col[3] * self.ink[sum]);
                    }
                    5 => {
                        let e = (1.0 - len([at[0] - ax, at[1] - ay]) / r).clamp(0.0, 1.0);
                        for n in 0..3 { c[n] += flat[n] * s.col[3] * e * e }
                    }
                    _ => {
                        let mut d = dist(s, at);
                        if stroke > 0.0 { d = (d + stroke / 2.0).abs() - stroke / 2.0 }
                        let cover = (0.5 - d * k).clamp(0.0, 1.0);
                        if cover <= 0.0 { continue }
                        let (mut col, a) = if s.mat[0] > 0.5 { self.material(s, f, &p.sheet, at) } else { (flat, s.col[3]) };
                        if id == 11 {
                            // Wyrwa po wybuchu z postrzepionym, osmalonym brzegiem.
                            let v = [(at[0] - s.alt[0]) / w / s.alt[2], (at[1] - s.alt[1]) / s.alt[2]];
                            let l = len(v);
                            let turn = (v[1].atan2(v[0]) / std::f32::consts::TAU + 0.5) * 31.0;
                            let far = (l - 0.95 - 0.15 * (1.0 - (2.0 * fract(turn) - 1.0).abs()) * hash(turn.floor() + 3.0, s.alt[3] * 10.0)) * s.alt[2] / f.zoom;
                            if far < 0.0 { continue }
                            col = col.map(|v| v * mix(0.25, 1.0, (far / 60.0).min(1.0)));
                        }
                        put(c, col, a * cover);
                    }
                }
            }
        }
        self.light = light;
    }

    /// Klatka trwala `ms`: gdy jest z czego, nastepne beda ostrzejsze, a gdy brakuje czasu, mniejsze.
    pub fn paced(&mut self, ms: f32) {
        let (sum, n) = (self.pace.0 + ms, self.pace.1 + 1);
        self.pace = (sum, n);
        if n < 15 { return }
        let mean = sum / n as f32;
        self.pace = (0.0, 0);
        if mean < 24.0 && self.size[0] * self.size[1] >= (0.9 * self.most) as usize { self.most = (self.most * 1.4).min(6.0e6) }
        if mean > 75.0 { self.most = (self.most / 1.4).max(0.4 * MOST) }
    }
    /// Rysuje klatke do `rgba`.
    pub fn draw(&mut self, p: &Paint, f: &Frame) {
        let k = (self.most / (f.screen[0] * f.screen[1]).max(1.0)).sqrt().min(1.0);
        self.size = f.screen.map(|v| (v * k).round().max(1.0) as usize);
        self.light.clear();
        self.light.resize(self.size[0] * self.size[1], [0.0; 3]);
        for s in &p.shapes { self.shape(s, p, f, k) }
        self.rgba.resize(4 * self.light.len(), 255);
        for (to, c) in self.rgba.chunks_exact_mut(4).zip(&self.light) {
            for n in 0..3 { to[n] = self.byte[(c[n].clamp(0.0, 1.0) * 4095.0 + 0.5) as usize] }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame() -> Frame {
        Frame { screen: [64.0, 48.0], org: [0.0; 2], zoom: 1.0, white: 1.0, ..Default::default() }
    }
    fn dot(s: &mut Soft, p: &Paint, x: usize, y: usize) -> [u8; 3] {
        let n = 4 * (y * 64 + x);
        s.draw(p, &frame());
        s.rgba[n..n + 3].try_into().unwrap()
    }

    #[test]
    fn prostokat_ramka_kolo_i_poswiata() {
        let (mut s, mut p) = (Soft::default(), Paint::new());
        p.rect(0.0, 0.0, 64.0, 48.0, 0.0, [0.2, 0.4, 0.6, 1.0]);
        assert_eq!(dot(&mut s, &p, 1, 1), [51, 102, 153], "barwa przechodzi przez swiatlo i z powrotem");
        p.rect(10.0, 10.0, 20.0, 20.0, 6.0, [1.0, 0.0, 0.0, 1.0]);
        assert_eq!([dot(&mut s, &p, 20, 20), dot(&mut s, &p, 20, 11), dot(&mut s, &p, 31, 20)], [[255, 0, 0], [255, 0, 0], [51, 102, 153]]);
        assert_eq!(dot(&mut s, &p, 10, 10), [51, 102, 153], "zaokraglony rog");
        p.frame(40.0, 10.0, 20.0, 20.0, 0.0, 2.0, [1.0; 4]);
        assert_eq!([dot(&mut s, &p, 41, 20), dot(&mut s, &p, 50, 20)], [[255; 3], [51, 102, 153]], "ramka jest pusta w srodku");
        p.disc(50.0, 20.0, 4.0, [0.0, 1.0, 0.0, 1.0]);
        assert_eq!(dot(&mut s, &p, 50, 20), [0, 255, 0]);
        p.glow(10.0, 40.0, 8.0, [1.0; 4]);
        assert!(dot(&mut s, &p, 10, 40)[0] > 200 && dot(&mut s, &p, 20, 45) == [51, 102, 153]);
    }

    /// Kazdy skrot dla srodka prostokata daje to samo, co wzor na odleglosc.
    #[test]
    fn srodek_zgadza_sie_z_krawedzia() {
        for (r, stroke) in [(0.0, 0.0), (7.0, 0.0), (30.0, 0.0), (0.0, 3.0), (9.0, 2.0)] {
            let (mut s, mut p) = (Soft::default(), Paint::new());
            p.frame(5.3, 4.8, 50.2, 37.9, r, stroke, [1.0; 4]);
            let q = p.shapes[0];
            s.draw(&p, &frame());
            let out = &s.rgba;
            for y in 0..48 { for x in 0..64 {
                let mut d = dist(&q, [x as f32 + 0.5, y as f32 + 0.5]);
                if stroke > 0.0 { d = (d + stroke / 2.0).abs() - stroke / 2.0 }
                let want = s.byte[((0.5 - d).clamp(0.0, 1.0) * 4095.0 + 0.5) as usize];
                assert!(out[4 * (y * 64 + x)].abs_diff(want) < 4, "{x} {y} r {r} obrys {stroke}: {} {want}", out[4 * (y * 64 + x)]);
            } }
        }
    }

    /// Szybki procesor dochodzi do pelnej ostrosci, a wolny schodzi nizej, ale nie bez konca.
    #[test]
    fn ostrosc_idzie_za_procesorem() {
        let p = Paint::new();
        let f = Frame { screen: [2000.0, 1000.0], ..frame() };
        let run = |ms: f32| {
            let mut s = Soft::default();
            for _ in 0..200 { s.draw(&p, &f); s.paced(ms) }
            s.size
        };
        assert_eq!(run(5.0), [2000, 1000]);
        assert_eq!(run(50.0), [1183, 592]);
        assert!(run(200.0)[0] > 700 && run(200.0)[0] < 800, "{:?}", run(200.0));
    }

    /// Kazda gotowa elektrownia rysuje sie w ruchu i po awarii, na telefonie i na duzym ekranie.
    #[test]
    fn cala_gra_bez_karty() {
        use crate::{app::{App, Input}, plan::{Fuel, Plan}};
        let mut s = Soft::default();
        for fuel in [Fuel::Bwr, Fuel::Rbmk, Fuel::Pwr, Fuel::Pool, Fuel::Sub, Fuel::Rocket, Fuel::Heavy, Fuel::Pebble] {
            let mut a = App::new();
            a.folder = std::env::temp_dir().join(format!("elektrownia-procesor-{}", std::process::id()));
            a.open(Plan::ready(fuel));
            a.start();
            for (w, h, dpi) in [(1080.0, 2257.0, 2.625), (2560.0, 1300.0, 1.0)] {
                a.dpi = dpi;
                let f = a.frame(&Input::default(), w, h, 0.05);
                s.draw(a.paint(), &f);
                let out = &s.rgba;
                let lit = out.chunks_exact(4).filter(|c| c[0].max(c[1]).max(c[2]) > 90).count();
                assert!(lit > out.len() / 4 / 50, "{fuel:?} {w}x{h}: jasnych punktow jest {lit}");
                assert!(s.size[0] * s.size[1] <= 702_000);
            }
        }
    }
}
