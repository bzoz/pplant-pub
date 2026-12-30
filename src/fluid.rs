//! Woda i para na rysunku liczone piksel po pikselu. Woda to czastki na siatce cisnienia (metoda FLIP), para to
//! pylki niesione przez przeplyw gazu, a rura jest rozwinieta w prosty pasek. Ile czego jest i jak szybko plynie,
//! mowi model elektrowni: tutaj niczego sie nie oddaje z powrotem.

use crate::paint::V2;

/// Bok piksela wody w jednostkach rysunku i krok czasu.
pub const CELL: f32 = 2.5;
pub const TICK: f32 = 1.0 / 60.0;
const PULL: f32 = 260.0;
/// Najwieksza predkosc w oczkach siatki na krok.
const FAST: f32 = 2.5;
/// Czastek wody w pelnym oczku siatki 2 x 2 piksele.
const REST: f32 = 4.0;

const WALL: u8 = 0;
const WET: u8 = 1;
const GAS: u8 = 2;

#[derive(Clone, Copy)]
pub struct Dice(pub u32);
impl Dice {
    pub fn roll(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
    fn side(&mut self) -> f32 {
        self.roll() * 2.0 - 1.0
    }
    /// Zaokragla losowo, wiec srednio wychodzi tyle, ile trzeba.
    fn whole(&mut self, x: f32) -> usize {
        (x + self.roll()).max(0.0) as usize
    }
}

/// Ksztalt naczynia: zaokraglony prostokat albo plaszcz chlodni z basenem ponizej `edge`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Form {
    Round { full: [f32; 4], r: f32 },
    Tower { shell: [f32; 4], edge: f32, pool: [f32; 4] },
}
impl Form {
    /// Odleglosc od sciany, ujemna w srodku.
    pub fn far(&self, p: V2) -> f32 {
        let slab = |b: [f32; 4], r: f32| {
            let q: V2 = std::array::from_fn(|a| (p[a] - (b[a] + b[a + 2]) / 2.0).abs() - (b[a + 2] - b[a]) / 2.0 + r);
            q[0].max(0.0).hypot(q[1].max(0.0)) + q[0].max(q[1]).min(0.0) - r
        };
        match *self {
            Form::Round { full, r } => slab(full, r),
            Form::Tower { edge, pool, .. } if p[1] >= edge => slab(pool, 0.0),
            Form::Tower { shell: s, .. } => {
                let z = ((p[1] - s[1]) / (s[3] - s[1]) - 0.32) / 0.68;
                (p[0] - (s[0] + s[2]) / 2.0).abs() - (s[2] - s[0]) / 2.0 * (0.62 + 0.38 * z * z)
            }
        }
    }
}

/// Miejsce, ktorym cos wplywa (+) albo wyplywa (-) [jednostki rysunku^2 na sekunde].
#[derive(Clone, Copy, Debug, Default)]
pub struct Tap {
    pub r: [f32; 4],
    pub v: V2,
    pub water: f32,
    pub gas: f32,
    pub warm: f32,
}

/// Co ma byc w naczyniu.
#[derive(Clone, Debug, Default)]
pub struct Want {
    /// Wysokosc lustra wody na rysunku; brak oznacza suche naczynie.
    pub level: Option<f32>,
    pub warm: f32,
    /// Gestosc pary i jej barwa: 0 blada mgla, 1 kremowa para pod cisnieniem.
    pub steam: f32,
    pub cream: f32,
    /// Udzial pecherzy w wodzie nad miejscem `zone`.
    pub boil: f32,
    pub zone: [f32; 4],
    /// Gora jest otwarta: para uchodzi.
    pub open: bool,
    pub taps: Vec<Tap>,
}

struct Drop { p: V2, v: V2, warm: f32, tint: f32 }
struct Puff { p: V2, tint: f32 }
struct Bubble { p: V2, big: bool }

/// Jedna skladowa predkosci na krawedziach oczek.
struct Edge { w: usize, h: usize, off: V2, a: Vec<f32>, m: Vec<f32> }
impl Edge {
    fn new(w: usize, h: usize, off: V2) -> Self {
        Edge { w, h, off, a: vec![0.0; w * h], m: vec![0.0; w * h] }
    }
    fn around(&self, p: V2) -> ([usize; 4], [f32; 4]) {
        let x = (p[0] - self.off[0]).clamp(0.0, self.w as f32 - 1.001);
        let y = (p[1] - self.off[1]).clamp(0.0, self.h as f32 - 1.001);
        let (i, j) = (x as usize, y as usize);
        let (fx, fy) = (x - i as f32, y - j as f32);
        let n = j * self.w + i;
        ([n, n + 1, n + self.w, n + self.w + 1], [(1.0 - fx) * (1.0 - fy), fx * (1.0 - fy), (1.0 - fx) * fy, fx * fy])
    }
    fn at(&self, p: V2) -> f32 {
        let (n, k) = self.around(p);
        (0..4).map(|c| self.a[n[c]] * k[c]).sum()
    }
}

