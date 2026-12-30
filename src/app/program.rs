//! Strona programu: gotowe programy, wlacznik, edytor, blad i to, co wypisal `print`.
//! Pisanie zmienia tylko tekst na biurku (`Desk`) i `own` w projekcie. Steruje `text`, a zmienia go dopiero przycisk.
//! Kazda zmiana programu przechodzi przez `set_program`.

use super::*;
use crate::desk::note;
use crate::lesson::Dry;
use crate::pilot::{board, has, known, Pilot, Program, FIELDS, READY};
use crate::script::{Fault, Slip};
use serde::{Deserialize, Serialize};

/// Tyle ostatnich linii z `print` widac pod kodem.
const SEEN: usize = 8;
/// Wysokosc linii kodu.
const ROW: f32 = 24.0;

impl App {
    /// Magiczne zrodlo, silnik statku i lekcje o czyms innym obywaja sie bez programow.
    pub(super) fn codes(&self) -> bool {
        self.lesson.as_ref().is_none_or(|l| l.course().codes()) && !self.magic() && !self.plan.space()
    }
    /// Otwiera strone programu; to druga karta strony automatyki.
    pub fn coding(&mut self) {
        self.automation(true);
        self.program = self.rules && self.codes();
    }
    /// Przyciski obu kart w lewym panelu.
    pub(super) fn page_buttons(&mut self, k: &mut Ink, y: f32) {
        // Silnik statku ma wlasny automat i zabezpieczenia, wiec nie ma ich gdzie ustawiac.
        if self.plan.space() { return }
        let s = self.scale;
        let (codes, on) = (self.codes(), self.rules);
        let wide = if codes { 132.0 } else { 272.0 } * s;
        if k.button([14.0 * s, y, wide, 44.0 * s], tr("Automatyka"), on && !self.program) { self.automation(!on || self.program) }
        if codes && k.button([154.0 * s, y, wide, 44.0 * s], tr("Program"), on && self.program) {
            if on && self.program { self.automation(false) } else { self.coding() }
        }
    }

