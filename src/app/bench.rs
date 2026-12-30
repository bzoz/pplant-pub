//! Warsztaty samouczka na ekranie: suwaki, wyniki rozbite na skladniki i podpisy tego, co robi magia.

use super::*;
use crate::plant::bench::{Bench, Rig, SIZE, VOID, WATER, WIDE};

/// Od tej temperatury prawdziwe paliwo by sie stopilo [C].
const HOT: f64 = 2800.0;
/// Tyle neutronow na 100 000 mozna pominac: moc prawie stoi.
const CALM: f64 = 12.0;
/// Wysokosc suwaka na telefonie.
const ROW: f32 = 52.0;
const THIN: f32 = 34.0;
const TAKE: Col = hex(0xF08A5D);
const COOL: Col = hex(0x63D2E0);

/// Wiersz wynikow: podpis, liczba, pasek i ile sie zmienilo od ostatniego ruchu suwakiem.
struct Row {
    name: &'static str,
    value: String,
    bar: Option<(f64, Col)>,
    change: Option<f64>,
}
/// Wyniki warsztatu: wielka liczba na gorze, wiersze i jedno zdanie, co z nich wynika.
struct Report {
    name: &'static str,
    value: String,
    unit: &'static str,
    title: &'static str,
    rows: Vec<Row>,
    says: String,
    tone: Col,
}

fn signed(v: f64) -> String {
    let v = v.round();
    if v > 0.0 { format!("+{}", num(v, 0)) } else { num(v, 0).replace('-', "−") }
}

/// Bilans neutronow w sztabkach, czyli liczby na 100 000 neutronow.
fn core_report(b: &Bench, p: &Plant) -> Report {
    let (now, was) = (b.parts(), b.was.unwrap_or(b.parts()));
    let steam = if now.void > 0.5e-5 { "Dodaje para" } else { "Zabiera para" };
    let list = [("Dodaje uran", now.fuel, was.fuel), ("Ucieka z rdzenia", now.leak, was.leak), ("Łapią pręty", now.rods, was.rods), ("Łapie gorące paliwo", now.heat, was.heat), ("Zabiera ciepła woda", now.water, was.water), (steam, now.void, was.void)];
    let most = list.iter().fold(1.0e-3, |m: f64, l| m.max(l.1.abs()));
    let rows = list.into_iter().map(|(name, v, old)| Row {
        name,
        value: signed(v * 1.0e5),
        bar: Some((v.abs() / most, if v > 0.0 { GREEN } else { TAKE })),
        change: Some((v - old) * 1.0e5).filter(|d| d.abs() >= 5.0),
    }).collect();
    let (sum, hot) = (p.rho * 1.0e5, p.core.fuel.iter().fold(0.0, |a: f64, b| a.max(*b)));
    let (value, unit) = watts(p.power());
    let (says, tone) = if hot > HOT { ("Prawdziwe paliwo już by się stopiło. Tu trzyma je magia.", RED) }
        else if p.power() < 0.03 * p.spec.rated && sum < CALM { ("Za mało neutronów: rdzeń gaśnie.", TAKE) }
        else if sum > CALM { ("Neutronów przybywa: moc rośnie.", GREEN) }
        else if sum < -CALM { ("Neutronów ubywa: moc maleje.", TAKE) }
        else { ("Tyle samo przybywa, co ubywa: moc stoi.", LINE) };
    Report { name: "Moc rdzenia", value, unit, title: "Bilans na 100 000 neutronów", rows, says: format!("{}: {}. {}", tr("Razem"), signed(sum), tr(says)), tone }
}

