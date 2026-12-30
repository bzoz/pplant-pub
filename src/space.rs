//! Statek kosmiczny wokol napedu jadrowego: gwiazdy i Mars na schemacie oraz sonda w obu widokach.
//! W widoku realistycznym niebo i planete rysuje karta (space.wgsl), a tutaj jest tylko konstrukcja.

use crate::plan::{Kind, Plan};
use crate::paint::{alpha, blend, hex, Col, Shape, V2};
use crate::scene::{Look, Scene, BEHIND, FIELD, LAMP, LINE, PAINTED, STEEL};

/// Materialy tylko dla statku (real.wgsl): zebrowana sciana, zlota folia, ogniwa sloneczne i panel radiatora.
const ISOGRID: f32 = 31.0;
const FOIL: f32 = 32.0;
const CELLS: f32 = 33.0;
const RADIATOR: f32 = 34.0;

/// Statek wokol napedu, w jednostkach rysunku.
#[derive(Clone, Copy, Debug)]
pub struct Craft {
    /// Przedzial, w ktorym siedzi naped.
    pub bay: [f32; 4],
    /// Srodek wylotu dyszy i polowa jego wysokosci; dysza wystaje za prawa sciane przedzialu.
    pub jet: V2,
    pub mouth: f32,
}

impl Craft {
    /// Kadlub rosnie razem z napedem gracza; na Ziemi nie ma go wcale.
    pub fn of(plan: &Plan) -> Option<Craft> {
        const ROOM: f32 = 32.0;
        let all = plan.engine_box()?;
        // Wszystko poza dysza stoi w srodku.
        let mut b = plan.items.iter().filter(|i| i.kind != Kind::Nozzle).map(|i| i.bounds()).fold(all, |b, i| [b[0], b[1].min(i[1]), b[2], b[3].max(i[3])]);
        let mut jet = ([b[2], (b[1] + b[3]) / 2.0], 0.3 * (b[3] - b[1]));
        if let Some((n, e)) = plan.first(Kind::Nozzle).zip(plan.exhaust()).filter(|(n, _)| !n.flip) {
            // Gardziel dyszy przechodzi przez tylna sciane.
            let last = plan.items.iter().filter(|i| i.kind != Kind::Nozzle).fold(n.bounds()[0], |x, i| x.max(i.bounds()[2]));
            b[2] = last.min(n.center()[0]);
            jet = e;
        }
        Some(Craft { bay: [b[0] - ROOM, b[1] - ROOM, b[2] + 0.8 * ROOM, b[3] + ROOM], jet: jet.0, mouth: jet.1 })
    }
    /// Skala czesci, ktore nie naleza do napedu.
    fn k(&self) -> f32 {
        ((self.bay[3] - self.bay[1]) / 560.0).clamp(0.5, 1.6)
    }
    fn mid(&self) -> f32 {
        (self.bay[1] + self.bay[3]) / 2.0
    }
    /// Sam naped z dysza, bez reszty statku.
    pub fn drive(&self) -> [f32; 4] {
        [self.bay[0], self.bay[1], self.bay[2].max(self.jet[0]), self.bay[3]]
    }
    /// Cala sonda razem z poczatkiem strumienia za dysza.
    pub fn whole(&self) -> [f32; 4] {
        let (b, k) = (self.drive(), self.k());
        let tall = ((b[3] - b[1]) / 2.0 + 205.0 * k).max(475.0 * k);
        [b[0] - 480.0 * k, self.mid() - tall, b[2] + 270.0 * k, self.mid() + tall]
    }
}

/// Barwy czesci w obecnym widoku.
#[derive(Clone, Copy)]
struct Dyes {
    skin: Col,
    dark: Col,
    pale: Col,
    gold: Col,
    beam: Col,
}

