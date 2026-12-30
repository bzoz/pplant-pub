//! Okret, ktory nabiera wody i tonie: gdzie jest wyrwa, gdzie w kadlubie stoi morze i jak daleko do dna. Same liczby do obrazu.
//! Kamera trzyma sie okretu, wiec to morze ucieka w gore i sie przechyla, a klikanie w elementy dziala jak zawsze.

use crate::paint::V2;
use crate::plan::{Kind, Plan, PLATE};
use crate::plant::{Plant, DEPTH};
use crate::scene::Motion;

#[derive(Clone, Copy, Debug)]
pub struct Wreck {
    /// Wybuch rozerwal przedzial reaktora od gory albo stop przepalil go od dolu. Gdy wybuchly tylko rakiety, woda idzie przez grodz.
    pub blown: bool,
    pub burnt: bool,
    /// Ile sekund temu pekl kadlub i od ilu lezy na dnie (0 = jeszcze tonie).
    pub age: f32,
    pub rest: f32,
    pub flood: f32,
    /// Jaka czesc drogi na dno jest za nim.
    pub dive: f32,
    /// Od stepki do dna i ile morza przesunelo sie juz w gore, w jednostkach rysunku.
    pub gap: f32,
    pub fall: f32,
    /// O ile na jednostke dlugosci okolica podnosi sie w strone rufy.
    pub lean: f32,
    pub hull: [f32; 4],
    /// Srodek wyrwy i polowa jej szerokosci.
    pub mid: f32,
    pub half: f32,
    k: f32,
}

/// Od glebokosci `d` do dna na rysunku. Daleko jest wiekszy skrot, wiec dno rosnie coraz wolniej, a nie wyskakuje na koncu.
fn above(d: f32) -> f32 {
    let r = DEPTH[1] as f32 - d;
    14.0 * r + 0.06 * r * r
}

impl Wreck {
    pub fn of(plan: &Plan, p: &Plant, m: &Motion) -> Option<Self> {
        Wreck::any(plan, p, m).filter(|_| p.holed > 0.0)
    }
    /// To samo takze dla calego okretu: woda wokol niego jest wtedy spokojna.
    pub fn any(plan: &Plan, p: &Plant, m: &Motion) -> Option<Self> {
        let h = plan.hull?;
        // Rakiety same topia okret w chwili wybuchu, a reaktor zawsze wybucha przed nimi. Pozar, ktory zaczal sie po dziurze, nie jest od reaktora.
        let own = p.holed > 0.0 && (p.blast == 0.0 || p.holed > p.blast + 0.05);
        let burnt = own && (!p.exploded || p.blast > 0.0 && p.holed > p.fire + 0.05);
        let k = (h[3] - h[1]) / 720.0;
        let home = plan.first(Kind::Vessel).map_or((h[0] + h[2]) / 2.0, |v| v.center()[0]);
        let half = k * if burnt { 46.0 } else { 215.0 };
        let gap = k * above(p.depth as f32);
        // Woda wlewa sie za srodkiem okretu, wiec rufa opada pierwsza i pierwsza siada na dnie.
        let s = (m.sunk / 26.0).min(1.0);
        let lean = (0.085 * s * s * (3.0 - 2.0 * s)).min((gap + 20.0 * k) / (5100.0 * k));
        Some(Wreck {
            blown: own && !burnt, burnt, age: m.sunk, rest: m.rest, flood: p.flood as f32,
            dive: ((p.depth - DEPTH[0]) / (DEPTH[1] - DEPTH[0])).max(0.0) as f32,
            gap, fall: k * above(DEPTH[0] as f32) - gap, lean, hull: h,
            mid: home.max(h[0] + half + 40.0 * k).min(h[2] - half - 40.0 * k), half, k,
        })
    }
    /// Wysokosc grzbietu albo dna kadluba: tam zaczyna sie wyrwa.
    pub fn skin(&self) -> f32 {
        if self.burnt { self.hull[3] + PLATE } else { self.hull[1] - PLATE }
    }
    /// Lustro morza w przedziale.
    pub fn sea(&self) -> f32 {
        self.hull[3] - self.flood * (self.hull[3] - self.hull[1] + PLATE)
    }
    /// Dno morza w miejscu `x`.
    pub fn bed(&self, x: f32) -> f32 {
        let middle = (self.hull[0] + self.hull[2]) / 2.0 - 1575.0 * self.k;
        self.hull[3] + PLATE + self.gap - (x - middle) * self.lean
    }
    /// Wysokosc, na ktorej lezy glebokosc `d` metrow, gdy stepka jest na `now`.
    pub fn mark(&self, now: f32, d: f32) -> f32 {
        self.hull[3] + PLATE + self.k * (above(now) - above(d))
    }
    /// Banka pary: srodek, promien i krycie. Puchnie, zapada sie pod cisnieniem morza i odbija, a potem rozpada na babelki.
    pub fn bubble(&self) -> Option<(V2, f32, f32)> {
        if !self.blown || self.age > 1.7 { return None }
        let t = self.age;
        let wave = |a: f32, b: f32, s: f32| { let s = s.clamp(0.0, 1.0); a + (b - a) * s * s * (3.0 - 2.0 * s) };
        let r = if t < 0.30 { 1.0 - (1.0 - t / 0.30).powf(2.4) } else if t < 0.66 { wave(1.0, 0.60, (t - 0.30) / 0.36) } else { wave(0.60, 0.88, (t - 0.66) / 0.5) };
        let up = 60.0 + 330.0 * (t / 1.3).min(1.2).powf(0.8);
        Some(([self.mid, self.skin() + (70.0 - up) * self.k], 540.0 * self.k * r + 8.0, (1.0 - (t - 0.8) / 0.9).clamp(0.0, 1.0)))
    }
    /// Jak szybko uciekaja w gore rzeczy, ktore stoja w morzu [jednostki rysunku na sekunde].
    pub fn rush(&self, was: &Wreck, dt: f32) -> f32 {
        if dt > 0.0 { ((was.gap - self.gap) / dt).clamp(0.0, 400.0) } else { 0.0 }
    }
}

