//! Zlecenie na dwa bloki: drugi projekt czeka obok, a na dyzurze pracuje w tle. Zakladki u gory mowia, na ktory blok patrzysz i co robi drugi.

use super::*;
use crate::order::begin;
use crate::pilot::{board, Program};

/// Wysokosc pasa z zakladkami.
const STRIP: f32 = 60.0;
const NAMES: [&str; 2] = ["Blok 1", "Blok 2"];

/// Blok, ktorego nie ma na ekranie.
pub struct Twin {
    pub plan: Plan,
    pub check: Check,
    pub run: Option<Run>,
    undo: Vec<Plan>,
    redo: Vec<Plan>,
    /// Co lezy w pliku tego bloku.
    pub(super) kept: String,
    /// O ilu jego zdarzeniach gracz juz wie.
    seen: usize,
}

impl Twin {
    pub(super) fn new(plan: Plan) -> Self {
        Twin { check: plan.check(), plan, run: None, undo: vec![], redo: vec![], kept: String::new(), seen: 0 }
    }
}

/// Gotowiec dla bloku o tym numerze, liczac od zera.
pub fn sheet(n: usize, block: usize) -> Plan {
    let p = begin(n);
    if ORDERS[n].blocks == 1 { p } else { Plan { name: format!("{}, blok {}", p.name, block + 1), ..p } }
}

impl App {
    /// Tekst o jednym z blokow; przy jednym bloku bez numeru.
    pub(super) fn told(&self, block: usize, t: &str) -> String {
        if self.twin.is_some() { format!("{}: {t}", tr(NAMES[block])) } else { t.into() }
    }
    /// Pierwszy powod, dla ktorego miasto nie zacznie odbioru, z numerem bloku.
    pub(super) fn barred(&self) -> Option<String> {
        let other = self.twin.as_ref().and_then(|t| self.turned_down(&t.plan, &t.check));
        let full = |w: &str, plan: &Plan, check: &Check| [Some(tr(w).to_string()), Self::roomier(plan, check).filter(|_| check.ready())].into_iter().flatten().collect::<Vec<_>>().join(" ");
        self.refusal().map(|w| self.told(self.block, &full(w, &self.plan, &self.check))).or(other.zip(self.twin.as_ref()).map(|(w, t)| self.told(1 - self.block, &full(w, &t.plan, &t.check)))).or_else(|| self.puny())
    }
    /// Ktory blok da za malo pradu, zeby miasto uznalo go za polowe elektrowni.
    pub(super) fn puny(&self) -> Option<String> {
        let (n, t) = (self.order?, self.twin.as_ref()?);
        let floor = ORDERS[n].floor();
        [(self.block, &self.check), (1 - self.block, &t.check)].into_iter().find_map(|(b, c)| {
            let mw = c.output()?.mw;
            (mw < floor).then(|| format!("{} {} {} MW. {}", tr(NAMES[b]), tr("da tylko"), num(mw, 0), self.quota(n)))
        })
    }
    pub(super) fn quota(&self, n: usize) -> String {
        format!("{} {} MW.", tr("Każdy blok musi dać co najmniej"), num(ORDERS[n].floor(), 0))
    }
    /// Przewidywany prad drugiego bloku [MW]; zero, gdy go nie ma.
    pub(super) fn rest(&self) -> f64 {
        self.twin.as_ref().and_then(|t| t.check.output()).map_or(0.0, |o| o.mw)
    }