fn steam_report(b: &Bench, p: &Plant) -> Report {
    let deg = |v: f64| format!("{} °C", num(v, 0));
    let warm = |v: f64| Some(((v - 200.0) / 130.0, blend(hex(0x4DA3FF), hex(0xFF7A3C), ((v - 220.0) / 110.0).clamp(0.0, 1.0) as f32)));
    let boils = p.vessel.s.t;
    let gap = (b.legs[0] + b.legs[1]) / 2.0 - boils;
    let row = |name, value, bar| Row { name, value, bar, change: None };
    let rows = vec![
        row("Gorąca woda wchodzi", deg(b.legs[0]), warm(b.legs[0])),
        row("Gorąca woda wychodzi", deg(b.legs[1]), warm(b.legs[1])),
        row("Woda w wytwornicy wrze", deg(boils), warm(boils)),
        row("Średnia różnica", deg(gap.max(0.0)), Some((gap / 60.0, ACCENT))),
        row("Powstaje pary", format!("{} kg/s", num(p.steam, 0)), Some((p.steam / 3500.0, hex(0xE6EEF8)))),
    ];
    let (value, unit) = watts(p.primary.given);
    let (says, tone) = if gap < 1.0 { ("Bez różnicy temperatur ciepło nie płynie.", TAKE) } else { ("Ciepło płynie od gorącej wody do chłodniejszej.", LINE) };
    Report { name: "Przechodzi ciepła", value, unit, title: "Temperatury", rows, says: tr(says).into(), tone }
}

fn power_report(b: &Bench, p: &Plant) -> Report {
    let [part, most] = b.share(p);
    let percent = |v: f64| format!("{}%", num(100.0 * v, 1));
    let row = |name, value, bar| Row { name, value, bar, change: None };
    let lost = watts(p.power() - p.electric);
    let rows = vec![
        row("Sprawność", percent(part), Some((part, ACCENT))),
        row("Granica fizyki", percent(most), Some((most, hex(0xB79BE8)))),
        row("Ciepło wyrzucone", format!("{} {}", lost.0, lost.1), Some((1.0 - part, TAKE))),
        row("Para przed turbiną", format!("{} °C", num(p.vessel.s.t, 0)), Some((p.vessel.s.t / 330.0, hex(0xFF7A3C)))),
        row("Para w skraplaczu", format!("{} °C", num(p.condenser.s.t, 0)), Some((p.condenser.s.t / 330.0, COOL))),
        row("Ciśnienie w skraplaczu", format!("{} kPa", num(p.back() * 100.0, 1)), Some((p.back(), hex(0xB79BE8)))),
    ];
    let (value, unit) = watts(p.electric);
    let heat = watts(p.power());
    Report { name: "Moc generatora", value, unit, title: "Co zostaje z ciepła", rows, says: format!("{} {} {}.", tr("Źródło daje cały czas"), heat.0, heat.1), tone: LINE }
}

fn report(b: &Bench, p: &Plant) -> Report {
    match b.rig {
        Rig::Core => core_report(b, p),
        Rig::Steam => steam_report(b, p),
        Rig::Power => power_report(b, p),
    }
}

/// Uklad na telefonie: tlo, wyniki i suwaki, a przy obu szerokosc jednej kolumny i liczba kolumn.
struct Desk {
    area: R,
    rows: (V2, f32, usize),
    dials: (V2, f32, usize),
}

impl App {
    fn bench(&self) -> Option<&Bench> {
        self.run.as_ref()?.bench.as_ref()
    }
    pub(super) fn rig(&self) -> Option<Rig> {
        self.bench().map(|b| b.rig)
    }
    /// Kontrolki, ktore lekcja juz przedstawila. Po lekcji i przy zadaniu dzialaja wszystkie.
    fn known(&self, name: &str) -> bool {
        let Some((l, _)) = self.lesson.as_ref().and_then(|l| Some((l, l.step()?))) else { return true };
        l.course().steps[..=l.at].iter().any(|s| match s.goal {
            Goal::Set(n, ..) | Goal::Do(n, _) => n == name,
            Goal::Try(_) => true,
            _ => false,
        })
    }
    fn shown(&self) -> Vec<usize> {
        let Some(b) = self.bench() else { return vec![] };
        b.rig.dials().iter().enumerate().filter(|(_, d)| self.known(d.name)).map(|(n, _)| n).collect()
    }
    /// Czy widac przelacznik rodzaju rdzenia.
    fn kinds(&self) -> bool {
        self.rig() == Some(Rig::Core) && self.known("RBMK")
    }