    /// Zapisuje program w projekcie. Nowa wersja siada za sterami pracujacej elektrowni, a samo pisanie jej nie rusza.
    pub fn set_program(&mut self, mut new: Option<Program>) {
        // Wlasny tekst, ktory steruje, nie potrzebuje drugiej kopii.
        if let Some(p) = &mut new { p.own = p.own.take().filter(|t| *t != p.text) }
        if self.plan.program == new { return }
        let old = self.script();
        (self.saved, self.stale) = (false, true);
        self.plan.program = new.clone();
        self.check.program = new;
        let new = self.script();
        // Inny tekst z zewnatrz trafia takze na biurko.
        if old.text != new.text && self.desk.text() != new.text { self.desk = Desk::default() }
        if (old.on, old.text) != (new.on, new.text) { self.seat() }
    }
    /// Program siada za sterami z czystymi zmiennymi.
    fn seat(&mut self) {
        self.heard = 0;
        if let Some(r) = &mut self.run { board(&mut r.plant, self.check.program.as_ref()) }
    }
    /// Program z projektu, a gdy go nie ma, pierwszy gotowy.
    fn script(&self) -> Program {
        self.plan.program.clone().unwrap_or_else(|| Program { text: self.ready(0).into(), ..Default::default() })
    }
    /// Gotowy program do reaktora z rysunku, w jezyku gry.
    fn ready(&self, n: usize) -> &'static str {
        READY[n].fit(self.check.spec.as_ref().unwrap_or(&crate::plant::BWR))[english() as usize]
    }
    /// Uruchamia to, co widac w edytorze, z czystymi zmiennymi. Z bledem dalej steruje poprzednia wersja.
    pub fn fly(&mut self) {
        self.unfold();
        if self.desk.fault().is_some() { return self.say(tr("Najpierw popraw błąd w czerwonej linii.")) }
        let (p, text) = (self.script(), self.desk.text().to_string());
        let own = if known(&text).is_some() { p.mine().map(String::from) } else { None };
        let new = Some(Program { on: true, text, own });
        if self.plan.program == new { self.seat() } else { self.set_program(new) }
        if let Some(l) = &mut self.lesson { (l.flights, l.flew) = (l.flights + 1, true) }
    }
    /// Lekcja ocenia skutek, a nie tekst: kazda nowa wersja z edytora i zza sterow jedzie najpierw na sucho.
    pub(super) fn rehearse(&mut self) {
        let e = english() as usize;
        let Some(l) = self.lesson.as_ref().filter(|l| l.course().codes()) else { return };
        // Nieruszony program z lekcji jest w jezyku gry, tak jak gotowe.
        let twin = |t: &str| l.course().steps.iter().filter_map(|s| s.code).find(|c| c[1 - e] == t).map(|c| c[e].to_string());
        let p = self.script();
        if let Some(text) = twin(&p.text).filter(|_| p.own.is_none()) { self.set_program(Some(Program { text, ..p })) }
        self.unfold();
        let Some((l, r)) = self.lesson.as_mut().zip(self.run.as_ref()) else { return };
        let flown = self.check.program.as_ref().filter(|_| r.plant.pilot.as_ref().is_some_and(|q| q.flies())).map_or("", |q| &q.text);
        for (text, dry) in [self.desk.text(), flown].into_iter().zip(&mut l.dry) {
            if dry.text != text { *dry = Dry::new(text, &r.plant) }
        }
    }
    /// Wraca do programu, od ktorego zaczal sie ten kawalek lekcji. Cofnac da sie to jak kazda zmiane.
    fn restore(&mut self) {
        let Some(code) = self.lesson.as_ref().and_then(|l| l.sample()) else { return };
        self.edit_code(|d| {
            d.all();
            d.paste(code[english() as usize]);
        });
    }
    /// Otwiera w edytorze gotowy program albo, bez numeru, wlasny. Dzialajacy tekst od razu zastepuje poprzedni.
    pub fn choose(&mut self, n: Option<usize>) {
        let p = self.script();
        let mine = p.mine().map(String::from);
        let Some(text) = n.map(|n| self.ready(n).to_string()).or(mine.clone()) else { return };
        (self.desk, self.slid, self.ask) = (Desk::new(&text), 0.0, false);
        if self.desk.fault().is_none() { self.set_program(Some(Program { text, own: mine, ..p })) }
    }
    /// Klada na biurko tekst z projektu, jezeli lezy tam cos innego. Gotowy program jest w jezyku gry.
    pub(super) fn unfold(&mut self) {
        let p = self.script();
        let on = known(self.desk.text());
        if on.is_none() && p.mine() != Some(self.desk.text()) {
            (self.desk, self.slid, self.ask) = (Desk::new(if known(&p.text).is_some() { &p.text } else { p.mine().unwrap_or(self.ready(0)) }), 0.0, false);
        }
        if let Some(t) = known(self.desk.text()).map(|n| self.ready(n)).filter(|t| *t != self.desk.text()) { self.desk = Desk::new(t) }
    }
    /// Zmiana tekstu, z klawiatury albo z pola na stronie. Gotowy program staje sie przez nia „Twoim”.
    fn edit_code(&mut self, f: impl FnOnce(&mut Desk)) {
        let was = self.desk.clone();
        f(&mut self.desk);
        if std::mem::take(&mut self.desk.full) { self.say(tr(Slip::TooLong.text()[0])) }
        if self.desk.text() == was.text() { return }
        let mut p = self.script();
        let own = known(self.desk.text()).is_none().then(|| self.desk.text().to_string());
        // Wlasny program jest jeden, wiec zmiana gotowego skasowalaby ten odlozony.
        if self.lesson.is_none() && known(was.text()).is_some() && own.is_some() && p.own.is_some() {
            (self.desk, self.ask) = (was, true);
            return;
        }
        p.own = own;
        self.set_program(Some(p));
        self.hold();
    }
    /// Pisanie trwa, a przy 60x minuta to godzina dyzuru, wiec czas na ten czas staje.
    fn hold(&mut self) {
        if !self.differs() { return }
        if let Some(r) = self.run.as_mut().filter(|r| self.rules && self.program && !r.paused) { (r.paused, self.still) = (true, true) }
    }
    /// Czas rusza dawnym tempem, gdy zmiany juz dzialaja albo strona jest zamknieta. Pauzy gracza to nie dotyczy.
    pub(super) fn resume(&mut self) {
        self.still &= self.run.as_ref().is_some_and(|r| r.paused);
        if !self.still || self.rules && self.program && self.differs() { return }
        self.still = false;
        if let Some(r) = &mut self.run { r.paused = false }
    }
    /// Gracz woli zmieniac gotowy program: wlasny znika.
    pub fn replace(&mut self) {
        let mut p = self.script();
        p.own = None;
        self.ask = false;
        self.set_program(Some(p));
    }
    /// Czy klawiatura pisze program zamiast sterowac gra.
    pub fn writing(&self) -> bool {
        self.noting() || self.focus && self.rules && self.program && !self.menu && self.codes()
    }
    /// Blad do pokazania: ten, na ktorym stanal program, albo ten w pisanym tekscie.
    fn wrong(&self) -> Option<Fault> {
        let q = self.run.as_ref().and_then(|r| r.plant.pilot.as_ref()).filter(|_| !self.differs());
        q.and_then(|q| q.fault.clone()).or(self.desk.fault().cloned())
    }
    /// Czy w edytorze jest cos innego niz to, co steruje. Gotowy program w drugim jezyku i do innego reaktora to dalej ten sam.
    fn differs(&self) -> bool {
        let (p, n) = (self.script(), known(self.desk.text()));
        p.text != self.desk.text() && (n.is_none() || n != known(&p.text))
    }
    pub(super) fn fly_name(&self) -> &'static str {
        let flown = self.run.as_ref().is_some_and(|r| r.plant.pilot.is_some());
        tr(if self.differs() { "Uruchom zmiany" } else if flown { "Uruchom od nowa" } else { "Uruchom program" })
    }
    fn waits(&self) -> String {
        self.halt().unwrap_or_else(|| tr(if self.script().on { "Zmiany jeszcze nie działają. Steruje poprzednia wersja." } else { "Zmiany jeszcze nie działają." }).into())
    }
    fn halt(&self) -> Option<String> {
        self.still.then(|| tr("Czas stoi, gdy piszesz. Uruchom zmiany, a ruszy.").into())
    }
    /// Gracz zlapal za suwak mocy.
    pub(super) fn seize(&mut self) {
        let Some(p) = self.plan.program.clone() else { return };
        self.set_program(Some(Program { on: false, ..p }));
        self.say(tr("Przejmujesz stery, program jest wyłączony. Włączysz go na stronie Program."));
    }
    /// Mowi o bledzie i o nowych liniach z `print`, gdy strona programu jest zamknieta.
    pub(super) fn overhear(&mut self) {
        let Some(q) = self.run.as_mut().and_then(|r| r.plant.pilot.as_mut()) else { return };
        let open = self.rules && self.program;
        if let Some(f) = q.fault.as_ref().filter(|_| !q.told) {
            let [what, tip] = f.text();
            let t = format!("{} {}: {what}. {tip}", tr("Program się zatrzymał. Linia"), f.line);
            q.told = true;
            if !open { self.message = Some((t, 9.0)) }
        } else if open {
            self.heard = q.said();
        } else if q.said() != self.heard && self.message.is_none() {
            self.heard = q.said();
            if let Some(t) = q.lines().last().cloned().filter(|t| !t.is_empty()) { self.say(t) }
        }
    }

    pub(super) fn program_body(&mut self, k: &mut Ink, x0: f32, w: f32, high: f32) -> f32 {
        let s = self.scale;
        let narrow = w < 1000.0 * s;
        let pad = if narrow { 14.0 } else { 32.0 } * s;
        let (x, wide) = (x0 + pad, w - 2.0 * pad);
        self.unfold();
        let p = self.script();
        let chosen = known(self.desk.text());
        if self.lesson.is_some() { return self.lesson_body(k, [x, wide], high) }

        // --- naglowek ---
        let mut y = 46.0 * s;
        k.text(x, y, tr("Program"), 30.0, Bold, LINE);
        if k.button([x + wide - 110.0 * s, y - 30.0 * s, 110.0 * s, 42.0 * s], tr("Zamknij"), false) { self.automation(false) }
        if k.button([x + wide - 250.0 * s, y - 30.0 * s, 132.0 * s, 42.0 * s], tr("Automatyka"), false) { self.automation(true) }
        y = k.p.wrap(x, y + 36.0 * s, wide, tr("Program co sekundę czyta wskaźniki i rusza tym, czym ty: mocą, borem, pompami i ekipą. Reguły automatyki i SCRAM są od niego ważniejsze."), 17.0 * s, hex(0xB9C9E8)) + 8.0 * s;
        let top = y;

        // --- wybor i wlacznik ---
        let list = if narrow { wide } else { (wide * 0.40).min(620.0 * s) };
        self.power_switch(k, [x, y, list, 56.0 * s]);
        y += 68.0 * s;
        let mine = p.mine().map(|_| ("Twój program", "Zostaje w projekcie także wtedy, gdy wybierzesz gotowy."));
        for (n, (name, about)) in READY.iter().map(|r| (r.name, r.about)).chain(mine).enumerate() {
            let on = chosen.unwrap_or(READY.len()) == n;
            // Tlo jest pod tekstem, a jego wysokosc znamy dopiero po zlamaniu linii.
            let back = k.p.shapes.len();
            k.p.rect(x, y, list, 10.0, 8.0 * s, k.l.deep);
            k.p.frame(x, y, list, 10.0, 8.0 * s, if on { 2.5 } else { 1.5 } * s, if on { ACCENT } else { k.l.edge });
            k.text(x + 16.0 * s, y + 27.0 * s, tr(name), 18.5, Bold, if on { ACCENT } else { LINE });
            let end = k.p.wrap(x + 16.0 * s, y + 51.0 * s, list - 32.0 * s, tr(about), 16.0 * s, alpha(LINE, 0.8)) - 8.0 * s;
            for q in &mut k.p.shapes[back..back + 2] { q.ab[3] = end }
            if k.hit([x, y, list, end - y]) && !on { self.choose((n < READY.len()).then_some(n)) }
            y = end + 10.0 * s;
        }
        if let Some(t) = self.whose() { y = k.p.wrap(x, y + 18.0 * s, list, tr(t), 16.0 * s, ACCENT) - 8.0 * s }
        if !narrow { y = self.contest_body(k, [x, y, list]) }

        // --- uruchamianie ---
        let (cx, cw) = if narrow { (x, wide) } else { (x + list + 32.0 * s, wide - list - 32.0 * s) };
        let mut cy = if narrow { y + 8.0 * s } else { top };
        if self.ask {
            let end = k.p.wrap(cx, cy + 20.0 * s, cw, tr(ASK), 17.0 * s, ACCENT) - 6.0 * s;
            let half = ((cw - 10.0 * s) / 2.0).min(240.0 * s);
            if k.button([cx, end, half, 44.0 * s], tr("Zastąp mój"), false) { self.replace() }
            if k.button([cx + half + 10.0 * s, end, half, 44.0 * s], tr("Otwórz mój"), false) { self.choose(None) }
            cy = end + 58.0 * s;
        } else {
            if k.button([cx, cy, 190.0 * s, 44.0 * s], self.fly_name(), self.differs() && self.desk.fault().is_none()) { self.fly() }
            let t = if self.differs() { self.waits() } else { tr(if self.touched { "Stuknij w kod, aby go zmienić." } else { "Kliknij w kod, aby go zmienić." }).into() };
            k.p.wrap(cx + 204.0 * s, cy + if narrow { 14.0 } else { 27.0 } * s, cw - 204.0 * s, &t, 16.0 * s, if self.still { ACCENT } else { hex(0xB9C9E8) });
            // Miejsce na trzy wiersze, zeby kod nie skakal w czasie pisania.
            cy += if narrow { 68.0 } else { 56.0 } * s;
        }

        cy = self.desk_body(k, [cx, cy, cw], high);
        // Na telefonie kod jest wazniejszy, wiec proba stoi pod nim.
        if narrow { cy = self.contest_body(k, [cx, cy + 12.0 * s, cw]) }
        y.max(cy + 24.0 * s)
    }
    /// Czyj bedzie wynik trwajacego dyzuru.
    fn whose(&self) -> Option<&'static str> {
        let d = self.run.as_ref()?.shift.as_ref().filter(|d| !d.quiet() && !d.done)?;
        Some(if d.piloted { "Na tym dyżurze sterował już program, więc wynik będzie jego, a nie twój." }
            else if self.steered() { "Gdy program ruszy sterami albo wezwie ekipę, wynik tego dyżuru będzie jego, a nie twój." }
            else if self.script().on { "Ten program tylko patrzy, więc wynik dyżuru zostaje twój." }
            else { "Dopóki sterujesz sam, wynik dyżuru jest twój." })
    }
    /// Czy na dyzur wchodzi wlaczony program, ktory umie czyms ruszyc; w zleceniu takze ten z drugiego bloku.
    pub(super) fn steered(&self) -> bool {
        [Some(&self.check), self.twin.as_ref().map(|t| &t.check)].into_iter().flatten()
            .any(|c| c.program.as_ref().is_some_and(|p| p.on && Pilot::new(&p.text).steers()))
    }
    /// W lekcji zostaje to, o czym mowi karta: na telefonie jest obok niej malo miejsca, a kod ma byc widac od razu.
    fn lesson_body(&mut self, k: &mut Ink, [x, wide]: [f32; 2], high: f32) -> f32 {
        let s = self.scale;
        let y = 12.0 * s;
        if k.button([x, y, 186.0 * s, 44.0 * s], self.fly_name(), self.differs() && self.desk.fault().is_none()) { self.fly() }
        if k.button([x + 194.0 * s, y, 136.0 * s, 44.0 * s], tr("Kod z lekcji"), false) { self.restore() }
        if k.button([x + wide - 110.0 * s, y, 110.0 * s, 44.0 * s], tr("Zamknij"), false) { self.automation(false) }
        let y = self.desk_body(k, [x, y + 58.0 * s, wide], high) + 8.0 * s;
        self.power_switch(k, [x, y, wide.min(620.0 * s), 56.0 * s]);
        y + 68.0 * s
    }
    fn power_switch(&mut self, k: &mut Ink, r: R) {
        let p = self.script();
        let pilot = self.run.as_ref().and_then(|r| r.plant.pilot.as_ref());
        let blind = self.run.as_ref().is_some_and(|r| !r.plant.auto);
        let state = match pilot {
            _ if !p.on => "wyłączony, sterujesz sam",
            None => "ruszy razem z elektrownią",
            Some(q) if !q.flies() => "zatrzymał się na błędzie",
            _ if blind => "automat jest wyłączony, więc nic nie rusza",
            _ => "steruje",
        };
        if k.switch(r, tr("Program steruje mocą"), tr(state), p.on) {
            if p.on { self.set_program(Some(Program { on: false, ..p })) } else { self.fly() }
        }
    }
    /// Kod i to, co z niego wyszlo. Zwraca, gdzie sie konczy.
    fn desk_body(&mut self, k: &mut Ink, [cx, mut cy, cw]: [f32; 3], high: f32) -> f32 {
        let s = self.scale;
        let start = cy;
        cy = self.code_box(k, [cx, cy, cw], high) + 12.0 * s;
        k.mark([cx, start, cw, cy - 12.0 * s - start], tr("Kod"));
        self.paper = Some(([cx, start, cw, cy - 12.0 * s - start], start + 10.0 * s));
        let turning = self.drag == Drag::Slider(DIAL);
        // Pole tekstowe strony samo mowi, kiedy gracz puscil suwak.
        if !turning && !self.field { self.desk.loose() }
        if let Some(d) = self.desk.dial().filter(|_| self.touched && !self.field && (self.focus || turning)) {
            let r = [cx, cy, cw, 60.0 * s];
            if k.i.click() && k.over(r) { self.focus = true }
            let value = self.desk.text()[d.range.clone()].to_string();
            if let Some(v) = k.slider(DIAL, &mut self.drag, cx + 14.0 * s, cy + 22.0 * s, cw - 28.0 * s, tr("Zmień liczbę"), &value, (d.value / d.high) as f32) {
                self.edit_code(|d| d.turn(v as f64));
            }
            cy += 72.0 * s;
        }
        // Poza lekcja mowi to napis obok przycisku.
        if let Some(t) = self.halt().filter(|_| self.lesson.is_some()) { cy = k.p.wrap(cx, cy + 18.0 * s, cw, &t, 17.0 * s, ACCENT) - 8.0 * s }
        if let Some(f) = self.wrong() {
            let [what, tip] = f.text();
            let back = k.p.shapes.len();
            k.p.rect(cx, cy, cw, 10.0, 8.0 * s, alpha(RED, 0.18));
            k.p.frame(cx, cy, cw, 10.0, 8.0 * s, 1.5 * s, RED);
            let end = k.p.wrap(cx + 16.0 * s, cy + 28.0 * s, cw - 32.0 * s, &format!("{} {}: {what}", tr("Linia"), f.line), 18.5 * s, LINE);
            let end = k.p.wrap(cx + 16.0 * s, end, cw - 32.0 * s, &tip, 16.5 * s, alpha(LINE, 0.8)) - 8.0 * s;
            for q in &mut k.p.shapes[back..back + 2] { q.ab[3] = end }
            cy = end + 12.0 * s;
        }
        cy += 18.0 * s;
        k.text(cx, cy, tr("Co wypisał print"), 17.5, Medium, hex(0xB9C9E8));
        let lines = self.printed();
        if lines.is_empty() { cy = k.p.wrap(cx, cy + 28.0 * s, cw, tr("Na razie nic."), 16.5 * s, alpha(LINE, 0.6)) }
        for t in &lines[lines.len().saturating_sub(SEEN)..] { cy = k.p.wrap(cx, cy + 28.0 * s, cw, t, 16.5 * s, LINE) - 23.0 * s }
        if lines.is_empty() { cy } else { cy + 23.0 * s }
    }
    fn printed(&self) -> &[String] {
        self.run.as_ref().and_then(|r| r.plant.pilot.as_ref()).map_or(&[], |q| q.lines())
    }

    /// Kod z numerami linii, kursorem i zaznaczeniem. Zwraca, gdzie sie konczy; `high` to widoczna wysokosc strony.
    fn code_box(&mut self, k: &mut Ink, [x, y, w]: [f32; 3], high: f32) -> f32 {
        let s = k.s;
        let (row, left) = (ROW * s, 44.0 * s);
        let free = w - left - 14.0 * s;
        let mut px = (17.0 * s).floor().max(8.0);
        if self.field {
            // Pod polem tekstowym strony kod sluzy tylko do czytania, wiec za dlugie linie maleja.
            let long = self.desk.text().lines().map(|t| *steps(k.p, t, px).last().unwrap()).fold(1.0, f32::max);
            px = (px * (free / long).clamp(0.7, 1.0)).floor().max(8.0);
            self.slid = 0.0;
        } else {
            let page = ((high / row) as isize - 2).max(1);
            let spot = [x, y + 10.0 * s, left, row];
            let count = self.desk.text().split('\n').count();
            let area = [x, y, w, count as f32 * row + 20.0 * s];
            let was = (self.desk.at(), self.desk.text().len());
            let mut moved = false;
            if k.hit(area) {
                let to = self.under(k, spot, px);
                self.desk.go(to, k.i.shift && self.focus);
                self.focus = true;
                self.beat = self.time;
                if !k.i.touch { self.drag = Drag::Text }
            } else if self.drag == Drag::Text && k.i.left {
                let to = self.under(k, spot, px);
                if to != self.desk.at() { self.desk.go(to, true) }
                // Za brzegiem strona przewija sie, dopoki przycisk jest wcisniety.
                moved = true;
            }
            if self.focus {
                let i = k.i;
                for q in &i.strokes { self.stroke(k.p, q, page, px) }
                moved |= !i.strokes.is_empty();
            }
            if was != (self.desk.at(), self.desk.text().len()) { self.beat = self.time }
            if moved { self.follow(k.p, y + 10.0 * s, row, free, high, px) }
        }
        let text = self.desk.text().to_string();
        let lines: Vec<&str> = text.split('\n').collect();
        let end = y + lines.len() as f32 * row + 20.0 * s;
        let fault = self.wrong();
        let live = self.focus && !self.field;
        k.p.rect(x, y, w, end - y, 8.0 * s, k.l.deep);
        if live { k.p.frame(x, y, w, end - y, 8.0 * s, 1.5 * s, ACCENT) }
        let (picked, view) = (self.desk.span(), [self.scroll[3], self.scroll[3] + self.high]);
        let (mut from, mut long) = (0, 0.0f32);
        let brink = x + left + free;
        for (n, t) in lines.iter().enumerate() {
            let (start, ly) = (from, y + 10.0 * s + n as f32 * row);
            from += t.len() + 1;
            let step = steps(k.p, t, px);
            long = long.max(*step.last().unwrap());
            if ly + row < view[0] || ly > view[1] { continue }
            let bad = fault.as_ref().filter(|f| f.line as usize == n + 1);
            if bad.is_some() { k.p.rect(x, ly, w, row, 0.0, alpha(RED, 0.35)) }
            let (base, x0) = (ly + 17.5 * s, x + left - self.slid);
            let place = |at: usize| x0 + step[t[..at].chars().count()];
            if !picked.is_empty() && picked.start < from && picked.end > start && !self.field {
                let a = place(picked.start.max(start) - start);
                // Zaznaczony koniec wiersza widac jako kawalek za ostatnia litera.
                let b = if picked.end >= from { place(t.len()) + 0.4 * px } else { place(picked.end - start) };
                let (a, b) = (a.max(x + left - 2.0 * s), b.min(brink));
                if b > a { k.p.rect(a, ly, b - a, row, 0.0, alpha(ACCENT, if live { 0.35 } else { 0.18 })) }
            }
            k.p.right(x + left - 14.0 * s, base, &(n + 1).to_string(), 14.0 * s, Regular, if bad.is_some() { LINE } else { alpha(LINE, 0.45) });
            let first = k.p.shapes.len();
            let green = note(t);
            let mut at = 0;
            for word in t.split_inclusive([' ', '\t']) {
                let code = word.trim_end_matches([' ', '\t']);
                // Komentarz moze sie zaczac w srodku slowa.
                let cut = green.clamp(at, at + code.len()) - at;
                for (from, part, c) in [(at, &code[..cut], LINE), (at + cut, &code[cut..], GREEN)] {
                    if !part.is_empty() { k.p.text(place(from), base, part, px, Regular, c); }
                }
                at += word.len();
            }
            let tail = place(t.len()) + 24.0 * s;
            k.p.crop(first, [x + left - 2.0 * s, ly - row, brink, ly + 2.0 * row]);
            // Blad miesci sie obok linii tylko na szerokim ekranie; w calosci jest pod kodem.
            if let Some(what) = bad.map(|f| f.text()[0].clone()) {
                if k.p.width(&what, 15.0 * s, Regular) < brink - tail { k.p.text(tail, base, &what, 15.0 * s, Regular, alpha(LINE, 0.8)); }
            }
            let caret = self.desk.at();
            if live && caret >= start && caret < from && (self.time - self.beat) % 1.06 < 0.53 {
                let c = place(caret - start);
                if c >= x + left - 2.0 * s && c <= brink { k.p.rect(c.round() - s, ly + 2.0 * s, (2.0 * s).max(1.0), row - 4.0 * s, 0.0, ACCENT) }
            }
        }
        // --- pasek do przewijania w bok ---
        if long > free && !self.field {
            let long = long + 0.5 * px;
            let by = end - 7.0 * s;
            let (part, from) = (free * free / long, x + left);
            if k.i.pressed && k.over([from, by - 7.0 * s, free, 14.0 * s]) { self.drag = Drag::Slider(ALONG) }
            if self.drag == Drag::Slider(ALONG) && k.i.left { self.slid = (k.i.mouse[0] - from - part / 2.0) / free * long }
            self.slid = self.slid.min(long - free).max(0.0);
            k.p.rect(from, by, free, 3.0 * s, 1.5 * s, k.l.edge);
            k.p.rect(from + self.slid / long * free, by, part, 3.0 * s, 1.5 * s, ACCENT);
        } else {
            self.slid = 0.0;
        }
        end
    }
    /// Miejsce w tekscie pod mysza; `spot` to numer pierwszej linii.
    fn under(&self, k: &mut Ink, spot: R, px: f32) -> usize {
        let m = k.i.mouse;
        let n = ((m[1] - spot[1]) / spot[3]).floor();
        if n < 0.0 { return 0 }
        spot_in(k.p, self.desk.text(), n as usize, m[0] - spot[0] - spot[2] + self.slid, px)
    }
    /// Przewija strone i kod tak, zeby bylo widac kursor.
    fn follow(&mut self, p: &mut Paint, y: f32, row: f32, free: f32, high: f32, px: f32) {
        let (n, cx) = whereabouts(p, &self.desk, px);
        let cy = y + n as f32 * row;
        self.scroll[3] = self.scroll[3].max(cy + 2.0 * row - high).min(cy - row).max(0.0);
        self.slid = self.slid.max(cx + 2.0 * px - free).min((cx - 2.0 * px).max(0.0));
    }
    fn stroke(&mut self, p: &mut Paint, q: &Stroke, page: isize, px: f32) {
        let (ctrl, pick) = (q.ctrl, q.shift);
        match q.key {
            Some(Key::Escape) => (self.focus, self.ask) = (false, false),
            Some(Key::S) if ctrl => self.save(),
            Some(Key::A) if ctrl => self.desk.all(),
            Some(c @ (Key::C | Key::X)) if ctrl => {
                if self.desk.picked().is_empty() { return }
                self.copied = Some(self.desk.picked().into());
                if c == Key::X { self.edit_code(Desk::cut) }
            }
            Some(Key::V) if ctrl => self.edit_code(|d| d.paste(&q.text)),
            Some(Key::Z) if ctrl && !pick => self.edit_code(Desk::undo),
            Some(Key::Z | Key::Y) if ctrl => self.edit_code(Desk::redo),
            Some(Key::Enter) => self.edit_code(Desk::enter),
            Some(Key::Tab) => self.edit_code(|d| d.tab(pick)),
            Some(Key::Backspace) => self.edit_code(Desk::backspace),
            Some(Key::Delete) => self.edit_code(Desk::delete),
            Some(Key::Left) => self.desk.left(pick),
            Some(Key::Right) => self.desk.right(pick),
            Some(Key::Home) if ctrl => self.desk.go(0, pick),
            Some(Key::End) if ctrl => self.desk.go(self.desk.text().len(), pick),
            Some(Key::Home) => self.desk.home(pick),
            Some(Key::End) => self.desk.end(pick),
            Some(c @ (Key::Up | Key::Down | Key::PageUp | Key::PageDown)) => {
                let by = match c { Key::Up => -1, Key::Down => 1, Key::PageUp => -page, _ => page };
                let (n, cx) = whereabouts(p, &self.desk, px);
                let (n, cx) = (n as isize + by, self.desk.column.unwrap_or(cx));
                self.desk.go(if n < 0 { 0 } else { spot_in(p, self.desk.text(), n as usize, cx, px) }, pick);
                self.desk.column = Some(cx);
            }
            _ if !ctrl => self.edit_code(|d| d.write(&q.text)),
            _ => {}
        }
    }

    // ---------------------------------------------------------------- pole tekstowe w przegladarce

    /// Wszystko, co pokazuje pole tekstowe strony; brak, gdy strona programu jest zamknieta.
    pub fn sheet(&self) -> Option<Sheet> {
        let (r, first) = self.paper.filter(|_| self.rules && self.program && !self.menu)?;
        let d = self.dpi;
        let low = self.high - if self.small { self.bars().1 } else { 0.0 } - 14.0 * self.scale;
        let fault = self.wrong();
        let note = match &fault {
            _ if self.ask => tr(ASK).to_string(),
            Some(f) => [format!("{} {}: {}. {}", tr("Linia"), f.line, f.text()[0], f.text()[1])].into_iter().chain(self.halt()).collect::<Vec<_>>().join("\n"),
            // Pole na telefonie zaslania karte lekcji, wiec powtarza jej polecenie.
            _ if self.lesson.is_some() => self.lesson.as_ref().and_then(|l| l.step()?.goal.slip(self)).map(|t| tr(t).to_string()).into_iter().chain(self.cue()).chain(self.halt()).chain(self.printed().last().cloned()).collect::<Vec<_>>().join("\n"),
            _ if self.differs() => self.waits(),
            _ => self.printed().last().cloned().unwrap_or_default(),
        };
        let dial = self.desk.dial().map(|d| (self.desk.text()[d.range.clone()].to_string(), d.value / d.high));
        Some(Sheet {
            paper: r.map(|v| v / d),
            room: [r[0], r[1], r[2], (low - r[1]).max(300.0 * self.scale)].map(|v| v / d),
            top: first / d,
            row: ROW * self.scale / d,
            whole: self.small,
            text: self.desk.text().into(),
            marks: self.desk.marks(),
            line: fault.as_ref().map_or(0, |f| f.line),
            note,
            ask: self.ask,
            flights: self.lesson.as_ref().map_or(0, |l| l.flights),
            dial,
            bits: self.bits().iter().map(|t| t.replace("|:", "").replace('|', "").trim().to_string()).collect(),
            names: ["Gotowe", "Zastąp mój", "Otwórz mój"].map(tr).into_iter().chain([self.fly_name()]).collect(),
        })
    }
    /// Co powiedzialo pole tekstowe strony. Falsz, gdy nic.
    pub fn hear(&mut self, said: &str) -> bool {
        let Ok(q) = serde_json::from_str::<Said>(said) else { return false };
        if self.sheet().is_none() { return false }
        self.edit_code(|d| d.sync(&q.text, q.marks, q.enter));
        if let Some(v) = q.dial { self.edit_code(|d| d.turn(v)) }
        match q.act.as_str() {
            "" => {}
            "fly" => self.fly(),
            "replace" => self.replace(),
            "mine" => self.choose(None),
            "undo" => self.edit_code(Desk::undo),
            "redo" => self.edit_code(Desk::redo),
            "in" => self.edit_code(|d| d.tab(false)),
            "out" => self.edit_code(|d| d.tab(true)),
            "loose" => self.desk.loose(),
            "save" => self.save(),
            n => if let Some(t) = n.parse().ok().and_then(|n: usize| self.bits().into_iter().nth(n)) { self.edit_code(|d| d.insert(&t)) },
        }
        true
    }
    /// Kawalki kodu nad klawiatura telefonu; `|` to miejsce na kursor. Wskaznikow, ktorych ten reaktor nie ma, nie proponuje.
    fn bits(&self) -> Vec<String> {
        let name = |n: usize| format!("e.{}", FIELDS[n].names[english() as usize]);
        let set = format!("{} = ", name(0));
        let there = (0..FIELDS.len()).filter(|&n| self.run.as_ref().is_none_or(|r| has(&r.plant, n)));
        // Na dyzurze takze miejsca, do ktorych mozna wyslac ekipe.
        let places = self.run.as_ref().and_then(|r| r.shift.as_ref()).filter(|d| !d.quiet()).into_iter().flat_map(|d| d.places().into_iter().map(|to| format!("\"{}\"", tr(to.name()))));
        ["if |:", "else:", "print(|)", " = ", " < ", " > "].into_iter().map(String::from).chain([set]).chain(there.map(name)).chain(places).collect()
    }
}