/// Usuwa z predkosci to, co by scisnelo plyn. `free` to sasiad o stalym cisnieniu, a reszta jest sciana.
#[allow(clippy::too_many_arguments)]
fn project(w: usize, h: usize, u: &mut Edge, v: &mut Edge, press: &mut [f32], what: &[u8], me: u8, free: u8, top: bool, grow: &[f32], turns: usize) {
    let kind = |i: isize, j: isize| if i < 0 || i >= w as isize || j >= h as isize { WALL } else if j < 0 { if top { free } else { WALL } } else { what[j as usize * w + i as usize] };
    for j in 0..h {
        for i in 0..=w {
            let (a, b) = (kind(i as isize - 1, j as isize), kind(i as isize, j as isize));
            if !((a == me || b == me) && (a == me || a == free) && (b == me || b == free)) { u.a[j * (w + 1) + i] = 0.0 }
        }
    }
    for j in 0..=h {
        for i in 0..w {
            let (a, b) = (kind(i as isize, j as isize - 1), kind(i as isize, j as isize));
            if !((a == me || b == me) && (a == me || a == free) && (b == me || b == free)) { v.a[j * w + i] = 0.0 }
        }
    }
    // Sasiedzi kazdego oczka z plynem: numer oczka albo brak, i ilu ich jest.
    struct Spot { n: u32, by: [u32; 4], inv: f32, b: f32 }
    let (mut spots, mut loose, mut sum) = (Vec::with_capacity(w * h), false, 0.0);
    for j in 0..h {
        for i in 0..w {
            let n = j * w + i;
            if what[n] != me { press[n] = 0.0; continue }
            let (mut by, mut count) = ([u32::MAX; 4], 0);
            // Wnetrze plynu: najczestszy przypadek bez sprawdzania brzegow.
            if i > 0 && j > 0 && i + 1 < w && j + 1 < h && [n - 1, n + 1, n - w, n + w].iter().all(|k| what[*k] == me) {
                (by, count) = ([n - 1, n + 1, n - w, n + w].map(|k| k as u32), 4);
            } else { for (c, (x, y)) in [(-1, 0), (1, 0), (0, -1), (0, 1)].into_iter().enumerate() {
                let (x, y) = (i as isize + x, j as isize + y);
                let k = kind(x, y);
                if k == me { by[c] = (y as usize * w + x as usize) as u32 }
                if k == free { loose = true }
                if k == me || k == free { count += 1 }
            } }
            let b = u.a[j * (w + 1) + i + 1] - u.a[j * (w + 1) + i] + v.a[(j + 1) * w + i] - v.a[n] - grow[n];
            sum += b;
            if count > 0 { spots.push(Spot { n: n as u32, by, inv: 1.0 / count as f32, b }) }
        }
    }
    if spots.is_empty() { return }
    // W pelnym naczyniu tyle samo musi wplynac, co wyplynac.
    if !loose { let mean = sum / spots.len() as f32; for s in &mut spots { s.b -= mean } }
    // Samo poprawianie oczko po oczku nie zdaza doniesc ciezaru wody z lustra na dno i w glebokim zbiorniku stojaca woda
    // rozbujalaby sie az pod dach. Dlatego co kilka obiegow kazde pietro dostaje wspolna poprawke, liczona od razu dla calego slupa.
    let mut rows = vec![[0.0f32; 3]; h + 1];
    for t in 0..turns {
        if loose && t % 4 == 0 {
            // Pietro: suma wspolczynnikow, polaczenia z pietrem wyzej i blad; potem ulamek z pietra nizej i wynik.
            rows.fill([0.0; 3]);
            for s in &spots {
                let (n, mut near) = (s.n as usize, 0.0);
                let r = &mut rows[n / w];
                for &k in s.by.iter().filter(|k| **k != u32::MAX) {
                    let k = k as usize;
                    near += press[k];
                    if k / w == n / w { r[0] -= 1.0 } else if k < n { r[1] += 1.0 }
                }
                r[0] += 1.0 / s.inv;
                r[2] += near - s.b - press[n] / s.inv;
            }
            let (mut part, mut done) = (0.0, 0.0);
            for j in 0..h {
                let (below, [all, above, miss]) = (rows[j + 1][1], rows[j]);
                let d = (all - above * part).max(0.01);
                (part, done) = (below / d, (miss + above * done) / d);
                rows[j] = [part, 0.0, done];
            }
            let mut add = 0.0;
            for r in rows.iter_mut().rev() { add = r[2] + r[0] * add; r[1] = add }
            for s in &spots { press[s.n as usize] += rows[s.n as usize / w][1] }
        }
        for s in &spots {
            let near: f32 = s.by.iter().map(|&k| if k == u32::MAX { 0.0 } else { press[k as usize] }).sum();
            let old = press[s.n as usize];
            press[s.n as usize] = old + 1.7 * ((near - s.b) * s.inv - old);
        }
    }
    let p = |i: isize, j: isize| if kind(i, j) == me { press[j as usize * w + i as usize] } else { 0.0 };
    for j in 0..h as isize {
        for i in 0..=w as isize {
            let (a, b) = (kind(i - 1, j), kind(i, j));
            if (a == me || b == me) && (a == me || a == free) && (b == me || b == free) { u.a[j as usize * (w + 1) + i as usize] -= p(i, j) - p(i - 1, j) }
        }
    }
    for j in 0..=h as isize {
        for i in 0..w as isize {
            let (a, b) = (kind(i, j - 1), kind(i, j));
            if (a == me || b == me) && (a == me || a == free) && (b == me || b == free) { v.a[j as usize * w + i as usize] -= p(i, j) - p(i, j - 1) }
        }
    }
}

pub struct Tank {
    pub form: Form,
    /// Lewy gorny rog na rysunku i bok oczka siatki.
    pub at: V2,
    big: f32,
    w: usize,
    h: usize,
    solid: Vec<bool>,
    what: Vec<u8>,
    drops: Vec<Drop>,
    puffs: Vec<Puff>,
    bubbles: Vec<Bubble>,
    u: Edge,
    v: Edge,
    gu: Edge,
    gv: Edge,
    press: Vec<f32>,
    gpress: Vec<f32>,
    crowd: Vec<f32>,
    grow: Vec<f32>,
    fine: Vec<u8>,
    pub img: Vec<[u8; 4]>,
    pub want: Want,
    pub place: [usize; 2],
    beat: u32,
    /// Od tylu krokow wody jest tyle, ile ma byc.
    even: u32,
    /// Ile razy wiecej miejsca niz stojaca zajmuje na obrazie woda w ruchu.
    swell: f32,
}

/// Krok w strone celu, ktory zajmuje ulamek sekundy.
fn near(old: f32, goal: f32) -> f32 {
    if (goal - old).abs() < 0.004 { goal } else { old + (goal - old) * 0.12 }
}