    /// Na krotkim telefonie wiersze leza gesciej.
    fn pitch(&self) -> f32 {
        let h = self.high / self.scale;
        if self.upright { ((h - 640.0) / 360.0).clamp(0.85, 1.0) } else { ((h - 144.0) / 330.0).clamp(0.7, 1.0) }
    }
    /// Gdzie na telefonie leza wyniki i suwaki.
    fn desk(&self, w: f32, h: f32) -> Option<Desk> {
        let rig = self.rig().filter(|_| self.small)?;
        let s = self.scale;
        let f = self.field(w, h);
        let (rows, dials) = (if rig == Rig::Steam { 5 } else { 6 }, self.shown().len() + self.kinds() as usize);
        let up = self.upright;
        let pad = 12.0 * s;
        if !up && rig != Rig::Power {
            // Wysoki zbiornik miesci sie najlepiej obok, miedzy wynikami a karta.
            let one = 232.0 * s * self.slim(w);
            return Some(Desk { area: [f[0], f[1], 2.0 * one + 3.0 * pad, f[3]], rows: ([pad, f[1]], one, 1), dials: ([one + 2.0 * pad, f[1]], one, 1) });
        }
        let head = 84.0;
        let grid = |n: usize, each: f32| n.div_ceil(2) as f32 * each;
        if up {
            let tall = (head + grid(rows, THIN * self.pitch()) + grid(dials, ROW * self.pitch()) + 14.0) * s;
            let one = (w - 3.0 * pad) / 2.0;
            let y = f[1] + f[3] - tall;
            return Some(Desk { area: [0.0, y, w, tall], rows: ([pad, y], one, 2), dials: ([pad, y + (head + grid(rows, THIN * self.pitch())) * s], one, 2) });
        }
        let wide = self.lesson.as_ref().map_or(w, |l| l.card[0].max(w * 0.5)) - 10.0 * s;
        let tall = (head + grid(rows, THIN * self.pitch()) + 8.0) * s;
        let one = (wide - 4.0 * pad) / 3.0;
        let y = f[1] + f[3] - tall;
        Some(Desk { area: [0.0, y, wide, tall], rows: ([pad, y], one, 2), dials: ([3.0 * pad + 2.0 * one, y], one, 1) })
    }
    /// Czesc ekranu zajeta przez wyniki i suwaki.
    pub fn console(&self, w: f32, h: f32) -> Option<R> {
        self.desk(w, h).map(|d| d.area)
    }

    /// Suwaki w podanej liczbie kolumn. Zwraca, gdzie sie skonczyly.
    fn dials(&mut self, k: &mut Ink, at: V2, wide: f32, cols: usize) -> f32 {
        let s = self.scale;
        let gap = if self.small { 12.0 * s } else { 0.0 };
        let each = if self.small { ROW * self.pitch() } else { 64.0 } * s;
        let list = self.shown();
        let snug = self.lesson.as_ref().and_then(|l| l.step()).map(|q| &q.goal);
        let Some(r) = &mut self.run else { return at[1] };
        let spot = |n: usize| [at[0] + (n % cols) as f32 * (wide + gap), at[1] + (n / cols) as f32 * each];
        for (place, &n) in list.iter().enumerate() {
            let b = r.bench.as_mut().unwrap();
            let d = b.rig.dials()[n];
            let q = spot(place);
            let id = 40 + n as u32;
            let held = self.drag == Drag::Slider(id);
            let value = format!("{} {}", num(b.set[n], if d.step < 1.0 { 1 } else { 0 }), d.unit).replace(" %", "%");
            // Uchwyt nie moze wychodzic poza ekran, wiec suwak jest troche krotszy.
            if let Some(v) = k.slider(id, &mut self.drag, q[0] + 4.0 * s, q[1] + 18.0 * s, wide - 8.0 * s, tr(d.name), &value, ((b.set[n] - d.lo) / (d.hi - d.lo)) as f32) {
                if !held { b.was = Some(b.parts()).filter(|_| b.rig == Rig::Core) }
                let v = ((d.lo + v as f64 * (d.hi - d.lo)) / d.step).round() * d.step;
                b.set[n] = snug.map_or(v, |g| g.snug(d.name, v));
            }
        }
        let mut end = spot(list.len().max(1) - 1)[1] + if list.is_empty() { 0.0 } else { each };
        if self.kinds() {
            let now = self.plan.first(Kind::Core).map(|c| c.fuel);
            let y = if cols == 1 { end + 4.0 * s } else { spot(list.len())[1] + 2.0 * s };
            let x = if cols == 1 { at[0] } else { spot(list.len())[0] };
            let half = (wide - 8.0 * s) / 2.0;
            for (n, (f, name)) in [(Fuel::Bwr, "BWR"), (Fuel::Rbmk, "RBMK")].into_iter().enumerate() {
                if k.button([x + n as f32 * (half + 8.0 * s), y, half, (42.0 * s).min(each - 6.0 * s)], name, now == Some(f)) && now != Some(f) { self.refit(f) }
            }
            end = end.max(y + 52.0 * s);
        }
        end
    }

