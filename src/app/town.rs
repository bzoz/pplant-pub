//! Miasto w burzy: szesc dzielnic, ktorych okna swieca wtedy, gdy model daje im prad. Nic tu nie rusza sie samo.

use super::*;
use crate::plant::{Wires, STREETS};
use crate::shift::Shift;

const WALL: Col = hex(0x1D2C4F);
const RIM: Col = hex(0x4A5F8C);
const LAMP: Col = hex(0xFFD98A);

/// Co z miasta widac na rysunku.
pub(super) struct Town {
    /// Ile dzielnic ma prad: zapalaja sie od lewej.
    lit: usize,
    /// O ile wiecej niz zwykle bierze kazda z nich: tuz po przylaczeniu swieci najmocniej.
    surge: [f32; STREETS],
    /// Jasnosc okien: wolna turbina daje slaby prad.
    volts: f32,
    /// Linia do miasta: cala i pod napieciem, cala i martwa albo zerwana.
    line: Wires,
}

impl Town {
    pub(super) fn of(d: &Shift, p: &Plant) -> Self {
        Town {
            lit: d.awake(p),
            surge: std::array::from_fn(|n| p.streets.get(n).map_or(0.0, |t| p.surge(*t) as f32)),
            volts: if p.alone.is_some() { ((p.speed as f32 - 0.94) / 0.045).clamp(0.0, 1.0) } else { 1.0 },
            line: if p.wires == Wires::Dead && !p.streets.is_empty() { Wires::Live } else { p.wires },
        }
    }
    /// Rysuje miasto w prostokacie; ziemia lezy na jego dolnej krawedzi.
    pub(super) fn draw(&self, p: &mut Paint, s: f32, r: R) {
        let [x0, y0, wide, tall] = r;
        // Kabel pod ziemia zajmuje pasek na dole, a slup miejsce z lewej.
        let (ground, mast) = (y0 + tall - 9.0 * s, 34.0 * s);
        let slot = (wide - mast) / STREETS as f32;
        let u = (slot / 104.0).min((ground - y0) / 68.0);
        self.pylon(p, s, [x0, ground], mast, (40.0 * u).max(26.0 * s).min(ground - y0));
        p.line([x0, ground], [x0 + wide, ground], 1.5 * s, RIM);
        for n in 0..STREETS {
            let on = n < self.lit;
            let x = x0 + mast + slot * n as f32;
            // Kabel pod ziemia swieci do ostatniej dzielnicy, ktora ma prad.
            p.line([if n == 0 { x0 + mast - 8.0 * s } else { x }, ground + 6.0 * s], [x + slot * if n + 1 == STREETS { 0.5 } else { 1.0 }, ground + 6.0 * s], 2.0 * s, WORK.edge);
            if on { p.line([if n == 0 { x0 + mast - 8.0 * s } else { x - slot * 0.5 }, ground + 6.0 * s], [x + slot * 0.5, ground + 6.0 * s], 2.0 * s, ACCENT) }
        }
        for n in 0..STREETS {
            let on = n < self.lit;
            let x = x0 + mast + slot * n as f32;
            let bright = if on { 0.45 + 0.55 * self.volts } else { 0.0 };
            if on { p.glow(x + slot / 2.0, ground - 22.0 * u, (0.62 * slot).min(ground - y0), alpha(LAMP, bright * (0.16 + 0.3 * self.surge[n]))) }
            p.disc(x + slot / 2.0, ground + 6.0 * s, 3.0 * s, if on { ACCENT } else { RIM });
            District { p, u, x: x + (slot - 100.0 * u) / 2.0, y: ground, bright }.draw(n);
        }
    }
    /// Slup linii wysokiego napiecia. Zerwany przewod wisi, a caly dochodzi do miasta.
    fn pylon(&self, p: &mut Paint, s: f32, at: V2, wide: f32, tall: f32) {
        let (x, y) = (at[0] + 0.36 * wide, at[1]);
        let c = if self.line == Wires::Live { ACCENT } else { hex(0x7E90B5) };
        for d in [-1.0, 1.0] {
            p.line([x + d * 6.0 * s, y], [x, y - tall], 1.6 * s, RIM);
            p.line([x + d * 4.2 * s, y - 0.3 * tall], [x - d * 2.6 * s, y - 0.56 * tall], 1.2 * s, RIM);
        }
        let arm = y - 0.74 * tall;
        p.line([x - 8.0 * s, arm], [x + 8.0 * s, arm], 1.6 * s, RIM);
        let (from, to) = ([x + 8.0 * s, arm + 2.0 * s], [at[0] + wide - 8.0 * s, y + 6.0 * s]);
        if self.line == Wires::Down {
            p.line(from, [from[0] + 1.5 * s, from[1] + 0.34 * tall], 1.8 * s, RED);
            p.line(to, [to[0] - 1.0 * s, to[1] - 0.26 * tall], 1.8 * s, RED);
        } else {
            p.line(from, [to[0], from[1] + 0.3 * tall], 1.8 * s, c);
            p.line([to[0], from[1] + 0.3 * tall], to, 1.8 * s, c);
        }
        p.disc(from[0], arm, 2.2 * s, c);
    }
}