impl Tank {
    pub fn new(form: Form, b: [f32; 4], cell: f32, want: Want, dice: &mut Dice) -> Self {
        let big = 2.0 * cell;
        let (w, h) = ((((b[2] - b[0]) / big).ceil() as usize).max(2), (((b[3] - b[1]) / big).ceil() as usize).max(2));
        let solid: Vec<bool> = (0..w * h).map(|n| form.far([b[0] + ((n % w) as f32 + 0.5) * big, b[1] + ((n / w) as f32 + 0.5) * big]) > 0.45 * big).collect();
        let edges = || (Edge::new(w + 1, h, [0.0, 0.5]), Edge::new(w, h + 1, [0.5, 0.0]));
        let ((u, v), (gu, gv)) = (edges(), edges());
        let mut t = Tank {
            form, at: [b[0], b[1]], big, w, h, solid, what: vec![GAS; w * h], drops: vec![], puffs: vec![], bubbles: vec![], u, v, gu, gv,
            press: vec![0.0; w * h], gpress: vec![0.0; w * h], crowd: vec![0.0; w * h], grow: vec![0.0; w * h], fine: vec![0; 4 * w * h], img: vec![[0; 4]; 4 * w * h], want, place: [0; 2], beat: dice.0 % 4, even: 0, swell: 1.0,
        };
        t.seed(dice);
        t.label();
        t.paint(dice);
        t
    }
    pub fn size(&self) -> [usize; 2] {
        [2 * self.w, 2 * self.h]
    }
    /// Lustro wody w oczkach od gory.
    fn line(&self) -> f32 {
        self.want.level.map_or(self.h as f32, |y| ((y - self.at[1]) / self.big).clamp(0.0, self.h as f32))
    }
    /// Ile czastek wody miesci sie pod lustrem.
    fn room(&self) -> usize {
        let y = self.line();
        let sum: f32 = (0..self.h).map(|j| (j as f32 + 1.0 - y).clamp(0.0, 1.0) * self.solid[j * self.w..(j + 1) * self.w].iter().filter(|s| !**s).count() as f32).sum();
        (sum * REST) as usize
    }
    /// Ile czastek ma byc w naczyniu. Woda w ruchu jest odrobine rzadsza, wiec jest ich mniej, zeby lustro stalo dokladnie tam, gdzie
    /// w modelu i w rurach, ktore z niego wychodza.
    fn due(&self) -> usize {
        if self.want.level.is_some() { (self.room() as f32 / self.swell) as usize + self.rain(&self.want.taps) } else { 0 }
    }
    /// Nowy stan do pokazania; mgla gestnieje i rzednie po trochu, a nie w jednej klatce.
    pub fn aim(&mut self, want: Want) {
        let steam = near(self.want.steam, want.steam);
        self.want = Want { steam, ..want };
    }
    /// Ile czastek jest w drodze: to, co kapie nad lustrem, jeszcze do niego nie doszlo i nie moze ubywac z basenu.
    fn rain(&self, taps: &[Tap]) -> usize {
        let y = self.line();
        let sum: f32 = taps.iter().filter(|t| t.water > 0.0).map(|t| {
            let r = self.local(t.r);
            let fall = y - 0.5 * (r[1] + r[3]);
            if fall < 1.0 { return 0.0 }
            t.water * TICK / (self.big * self.big) * REST * (2.0 * fall * self.big / PULL).sqrt() / TICK
        }).sum();
        sum as usize
    }
    fn seed(&mut self, dice: &mut Dice) {
        self.drops.clear();
        self.press.fill(0.0);
        let y = self.line();
        for n in 0..4 * self.w * self.h {
            let (i, j) = (n % (2 * self.w), n / (2 * self.w));
            let p = [(i as f32 + 0.5) / 2.0, (j as f32 + 0.5) / 2.0];
            if p[1] < y || self.solid[j / 2 * self.w + i / 2] { continue }
            self.drops.push(Drop { p: [p[0] + 0.1 * dice.side(), p[1] + 0.1 * dice.side()], v: [0.0; 2], warm: self.want.warm, tint: dice.roll() });
        }
    }
    fn cell(&self, p: V2) -> usize {
        (p[1].max(0.0) as usize).min(self.h - 1) * self.w + (p[0].max(0.0) as usize).min(self.w - 1)
    }
    fn label(&mut self) {
        for (w, s) in self.what.iter_mut().zip(&self.solid) { *w = if *s { WALL } else { GAS } }
        for n in 0..self.drops.len() {
            let c = self.cell(self.drops[n].p);
            if self.what[c] == GAS { self.what[c] = WET }
        }
    }
    /// Kran w oczkach siatki.
    fn local(&self, r: [f32; 4]) -> [f32; 4] {
        let k = |v: f32, a: usize| ((v - self.at[a]) / self.big).clamp(0.0, [self.w, self.h][a] as f32 - 0.01);
        [k(r[0], 0), k(r[1], 1), k(r[2], 0), k(r[3], 1)]
    }
    /// Rozklada przeplyw krana na oczka danego rodzaju.
    fn spread(&mut self, r: [f32; 4], much: f32, me: u8) -> usize {
        let (w, what) = (self.w, &self.what);
        let list = || (r[1] as usize..=r[3] as usize).flat_map(move |j| (r[0] as usize..=r[2] as usize).map(move |i| j * w + i)).filter(|&n| what[n] == me);
        let n = list().count();
        if n > 0 { for c in list() { self.grow[c] += (much / n as f32).clamp(-0.6, 0.6) } }
        n
    }

    pub fn step(&mut self, dice: &mut Dice) {
        // W stojacej wodzie malo sie dzieje, wiec liczy sie ja co czwarty raz. Gdy jej ubywa, opadalaby tak cztery razy za wolno.
        self.beat = self.beat.wrapping_add(1);
        if self.beat % 4 != 0 && self.even > 60 && self.want.taps.is_empty() && self.want.boil < 0.005 && self.want.steam < 0.01 { return }
        self.water(dice);
        self.gas(dice);
        self.paint(dice);
        // W pelnym naczyniu woda nie ma gdzie spuchnac, a w chlodni wiekszosc kropli jest w powietrzu.
        // Plytka woda puchnie najwyzej o piksel, a bez kilku czastek mialaby dziury.
        let most = 1.0 + 0.1 * ((self.h as f32 - self.line()) / 20.0).min(1.0);
        let calm = self.line() > 0.5 && self.drops.len() > 40 && 2 * self.rain(&self.want.taps) < self.room();
        let now = if !calm { 1.0 } else { (self.img.iter().filter(|p| p[0] > 0).count() as f32 / self.drops.len() as f32).clamp(1.0, most) };
        // Drobne wahania sie nie licza, zeby stojacej wody nie ubywalo i nie przybywalo w kolko.
        if (now - self.swell).abs() > 0.005 { self.swell += 0.1 * (now - self.swell) }
    }

