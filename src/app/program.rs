//! Strona programu: gotowe programy, wlacznik, kod, blad i to, co wypisal `print`.
//! Kazda zmiana programu przechodzi przez `set_program`, a kod rysuje `code_box`, wiec edytor zastapi tylko to drugie.

use super::*;
use crate::pilot::{board, known, Pilot, Program, READY};
use crate::script::Fault;

/// Tyle ostatnich linii z `print` widac pod kodem.
const SEEN: usize = 8;

impl App {
    /// Lekcje i magiczne zrodlo obywaja sie bez programow.
    pub(super) fn codes(&self) -> bool {
        self.lesson.is_none() && !self.magic()
    }
    /// Otwiera strone programu; to druga karta strony automatyki.
    pub fn coding(&mut self) {
        self.automation(true);
        self.program = self.rules && self.codes();
    }
    /// Przyciski obu kart w lewym panelu.
    pub(super) fn page_buttons(&mut self, k: &mut Ink, y: f32) {
        let s = self.scale;
        let (codes, on) = (self.codes(), self.rules);
        let wide = if codes { 132.0 } else { 272.0 } * s;
        if k.button([14.0 * s, y, wide, 44.0 * s], tr("Automatyka"), on && !self.program) { self.automation(!on || self.program) }
        if codes && k.button([154.0 * s, y, wide, 44.0 * s], tr("Program"), on && self.program) {
            if on && self.program { self.automation(false) } else { self.coding() }
        }
    }

