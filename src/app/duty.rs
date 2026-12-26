//! Dyzur na ekranie: pasek zapotrzebowania, wysylanie ekipy i ocena na koncu.

use super::*;
use crate::shift::{News, Shift, CHECK, DAY};

const WANT: Col = ACCENT;
/// Tyle sekund gra czeka na potwierdzenie.
const ASK: f32 = 8.0;

/// Za kazdym razem inny dyzur.
pub(super) fn seed() -> u64 {
    web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64)
}

impl App {
    /// Wyniki programow leza osobno, wiec nie mieszaja sie z wynikami gracza.
    fn medals(&self, program: bool) -> std::path::PathBuf {
        self.folder.join(if program { "dyzur-wynik-programu.txt" } else { "dyzur.txt" })
    }
    /// Najlepszy dotychczasowy wynik gracza albo programu.
    pub(super) fn best(&self, program: bool) -> Option<u32> {
        store::read(&self.medals(program))?.trim().parse().ok()
    }
    /// Nowy dyzur w fabrycznym BWR. To samo ziarno daje ten sam dyzur.
    pub fn duty(&mut self, seed: u64) {
        self.put_by();
        // Program zostaje, gdy gracz bierze nastepny dyzur, a wlasny wraca takze pozniej.
        let on = self.post && self.run.as_ref().is_some_and(|r| r.shift.is_some());
        let program = if on { self.plan.program.clone() } else { self.duty_code() };
        let waits = program.as_ref().is_some_and(|p| !p.on);
        self.open(Plan { program, ..Plan::preset(Fuel::Bwr) });
        self.post = true;
        self.start();
        let Some(r) = &mut self.run else { return };
        r.shift = Some(Shift::new(seed, r.plant.electric));
        r.speed = 60.0;
        self.message = Some((tr("Jest 18:00. Suwakiem Moc zadana prowadź prąd za żółtą linią na dole. W ciągu doby coś się zepsuje, a wskaźniki mogą kłamać.").into(), 14.0));
        if self.steered() { self.message = Some((tr("Steruje program, więc ten dyżur da wynik jemu, a nie tobie. Chcesz własny wynik? Wyłącz go na stronie Program.").into(), 14.0)) }
        if let Some(m) = self.message.as_mut().filter(|_| waits) { m.0 += &format!(" {}", tr("Twój program jest wyłączony i czeka na stronie Program.")) }
    }
    pub(super) fn new_duty(&mut self) {
        let t = seed();
        if self.order.is_some() { self.order_duty(t) } else { self.duty(t) }
    }
    /// Trwa dyzur, w ktorym jest juz co stracic: minelo wiecej niz kwadrans, a reaktor jest caly.
    fn at_stake(&self) -> bool {
        self.lesson.is_none() && self.run.as_ref().is_some_and(|r| r.plant.time > 900.0 && r.shift.as_ref().is_some_and(|s| !s.done && s.wreck.is_none()))
    }
    /// Gra pyta, czy przerwac dyzur, i czeka na drugie klikniecie.
    pub(super) fn asking(&self) -> bool {
        self.at_stake() && self.time - self.parting < ASK
    }
    /// Czy mozna przerwac dyzur. Pierwsze klikniecie tylko pyta, a drugie z tego samego podwojnego klikniecia sie nie liczy.
    pub(super) fn forsake(&mut self) -> bool {
        if !self.at_stake() || self.asking() && self.time - self.parting > 0.4 {
            self.parting = f32::NEG_INFINITY;
            return true;
        }
        if !self.asking() { self.parting = self.time }
        self.message = Some((tr("Dyżur trwa i przepadnie bez oceny. Naciśnij jeszcze raz, żeby go przerwać.").into(), ASK));
        false
    }
    pub(super) fn judged(&self) -> bool {
        self.run.as_ref().and_then(|r| r.shift.as_ref()).is_some_and(|s| s.done)
    }

