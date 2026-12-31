//! Proby awarii na ekranie: piec wypadkow liczonych w tle i ich wyniki.

use super::*;
use crate::trial::Case;

/// Tyle czasu klatki wolno zajac liczeniem prob [ms]. W przegladarce liczy jeden rdzen, wiec dostaje wiecej.
const SLICE: u128 = if cfg!(target_arch = "wasm32") { 24 } else { 10 };

impl App {
    pub fn try_out(&mut self) {
        if !self.check.ready() && self.order.is_none() { return }
        if let Some(why) = self.barred().filter(|_| self.order.is_some()) { return self.say(why) }
        self.put_by();
        self.message = None;
        self.trials = Some(self.exams());
        self.recount();
        self.drawer = None;
        self.trace = None;
        self.tool = Tool::Select;
        self.scroll[3] = 0.0;
    }
    pub(super) fn tried(&self) -> bool {
        self.trials.is_some() && self.run.is_none()
    }
    /// Dwa bloki licza sie razem: ile pradu utrzymaly na pelnej mocy i ile maja dac.
    fn joint(&self) -> Option<(f64, f64)> {
        let (n, all) = (self.order.filter(|_| self.twin.is_some())?, self.trials.as_ref()?);
        Some((all.iter().filter(|t| t.case == Case::Full).filter_map(|t| Some(t.done?.mw)).sum(), ORDERS[n].mw))
    }
    /// Czy miasto przyjmuje elektrownie: wszystkie proby zdane, samodzielnie albo przez gracza, i cena w budzecie.
    pub fn accepted(&self) -> bool {
        let (paid, limit) = self.bill();
        self.order.is_some() && paid <= limit && self.joint().is_none_or(|(mw, want)| mw >= want)
            && self.trials.as_ref().is_some_and(|all| (0..all.len()).all(|n| all[n].done.is_some() && self.passed(n)))
    }
    /// Liczy proby po kawalku, zeby obraz sie nie zacinal.
    pub fn attempt(&mut self) {
        if self.run.is_some() { self.trials = None }
        let Some(all) = &mut self.trials else { return };
        let stuck = |all: &[crate::trial::Trial]| all.iter().any(|t| t.case.answer().is_some() && t.done.is_some_and(|d| !d.good));
        let was = stuck(all);
        let fresh = all.iter().any(|t| t.done.is_none());
        let from = web_time::Instant::now();
        #[cfg(not(target_arch = "wasm32"))]
        std::thread::scope(|s| for t in all.iter_mut().filter(|t| t.done.is_none() || t.doubted()) {
            // Na zajetym komputerze watek rusza pozno, a proba i tak musi isc do przodu.
            s.spawn(move || loop {
                t.think(2.0);
                if t.done.is_some() && !t.doubted() || from.elapsed().as_millis() >= SLICE { break }
            });
        });
        #[cfg(target_arch = "wasm32")]
        while all.iter().any(|t| t.done.is_none() || t.doubted()) && from.elapsed().as_millis() < SLICE {
            // Najpierw wyniki, a dopiero potem to, czy gracz ma szanse.
            let rest = all.iter().all(|t| t.done.is_some());
            all.iter_mut().filter(|t| if rest { t.doubted() } else { t.done.is_none() }).for_each(|t| t.think(if rest { 2.0 } else { 1.0 }));
        }
        if !was && stuck(all) { self.flunked += 1 }
        if fresh { self.reach = 0.0 }
    }