/// Jedna dzielnica: rysuje sie w polu 100 na 66 jednostek, z zerem na ziemi po lewej.
struct District<'a> {
    p: &'a mut Paint,
    u: f32,
    x: f32,
    y: f32,
    /// Jak jasno swieca okna; 0, gdy nie ma pradu.
    bright: f32,
}

impl District<'_> {
    fn at(&self, x: f32, y: f32) -> V2 {
        [self.x + x * self.u, self.y - y * self.u]
    }
    fn wall(&self) -> Col {
        blend(WALL, hex(0x2F4678), self.bright)
    }
    fn rim(&self) -> Col {
        blend(RIM, hex(0x93A5C6), self.bright)
    }
    fn body(&mut self, x: f32, w: f32, h: f32) {
        let (a, u) = (self.at(x, h), self.u);
        let (c, r) = (self.wall(), self.rim());
        self.p.rect(a[0], a[1], w * u, h * u, 0.0, c);
        self.p.frame(a[0], a[1], w * u, h * u, 0.0, 1.1 * u, r);
    }
    /// Okno. Kilka zostaje ciemnych takze wtedy, gdy jest prad: nie wszyscy sa w domu.
    fn pane(&mut self, x: f32, y: f32, w: f32, h: f32, home: bool) {
        let (a, u) = (self.at(x, y + h), self.u);
        let c = if self.bright > 0.0 && home { blend(WORK.deep, LAMP, self.bright) } else { WORK.deep };
        self.p.rect(a[0], a[1], w * u, h * u, 0.0, c);
    }
    /// Budynek z rownymi rzedami okien.
    fn block(&mut self, x: f32, w: f32, h: f32, cols: usize, rows: usize) {
        self.body(x, w, h);
        let (dx, dy) = ((w - 3.0) / cols as f32, (h - 5.0) / rows as f32);
        for n in 0..cols * rows {
            let (i, j) = (n % cols, n / cols);
            self.pane(x + 1.5 + dx * (i as f32 + 0.5) - 2.2, 3.5 + dy * (j as f32 + 0.5) - 2.2, 4.4, 4.4, (n * 7 + x as usize) % 6 != 0);
        }
    }
    fn roof(&mut self, x: f32, w: f32, from: f32, h: f32) {
        let (a, b, c) = (self.at(x, from), self.at(x + w, from), self.at(x + w / 2.0, from + h));
        let (wall, rim, u) = (self.wall(), self.rim(), self.u);
        self.p.tri(a, b, c, 0.0, wall);
        self.p.line(a, c, 1.3 * u, rim);
        self.p.line(c, b, 1.3 * u, rim);
    }
    fn house(&mut self, x: f32, w: f32, h: f32, top: f32) {
        self.block(x, w, h, 2, 1);
        self.roof(x - 2.0, w + 4.0, h, top);
    }
    fn tree(&mut self, x: f32, h: f32) {
        let (a, b, u) = (self.at(x, 0.0), self.at(x, h), self.u);
        self.p.line(a, b, 1.4 * u, RIM);
        self.p.disc(b[0], b[1], 4.6 * u, blend(hex(0x1D3A44), hex(0x2F6257), self.bright));
    }
    fn draw(&mut self, n: usize) {
        let u = self.u;
        match n {
            // Szpital dostaje prad pierwszy.
            0 => {
                self.block(4.0, 34.0, 25.0, 4, 2);
                self.block(62.0, 34.0, 25.0, 4, 2);
                self.block(36.0, 28.0, 46.0, 3, 3);
                let (c, on) = (self.at(50.0, 53.5), self.bright > 0.0);
                let col = if on { blend(WALL, RED, self.bright) } else { RIM };
                self.p.rect(c[0] - 6.0 * u, c[1] - 1.9 * u, 12.0 * u, 3.8 * u, 0.0, col);
                self.p.rect(c[0] - 1.9 * u, c[1] - 6.0 * u, 3.8 * u, 12.0 * u, 0.0, col);
            }
            // Bloki.
            1 => {
                self.block(5.0, 25.0, 45.0, 3, 5);
                self.block(36.0, 25.0, 34.0, 3, 4);
                self.block(67.0, 28.0, 53.0, 3, 6);
            }
            // Stare miasto z kosciolem.
            2 => {
                self.house(5.0, 22.0, 17.0, 11.0);
                self.block(43.0, 27.0, 18.0, 3, 1);
                self.roof(42.0, 29.0, 18.0, 12.0);
                self.body(32.0, 13.0, 37.0);
                self.roof(31.0, 15.0, 37.0, 25.0);
                self.pane(36.3, 24.0, 4.4, 7.0, true);
                self.pane(36.3, 8.0, 4.4, 7.0, true);
                self.house(75.0, 20.0, 21.0, 11.0);
            }
            // Srodmiescie.
            3 => {
                let (a, b) = (self.at(39.0, 56.0), self.at(39.0, 66.0));
                self.p.line(a, b, 1.4 * u, RIM);
                self.block(4.0, 21.0, 38.0, 2, 4);
                self.block(28.0, 22.0, 57.0, 3, 7);
                self.block(53.0, 20.0, 47.0, 2, 6);
                self.block(76.0, 20.0, 31.0, 2, 3);
            }
            // Domki.
            4 => {
                self.house(6.0, 22.0, 14.0, 11.0);
                self.tree(33.5, 11.0);
                self.house(41.0, 22.0, 18.0, 12.0);
                self.house(71.0, 22.0, 14.0, 11.0);
            }
            // Fabryka: hala z dachem w zeby i komin.
            _ => {
                self.body(8.0, 9.0, 57.0);
                self.block(22.0, 72.0, 20.0, 7, 1);
                for i in 0..4 {
                    let x = 22.0 + 18.0 * i as f32;
                    let (a, b, c) = (self.at(x, 20.0), self.at(x + 18.0, 20.0), self.at(x, 32.0));
                    let (wall, rim) = (self.wall(), self.rim());
                    self.p.tri(a, b, c, 0.0, wall);
                    self.p.line(a, c, 1.3 * u, rim);
                    self.p.line(c, b, 1.3 * u, rim);
                }
                let c = self.at(12.5, 53.0);
                self.p.disc(c[0], c[1], 2.3 * u, if self.bright > 0.0 { RED } else { WORK.deep });
            }
        }
    }
}

