//! Proba awarii przechodzona recznie, na ekranie: karta celu, tempo, ocena i zapis wynikow.

use super::*;
use crate::solo::danger;
use crate::trial::{Case, Trial};

/// Tyle zdanych prob pamieta gra.
const KEPT: usize = 400;

/// Co czeka, az gracz skonczy probe.
pub struct Solo {
    /// Projekt sprzed proby: to, co gracz przestawi w Automatyce, zostaje w probie.
    plan: Plan,
    trials: Vec<Trial>,
    /// Ktora z nich gracz przechodzi.
    n: usize,
    key: u64,
    /// Wynik tego podejscia juz zapisany i czy ktores sie udalo.
    noted: bool,
    good: bool,
}

/// Suma tresci projektu bez nazwy: kazda zmiana daje inna, wiec stary wynik przestaje sie liczyc, a cofniecie zmiany go przywraca.
fn key(plan: &Plan) -> u64 {
    keep::sum(&Plan { name: String::new(), ..plan.clone() }.save())
}

impl App {
    fn solo_file(&self) -> std::path::PathBuf {
        self.folder.join("proby-reczne.txt")
    }
    fn solo_book(&self) -> Vec<(u64, String)> {
        store::read(&self.solo_file()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }
    /// Ktore z prob na liscie gracz juz zdal sam na tym projekcie.
    pub(super) fn recount(&mut self) {
        let Some(all) = &self.trials else { return self.hands.clear() };
        let book = self.solo_book();
        let keys = [Some(&self.plan), self.twin.as_ref().map(|t| &t.plan)].map(|p| p.map(key));
        self.hands = all.iter().map(|t| {
            let k = keys[(t.block != self.block && self.twin.is_some()) as usize];
            k.is_some_and(|k| book.iter().any(|b| b.0 == k && b.1 == format!("{:?}", t.case)))
        }).collect();
    }
    /// Czy proba jest zdana: sama z siebie albo przez gracza.
    pub(super) fn passed(&self, n: usize) -> bool {
        self.trials.as_ref().and_then(|t| t.get(n)?.done).is_some_and(|d| d.good) || self.hands.get(n) == Some(&true)
    }
    /// Czy przy tej probie jest przycisk „Przejdz sam”: juz policzona i gracz ma w niej co robic. W lekcji o tym tylko przy tej, o ktora chodzi, a w innych wcale.
    pub(super) fn playable(&self, n: usize) -> bool {
        self.trials.as_ref().and_then(|t| t.get(n)).is_some_and(|t| t.done.is_some() && t.case.hands(&t.plant.spec) && self.lesson.as_ref().is_none_or(|l| l.course().uses(SOLO) && t.case == Case::Pumps))
    }
    pub(super) fn examined(&self) -> bool {
        self.run.as_ref().is_some_and(|r| r.exam.is_some())
    }
    pub(super) fn graded(&self) -> bool {
        self.run.as_ref().and_then(|r| r.exam.as_ref()).is_some_and(|e| e.graded)
    }
    /// Gracz bierze probe `n` z listy w swoje rece.
    pub fn go_solo(&mut self, n: usize) {
        if !self.playable(n) { return }
        let Some(trials) = self.trials.take() else { return };
        if trials[n].block != self.block && self.twin.is_some() { self.swap_block() }
        self.solo = Some(Solo { plan: self.plan.clone(), key: key(&self.plan), trials, n, noted: false, good: false });
        self.once_more();
    }
    /// Ta sama proba od poczatku, na projekcie sprzed proby.
    pub fn once_more(&mut self) {
        let Some(mut s) = self.solo.take() else { return };
        self.revert(&s);
        s.noted = false;
        let t = &s.trials[s.n];
        let Some(fresh) = Trial::new(t.case, &self.check) else { return self.solo = Some(s) };
        let pwr = t.plant.spec.primary.is_some();
        let case = t.case;
        self.launch(Run::new);
        self.solo = Some(s);
        let Some(r) = &mut self.run else { return };
        // Ani dyzur z lekcji, ani scenariusz: liczy sie tylko proba.
        r.shift = None;
        r.sit(fresh);
        self.scroll[3] = 0.0;
        self.map = false;
        if self.lesson.is_some() { return self.message = None }
        let t = match case {
            Case::Jam => tr("SCRAM nie zadziałał. Masz mniej niż minutę: przyciski ratunku są w panelu Sterowanie."),
            Case::Wave if !pwr => tr("Za 50 minut przyjdzie fala. Teraz jest jeszcze prąd: zdecyduj, co zrobić z zaworami i wozami strażackimi."),
            _ => tr("Awaria jest taka sama jak w próbie, ale sterujesz ty. Przyciski ratunku są w panelu Sterowanie."),
        };
        self.message = Some((t.into(), 9.0));
    }
    /// Cofa to, co gracz przestawil w Automatyce w czasie proby. Inny projekt zostawia w spokoju.
    fn revert(&mut self, s: &Solo) -> bool {
        let same = Plan { rules: s.plan.rules.clone(), program: s.plan.program.clone(), name: s.plan.name.clone(), ..self.plan.clone() } == s.plan;
        if same && (self.plan.rules != s.plan.rules || self.plan.program != s.plan.program) {
            (self.plan.rules, self.plan.program) = (s.plan.rules.clone(), s.plan.program.clone());
            self.check = self.plan.check();
            self.desk = Desk::default();
            self.stale = true;
        }
        same
    }
    /// Proba sie skonczyla albo gracz z niej wyszedl: wraca projekt i lista prob.
    pub(super) fn retire(&mut self) {
        if self.examined() || self.solo.is_none() { return }
        let s = self.solo.take().unwrap();
        if !self.revert(&s) || self.run.is_some() { return }
        (self.trials, self.reach) = (Some(s.trials), 0.0);
        self.recount();
        // W lekcji nic nie trafia do pliku.
        self.hands[s.n] |= s.good;
    }
    /// Raz na klatke: tempo proby i zapis wyniku.
    pub(super) fn invigilate(&mut self, dt: f32) {
        let halt = self.menu || self.rules;
        if let Some(r) = self.run.as_mut().filter(|r| !r.paused && !halt) {
            if let Some(v) = r.exam.as_mut().and_then(|e| e.pace(&r.plant, dt)) { r.speed = v }
        }
        self.retire();
        if !self.graded() { return }
        let good = self.run.as_ref().and_then(|r| r.exam.as_ref()?.done).is_some_and(|d| d.good);
        let Some(s) = self.solo.as_mut().filter(|s| !s.noted) else { return };
        s.noted = true;
        s.good |= good;
        let mark = (s.key, format!("{:?}", s.trials[s.n].case));
        (self.message, self.scroll[3], self.drawer, self.rules, self.breaking, self.map) = (None, 0.0, None, false, false, false);
        self.sounds.push((Snd::Click, 0.6, if good { 1.4 } else { 0.6 }));
        if !good || self.lesson.is_some() { return }
        let mut all = self.solo_book();
        all.retain(|m| *m != mark);
        all.push(mark);
        all.drain(..all.len().saturating_sub(KEPT));
        if self.folder.as_os_str().is_empty() { return }
        if let Err(e) = store::write(&self.solo_file(), &serde_json::to_string(&all).expect("json")) { self.say(format!("{} {e}", tr("Nie udało się zapisać:"))) }
    }

    /// Karta proby na dole: co sie zepsulo, co utrzymac, ile zostalo i jak blisko jest porazka.
    pub(super) fn quest(&mut self, k: &mut Ink, w: f32, h: f32) {
        let helm = self.helm(w, h);
        let s = self.scale;
        let live = !self.menu && self.drawer.is_none();
        let Some(r) = &mut self.run else { return };
        let (Some(e), p) = (&mut r.exam, &r.plant) else { return };
        if e.graded { return }
        // Na lezacym telefonie karta lekcji stoi obok.
        let edge = self.lesson.as_ref().filter(|l| self.small && !self.upright && l.card[2] > 0.0).map_or(w, |l| l.card[0].max(w * 0.5));
        let [x0, y0, wide, tall] = helm.unwrap_or(if self.small { [10.0 * s, h - 224.0 * s, edge - 20.0 * s, 142.0 * s] } else { [324.0 * s, h - 270.0 * s, w - 718.0 * s, 142.0 * s] });
        k.p.rect(x0, y0, wide, tall, 10.0 * s, WORK.panel);
        let (risk, name, value) = danger(p, e.case);
        let lost = e.done.is_some_and(|d| !d.good);
        let c = if lost || risk > 0.7 { RED } else if risk > 0.35 { ACCENT } else { GREEN };
        k.p.frame(x0, y0, wide, tall, 10.0 * s, 1.5 * s, if lost || risk > 0.7 { RED } else { WORK.edge });
        let left = match e.tide(p) {
            Some(t) => format!("{} {}", tr("Fala za"), span(t)),
            None => format!("{} {}", tr("Zostało"), span(e.rest(p))),
        };
        let left = if e.done.is_some() { tr(if lost { "Próba niezdana" } else { "Koniec próby" }).to_string() } else { left };
        let broken = tr(e.case.broken(&p.spec, p.backup.flooded));
        let aim = tr(e.case.aim(&p.spec));
        // Pasek: im pelniejszy, tym blizej porazki.
        let bar = |k: &mut Ink, x: f32, y: f32, wide: f32| {
            let long = k.p.width(&value, 17.0 * s, Bold);
            k.p.right(x + wide, y, &value, 17.0 * s, Bold, c);
            k.name(x, y, tr(name), 16.0, wide - long - 10.0 * s, WORK.sub);
            k.p.rect(x, y + 10.0 * s, wide, 12.0 * s, 6.0 * s, WORK.edge);
            k.p.rect(x, y + 10.0 * s, (wide * if lost { 1.0 } else { risk as f32 }).max(12.0 * s), 12.0 * s, 6.0 * s, c);
        };
        let pace = if e.done.is_some() { tr("Pokaż ocenę") } else { tr("Tempo auto") };
        let skip;
        let mut help = false;
        if !self.small {
            let (x, mid, far) = (x0 + 20.0 * s, x0 + 330.0 * s, x0 + wide - 400.0 * s);
            k.name(x, y0 + 32.0 * s, tr(e.case.name()), 17.0, 290.0 * s, WORK.sub);
            k.name(x, y0 + 68.0 * s, &left, 27.0, 290.0 * s, if lost { RED } else { ACCENT });
            skip = k.button([x, y0 + 88.0 * s, 150.0 * s, 38.0 * s], pace, e.auto && e.done.is_none());
            let y = k.p.wrap(mid, y0 + 36.0 * s, far - mid - 34.0 * s, broken, 20.0 * s, LINE);
            k.p.wrap(mid, y + 4.0 * s, far - mid - 34.0 * s, aim, 18.0 * s, WORK.sub);
            k.text(far, y0 + 34.0 * s, tr("Jak blisko porażki"), 17.0, Medium, WORK.sub);
            bar(k, far, y0 + 80.0 * s, 380.0 * s);
        } else if tall > 130.0 * s {
            // Stojacy telefon albo telefon w lekcji.
            let x = x0 + 14.0 * s;
            let inner = wide - 28.0 * s;
            k.name(x, y0 + 28.0 * s, &left, 20.0, inner, if lost { RED } else { ACCENT });
            if tall > 190.0 * s {
                let y = k.p.wrap(x, y0 + 54.0 * s, inner, broken, 16.5 * s, LINE);
                k.p.wrap(x, y, inner, aim, 16.0 * s, WORK.sub);
            }
            bar(k, x, y0 + tall - 88.0 * s, inner);
            let half = (inner - 10.0 * s) / 2.0;
            skip = k.button([x, y0 + tall - 54.0 * s, half, 46.0 * s], pace, e.auto && e.done.is_none());
            help = k.button([x + half + 10.0 * s, y0 + tall - 54.0 * s, half, 46.0 * s], tr("Ratunek"), false);
        } else {
            let x = x0 + 14.0 * s;
            let half = wide * 0.40;
            k.name(x, y0 + 27.0 * s, &left, 19.0, half, if lost { RED } else { ACCENT });
            k.p.wrap(x, y0 + 50.0 * s, half, broken, 15.5 * s, LINE);
            let one = 118.0 * s;
            let from = x + half + 20.0 * s;
            bar(k, from, y0 + 38.0 * s, x0 + wide - 2.0 * one - 32.0 * s - from);
            skip = k.button([x0 + wide - 2.0 * one - 18.0 * s, y0 + 22.0 * s, one, 48.0 * s], pace, e.auto && e.done.is_none());
            help = k.button([x0 + wide - one - 10.0 * s, y0 + 22.0 * s, one, 48.0 * s], tr("Ratunek"), false);
        }
        if skip && live { if e.done.is_some() { e.grade() } else { (e.auto, r.paused) = (true, false) } }
        // Zawory, wozy i upust sa w szufladzie.
        if help && live { (self.drawer, self.summoned) = (Some(Side::Left), true) }
    }

    /// Ocena proby: zdana czy nie, liczby obok przebiegu automatycznego i co zdecydowalo.
    pub(super) fn grade_card(&mut self, k: &mut Ink, w: f32, h: f32) {
        if !self.graded() { return }
        let s = self.scale;
        let f = self.aside(w, h);
        let foot = if self.small { 66.0 * s } else { 0.0 };
        let list = [f[0], f[1], f[2], f[3] - foot];
        if self.small && !self.menu { self.pull(k, 3, list, list[3]) }
        let (Some(r), Some(q)) = (&self.run, &self.solo) else { return };
        let (Some(e), p, auto) = (&r.exam, &r.plant, &q.trials[q.n]) else { return };
        let (Some(me), Some(it)) = (e.done, auto.done) else { return };
        let whole = self.field(w, h);
        k.p.rect(whole[0], whole[1], whole[2], whole[3], 0.0, alpha(INK, 0.6));
        let wide = (720.0 * s).min(f[2] - 20.0 * s);
        let (x0, y0) = (f[0] + (f[2] - wide) / 2.0, f[1] + if self.small { 10.0 * s - self.scroll[3] } else { 150.0 * s });
        let (x, inner) = (x0 + 28.0 * s, wide - 56.0 * s);
        let back = k.p.shapes.len();
        let c = if me.good { GREEN } else { RED };
        k.p.rect(x0, y0, wide, 100.0, 12.0 * s, WORK.panel);
        k.p.frame(x0, y0, wide, 100.0, 12.0 * s, 2.0 * s, c);
        k.text(x, y0 + 52.0 * s, tr(if me.good { "Próba zdana" } else { "Próba niezdana" }), 32.0, Bold, c);
        let mut y = k.p.wrap(x, y0 + 86.0 * s, inner, tr(e.case.name()), 18.0 * s, WORK.sub) + 14.0 * s;
        // --- liczby ---
        let col = (inner * 0.24).min(150.0 * s);
        let cols = [x + inner - col, x + inner];
        for (at, t) in cols.into_iter().zip(["Ty", "Automat"]) { k.p.right(at, y, tr(t), 17.0 * s, Bold, WORK.sub) }
        let yes = |good: bool| (tr(if good { "zdana" } else { "niezdana" }).to_string(), if good { GREEN } else { RED });
        let mut rows = vec![("Wynik", yes(me.good), yes(it.good))];
        let hours = |o: &crate::trial::Outcome| o.melted.map_or((tr("nigdy").to_string(), LINE), |t| (span(t), RED));
        let pct = |v: f64, places: usize| format!("{}%", num(100.0 * v, places));
        if let Some(most) = e.case.quota() {
            let far = |v: f64| (pct(v, if v < 0.0001 { 4 } else if v < 0.01 { 2 } else { 0 }), if v < most { LINE } else { RED });
            rows.push((if e.case == Case::Seal { "Jod na zewnątrz, najwyżej 0,002%" } else { "Jod na zewnątrz, najwyżej 0,1%" }, far(me.out), far(it.out)));
        } else {
            rows.push(("Kiedy topi się rdzeń", hours(&me), hours(&it)));
            let dry = |j: &crate::trial::Judge| (if j.dry < 1.0 { tr("pod wodą").to_string() } else { span(j.dry) }, LINE);
            rows.push(("Rdzeń bez wody", dry(&e.judge), dry(&auto.judge)));
            if me.burst || it.burst {
                let t = |b: bool| (tr(if b { "pęknięty" } else { "cały" }).to_string(), if b { RED } else { LINE });
                rows.push(("Zbiornik reaktora", t(me.burst), t(it.burst)));
            }
        }
        if p.spec.contained {
            let t = |j: &crate::trial::Judge| (pct(j.tight, 0), if j.tight > 1.0 { RED } else { LINE });
            rows.push(("Ciśnienie w obudowie, część granicy", t(&e.judge), t(&auto.judge)));
        }
        for (name, a, b) in rows {
            y += 32.0 * s;
            k.p.line([x, y - 22.0 * s], [x + inner, y - 22.0 * s], 1.0 * s, WORK.edge);
            k.name(x, y, tr(name), 17.5, inner - 2.0 * col - 6.0 * s, LINE);
            for (at, (t, c), px) in [(cols[0], a, 18.5), (cols[1], b, 17.0)] {
                let long = k.p.width(&t, px * s, Bold);
                k.p.right(at, y, &t, px * s * ((col - 8.0 * s) / long).min(1.0), Bold, c);
            }
        }
        y += 38.0 * s;
        let alike = me == it && e.end == [auto.plant.level(), auto.plant.containment];
        y = k.p.wrap(x, y, inner, &e.why(p, alike, it.good), 19.0 * s, ACCENT) + 6.0 * s;
        if !me.good && !it.good { y = k.p.wrap(x, y, inner, &format!("{} {}", tr("W projekcie:"), tr(e.case.hint())), 17.0 * s, WORK.sub) + 6.0 * s }
        if me.good && self.order.is_some() && self.lesson.is_none() && !it.good { y = k.p.wrap(x, y, inner, tr("Ta próba liczy się do odbioru zlecenia, dopóki nie zmienisz projektu."), 17.0 * s, WORK.sub) + 6.0 * s }
        if self.plan.rules != q.plan.rules || self.plan.program != q.plan.program { y = k.p.wrap(x, y, inner, tr("Zmiany w Automatyce z tej próby nie wejdą do projektu."), 17.0 * s, WORK.sub) + 6.0 * s }
        let old = k.l;
        k.l = &WORK;
        let tall = y + if self.small { 0.0 } else { 64.0 * s } - y0;
        if self.small {
            k.p.rect(f[0], list[1] + list[3], f[2], foot, 0.0, WORK.panel);
            y = list[1] + list[3] + 10.0 * s;
        }
        let half = (inner - 14.0 * s) / 2.0;
        let live = !self.menu;
        // Kto nie moze tego wygrac recznie, ma isc do projektu, a nie probowac jeszcze raz.
        let hope = !me.good && (it.good || auto.saved() == Some(true));
        let leave = k.button([x, y, half, 46.0 * s], tr("Wróć do prób"), !hope) && live;
        let again = k.button([x + half + 14.0 * s, y, half, 46.0 * s], tr("Jeszcze raz"), hope) && live;
        k.l = old;
        for q in &mut k.p.shapes[back..back + 2] { q.ab[3] = y0 + tall }
        if self.small { self.tall[3] = tall + 20.0 * s }
        // Lista prob wraca dopiero w nastepnej klatce: na telefonie to samo stukniecie trafiloby tam w Zamknij.
        if leave {
            (self.run, self.fit) = (None, true);
        } else if again { self.once_more() }
    }
}

/// Czas jednym rzutem oka: godziny z minutami, minuty albo sekundy.
fn span(t: f64) -> String {
    let m = (t / 60.0).round() as u64;
    if t < 90.0 { format!("{} s", num(t, 0)) } else if m < 60 { format!("{m} min") } else { format!("{} {} {} min", m / 60, tr("godz."), m % 60) }
}