    fn water(&mut self, dice: &mut Dice) {
        let (w, h, dt) = (self.w, self.h, TICK);
        let goal = self.due();
        let taps = std::mem::take(&mut self.want.taps);
        let much = dt / (self.big * self.big);
        // Doplyw i odplyw; o reszte dba poziom z modelu.
        for t in &taps {
            let r = self.local(t.r);
            for _ in 0..dice.whole(t.water * much * REST).min(400) {
                let p = [r[0] + dice.roll() * (r[2] - r[0]), r[1] + dice.roll() * (r[3] - r[1])];
                if !self.solid[self.cell(p)] { self.drops.push(Drop { p, v: t.v.map(|v| v * dt / self.big * (0.8 + 0.4 * dice.roll())), warm: t.warm, tint: dice.roll() }) }
            }
            if t.water < 0.0 {
                let mut left = dice.whole(-t.water * much * REST);
                self.drops.retain(|d| {
                    let gone = left > 0 && d.p[0] >= r[0] && d.p[0] <= r[2] && d.p[1] >= r[1] && d.p[1] <= r[3];
                    left -= gone as usize;
                    !gone
                });
            }
        }
        let have = self.drops.len();
        // Gdy w naczyniu nie ma juz nic, woda znika tak samo szybko, jak przedtem opadala, a nie po kropli.
        let pace = goal.max(have) / 60 + 6;
        self.even = if have.abs_diff(goal) <= 3 { self.even + 1 } else { 0 };
        if have > goal {
            // Znika to, co wystaje ponad lustro. Zabierana zewszad woda tylko by rzedla i opadala dobra chwile po modelu.
            // We wrzacej wystaja fale, a zabierane po jednej stronie pochylalyby cale lustro.
            let (y, calm) = (self.line(), self.want.boil < 0.005);
            let mut high: Vec<usize> = (0..have).filter(|n| calm && (y - 8.0..y).contains(&self.drops[*n].p[1])).collect();
            let mut gone: Vec<usize> = (0..(have - goal).min(2 * pace).min(high.len())).map(|_| high.swap_remove(((dice.roll() * high.len() as f32) as usize).min(high.len() - 1))).collect();
            gone.sort_unstable();
            for n in gone.iter().rev() { self.drops.swap_remove(*n); }
            for _ in gone.len()..(have - goal).min(2 * pace) { let n = (dice.roll() * self.drops.len() as f32) as usize; self.drops.swap_remove(n.min(self.drops.len() - 1)); }
        } else if have * 3 < goal * 2 && goal > 60 && have * 4 > goal {
            self.seed(dice);
        } else {
            let floor = (0..w * h).rev().find(|&n| !self.solid[n]).unwrap_or(0) / w;
            for _ in 0..(goal - have).min(pace) {
                // Nowa czastka staje obok innej w wodzie, a w suchym naczyniu na dnie.
                let p = if self.drops.len() > 40 { let d = self.drops[(dice.roll() * self.drops.len() as f32) as usize % self.drops.len()].p; [d[0] + 0.5 * dice.side(), d[1] + 0.5 * dice.side()] } else { [dice.roll() * w as f32, floor as f32 + dice.roll()] };
                if p[0] > 0.0 && p[1] > 0.0 && p[0] < w as f32 && p[1] < h as f32 && !self.solid[self.cell(p)] { self.drops.push(Drop { p, v: [0.0; 2], warm: self.want.warm, tint: dice.roll() }) }
            }
        }
        self.label();

        // --- z czastek na siatke ---
        for e in [&mut self.u, &mut self.v] { e.a.fill(0.0); e.m.fill(0.0) }
        self.crowd.fill(0.0);
        for d in &self.drops {
            for (e, v) in [(&mut self.u, d.v[0]), (&mut self.v, d.v[1])] {
                let (n, k) = e.around(d.p);
                for c in 0..4 { e.a[n[c]] += v * k[c]; e.m[n[c]] += k[c] }
            }
            let (x, y) = ((d.p[0] - 0.5).clamp(0.0, w as f32 - 1.001), (d.p[1] - 0.5).clamp(0.0, h as f32 - 1.001));
            let (i, j) = (x as usize, y as usize);
            let (fx, fy) = (x - i as f32, y - j as f32);
            let n = j * w + i;
            self.crowd[n] += (1.0 - fx) * (1.0 - fy);
            self.crowd[n + 1] += fx * (1.0 - fy);
            self.crowd[n + w] += (1.0 - fx) * fy;
            self.crowd[n + w + 1] += fx * fy;
        }
        for e in [&mut self.u, &mut self.v] { for (a, m) in e.a.iter_mut().zip(&e.m) { if *m > 0.0 { *a /= m } } }
        let (u0, v0) = (self.u.a.clone(), self.v.a.clone());
        let g = PULL * dt * dt / self.big;
        for (a, m) in self.v.a.iter_mut().zip(&self.v.m) { if *m > 0.0 { *a += g } }

        // --- pecherze: im wiecej ich w oczku, tym jest ono lzejsze ---
        let top = self.line();
        let z = self.local(self.want.zone);
        let area = (z[2] - z[0]) * (z[3] - top).max(0.0);
        let goal = if self.want.boil > 0.005 { (self.want.boil * area * REST / 2.4) as usize } else { 0 };
        for _ in 0..goal.saturating_sub(self.bubbles.len()).min(goal / 25 + 1) {
            let p = [z[0] + dice.roll() * (z[2] - z[0]), z[1] + dice.roll() * (z[3] - z[1])];
            if self.what[self.cell(p)] == WET { self.bubbles.push(Bubble { p, big: dice.roll() < 0.45 }) }
        }
        for t in taps.iter().filter(|t| t.gas > 0.0) {
            // Para wpuszczona pod wode.
            let r = self.local(t.r);
            for _ in 0..dice.whole(t.gas * much * REST * 0.3).min(30) {
                let p = [r[0] + dice.roll() * (r[2] - r[0]), r[1] + dice.roll() * (r[3] - r[1])];
                if self.what[self.cell(p)] == WET && self.bubbles.len() < 900 { self.bubbles.push(Bubble { p, big: true }) }
            }
        }
        for b in &self.bubbles {
            let n = self.cell(b.p);
            // Slabiej niz naprawde, bo inaczej wrzaca woda kreci sie w kolko i lustro staje na skos.
            let k = g * if b.big { 0.18 } else { 0.045 };
            self.v.a[n] -= k * 0.5;
            self.v.a[n + w] -= k * 0.5;
        }

        // --- cisnienie ---
        self.grow.fill(0.0);
        for t in taps.iter().filter(|t| t.water != 0.0) { let r = self.local(t.r); self.spread(r, t.water * much, WET); }
        for n in 0..w * h {
            if self.what[n] != WET { continue }
            if self.crowd[n] > REST { self.grow[n] += (0.35 * (self.crowd[n] / REST - 1.0)).min(0.5) }
            // Rzadkie miejsce w glebi musi sie z powrotem scisnac, bo inaczej woda z czasem puchnie.
            else if n >= w && n + w < w * h && n % w > 0 && n % w + 1 < w && [n - 1, n + 1, n - w, n + w].iter().all(|k| self.what[*k] == WET) {
                self.grow[n] -= 0.1 * (1.0 - self.crowd[n] / REST);
            }
        }
        project(w, h, &mut self.u, &mut self.v, &mut self.press, &self.what, WET, GAS, self.want.open, &self.grow, 12);

        // --- z powrotem na czastki ---
        let pull = |e: &Edge, old: &[f32], p: V2, v: f32| {
            let (n, k) = e.around(p);
            let (mut now, mut was, mut sum) = (0.0, 0.0, 0.0);
            for c in 0..4 { if e.m[n[c]] > 0.0 { now += e.a[n[c]] * k[c]; was += old[n[c]] * k[c]; sum += k[c] } }
            if sum > 0.0 { let (now, was) = (now / sum, was / sum); 0.08 * now + 0.92 * (v + now - was) } else { v }
        };
        let warm = self.want.warm;
        let (solid, u, v, what) = (&self.solid, &self.u, &self.v, &self.what);
        let free = |p: V2| p[0] >= 0.02 && p[1] >= 0.02 && p[0] < w as f32 - 0.02 && p[1] < h as f32 - 0.02 && !solid[p[1] as usize * w + p[0] as usize];
        for d in &mut self.drops {
            let n = (d.p[1] as usize).min(h - 1) * w + (d.p[0] as usize).min(w - 1);
            d.v = [pull(u, &u0, d.p, d.v[0]), pull(v, &v0, d.p, d.v[1])].map(|v| v.clamp(-FAST, FAST));
            for a in 0..2 {
                let mut q = d.p;
                q[a] += d.v[a];
                if free(q) { d.p = q } else { d.v[a] *= -0.1 }
            }
            if what[n] == WET { d.warm += (warm - d.warm) * 0.012 }
        }
        let rise = 85.0 * dt / self.big;
        let (what, cell) = (&self.what, |p: V2| (p[1].max(0.0) as usize).min(h - 1) * w + (p[0].max(0.0) as usize).min(w - 1));
        self.bubbles.retain_mut(|b| {
            let q = [b.p[0] + 0.5 * u.at(b.p) + 0.12 * dice.side(), b.p[1] + 0.6 * v.at(b.p) - rise * (0.6 + 0.8 * dice.roll())];
            let n = cell(q);
            if what[n] == WALL { b.p[1] -= rise; return what[cell(b.p)] == WET && b.p[1] > 0.1 }
            b.p = q;
            what[n] == WET && q[1] > 0.05
        });
        self.want.taps = taps;
        self.label();
    }

