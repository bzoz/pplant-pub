//! Zlecenia na ekranie: karty w menu, odbior w projekcie i dyzur na wlasnej elektrowni.

use super::*;
use crate::order::{begin, Book, PASS};
use crate::shift::{Place, Shift};
use crate::trial::Trial;

/// Wysokosc waskiej karty zlecenia na komputerze.
pub const TALL: f32 = 172.0;

impl App {
    fn ledger(&self) -> std::path::PathBuf {
        self.folder.join("zlecenia.txt")
    }
    pub fn deals(&self) -> Book {
        Book::load(&store::read(&self.ledger()).unwrap_or_default())
    }
    /// Projekt zlecenia ma wlasny plik, zeby nie mieszal sie z projektami gracza.
    pub(super) fn sheet_of(&self, n: usize) -> std::path::PathBuf {
        self.folder.join(format!("zlecenie-{}.txt", ORDERS[n].slot + 1))
    }
    /// Trwajace zlecenie. To z lekcji jest na niby, wiec niczego nie zapisuje.
    pub(super) fn deal(&self) -> Option<usize> {
        self.order.filter(|_| self.lesson.is_none())
    }
    /// Czemu miasto nie zacznie nawet odbioru.
    pub fn refusal(&self) -> Option<&'static str> {
        if !self.check.ready() { return Some("Projekt jest niepełny") }
        // Hel nie rozsadzi budynku, a promieniotworczosc trzymaja same kule.
        if !self.check.spec.is_some_and(|s| s.contained || s.gas.is_some()) { return Some("Miasto wymaga szczelnej obudowy wokół całego zbiornika.") }
        if self.check.spec.is_some_and(|s| s.cramped()) { return Some("Obudowa jest za mała na ten rdzeń. Miasto chce takiej, której ciśnienie nie rozszczelni.") }
        let fuel = self.order.map_or(Fuel::Bwr, |n| ORDERS[n].fuel);
        self.plan.first(Kind::Core).is_some_and(|c| c.fuel != fuel).then_some("Miasto zamówiło inny rodzaj reaktora.")
    }
    /// Otwiera zlecenie tam, gdzie gracz skonczyl.
    pub fn take(&mut self, n: usize) {
        // Najpierw stary projekt, bo to moze byc to samo zlecenie.
        self.put_by();
        let text = store::read(&self.sheet_of(n)).unwrap_or_default();
        let all = Plan::load(&text);
        // Rysunek bez rdzenia wraca do gotowca, ale to, co na nim bylo, zostaje w kopii.
        if !text.is_empty() && all.as_ref().map_or(true, |p| p.first(Kind::Core).is_none() && !p.items.is_empty()) { self.rescue_file(&text) }
        let old = all.ok().filter(|p| p.first(Kind::Core).is_some());
        self.open(old.unwrap_or_else(|| begin(n)));
        self.order = Some(n);
        self.tool = Tool::Select;
        self.real = false;
        self.message = Some((tr("Zaprojektuj elektrownię o zamówionej mocy i zmieść się w cenie. Gdy będzie gotowa, naciśnij Odbiór.").into(), 14.0));
    }
    /// Od nowa z gotowca. Cofnij przywraca poprzedni rysunek.
    pub(super) fn restart(&mut self, n: usize) {
        self.mark();
        self.plan = Plan { name: self.plan.name.clone(), program: self.plan.program.clone(), ..begin(n) };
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
            // Premia gracza nie zmienia lekcji, ktora podaje budzet w tekscie.
            Some(n) => (crate::order::cost(&self.plan), if self.deal().is_some() { self.deals().budget(n) } else { ORDERS[n].budget }),
            None => (crate::trial::cost(&self.plan), crate::trial::BUDGET),
        }
    }
    /// Cennik w panelu projektu: najdrozsze elementy albo wszystkie. Klikniecie zaznacza element.
    pub(super) fn price_list(&mut self, k: &mut Ink, x: f32, mut y: f32, wide: f32) -> f32 {
        const SHORT: usize = 4;
        let (s, l) = (self.scale, k.l);
        let all = crate::order::prices(&self.plan);
        let shown = if self.prices { all.len() } else { SHORT.min(all.len()) };
        for &(kind, n, v) in &all[..shown] {
            let r = [x - 8.0 * s, y - 20.0 * s, wide + 16.0 * s, 28.0 * s];
            if k.over(r) { k.p.rect(r[0], r[1], r[2], r[3], 5.0 * s, l.edge) }
            let name = tr(kind.name());
            k.text(x, y, &if n > 1 { format!("{name} × {n}") } else { name.into() }, 17.5, Regular, l.sub);
            k.p.right(x + wide, y, &num(v, 0), 17.5 * s, Medium, l.text);
            if k.hit(r) && !self.menu { self.chosen = self.plan.first(kind).map(|i| i.id) }
            y += 28.0 * s;
        }
        if all.len() > SHORT {
            if k.button([x, y - 12.0 * s, wide, 38.0 * s], tr(if self.prices { "Zwiń cennik" } else { PRICES }), false) && !self.menu { self.prices = !self.prices }
            y += 26.0 * s;
        }
        for t in crate::order::waste(&self.plan) {
            y += 28.0 * s;
            k.p.disc(x + 7.0 * s, y - 6.0 * s, 6.0 * s, ACCENT);
            y = k.p.wrap(x + 26.0 * s, y, wide - 26.0 * s, tr(t), 17.5 * s, l.text) - 19.0 * s;
        }
        y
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
        let mut d = Shift::new(seed, ORDERS[n].mw).fit(&r.plant.spec);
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
        } else if let Some(next) = (0..ORDERS.len()).find(|&m| Book::before(m) == Some(n)) {
            format!("{} {} {}.", tr("Zlecenie wykonane! Premia do następnego budżetu:"), num(self.deals().bonus(next), 0), tr("mln zł"))
        } else {
            tr(if self.deals().count() == ORDERS.len() { "Zlecenie wykonane! To było ostatnie." } else { "Zlecenie wykonane! Na liście czekają jeszcze inne." }).into()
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
        let about = match Book::before(n).filter(|_| !open) {
            Some(m) => format!("{} {} MW.", tr("Najpierw wykonaj zlecenie na"), num(ORDERS[m].mw, 0)),
            None => tr(o.about).into(),
        };
        // Na waskiej karcie moc stoi nad nazwa miasta.
        let slim = tr(o.name).split_once(": ").filter(|_| r[3] > 116.5 * s);
        let (pad, low, head) = slim.map_or((24.0 * s, 78.0 * s, tr(o.name)), |v| (18.0 * s, 94.0 * s, v.1));
        let base = r[1] + if slim.is_some() { 36.0 } else { 43.0 } * s;
        k.text(r[0] + pad, base, head, 21.0, Bold, dim(LINE));
        if let Some((city, _)) = slim { k.text(r[0] + pad, base + 27.0 * s, city, 18.0, Bold, dim(LINE)); }
        if book.0[n] > 0 { k.p.right(r[0] + r[2] - pad, base, &book.0[n].to_string(), 17.0 * s, Bold, if done { GREEN } else { ACCENT }) }
        k.p.wrap(r[0] + pad, r[1] + low, r[2] - 2.0 * pad, &about, 16.5 * s, dim(hex(0xC5D4F0)));
        k.hit(r) && open
    }
}