    /// Przyciski ekipy w lewym panelu. `lit`: czy lekcja moze je podswietlic. Zwraca, gdzie sie skonczyly.
    pub(super) fn crew(k: &mut Ink, s: f32, y: f32, shift: &mut Shift, now: f64, lit: bool) -> f32 {
        let (mut y, point) = (y, k.point);
        if !lit { k.point = "" }
        let away = shift.pair.as_ref().is_some_and(|q| q.sent != q.here);
        if let Some((q, part)) = shift.pair.as_ref().zip(shift.mending()) {
            let r = [14.0 * s, y, 272.0 * s, 10.0 * s];
            k.p.rect(r[0], r[1] + 6.0 * s, r[2], r[3], 5.0 * s, k.l.edge);
            k.p.rect(r[0], r[1] + 6.0 * s, r[2] * (part as f32).max(0.04), r[3], 5.0 * s, ACCENT);
            let t = match (q.sick == q.here, q.calm) {
                (true, true) => "Naprawa trwa. Nie podnoś mocy tego bloku, dopóki się nie skończy.",
                (true, false) => "Usterka jest znaleziona. Zmniejsz moc tego bloku poniżej 15%, a ekipa ją naprawi. Potrzebuje 4 godzin.",
                (false, true) => "Ekipa naprawia drugi blok.",
                (false, false) => "Usterka jest w drugim bloku. Ekipa czeka tam, aż zmniejszysz jego moc poniżej 15%.",
            };
            k.point = point;
            return k.p.wrap(r[0], y + 42.0 * s, r[2], tr(t), 17.0 * s, if q.calm { k.l.text } else { ACCENT }) + 4.0 * s;
        }
        for to in shift.places() {
            let busy = shift.team.filter(|t| t.0 == to && !away);
            let left = busy.map(|t| (100.0 * (1.0 - (t.1 - now) / CHECK)).clamp(0.0, 100.0));
            let r = [14.0 * s, y, 272.0 * s, 42.0 * s];
            let name = left.map_or(tr(to.name()).to_string(), |p| format!("{} {}%", tr("Sprawdzają:"), num(p, 0)));
            if k.button(r, &name, busy.is_some()) { shift.send(to, now) }
            k.mark(r, tr(to.name()));
            y += 48.0 * s;
        }
        if away && shift.team.is_some() { y = k.p.wrap(14.0 * s, y + 16.0 * s, 272.0 * s, tr("Ekipa sprawdza teraz drugi blok."), 17.0 * s, ACCENT) + 4.0 * s }
        if let Some(v) = shift.stake() { y = k.p.wrap(14.0 * s, y + 16.0 * s, 272.0 * s, &format!("{} {}.", tr("Punkty, które zabierze następna próżna wyprawa:"), num(v, 0)), 17.0 * s, ACCENT) + 4.0 * s }
        k.point = point;
        y
    }

    /// Na telefonie pasek dyzuru ma tez suwak mocy i przycisk ekipy, zeby nie szukac ich w szufladzie. W lekcji prowadzi karta.
    pub(super) fn helm(&self, w: f32, h: f32) -> Option<R> {
        let s = self.scale;
        let on = self.small && self.lesson.is_none() && !self.keeper && self.run.as_ref().and_then(|r| r.shift.as_ref()).is_some_and(|d| !d.done);
        // Lezacy telefon jest niski, wiec wszystko stoi obok siebie.
        let tall = if self.upright { 208.0 } else { 92.0 } * s;
        on.then(|| [10.0 * s, h - 82.0 * s - tall, w - 20.0 * s, tall])
    }
    /// Suwak mocy tego bloku i przycisk ekipy na pasku dyzuru.
    fn steer_duty(&mut self, k: &mut Ink, x: f32, y: f32, wide: f32) {
        let s = self.scale;
        let Some(r) = &mut self.run else { return };
        let Some(d) = &r.shift else { return };
        let p = &mut r.plant;
        let name = if self.twin.is_some() { ["Blok 1: moc zadana", "Blok 2: moc zadana"][self.block] } else { "Moc zadana" };
        let one = 142.0 * s;
        let room = wide - if d.quiet() { 0.0 } else { one + 26.0 * s };
        let mut seize = false;
        if p.auto && p.scram.is_none() {
            let flies = p.pilot.as_ref().is_some_and(|q| q.flies());
            let value = format!("{}{}%", if flies { tr("program: ") } else { "" }, num(p.target * 100.0, 0));
            if let Some(v) = k.slider(20, &mut self.drag, x, y, room, tr(name), &value, p.target as f32) {
                p.target = (v as f64).max(0.05);
                seize = flies;
            }
        } else {
            k.p.wrap(x, y + 12.0 * s, room, tr(if p.scram.is_some() { "reaktor wyłączony" } else { "automat wyłączony" }), 18.0 * s, RED);
        }
        let text = match (d.mending(), d.team) {
            (Some(_), _) => tr("Naprawa").to_string(),
            (_, Some(t)) => format!("{} {}%", tr("Sprawdzają:"), num((100.0 * (1.0 - (t.1 - p.time) / CHECK)).clamp(0.0, 100.0), 0)),
            _ => tr("Wyślij ekipę").into(),
        };
        if !d.quiet() && k.button([x + wide - one, y - 18.0 * s, one, 52.0 * s], &text, d.team.is_some() || d.mending().is_some()) && !self.menu {
            // Lista miejsc jest w szufladzie, prawie na samym dole.
            (self.drawer, self.summoned) = (Some(Side::Left), true);
        }
        if seize { self.seize() }
    }