    fn gas(&mut self, dice: &mut Dice) {
        let (w, h) = (self.w, self.h);
        let want = &self.want;
        if want.steam < 0.01 { self.puffs.clear(); return }
        let much = TICK / (self.big * self.big);
        let taps = want.taps.clone();
        self.grow.fill(0.0);
        let mut sum = 0.0;
        for t in taps.iter().filter(|t| t.gas != 0.0) {
            let r = self.local(t.r);
            if self.spread(r, t.gas * much, GAS) > 0 { sum += t.gas * much }
        }
        // To, co wychodzi zaworami, wlasnie wyparowalo z lustra wody.
        let face: Vec<usize> = (0..w * (h - 1)).filter(|&n| self.what[n] == GAS && self.what[n + w] == WET).collect();
        if sum < 0.0 && !face.is_empty() { for n in &face { self.grow[*n] -= sum / face.len() as f32 } }
        // Zawirowania: kazdy krok lekko popycha gaz w kilku miejscach.
        for a in self.gu.a.iter_mut().chain(&mut self.gv.a) { *a *= 0.97 }
        for _ in 0..w * h / 160 + 1 {
            let (i, j) = (1 + (dice.roll() * (w - 1) as f32) as usize, 1 + (dice.roll() * (h - 1) as f32) as usize);
            let s = 0.10 * dice.side();
            // Maly wir wokol jednego wezla.
            self.gu.a[(j - 1) * (w + 1) + i] += s;
            self.gu.a[j * (w + 1) + i] -= s;
            self.gv.a[j * w + i - 1] -= s;
            if i < w { self.gv.a[j * w + i] += s }
        }
        for n in 0..w * h { self.crowd[n] = 0.0 }
        for p in &self.puffs { let n = self.cell(p.p); self.crowd[n] += 1.0 }
        let full = 2.6 * self.want.steam;
        for n in 0..w * h { if self.what[n] == GAS && self.crowd[n] > full { self.grow[n] += 0.03 * (self.crowd[n] / full - 1.0).min(2.0) } }
        project(w, h, &mut self.gu, &mut self.gv, &mut self.gpress, &self.what, GAS, 9, self.want.open, &self.grow, 10);

        let space = self.what.iter().filter(|k| **k == GAS).count();
        let goal = (space as f32 * full) as usize;
        let have = self.puffs.len();
        if have > goal { for _ in 0..(have - goal).min(goal / 40 + 8) { let n = (dice.roll() * self.puffs.len() as f32) as usize; self.puffs.swap_remove(n.min(self.puffs.len() - 1)); } }
        let fresh = goal.saturating_sub(have).min(goal / 20 + 4);
        let ins: Vec<[f32; 4]> = taps.iter().filter(|t| t.gas > 0.0).map(|t| self.local(t.r)).collect();
        for _ in 0..fresh {
            let far = have * 2 < goal || ins.is_empty() && face.is_empty();
            let p = if far { [dice.roll() * w as f32, dice.roll() * h as f32] } else if !ins.is_empty() && (face.is_empty() || self.want.boil < 0.005) {
                let r = ins[(dice.roll() * ins.len() as f32) as usize % ins.len()];
                [r[0] + dice.roll() * (r[2] - r[0]), r[1] + dice.roll() * (r[3] - r[1])]
            } else {
                let n = face[(dice.roll() * face.len() as f32) as usize % face.len()];
                [(n % w) as f32 + dice.roll(), (n / w) as f32 + dice.roll()]
            };
            if self.what[self.cell(p)] == GAS { self.puffs.push(Puff { p, tint: dice.roll() }) }
        }
        let outs: Vec<([f32; 4], f32)> = taps.iter().filter(|t| t.gas < 0.0).map(|t| { let r = self.local(t.r); (r, (-t.gas * much / ((r[2] - r[0] + 1.0) * (r[3] - r[1] + 1.0))).min(0.5)) }).collect();
        let (what, gu, gv) = (&self.what, &self.gu, &self.gv);
        self.puffs.retain_mut(|p| {
            let q = [p.p[0] + (gu.at(p.p) + 0.16 * dice.side()).clamp(-FAST, FAST), p.p[1] + (gv.at(p.p) + 0.16 * dice.side()).clamp(-FAST, FAST)];
            if q[1] < 0.0 || q[0] < 0.0 || q[0] >= w as f32 || q[1] >= h as f32 { return !self.want.open || q[1] >= 0.0 }
            let n = q[1] as usize * w + q[0] as usize;
            if what[n] == GAS { p.p = q }
            // Zostaje, chyba ze zalala go woda albo wciagnal go wylot.
            what[p.p[1] as usize * w + p.p[0] as usize] == GAS && !outs.iter().any(|(r, k)| p.p[0] >= r[0] && p.p[0] <= r[2] && p.p[1] >= r[1] && p.p[1] <= r[3] && dice.roll() < *k)
        });
    }

