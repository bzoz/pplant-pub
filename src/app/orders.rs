//! Zlecenia na ekranie: karty w menu, odbior w projekcie i dyzur na wlasnej elektrowni.

use super::*;
use crate::order::{begin, Book, PASS};
use crate::shift::{Place, Shift};
use crate::trial::Trial;

impl App {
    fn ledger(&self) -> std::path::PathBuf {
        self.folder.join("zlecenia.txt")
    }
    pub fn deals(&self) -> Book {
        Book::load(&store::read(&self.ledger()).unwrap_or_default())
    }
    /// Projekt zlecenia ma wlasny plik, zeby nie mieszal sie z projektami gracza.
    fn sheet_of(&self, n: usize) -> std::path::PathBuf {
        self.folder.join(format!("zlecenie-{}.txt", n + 1))
    }
    /// Trwajace zlecenie. To z lekcji jest na niby, wiec niczego nie zapisuje.
    fn deal(&self) -> Option<usize> {
        self.order.filter(|_| self.lesson.is_none())
    }
    /// Czemu miasto nie zacznie nawet odbioru.
    pub fn refusal(&self) -> Option<&'static str> {
        if !self.check.ready() { return Some("Projekt jest niepełny") }
        if !self.check.spec.is_some_and(|s| s.contained) { return Some("Miasto wymaga szczelnej obudowy wokół całego zbiornika.") }
        self.plan.first(Kind::Core).is_some_and(|c| c.fuel != Fuel::Bwr).then_some("To zlecenie jest na reaktor BWR.")
    }
    /// Zapisuje projekt trwajacego zlecenia.
    pub(super) fn put_by(&self) {
        let Some(n) = self.deal() else { return };
        let _ = store::write(&self.sheet_of(n), &self.plan.save());
    }
    /// Otwiera zlecenie tam, gdzie gracz skonczyl.
    pub fn take(&mut self, n: usize) {
        // Najpierw stary projekt, bo to moze byc to samo zlecenie.
        self.put_by();
        let old = store::read(&self.sheet_of(n)).and_then(|t| Plan::load(&t).ok()).filter(|p| p.first(Kind::Core).is_some());
        self.open(old.unwrap_or_else(|| begin(n)));
        self.order = Some(n);
        self.tool = Tool::Select;
        self.real = false;
        self.message = Some((tr("Zaprojektuj elektrownię o zamówionej mocy i zmieść się w cenie. Gdy będzie gotowa, naciśnij Odbiór.").into(), 14.0));
    }
    /// Od nowa z gotowca. Cofnij przywraca poprzedni rysunek.
    pub(super) fn restart(&mut self, n: usize) {
        self.mark();
        self.plan = Plan { name: self.plan.name.clone(), ..begin(n) };
        (self.chosen, self.trace, self.fit) = (None, None, true);
        self.changed();
        self.put_by();
        // Gotowiec ma znowu dawne rozmiary, wiec lekcja prowadzi przez nie od poczatku.
        let first = self.lesson.as_ref().and_then(|l| Some((l.n, l.at, l.course().steps.iter().position(|s| s.goal.build())?)));
        if let Some((n, was, at)) = first.filter(|f| f.2 < f.1 && f.1 < COURSES[f.0].steps.len()) {
            self.advance(n, was, at);
            if let Some(l) = &mut self.lesson { l.far = 0 }
        }
    }
    /// Co kosztuje projekt i ile wolno wydac: w zleceniu liczy sie wszystko, poza nim same zabezpieczenia.
    pub fn bill(&self) -> (f64, f64) {
        match self.order {
            Some(n) => (crate::order::cost(&self.plan), self.deals().budget(n)),
            None => (crate::trial::cost(&self.plan), crate::trial::BUDGET),
        }
    }
    pub(super) fn exams(&self) -> Vec<Trial> {
        match self.order {
            Some(n) => Trial::some(&self.check, ORDERS[n].cases, ORDERS[n].mw),
            None => Trial::all(&self.check),
        }
    }
    /// Dyzur we wlasnej elektrowni: miasto chce tyle, ile zamowilo.
    pub fn order_duty(&mut self, seed: u64) {
        let Some(n) = self.order else { return };
        self.trials = None;
        self.start();
        let bypass = self.check.bypass;
        let Some(r) = &mut self.run else { return };
        let mut d = Shift::new(seed, ORDERS[n].mw);
        // Nie moze przeciekac zawor, ktorego nie ma.
        if d.fault == Place::Bypass && !bypass { d.fault = Place::Gauge }
        r.plant.target = (d.full / r.plant.electric.max(1.0)).clamp(0.05, 1.0);
        r.shift = Some(d);
        r.speed = 60.0;
        // W lekcji to samo mowi karta.
        if self.lesson.is_some() { return }
        self.message = Some((tr("Elektrownia przyjęta. Jest 18:00: prowadź prąd za żółtą linią na dole. W ciągu doby coś się zepsuje, a wskaźniki mogą kłamać.").into(), 14.0));
    }
    /// Zapisuje wynik dyzuru; liczy sie najlepszy.
    pub(super) fn settle(&mut self, n: usize, score: u32) {
        let mut b = self.deals();
        if self.deal().is_none() { return }
        if score <= b.0[n] { return }
        b.0[n] = score;
        if let Err(e) = store::write(&self.ledger(), &b.save()) { self.say(format!("{} {e}", tr("Nie udało się zapisać:"))) }
    }
    /// Co ten dyzur znaczy dla zlecenia.
    pub(super) fn outcome(&self, score: u32) -> Option<String> {
        let n = self.deal()?;
        Some(if score < PASS {
            format!("{} {PASS}.", tr("Zlecenie czeka: potrzeba co najmniej tylu punktów:"))
        } else if n + 1 < ORDERS.len() {
            format!("{} {} {}.", tr("Zlecenie wykonane! Premia do następnego budżetu:"), num(self.deals().bonus(n + 1), 0), tr("mln zł"))
        } else {
            tr("Zlecenie wykonane! To było ostatnie i największe.").into()
        })
    }

    /// Karta zlecenia w menu. Mowi, czy ja kliknieto.
    pub(super) fn order_card(&self, k: &mut Ink, n: usize, book: &Book, r: R) -> bool {
        let s = self.scale;
        let (o, open, done) = (&ORDERS[n], book.open(n), book.done(n));
        let over = k.over(r) && open;
        k.p.rect(r[0], r[1], r[2], r[3], 12.0 * s, if over { hex(0x2A5DB4) } else { hex(0x17408A) });
        k.p.frame(r[0], r[1], r[2], r[3], 12.0 * s, 2.0 * s, if over { ACCENT } else if open && !done { GREEN } else { hex(0x4A78C8) });
        let dim = |c: Col| if open { c } else { alpha(c, 0.45) };
        k.text(r[0] + 24.0 * s, r[1] + 43.0 * s, tr(o.name), 21.0, Bold, dim(LINE));
        if book.0[n] > 0 { k.p.right(r[0] + r[2] - 24.0 * s, r[1] + 43.0 * s, &book.0[n].to_string(), 17.0 * s, Bold, if done { GREEN } else { ACCENT }) }
        k.p.wrap(r[0] + 24.0 * s, r[1] + 78.0 * s, r[2] - 48.0 * s, tr(if open { o.about } else { "Najpierw wykonaj poprzednie zlecenie." }), 16.5 * s, dim(hex(0xC5D4F0)));
        k.hit(r) && open
    }
}