    /// Pasek pod rysunkiem: ile miasto chce, ile dostaje i co bylo dotad.
    pub(super) fn demand(&mut self, k: &mut Ink, w: f32, h: f32) {
        let helm = self.helm(w, h);
        self.chart(k, w, h, helm);
        // Pod otwarta szuflada suwak jest w niej.
        let Some(b) = helm.filter(|_| self.drawer.is_none()) else { return };
        let s = self.scale;
        if self.upright {
            self.steer_duty(k, b[0] + 18.0 * s, b[1] + 164.0 * s, b[2] - 32.0 * s);
        } else {
            let x = b[0] + b[2] * 0.52;
            self.steer_duty(k, x, b[1] + 38.0 * s, b[0] + b[2] - 14.0 * s - x);
        }
    }
    fn chart(&self, k: &mut Ink, w: f32, h: f32, helm: Option<R>) {
        let s = self.scale;
        let Some(r) = &self.run else { return };
        let Some(d) = &r.shift else { return };
        let p = &r.plant;
        // Na lezacym telefonie wykres konczy sie przed karta lekcji; zaraz po obroceniu karta ma jeszcze stare miejsce.
        let edge = self.lesson.as_ref().filter(|l| !self.upright && l.card[2] > 0.0).map_or(w, |l| l.card[0].max(w * 0.5));
        let (x0, x1, y0, tall) = if self.small { (10.0 * s, edge - 10.0 * s, h - 224.0 * s, 142.0 * s) } else { (324.0 * s, w - 394.0 * s, h - 270.0 * s, 142.0 * s) };
        let (y0, tall) = helm.map_or((y0, tall), |b| (b[1], b[3]));
        k.p.rect(x0, y0, x1 - x0, tall, 10.0 * s, WORK.panel);
        // Na lezacym telefonie obok wykresu jest suwak, a godzina jest na gornym pasku.
        let flat = helm.is_some() && !self.upright;
        let x1 = if flat { x0 + (x1 - x0) * 0.52 - 4.0 * s } else { x1 };
        let (x, side) = (x0 + 18.0 * s, if self.small { 178.0 } else { 250.0 } * s);
        if !flat { k.text(x, y0 + 36.0 * s, &Shift::clock(p.time), 26.0, Bold, LINE); }
        let (first, gap_y) = if flat { (28.0, 24.0) } else { (72.0, 28.0) };
        let want = d.demand(p.time);
        let given = d.given(p);
        let gap = (given - want) / d.full;
        // Po naglej awarii miasto ma prad skads indziej, a tu liczy sie czas do pomocy.
        let help = d.raging().map(|c| (c.at + crate::shift::CRISIS - p.time).max(0.0) / 60.0);
        let far = !d.excused() && gap.abs() > crate::shift::SLACK;
        for (n, (name, v, c)) in [("Miasto chce", want, WANT), (if d.pair.is_some() { "Oba bloki" } else { "Dajesz" }, given, if far { RED } else { LINE })].into_iter().enumerate() {
            let y = y0 + (first + gap_y * n as f32) * s;
            k.text(x, y, tr(name), 17.0, Medium, WORK.sub);
            k.p.right(x + side - 14.0 * s, y, &format!("{} MW", num(v, 0)), 18.0 * s, Bold, c);
        }
        let state = if !far { "W sam raz" } else if gap < 0.0 { "Za mało prądu" } else { "Za dużo prądu" };
        let (state, c) = help.map_or((tr(state).to_string(), if far { RED } else { GREEN }), |m| (format!("{} {} min", tr("Pomoc za"), num(m, 0)), ACCENT));
        let (state, c) = if help.is_none() && d.excused() { (tr("Blok wyłączony").to_string(), ACCENT) } else { (state, c) };
        k.text(x, y0 + (first + 2.0 * gap_y + if flat { 4.0 } else { 0.0 }) * s, &state, 17.0, Bold, c);
        // --- wykres calej doby ---
        let (gx, gw, top, low) = (x + side + 8.0 * s, x1 - 18.0 * s - x - side - 8.0 * s, y0 + if flat { 10.0 } else { 16.0 } * s, y0 + if flat { 62.0 } else { 108.0 } * s);
        let foot = if d.quiet() { 0.0 } else { 0.4 };
        let at = |t: f64, v: f64| [gx + gw * (t / DAY).clamp(0.0, 1.0) as f32, low - (low - top) * ((v - foot) / (1.05 - foot)).clamp(0.0, 1.0) as f32];
        for n in 0..=4 {
            let t = DAY * n as f64 / 4.0;
            let q = at(t, foot);
            k.p.line([q[0], top], [q[0], low], 1.0 * s, WORK.edge);
            let name = Shift::clock(t);
            let wide = k.p.width(&name, 15.0 * s, Regular);
            k.text((q[0] - wide / 2.0).clamp(gx, gx + gw - wide), low + 22.0 * s, &name, 15.0, Regular, WORK.sub);
        }
        for n in 0..24 {
            let (a, b) = (3600.0 * n as f64, 3600.0 * (n + 1) as f64);
            let c = if d.swerve.is_empty() { WANT } else { alpha(WANT, 0.4) };
            k.p.line(at(a, d.forecast(a) / d.full), at(b, d.forecast(b) / d.full), 3.0 * s, c);
        }
        // Czego miasto chcialo naprawde, widac dopiero po fakcie.
        if !d.swerve.is_empty() {
            let mut a = 0.0;
            while a < p.time.min(DAY) {
                let b = (a + 900.0).min(p.time);
                k.p.line(at(a, d.demand(a) / d.full), at(b, d.demand(b) / d.full), 3.0 * s, WANT);
                a += 900.0;
            }
        }
        let step = 300.0;
        for (n, v) in d.trace.windows(2).enumerate() {
            k.p.line(at(n as f64 * step, v[0] as f64), at((n + 1) as f64 * step, v[1] as f64), 2.0 * s, LINE);
        }
        let q = at(p.time, given / d.full);
        k.p.disc(q[0], q[1], 6.0 * s, if far { RED } else { LINE });
    }