impl App {
    /// Gdzie w burzy stoi miasto: na stojacym telefonie u gory tablicy burzy, na lezacym nad nia, a na komputerze w jej prawej czesci.
    pub(super) fn town_box(&self, w: f32, h: f32) -> Option<R> {
        if !self.stormy() || self.menu || self.rules || self.in_hall() { return None }
        let s = self.scale;
        if !self.small {
            let wide = 0.38 * (w - 718.0 * s);
            return Some([w - 394.0 * s - wide, h - 270.0 * s, wide, 142.0 * s]);
        }
        let b = self.helm(w, h)?;
        if self.upright { return Some([b[0], b[1], b[2], TOWER * s]) }
        // W 3D widac prawdziwe miasto, a rozwinieta lista alarmow potrzebuje calego miejsca.
        if self.deep() || self.alarmed && self.siren.is_some() { return None }
        let (wide, tall) = (FLAT[0] * s, FLAT[1] * s);
        Some([b[0] + b[2] - wide, b[1] - 8.0 * s - tall, wide, tall])
    }
    /// Karta miasta nad tablica na lezacym telefonie: lezy na polu schematu, wiec schemat i alarmy ja omijaja.
    pub(super) fn town_card(&self, w: f32, h: f32) -> Option<R> {
        self.town_box(w, h).filter(|_| self.small && !self.upright)
    }
    /// Miasto w burzy razem z tym, ile pradu dostaje.
    pub(super) fn town(&mut self, k: &mut Ink, w: f32, h: f32) {
        self.town = self.town_box(w, h);
        let (Some(r), s) = (self.town, self.scale) else { return };
        let Some((d, p)) = self.run.as_ref().and_then(|r| Some((r.shift.as_ref()?, &r.plant))) else { return };
        let tower = self.small && self.upright;
        // Pod naglowkiem tablicy miasto jest jej czescia, a gdzie indziej ma wlasne ciemne niebo.
        if !tower {
            let m = if self.small { 0.0 } else { 6.0 * s };
            k.p.rect(r[0], r[1] + m, r[2] - m, r[3] - 2.0 * m, 8.0 * s, if self.small { WORK.panel } else { WORK.deep });
            if self.small { k.p.frame(r[0], r[1], r[2], r[3], 8.0 * s, 1.5 * s, WORK.edge) }
        }
        let mw = format!("{} MW", num(d.given(p), 0));
        let (edge, line) = (r[0] + r[2] - 16.0 * s, r[1] + if tower { 24.0 } else if self.small { 21.0 } else { 27.0 } * s);
        let px = if self.small { 16.0 } else { 17.0 };
        k.p.right(edge, line, &mw, px * s, Bold, LINE);
        if !tower {
            let long = k.p.width(&mw, px * s, Bold);
            k.name(r[0] + 14.0 * s, line, tr("Miasto dostaje"), px, edge - long - r[0] - 24.0 * s, WORK.sub);
        }
        let (side, top, foot) = (14.0 * s, if tower { 32.0 } else if self.small { 27.0 } else { 36.0 } * s, if tower { 0.0 } else if self.small { 4.0 } else { 12.0 } * s);
        Town::of(d, p).draw(k.p, s, [r[0] + side, r[1] + top, r[2] - 2.0 * side, r[3] - top - foot]);
    }
}

/// Wysokosc naglowka z miastem na stojacym telefonie i wielkosc karty miasta na lezacym.
pub(super) const TOWER: f32 = 88.0;
const FLAT: V2 = [440.0, 98.0];