    /// Bajty piksela: woda, para albo pecherz, cieplo, odcien.
    fn paint(&mut self, dice: &mut Dice) {
        let (w, h) = (2 * self.w, 2 * self.h);
        self.fine.fill(0);
        let at = |p: V2| ((p[1] * 2.0) as usize).min(h - 1) * w + ((p[0] * 2.0) as usize).min(w - 1);
        for d in &self.drops { let n = at(d.p); self.fine[n] = self.fine[n].saturating_add(1) }
        // Stloczone czastki ustepuja na puste piksele obok, wiec w wodzie kazda ma swoj.
        for d in &mut self.drops {
            let n = at(d.p);
            if self.fine[n] < 2 { continue }
            let (x, y) = [(-1, 0), (1, 0), (0, 1), (0, -1)][(dice.roll() * 4.0) as usize % 4];
            let (i, j) = ((n % w) as isize + x, (n / w) as isize + y);
            if i < 0 || j < 0 || i >= w as isize || j >= h as isize { continue }
            let q = j as usize * w + i as usize;
            if self.fine[q] == 0 && self.what[j as usize / 2 * self.w + i as usize / 2] == WET {
                self.fine[n] -= 1;
                self.fine[q] = 1;
                d.p = [d.p[0] + 0.5 * x as f32, d.p[1] + 0.5 * y as f32];
            }
        }
        let base = (70.0 * self.want.steam) as u8;
        let cream = (255.0 * self.want.cream) as u8;
        self.img.fill([0, base, cream, 128]);
        for p in &self.puffs { let q = &mut self.img[at(p.p)]; q[1] = q[1].saturating_add((60.0 + 90.0 * p.tint) as u8); }
        for d in &self.drops {
            let fast = (d.v[0].hypot(d.v[1]) * 60.0 - 14.0).clamp(0.0, 60.0);
            self.img[at(d.p)] = [255, 0, (255.0 * d.warm) as u8, (96.0 + 52.0 * d.tint + fast) as u8];
        }
        // Pojedyncze dziury w wodzie to blad probkowania, a nie powietrze.
        for n in 0..w * h {
            let (x, y) = (n % w, n / w);
            if self.fine[n] > 0 { continue }
            let c = y / 2 * self.w + x / 2;
            // Oczko bez wody, ale z woda dookola, to tez taka dziura.
            let pocket = || [(x > 1).then(|| c - 1), (x / 2 + 1 < self.w).then_some(c + 1), (y > 1).then(|| c - self.w), (y / 2 + 1 < self.h).then_some(c + self.w)].iter().filter(|k| k.is_none_or(|k| self.what[k] != GAS)).count() >= 3;
            let gas = self.what[c] == GAS && !pocket();
            let near = [(x > 0).then(|| n - 1), (x + 1 < w).then_some(n + 1), (y + 1 < h).then_some(n + w), (y > 0).then(|| n - w)];
            let wet = near.iter().flatten().filter(|k| self.fine[**k] > 0).count();
            let wall = near.iter().filter(|k| k.is_none_or(|k| self.what[k / w / 2 * self.w + k % w / 2] == WALL)).count();
            if wet > 0 && wet + wall >= if gas { 4 } else { 2 } { let k = *near.iter().flatten().find(|k| self.fine[**k] > 0).unwrap(); self.img[n] = self.img[k] }
        }
        for b in &self.bubbles {
            let n = at(b.p);
            for k in if b.big { [n, n + 1, n + w, n + w + 1] } else { [n; 4] } {
                if k < self.img.len() && self.img[k][0] > 0 { self.img[k][1] = 215 }
            }
        }
        // Jasna krawedz lustra.
        for n in w..w * h { if self.img[n][0] > 0 && self.img[n - w][0] == 0 && self.fine[n] > 0 { self.img[n][3] = self.img[n][3].saturating_add(50) } }
    }
    /// Ile pikseli zajmuje woda wzgledem tego, ile powinna; do testow.
    pub fn bulk(&self) -> f32 {
        self.img.iter().filter(|p| p[0] > 0).count() as f32 / self.room().max(1) as f32
    }
    /// Liczba czastek i ile ich powinno byc; do testow.
    pub fn sum(&self) -> (usize, usize) {
        (self.drops.len(), self.due())
    }
    /// Jaka czesc oczek co najmniej `gap` pod lustrem jest bez wody i jaka czesc tyle samo nad nim ja ma; do testow.
    pub fn mess(&self, gap: f32) -> (f32, f32) {
        self.mess_in(gap, f32::MIN, f32::MAX)
    }
    /// To samo miedzy `x0` i `x1` na rysunku.
    pub fn mess_in(&self, gap: f32, x0: f32, x1: f32) -> (f32, f32) {
        let y = self.line();
        let part = |deep: bool, bad: u8| {
            let all: Vec<u8> = (0..self.w * self.h).filter(|n| { let j = (n / self.w) as f32; let x = self.at[0] + ((n % self.w) as f32 + 0.5) * self.big; x > x0 && x < x1 && if deep { j >= y + gap } else { j + 1.0 <= y - gap } }).map(|n| self.what[n]).filter(|k| *k != WALL).collect();
            all.iter().filter(|k| **k == bad).count() as f32 / all.len().max(1) as f32
        };
        (part(true, GAS), part(false, WET))
    }
    /// O ile narysowana woda stoi wyzej niz lustro z modelu, w jednostkach rysunku: przy lewej scianie, posrodku i przy prawej. Bez
    /// wyniku tam, gdzie woda siega az do sufitu; do testow.
    pub fn drawn(&self) -> [Option<f32>; 3] {
        let (w, h, y) = (2 * self.w, 2 * self.h, self.line() * 2.0);
        [(0, w / 6), (w / 3, 2 * w / 3), (w - w / 6, w)].map(|(a, b)| {
            // Od dna w gore, dopoki wiekszosc rzedu jest mokra.
            (0..h).rev().filter(|j| (*j as f32) < y + 12.0).find_map(|j| {
                let row: Vec<usize> = (a..b).filter(|i| !self.solid[j / 2 * self.w + i / 2]).map(|i| j * w + i).collect();
                let wet = row.iter().filter(|n| self.img[**n][0] > 0).count() as f32 / row.len().max(1) as f32;
                (!row.is_empty() && wet < 0.5).then(|| (y - (j as f32 + 1.0 - wet)) * 0.5 * self.big)
            })
        })
    }
    /// O ile oczek lewa strona lustra stoi wyzej niz prawa; do testow.
    pub fn slope(&self) -> f32 {
        let high = |a: usize, b: usize| (a..b).map(|i| (0..self.h).find(|j| self.what[j * self.w + i] == WET).unwrap_or(self.h) as f32).sum::<f32>() / (b - a) as f32;
        high(self.w * 3 / 4, self.w - 1) - high(1, self.w / 4)
    }
    pub fn mist(&self) -> usize {
        self.puffs.len()
    }
}

