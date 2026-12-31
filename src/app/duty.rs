//! Dyzur na ekranie: pasek zapotrzebowania, wysylanie ekipy i ocena na koncu.

use super::*;
use crate::plant::Ruin;
use crate::shift::{News, Place, Shift, Shock, Turn, CHECK, CRISIS, DAY, WALK};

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
        self.open(Plan { program, ..Plan::ready(Fuel::Bwr) });
        self.post = true;
        self.start();
        let calm = self.best(false).is_none_or(|b| b < crate::order::PASS) || self.run.as_ref().is_some_and(|r| r.plant.pilot.is_some());
        let Some(r) = &mut self.run else { return };
        let d = Shift::new(seed, r.plant.electric);
        // Burza przychodzi dopiero do kogos, kto ma juz za soba zaliczony dyzur, a program jej nie zna.
        r.shift = Some(if calm { d } else { d.stormy(seed, true, &r.plant.spec).sunny(seed, &r.plant.spec).freed(&r.plant) });
        r.speed = 60.0;
        let t = self.terse("Jest 18:00. Suwakiem Moc zadana prowadź prąd za żółtą linią na dole. W ciągu doby coś się zepsuje, a wskaźniki mogą kłamać.", "Prowadź prąd za żółtą linią. Coś się zepsuje, a wskaźniki mogą kłamać.");
        self.message = Some((t.into(), 14.0));
        self.swelter();
        if self.steered() { self.message = Some((tr("Steruje program, więc ten dyżur da wynik jemu, a nie tobie. Chcesz własny wynik? Wyłącz go na stronie Program.").into(), 14.0)) }
        if let Some(m) = self.message.as_mut().filter(|_| waits) { m.0 += &format!(" {}", tr("Twój program jest wyłączony i czeka na stronie Program.")) }
    }
    /// Na telefonie komunikat lezy obok malego rysunku, wiec ma krotsza wersje.
    pub(super) fn terse(&self, long: &'static str, short: &'static str) -> &'static str {
        tr(if self.small { short } else { long })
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
        let exam = self.small && self.lesson.is_none() && !self.keeper && self.examined() && !self.graded();
        // Lezacy telefon jest niski, wiec wszystko stoi obok siebie.
        let hard = self.run.as_ref().and_then(|r| r.shift.as_ref()).is_some_and(|d| d.board());
        let tall = if self.stormy() { if self.upright { 230.0 + town::TOWER } else { 104.0 } } else if self.upright { if hard { 264.0 } else { 208.0 } } else if hard { 104.0 } else { 92.0 } * s;
        (on || exam).then(|| [10.0 * s, h - 82.0 * s - tall, w - 20.0 * s, tall])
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
        let (mut seize, mut flowed) = (false, false);
        if p.auto && p.scram.is_none() {
            let flies = p.pilot.as_ref().is_some_and(|q| q.flies());
            let mut value = format!("{}{}%", if flies { tr("program: ") } else { "" }, num(p.target * 100.0, 0));
            // Na telefonie zamiast nazwy suwaka stoja dwa pola obok siebie; podswietlone jest to, co teraz steruje moca.
            let loose = d.loose && p.streams();
            if loose {
                // Miejsce liczy sie dla 100%, zeby pola nie skakaly razem z liczba.
                let free = |k: &mut Ink, t: &str| room - k.p.width(t, 18.5 * s, Bold) - 4.0 * s;
                let full = free(k, &format!("{} 100%", tr("Moc")));
                let free = if flies { free(k, &value) } else if full >= 186.0 * s { value = format!("{} {value}", tr("Moc")); full } else { free(k, "100%") }.min(226.0 * s);
                let one = (free - 4.0 * s) * 0.36;
                let flow = if p.by_flow && free >= 186.0 * s { format!("{} {}%", tr("Przepływ"), num(p.recirc * 100.0, 0)) } else { tr("Przepływ").into() };
                for (left, wide, name, by) in [(0.0, one, tr("Pręty"), false), (one + 4.0 * s, free - one - 4.0 * s, &flow, true)] {
                    if k.button([x - 6.0 * s + left, y - 27.0 * s, wide, 36.0 * s], name, p.by_flow == by) { (flowed, p.by_flow) = (p.by_flow != by, by) }
                }
            }
            if let Some(v) = k.slider(20, &mut self.drag, x, y, room, if loose { "" } else { tr(name) }, &value, p.target as f32) {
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
        if flowed { self.flowing() }
    }

    /// Pasek pod rysunkiem: ile miasto chce, ile dostaje i co bylo dotad.
    pub(super) fn demand(&mut self, k: &mut Ink, w: f32, h: f32) {
        let helm = self.helm(w, h);
        if self.run.as_ref().and_then(|r| r.shift.as_ref()).is_some_and(|d| d.board()) { return self.board(k, w, h, helm) }
        let storm = self.stormy();
        if storm { self.storm_board(k, w, h, helm) } else { self.town = self.chart(k, w, h, helm) }
        // Pod otwarta szuflada suwak jest w niej.
        let Some(b) = helm.filter(|_| self.drawer.is_none()) else { return };
        let s = self.scale;
        if self.upright {
            self.steer_duty(k, b[0] + 18.0 * s, b[1] + if storm { 184.0 + town::TOWER } else { 164.0 } * s, b[2] - 32.0 * s);
        } else {
            let x = b[0] + b[2] * if storm { 0.64 } else { 0.52 };
            self.steer_duty(k, x, b[1] + 38.0 * s, b[0] + b[2] - 14.0 * s - x);
        }
    }
    /// Tablica naglej awarii w miejscu wykresu: objawy czterech urzadzen i ile moze potrwac naprawa. Klikniecie wysyla ekipe.
    fn board(&mut self, k: &mut Ink, w: f32, h: f32, helm: Option<R>) {
        let s = self.scale;
        let live = !self.menu && self.drawer.is_none();
        let Some(r) = &mut self.run else { return };
        let (Some(d), p) = (&mut r.shift, &r.plant) else { return };
        let [x0, y0, wide, tall] = helm.unwrap_or(if self.small { [10.0 * s, h - 224.0 * s, w - 20.0 * s, 142.0 * s] } else { [324.0 * s, h - 270.0 * s, w - 718.0 * s, 142.0 * s] });
        k.p.rect(x0, y0, wide, tall, 10.0 * s, WORK.panel);
        let Some(c) = d.raging() else { return };
        let help = format!("{} {} min", tr("Pomoc za"), num(((c.at + CRISIS - p.time) / 60.0).max(0.0).ceil(), 0));
        let tower = helm.is_some() && self.upright;
        let flat = helm.is_some() && !self.upright;
        // Obok (na stojacym telefonie u gory) czas do pomocy, a reszta to cztery pola. Na telefonie przycisk szuflady
        // stoi po prawej, bo szuflada wysuwa sie z lewej i to samo dotkniecie trafiloby w jej przelacznik.
        let side = if tower { 0.0 } else if flat { 132.0 } else { 212.0 } * s;
        let top = if tower { 48.0 } else { 0.0 } * s;
        let x = x0 + if flat { wide - side + 8.0 * s } else { 14.0 * s };
        let left = if flat { 0.0 } else { side };
        if tower {
            k.name(x, y0 + 32.0 * s, &help, 19.0, wide - 160.0 * s, ACCENT);
        } else if flat {
            k.name(x, y0 + 30.0 * s, &help, 17.0, side - 18.0 * s, ACCENT);
        } else {
            k.text(x, y0 + 36.0 * s, &Shift::clock(p.time), 26.0, Bold, LINE);
            k.name(x, y0 + 66.0 * s, &help, 19.0, side - 18.0 * s, ACCENT);
            k.p.wrap(x, y0 + 94.0 * s, side - 18.0 * s, tr("Ekipa jest jedna. Kliknij, dokąd ma iść."), 16.0 * s, WORK.sub);
        }
        if helm.is_some() {
            // Zawory i wozy sa w szufladzie.
            let b = if tower { [x0 + wide - 142.0 * s, y0 + 7.0 * s, 134.0 * s, 38.0 * s] } else { [x, y0 + 46.0 * s, side - 22.0 * s, 48.0 * s] };
            if k.button(b, tr("Ratunek"), false) && live { (self.drawer, self.summoned) = (Some(Side::Left), true) }
        }
        let (cols, rows) = if tower { (1, 4) } else { (2, 2) };
        let gap = 6.0 * s;
        let one = [(wide - side - gap) / cols as f32 - gap, (tall - top - if tower { 0.0 } else { gap }) / rows as f32 - gap];
        let mut go = None;
        for (n, at) in d.places().into_iter().enumerate() {
            let r = [x0 + left + gap + (n % cols) as f32 * (one[0] + gap), y0 + top + if tower { 0.0 } else { gap } + (n / cols) as f32 * (one[1] + gap), one[0], one[1]];
            let busy = d.team.is_some_and(|t| t.0 == at);
            let fixed = c.jobs.iter().any(|j| j.place == at && j.fixed.is_some());
            k.p.rect(r[0], r[1], r[2], r[3], 7.0 * s, if k.over(r) && !busy { WORK.edge } else { WORK.deep });
            k.p.frame(r[0], r[1], r[2], r[3], 7.0 * s, if busy { 2.5 } else { 1.5 } * s, if busy { ACCENT } else { WORK.edge });
            let [lo, hi] = c.span(at, busy, p.time);
            let range = format!("{}–{} min", num(lo.ceil(), 0), num(hi.ceil().max(1.0), 0));
            let (t, col) = if fixed { (tr("naprawione").to_string(), GREEN) }
                else if busy && c.away(p.time) < WALK / 60.0 { (format!("{}, {range}", tr("ekipa w drodze")), ACCENT) }
                else if busy { (format!("{} {range}", tr("jeszcze")), ACCENT) }
                else { (format!("{} {range}", tr("naprawa")), WORK.sub) };
            let line = if one[1] > 52.0 * s { [25.0, 47.0] } else { [17.0, 35.5] };
            let (pad, small) = (10.0 * s, 15.0 * s);
            let long = k.p.width(&t, small, Medium);
            k.p.text(r[0] + r[2] - pad - long, r[1] + line[0] * s, &t, small, Medium, col);
            k.name(r[0] + pad, r[1] + line[0] * s, tr(at.name()), 17.0, r[2] - long - 3.0 * pad, LINE);
            k.name(r[0] + pad, r[1] + line[1] * s, &c.sign(at, p), 15.0, r[2] - 2.0 * pad, WORK.sub);
            if live && !fixed && k.hit(r) { go = Some(at) }
        }
        if let Some(at) = go { d.send(at, p.time) }
    }
    /// Czy prad zgadza sie z tym, czego chce miasto, albo ile zostalo do pomocy. I czy to dobrze (0), czy trzeba uwazac (1), czy jest zle (2).
    pub(super) fn balance(d: &Shift, p: &Plant) -> (String, u8) {
        // Po naglej awarii miasto ma prad skads indziej, a tu liczy sie czas do pomocy.
        if let Some(c) = d.raging() { return (format!("{} {} min", tr("Pomoc za"), num((c.at + CRISIS - p.time).max(0.0) / 60.0, 0)), 1) }
        if d.excused() { return (tr("Blok wyłączony").into(), 1) }
        let gap = (d.given(p) - d.demand(p.time)) / d.full;
        let far = gap.abs() > crate::shift::SLACK;
        (tr(if !far { "W sam raz" } else if gap < 0.0 { "Za mało prądu" } else { "Za dużo prądu" }).into(), if far { 2 } else { 0 })
    }
    /// Pasek spaceru po elektrowni w 3D. Gdy nie liczy sie prad dla miasta, nie ma czego porownywac, a tablica burzy zostaje w grze.
    pub(super) fn abroad(&self) -> Option<serde_json::Value> {
        let r = self.run.as_ref()?;
        let (d, p) = (r.shift.as_ref()?, &r.plant);
        let (say, tone) = match d.storm.as_ref().filter(|q| q.board()) {
            Some(q) if q.phase == crate::storm::Phase::Told => (format!("{} {} min", tr("Burza za"), num(((q.at - p.time) / 60.0).max(0.0).ceil(), 0)), 1),
            Some(_) => (tr("Burza zerwała linie").to_string(), 1),
            None => Self::balance(d, p),
        };
        Some(serde_json::json!({ "want": (!d.excused()).then(|| d.demand(p.time).round()), "given": d.given(p).round(), "both": d.pair.is_some(), "say": say, "tone": tone, "done": d.done }))
    }
    /// Wykres doby. Gdy blok zgasl w burzy, stoi zamiast niego ciemne miasto: zwraca, gdzie.
    fn chart(&self, k: &mut Ink, w: f32, h: f32, helm: Option<R>) -> Option<R> {
        let s = self.scale;
        let r = self.run.as_ref()?;
        let d = r.shift.as_ref()?;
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
        let (state, tone) = Self::balance(d, p);
        let far = tone == 2;
        for (n, (name, v, c)) in [("Miasto chce", want, WANT), (if d.pair.is_some() { "Oba bloki" } else { "Dajesz" }, given, if far { RED } else { LINE })].into_iter().enumerate() {
            let y = y0 + (first + gap_y * n as f32) * s;
            k.text(x, y, tr(name), 17.0, Medium, WORK.sub);
            k.p.right(x + side - 14.0 * s, y, &format!("{} MW", num(v, 0)), 18.0 * s, Bold, c);
        }
        let c = [GREEN, ACCENT, RED][tone as usize];
        k.text(x, y0 + (first + 2.0 * gap_y + if flat { 4.0 } else { 0.0 }) * s, &state, 17.0, Bold, c);
        if d.heat.is_some() { k.p.right(x + side - 14.0 * s, y0 + (first + 2.0 * gap_y + if flat { 4.0 } else { 0.0 }) * s, &format!("{} °C", num(p.outdoor, 0)), 17.0 * s, Bold, if p.outdoor > 28.0 { ACCENT } else { WORK.sub }) }
        // --- wykres calej doby ---
        let (gx, gw, top, low) = (x + side + 8.0 * s, x1 - 18.0 * s - x - side - 8.0 * s, y0 + if flat { 10.0 } else { 16.0 } * s, y0 + if flat { 62.0 } else { 108.0 } * s);
        if d.storm.as_ref().is_some_and(|q| q.phase == crate::storm::Phase::Lost) {
            let r = [gx, top, gw.min(760.0 * s), low + 26.0 * s - top];
            town::Town::of(d, p).draw(k.p, s, r);
            return Some(r);
        }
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
        None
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
                k.p.right(x + inner, y, &if n > 0.0 { format!("−{n}") } else if n < 0.0 { format!("+{}", -n) } else { "0".into() }, 18.5 * s, Bold, if n > 0.0 { RED } else { GREEN });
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
            if !c.jobs.is_empty() {
                // Co bylo zepsute, wychodzi na jaw dopiero teraz.
                let all: Vec<String> = c.jobs.iter().map(|j| match j.fixed {
                    Some(t) => format!("{} ({} {})", tr(j.place.name()), tr("naprawa"), Shift::clock(t)),
                    None => tr(j.place.name()).to_string(),
                }).collect();
                y = k.p.wrap(x, y + 30.0 * s, inner, &format!("{} {}.", tr(c.kind.start()), all.join(", ")), 18.0 * s, hex(0xC9D5EA));
                for t in d.debrief() { y = k.p.wrap(x, y + 4.0 * s, inner, &t, 18.0 * s, LINE) }
            } else {
            y = k.p.wrap(x, y + 30.0 * s, inner, tr(c.kind.truth()), 18.0 * s, hex(0xC9D5EA));
            if let Some(t) = d.lesson() { y = k.p.wrap(x, y + 4.0 * s, inner, tr(t), 18.0 * s, LINE) }
            }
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
        if let Some(q) = d.storm.as_ref().filter(|q| end > q.at) {
            k.text(x, y, &format!("{} {}", tr("Burza zerwała linie o"), Shift::clock(q.at)), 19.0, Bold, ACCENT);
            y = k.p.wrap(x, y + 30.0 * s, inner, tr(q.truth()), 18.0 * s, hex(0xC9D5EA));
            if let Some(t) = q.lesson() { y = k.p.wrap(x, y + 4.0 * s, inner, tr(t), 18.0 * s, LINE) }
        }
        if let Some(q) = &d.heat {
            k.text(x, y + 8.0 * s, &format!("{} {} °C", tr("Upał, po południu"), num(q.peak, 0)), 19.0, Bold, ACCENT);
            y = k.p.wrap(x, y + 38.0 * s, inner, tr("Woda z chłodni nie może być zimniejsza niż powietrze, więc w upale próżnia jest gorsza i ta sama para daje mniej prądu. Zapas na takie dni daje większa chłodnia."), 18.0 * s, hex(0xC9D5EA));
        }
        if let Some((how, _)) = self.run.as_ref().and_then(|r| r.plant.wet.ruin) {
            let t = match how {
                Ruin::Water => "Woda z podgrzewacza połamała łopatki i zgięła wał. Nowej turbiny nie będzie przez wiele miesięcy.",
                Ruin::Speed => "Zniknęło obciążenie, a zawory szybkie się nie zamknęły. Para rozpędziła turbinę o połowę ponad normę i wirnik się rozerwał. Tak było w Salem w USA w 1991 roku.",
                Ruin::Blade => "Starta łopatka urwała się i przebiła kadłub, a w generatorze zapalił się wodór. Tak było w Narorze w Indiach w 1993 roku.",
            };
            y = k.p.wrap(x, y + 8.0 * s, inner, tr(t), 18.0 * s, LINE);
        }
        let piloted = d.piloted;
        if piloted {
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
        let model = self.deal().filter(|_| score >= crate::order::PASS && !piloted && self.solid);
        let redo = self.eve.is_some() && self.run.as_ref().and_then(|r| r.shift.as_ref()).and_then(|d| d.storm.as_ref()).is_some_and(|q| q.phase == crate::storm::Phase::Lost);
        let many = if model.is_some() || redo { 3.0 } else { 2.0 };
        let part = (inner + 14.0 * s) / many;
        let place = |n: f32| [x + n * part, y, part - 14.0 * s, 46.0 * s];
        let live = !self.menu;
        let leave = k.button(place(0.0), tr("Zakończ"), false) && live;
        let show = model.filter(|_| k.button(place(1.0), tr("Zobacz w 3D"), false) && live);
        let again = k.button(place(if redo { 1.0 } else { many - 1.0 }), tr("Nowy dyżur"), !redo) && live;
        let relive = redo && k.button(place(2.0), tr("Powtórz burzę"), true) && live;
        k.l = old;
        if self.small { self.tall[3] = tall + 20.0 * s }
        for q in &mut k.p.shapes[back..back + 2] { q.ab[3] = y0 + tall }
        if leave {
            self.run = None;
            self.fit = true;
            self.menu = true;
        } else if relive {
            self.relive();
        } else if again {
            self.new_duty();
        } else if let Some(n) = show {
            self.show_model(n);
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
        if self.weather() { return }
        let Some(r) = &mut self.run else { return };
        if let Some((news, n, of)) = r.shift.as_mut().and_then(|d| d.stall.as_mut()).and_then(|q| Some((q.news.take()?, q.number?, q.of))) {
            if news == News::Broke { r.speed = 1.0 }
            // W lekcji prowadzi karta.
            if self.lesson.is_some() { return }
            let t = match news {
                News::Broke => "Zepsuła się. Czas zwolnił do 1×. Sprawdź, czy pozostałe pompy wystarczą. Jeśli nie, szybko zmniejsz moc. Potem wyślij ekipę do zepsutej pompy.",
                News::Stopped => "Bez niej reaktor się wyłączył. Miasto kupuje teraz prąd gdzie indziej, a dyżur skończy się za godzinę. Wyślij ekipę do pompy.",
                News::Mended if of == Circle::Recirc && r.plant.spec.gas.is_some() => if r.plant.auto { "Naprawiona. Możesz ją znowu włączyć w panelu Sterowanie. Stygnące kule same przyspieszą reakcję, więc automat wróci do zadanej mocy powoli: po 10% na 10 minut." } else { "Naprawiona. Możesz ją znowu włączyć w panelu Sterowanie. Stygnące kule same przyspieszą reakcję, więc pręty wysuwaj powoli i zacznij od małej mocy." },
                News::Mended => "Naprawiona. Możesz ją znowu włączyć w panelu Sterowanie.",
            };
            self.message = Some((format!("P{n}, {}. {}", tr(pump_name(of, &r.plant.spec)).to_lowercase(), tr(t)), 20.0));
            return;
        }
        if let Some(shock) = r.shift.as_mut().and_then(|d| d.shock.take()) {
            r.speed = r.speed.min(1.0);
            // W lekcji prowadzi karta.
            if self.lesson.is_some() { return }
            let t = match shock {
                Shock::Rough => "Turbina drży coraz mocniej, a czas zwolnił do 1×. Zaraz może się rozpaść. Sprawdź, skąd bierze się w niej woda. Ochroni ją zamknięty zawór upustu, dużo mniejsza moc albo wyłączenie turbiny.",
                Shock::Ruin => "Turbina się rozpadła. Tej doby ten blok nie da już prądu, więc dyżur skończy się za godzinę. Rdzeń jest cały.",
            };
            self.message = Some((tr(t).into(), 20.0));
            return;
        }
        if let Some(left) = r.shift.as_mut().and_then(|d| d.thin.take()) {
            // W lekcji o cisnieniu helu mowi karta.
            if self.lesson.is_some() { return }
            r.speed = r.speed.min(1.0);
            // Naprawa jednego z dwoch blokow wymaga postoju, a chory nie musi byc na ekranie.
            if let Some(sick) = r.shift.as_ref().and_then(|d| d.pair.as_ref()).map(|q| q.sick) {
                let t = self.told(sick, tr("mało helu. Niedługo automat wyłączy ten blok. Wyślij tam ekipę, a gdy miasto zechce mniej prądu, zatrzymaj go do naprawy. Czas zwolnił do 1×."));
                self.message = Some((t, 20.0));
                return;
            }
            let low = r.plant.spec.primary.map_or(0.0, |l| l.low);
            self.message = Some((format!("{} {} {} {} {} {} {}", tr("Ubywa helu. Ciśnienie spadło do"), num(r.plant.pressure(), 1), tr("bar, a poniżej"), num(low, 0), tr("bar automat wyłączy reaktor. Może to nastąpić już za"), num(left, 0), tr("min, a ekipa potrzebuje 20. Czas zwolnił do 1×.")), 20.0));
            return;
        }
        let (pwr, spare) = (r.plant.spec.primary.is_some(), r.plant.backup.spare);
        let cold = pwr && r.plant.hole.is_none() && !r.plant.bypass_auto && r.plant.bypass_set > 0.4;
        if let Some(c) = r.shift.as_mut().filter(|d| d.board()).and_then(|d| d.crisis.as_mut()).filter(|c| !c.alarm) {
            let Some(news) = c.news.take() else { return };
            r.speed = 1.0;
            let both = c.fixed.is_some();
            let (name, t) = match news {
                Turn::Mended(at) => (at.name(), match at {
                    _ if both => "naprawione. Oba urządzenia już działają. Pilnuj wody aż do przyjazdu pomocy.",
                    Place::Diesel | Place::Yard if spare && !r.plant.backup.burnt => "naprawione. Jest prąd, więc rusza drugi wtrysk. Bez chłodzenia wytrzyma ok. 40 minut. Wyślij ekipę do drugiego zepsutego urządzenia.",
                    Place::Diesel | Place::Yard => "naprawione. Jest prąd. Wyślij ekipę do drugiego zepsutego urządzenia.",
                    _ => "naprawione. Wyślij ekipę do drugiego zepsutego urządzenia.",
                }),
                Turn::Empty(at) => (at.name(), "sprawne, ekipa wróciła z niczym. Przeczytaj jeszcze raz objawy pozostałych."),
                Turn::Hot => ("Drugi wtrysk się przegrzewa", if pwr { "Zostało mu ok. 20 minut pracy. Chłodzenie wróci, gdy ekipa naprawi główny wtrysk. Czas zyskasz też, gdy z rury ucieknie mniej wody." } else { "Zostało mu ok. 20 minut pracy. Chłodzenie wróci, gdy ekipa naprawi główny wtrysk. Pomyśl też, kto inny może dolać wodę." }),
                Turn::Burnt => ("Drugi wtrysk stanął", "Jego silnik się spalił i na tym dyżurze już nie ruszy. Teraz wodę musi dać coś innego."),
                Turn::Low if cold => ("Woda odsłania rdzeń", "Paliwo zaczyna się grzać. Rury są całe, ale obejście turbiny za mocno studzi obieg i woda się kurczy. Włącz z powrotem automat obejścia."),
                Turn::Low => ("Woda odsłania rdzeń", if pwr { "Paliwo zaczyna się grzać. Sprawdź, co może obniżyć ciśnienie w obiegu albo dolać wody." } else { "Paliwo zaczyna się grzać. Wozy strażackie wtłoczą wodę tylko przy niskim ciśnieniu, a obniżają je zawory." }),
            };
            self.message = Some((format!("{}: {}", tr(name), tr(t)), 20.0));
            return;
        }
        let hard = r.shift.as_ref().is_some_and(|d| d.board());
        let Some(c) = r.shift.as_mut().and_then(|d| d.crisis.as_mut()).filter(|c| c.alarm) else { return };
        c.alarm = false;
        r.speed = 1.0;
        // W lekcji to samo mowi karta.
        if self.lesson.is_some() { return }
        if hard {
            let t = self.terse("Nagła awaria! Czas zwolnił do 1×, a prąd dla miasta już się nie liczy. Zepsuły się dwa urządzenia, a ekipa jest jedna. Przeczytaj objawy na dole i wybierz, dokąd ją wysłać. Zadbaj też, żeby do końca naprawy starczyło wody w rdzeniu.", "Nagła awaria! Zepsuły się dwa urządzenia, a ekipa jest jedna. Przeczytaj objawy na dole i wybierz, dokąd ma iść.");
            let more = if pwr { "" } else { tr(" Automat zaworów też nie działa, więc otwierasz je tylko ty.") };
            let more = if spare { format!("{more}{}", tr(" Drugi wtrysk pracuje bez chłodzenia, więc wytrzyma tylko ok. 40 minut.")) } else { more.into() };
            self.message = Some((format!("{t}{more}"), 30.0));
            return;
        }
        let t = self.terse("Nagła awaria! Czas zwolnił do 1×. Prąd dla miasta już się nie liczy, teraz ratuj rdzeń. Sprawdź, co nie działa i co masz w zapasie.", "Nagła awaria! Ratuj rdzeń. Sprawdź, co nie działa i co masz w zapasie.");
        self.message = Some((t.into(), 20.0));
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