    /// Ocena: za co odjeto punkty i co sie naprawde zepsulo.
    pub(super) fn verdict(&mut self, k: &mut Ink, w: f32, h: f32) {
        let s = self.scale;
        let Some(d) = self.run.as_ref().and_then(|r| r.shift.as_ref()).filter(|d| d.done) else { return };
        let score = d.score();
        let f = self.field(w, h);
        // Na lezacym telefonie ocena jest dluzsza niz ekran, wiec przewija sie nad przyciskami.
        let foot = if self.small { 66.0 * s } else { 0.0 };
        let list = [f[0], f[1], f[2], f[3] - foot];
        if self.small && !self.menu { self.pull(k, 3, list, list[3]) }
        let Some(d) = self.run.as_ref().and_then(|r| r.shift.as_ref()) else { return };
        k.p.rect(f[0], f[1], f[2], f[3], 0.0, alpha(INK, 0.72));
        let wide = (720.0 * s).min(f[2] - 20.0 * s);
        let (x0, y0) = (f[0] + (f[2] - wide) / 2.0, f[1] + if self.small { 10.0 * s - self.scroll[3] } else { 150.0 * s });
        let (x, inner) = (x0 + 28.0 * s, wide - 56.0 * s);
        let back = k.p.shapes.len();
        k.p.rect(x0, y0, wide, 100.0, 12.0 * s, WORK.panel);
        let c = if d.wreck.is_some() || score < 60 { RED } else if score < 75 { ACCENT } else { GREEN };
        k.p.frame(x0, y0, wide, 100.0, 12.0 * s, 2.0 * s, c);
        k.text(x, y0 + 52.0 * s, tr(d.verdict()), 32.0, Bold, LINE);
        k.p.right(x + inner, y0 + 56.0 * s, &format!("{score} / 100"), 38.0 * s, Bold, c);
        let mut y = y0 + 100.0 * s;
        if d.wreck.is_none() {
            for (name, value, minus) in d.lines() {
                k.text(x, y, tr(name), 18.5, Regular, LINE);
                k.p.right(x + inner - 110.0 * s, y, &value, 18.5 * s, Medium, WORK.sub);
                let n = minus.round();
                k.p.right(x + inner, y, &if n > 0.0 { format!("−{n}") } else { "0".into() }, 18.5 * s, Bold, if n > 0.0 { RED } else { GREEN });
                y += 32.0 * s;
            }
        } else {
            y = k.p.wrap(x, y, inner, tr("Paliwo się stopiło albo zbiornik pękł. Za taki dyżur nie ma punktów."), 18.5 * s, LINE);
        }
        y += 16.0 * s;
        let end = self.run.as_ref().map_or(0.0, |r| r.plant.time);
        if let Some(c) = d.raging() {
            let when = match c.fixed {
                Some(t) => format!("{} {}, {} {}", tr("Nagła awaria o"), Shift::clock(c.at), tr("naprawiona o"), Shift::clock(t)),
                None => format!("{} {}", tr("Nagła awaria o"), Shift::clock(c.at)),
            };
            k.text(x, y, &when, 19.0, Bold, ACCENT);
            y = k.p.wrap(x, y + 30.0 * s, inner, tr(c.kind.truth()), 18.0 * s, hex(0xC9D5EA));
            if let Some(t) = d.lesson() { y = k.p.wrap(x, y + 4.0 * s, inner, tr(t), 18.0 * s, LINE) }
        } else if let Some((q, n)) = d.stall.as_ref().and_then(|q| Some((q, q.number?))) {
            let when = match q.fixed {
                Some(t) => format!("{} P{n} {} {}, {} {}", tr("Pompa"), tr("zepsuła się o"), Shift::clock(q.at), tr("naprawiona o"), Shift::clock(t)),
                None => format!("{} P{n} {} {}", tr("Pompa"), tr("zepsuła się o"), Shift::clock(q.at)),
            };
            k.text(x, y, &when, 19.0, Bold, ACCENT);
            if let Some(t) = d.spare() { y = k.p.wrap(x, y + 30.0 * s, inner, tr(t), 18.0 * s, LINE) }
        } else if end > d.from {
            let since = d.pair.as_ref().map_or("Usterka od", |q| ["Usterka w bloku 1 od", "Usterka w bloku 2 od"][q.sick]);
            let when = match d.fixed {
                Some(t) => format!("{} {}, {} {}", tr(since), Shift::clock(d.from), tr("naprawiona o"), Shift::clock(t)),
                None => format!("{} {}, {}", tr(since), Shift::clock(d.from), tr(if d.mending().is_some() { "znaleziona, ale nienaprawiona" } else { "nikt jej nie znalazł" })),
            };
            k.text(x, y, &when, 19.0, Bold, ACCENT);
            y = k.p.wrap(x, y + 30.0 * s, inner, tr(d.fault.truth()), 18.0 * s, hex(0xC9D5EA));
            if let Some((to, from, fixed)) = d.also.filter(|o| end > o.1) {
                let when = match fixed {
                    Some(t) => format!("{} {}, {} {}", tr("Druga usterka od"), Shift::clock(from), tr("naprawiona o"), Shift::clock(t)),
                    None => format!("{} {}, {}", tr("Druga usterka od"), Shift::clock(from), tr("nikt jej nie znalazł")),
                };
                k.text(x, y + 8.0 * s, &when, 19.0, Bold, ACCENT);
                y = k.p.wrap(x, y + 38.0 * s, inner, tr(to.truth()), 18.0 * s, hex(0xC9D5EA));
            }
        }
        if d.piloted {
            y = k.p.wrap(x, y + 8.0 * s, inner, &self.credit(), 19.0 * s, ACCENT) + 6.0 * s;
        } else if let Some(t) = self.outcome(score) {
            y = k.p.wrap(x, y + 8.0 * s, inner, &t, 19.0 * s, if score >= crate::order::PASS { GREEN } else { ACCENT }) + 6.0 * s;
        }
        y += 4.0 * s;
        let old = k.l;
        k.l = &WORK;
        let tall = y + if self.small { 0.0 } else { 70.0 * s } - y0;
        if self.small {
            k.p.rect(f[0], list[1] + list[3], f[2], foot, 0.0, WORK.panel);
            y = list[1] + list[3] + 10.0 * s;
        }
        let half = (inner - 14.0 * s) / 2.0;
        let live = !self.menu;
        let leave = k.button([x, y, half, 46.0 * s], tr("Zakończ"), false) && live;
        let again = k.button([x + half + 14.0 * s, y, half, 46.0 * s], tr("Nowy dyżur"), true) && live;
        k.l = old;
        if self.small { self.tall[3] = tall + 20.0 * s }
        for q in &mut k.p.shapes[back..back + 2] { q.ab[3] = y0 + tall }
        if leave {
            self.run = None;
            self.fit = true;
            self.menu = true;
        } else if again {
            self.new_duty();
        }
    }

