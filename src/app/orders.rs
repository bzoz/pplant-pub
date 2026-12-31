//! Zlecenia na ekranie: karty w menu, odbior w projekcie i dyzur na wlasnej elektrowni.

use super::*;
use crate::order::{Book, PASS, RISKY};
use crate::plan::Brake;
use super::growth::Start;
use crate::shift::{Place, Shift};
use crate::trial::{Case, Trial};

/// Komunikat na poczatku zlecenia.
pub(super) const TASK: &str = "Zaprojektuj elektrownię o zamówionej mocy i zmieść się w cenie. Gdy będzie gotowa, naciśnij Odbiór.";
pub(super) const TASK_SHORT: &str = "Dopasuj moc i cenę do zlecenia, a potem naciśnij Odbiór.";
/// Wysokosc wiersza na liscie prob.
pub(super) const EXAM: f32 = 25.0;
/// Ostrzezenie na odbiorze i na poczatku dyzuru.
pub(super) const HIRED: &str = "Steruje program, więc to będzie wynik programu i zlecenia nie zaliczy. Żeby je zaliczyć, wyłącz go na stronie Program.";

impl App {
    fn ledger(&self, program: bool) -> std::path::PathBuf {
        self.folder.join(if program { "zlecenia-wyniki-programu.txt" } else { "zlecenia.txt" })
    }
    pub fn deals(&self) -> Book {
        Book::load(&store::read(&self.ledger(false)).unwrap_or_default())
    }
    /// Najlepsze wyniki programow. Niczego nie zaliczaja i nie daja premii.
    pub fn feats(&self) -> Book {
        Book::load(&store::read(&self.ledger(true)).unwrap_or_default())
    }
    /// Projekt zlecenia ma wlasny plik, zeby nie mieszal sie z projektami gracza. Drugi blok ma osobny.
    pub(super) fn sheet_of(&self, n: usize, block: usize) -> std::path::PathBuf {
        let end = if block == 0 { "" } else { "-blok-2" };
        self.folder.join(format!("zlecenie-{}{end}.txt", ORDERS[n].slot + 1))
    }
    /// Trwajace zlecenie. To z lekcji jest na niby, wiec niczego nie zapisuje.
    pub(super) fn deal(&self) -> Option<usize> {
        self.order.filter(|_| self.lesson.is_none())
    }
    /// Czemu miasto nie zacznie nawet odbioru.
    pub fn refusal(&self) -> Option<&'static str> {
        self.turned_down(&self.plan, &self.check)
    }
    pub(super) fn turned_down(&self, plan: &Plan, check: &Check) -> Option<&'static str> {
        if !check.ready() { return Some("Projekt jest niepełny") }
        // Hel nie rozsadzi budynku, a promieniotworczosc trzymaja same kule. RBMK nigdy nie mial pelnej obudowy i miasto o tym wie.
        if !check.spec.is_some_and(|s| s.contained || s.gas.is_some() || s.tips > 0.0) { return Some("Miasto wymaga szczelnej obudowy wokół całego zbiornika.") }
        if plan.pinched() { return Some("Zbiornik jest za wąski na ten rdzeń. Zostaw po metrze z każdej strony, żeby woda miała którędy opadać.") }
        if check.spec.is_some_and(|s| s.cramped()) { return Some("Obudowa jest za mała na ten rdzeń. Miasto chce takiej, której ciśnienie nie rozszczelni.") }
        let fuel = self.order.map_or(Fuel::Bwr, |n| ORDERS[n].fuel);
        plan.first(Kind::Core).is_some_and(|c| c.fuel != fuel).then_some("Miasto zamówiło inny rodzaj reaktora.")
    }
    /// O ile powiekszyc obudowe, zeby wytrzymala najwiekszy wyciek. Pusto, gdy wystarcza.
    pub(super) fn roomier(plan: &Plan, check: &Check) -> Option<String> {
        let [w, h] = check.spec.and_then(|k| plan.snugger(&k))?;
        Some(tr("Poszerz ją o {} albo podwyższ o {}.").replacen("{}", &length(w), 1).replacen("{}", &length(h), 1))
    }
    /// Telefon: jednym zdaniem, czego brakuje do odbioru.
    fn snag(&self) -> Option<String> {
        self.order?;
        if !self.check.ready() { return Some(tr(self.check.notes.iter().find(|n| n.0 == Level::Bad).map_or("Projekt jest niepełny", |n| &n.1)).into()) }
        let (_, level, why) = self.forecast();
        if let Some(t) = why.filter(|_| level == Level::Bad) { return Some(t.split_inclusive(". ").next().unwrap_or(&t).trim().into()) }
        if let Some(t) = self.barred() { return Some(t) }
        let (paid, limit) = self.bill();
        (paid > limit).then(|| tr("Elektrownia kosztuje jeszcze za dużo.").into())
    }
    /// Telefon: co gracz trzyma w rece i co ma z tym zrobic.
    fn grip(&self) -> Option<String> {
        let (name, how) = match self.tool {
            Tool::Place(Kind::Wall) => (Kind::Wall.name(), "Przeciągnij od jednego końca do drugiego."),
            Tool::Place(k) if k.inline() => (self.called(k).0, "Przeciągnij na rurę."),
            Tool::Place(k) => (self.called(k).0, "Przeciągnij na rysunek."),
            Tool::Pipe => ("Rura", if self.trace.is_some() { "Stuknij przyłącze, do którego ma dojść." } else { "Stuknij przyłącze, od którego ma iść." }),
            _ => return None,
        };
        Some(format!("{}: {}. {}", tr("Trzymasz"), tr(name), tr(how)))
    }
    pub fn strip_words(&self) -> Option<String> {
        self.grip().or_else(|| self.snag()).or_else(|| self.hurdle())
    }
    /// Telefon: przy zaznaczonym elemencie zamiast Sprawdz sa Wlasciwosci, wiec powod szarego Uruchom stoi na rysunku takze poza zleceniem.
    fn hurdle(&self) -> Option<String> {
        self.chosen.filter(|_| !self.check.ready())?;
        Some(tr(self.check.notes.iter().find(|n| n.0 == Level::Bad).map_or("Projekt jest niepełny", |n| &n.1)).into())
    }
    /// Czy przez te uwage nie da sie uruchomic elektrowni.
    pub(super) fn obstacle(&self, t: &str) -> bool {
        self.check.notes.iter().any(|n| n.0 == Level::Bad && t.starts_with(n.1.as_str()))
    }
    /// Wszystko, przez co Uruchom jest szare, tuz pod wlasciwosciami zaznaczonego elementu. Zwraca, gdzie sie skonczylo.
    pub(super) fn obstacles(&self, k: &mut Ink, x: f32, mut y: f32, wide: f32) -> f32 {
        let (s, l) = (self.scale, k.l);
        k.text(x, y, tr("Czemu nie można uruchomić"), 21.0, Bold, l.text);
        y += 34.0 * s;
        let all: Vec<&str> = self.check.notes.iter().filter(|n| n.0 == Level::Bad).map(|n| n.1.as_str()).collect();
        for t in if all.is_empty() { vec!["Projekt jest niepełny"] } else { all } {
            let t = if self.magic() && t == "Brak rdzenia" { "Brak źródła ciepła" } else { t };
            k.p.disc(x + 7.0 * s, y - 6.0 * s, 6.0 * s, RED);
            y = k.p.wrap(x + 26.0 * s, y, wide - 26.0 * s, tr(t), 17.5 * s, l.text) + 9.0 * s;
        }
        y + 18.0 * s
    }
    /// Telefon: pasek pod liczbami zlecenia. Panel z reszta uwag jest schowany, a powod ma byc widoczny od razu.
    pub(super) fn why_strip(&self, k: &mut Ink, w: f32, h: f32) {
        if self.run.is_some() || self.lesson.is_some() || self.drawer.is_some() || self.trials.is_some() { return }
        let Some(t) = self.strip_words() else { return };
        let held = self.tool != Tool::Select;
        let (s, f) = (self.scale, self.field(w, h));
        // Na lezacym telefonie wolny jest prawy gorny rog, nad chlodnia.
        let one = k.p.width(&t, 16.5 * s, Regular) + 50.0 * s;
        let wide = one.min(if self.upright { f[2] - 20.0 * s } else { 250.0 * s });
        let tall = k.p.wrap(0.0, -1.0e5, wide - 44.0 * s, &t, 16.5 * s, LINE) + 1.0e5 + 16.0 * s;
        let (x, y) = (if self.upright { f[0] + 10.0 * s } else { f[0] + f[2] - wide - 10.0 * s }, f[1] + 8.0 * s);
        k.p.rect(x, y, wide, tall, 9.0 * s, alpha(INK, 0.92));
        k.p.disc(x + 16.0 * s, y + 18.0 * s, 5.0 * s, if held { ACCENT } else { RED });
        k.p.wrap(x + 32.0 * s, y + 24.0 * s, wide - 44.0 * s, &t, 16.5 * s, LINE);
    }
    /// Otwiera zlecenie tam, gdzie gracz skonczyl. Gdy jeszcze nic nie narysowal, zaczyna od jego elektrowni z poprzedniego zlecenia.
    pub fn take(&mut self, n: usize) {
        // Najpierw stary projekt, bo to moze byc to samo zlecenie.
        self.put_by();
        if ORDERS[n].blocks == 1 && !self.begun(n) { return self.set_out(n, if self.own(n).is_some() { Start::Own } else { Start::Ready }) }
        let roots = self.roots_of(n);
        let first = self.drawn_up(n, 0, roots.as_ref());
        let other = (ORDERS[n].blocks > 1).then(|| Box::new(Twin::new(self.drawn_up(n, 1, None))));
        self.enter_order(n, first, roots);
        self.twin = other;
        self.message = Some((self.terse(TASK, TASK_SHORT).into(), 14.0));
        if self.twin.is_some() { self.message = Some((tr("Zaprojektuj dwa bloki, które razem dadzą zamówioną moc. Między blokami przełączasz się u góry. Gdy oba będą gotowe, naciśnij Odbiór.").to_string() + " " + &self.quota(n), 14.0)) }
    }
    /// Kladzie rysunek zlecenia na stole; `roots` to elektrownia, ktora gracz rozbudowuje.
    pub(super) fn enter_order(&mut self, n: usize, plan: Plan, roots: Option<Plan>) {
        self.open(plan);
        (self.order, self.roots) = (Some(n), roots);
        self.tool = Tool::Select;
        self.real = false;
    }
    /// Zapisany rysunek bloku albo to, od czego zaczyna sie zlecenie.
    fn drawn_up(&mut self, n: usize, block: usize, roots: Option<&Plan>) -> Plan {
        let text = store::read(&self.sheet_of(n, block)).unwrap_or_default();
        let all = Plan::load(&text);
        // Pliku, ktorego nie da sie odczytac, gra nie zastepuje po cichu.
        if !text.is_empty() && all.is_err() { self.rescue_file(&text) }
        all.unwrap_or_else(|_| roots.cloned().unwrap_or_else(|| blocks::sheet(n, block)))
    }
    /// Napis na przycisku, ktory zaczyna rysunek od nowa.
    pub(super) fn anew(&self) -> &'static str {
        if self.roots.is_some() { "Zacznij od swojej elektrowni" } else { "Zacznij od gotowca" }
    }
    /// Od nowa z gotowca, a w rozbudowie od elektrowni, od ktorej sie zaczela. Cofnij przywraca poprzedni rysunek.
    pub(super) fn restart(&mut self, n: usize) {
        self.mark();
        let fresh = if self.lesson.is_some() { crate::order::drill(n) } else { self.roots.clone().unwrap_or_else(|| blocks::sheet(n, self.block)) };
        self.plan = Plan { name: self.plan.name.clone(), program: self.plan.program.clone(), ..fresh };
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
        if let Some(v) = self.lesson.as_ref().and_then(|l| l.purse(&self.plan)) { return v }
        match self.order {
            // W rozbudowie placi sie za roznice, ze stara elektrownia nic juz nie kosztuje.
            Some(n) if self.roots.is_some() => (crate::order::growth(self.roots.as_ref().unwrap(), &self.plan), self.deals().grow(n)),
            // Premia gracza nie zmienia lekcji, ktora podaje budzet w tekscie.
            Some(n) => (crate::order::cost(&self.plan) + self.twin.as_ref().map_or(0.0, |t| crate::order::cost(&t.plan)), if self.deal().is_some() { self.deals().budget(n) } else { ORDERS[n].budget }),
            None => (crate::trial::cost(&self.plan), crate::trial::BUDGET + if crate::trial::Case::fitted(&self.check).is_empty() { 0.0 } else { crate::trial::MORE }),
        }
    }
    /// Czy na rysunku widac ceny: w zleceniu i w lekcji, ktora daje pieniadze na pompy.
    pub(super) fn priced(&self) -> bool {
        self.order.is_some() || self.lesson.as_ref().is_some_and(|l| l.purse(&self.plan).is_some())
    }
    /// Co jest w rachunku.
    pub(super) fn bill_name(&self) -> &'static str {
        if self.twin.is_some() { "Cena obu bloków" } else if self.roots.is_some() { "Rozbudowa" } else { "Cała elektrownia" }
    }
    /// Ile miejsca zajma uwagi do projektu, z pochwalami albo bez: w wierszu miesci sie ok. 34 znakow.
    pub(super) fn wordy(&self, good: bool) -> f32 {
        self.remarks(false).iter().filter(|n| good || n.0 != Level::Good).map(|n| 24.0 * (tr(&n.1).chars().count() as f32 / 34.0).ceil() + 9.0).sum()
    }
    /// Cennik w panelu projektu: najdrozsze elementy albo wszystkie. Klikniecie zaznacza element.
    /// `low`: dokad moze siegac tresc nad lista prob; gdy uwag jest duzo, zostaje z cennika sam przycisk.
    pub(super) fn price_list(&mut self, k: &mut Ink, x: f32, mut y: f32, wide: f32, low: f32) -> f32 {
        const SHORT: usize = 4;
        let (s, l) = (self.scale, k.l);
        // Nad uwagami stoja naglowek, moc rdzenia i tabela, ile kto odbierze.
        let table = if self.check.room.iter().any(|v| (v - 1.0).abs() > 0.05) { 180.0 } else { 0.0 };
        let tight = !self.small && y + (SHORT as f32 * 28.0 + 130.0 + table + self.wordy(false)) * s > low;
        let all = self.roots.as_ref().map_or_else(|| crate::order::prices(&self.plan), |was| crate::order::upgrades(was, &self.plan));
        // W rozbudowie zasada stoi nad cennikiem, bo bez niej liczby nic nie mowia.
        if self.roots.is_some() && !(tight && !self.prices) { y = k.p.wrap(x, y, wide, tr(growth::TERMS), 16.5 * s, l.sub) + 10.0 * s }
        let shown = if self.prices { all.len() } else if tight { 0 } else { SHORT.min(all.len()) };
        for &(kind, n, v) in &all[..shown] {
            let r = [x - 8.0 * s, y - 20.0 * s, wide + 16.0 * s, 28.0 * s];
            if k.over(r) { k.p.rect(r[0], r[1], r[2], r[3], 5.0 * s, l.edge) }
            let name = tr(self.called(kind).0);
            k.text(x, y, &if n > 1 { format!("{name} × {n}") } else { name.into() }, 17.5, Regular, l.sub);
            k.p.right(x + wide, y, &num(v, 0), 17.5 * s, Medium, l.text);
            if k.hit(r) && !self.menu { self.chosen = self.plan.first(kind).map(|i| i.id) }
            y += 28.0 * s;
        }
        if all.len() > SHORT || shown < all.len() {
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
    /// Przewidywany prad wobec zamowionego: liczba, czy wystarczy i co go ogranicza.
    pub fn forecast(&self) -> (String, Level, Option<String>) {
        let (Some(o), Some(n)) = (self.check.output(), self.order) else { return ("–".into(), Level::Bad, None) };
        let want = ORDERS[n].mw;
        let gas = self.check.spec.is_some_and(|k| k.gas.is_some());
        let sign = if o.brake == Brake::Fuel { "< " } else { "" };
        // Za slaba proznia nie znaczy, ze pradu nie bedzie wcale: na mniejszej mocy elektrownia dziala.
        let held = if o.mw == 0.0 && self.twin.is_none() { self.check.held() } else { 0.0 };
        let mw = format!("{sign}{} MW", num(o.mw.max(held), 0));
        if self.twin.is_some() {
            // Tu liczy sie suma, a jeden blok moze byc slabszy, byle nie za bardzo.
            let all = o.mw + self.rest();
            let weak = (o.brake != Brake::Core && o.mw < 0.97 * o.best).then(|| tr(o.brake.why(gas)));
            let lack = (all < want).then(|| format!("{} {} MW.", tr("Oba bloki razem dadzą za mało prądu. Brakuje:"), num((want - all).max(1.0), 0)));
            let tight = (lack.is_none() && all < 1.01 * want).then(|| tr("Mocy jest na styk. Mały zapas się przyda.").to_string());
            let puny = self.puny();
            let bad = all < want || puny.is_some();
            let why = [puny, lack, tight, weak.map(String::from)].into_iter().flatten().collect::<Vec<_>>().join(" ");
            return (mw, if bad { Level::Bad } else if why.is_empty() { Level::Good } else { Level::Warn }, Some(why).filter(|t| !t.is_empty()));
        }
        let bare = matches!(o.brake, Brake::Generator | Brake::Fuel);
        if !bare && o.mw >= want {
            // Tyle model potrafi roznic sie od przewidywania; hel nagrzewa sie najdluzej.
            return if o.mw < if gas { 1.02 } else { 1.01 } * want { (mw, Level::Warn, Some(tr("Mocy jest na styk. Mały zapas się przyda.").into())) } else { (mw, Level::Good, None) };
        }
        let mut why = vec![];
        if o.best < want { why.push(format!("{} {} MW.", tr("Rdzeń daje za mało ciepła. Nawet gdy reszta za nim nadąży, prądu będzie najwyżej ok."), num(o.best, 0))) }
        // Drobna strata nie jest powodem, dopoki brakuje samego ciepla.
        if o.brake != Brake::Core && (bare || o.best >= want || o.mw < 0.97 * o.best) { why.push(tr(o.brake.why(gas)).into()) }
        if o.mw == 0.0 && !bare { why.push(tr(if held > 0.0 { "Tyle da na mniejszej mocy, bo na pełnej automat wyłączy reaktor." } else { "Automat wyłączy reaktor." }).into()) }
        (mw, Level::Bad, Some(why.join(" ")))
    }
    /// Telefon: prad i cena wobec zamowienia oraz Odbior. Liczby otwieraja szuflade, w ktorej jest reszta.
    pub(super) fn order_bar(&mut self, k: &mut Ink, r: R, n: usize) {
        let s = self.scale;
        let (paid, limit) = self.bill();
        let (mut mw, level, _) = self.forecast();
        if self.twin.is_some() { mw = num(self.check.output().map_or(0.0, |o| o.mw) + self.rest(), 0) }
        let go = [r[0] + r[2] - 118.0 * s, r[1], 118.0 * s, r[3]];
        let half = (go[0] - r[0] - 12.0 * s) / 2.0;
        let bill = trials::budget(paid, limit);
        let power = format!("{} / {} MW", mw.trim_end_matches(" MW"), num(ORDERS[n].mw, 0));
        for (n, (name, v, bad)) in [("Prąd", power, level == Level::Bad), ("Cena", bill, paid > limit)].into_iter().enumerate() {
            // Cena jest dluzsza od mocy.
            let x = r[0] + 4.0 * s + n as f32 * (half - 20.0 * s);
            k.text(x, r[1] + 15.0 * s, tr(name), 15.0, Medium, k.l.sub);
            let free = half + if n == 0 { -28.0 } else { 14.0 } * s;
            let px = 18.0 * s * (free / k.p.width(&v, 18.0 * s, Bold)).min(1.0);
            k.p.text(x, r[1] + 37.0 * s, &v, px, Bold, if bad { RED } else { k.l.text });
        }
        if k.hit([r[0], r[1], 2.0 * half, r[3]]) { self.drawer = (self.drawer != Some(Side::Right)).then_some(Side::Right) }
        if k.button(go, tr("Odbiór"), self.check.ready()) { self.try_out() }
    }
    /// Proby, ktore zrobi miasto; zwraca, gdzie sie koncza.
    pub(super) fn exam_list(&self, k: &mut Ink, x: f32, mut y: f32, n: usize) -> f32 {
        let s = self.scale;
        k.text(x, y, tr(if self.twin.is_some() { "Przy odbiorze każdy blok przejdzie:" } else { "Przy odbiorze miasto sprawdzi:" }), 17.5, Medium, k.l.sub);
        for c in ORDERS[n].cases {
            y += EXAM * s;
            k.p.disc(x + 7.0 * s, y - 5.5 * s, 3.5 * s, k.l.sub);
            let least = if self.twin.is_some() && *c == Case::Full { format!(", min. {} MW", num(ORDERS[n].floor(), 0)) } else { String::new() };
            k.text(x + 26.0 * s, y, &format!("{}{least}", tr(c.name())), 16.5, Regular, k.l.text);
        }
        y
    }
    pub(super) fn exams(&self) -> Vec<Trial> {
        match self.order {
            // Kazdy blok zdaje osobno i ma dac swoja czesc, a miasto patrzy na ich wspolna moc.
            Some(n) if self.twin.is_some() => {
                let t = self.twin.as_ref().unwrap();
                let (a, b) = if self.block == 0 { (&self.check, &t.check) } else { (&t.check, &self.check) };
                let mut second = Trial::some(b, ORDERS[n].cases, ORDERS[n].floor());
                for t in &mut second { t.block = 1 }
                Trial::some(a, ORDERS[n].cases, ORDERS[n].floor()).into_iter().chain(second).collect()
            }
            Some(n) => Trial::some(&self.check, ORDERS[n].cases, ORDERS[n].mw),
            None => Trial::all(&self.check),
        }
    }
    /// Dyzur we wlasnej elektrowni: miasto chce tyle, ile zamowilo.
    pub fn order_duty(&mut self, seed: u64) {
        let Some(n) = self.order else { return };
        if ORDERS[n].blocks > 1 { return self.twin_duty(n, seed) }
        self.trials = None;
        self.start();
        let bypass = self.check.bypass;
        let Some(r) = &mut self.run else { return };
        let mut d = Shift::new(seed, ORDERS[n].mw).fit(&r.plant.spec);
        // Nie moze przeciekac zawor, ktorego nie ma.
        if d.fault == Place::Bypass && !bypass { d.fault = Place::Gauge }
        r.plant.target = (d.full / r.plant.electric.max(1.0)).clamp(0.05, 1.0);
        // Program nie ma jak ratowac rdzenia, a w lekcji o budowaniu ma byc zwykla doba.
        let risky = self.lesson.is_none() && ORDERS[n].mw >= RISKY && r.plant.pilot.is_none();
        // Zepsuta pompa przychodzi takze w mniejszych zleceniach, ale nie w pierwszym.
        let flaky = self.lesson.is_none() && n != crate::order::TOWN && r.plant.pilot.is_none();
        let d = if risky { d.risky(seed, &r.plant.spec) } else { d };
        let d = if flaky { d.flaky(seed, &r.plant).stormy(seed, bypass, &r.plant.spec).sunny(seed, &r.plant.spec).freed(&r.plant) } else { d };
        // W pierwszym zleceniu i w lekcji miasto trzyma sie prognozy, a usterka jest jedna.
        let hard = self.lesson.is_none() && n != crate::order::TOWN;
        let d = if hard { d.moody(seed) } else { d };
        // Program nie dostaje naglych awarii, wiec w duzych zleceniach zawsze ma dwie usterki.
        let two = hard && ORDERS[n].mw >= RISKY;
        r.shift = Some(if two { d.doubled(seed, r.plant.pilot.is_some(), bypass, &r.plant.spec) } else { d });
        r.speed = 60.0;
        let bare = flaky && !bypass && r.plant.spec.gas.is_none();
        // W lekcji to samo mowi karta.
        if self.lesson.is_some() { return }
        let t = self.terse("Elektrownia przyjęta. Jest 18:00: prowadź prąd za żółtą linią na dole. W ciągu doby coś się zepsuje, a wskaźniki mogą kłamać.", "Prowadź prąd za żółtą linią. Coś się zepsuje, a wskaźniki mogą kłamać.");
        self.message = Some((t.into(), 14.0));
        let (hard, two) = (hard && !self.small, two && !self.small);
        if let Some(m) = self.message.as_mut().filter(|_| risky) { m.0 += &format!(" {}", tr("Może też przyjść nagła awaria.")) }
        if let Some(m) = self.message.as_mut().filter(|_| hard) { m.0 += &format!(" {}", tr("Linia to tylko prognoza: prawdziwe miasto czasem chce więcej albo mniej.")); m.1 = 20.0 }
        if let Some(m) = self.message.as_mut().filter(|_| two) { m.0 += &format!(" {}", tr("Usterki mogą być dwie.")) }
        if let Some(m) = self.message.as_mut().filter(|_| bare) { m.0 += &format!(" {}", tr("Bez obejścia turbiny blok zgaśnie, jeśli burza zerwie linie.")); m.1 = 20.0 }
        self.swelter();
        self.forewarn();
    }
    /// Gdy na dyzur w zleceniu wchodzi program, gra mowi od razu, co to znaczy.
    fn forewarn(&mut self) {
        if self.steered() { self.message = Some((tr(HIRED).into(), 14.0)) }
    }
    /// Dyzur w obu blokach naraz: na poczatku dziela sie praca po rowno, wedlug swojej mocy.
    fn twin_duty(&mut self, n: usize, seed: u64) {
        if self.block == 1 { self.swap_block() }
        self.trials = None;
        self.start();
        if !self.start_twin() { self.run = None }
        let Some((r, t)) = self.run.as_mut().zip(self.twin.as_mut()) else { return };
        let Some(o) = &mut t.run else { return };
        let mut d = Shift::twins(seed, ORDERS[n].mw, [&r.plant.spec, &o.plant.spec]);
        let q = d.pair.as_mut().expect("dwa bloki");
        q.rest = o.plant.electric;
        if d.fault == Place::Bypass && ![&self.check, &t.check][q.sick].bypass { d.fault = Place::Gauge }
        let part = (d.full / (r.plant.electric + o.plant.electric).max(1.0)).clamp(0.05, 1.0);
        for p in [&mut r.plant, &mut o.plant] { (p.target, p.wanted) = (part, Some(0.5 * d.full)) }
        r.shift = Some(d);
        r.speed = 60.0;
        self.message = Some((tr("Elektrownia przyjęta. Jest 18:00. Prowadź wspólny prąd obu bloków za żółtą linią. W jednym z nich coś się zepsuje.").into(), 14.0));
        self.forewarn();
    }
    /// Zapisuje wynik dyzuru; liczy sie najlepszy.
    pub(super) fn settle(&mut self, n: usize, score: u32, program: bool) {
        let mut b = if program { self.feats() } else { self.deals() };
        if self.deal().is_none() { return }
        if !program && score >= PASS { self.keep_built(n) }
        let (price, spare) = self.tally(n);
        if !b.enter(n, score, price, spare) { return }
        if let Err(e) = store::write(&self.ledger(program), &b.save()) { self.say(format!("{} {e}", tr("Nie udało się zapisać:"))) }
    }
    /// Co ten dyzur znaczy dla zlecenia.
    pub(super) fn outcome(&self, score: u32) -> Option<String> {
        let n = self.deal()?;
        let grown = self.roots.as_ref().filter(|_| score >= PASS).and_then(|w| w.check().output()).zip(self.check.output());
        let more = grown.map_or(String::new(), |(a, b)| format!(" {}", tr("Twoja elektrownia urosła z {} MW do {} MW.").replacen("{}", &num(a.mw, 0), 1).replacen("{}", &num(b.mw, 0), 1)));
        let lost = self.run.as_ref().and_then(|r| r.shift.as_ref()?.storm.as_ref()).is_some_and(|q| q.phase == crate::storm::Phase::Lost);
        Some(if score < PASS && lost {
            tr("Zlecenie niezaliczone: blok zgasł w burzy.").into()
        } else if score < PASS {
            format!("{} {PASS}.", tr("Zlecenie czeka: potrzeba co najmniej tylu punktów:"))
        } else if ORDERS[n].extra() {
            tr("Zadanie dodatkowe wykonane!").into()
        } else if let Some(next) = (0..ORDERS.len()).find(|&m| Book::before(m) == Some(n) && !ORDERS[m].extra()) {
            format!("{} {} {}.", tr("Zlecenie wykonane! Premia do następnego budżetu:"), num(self.deals().bonus(next), 0), tr("mln zł")) + &Some(self.deals().saved(n)).filter(|v| *v > 0.0).map_or(String::new(), |v| format!(" {} {} {}.", tr("W tym z oszczędności:"), num(v, 0), tr("mln zł"))) + &more
        } else {
            tr(if self.deals().over() { "Zlecenie wykonane! To było ostatnie." } else { "Zlecenie wykonane! Na liście czekają jeszcze inne." }).to_string() + &more
        })
    }

    /// Karta zlecenia w menu. Mowi, czy ja kliknieto.
    pub(super) fn order_card(&self, k: &mut Ink, n: usize, [book, feats]: [&Book; 2], r: R) -> bool {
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
        let (pad, low, base) = (24.0 * s, 78.0 * s, r[1] + 43.0 * s);
        k.text(r[0] + pad, base, tr(o.name), 21.0, Bold, dim(LINE));
        if book.0[n] > 0 { k.p.right(r[0] + r[2] - pad, base, &book.0[n].to_string(), 17.0 * s, Bold, if done { GREEN } else { ACCENT }) }
        // Gdy jest co pokazac, zamiast opisu stoi obrazek: opis jest tez na stronie zlecenia.
        let shown = open && self.strip_card(k, n, [r[0] + pad, r[1] + low - 14.0 * s, r[2] - 2.0 * pad, r[3] - low]);
        if !shown { k.p.wrap(r[0] + pad, r[1] + low, r[2] - 2.0 * pad, &about, 16.5 * s, dim(hex(0xC5D4F0))); }
        if feats.0[n] > 0 { self.plate(k, r, feats.0[n]) }
        if o.extra() { self.optional(k, r, tr("Zadanie dodatkowe")) }
        // Najtanszy zaliczony projekt to osobny rekord, na gornej krawedzi: na dolnej zaslanialby opis.
        else if book.1[n] > 0 {
            let t = format!("{} {} {}", tr("najtaniej"), num(book.1[n] as f64, 0), tr("mln zł"));
            let wide = k.p.width(&t, 15.0 * s, Medium) + 18.0 * s;
            self.tag(k, [r[0] + 16.0 * s, r[1] - 11.0 * s, wide, 22.0 * s], &t);
        }
        k.hit(r) && open
    }
    /// Najlepszy wynik programu: tabliczka na gornej krawedzi karty, bo w srodku nie ma na nia miejsca.
    pub(super) fn plate(&self, k: &mut Ink, r: R, score: u32) {
        let s = self.scale;
        let t = format!("{}{score}", tr("program: "));
        let wide = k.p.width(&t, 15.0 * s, Medium) + 18.0 * s;
        self.tag(k, [r[0] + r[2] - 16.0 * s - wide, r[1] - 11.0 * s, wide, 22.0 * s], &t);
    }
    /// Napis na dolnej krawedzi karty, ze to zadanie albo lekcja dla chetnych.
    pub(super) fn optional(&self, k: &mut Ink, r: R, t: &str) {
        let s = self.scale;
        let wide = k.p.width(t, 15.0 * s, Medium) + 18.0 * s;
        self.tag(k, [r[0] + 16.0 * s, r[1] + r[3] - 11.0 * s, wide, 22.0 * s], t);
    }
    fn tag(&self, k: &mut Ink, q: R, t: &str) {
        let s = self.scale;
        k.p.rect(q[0], q[1], q[2], q[3], 11.0 * s, hex(0x0E2C66));
        k.p.frame(q[0], q[1], q[2], q[3], 11.0 * s, 1.5 * s, hex(0x4A78C8));
        k.p.center(q[0] + q[2] / 2.0, q[1] + 16.0 * s, t, 15.0 * s, Medium, hex(0xC5D4F0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Przy zaznaczonym elemencie widac kazdy powod, dla ktorego Uruchom jest szare: na monitorze mieszcza sie nad przyciskiem,
    /// a na telefonie pierwszy stoi na rysunku.
    #[test]
    fn zaznaczony_element_nie_zaslania_powodow() {
        for (w, h, small) in [(1600.0, 900.0, false), (1920.0, 1080.0, false), (1080.0, 1848.0, true)] {
            for fuel in [Fuel::Bwr, Fuel::Pwr, Fuel::Rbmk, Fuel::Heavy, Fuel::Pebble, Fuel::Sub] {
                for order in [None, ORDERS.iter().position(|o| o.fuel == fuel && o.blocks == 1)] {
                    let mut a = App::new();
                    a.folder = std::env::temp_dir().join(format!("elektrownia-powody-{}", std::process::id()));
                    let mut p = Plan::ready(fuel);
                    // Bez rury za turbina i bez rury z woda do reaktora projekt nie ruszy.
                    let c = p.check();
                    p.pipes.retain(|q| !matches!(c.role(q.id).0, Role::Exhaust | Role::Feed));
                    a.open(p);
                    (a.menu, a.order, a.touched) = (false, order, small);
                    if small { a.dpi = 2.8125 }
                    let i = Input { mouse: [-1.0e6; 2], touch: small, ..Default::default() };
                    let bad = a.check.notes.iter().filter(|n| n.0 == Level::Bad).count();
                    assert!(bad > 0 && !a.check.ready(), "{fuel:?}");
                    for id in a.plan.items.iter().map(|i| i.id).chain(a.plan.pipes.iter().map(|q| q.id)).collect::<Vec<_>>() {
                        a.chosen = Some(id);
                        for _ in 0..2 { a.frame(&i, w, h, 0.016); }
                        assert_eq!(a.small, small);
                        let s = a.scale;
                        let dots: Vec<f32> = a.paint().shapes.iter().filter(|q| q.geo[0] == 7.0 && q.geo[1] == if small { 5.0 } else { 6.0 } * s && q.geo[2] == 0.0 && q.col == RED && (small || q.ab[0] > w - 350.0 * s)).map(|q| q.ab[1]).collect();
                        let what = format!("{fuel:?} {order:?} {w} {:?}", a.plan.item(id).map(|i| i.kind));
                        if small { assert!(dots.len() == 1 && a.strip_words().is_some(), "{what}: {dots:?}") } else {
                            assert!(dots.len() >= bad, "{what}: {} z {bad}", dots.len());
                            // Kazdy powod ma co najwyzej trzy wiersze.
                            for y in &dots[..bad] { assert!(*y < h - 125.0 * s, "{what}: powod wchodzi na Uruchom") }
                        }
                    }
                }
            }
        }
    }
}