    /// Wielka liczba, wiersze i zdanie pod nimi. Zwraca, gdzie sie skonczyly.
    fn results(&self, k: &mut Ink, at: V2, wide: f32, cols: usize) -> f32 {
        let s = self.scale;
        let Some((b, r)) = self.run.as_ref().and_then(|r| Some((r.bench.as_ref()?, r))) else { return at[1] };
        let t = report(b, &r.plant);
        let l = k.l;
        let full = wide * cols as f32 + (cols - 1) as f32 * 12.0 * s;
        let mut y = at[1];
        let each;
        if self.small {
            k.text(at[0], y + 28.0 * s, tr(t.name), 16.0, Medium, l.sub);
            let e = k.p.width(t.unit, 17.0 * s, Medium);
            k.p.right(at[0] + full, y + 28.0 * s, t.unit, 17.0 * s, Medium, l.sub);
            k.p.right(at[0] + full - e - 6.0 * s, y + 28.0 * s, &t.value, 26.0 * s, Bold, l.text);
            // W waskiej kolumnie zdanie zajmuje dwie linie.
            let mut px = 15.0 * s;
            while cols == 1 && px > 12.0 * s && k.p.width(&t.says, px, Regular) > 1.6 * full { px -= 1.0 }
            k.p.wrap(at[0], y + 50.0 * s, full, &t.says, px, t.tone);
            y += if cols == 1 { 98.0 } else { 84.0 } * s;
            each = THIN * self.pitch() * s;
        } else {
            k.text(at[0], y, tr(t.name), 17.5, Medium, l.sub);
            y += 62.0 * s;
            let e = k.text(at[0], y, &t.value, 66.0, Bold, l.text);
            k.text(e + 14.0 * s, y, t.unit, 25.0, Medium, l.sub);
            y += 20.0 * s;
            spark(k.p, &r.history, if b.rig == Rig::Power { 1 } else { 0 }, [at[0], y, wide, 60.0 * s], ACCENT, s, None);
            y += 110.0 * s;
            k.text(at[0], y, tr(t.title), 19.0, Bold, l.text);
            y += 36.0 * s;
            each = 62.0 * s;
        }
        let (px, thick) = if self.small { (14.5, 5.0 * s) } else { (18.0, 8.0 * s) };
        for (n, q) in t.rows.iter().enumerate() {
            let (x, y) = (at[0] + (n % cols) as f32 * (wide + 12.0 * s), y + (n / cols) as f32 * each);
            let free = wide - k.p.width(&q.value, (px + 1.0) * s, Bold) - 6.0 * s;
            k.name(x, y, tr(q.name), px, free, l.text);
            k.p.right(x + wide, y, &q.value, (px + 1.0) * s, Bold, l.text);
            let by = y + 9.0 * s;
            // Obok paska zostaje miejsce na zmiane.
            let room = if b.rig == Rig::Core { wide - 58.0 * s } else { wide };
            if let Some((v, c)) = q.bar {
                k.p.rect(x, by, room, thick, thick / 2.0, l.deep);
                k.p.rect(x, by, room * v.clamp(0.0, 1.0) as f32, thick, thick / 2.0, c);
            }
            if let Some(d) = q.change { k.p.right(x + wide, by + 9.0 * s, &signed(d), 13.5 * s, Bold, if d > 0.0 { GREEN } else { TAKE }) }
        }
        y += t.rows.len().div_ceil(cols) as f32 * each;
        if self.small { y } else { k.p.wrap(at[0], y + 6.0 * s, wide, &t.says, 18.0 * s, t.tone) }
    }