    /// Co znaczy dyzur, na ktorym sterowal program.
    fn credit(&self) -> String {
        let best = match self.deal() { Some(n) => self.feats().0[n], None => self.best(true).unwrap_or(0) };
        let t = tr(if self.deal().is_some() { "Sterował program, więc to jego wynik. Zlecenia nie zalicza i nie daje premii: do tego poprowadź dyżur bez niego." } else { "Sterował program, więc to jego wynik, a nie twój." });
        format!("{t} {} {best}.", tr("Najlepszy wynik programu:"))
    }

    /// Nagla awaria zwalnia czas: przy 60x minuta na decyzje trwalaby sekunde.
    pub(super) fn alarm(&mut self) {
        let Some(r) = &mut self.run else { return };
        if let Some((news, n, of)) = r.shift.as_mut().and_then(|d| d.stall.as_mut()).and_then(|q| Some((q.news.take()?, q.number?, q.of))) {
            if news == News::Broke { r.speed = 1.0 }
            // W lekcji prowadzi karta.
            if self.lesson.is_some() { return }
            let t = match news {
                News::Broke => "Zepsuła się. Czas zwolnił do 1×. Sprawdź, czy pozostałe pompy wystarczą. Jeśli nie, szybko zmniejsz moc. Potem wyślij ekipę do zepsutej pompy.",
                News::Stopped => "Bez niej reaktor się wyłączył. Miasto kupuje teraz prąd gdzie indziej, a dyżur skończy się za godzinę. Wyślij ekipę do pompy.",
                News::Mended => "Naprawiona. Możesz ją znowu włączyć w panelu Sterowanie.",
            };
            self.message = Some((format!("P{n}, {}. {}", tr(pump_name(of, &r.plant.spec)).to_lowercase(), tr(t)), 20.0));
            return;
        }
        let Some(c) = r.shift.as_mut().and_then(|d| d.crisis.as_mut()).filter(|c| c.alarm) else { return };
        c.alarm = false;
        r.speed = 1.0;
        // W lekcji to samo mowi karta.
        if self.lesson.is_some() { return }
        self.message = Some((tr("Nagła awaria! Czas zwolnił do 1×. Prąd dla miasta już się nie liczy, teraz ratuj rdzeń. Sprawdź, co nie działa i co masz w zapasie.").into(), 20.0));
    }

    /// Zapisuje wynik, gdy dyzur wlasnie sie skonczyl i jest najlepszy.
    pub(super) fn record(&mut self, was: bool) {
        if was || !self.judged() { return }
        self.message = None;
        self.scroll[3] = 0.0;
        self.drawer = None;
        self.rules = false;
        self.breaking = false;
        let Some(d) = self.run.as_ref().and_then(|r| r.shift.as_ref()) else { return };
        let (score, program) = (d.score(), d.piloted);
        if let Some(n) = self.order { return self.settle(n, score, program) }
        if self.best(program).is_none_or(|b| score > b) {
            if let Err(e) = store::write(&self.medals(program), &score.to_string()) { self.say(format!("{} {e}", tr("Nie udało się zapisać:"))) }
        }
    }
}
