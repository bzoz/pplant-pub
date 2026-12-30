//! Lekcja o zapasowych pompach: ta sama awaria w dwoch obiegach i pieniadze, ktore trzeba wydac przed proba.

use super::*;
use crate::plant::Circle;

/// Tyle miasto doklada na zapas [mln zl].
const PURSE: f64 = 60.0;
/// Tyle sekund patrzymy na blok po awarii w kazdym z obiegow.
const WATCH: [f64; 2] = [180.0, 240.0];
/// Tyle sekund gry mija od ruszenia czasu do awarii.
const LEAD: f64 = 5.0;

/// Gotowy BWR z jedna pompa zasilajaca i dwiema chlodzacymi po polowie.
fn uneven() -> Plan {
    let mut p = Plan { name: "Moja elektrownia".into(), ..Plan::preset(Fuel::Bwr) };
    let first = pump(&p, &p.check(), Role::Cold).map(|i| i.id);
    // W rurze do skraplacza, nad pierwsza pompa.
    let at = [900.0, 420.0];
    if let Some((pipe, seg)) = p.pipe_at(at, 26.0) {
        let new = p.insert(Kind::Pump, at, pipe, seg);
        for id in first.into_iter().chain([new]) { if let Some(i) = p.item_mut(id) { i.power = 0.5 } }
    }
    p
}
/// Ile na tym rysunku kosztuja same pompy [mln zl].
fn pumps(plan: &Plan) -> f64 {
    crate::order::prices(plan).iter().filter(|p| p.0 == Kind::Pump).map(|p| p.2).sum()
}
impl Lesson {
    /// Lekcja, w ktorej miasto placi tylko za nowe pompy: ile juz wydano i ile wolno [mln zl].
    pub fn purse(&self, plan: &Plan) -> Option<(f64, f64)> {
        match self.course().given { Given::Purse(_, limit) => Some(((pumps(plan) - pumps(&self.model)).max(0.0), limit)), _ => None }
    }
}

/// Dyzur bez usterek: miasto chce caly czas pelnej mocy, a pompe psuje dopiero krok lekcji.
pub fn post(p: &Plant) -> Shift {
    let mut d = Shift::drill(p.electric, crate::shift::Place::Gauge);
    (d.load, d.from) = (vec![1.0; 25], f64::INFINITY);
    d
}
/// Za chwile stanie najmocniejsza pompa tego obiegu. Poprzednia jest juz naprawiona, a blok wraca do pelnej mocy.
fn fail(r: &mut Run, of: Circle) {
    let p = &mut r.plant;
    for n in 0..p.pumps.len() {
        if std::mem::take(&mut p.pumps[n].dead) && !p.running(n) { p.press(n) }
    }
    p.target = 1.0;
    let busy: Vec<f64> = (0..p.pumps.len()).filter(|&n| p.pumps[n].of == of && !p.pumps[n].inside && p.running(n)).map(|n| p.pumps[n].power).collect();
    let worst = (0..busy.len()).max_by(|&a, &b| busy[a].total_cmp(&busy[b])).unwrap_or(0);
    let which = (worst as f64 + 0.5) / busy.len().max(1) as f64;
    r.shift = Some(post(&r.plant).stalled(of, which, r.plant.time + LEAD));
}

/// Obieg, w ktorym stanela pompa, i ile sekund temu.
fn broken(r: &Run) -> Option<(Circle, f64)> {
    let s = r.shift.as_ref()?.stall.as_ref().filter(|s| s.number.is_some())?;
    Some((s.of, r.plant.time - s.at))
}
fn stopped(a: &App, of: Circle) -> bool {
    a.run.as_ref().and_then(broken).is_some_and(|b| b.0 == of)
}
/// Ile tlocza pozostale pompy tego obiegu, liczac te, ktore stoja sprawne, albo bez nich.
fn rest(p: &Plant, of: Circle, idle: bool) -> f64 {
    (0..p.pumps.len()).filter(|&n| p.pumps[n].of == of && !p.pumps[n].dead && p.primed(n) && (idle || p.running(n))).map(|n| p.pumps[n].power.max(0.0)).sum()
}
/// Reaktor przetrwal awarie w tym obiegu: pracuje, a wody w nim nie ubywa.
fn survived(a: &App, of: Circle) -> bool {
    let (long, wet) = if of == Circle::Feed { (WATCH[0], 0.98) } else { (WATCH[1], 0.0) };
    a.run.as_ref().is_some_and(|r| broken(r).is_some_and(|b| b.0 == of && b.1 > long) && r.plant.scram.is_none() && r.plant.level() > wet * r.plant.spec.level)
}

