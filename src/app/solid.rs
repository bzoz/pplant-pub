//! Widok 3D: strona obok gry, ktora pokazuje ten sam rysunek jako prawdziwa elektrownie. Gra odklada go do pliku i podaje oknu adres.

use super::*;
use crate::vr::DRAWN;

fn address(file: &str) -> String {
    format!("vr/?plik={file}&{}", if english() { "en" } else { "pl" })
}

impl App {
    /// Warsztat z lekcji ma tylko pojedynczy element na niby, a czajnik na magicznym cieple nie jest elektrownia.
    fn viewable(&self) -> bool {
        self.solid && self.plan.bench.is_none() && !self.magic()
    }
    /// Przycisk na duzym ekranie, od `x` do `end`. Gdy brakuje miejsca, ma krotszy napis. Zwraca, gdzie zaczyna sie nastepny.
    pub(super) fn view_button(&mut self, k: &mut Ink, x: f32, end: f32) -> f32 {
        let s = self.scale;
        if !self.viewable() { return x }
        if self.deep.there {
            let wide = self.eye_wide() * s;
            self.eye_switch(k, [x, 17.0 * s, wide, 38.0 * s]);
            return x + wide + 8.0 * s;
        }
        let Some((t, wide)) = [("Widok 3D", 112.0 * s), ("3D", 54.0 * s)].into_iter().find(|b| x + b.1 < end) else { return x };
        if k.button([x, 17.0 * s, wide, 38.0 * s], tr(t), false) { self.view() }
        x + wide + 8.0 * s
    }
    /// Najmniej miejsca na `view_button` razem z odstepem, w jednostkach paska.
    pub(super) fn view_wide(&self) -> f32 {
        if !self.viewable() { 0.0 } else if self.deep.there { self.eye_wide() + 8.0 } else { 62.0 }
    }
    /// Miejsce na przycisk na koncu dolnego paska telefonu.
    pub(super) fn view_slot(&self) -> f32 {
        if !self.viewable() { 0.0 } else if self.deep.there { self.eye_wide() * if self.upright { 0.9 } else { 1.0 } * self.scale } else if self.upright { 46.0 * self.scale } else { 112.0 * self.scale }
    }
    pub(super) fn view_slot_button(&mut self, k: &mut Ink, r: R) {
        if self.viewable() && self.deep.there { return self.eye_switch(k, r) }
        if self.viewable() && k.button(r, tr(if self.upright { "3D" } else { "Widok 3D" }), false) { self.view() }
    }
    /// Czy w grze trwa cos, czego nie bedzie na osobnej stronie: tam elektrownia rusza od nowa.
    fn troubled(&self) -> bool {
        self.run.as_ref().is_some_and(|r| r.plant.scram.is_some() || r.plant.alarms.lit != 0 || !r.plant.whole())
    }
    /// Otwiera to, co jest teraz na rysunku: takze niezapisane, niegotowe i z lekcji.
    pub(super) fn view(&mut self) {
        if self.plan.items.is_empty() { return self.say(tr("Na rysunku nic jeszcze nie ma.")) }
        if self.dimmed() { return }
        match store::write(&self.folder.join(DRAWN), &self.plan.save()) {
            // W trakcie dyzuru druga strona pokazuje te sama pore dnia i mowi, ze sam dyzur zostal w grze. O awarii mowi to samo.
            Ok(()) => self.visit = Some(address(DRAWN) + self.duty_hour().map_or("", |h| ["&dyzur&pora=dzien", "&dyzur&pora=zmierzch", "&dyzur&pora=noc"][h]) + if self.troubled() { "&awaria" } else { "" }),
            Err(e) => self.say(format!("{} {e}", tr("Nie udało się zapisać:"))),
        }
    }
    /// Z listy projektow prosto do srodka: do elektrowni z rysunku, a gdy ta nie jest gotowa, do gotowego BWR.
    fn step_in(&mut self) {
        if self.dimmed() { return }
        let ready = self.viewable() && self.check.ready() && !self.magic();
        let plan = if ready { self.plan.save() } else { Plan::ready(Fuel::Bwr).save() };
        match store::write(&self.folder.join(DRAWN), &plan) {
            Ok(()) => self.visit = Some(address(DRAWN)),
            Err(e) => self.say(format!("{} {e}", tr("Nie udało się zapisać:"))),
        }
    }
    /// Zaproszenie na liscie projektow: bez niego nikt nie wie, ze do elektrowni mozna wejsc.
    pub(super) fn invite(&mut self, k: &mut Ink, r: R) {
        if self.solid && k.button(r, tr("Wejdź do elektrowni w 3D"), false) { self.step_in() }
    }
    /// Przegladarka sie nie otworzyla: adres trafia do schowka, zeby dalo sie go w niej wkleic.
    pub fn unopened(&mut self, address: Option<String>) {
        let t = tr(if address.is_some() { "Nie udało się otworzyć przeglądarki. Wklej w niej adres ze schowka." } else { "Nie udało się uruchomić widoku 3D." });
        (self.message, self.copied) = (Some((t.into(), 10.0)), address);
    }
    pub(super) fn show_model(&mut self, n: usize) {
        if self.dimmed() { return }
        self.visit = Some(address(&ORDERS[n].done_file()));
    }
}