    /// Zapisuje program w projekcie i sadza go za sterami pracujacej elektrowni. Zmienne zaczynaja od nowa.
    pub fn set_program(&mut self, new: Option<Program>) {
        if self.plan.program == new { return }
        if self.run.is_none() { self.mark() }
        self.saved = false;
        self.plan.program = new.clone();
        self.check.program = new;
        self.heard = 0;
        if let Some(r) = &mut self.run { board(&mut r.plant, self.check.program.as_ref()) }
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

    pub(super) fn program_body(&mut self, k: &mut Ink, x0: f32, w: f32) -> f32 {
        let s = self.scale;
        let narrow = w < 1000.0 * s;
        let pad = if narrow { 14.0 } else { 32.0 } * s;
        let (x, wide) = (x0 + pad, w - 2.0 * pad);
        let old = self.plan.program.clone();
        let mut new = old.clone().unwrap_or_else(|| Program { on: false, text: READY[0].text[english() as usize].into() });
        let chosen = known(&new.text);
        let text = chosen.map_or(new.text.clone(), |n| READY[n].text[english() as usize].into());

        // --- naglowek ---
        let mut y = 46.0 * s;
        k.text(x, y, tr("Program"), 30.0, Bold, LINE);
        if k.button([x + wide - 110.0 * s, y - 30.0 * s, 110.0 * s, 42.0 * s], tr("Zamknij"), false) { self.automation(false) }
        if k.button([x + wide - 250.0 * s, y - 30.0 * s, 132.0 * s, 42.0 * s], tr("Automatyka"), false) { self.automation(true) }
        y = k.p.wrap(x, y + 36.0 * s, wide, tr("Program co sekundę czyta wskaźniki i ustawia moc zadaną, tak jak suwak. Reguły automatyki i SCRAM są od niego ważniejsze."), 17.0 * s, hex(0xB9C9E8)) + 8.0 * s;
        let top = y;

        // --- wybor i wlacznik ---
        let list = if narrow { wide } else { (wide * 0.40).min(620.0 * s) };
        let pilot = self.run.as_ref().and_then(|r| r.plant.pilot.as_ref());
        let blind = self.run.as_ref().is_some_and(|r| !r.plant.auto);
        let state = match pilot {
            _ if !new.on => "wyłączony, sterujesz sam",
            None => "ruszy razem z elektrownią",
            Some(q) if !q.flies() => "zatrzymał się na błędzie",
            _ if blind => "automat jest wyłączony, więc nic nie rusza",
            _ => "steruje",
        };
        if k.switch([x, y, list, 56.0 * s], tr("Program steruje mocą"), tr(state), new.on) { new.on = !new.on }
        y += 68.0 * s;
        let mine = chosen.is_none().then_some(("Twój program", "Wczytany razem z projektem."));
        for (n, (name, about)) in READY.iter().map(|r| (r.name, r.about)).chain(mine).enumerate() {
            let on = chosen.unwrap_or(READY.len()) == n;
            // Tlo jest pod tekstem, a jego wysokosc znamy dopiero po zlamaniu linii.
            let back = k.p.shapes.len();
            k.p.rect(x, y, list, 10.0, 8.0 * s, k.l.deep);
            k.p.frame(x, y, list, 10.0, 8.0 * s, if on { 2.5 } else { 1.5 } * s, if on { ACCENT } else { k.l.edge });
            k.text(x + 16.0 * s, y + 27.0 * s, tr(name), 18.5, Bold, if on { ACCENT } else { LINE });
            let end = k.p.wrap(x + 16.0 * s, y + 51.0 * s, list - 32.0 * s, tr(about), 16.0 * s, alpha(LINE, 0.8)) - 8.0 * s;
            for q in &mut k.p.shapes[back..back + 2] { q.ab[3] = end }
            if k.hit([x, y, list, end - y]) && n < READY.len() { new.text = READY[n].text[english() as usize].into() }
            y = end + 10.0 * s;
        }
        if self.run.as_ref().is_some_and(|r| r.shift.is_some()) {
            y = k.p.wrap(x, y + 18.0 * s, list, tr("Wynik dyżuru, na którym sterował program, nie zapisuje się."), 16.0 * s, ACCENT) - 8.0 * s;
        }

        // --- kod i to, co z niego wyszlo ---
        let (cx, cw) = if narrow { (x, wide) } else { (x + list + 32.0 * s, wide - list - 32.0 * s) };
        let mut cy = if narrow { y + 8.0 * s } else { top };
        let fault = match pilot {
            Some(q) => q.fault.clone(),
            None if chosen.is_some() => None,
            None => Pilot::new(&new.text).fault,
        };
        if let Some(f) = &fault {
            let [what, tip] = f.text();
            let back = k.p.shapes.len();
            k.p.rect(cx, cy, cw, 10.0, 8.0 * s, alpha(RED, 0.18));
            k.p.frame(cx, cy, cw, 10.0, 8.0 * s, 1.5 * s, RED);
            let end = k.p.wrap(cx + 16.0 * s, cy + 28.0 * s, cw - 32.0 * s, &format!("{} {}: {what}", tr("Linia"), f.line), 18.5 * s, LINE);
            let end = k.p.wrap(cx + 16.0 * s, end, cw - 32.0 * s, &tip, 16.5 * s, alpha(LINE, 0.8)) - 8.0 * s;
            for q in &mut k.p.shapes[back..back + 2] { q.ab[3] = end }
            cy = end + 12.0 * s;
        }
        let view = [self.scroll[3], self.scroll[3] + self.high];
        cy = code_box(k, &text, fault.as_ref(), [cx, cy, cw], view) + 30.0 * s;
        k.text(cx, cy, tr("Co wypisał print"), 17.5, Medium, hex(0xB9C9E8));
        let lines = pilot.map_or(&[][..], |q| q.lines());
        if lines.is_empty() { cy = k.p.wrap(cx, cy + 28.0 * s, cw, tr("Na razie nic."), 16.5 * s, alpha(LINE, 0.6)) }
        for t in &lines[lines.len().saturating_sub(SEEN)..] { cy = k.p.wrap(cx, cy + 28.0 * s, cw, t, 16.5 * s, LINE) - 23.0 * s }
        if new != old.clone().unwrap_or_default() && (old.is_some() || new.on || known(&new.text) != Some(0)) { self.set_program(Some(new)) }
        y.max(cy + 24.0 * s)
    }
}

/// Kod do czytania z numerami linii. Zwraca, gdzie sie konczy. `view` to widoczna czesc strony.
fn code_box(k: &mut Ink, text: &str, fault: Option<&Fault>, [x, y, w]: [f32; 3], view: [f32; 2]) -> f32 {
    let s = k.s;
    let (row, left) = (24.0 * s, 44.0 * s);
    let lines: Vec<&str> = text.lines().collect();
    // Spacja w tej czcionce jest za waska na kod: wciecie jest rysowane osobno, a odstepy sa podwojne.
    let loose = |t: &str| t.trim().replace(' ', "  ");
    let indent = |t: &str, px: f32| (t.len() - t.trim_start().len()) as f32 * 0.5 * px;
    let free = w - left - 14.0 * s;
    let long = lines.iter().map(|t| indent(t, 17.0 * s) + k.p.width(&loose(t), 17.0 * s, Regular)).fold(1.0, f32::max);
    // Za dlugie linie maleja, a bardzo dlugie sa uciete.
    let px = (17.0 * s * (free / long).clamp(0.7, 1.0)).floor().max(8.0);
    let end = y + lines.len() as f32 * row + 20.0 * s;
    k.p.rect(x, y, w, end - y, 8.0 * s, k.l.deep);
    for (n, t) in lines.iter().enumerate() {
        let ly = y + 10.0 * s + n as f32 * row;
        if ly + row < view[0] || ly > view[1] { continue }
        let bad = fault.is_some_and(|f| f.line as usize == n + 1);
        if bad { k.p.rect(x, ly, w, row, 0.0, alpha(RED, 0.35)) }
        let base = ly + 17.5 * s;
        k.p.right(x + left - 14.0 * s, base, &(n + 1).to_string(), 14.0 * s, Regular, if bad { LINE } else { alpha(LINE, 0.45) });
        let (from, mut code) = (x + left + indent(t, px), loose(t));
        let room = x + w - 14.0 * s - from;
        if k.p.width(&code, px, Regular) > room {
            while !code.is_empty() && k.p.width(&format!("{code}…"), px, Regular) > room { code.pop(); }
            code.push('…');
        }
        k.p.text(from, base, &code, px, Regular, if code.starts_with('#') { GREEN } else { LINE });
    }
    end
}