    /// Pokazuje drugi blok. Na dyzurze oba dalej pracuja, a poza nim elektrownia sie zatrzymuje.
    pub fn swap_block(&mut self) {
        // Proba awarii dotyczy jednego bloku.
        if self.examined() { return }
        self.put_by();
        let Some(mut t) = self.twin.take() else { return };
        std::mem::swap(&mut self.plan, &mut t.plan);
        std::mem::swap(&mut self.check, &mut t.check);
        std::mem::swap(&mut self.run, &mut t.run);
        std::mem::swap(&mut self.undo, &mut t.undo);
        std::mem::swap(&mut self.redo, &mut t.redo);
        std::mem::swap(&mut self.kept, &mut t.kept);
        match (&mut self.run, &mut t.run) {
            (Some(new), Some(old)) => {
                new.relieve(old);
                t.seen = old.plant.events.len();
                self.heard = new.plant.pilot.as_ref().map_or(0, |q| q.said());
            }
            _ => (self.run, t.run) = (None, None),
        }
        self.twin = Some(t);
        self.block = 1 - self.block;
        self.contest = None;
        // Gaz i woda na rysunku sa teraz z innego bloku.
        self.launched += 1;
        if let Some(l) = &mut self.lesson { l.launched += 1 }
        self.desk = Desk::default();
        (self.focus, self.slid, self.ask, self.naming) = (false, 0.0, false, false);
        (self.chosen, self.trace, self.hover, self.drag, self.tool) = (None, None, None, Drag::None, Tool::Select);
        (self.keeper, self.breaking, self.fit) = (false, false, true);
    }
    /// Ten blok staje sie taki sam jak drugi. Cofnij przywraca poprzedni rysunek.
    pub fn copy_block(&mut self) {
        let Some(t) = &self.twin else { return };
        let new = Plan { name: self.plan.name.clone(), program: self.plan.program.clone(), ..t.plan.clone() };
        self.mark();
        self.plan = new;
        (self.chosen, self.trace, self.fit) = (None, None, true);
        self.changed();
        self.put_by();
    }
    /// Uruchamia drugi blok obok tego na ekranie. Falsz, gdy projekt jest niepelny.
    pub(super) fn start_twin(&mut self) -> bool {
        let Some(t) = &mut self.twin else { return false };
        (t.run, t.seen) = (Run::new(&t.check, &t.plan), 0);
        t.run.is_some()
    }
    /// Lekcja o dwoch blokach: drugi rusza razem z tym na ekranie.
    pub(super) fn start_lesson_twin(&mut self) {
        if !self.start_twin() {
            self.run = None;
            return self.say(tr("Projekt jest niepełny"));
        }
        if let Some((r, o)) = self.run.as_mut().zip(self.twin.as_mut().and_then(|t| t.run.as_mut())) { crate::lesson::settle(r, o, self.block) }
    }
    /// Liczy jedna klatke: sam blok na ekranie albo oba.
    pub(super) fn turn(&mut self, dt: f32) {
        let Some(r) = &mut self.run else {
            if let Some(t) = &mut self.twin { t.run = None }
            return;
        };
        match self.twin.as_mut().and_then(|t| t.run.as_mut()) {
            Some(o) => r.pair(o, dt, &self.plan),
            None => r.step(dt, &self.plan),
        }
    }
    /// Mowi, co stalo sie w bloku, ktorego nie widac, a zniszczony pokazuje.
    pub(super) fn herald(&mut self) {
        let over = self.judged();
        let Some(t) = &mut self.twin else { return };
        let Some(o) = &t.run else { return };
        let all = o.plant.events.len();
        let lost = !o.plant.whole() && self.run.as_ref().is_some_and(|r| r.plant.whole());
        if lost && self.run.as_ref().and_then(|r| r.shift.as_ref()).is_some_and(|s| s.wreck.is_some_and(|t| t < 1.0)) { return self.swap_block() }
        // Poprzedni komunikat ma czas, zeby go przeczytac.
        if all == t.seen || self.message.is_some() || over { return }
        t.seen = all;
        let text = tr(o.plant.events[all - 1].1);
        self.message = Some((self.told(1 - self.block, text), 7.0));
    }
    /// Gracz zlapal za suwak mocy bloku, ktory prowadzil program.
    fn seize_twin(&mut self) {
        let Some(t) = &mut self.twin else { return };
        let Some(p) = &mut t.plan.program else { return };
        *p = Program { on: false, ..p.clone() };
        t.check.program = t.plan.program.clone();
        if let Some(r) = &mut t.run { board(&mut r.plant, None) }
        self.stale = true;
        self.say(tr("Przejmujesz stery, program jest wyłączony. Włączysz go na stronie Program."));
    }
    /// Suwak mocy drugiego bloku, zeby dzielic moc bez przelaczania. Zwraca, o ile przesunal sie panel.
    pub(super) fn twin_slider(&mut self, k: &mut Ink, x: f32, y: f32, wide: f32) -> f32 {
        let s = self.scale;
        let Some(p) = self.twin.as_mut().and_then(|t| t.run.as_mut()).map(|r| &mut r.plant) else { return 0.0 };
        let name = tr(["Blok 1: moc zadana", "Blok 2: moc zadana"][1 - self.block]);
        let mut seized = false;
        if p.auto && p.scram.is_none() {
            let flies = p.pilot.as_ref().is_some_and(|q| q.flies());
            let value = format!("{}{}%", if flies { tr("program: ") } else { "" }, num(p.target * 100.0, 0));
            if let Some(v) = k.slider(26, &mut self.drag, x, y, wide, name, &value, p.target as f32) {
                p.target = (v as f64).max(0.05);
                seized = flies;
            }
        } else {
            k.text(x, y, tr(NAMES[1 - self.block]), 17.5, Medium, k.l.sub);
            k.p.right(x + wide, y, tr(if p.scram.is_some() { "reaktor wyłączony" } else { "automat wyłączony" }), 17.0 * s, Bold, RED);
        }
        if seized { self.seize_twin() }
        58.0 * s
    }