    /// Duzy ekran: suwaki po lewej, wyniki po prawej.
    pub(super) fn bench_panels(&mut self, k: &mut Ink, w: f32) {
        let s = self.scale;
        k.text(28.0 * s, 118.0 * s, tr("Warsztat"), 21.0, Bold, k.l.text);
        let y = k.p.wrap(28.0 * s, 146.0 * s, 250.0 * s, tr("Zmieniasz jedną rzecz, a reszty pilnuje magia."), 16.5 * s, k.l.sub);
        let y = self.dials(k, [24.0 * s, y + 8.0 * s], 252.0 * s, 1);
        if k.button([24.0 * s, y + 18.0 * s, 252.0 * s, 44.0 * s], tr("Od nowa"), false) && !self.menu { self.again() }
        let x = w - 344.0 * s;
        let y = self.results(k, [x, 120.0 * s], 318.0 * s, 1);
        if self.bench().is_some_and(|b| b.was.is_some()) {
            k.p.wrap(x, y + 10.0 * s, 318.0 * s, tr("Mała liczba przy pasku mówi, ile się zmieniło od ostatniego ruchu suwakiem."), 16.0 * s, k.l.sub);
        }
    }
    /// Telefon: wszystko naraz na ekranie, bez szuflad, zeby skutek bylo widac w czasie przesuwania.
    pub(super) fn bench_pocket(&mut self, k: &mut Ink, w: f32, h: f32) {
        let Some(d) = self.desk(w, h) else { return };
        let a = d.area;
        k.p.rect(a[0], a[1], a[2], a[3], 0.0, k.l.panel);
        self.results(k, d.rows.0, d.rows.1, d.rows.2);
        self.dials(k, d.dials.0, d.dials.1, d.dials.2);
    }

    /// Suwaki wracaja na poczatek, a lekcja zostaje w tym samym miejscu.
    pub(super) fn again(&mut self) {
        self.run = Run::new(&self.check, &self.plan);
        self.sounds.push((Snd::Click, 0.6, 1.0));
    }
    /// Inny rodzaj rdzenia w tym samym zbiorniku.
    pub fn refit(&mut self, f: Fuel) {
        for i in self.plan.items.iter_mut().filter(|i| i.kind == Kind::Core) { i.fuel = f }
        self.check = self.plan.check();
        self.again();
    }
    /// Kazdy rozruch warsztatu zaczyna sie od zwyklego rdzenia.
    pub(super) fn tidy(&mut self) {
        if self.plan.bench == Some(Rig::Core) && self.plan.first(Kind::Core).is_some_and(|c| c.fuel != Fuel::Bwr) {
            for i in self.plan.items.iter_mut().filter(|i| i.kind == Kind::Core) { i.fuel = Fuel::Bwr }
            self.check = self.plan.check();
        }
    }
    /// Element na rysunku rosnie razem z suwakiem.
    pub(super) fn reshape(&mut self) {
        let Some(b) = self.bench() else { return };
        let (kind, k) = match b.rig {
            Rig::Core => (Kind::Core, b.now[SIZE] / 100.0),
            Rig::Steam => (Kind::Boiler, (b.now[WIDE] / 100.0).cbrt()),
            Rig::Power => return,
        };
        let Some(was) = Plan::workshop(b.rig).first(kind).cloned() else { return };
        let (size, c) = (was.size.map(|v| v * k as f32), was.center());
        let Some(i) = self.plan.items.iter_mut().find(|i| i.kind == kind) else { return };
        i.size = size;
        // Rdzen rosnie wokol srodka, a wytwornica od dolu, bo tam ma rury.
        i.at = [c[0] - size[0] / 2.0, if kind == Kind::Core { c[1] - size[1] / 2.0 } else { was.at[1] + was.size[1] - size[1] }];
    }