fn left(r: &Run) -> (&'static str, String) {
    ("Pozostałe pompy tłoczą", broken(r).map_or("–".into(), |b| percent(rest(&r.plant, b.0, false))))
}
fn feeding(r: &Run) -> Vec<(&'static str, String)> {
    vec![left(r), ("Poziom wody", format!("{} m", num(r.plant.level(), 1))), ("Moc reaktora", percent(r.plant.power() / r.plant.spec.rated)), ("Czas od awarii", format!("{} s", num(broken(r).map_or(0.0, |b| b.1), 0)))]
}
fn cooling(r: &Run) -> Vec<(&'static str, String)> {
    vec![left(r), ("Ciśnienie w skraplaczu", format!("{} kPa", num(100.0 * r.plant.back(), 0))), ("Moc generatora", mw(r.plant.electric))]
}

/// Pompy zasilajace i chlodzace na rysunku.
fn count(c: &Check) -> usize {
    c.pumps.iter().filter(|p| matches!(p.of, Circle::Feed | Circle::Cool)).count()
}
fn paid(a: &App) -> bool {
    a.lesson.as_ref().and_then(|l| l.purse(&a.plan)).is_some_and(|(paid, limit)| paid <= limit)
}
fn bought(a: &App) -> bool {
    let was = a.lesson.as_ref().map_or(0, |l| count(&l.model.check()));
    paid(a) && a.check.ready() && count(&a.check) > was
}

/// Nowa pompa stoi w rurze, w ktorej nie pomaga zadnemu z obiegow.
fn lost(a: &App) -> bool {
    a.plan.items.iter().filter(|i| i.kind == Kind::Pump).count() > count(&a.check) + a.plan.standby().len()
}

type Advice = Option<(&'static str, &'static str)>;
/// Co przeszkadza wydac pieniadze.
fn shop(a: &App) -> Advice {
    if a.run.is_some() { return (!bought(a)).then_some(("Ten blok nie ma jeszcze zapasu. Wróć do projektu i wstaw pompę.", "Projekt")) }
    if !paid(a) { return Some(("To kosztuje za dużo. Zmniejsz albo usuń któraś z pomp.", "")) }
    lost(a).then_some(("Ta pompa trafiła w złą rurę. Usuń ją i wstaw w obieg zasilania albo chłodzenia.", ""))
}
/// Czemu reaktor stanal w tej probie i co z tym zrobic. `of`: obieg, w ktorym psuje sie pompa.
fn verdict(a: &App, of: Circle) -> Advice {
    let r = a.run.as_ref()?;
    let p = &r.plant;
    if !paid(a) { return Some(("Pompy kosztują za dużo. Wróć do projektu i zmieść się w 60 mln zł.", "Projekt")) }
    let feed = of == Circle::Feed;
    let hit = broken(r).filter(|b| b.0 == of);
    if p.scram.is_none() {
        let dry = feed && hit.is_some_and(|b| b.1 > WATCH[0]) && p.level() < 0.98 * p.spec.level;
        return dry.then_some(("Wody wciąż ubywa. Zmniejsz moc poniżej tego, ile tłoczą pozostałe pompy.", "Moc zadana"));
    }
    if hit.is_none() { return Some(("Reaktor stanął, zanim zepsuła się pompa. Zacznij od nowa.", "Od nowa")) }
    let (all, now) = (rest(p, of, true), rest(p, of, false));
    if a.check.pumps.iter().any(|x| x.of == of && x.need > 1.0) { return Some(("Jedna z pomp stoi wyżej niż woda, więc nic nie tłoczy. Wróć do projektu i przesuń ją niżej.", "Projekt")) }
    if lost(a) { return Some(("Jedna z pomp stoi w złej rurze. Wróć do projektu i wstaw ją w obieg zasilania albo chłodzenia.", "Projekt")) }
    if all > now + 0.05 { return Some(("Zapasowa pompa stała wyłączona. Zacznij od nowa i nie wyłączaj jej.", "Od nowa")) }
    Some(match (feed, all) {
        (true, 0.0..=0.05) => ("W zasilaniu znowu nic nie zostało i reaktor stanął. Zapas jest potrzebny właśnie tam. Wróć do projektu i wstaw drugą pompę zasilającą.", "Projekt"),
        (true, 0.0..=0.99) => ("Zostało za mało wody jak na tę moc. Wróć do projektu i dodaj wydajności. Możesz też spróbować jeszcze raz i zaraz po awarii zmniejszyć moc.", "Projekt"),
        (false, 0.0..=0.49) => ("W chłodzeniu zostało za mało pomp i reaktor stanął. Wróć do projektu i zostaw tam co najmniej dwie po połowie.", "Projekt"),
        _ => ("Reaktor stanął z innego powodu. Zacznij od nowa.", "Od nowa"),
    })
}
/// Pierwsza proba: reaktor ma sie wylaczyc, ale dopiero po awarii.
fn first(a: &App) -> Advice {
    let r = a.run.as_ref()?;
    (r.plant.scram.is_some() && broken(r).is_none()).then_some(("Reaktor stanął, zanim zepsuła się pompa. Zacznij od nowa.", "Od nowa"))
}