/// Gdzie w rurze stoi woda.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Fill {
    #[default]
    None,
    Full,
    /// Rura z para. Woda z naczynia na poczatku i na koncu stoi w niej tylko do tych wysokosci na rysunku i siega do pierwszego
    /// suchego miejsca. `DRY`, gdy z tej strony nie ma wody.
    Below([f32; 2]),
    /// Lustro przy poczatku i przy koncu rury: `SHUT`, gdy ten koniec trzyma pompa albo zawor zwrotny, `DRY`, gdy nic do niego
    /// nie siega. `held` to konce, od ktorych woda jest ciagnieta albo tloczona: gaz stoi tam tylko w poziomym odcinku przy samym naczyniu.
    Ends { at: [f32; 2], held: [bool; 2] },
    /// Pekla `at` od poczatku paska. Z kazdej strony dziury woda stoi do lustra naczynia na tym koncu, a gdy nic jej tam nie trzyma (`DRY`),
    /// zostaje tylko za progami.
    Torn { at: f32, line: [f32; 2] },
}
pub const SHUT: f32 = f32::MIN;
pub const DRY: f32 = f32::MAX;

/// Co ma byc w rurze. Predkosc w jednostkach rysunku na sekunde, dodatnia zgodnie z biegiem.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Flow {
    pub v: f32,
    pub warm: [f32; 2],
    pub steam: f32,
    pub cream: f32,
    /// Jaka czesc pikseli wody to para.
    pub foam: f32,
    /// Pary przybywa wzdluz rury: na poczatku nie ma jej wcale.
    pub rise: bool,
    pub fill: Fill,
}

impl Flow {
    /// Plynie tu woda, a nie para.
    pub fn liquid(&self) -> bool {
        matches!(self.fill, Fill::Full | Fill::Ends { .. } | Fill::Torn { .. })
    }
}