    /// Podpisy na rysunku: co tu robi magia i ile czego plynie.
    pub(super) fn spells(&self, k: &mut Ink, org: V2) {
        let Some((b, r)) = self.run.as_ref().and_then(|r| Some((r.bench.as_ref()?, r))) else { return };
        let (p, z) = (&r.plant, self.zoom);
        let s = self.scale * if self.small { 0.8 } else { 1.0 };
        let f = self.field(self.wide, 0.0);
        let mut edge = [f[0] + 6.0 * s, f[0] + f[2] - 6.0 * s];
        if let Some(d) = self.desk(self.wide, 0.0).map(|d| d.area).filter(|_| !self.upright && b.rig != Rig::Power) {
            // Wyniki leza obok rysunku, a po drugiej stronie jest karta. Podpis ma sie zmiescic miedzy nimi.
            edge[0] += d[0] + d[2];
            if let Some(l) = self.lesson.as_ref().filter(|l| l.card[0] > edge[0]) { edge[1] = l.card[0] - 6.0 * s }
        }
        let mut tag = |at: V2, t: &str, magic: bool| {
            let w = k.p.width(t, 17.0 * s, Bold) + 24.0 * s;
            let (x, y) = ((org[0] + at[0] * z - w / 2.0).min(edge[1] - w).max(edge[0]), org[1] + at[1] * z - 16.0 * s);
            k.p.busy.push([x, y, x + w, y + 32.0 * s]);
            k.p.rect(x, y, w, 32.0 * s, 6.0 * s, if magic { hex(0x4B3A8C) } else { alpha(INK, 0.9) });
            k.p.frame(x, y, w, 32.0 * s, 6.0 * s, 1.5 * s, if magic { hex(0xB79BE8) } else { WORK.edge });
            k.p.center(x + w / 2.0, y + 22.0 * s, t, 17.0 * s, Bold, LINE);
        };
        let deg = |v: f64| format!("{} °C", num(v, 0));
        let mid = |kind: Kind| self.plan.first(kind).map(|i| (i.center(), i.at, i.size));
        match b.rig {
            Rig::Core => {
                let Some((c, at, size)) = mid(Kind::Vessel) else { return };
                tag([c[0], at[1] + size[1] + 26.0], &format!("{} {}, {} {}%", tr("Magiczna woda:"), deg(b.now[WATER]), tr("para"), num(b.now[VOID], 0)), true);
            }
            Rig::Steam => {
                let (Some((c, at, size)), Some((g, top, tall))) = (mid(Kind::Vessel), mid(Kind::Boiler)) else { return };
                tag([c[0], at[1] + size[1] + 26.0], tr("Magiczne źródło"), true);
                tag([c[0], at[1] - 14.0], &deg(b.legs[0]), false);
                tag([300.0, 542.0], &deg(b.legs[1]), false);
                tag([g[0], top[1] + tall[1] * 0.17], &format!("{} {} kg/s", tr("Para:"), num(p.steam, 0)), false);
            }
            Rig::Power => {
                if let Some((c, at, size)) = mid(Kind::Vessel) { tag([c[0], at[1] + size[1] + 26.0], &format!("{} {} bar", tr("Magiczne źródło:"), num(p.vessel.s.p, 0)), true) }
                if let Some((c, at, size)) = mid(Kind::Tower) { tag([c[0], at[1] + size[1] + 26.0], &format!("{} {}", tr("Magiczna pogoda:"), deg(p.basin)), true) }
                if let Some((c, at, size)) = mid(Kind::Condenser) { tag([c[0], at[1] + size[1] * 0.42], &deg(p.condenser.s.t), false) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Podpisy bez polskich znakow omijaja zwykly test tlumaczen.
    #[test]
    fn podpisy_maja_tlumaczenie() {
        let table = crate::tr::table();
        for (rig, k) in [(Rig::Core, crate::plant::BWR), (Rig::Core, crate::plant::RBMK), (Rig::Steam, crate::plant::PWR), (Rig::Power, crate::plant::MAGIC)] {
            let (mut p, mut b) = (Plant::new(k), Bench::new(rig, k));
            b.step(&mut p);
            let t = report(&b, &p);
            for name in rig.dials().iter().map(|d| d.name).chain(t.rows.iter().map(|r| r.name)).chain([t.name, t.title, "Razem", "Tyle samo przybywa, co ubywa: moc stoi.", "Warsztat", "Magiczna woda:", "Magiczna pogoda:", "para", "Para:", "Wstecz", "Naciśnij przycisk:"]) {
                assert!(table.contains_key(name), "{name}");
            }
        }
    }
}