const ASK: &str = "Masz już swój program. Zmiana tego gotowego go zastąpi.";
/// Numery suwakow: liczba w kodzie i przewijanie w bok.
const DIAL: u32 = 40;
const ALONG: u32 = 41;

/// Stan pola tekstowego strony [punkty strony].
#[derive(Serialize, Debug)]
pub struct Sheet {
    /// Gdzie widac kod i ile miejsca moze zajac pole.
    pub paper: R,
    pub room: R,
    /// Gdzie zaczyna sie pierwsza linia i jak wysokie sa linie.
    pub top: f32,
    pub row: f32,
    /// Maly ekran: pole zajmuje caly.
    pub whole: bool,
    pub text: String,
    pub marks: [usize; 2],
    pub line: u32,
    pub note: String,
    pub ask: bool,
    /// Ile razy gracz uruchomil program w tej lekcji: na telefonie pole zamyka sie wtedy i widac karte.
    pub flights: u32,
    /// Liczba przy kursorze i polozenie jej suwaka.
    pub dial: Option<(String, f64)>,
    pub bits: Vec<String>,
    pub names: Vec<&'static str>,
}
/// Co zrobil gracz w polu tekstowym: tekst, zaznaczenie, miejsce nowej linii, suwak i przycisk.
#[derive(Deserialize)]
struct Said {
    text: String,
    marks: [usize; 2],
    enter: Option<usize>,
    dial: Option<f64>,
    #[serde(default)]
    act: String,
}