impl Scene<'_> {
    /// Ciag silnika statku 0..1.
    pub fn burn(&self) -> Option<f32> {
        self.run.filter(|r| r.0.spec.engine.is_some()).map(|(p, _)| (p.rocket.thrust / 73.0) as f32)
    }
    /// Kosmos zamiast nieba i gruntu, a na nim sonda.
    pub fn space(&mut self, c: Craft) {
        if !self.real() { self.mars(&c) }
        if let Some(b) = self.blown() { self.scatter(&b, false) }
        self.probe(&c);
    }

    /// Schemat: luk Marsa, kilka gwiazd i Fobos.
    fn mars(&mut self, craft: &Craft) {
        let (h, k) = (craft.bay, craft.k());
        let edit = self.look == Look::Edit;
        let (red, star) = if edit { (alpha(LINE, 0.40), alpha(LINE, 0.45)) } else { (hex(0x9A5236), hex(0x8FA3C4)) };
        let line = 1.6 * self.ui / self.zoom;
        let (c, r) = ([h[0] - 40.0 * k, h[3] + 420.0 * k], 520.0 * k);
        let mut seed = 7u32;
        let mut dice = || { seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); (seed >> 8) as f32 / (1u32 << 24) as f32 };
        for _ in 0..70 {
            let at = [h[0] - 1300.0 * k + dice() * 3700.0 * k, h[1] - 900.0 * k + dice() * 2100.0 * k];
            let big = dice() > 0.86;
            let w = line * if big { 1.3 } else { 0.8 + 0.6 * dice() };
            let col = alpha(star, 0.35 + 0.5 * dice());
            // Za planeta i za przedzialem gwiazd nie widac.
            if (at[0] - c[0]).hypot(at[1] - c[1]) < r * 1.02 || at[0] > h[0] && at[0] < h[2] && at[1] > h[1] && at[1] < h[3] { continue }
            self.slab([at[0] - w, at[1] - w, at[0] + w, at[1] + w], w, col, [0.0; 4]);
            if big { for d in [[5.0 * w, 0.0], [0.0, 5.0 * w]] { self.bar([at[0] - d[0], at[1] - d[1]], [at[0] + d[0], at[1] + d[1]], w * 0.7, alpha(col, 0.6), [0.0; 4]) } }
        }
        let disc = |s: &mut Self, c: V2, r: f32, stroke: f32, col: Col| {
            let q = s.at(c);
            s.p.push(Shape { ab: [q[0], q[1], q[0], q[1]], geo: [7.0, r * s.zoom, stroke * s.zoom, 0.0], col, ..Default::default() });
        };
        // Granica dnia i nocy to polowa elipsy.
        let sun: V2 = [-0.846, -0.532];
        let on = |a: f32, w: f32| [c[0] + r * (w * sun[0] * a.cos() - sun[1] * a.sin()), c[1] + r * (w * sun[1] * a.cos() + sun[0] * a.sin())];
        let half = std::f32::consts::FRAC_PI_2;
        if !edit {
            disc(self, c, r, 0.0, hex(0x1A121C));
            // Dzien: trojkaty miedzy skrajem tarczy a terminatorem, z zakladka, zeby nie bylo szpar.
            for n in 0..64 {
                let (a, b) = (half * (n as f32 / 32.0 - 1.0), half * ((n as f32 + 1.4) / 32.0 - 1.0).min(1.0));
                let day = hex(0x33201F);
                self.wedge(on(a, 0.997), on(b, 0.997), on(a, -0.62), day);
                self.wedge(on(b, 0.997), on(b, -0.62), on(a, -0.62), day);
            }
        }
        for n in 0..36 { let a = |n: i32| half * (n as f32 / 18.0 - 1.0); self.bar(on(a(n), -0.62), on(a(n + 1), -0.62), line * 0.8, alpha(red, 0.6), [0.0; 4]) }
        // Czapa polarna, Valles Marineris i wulkany Tharsis.
        let up = |x: f32, y: f32| [c[0] + r * x, c[1] - r * y];
        let mark = |s: &mut Self, pts: &[V2], w: f32| for q in pts.windows(2) { s.bar(up(q[0][0], q[0][1]), up(q[1][0], q[1][1]), w, alpha(red, 0.9), [0.0; 4]) };
        mark(self, &[[-0.66, 0.73], [-0.52, 0.70], [-0.42, 0.75], [-0.28, 0.78], [-0.19, 0.93]], line);
        mark(self, &[[-0.27, 0.17], [-0.15, 0.10], [-0.05, 0.11], [0.06, 0.04], [0.17, 0.05], [0.28, 0.0]], 2.4 * line);
        for (x, y, w) in [(-0.62, 0.42, 0.055), (-0.45, 0.24, 0.032), (-0.50, 0.14, 0.032), (-0.55, 0.03, 0.034)] { disc(self, up(x, y), w * r, line, alpha(red, 0.9)) }
        disc(self, c, r, 1.3 * line, red);
        // Fobos.
        let q = [c[0] + 1.22 * r, c[1] - 0.10 * r];
        self.slab([q[0] - 13.0 * k, q[1] - 9.0 * k, q[0] + 13.0 * k, q[1] + 9.0 * k], 8.0 * k, if edit { alpha(LINE, 0.25) } else { hex(0x5A4A48) }, [0.0; 4]);
    }

    /// Material tylko w widoku realistycznym.
    fn only(&self, mat: [f32; 4]) -> [f32; 4] {
        if self.real() { mat } else { [0.0; 4] }
    }
    /// Kratownica miedzy dwoma koncami: pasy, slupki i zastrzaly, a za nimi ciemniejsza druga sciana. `half` to pol wysokosci na poczatku i na koncu.
    fn truss(&mut self, a: V2, b: V2, half: [f32; 2], bays: usize, w: f32, d: &Dyes) {
        let edit = self.look == Look::Edit;
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        let (u, n) = ([(b[0] - a[0]) / l, (b[1] - a[1]) / l], bays as f32);
        let p = |t: f32, s: f32| { let r = half[0] + (half[1] - half[0]) * t; [a[0] + u[0] * l * t - u[1] * s * r, a[1] + u[1] * l * t + u[0] * s * r] };
        let mat = self.only(BEHIND);
        for back in [true, false] {
            let (s, col, w) = if back { (0.62, if edit { alpha(LINE, 0.22) } else { blend(d.beam, d.dark, 0.75) }, 0.7 * w) } else { (1.0, d.beam, w) };
            for k in 0..bays {
                let (t0, t1) = (k as f32 / n, (k + 1) as f32 / n);
                let turn = if (k % 2 == 0) == back { 1.0 } else { -1.0 };
                self.bar(p(t0, -s * turn), p(t1, s * turn), 0.7 * w, col, mat);
                self.bar(p(t1, -s), p(t1, s), 0.8 * w, col, mat);
            }
            for q in [-s, s] { self.bar(p(0.0, q), p(1.0, q), w, col, mat) }
        }
    }
    /// Skrzydlo z ogniw albo radiator: plyta podzielona na segmenty.
    fn panel(&mut self, b: [f32; 4], n: usize, kind: f32, heat: f32) {
        let edit = self.look == Look::Edit;
        let face = if edit { alpha(LINE, 0.10) } else if kind == CELLS { hex(0x24407E) } else { if self.real() { hex(0x6A7788) } else { hex(0x6C7FA3) } };
        let step = (b[3] - b[1]) / n as f32;
        for k in 0..n {
            let q = [b[0], b[1] + step * (k as f32 + 0.03), b[2], b[1] + step * (k as f32 + 0.97)];
            let mat = self.only([kind, heat, k as f32, 0.0]);
            self.slab(q, 0.0, face, mat);
            if self.real() { continue }
            let line = if edit { alpha(LINE, 0.35) } else { alpha(hex(0x0B1730), 0.55) };
            if edit { self.block(q, 0.0, 1.4 * self.ui / self.zoom, 0.0, alpha(LINE, 0.8), [0.0; 4], [0.0; 2]) }
            let (rows, cols) = if kind == CELLS { (3, 3) } else { (0, 9) };
            for r in 1..=rows { let y = q[1] + (q[3] - q[1]) * r as f32 / (rows + 1) as f32; self.thin([q[0], y], [q[2], y], line) }
            for r in 1..=cols { let x = q[0] + (q[2] - q[0]) * r as f32 / (cols + 1) as f32; self.thin([x, q[1]], [x, q[3]], line) }
        }
    }
    /// Antena paraboliczna z boku: `at` to srodek czaszy, `aim` kierunek, w ktory patrzy.
    fn dish(&mut self, at: V2, aim: V2, r: f32, d: &Dyes) {
        let edit = self.look == Look::Edit;
        let side = [-aim[1], aim[0]];
        let p = |out: f32, s: f32| [at[0] + aim[0] * out + side[0] * s, at[1] + aim[1] * out + side[1] * s];
        let bowl = |t: f32| 0.36 * r * t * t;
        let (rim, mat) = (bowl(1.0), self.only([STEEL, 1.0, 1.0, 0.0]));
        // Nadajnik w ognisku na trzech pretach.
        for s in [-0.86, 0.1, 0.86] { self.bar(p(bowl(s), s * r), p(0.86 * r, 0.0), 0.03 * r, d.beam, mat) }
        self.bar(p(0.78 * r, 0.0), p(0.95 * r, 0.0), 0.15 * r, d.gold, mat);
        const N: usize = 14;
        let t = |n: f32| n / N as f32 * 2.0 - 1.0;
        for n in 0..N {
            // Strona dalsza od Slonca jest ciemniejsza.
            let s = t(n as f32 + 0.5);
            let lit = 0.5 + 0.5 * (side[0] * -0.846 + side[1] * -0.532) * s;
            let col = if edit { hex(0x2A5DB4) } else { blend(d.dark, d.pale, 0.25 + 0.75 * lit) };
            self.bar(p(bowl(s), s * r), p(rim, s * r), 2.06 * r / N as f32, col, mat);
        }
        for n in 0..N { let (a, b) = (t(n as f32), t(n as f32 + 1.0)); self.bar(p(bowl(a), a * r), p(bowl(b), b * r), 0.045 * r, if edit { LINE } else { d.beam }, mat) }
        self.bar(p(rim, -r), p(rim, r), 0.05 * r, if edit { LINE } else { d.pale }, mat);
    }
    /// Male swiatlo pozycyjne: swieci przez `part` okresu `every` sekund.
    fn beacon(&mut self, at: V2, col: Col, every: f32, part: f32, k: f32) {
        let on = (self.time / every).fract() < part;
        let c = if on { col } else { blend(col, hex(0x20242A), 0.8) };
        let mat = self.only([LAMP, if on { 5.0 } else { 0.05 }, 0.0, 0.0]);
        self.slab([at[0] - 2.6 * k, at[1] - 2.6 * k, at[0] + 2.6 * k, at[1] + 2.6 * k], 2.6 * k, c, mat);
        if on && self.look != Look::Edit { self.glow(at, 20.0 * k, alpha(col, 0.35)) }
    }

    /// Sonda: z lewej przyrzady i antena, dalej kratownica, a za nia w przekroju przedzial z napedem.
    pub fn probe(&mut self, craft: &Craft) {
        let torn = self.blown();
        let (real, edit) = (self.real(), self.look == Look::Edit);
        // `f` liczy w strone dziobu od przedniej sciany, `v` w dol od osi statku, a `x` to ulamek dlugosci przedzialu.
        let (h, k, mid, burn) = (craft.bay, craft.k(), craft.mid(), self.burn().unwrap_or(0.0).clamp(0.0, 1.0));
        let (f, x, v) = (|d: f32| h[0] - d * k, |t: f32| h[0] + (h[2] - h[0]) * t, |d: f32| mid + d * k);
        // Scianka przedzialu, na zewnatrz nad (-1) i pod (1) nim.
        let edge = |s: f32, d: f32| if s < 0.0 { h[1] - d * k } else { h[3] + d * k };
        let d = if edit {
            Dyes { skin: hex(0x2A5DB4), dark: hex(0x23509E), pale: hex(0x3A6CC4), gold: hex(0x3A6CC4), beam: alpha(LINE, 0.75) }
        } else if real {
            Dyes { skin: hex(0xB4B8B8), dark: hex(0x3E464E), pale: hex(0xD2D4D0), gold: hex(0xD79A3C), beam: hex(0xA8B0B6) }
        } else {
            Dyes { skin: hex(0x6F84AA), dark: hex(0x3A4C70), pale: hex(0xC4D0E4), gold: hex(0xC79A4A), beam: hex(0x8FA3C4) }
        };
        let foil = self.only([FOIL, 0.0, 0.0, 0.0]);
        let quiet = self.only(BEHIND);
        let rim = 1.6 * self.ui / self.zoom;

        // --- na zewnatrz: radiatory nad i pod przedzialem ---
        for s in [-1.0, 1.0] {
            for (t0, t1) in [(0.17, 0.42), (0.50, 0.75)] {
                // Ten radiator urwal sie razem z gorna sciana.
                if torn.is_some_and(|b| b.gone([x((t0 + t1) / 2.0), edge(s, 0.0)])) { continue }
                let (x0, x1, c) = (x(t0), x(t1), x((t0 + t1) / 2.0));
                for q in [x0 + 26.0 * k, x1 - 26.0 * k] { self.bar([c, edge(s, 0.0)], [q, edge(s, 58.0)], 6.0 * k, d.beam, quiet) }
                self.bar([c, edge(s, 0.0)], [c, edge(s, 58.0)], 9.0 * k, d.beam, quiet);
                let (a, b) = (edge(s, 58.0), edge(s, 198.0));
                self.panel([x0, a.min(b), x1, a.max(b)], 2, RADIATOR, burn);
                // Kolektor, ktorym plynie chlodziwo.
                self.bar([x0 - 5.0 * k, a], [x1 + 5.0 * k, a], 11.0 * k, d.beam, quiet);
            }
        }

        if let Some(b) = torn { self.riddled(&b) }

        // --- skrzydla z ogniwami na maszcie w polowie kratownicy ---
        let mast = f(152.0);
        self.bar([mast, mid - 462.0 * k], [mast, mid + 462.0 * k], 8.0 * k, d.beam, quiet);
        for s in [-1.0, 1.0] {
            let (a, b) = (mid + s * 104.0 * k, mid + s * 452.0 * k);
            self.panel([mast - 50.0 * k, a.min(b), mast + 50.0 * k, a.max(b)], 5, CELLS, 0.0);
            self.bar([mast, a], [mast, b], 5.0 * k, d.beam, quiet);
        }

        // --- kratownica z dwoma zbiornikami helu; przy przedziale rozszerza sie do jego scian ---
        for (q, r) in [(106.0, 38.0), (199.0, 34.0)] {
            let b = [f(q + r), mid - r * k, f(q - r), mid + r * k];
            self.slab(b, r * k, d.gold, foil);
            if edit { self.block(b, r * k, rim, 0.0, LINE, [0.0; 4], [0.0; 2]) }
        }
        for u in [-14.0, 0.0, 12.0] { self.bar([f(260.0), v(u)], [f(20.0), v(u)], 4.0 * k, if edit { alpha(LINE, 0.4) } else if u == 0.0 { hex(0xA8582C) } else { d.dark }, quiet) }
        self.truss([f(250.0), mid], [f(66.0), mid], [58.0 * k, 58.0 * k], 3, 7.0 * k, &d);
        self.truss([f(66.0), mid], [f(12.0), mid], [58.0 * k, (h[3] - h[1]) / 2.0 - 12.0 * k], 1, 8.0 * k, &d);

        // --- glowica: wysiegnik magnetometru, antena, przyrzady i blok w zlotej folii ---
        let tip = [f(450.0), v(320.0)];
        self.truss([f(350.0), v(68.0)], tip, [7.0 * k, 5.0 * k], 14, 2.6 * k, &d);
        self.slab([tip[0] - 13.0 * k, tip[1] - 8.0 * k, tip[0] + 13.0 * k, tip[1] + 14.0 * k], 3.0 * k, d.gold, foil);
        self.bar([f(325.0), v(-80.0)], [f(358.0), v(-172.0)], 9.0 * k, d.beam, quiet);
        self.dish([f(360.0), v(-178.0)], [-0.62, -0.785], 92.0 * k, &d);
        // Kamera i spektrometr patrza do przodu, a radar w dol.
        self.plate([f(420.0), v(-50.0), f(370.0), v(-18.0)], 4.0 * k, d.pale);
        self.plate([f(432.0), v(-55.0), f(416.0), v(-13.0)], 2.0 * k, d.dark);
        self.plate([f(404.0), v(8.0), f(370.0), v(54.0)], 4.0 * k, d.skin);
        self.fill([f(406.0), v(16.0), f(401.0), v(46.0)], 0.0, if edit { LINE } else { hex(0x141B26) });
        self.plate([f(330.0), v(88.0), f(280.0), v(112.0)], 5.0 * k, d.pale);
        let bus = [f(376.0), v(-92.0), f(248.0), v(92.0)];
        self.slab(bus, 9.0 * k, d.gold, foil);
        if edit { self.block(bus, 9.0 * k, rim, 0.0, LINE, [0.0; 4], [0.0; 2]) }
        // Biale oslony elektroniki z zaluzjami.
        for (a, t, w) in [(362.0, -76.0, 46.0), (306.0, -76.0, 46.0), (362.0, 10.0, 102.0)] {
            self.plate([f(a), v(t), f(a - w), v(t + 66.0)], 3.0 * k, d.pale);
            for n in 0..5 { let u = t + 11.0 + 11.0 * n as f32; self.slab([f(a - 6.0), v(u), f(a - w + 6.0), v(u + 3.5)], 0.0, if edit { alpha(LINE, 0.35) } else { d.dark }, quiet) }
        }
        // Dysze korekcyjne.
        for (c, s) in [([f(260.0), v(-98.0)], -1.0), ([f(260.0), v(98.0)], 1.0), ([x(0.93), edge(-1.0, 20.0)], -1.0), ([x(0.93), edge(1.0, 20.0)], 1.0)] {
            if torn.is_some_and(|b| b.gone(c)) { continue }
            self.wedge([c[0], c[1]], [c[0] - 7.0 * k, c[1] + 19.0 * s * k], [c[0] + 7.0 * k, c[1] + 19.0 * s * k], d.dark);
            for q in [-1.0, 1.0] { self.wedge([c[0] + 5.0 * q * k, c[1]], [c[0] + 21.0 * q * k, c[1] - 6.0 * k], [c[0] + 21.0 * q * k, c[1] + 6.0 * k], d.dark) }
            self.plate([c[0] - 9.0 * k, c[1] - 6.0 * k, c[0] + 9.0 * k, c[1] + 6.0 * k], 2.0 * k, d.skin);
        }

        // --- klatka z kratownicy wokol dyszy: niesie rure z wodorem i przenosi ciag na kadlub ---
        let wall = 15.0 * k;
        let reach = craft.jet[0] - h[2];
        if reach > 60.0 * k && torn.is_none() {
            let r = (h[3] - h[1]) / 2.0 - 14.0 * k;
            // Tytan sciemnialy od zaru.
            let cage = Dyes { beam: if real { hex(0x6E675F) } else { d.beam }, ..d };
            self.truss([h[2] + wall, mid], [h[2] + 0.64 * reach, mid], [r, r], 1, 8.0 * k, &cage);
        }

        // --- przedzial napedu w przekroju ---
        let out = [h[0] - wall, h[1] - wall, h[2] + wall, h[3] + wall];
        let hull = self.p.shapes.len();
        let back = self.only([ISOGRID, 1.0 - self.lit(), 0.0, 0.0]);
        self.slab(out, 26.0 * k, if edit { FIELD } else { hex(0x0E1830) }, back);
        let frames = ((h[2] - h[0]) / (175.0 * k)).round().max(2.0) as usize;
        for n in 1..frames {
            // Wregi.
            let c = h[0] + (h[2] - h[0]) * n as f32 / frames as f32;
            let col = if edit { alpha(LINE, 0.22) } else if real { hex(0x4A545E) } else { hex(0x1C2A4A) };
            let mat = self.only([STEEL, 1.0, 1.0, 0.0]);
            self.slab([c - 5.0 * k, h[1], c + 5.0 * k, h[3]], 0.0, col, mat);
        }
        if real {
            for n in 0..frames {
                let c = h[0] + (h[2] - h[0]) * (n as f32 + 0.5) / frames as f32;
                if torn.is_some_and(|b| b.gone([c, h[1]])) { continue }
                self.slab([c - 26.0 * k, h[1], c + 26.0 * k, h[1] + 3.0 * k], 0.0, hex(0x59636D), BEHIND);
                self.lamp([c - 20.0 * k, h[1] + 3.0 * k, c + 20.0 * k, h[1] + 7.0 * k], hex(0xDCE9FF), 3.6);
            }
        }
        if edit {
            self.block(out, 26.0 * k, wall, 0.0, d.skin, [0.0; 4], [0.0; 2]);
            self.block(out, 26.0 * k, rim, 0.0, LINE, [0.0; 4], [0.0; 2]);
            self.block(h, 11.0 * k, 0.6 * rim, 0.0, LINE, [0.0; 4], [0.0; 2]);
        } else {
            // Od zewnatrz folia, pod nia blacha.
            let (q, steel, mat) = (6.0 * k, self.steel(), self.only([STEEL, 0.0, 1.0, 0.0]));
            self.block(out, 26.0 * k, 7.0 * k, 0.0, d.gold, foil, [0.0; 2]);
            self.block([out[0] + q, out[1] + q, out[2] - q, out[3] - q], 20.0 * k, wall - q, 0.0, steel, mat, [0.0; 2]);
        }

        // --- rufa: oslona cieplna wokol dyszy, swiatla i blask silnika ---
        let aft = h[2] + wall;
        let (axis, wide) = (craft.jet[1], craft.mouth);
        for (a, b) in [(h[1] + 6.0 * k, axis - 0.62 * wide), (axis + 0.62 * wide, h[3] - 6.0 * k)] {
            if b - a < 40.0 * k { continue }
            self.plate([aft - k, a, aft + 11.0 * k, b], 3.0 * k, d.dark);
            let (n, mat) = (((b - a) / (28.0 * k)).round().max(1.0), self.only(PAINTED));
            for i in 0..n as usize { let c = a + (i as f32 + 0.5) * (b - a) / n; self.slab([aft + 9.0 * k, c - 9.0 * k, aft + 15.0 * k, c + 9.0 * k], 2.0 * k, d.skin, mat) }
        }
        if let Some(b) = torn { self.bite(hull, &b) }
        self.beacon([f(330.0), v(-97.0)], hex(0xFFFFFF), 2.4, 0.05, k);
        self.beacon([x(0.06), edge(-1.0, 19.0)], hex(0xFF3B30), 1.9, 0.45, k);
        self.beacon([x(0.06), edge(1.0, 19.0)], hex(0x34D07A), 1.9, 0.45, k);
        if torn.is_none() { self.beacon([x(0.985), edge(-1.0, 19.0)], hex(0xFF3B30), 1.9, 0.45, k) }
        self.beacon([tip[0], tip[1] + 17.0 * k], hex(0xFFC56B), 3.1, 0.08, k);
        // Na schemacie blask strumienia na rufie; w widoku realistycznym sam gaz oswietla konstrukcje.
        if burn > 0.01 && !edit && !real {
            let live = burn.sqrt() * (0.47 + 0.03 * (self.time * 31.0).sin() * (self.time * 17.0).cos());
            self.glow([craft.jet[0], axis], 2.0 * wide, alpha(hex(0xE59AB8), 0.22 * live));
        }
    }
}