    /// Ile miejsca nad rysunkiem zajmuja zakladki.
    pub(super) fn strip(&self) -> f32 {
        if self.twin.is_none() || self.small && self.menu { 0.0 } else if self.small && !self.upright { 42.0 * self.scale } else { STRIP * self.scale }
    }
    /// Zakladki obu blokow w tym pasie. Klikniecie pokazuje drugi blok.
    pub(super) fn tabs(&mut self, k: &mut Ink, r: R) {
        if self.twin.is_none() { return }
        let s = self.scale;
        k.p.rect(r[0], r[1], r[2], r[3], 0.0, k.l.panel);
        let gap = 8.0 * s;
        let wide = ((r[2] - 3.0 * gap) / 2.0).min(620.0 * s);
        // Na lezacym telefonie jest malo miejsca na rysunek, wiec wszystko stoi w jednym wierszu.
        let flat = r[3] < 50.0 * s;
        for b in 0..2 {
            let q = [r[0] + gap + b as f32 * (wide + gap), r[1] + 2.0 * s, wide, r[3] - 8.0 * s];
            let on = b == self.block;
            k.p.rect(q[0], q[1], q[2], q[3], 8.0 * s, if on || !k.over(q) { k.l.deep } else { k.l.edge });
            k.p.frame(q[0], q[1], q[2], q[3], 8.0 * s, if on { 2.5 } else { 1.5 } * s, if on { ACCENT } else { k.l.edge });
            let (mw, state, c) = self.tab(b, k.l);
            let (x, end, mid) = (q[0] + 14.0 * s, q[0] + q[2] - 14.0 * s, q[1] + q[3] / 2.0);
            let line = mid + if flat { 6.5 } else { -2.0 } * s;
            let e = k.text(x, line, tr(NAMES[b]), 18.5, Bold, if on { ACCENT } else { k.l.text });
            k.p.right(end, line, &mw, 18.5 * s, Bold, k.l.text);
            if flat { k.text(e + 14.0 * s, line, &state, 15.0, Medium, c); } else { k.text(x, mid + 17.0 * s, &state, 15.0, Medium, c); }
            if on && !flat {
                let t = tr("na ekranie");
                if k.p.width(t, 15.0 * s, Regular) + k.p.width(&state, 15.0 * s, Medium) < q[2] - 40.0 * s { k.p.right(end, mid + 17.0 * s, t, 15.0 * s, Regular, k.l.sub) }
            }
            k.mark(q, tr(NAMES[b]));
            if k.hit(q) && !on && !self.menu { return self.swap_block() }
        }
    }
    /// Prad i stan bloku: w projekcie przewidywany prad i cena, a na dyzurze to, co sie w nim dzieje.
    fn tab(&self, b: usize, l: &Look2) -> (String, String, Col) {
        let t = self.twin.as_ref().expect("drugi blok");
        let (plan, check, run) = if b == self.block { (&self.plan, &self.check, &self.run) } else { (&t.plan, &t.check, &t.run) };
        let Some(r) = run else {
            let mw = check.output().map_or("–".into(), |o| num(o.mw, 0));
            return (format!("{mw} MW"), format!("{} {}", num(crate::order::cost(plan), 0), tr("mln zł")), l.sub);
        };
        let p = &r.plant;
        let mw = format!("{} / {} MW", num(p.electric, 0), num(p.full, 0));
        let d = self.run.as_ref().and_then(|r| r.shift.as_ref());
        let team = d.and_then(|d| Some((d.pair.as_ref()?, d)));
        let part = |v: f64| format!("{}%", num(100.0 * v.clamp(0.0, 1.0), 0));
        let (t, c) = match team {
            _ if !p.whole() => (tr("reaktor zniszczony").into(), RED),
            Some((q, d)) if q.sick == b && d.mending().is_some() => if q.calm { (format!("{} {}", tr("naprawa"), part(d.mending().unwrap())), ACCENT) } else { (tr("usterka czeka na naprawę").into(), RED) },
            _ if p.scram.is_some() => (tr("reaktor wyłączony").into(), RED),
            Some((q, d)) if q.sent == b && d.team.is_some() => (format!("{} {}", tr("ekipa sprawdza"), part(1.0 - (d.team.unwrap().1 - p.time) / crate::shift::CHECK)), ACCENT),
            _ if !p.grid => (tr("odłączony od sieci").into(), RED),
            _ => (format!("{} {}", tr(if p.pilot.as_ref().is_some_and(|q| q.flies()) { "program, moc" } else { "moc" }), part(p.power() / p.spec.rated)), GREEN),
        };
        (mw, t, c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::order::{tests::solved, Book, METRO, PASS};
    use crate::shift::DAY;

    fn game(name: &str) -> App {
        let mut a = App::new();
        a.folder = std::env::temp_dir().join(format!("elektrownia-bloki-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&a.folder);
        a
    }
    fn idle(a: &mut App, n: usize) {
        for _ in 0..n { a.frame(&Input { mouse: [-1.0e6; 2], ..Default::default() }, 1920.0, 1080.0, 1.0 / 60.0); }
    }

    /// Od karty, przez projekt obu blokow i odbior, po dyzur, naprawe, ocene i zapis wyniku.
    #[test]
    fn dwa_bloki_od_karty_do_oceny() {
        let mut a = game("cale");
        idle(&mut a, 1);
        a.take(METRO);
        // Dwa gotowce daja za malo pradu.
        assert!(a.twin.is_some() && a.block == 0 && a.plan == sheet(METRO, 0) && a.forecast().1 == Level::Bad);
        a.plan = Plan { name: a.plan.name.clone(), ..solved(METRO) };
        a.changed();
        a.swap_block();
        assert!(a.block == 1 && a.plan == sheet(METRO, 1));
        a.copy_block();
        assert!(a.plan.name == "Aglomeracja, blok 2" && a.plan.items == solved(METRO).items);
        let (paid, limit) = a.bill();
        assert!(a.forecast().1 != Level::Bad && paid <= limit, "{:?} {paid}", a.forecast());
        a.try_out();
        while a.trials.as_ref().unwrap().iter().any(|t| t.done.is_none()) { a.attempt() }
        let all = a.trials.as_ref().unwrap();
        assert!(all.len() == 8 && all.iter().all(|t| t.done.unwrap().good) && all.iter().map(|t| t.block).eq([0, 0, 0, 0, 1, 1, 1, 1]));
        idle(&mut a, 1);

        a.order_duty(5);
        idle(&mut a, 2);
        let r = a.run.as_ref().unwrap();
        let d = r.shift.as_ref().unwrap();
        // Tyle roznicy siec wyrownuje sama.
        assert!(a.block == 0 && a.trials.is_none() && (d.given(&r.plant) - 3000.0).abs() < 90.0, "{}", d.given(&r.plant));
        // Drugi blok zyje tym samym czasem, takze po zamianie, a dyzur i tempo przechodza na ekran.
        a.swap_block();
        idle(&mut a, 5);
        let (r, o) = (a.run.as_ref().unwrap(), a.twin.as_ref().unwrap().run.as_ref().unwrap());
        assert!(r.shift.is_some() && o.shift.is_none() && r.speed == 60.0 && (r.plant.time - o.plant.time).abs() < 1.0e-6 && r.plant.time > 5.0);
        assert_eq!(r.shift.as_ref().unwrap().pair.as_ref().unwrap().here, 1);

        // Znaleziona usterka czeka, az chory blok zejdzie z mocy.
        let sick = r.shift.as_ref().unwrap().pair.as_ref().unwrap().sick;
        if a.block != sick { a.swap_block() }
        let r = a.run.as_mut().unwrap();
        let d = r.shift.as_mut().unwrap();
        d.from = 0.0;
        d.send(d.fault, r.plant.time);
        let far = |a: &mut App, h: f32| { a.message = None; for _ in 0..(h * 60.0) as usize { a.turn(1.0) } };
        far(&mut a, 0.5);
        let state = |a: &App| { let d = a.run.as_ref().unwrap().shift.as_ref().unwrap(); (d.mending(), d.fixed.is_some()) };
        assert_eq!(state(&a), (Some(0.0), false));
        a.run.as_mut().unwrap().plant.target = 0.05;
        // Naprawa trwa takze wtedy, gdy na ekranie jest zdrowy blok.
        a.swap_block();
        far(&mut a, 1.0);
        assert!(state(&a).0.is_some_and(|p| p > 0.1 && p < 0.3), "{:?}", state(&a));
        far(&mut a, 4.0);
        assert_eq!(state(&a), (None, true));

        for r in [a.run.as_mut().unwrap(), a.twin.as_mut().unwrap().run.as_mut().unwrap()] { r.plant.time = DAY - 0.05 }
        idle(&mut a, 3);
        let d = a.run.as_ref().unwrap().shift.as_ref().unwrap();
        assert!(d.done && d.score() < 100 && !a.folder.join("dyzur.txt").exists());
        assert_eq!(a.deals().0[METRO], d.score());
        assert_eq!(a.deals().done(METRO), d.score() >= PASS);
        assert!(Book::load(&store::read(&a.folder.join("zlecenia.txt")).unwrap()).0[METRO] > 0);
        let _ = std::fs::remove_dir_all(&a.folder);
    }

    /// Malutki blok obok wielkiego: panel i odmowa podaja liczbe z obu zakladek, a sama proba tez by go nie przepuscila.
    #[test]
    fn malutki_blok_nie_przechodzi() {
        use crate::trial::Case;
        let mut a = game("malutki");
        idle(&mut a, 1);
        a.take(METRO);
        a.plan = Plan { name: a.plan.name.clone(), ..solved(crate::order::TOWN) };
        a.changed();
        for block in [0, 1] {
            assert_eq!(a.block, block);
            let (_, level, why) = a.forecast();
            let why = why.unwrap();
            assert!(level == Level::Bad && why.starts_with("Blok 1 da tylko 4") && why.contains("Każdy blok musi dać co najmniej 1200 MW."), "{why}");
            a.message = None;
            a.try_out();
            assert!(a.trials.is_none() && why.starts_with(&a.message.as_ref().unwrap().0), "{:?}", a.message);
            a.swap_block();
        }
        let mut t = a.exams().into_iter().find(|t| t.case == Case::Full && t.block == 0).unwrap();
        while t.done.is_none() { t.go(60.0) }
        let d = t.done.unwrap();
        assert!(!d.good && d.mw > 440.0, "{d:?}");
        // Dwa gotowce sa za slabe razem, ale kazdy z osobna wystarcza.
        a.plan = sheet(METRO, 0);
        a.changed();
        assert!(a.puny().is_none() && a.barred().is_none());
        let _ = std::fs::remove_dir_all(&a.folder);
    }

    /// Widok 3D dostaje blok 1, takze gdy na koncu dyzuru widac drugi, a wlasnej strony takie zlecenie nie ma.
    #[test]
    fn zaliczone_dwa_bloki_sa_w_3d() {
        for n in [crate::order::ISLE, METRO] {
            let mut a = game(&format!("pokaz-{n}"));
            idle(&mut a, 1);
            a.take(n);
            a.swap_block();
            a.plan.name = "Drugi".into();
            a.settle(n, 90, false);
            assert_eq!(a.built(n).unwrap().plan.name, sheet(n, 0).name);
            assert!(!a.offers(n));
            let _ = std::fs::remove_dir_all(&a.folder);
        }
    }

    /// Praca przy obu blokach wraca po zamknieciu gry, a pliku, ktorego nie da sie uzyc, gra nie zastepuje po cichu.
    #[test]
    fn oba_bloki_sie_zapisuja() {
        let mut a = game("zapis");
        idle(&mut a, 1);
        a.take(METRO);
        let name = |a: &mut App, t: &str| { a.plan.name = t.into(); a.frame(&Input { mouse: [-1.0e6; 2], released: true, ..Default::default() }, 1920.0, 1080.0, 1.0 / 60.0); };
        name(&mut a, "Pierwszy");
        a.swap_block();
        name(&mut a, "Drugi");
        a.set_program(Some(Program { on: true, text: "def krok(e):\n    e.moc_zadana = 0.77\n".into(), own: None }));
        // Zmiana w bloku, ktorego nie widac, zapisuje sie razem z tym na ekranie.
        a.swap_block();
        a.twin.as_mut().unwrap().plan.name = "Drugi po zmianie".into();
        name(&mut a, "Pierwszy po zmianie");
        // Drugie zlecenie nie rusza tych plikow.
        a.take(crate::order::TOWN);
        assert!(a.twin.is_none() && a.block == 0);
        let mut b = App::new();
        b.folder = a.folder.clone();
        b.take(METRO);
        assert!(b.plan.name == "Pierwszy po zmianie" && b.plan.program.is_none());
        b.swap_block();
        assert!(b.plan.name == "Drugi po zmianie" && b.plan.program.as_ref().is_some_and(|p| p.text.contains("0.77")));
        // Cofnij dziala w kazdym bloku osobno.
        let mine = b.plan.clone();
        b.copy_block();
        assert_ne!(b.plan.items, vec![]);
        b.swap_block();
        b.back();
        assert_eq!(b.plan.name, "Pierwszy po zmianie");
        b.swap_block();
        b.back();
        assert_eq!(b.plan, mine);

        let file = a.sheet_of(METRO, 1);
        assert!(file.ends_with("zlecenie-8-blok-2.txt"));
        a.open(Plan::preset(Fuel::Pool));
        std::fs::write(&file, "zepsute").unwrap();
        a.take(METRO);
        assert_eq!(a.twin.as_ref().unwrap().plan, sheet(METRO, 1));
        let left = std::fs::read_dir(&a.folder).unwrap().flatten().filter(|e| std::fs::read_to_string(e.path()).is_ok_and(|t| t.contains("zepsute")) && e.path() != file).count();
        assert_eq!(left, 1, "kopia nieczytelnego pliku");
        let _ = std::fs::remove_dir_all(&a.folder);
    }

    /// Zakladki dzialaja na kazdym ekranie, w projekcie i na dyzurze, a napisy sie w nich mieszcza.
    #[test]
    fn zakladki_na_kazdym_ekranie() {
        for (w, h, dpi) in [(1920.0, 1080.0, 1.0), (1366.0, 768.0, 1.0), (1080.0, 2340.0, 3.0), (2340.0, 1080.0, 3.0), (720.0, 1600.0, 2.0), (1334.0, 750.0, 2.0)] {
            let mut a = game(&format!("ekran-{w}"));
            a.dpi = dpi;
            let show = |a: &mut App, i: Input| { a.frame(&Input { touch: dpi > 1.0, ..i }, w, h, 1.0 / 60.0); };
            show(&mut a, Input { mouse: [-1.0e6; 2], ..Default::default() });
            a.take(METRO);
            a.run = None;
            for duty in [false, true] {
                if duty { a.order_duty(5) }
                show(&mut a, Input { mouse: [-1.0e6; 2], ..Default::default() });
                let f = a.field(w, h);
                let at = |b: f32| [f[0] + f[2] * 0.25 * (1.0 + 1.6 * b), f[1] - a.strip() / 2.0];
                for (b, at) in [(1, at(1.0)), (0, at(0.0))] {
                    show(&mut a, Input { mouse: at, pressed: true, left: true, ..Default::default() });
                    show(&mut a, Input { mouse: at, released: true, tap: true, ..Default::default() });
                    assert_eq!(a.block, b, "{w}x{h}, dyzur: {duty}");
                }
                for b in 0..2 {
                    let s = a.scale;
                    let wide = ((f[2] - 24.0 * s) / 2.0).min(620.0 * s) - 28.0 * s;
                    let (mw, state, _) = a.tab(b, &WORK);
                    let mut p = crate::paint::Paint::new();
                    // Najdluzszy opis stanu w obu jezykach.
                    let long = [state.as_str(), "usterka czeka na naprawę", "fault waiting for repair"].map(|t| p.width(t, 15.0 * s, Medium)).into_iter().fold(0.0, f32::max);
                    assert!(p.width(tr(NAMES[b]), 18.5 * s, Bold) + p.width(&mw, 18.5 * s, Bold) + 8.0 * s + if w > h && dpi > 1.0 { long + 14.0 * s } else { 0.0 } < wide && long < wide, "{w}x{h}: {mw} {state}");
                }
            }
            let _ = std::fs::remove_dir_all(&a.folder);
        }
    }
    /// Program w bloku, ktorego nie widac, sam wzywa ekipe do siebie i schodzi z mocy na czas naprawy.
    #[test]
    fn program_w_drugim_bloku_wzywa_ekipe() {
        let mut a = game("ekipa");
        idle(&mut a, 1);
        a.take(METRO);
        a.plan = Plan { name: a.plan.name.clone(), ..solved(METRO) };
        a.changed();
        let first = a.plan.clone();
        a.swap_block();
        let text = "def krok(e):\n    if e.czas > 1200 and e.ekipa == '' and not e.naprawione:\n        e.ekipa = 'Pompa chłodząca'\n    e.moc_zadana = 1\n    if e.ekipa != '' and e.czas > 3000:\n        e.moc_zadana = 0.05\n";
        a.plan = Plan { name: a.plan.name.clone(), program: Some(Program { on: true, text: text.into(), own: None }), ..first };
        a.changed();
        a.swap_block();
        a.order_duty(5);
        let d = a.run.as_mut().unwrap().shift.as_mut().unwrap();
        (d.fault, d.from) = (crate::shift::Place::Cooling, 600.0);
        d.pair.as_mut().unwrap().sick = 1;
        let mut came = false;
        for _ in 0..340 {
            a.turn(1.0);
            let d = a.run.as_ref().unwrap().shift.as_ref().unwrap();
            if let Some(t) = d.team {
                came = true;
                let q = d.pair.as_ref().unwrap();
                assert!(t.0 == crate::shift::Place::Cooling && q.sent == 1 && q.here == 0);
                assert!(a.run.as_ref().unwrap().plant.crew.unwrap().at.is_none());
            }
            if d.fixed.is_some() { break }
        }
        let d = a.run.as_ref().unwrap().shift.as_ref().unwrap();
        assert!(came && d.fixed.is_some() && d.wrong == 0 && d.piloted, "{came} {:?} {}", d.fixed, d.wrong);
        let _ = std::fs::remove_dir_all(&a.folder);
    }
    /// Dwa programy, ktore nie wiedza o sobie, razem trafiaja w zapotrzebowanie, a gdy jeden blok przejmie gracz, drugi go odciaza.
    #[test]
    fn programy_dziela_sie_miastem() {
        for ready in [0, 1] {
            let mut a = game(&format!("programy-{ready}"));
            idle(&mut a, 1);
            a.take(METRO);
            let program = Program { on: true, text: crate::pilot::READY[ready].text[0].into(), own: None };
            a.plan = Plan { name: a.plan.name.clone(), program: Some(program), ..solved(METRO) };
            a.changed();
            let first = a.plan.clone();
            a.swap_block();
            a.plan = Plan { name: a.plan.name.clone(), ..first };
            a.changed();
            a.order_duty(5);
            a.run.as_mut().unwrap().shift.as_mut().unwrap().from = f64::INFINITY;
            let gap = |a: &App| { let r = a.run.as_ref().unwrap(); let d = r.shift.as_ref().unwrap(); (d.given(&r.plant) - d.demand(r.plant.time)) / d.full };
            for n in 0..60 {
                a.turn(1.0);
                assert!(n < 15 || gap(&a).abs() < crate::shift::SLACK, "program {ready}, minuta {n}: {}", gap(&a));
            }
            // Gracz zatrzymuje jeden blok, a program w drugim dodaje mocy.
            a.set_program(None);
            a.run.as_mut().unwrap().plant.target = 0.6;
            for _ in 0..30 { a.turn(1.0) }
            let o = &a.twin.as_ref().unwrap().run.as_ref().unwrap().plant;
            assert!(o.power() > 0.97 * o.spec.rated, "program {ready}: {}", o.power() / o.spec.rated);
            let _ = std::fs::remove_dir_all(&a.folder);
        }
    }
}