/// Polozenie kazdego znaku w wierszu. Spacja w tej czcionce jest za waska na kod, wiec ma pol wysokosci litery.
fn steps(p: &mut Paint, line: &str, px: f32) -> Vec<f32> {
    let mut at = 0.0;
    let mut v = vec![0.0];
    for c in line.chars() {
        at += match c { ' ' => 0.5 * px, '\t' => 2.0 * px, c => p.width(c.encode_utf8(&mut [0; 4]), px, Regular) };
        v.push(at);
    }
    v
}
/// Miejsce w tekscie [bajty] w tej linii i najblizej tego polozenia.
fn spot_in(p: &mut Paint, text: &str, row: usize, x: f32, px: f32) -> usize {
    let Some(line) = text.split('\n').nth(row) else { return text.len() };
    let start = line.as_ptr() as usize - text.as_ptr() as usize;
    let step = steps(p, line, px);
    let n = step.windows(2).take_while(|w| (w[0] + w[1]) / 2.0 < x).count();
    start + line.char_indices().nth(n).map_or(line.len(), |c| c.0)
}
/// Linia i polozenie kursora.
fn whereabouts(p: &mut Paint, d: &Desk, px: f32) -> (usize, f32) {
    let before = &d.text()[..d.at()];
    let line = before.rsplit('\n').next().unwrap_or("");
    (before.matches('\n').count(), *steps(p, line, px).last().unwrap())
}