    pub(super) fn trial_panel(&mut self, k: &mut Ink, w: f32, h: f32) {
        if !self.tried() { return }
        let s = self.scale;
        let f = self.aside(w, h);
        // Na telefonie wyniki sa dluzsze niz ekran, wiec przewijaja sie nad przyciskiem.
        let foot = if self.small { 66.0 * s } else { 0.0 };
        let list = [f[0], f[1], f[2], f[3] - foot];
        if self.small && !self.menu { self.pull(k, 3, list, list[3]) }
        let Some(all) = &self.trials else { return };
        let whole = self.field(w, h);
        k.p.rect(whole[0], whole[1], whole[2], whole[3], 0.0, alpha(INK, 0.72));
        let wide = (720.0 * s).min(f[2] - 20.0 * s);
        let (x0, y0) = (f[0] + (f[2] - wide) / 2.0, f[1] + if self.small { 10.0 * s - self.scroll[3] } else { 60.0 * s });
        let (x, inner) = (x0 + 28.0 * s, wide - 56.0 * s);
        let back = k.p.shapes.len();
        let (paid, limit) = self.bill();
        let fits = paid <= limit;
        let over = all.iter().all(|t| t.done.is_some());
        let good = (0..all.len()).filter(|&n| self.passed(n)).count();
        // Na komputerze przycisk stoi w tym samym wierszu co wynik, a na telefonie pod opisem proby.
        let hands = (0..all.len()).any(|n| self.playable(n));
        let side = if hands && !self.small { 142.0 * s } else { 0.0 };
        let (mut solo, mut low) = (None, None);
        let sum = self.joint();
        let enough = sum.is_none_or(|(mw, want)| mw >= want);
        let c = if !over { ACCENT } else if good == all.len() && fits && enough { GREEN } else { ACCENT };
        k.p.rect(x0, y0, wide, 100.0, 12.0 * s, WORK.panel);
        k.p.frame(x0, y0, wide, 100.0, 12.0 * s, 2.0 * s, c);
        k.text(x, y0 + 50.0 * s, tr(if self.order.is_some() { "Odbiór elektrowni" } else { "Próby awarii" }), 30.0, Bold, LINE);
        k.p.right(x + inner, y0 + 50.0 * s, &format!("{good} / {}", all.len()), 32.0 * s, Bold, c);
        let short = self.forecast().2.filter(|_| self.twin.is_none());
        let mut y = y0 + 94.0 * s;
        // Od razu i na gorze, a nie po dobie.
        if self.deal().is_some() && self.steered() { y = k.p.wrap(x, y - 6.0 * s, inner, tr(orders::HIRED), 17.0 * s, ACCENT) + 12.0 * s }
        for (n, t) in all.iter().enumerate() {
            if self.twin.is_some() && (n == 0 || all[n - 1].block != t.block) {
                if n > 0 { y += 10.0 * s }
                k.text(x, y, tr(["Blok 1", "Blok 2"][t.block]), 21.0, Bold, ACCENT);
                y += 32.0 * s;
            }
            let name = tr(t.case.name());
            let state = match t.done {
                Some(d) if d.good && t.case != Case::Full && self.lesson.as_ref().is_none_or(|l| l.course().uses(SOLO)) => "obroniła się sama",
                Some(d) if d.good => "zdana",
                Some(_) if self.passed(n) => "zdana ręcznie",
                _ => "niezdana",
            };
            let free = inner - side - if t.done.is_some() { k.p.width(tr(state), 18.5 * s, Bold) } else { 130.0 * s } - 14.0 * s;
            let px = 19.0 * s * (free / k.p.width(name, 19.0 * s, Bold)).min(1.0);
            k.p.text(x, y, name, px, Bold, LINE);
            match t.done {
                None => {
                    let bar = 130.0 * s;
                    k.p.rect(x + inner - side - bar, y - 11.0 * s, bar, 8.0 * s, 4.0 * s, WORK.edge);
                    k.p.rect(x + inner - side - bar, y - 11.0 * s, (bar * t.part() as f32).max(8.0 * s), 8.0 * s, 4.0 * s, ACCENT);
                    y += 34.0 * s;
                }
                Some(d) => {
                    let ok = self.passed(n);
                    k.p.right(x + inner - side, y, tr(state), 18.5 * s, Bold, if ok { GREEN } else { RED });
                    let play = self.playable(n);
                    // Wezwanie rzuca sie w oczy tylko tam, gdzie jest co ratowac.
                    let bid = |k: &mut Ink, r: R| k.button(r, tr(SOLO), !ok && t.saved() == Some(true)) && k.i.mouse[1] < list[1] + list[3];
                    if play && !self.small && bid(k, [x + inner - 130.0 * s, y - 21.0 * s, 130.0 * s, 32.0 * s]) { solo = Some(n) }
                    y += 26.0 * s;
                    let what = if let Some(t) = d.melted.filter(|_| t.plant.spec.gas.is_some()) {
                        format!("{} {} {}", tr("Kule przekroczyły 1620 °C po"), num(t / 3600.0, 1), tr("godz."))
                    } else if t.case.night() {
                        // Moc w chwili wypadku mowi wiecej niz to, ze peklo.
                        let times = t.plant.peak / t.plant.spec.rated;
                        if d.good { tr("Reaktor się wyłączył. Moc doszła najwyżej do {}% pełnej.").replacen("{}", &num(100.0 * times, 0), 1) } else { tr("Moc doszła do {}-krotności pełnej i para rozerwała reaktor.").replacen("{}", &num(times, 0), 1) }
                    } else if let Some(t) = d.melted {
                        format!("{} {} {}", tr("Rdzeń zaczął się topić po"), num(t / 3600.0, 1), tr("godz."))
                    } else if d.burst {
                        tr("Pękł zbiornik reaktora: nic nie spuściło ciśnienia.").into()
                    } else if d.split {
                        tr("Ciśnienie rozszczelniło obudowę.").into()
                    } else if t.case == Case::Full {
                        if d.mw > 0.0 { format!("{} {} MW.", tr("Elektrownia utrzymała:"), num(d.mw, 0)) } else { tr("Reaktor się wyłączył.").into() }
                    } else if t.case.quota().is_some() {
                        let why = if d.good { Some(t.plant.credit()).filter(|c| !c.is_empty()) } else { t.case.blame(&t.plant) };
                        why.map_or(String::new(), |w| w + " ") + &format!("{} {}%", tr("Na zewnątrz wyszło jodu:"), num(100.0 * d.out, if d.out < 0.0001 { 4 } else if d.out < 0.01 { 2 } else { 0 })) + "."
                    } else if t.plant.spec.gas.is_some() {
                        format!("{} {} °C.", tr("Najgorętsza kula miała"), num(t.plant.bed.top, 0))
                    } else {
                        // Zapas: dwa projekty, ktore zdaly, moga byc od siebie bardzo rozne.
                        let water = if t.judge.dry < 1.0 { tr("Rdzeń cały czas był pod wodą.").to_string() } else { format!("{} {} min.", tr("Rdzeń jest cały, choć wystawał z wody:"), num((t.judge.dry / 60.0).max(1.0), 0)) };
                        let water = if t.case == Case::Day { [t.plant.credit(), water].join(" ").trim().to_string() } else { water };
                        if t.judge.tight > 0.0 { format!("{water} {} {}%.", tr("Ciśnienie w obudowie względem granicy:"), num(100.0 * t.judge.tight, 0)) } else { water }
                    };
                    // Gotowa regule widac dopiero po drugiej porazce, a przy pelnej mocy mowi sie, co nie nadazylo.
                    let help = match t.case {
                        _ if d.split && t.plant.spec.dry() => tr("Większa ma więcej miejsca na parę, a jej beton i stal przyjmują więcej ciepła.").into(),
                        _ if d.split => tr("Większa ma więcej miejsca na parę i więcej wody na dnie.").into(),
                        Case::Full if short.is_some() => short.clone().unwrap(),
                        Case::Full if d.mw > 0.0 && self.twin.is_some() => self.order.map_or(String::new(), |n| self.quota(n)),
                        // Azot wepchnalby wode dopiero przy niskim cisnieniu, a tu nikt go nie obnizy.
                        Case::Pumps if t.plant.spec.tips > 0.0 => tr("Wody ubywa, a wtrysk nie rusza. Automat RBMK nie otwiera zaworów, więc zbiornik pod azotem nie wystarczy. Pomoże drugi wtrysk.").into(),
                        c => tr(c.answer().filter(|_| self.flunked > 1).unwrap_or(c.hint())).into(),
                    };
                    let what = if d.good { what } else { format!("{} {help}", if what.ends_with('.') { what } else { what + "." }) };
                    y = k.p.wrap(x, y, inner, &what, 16.5 * s, WORK.sub) + 14.0 * s;
                    if play && self.small {
                        low = Some(y + 40.0 * s);
                        if bid(k, [x, y - 14.0 * s, inner.min(220.0 * s), 42.0 * s]) { solo = Some(n) }
                        y += 60.0 * s;
                    }
                }
            }
        }
        y += 6.0 * s;
        if let Some((mw, want)) = sum {
            k.text(x, y, tr("Oba bloki razem"), 19.0, Bold, LINE);
            k.p.right(x + inner, y, &format!("{} / {} MW", num(mw, 0), num(want, 0)), 18.5 * s, Bold, if enough { GREEN } else if over { RED } else { LINE });
            y += 30.0 * s;
        }
        k.text(x, y, tr(if self.order.is_some() { if self.twin.is_some() { "Cała elektrownia" } else { self.bill_name() } } else { "Zabezpieczenia" }), 19.0, Bold, LINE);
        k.p.right(x + inner, y, &budget(paid, limit), 18.5 * s, Bold, if fits { GREEN } else { RED });
        y += 30.0 * s;
        // Nadzieja jest tylko wtedy, gdy rozsadny gracz uratowal w tle choc jedna niezdana probe.
        let hope = (0..all.len()).any(|n| !self.passed(n) && self.playable(n) && all[n].saved() == Some(true));
        let bad = over && good < all.len();
        let known = !all.iter().any(|t| t.doubted());
        let end = if !over { "Liczę kolejne godziny każdej awarii." }
            else if good == all.len() && !enough { "Bloki zdały próby, ale razem dają za mało prądu. Dodaj mocy jednemu z nich." }
            else if good == all.len() && fits && self.order.is_some() { "Elektrownia przyjęta. Zostaje dyżur: doba pracy dla miasta." }
            else if hope { "Popraw projekt albo spróbuj przejść niezdaną próbę sam." }
            else if good < all.len() { "Popraw projekt i spróbuj jeszcze raz." }
            else if fits { "Elektrownia przetrwała wszystko i zmieściła się w budżecie." }
            else { "Elektrownia przetrwała wszystko, ale kosztuje za dużo. Da się taniej." };
        y = k.p.wrap(x, y, inner, tr(end), 17.5 * s, hex(0xC9D5EA)) + 6.0 * s;
        let old = k.l;
        k.l = &WORK;
        let tall = if self.small { y + 6.0 * s } else { y + 70.0 * s } - y0;
        if self.small {
            k.p.rect(f[0], list[1] + list[3], f[2], foot, 0.0, WORK.panel);
            y = list[1] + list[3] + 10.0 * s;
        }
        let pass = self.accepted();
        let half = if pass { (inner - 14.0 * s) / 2.0 } else { inner };
        let leave = k.button([x, y, half, 46.0 * s], tr(if bad && self.lesson.is_none() { "Popraw projekt" } else { "Zamknij" }), over && !pass && !hope && known) && !self.menu;
        let go = pass && k.button([x + half + 14.0 * s, y, half, 46.0 * s], tr("Zacznij dyżur"), true) && !self.menu;
        k.l = old;
        for q in &mut k.p.shapes[back..back + 2] { q.ab[3] = y0 + tall }
        if self.small { self.tall[3] = tall + 20.0 * s }
        // Po obroceniu telefonu przycisk jest gdzie indziej.
        let size = list[2] + list[3];
        if over && self.lesson.is_some() && std::mem::replace(&mut self.reach, size) != size {
            if let Some(low) = low { self.scroll[3] += (low - list[1] - list[3]).max(0.0) + (low - 60.0 * s - list[1]).min(0.0) }
        }
        if leave { self.trials = None }
        if go { self.new_duty() }
        if let Some(n) = solo.filter(|_| !self.menu) { self.go_solo(n) }
    }
}

pub(super) fn budget(paid: f64, limit: f64) -> String {
    format!("{} / {} {}", num(paid, 0), num(limit, 0), tr("mln zł"))
}