/// Rura rozwinieta w pasek: `n` pikseli wzdluz i `m` w poprzek.
pub struct Strip {
    pub n: usize,
    pub m: usize,
    ys: Vec<f32>,
    /// Najnizsze miejsce kazdej kolumny pikseli i to, skad w niej zaczyna sie woda.
    low: Vec<f32>,
    line: Vec<f32>,
    lined: Fill,
    wet: Vec<bool>,
    old: Vec<bool>,
    tint: Vec<u8>,
    dens: Vec<f32>,
    shift: Vec<f32>,
    cell: f32,
    pub img: Vec<[u8; 4]>,
    pub want: Flow,
    pub place: [usize; 2],
}
impl Strip {
    /// `ys` to wysokosc kazdego piksela na rysunku.
    pub fn new(n: usize, m: usize, ys: Vec<f32>, cell: f32, want: Flow, dice: &mut Dice) -> Self {
        let low = (0..n).map(|i| (0..m).map(|r| ys[r * n + i]).fold(f32::MIN, f32::max) + 0.5 * cell).collect();
        let mut s = Strip {
            n, m, ys, low, line: vec![], lined: Fill::None, wet: vec![false; n * m], old: vec![false; n * m], tint: (0..n * m).map(|_| (dice.roll() * 255.0) as u8).collect(),
            dens: vec![want.steam; n], shift: vec![0.0; m], cell, img: vec![[0; 4]; n * m], want, place: [0; 2],
        };
        s.rule();
        for k in 0..n * m { s.wet[k] = s.goal(k) }
        s.paint();
        s
    }
    /// Nowy stan do pokazania; piana, barwa i pred dochodza do niego po trochu, a nie w jednej klatce.
    pub fn aim(&mut self, want: Flow) {
        let old = self.want;
        self.want = Flow { v: near(old.v, want.v), foam: near(old.foam, want.foam), cream: near(old.cream, want.cream), warm: [0, 1].map(|n| near(old.warm[n], want.warm[n])), ..want };
    }
    /// Od jakiej wysokosci w dol stoi woda w kazdej kolumnie. Z kazdego otwartego konca wchodzi gaz i wypycha wode az do lustra,
    /// ale w syfonie za najwyzszym progiem woda zostaje.
    fn rule(&mut self) {
        if self.lined == self.want.fill && self.line.len() == self.n { return }
        self.lined = self.want.fill;
        self.line.clear();
        self.line.resize(self.n, match self.lined { Fill::None | Fill::Below(_) => DRY, _ => SHUT });
        if let Fill::Below(at) = self.lined {
            for e in 0..2 {
                for i in 0..self.n {
                    let i = if e == 0 { i } else { self.n - 1 - i };
                    if self.low[i] - 0.5 * self.cell < at[e] { break }
                    self.line[i] = self.line[i].min(at[e]);
                }
            }
        }
        if let Fill::Torn { line, .. } = self.lined {
            let c = self.torn();
            for (k, span) in [(0..c).rev().collect::<Vec<_>>(), (c..self.n).collect()].iter().enumerate() {
                let mut edge = f32::MAX;
                for &i in span {
                    edge = edge.min(self.low[i]);
                    self.line[i] = line[k].min(edge);
                }
            }
        }
        let Fill::Ends { at, held } = self.lined else { return };
        for e in 0..2 {
            let (mut edge, foot) = (f32::MAX, self.low[if e == 0 { 0 } else { self.n - 1 }]);
            // Plynaca woda nie jest ciensza niz jedna trzecia rury.
            let least = foot - 0.34 * self.m as f32 * self.cell;
            for i in 0..self.n {
                let i = if e == 0 { i } else { self.n - 1 - i };
                edge = edge.min(self.low[i]);
                if held[e] && (edge < foot - self.cell) { break }
                self.line[i] = self.line[i].max(if held[e] { at[e].min(least) } else { at[e].min(edge) });
            }
        }
    }
    /// Kolumna, w ktorej rura pekla; w calej rurze to jej koniec.
    fn torn(&self) -> usize {
        if let Fill::Torn { at, .. } = self.want.fill { ((at / self.cell) as usize).min(self.n) } else { self.n }
    }
    fn goal(&self, k: usize) -> bool {
        self.ys[k] >= self.line[k % self.n]
    }
    pub fn step(&mut self, dice: &mut Dice) {
        // Za dziura juz nic nie plynie.
        let (n, m, c) = (self.n, self.m, self.torn());
        // Wzor jedzie z pradem: srodkiem szybciej, przy sciance wolniej.
        for r in 0..m {
            let y = (r as f32 + 0.5) / m as f32 * 2.0 - 1.0;
            self.shift[r] += self.want.v * (1.12 - 0.42 * y * y) * TICK / self.cell;
            let row = &mut self.tint[r * n..r * n + c];
            let k = (self.shift[r].abs() as usize).min(c);
            if k == 0 { continue }
            if self.shift[r] > 0.0 { row.copy_within(0..c - k, k); for t in &mut row[..k] { *t = (dice.roll() * 255.0) as u8 } } else { row.copy_within(k.., 0); for t in &mut row[c - k..] { *t = (dice.roll() * 255.0) as u8 } }
            self.shift[r] = self.shift[r].fract();
        }
        for _ in 0..n * m / 24 + 1 {
            let k = (dice.roll() * (n * m) as f32) as usize % (n * m);
            let q = if dice.roll() < 0.5 { k + 1 } else { k + n };
            if q < n * m && (q != k + 1 || q % n != 0) { self.tint.swap(k, q) }
        }
        self.rule();
        // Woda zajmuje piksel po pikselu od tych, ktore sa juz mokre, a gaz od tych, ktore sa juz suche.
        for _ in 0..2 {
            self.old.copy_from_slice(&self.wet);
            for k in 0..n * m {
                let (i, r, go) = (k % n, k / n, self.goal(k));
                if go == self.old[k] { continue }
                let near = i == 0 || i == n - 1 || self.old[k - 1] == go || self.old[k + 1] == go || r > 0 && self.old[k - n] == go || r + 1 < m && self.old[k + n] == go;
                if near && dice.roll() < 0.75 { self.wet[k] = go }
            }
        }
        // Czolo pary: rura napelnia sie od strony, z ktorej para przychodzi.
        let goal = self.want.steam;
        for i in 0..n {
            let from = if i == 0 { goal } else { self.dens[i - 1] };
            let d = self.dens[i];
            self.dens[i] = if goal > d { d + (goal - d).min(from.max(d) - d + 0.02).min(0.15) } else { d + (goal - d) * 0.05 };
        }
        self.paint();
    }
    fn paint(&mut self) {
        let f = self.want;
        let cream = (255.0 * f.cream) as u8;
        for k in 0..self.n * self.m {
            let (i, t) = (k % self.n, self.tint[k] as f32 / 255.0);
            self.img[k] = if self.wet[k] {
                let at = i as f32 / self.n as f32;
                let warm = f.warm[0] + (f.warm[1] - f.warm[0]) * at;
                [255, if t < f.foam * if f.rise { at } else { 1.0 } { 205 } else { 0 }, (255.0 * warm) as u8, (96.0 + 60.0 * (t * 7.0).fract()) as u8]
            } else { [0, (self.dens[i] * (105.0 + 150.0 * t)) as u8, cream, 128] };
        }
    }
    /// Na poczatku albo na koncu: jaka czesc przekroju zajmuje woda i jej cieplo, a w suchej rurze gestosc pary.
    pub fn end(&self, last: bool) -> (f32, f32) {
        let i = if last { self.n - 1 } else { 0 };
        let wet = (0..self.m).filter(|r| self.wet[r * self.n + i]).count() as f32 / self.m as f32;
        (wet, if wet > 0.5 { self.want.warm[last as usize] } else { self.dens[i] })
    }
    /// Udzial mokrych pikseli i gestosc pary na koncu; do testow.
    pub fn sum(&self) -> (f32, f32) {
        (self.wet.iter().filter(|w| **w).count() as f32 / self.wet.len() as f32, self.dens[self.n - 1])
    }
}