/// Tyle wyrzutni stoi w rzedzie, liczac od silowni; srodki co 230 jednostek.
pub const TUBES: usize = 12;
/// Wyrzutnie pekaja jedna po drugiej co tyle sekund.
const CHAIN: f32 = 0.085;

/// Rakiety: pozar w pierwszej wyrzutni, lancuch wybuchow i kadlub zlamany w polowie ich przedzialu.
#[derive(Clone, Copy, Debug)]
pub struct Salvo {
    /// Od ilu sekund pali sie paliwo i ile sekund temu byl wybuch (0 = jeszcze nie).
    pub fire: f32,
    pub age: f32,
    /// Od ilu sekund wrak lezy na dnie.
    pub rest: f32,
    pub hull: [f32; 4],
    pub k: f32,
}
impl Salvo {
    pub fn of(plan: &Plan, p: &Plant, m: &Motion) -> Option<Self> {
        let h = plan.hull.filter(|_| p.fire > 0.0)?;
        Some(Salvo { fire: m.fire, age: if p.blast > 0.0 { m.blast.max(1.0e-3) } else { 0.0 }, rest: m.rest, hull: h, k: (h[3] - h[1]) / 720.0 })
    }
    /// Srodek wyrzutni.
    pub fn tube(&self, n: usize) -> f32 {
        self.hull[0] - (130.0 + 230.0 * n as f32) * self.k
    }
    /// Ile sekund temu pekla ta wyrzutnia; minus, gdy jest jeszcze cala.
    pub fn since(&self, n: usize) -> f32 {
        if self.age > 0.0 { self.age - CHAIN * n as f32 } else { -1.0 }
    }
    /// Srodek przelomu, miedzy szosta a siodma wyrzutnia.
    pub fn mid(&self) -> f32 {
        self.hull[0] - 1395.0 * self.k
    }
    /// Polowa szerokosci przelomu na grzbiecie; przy stepce jest dwa razy wezszy.
    pub fn half(&self) -> f32 {
        let s = ((self.age - 0.20) / 0.9).clamp(0.0, 1.0);
        560.0 * self.k * s * (2.0 - s)
    }
    /// Brzeg przelomu po stronie rufy (1) albo dziobu (-1) na wysokosci `v` (0 grzbiet, 1 stepka).
    pub fn edge(&self, side: f32, v: f32) -> f32 {
        self.mid() + side * self.half() * (1.0 - 0.48 * v)
    }
    /// Czesc dziobowa: przechyl i o ile odplynela. Zwisa coraz bardziej, a na dnie opiera sie dziobem o piach.
    pub fn sag(&self) -> [f32; 2] {
        let ease = |a: f32, b: f32| { let s = ((self.age - a) / (b - a)).clamp(0.0, 1.0); s * s * (3.0 - 2.0 * s) };
        let down = 1.0 - (-self.rest / 1.1).exp();
        [0.012 * ease(0.2, 1.4) + 0.050 * ease(1.0, 22.0) - 0.024 * down * ease(1.0, 22.0), 150.0 * self.k * ease(0.6, 30.0)]
    }
    /// Zestaw liczb dla karty: przelom i czesc dziobowa (shape.wgsl).
    pub fn rift(&self) -> [[f32; 4]; 2] {
        let ([lean, off], burst) = (self.sag(), (0..TUBES).filter(|&n| self.since(n) > 0.0).count());
        [[self.mid(), self.hull[1] - PLATE, self.half(), self.k], [lean, off, 0.0, burst as f32]]
    }
    /// Kula gazu: srodek, promien i krycie. Zjada kolejne wyrzutnie, zapada sie pod cisnieniem morza, odbija i rozpada na babelki.
    pub fn ball(&self) -> Option<(V2, f32, f32)> {
        let t = self.age;
        if t <= 0.0 || t > 3.9 { return None }
        let wave = |a: f32, b: f32, from: f32, to: f32| { let s = ((t - from) / (to - from)).clamp(0.0, 1.0); a + (b - a) * s * s * (3.0 - 2.0 * s) };
        let r = if t < 1.05 { 1.0 - (1.0 - t / 1.05).powf(2.2) } else if t < 1.95 { wave(1.0, 0.50, 1.05, 1.95) } else { wave(0.50, 0.86, 1.95, 2.9) };
        let x = self.hull[0] - self.k * wave(150.0, 1395.0, 0.0, 0.95);
        let up = 40.0 * t + 150.0 * (t - 0.9).max(0.0).powf(1.35);
        Some(([x, 0.5 * (self.hull[1] + self.hull[3]) - (90.0 + up) * self.k], self.k * (1720.0 * r + 40.0), 1.0 - wave(0.0, 1.0, 2.4, 3.9)))
    }
}
