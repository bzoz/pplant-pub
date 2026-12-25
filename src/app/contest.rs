//! Doba na probe na stronie Program: liczenie w tle, tabela wynikow i to, za co program stracil punkty.

use super::*;
use crate::contest::{allowed, factory, Contest, Who, WHO};
use crate::order::PASS;
use crate::pilot::{known, MODEL, READY};

/// Tyle czasu klatki wolno zajac liczeniem [ms]. Strona Program stoi w miejscu, wiec moze byc go wiecej niz przy probach awarii.
const SLICE: u128 = if cfg!(target_arch = "wasm32") { 24 } else { 12 };
/// Tyle elektrowni pamieta plik z wynikami bez programu i z wzorcowym.
const KEPT: usize = 30;

impl App {
    /// Czy w tej elektrowni bywa dyzur.
    fn contestable(&self) -> bool {
        self.lesson.is_none() && self.plan.first(Kind::Core).is_some_and(|c| allowed(c.fuel))
    }
    /// Zaczyna liczyc program z edytora.
    pub fn contest(&mut self) {
        if !self.contestable() { return }
        self.unfold();
        if self.desk.fault().is_some() { return self.say(tr("Najpierw popraw błąd w czerwonej linii.")) }
        if !self.check.ready() { return self.say(tr("Projekt jest niepełny")) }
        // Dwa bloki dziela sie miastem, a tu blok ma cale miasto na swoja miare.
        let full = self.order.filter(|_| self.twin.is_none()).map(|n| ORDERS[n].mw);
        let old = factory(&self.plan).filter(|_| full.is_none()).or_else(|| Some(self.tables().into_iter().find(|t| t.0 == self.key())?.1));
        self.contest = Contest::new(&self.check, full, self.desk.text(), old);
        self.raced = self.time;
    }
    fn table_file(&self) -> std::path::PathBuf {
        self.folder.join("proba.txt")
    }
    fn tables(&self) -> Vec<(u64, [Vec<u32>; 2])> {
        store::read(&self.table_file()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }
    /// Suma wszystkiego, od czego zaleza wyniki bez programu i z wzorcowym.
    fn key(&self) -> u64 {
        let plan = Plan { name: String::new(), program: None, ..self.plan.clone() };
        keep::sum(&format!("{} {:?} {} {MODEL}", plan.save(), self.order.filter(|_| self.twin.is_none()), env!("CARGO_PKG_VERSION")))
    }
    pub(super) fn racing(&self) -> bool {
        self.contest.as_ref().is_some_and(|c| !c.over())
    }
    /// Elektrownia gracza czeka, gdy patrzy on, jak licza sie doby.
    pub(super) fn waiting(&self) -> bool {
        self.racing() && self.rules && self.program
    }
    /// Kawalek liczenia w kazdej klatce.
    pub fn race(&mut self) {
        // Lekcja ma cala moc komputera, a jej elektrownia nie moze na nic czekac.
        if self.lesson.is_some() { self.contest = None }
        if !self.racing() { return }
        let Some(c) = &mut self.contest else { return };
        c.attempt(SLICE);
        if !c.over() { return }
        if let (None, Some(a), Some(b), false) = (&c.known, c.column(Who::Nobody), c.column(Who::Model), self.folder.as_os_str().is_empty()) {
            let key = self.key();
            let mut all = self.tables();
            all.retain(|t| t.0 != key);
            all.push((key, [a, b]));
            all.drain(..all.len().saturating_sub(KEPT));
            // To tylko oszczednosc czasu, wiec nieudany zapis niczego nie psuje.
            let _ = store::write(&self.table_file(), &serde_json::to_string(&all).expect("json"));
        }
        if !(self.rules && self.program) { self.say(tr("Doba na próbę jest policzona. Wynik czeka na stronie Program.")) }
    }

    /// Czesc strony Program: opis, przycisk, postep i tabela. Zwraca, gdzie sie konczy.
    pub(super) fn contest_body(&mut self, k: &mut Ink, [x, y, w]: [f32; 3]) -> f32 {
        if !self.contestable() { return y }
        let s = self.scale;
        let sub = hex(0xB9C9E8);
        let mut y = y + 24.0 * s;
        k.text(x, y, tr("Doba na próbę"), 22.0, Bold, LINE);
        y = k.p.wrap(x, y + 28.0 * s, w, tr("Program poprowadzi tę elektrownię przez kilka dób. W każdej psuje się co innego, a w ostatniej dwie rzeczy naraz. Twoich wyników to nie zmienia."), 16.0 * s, sub) - 4.0 * s;
        let run = self.racing();
        let fresh = self.contest.as_ref().is_none_or(|c| c.text != self.desk.text());
        if run {
            let c = self.contest.as_ref().expect("liczenie");
            let part = c.part() as f32;
            k.p.rect(x, y, w, 10.0 * s, 5.0 * s, k.l.edge);
            k.p.rect(x, y, (w * part).max(10.0 * s), 10.0 * s, 5.0 * s, ACCENT);
            y += 22.0 * s;
            let gone = self.time - self.raced;
            let mut t = format!("{} {}%", tr("Policzone:"), num(100.0 * part as f64, 0));
            if gone > 3.0 && part > 0.03 { t += &format!(", {} {} s", tr("zostało ok."), num((gone * (1.0 - part) / part) as f64, 0)) }
            if k.button([x + w - 130.0 * s, y, 130.0 * s, 44.0 * s], tr("Zatrzymaj"), false) { self.contest = None }
            k.name(x, y + 28.0 * s, &t, 17.0, w - 144.0 * s, LINE);
            y += 62.0 * s;
            if self.run.is_some() { y = k.p.wrap(x, y + 6.0 * s, w, tr("Czas w elektrowni stoi, dopóki patrzysz na tę stronę."), 15.0 * s, sub) - 4.0 * s }
        } else if fresh {
            if k.button([x, y, w.min(300.0 * s), 44.0 * s], tr("Policz dobę na próbę"), false) { self.contest() }
            y += 56.0 * s;
        }
        let Some(c) = &self.contest else { return y };
        if fresh { y = k.p.wrap(x, y + 14.0 * s, w, tr("Te wyniki są z poprzedniej wersji programu."), 16.0 * s, ACCENT) - 6.0 * s }

        // --- tabela ---
        let col = (w * 0.21).min(110.0 * s);
        let at = |n: usize| x + w - (2 - n) as f32 * col;
        let title = known(&c.text).map_or("Ten program", |n| READY[n].name);
        y += 20.0 * s;
        for (n, t) in ["Bez programu", title, "Wzorcowy"].into_iter().enumerate() {
            let px = (15.0 * s * ((col - 8.0 * s) / k.p.width(tr(t), 15.0 * s, Medium)).min(1.0)).max(7.0);
            k.p.right(at(n), y, tr(t), px, Medium, if n == 1 { ACCENT } else { sub });
        }
        let free = w - 3.0 * col - 6.0 * s;
        for (day, bad) in c.days.iter().enumerate() {
            y += 28.0 * s;
            k.p.line([x, y - 20.0 * s], [x + w, y - 20.0 * s], 1.0 * s, k.l.edge);
            let hard = bad.len() > 1;
            k.name(x, y, tr(if hard { "Trudna: dwie usterki" } else { bad[0].name() }), 16.5, free, LINE);
            for (n, &who) in WHO.iter().enumerate() {
                let score = c.score(who, day);
                let color = match score { None => sub, Some(v) if v >= PASS => GREEN, _ => RED };
                k.p.right(at(n), y, &score.map_or("…".into(), |v| v.to_string()), 17.5 * s, if n == 1 { Bold } else { Medium }, if n == 1 { color } else { alpha(color, 0.75) });
            }
            if hard { y = k.p.wrap(x, y + 21.0 * s, w, &format!("{} + {}", tr(bad[0].name()), tr(bad[1].name())), 14.5 * s, sub) - 20.0 * s }
            if let Some(t) = c.race(Who::Mine, day).and_then(loss) { y = k.p.wrap(x, y + 21.0 * s, w, &t, 14.5 * s, sub) - 20.0 * s }
        }
        y += 14.0 * s;
        if let Some(v) = c.column(Who::Mine) {
            y += 14.0 * s;
            k.p.line([x, y - 20.0 * s], [x + w, y - 20.0 * s], 1.0 * s, k.l.edge);
            k.name(x, y, tr("Średnio"), 16.5, free, LINE);
            for (n, &who) in WHO.iter().enumerate() {
                let t = c.column(who).map_or("…".into(), |v| num(v.iter().sum::<u32>() as f64 / v.len() as f64, 0));
                k.p.right(at(n), y, &t, 17.5 * s, if n == 1 { Bold } else { Medium }, LINE);
            }
            y += 8.0 * s;
            let hard = v[v.len() - 1];
            let (t, color) = if hard >= PASS && v.iter().all(|v| *v >= PASS) { ("Wszystkie doby zaliczone, także trudna.", GREEN) }
                else if hard >= PASS { ("Trudna doba zaliczona, ale inna jeszcze nie.", ACCENT) }
                else { ("Trudna doba niezaliczona. Trzeba 60 punktów, a na to program musi znaleźć obie usterki.", ACCENT) };
            y = k.p.wrap(x, y + 20.0 * s, w, tr(t), 16.5 * s, color);
        }
        y
    }
}

/// Za co program stracil punkty w skonczonej dobie; brak, gdy za nic.
fn loss(r: &crate::contest::Race) -> Option<String> {
    let mut v = vec![];
    if let Some(f) = r.fault() { v.push(format!("{} {}: {}", tr("Program się zatrzymał. Linia"), f.line, f.text()[0])) }
    if r.shift.wreck.is_some() {
        v.push(tr("Reaktor zniszczony").into());
    } else {
        v.extend(r.shift.lines().into_iter().filter(|l| l.2.round() > 0.0).map(|l| format!("{} −{}", tr(l.0), l.2.round())));
    }
    (!v.is_empty()).then(|| v.join(", ") + ".")
}