pub const SPARE: Course = Course {
    name: "Zapasowa pompa",
    about: "Jedna pompa potrafi zatrzymać cały blok. Zdecyduj, gdzie postawić zapas, a gdzie szkoda na niego pieniędzy.",
    fuel: Fuel::Bwr,
    given: Given::Purse(uneven, PURSE),
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "Pompy są tu w dwóch obiegach. Jedna duża wpycha wodę do reaktora, to zasilanie. Dwie po połowie pchają zimną wodę do skraplacza, to chłodzenie.", Start),
        Step { crew: Some(|r| fail(r, Circle::Feed)), ..s("Poczekaj na awarię", "Zatrzymaliśmy czas. Gdy ruszy, zepsuje się pompa zasilająca, a innej w tym obiegu nie ma. Zgadnij, ile wytrzyma reaktor.", Do("1×", |a| stopped(a, Circle::Feed))) }.halt().advice(first),
        s("Patrz na wodę", "Reaktor zamienia w parę dwie tony wody na sekundę, a nowej nie dostaje. Nic nie rób, tylko patrz.", Do("10×", |a| stopped(a, Circle::Feed) && plant(a, |p| p.scram.is_some()))).show(feeding),
        s("Policz straty", "Minęło ok. 50 sekund, wody było za mało i automat wyłączył reaktor. Miasto straciło prawie 1400 MW, bo zepsuła się jedna pompa za 40 mln zł.", Read).show(feeding),
        s("Wróć do projektu", "Miasto dołoży 60 mln zł na zapas. Druga duża pompa w obiegu kosztuje 55 mln zł, a o połowę słabsza 35. Ty zdecydujesz, gdzie ją wstawić.", Do("Projekt", |a| a.run.is_none())),
        s("Wydaj 60 mln zł", "W następnej próbie stanie po jednej pompie w obu obiegach, a reaktor ma pracować dalej. Możesz wzmocnić jeden obieg albo podzielić pieniądze. Zapytaj o każdy: co zostanie, gdy jedna pompa się zepsuje?", Try(bought)).advice(shop)
            .hint("Pompa", "W zasilaniu nie zostanie nic, a w chłodzeniu połowa. Wybierz z listy pompę i wstaw ją w rurę między skraplaczem a reaktorem."),
        s("Uruchom i sprawdź się", "Możesz jeszcze zmienić zdanie. Zaznacz pompę, a panel powie, co zostanie bez niej.", Start)
            .hint("", "Zapas jest potrzebny w zasilaniu, bo jedna pompa nie ma zastępcy. Wstaw drugą w rurę między skraplaczem a reaktorem."),
        Step { crew: Some(|r| fail(r, Circle::Feed)), ..s("Powtórz awarię", "Czas znowu stoi. Gdy ruszy, stanie jedna pompa zasilająca, tak jak przedtem. Zgadnij, co teraz zrobi reaktor.", Do("1×", |a| stopped(a, Circle::Feed))) }.halt().advice(|a| verdict(a, Circle::Feed)),
        s("Sprawdź swój zapas", "Porównaj, ile tłoczą pozostałe pompy i ile mocy daje reaktor. Gdy wody jest za mało, pomoże tylko szybkie zmniejszenie mocy.", Do("10×", |a| paid(a) && survived(a, Circle::Feed))).show(feeding).advice(|a| verdict(a, Circle::Feed)),
        Step { crew: Some(|r| fail(r, Circle::Cool)), ..s("Sprawdź drugi obieg", "Reaktor pracuje, a ekipa naprawiła pompę. Teraz stanie jedna chłodząca. Tłoczy wodę do skraplacza, a nie do reaktora. Zgadnij, czy i bez niej reaktor się wyłączy.", Do("1×", |a| stopped(a, Circle::Cool))) }.halt().advice(|a| verdict(a, Circle::Cool)),
        s("Patrz na skraplacz", "Zimnej wody płynie mniej, więc skraplacz robi się cieplejszy, a turbina słabsza.", Do("10×", |a| survived(a, Circle::Cool))).show(cooling).advice(|a| verdict(a, Circle::Cool)),
        s("Porównaj oba obiegi", "Reaktor pracuje. Gdy zostaje połowa chłodzenia, ubywa ok. 100 MW i to tylko do końca naprawy. Trzecia pompa zwróciłaby tylko tyle. Ta sama awaria w zasilaniu bez zapasu zabiera prawie 1400 MW.", Read).show(cooling),
    ],
    end: "O każdą część pytaj: co zostanie, gdy się zepsuje? Jeśli nic, zapas jest wart swojej ceny. Jeśli dosyć, wydaj pieniądze gdzie indziej. Na dyżurze w zleceniu też może stanąć jedna pompa. W PWR zapasu potrzebuje także pompa obiegowa.",
};
