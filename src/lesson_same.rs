//! Lekcja o naglej awarii: ten sam ruch ratuje jedna elektrownie, a topi druga, bo zbudowano w nich co innego.

use super::*;
use crate::plant::Source;
use crate::shift::{Mishap, Place as Spot, Shift, CRISIS};

/// Gotowy BWR i zbiornik pod azotem.
fn first() -> Plan {
    with(Kind::Accumulator)
}
/// Gotowy BWR i drugi wtrysk.
fn second() -> Plan {
    with(Kind::Injection)
}
fn with(k: Kind) -> Plan {
    let mut p = Plan::preset(Fuel::Bwr);
    p.equip(k, 0.0);
    p
}
/// Dyzur bez oceny. Awaria czeka na krok, ktory ja wywola.
pub fn post(p: &Plant) -> Shift {
    watch(p, Mishap::Grid)
}
pub(super) fn watch(p: &Plant, kind: Mishap) -> Shift {
    let mut d = Shift::drill(p.electric, Spot::Gauge).struck(kind, f64::INFINITY);
    d.load = vec![1.0; 25];
    d
}
/// Znika siec, a diesel nie rusza. Gdy krok wraca, awaria trwa dalej.
fn strike(r: &mut Run) {
    r.plant.auto = true;
    let now = r.plant.time;
    if let Some(c) = r.shift.as_mut().and_then(|d| d.crisis.as_mut()).filter(|c| !c.on) { c.at = now }
}

pub(super) fn duty(a: &App) -> Option<&Shift> {
    a.run.as_ref()?.shift.as_ref()
}
/// Ile sekund trwa awaria; zero, gdy jej nie ma.
pub(super) fn since(d: Option<&Shift>, now: f64) -> f64 {
    d.and_then(|d| d.raging()).map_or(0.0, |c| now - c.at)
}
fn lasts(a: &App, secs: f64) -> bool {
    a.run.as_ref().is_some_and(|r| since(r.shift.as_ref(), r.plant.time) >= secs && r.plant.melted() == 0.0)
}
/// Elektrownia stoi od nowa i awarii jeszcze nie bylo.
fn calm(a: &App, tank: bool) -> bool {
    duty(a).is_some_and(|d| d.raging().is_none()) && plant(a, |p| p.backup.has(Source::Tank) == tank)
}
pub(super) fn mended(d: &Shift) -> bool {
    d.crisis.as_ref().is_some_and(|c| c.fixed.is_some())
}
fn sent(a: &App) -> bool {
    duty(a).is_some_and(|d| mended(d) || d.team.is_some_and(|t| t.0 == Spot::Diesel))
}

/// Odpowiedz na pytanie „co ja tu mam?”, taka sama lista w obu elektrowniach.
fn stock(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    let is = |on: bool| tr(if on { "jest" } else { "brak" }).to_string();
    vec![("Zbiornik pod azotem", is(p.backup.has(Source::Tank))), ("Drugi wtrysk", is(p.backup.spare)), ("Prąd dla pomp", is(p.ac()))]
}
fn sinking(r: &Run) -> Vec<(&'static str, String)> {
    let mut v = depth(r);
    v.push(("Ciśnienie w reaktorze", format!("{} bar", num(r.plant.pressure(), 0))));
    v
}
fn pouring(r: &Run) -> Vec<(&'static str, String)> {
    let mut v = sinking(r);
    v.push(("Czas od awarii", format!("{} min", num(since(r.shift.as_ref(), r.plant.time) / 60.0, 0))));
    v
}
fn ruin(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Rdzeń pod wodą", percent(1.0 - r.plant.bare())), ("Najgorętsze paliwo", deg(r.plant.dry)), ("Woda z wozów", format!("{} kg/s", num(r.plant.hosed, 0)))]
}

const WRECK: Need = (|p| p.melted() > 0.0, "Rdzeń zaczął się topić. Zacznij ten kawałek od nowa.", "Od nowa");
const TANK: Need = (|p| p.backup.has(Source::Tank) && !p.backup.on[Source::Tank as usize], "Zbiornik pod azotem jest wyłączony, więc nie odda wody. Włącz go.", "Azot");
const STUCK: Need = (|p| !p.relief_ok, "Zawory bezpieczeństwa są zablokowane, więc się nie otworzą. Odblokuj je.", "Zawór bezpieczeństwa");
/// Diesel dziala, wiec sam ruch z zaworami juz niczego nie pokaze.
const SAVED: Need = (|p| p.lost && p.ac(), "Ekipa naprawiła diesla i uratowała rdzeń. Do tego jeszcze wrócisz. Teraz sprawdź, co robi sam ten ruch: zacznij od nowa i nie wysyłaj ekipy.", "Od nowa");
/// Gracz tak dlugo zwlekal, ze rdzen odslonil sie bez jego ruchu.
const LATE: Need = (|p| p.lost && !p.blow && p.bare() > 0.02, "Woda opadła, zanim zawory się otworzyły. Zacznij ten kawałek od nowa.", "Od nowa");
const FIRST: &[Need] = &[WRECK, TANK, STUCK];

/// Ekipa pojechala nie tam albo woda juz ucieka.
fn astray(a: &App) -> Option<(&'static str, &'static str)> {
    let r = a.run.as_ref()?;
    if r.plant.blow { return Some(("Zawory są otwarte i woda ucieka, a nie ma jej kto dolać. Zamknij je tym samym przyciskiem.", "Otwórz zawory")) }
    let to = r.shift.as_ref()?.team?.0;
    (to != Spot::Diesel).then_some(("Pompy wtrysku są całe, tylko nie mają prądu. Ekipa niczego tam nie naprawi. Poczekaj, aż wróci, i wyślij ją do diesla.", if r.speed < 60.0 || r.paused { "60×" } else { "" }))
}
fn next(r: &Run) -> (&'static str, &'static str) {
    let why = "Masz dwa komplety pomp i ani trochę prądu. Prąd da tylko diesel, więc wyślij do niego ekipę. Zaworów nie otwieraj, bo nie ma czym zastąpić wody.";
    (if r.shift.as_ref().is_some_and(|d| d.team.is_some()) { "" } else { Spot::Diesel.name() }, why)
}

pub const SAME: Course = Course {
    name: "Ta sama awaria, dwie elektrownie",
    about: "Dwa razy znika prąd i dwa razy robisz to samo. Raz rdzeń jest cały, a raz się topi. Zgadnij, dlaczego.",
    fuel: Fuel::Bwr,
    given: Given::Crisis(first),
    calm: false,
    // Rdzen drugiej elektrowni ma sie stopic.
    rough: true,
    steps: &[
        s("Uruchom elektrownię", "To BWR, który zdał surowy odbiór. Zaraz coś się w nim zepsuje. O tym, co cię uratuje, zdecydowano już przy budowie.", Start).site(first),
        s("Sprawdź, co tu masz", "Na rysunku po lewej, najniżej, stoi zbiornik pod azotem. Ściśnięty gaz sam wypycha z niego wodę, bez prądu i bez pomp. Ale dopiero wtedy, gdy w reaktorze jest mniej niż 45 barów, a teraz jest 70.", Read).show(stock),
        Step { crew: Some(strike), ..s("Zobacz, co jeszcze działa", "Właśnie zniknęła sieć, a diesel nie ruszył. Pompy stoją. Wyłączony rdzeń dalej grzeje i gotuje wodę. Bez prądu działają tylko zawory, wozy strażackie i zbiornik pod azotem.", Read).show(stock) },
        s("Otwórz zawory", "Zawory wypuszczą parę i ciśnienie spadnie. Razem z parą ucieknie dużo wody, więc coś musi ją szybko zastąpić. Ekipy na razie nie wysyłaj.", Do("Otwórz zawory", |a| plant(a, |p| p.blow))).show(sinking).needs(FIRST),
        s("Podłącz wozy strażackie", "Wozy wtłoczą wodę dopiero poniżej 9 barów. Do tego czasu musi wystarczyć zbiornik.", Do("Wozy strażackie", |a| plant(a, |p| p.trucks))).hold(1).show(sinking).needs(FIRST),
        s("Patrz na poziom wody", "Poniżej 45 barów rusza zbiornik, a potem wozy. Zobacz, czy woda opadnie do czubka rdzenia.", Do("60×", |a| lasts(a, 22.0 * 60.0))).hold(2).show(pouring).needs(FIRST),
        s("Poczekaj na pomoc", "Pomoc z zewnątrz dotrze po czterech godzinach. Pompy dalej stoją. Zobacz, czy wozy wystarczą.", Do("600×", |a| lasts(a, CRISIS))).hold(3).show(pouring).needs(FIRST),
        s("Przejdź do drugiej elektrowni", "Rdzeń cały czas był pod wodą. Czy zawory i wozy pomogą wszędzie? Druga elektrownia zdała ten sam odbiór, a kosztowała 20 mln zł mniej. Przycisk Od nowa cię do niej przeniesie.", Do("Od nowa", |a| calm(a, false))).fresh().site(second),
        s("Znajdź różnicę", "Reaktor i diesel są takie same. Ale zamiast zbiornika pod azotem stoi drugi wtrysk, czyli zapasowe pompy. Ratują, gdy zepsuje się pierwszy wtrysk. Zgadnij, co zrobią, gdy zniknie prąd.", Read).show(stock),
        Step { crew: Some(strike), ..s("Zrób to samo", "Znowu zniknęła sieć, a diesel nie ruszył. Otwórz zawory, tak jak przedtem. Zgadnij, kto teraz zastąpi wodę, która ucieknie.", Do("Otwórz zawory", |a| plant(a, |p| p.blow))).show(sinking).needs(&[LATE, STUCK]) },
        s("Podłącz te same wozy", "Dalej robisz dokładnie to, co w pierwszej elektrowni.", Do("Wozy strażackie", |a| plant(a, |p| p.trucks))).hold(1).show(sinking).needs(&[STUCK]),
        s("Patrz, jak opada woda", "Ciśnienie spada tak samo jak przedtem. Porównaj poziom wody z czubkiem rdzenia.", Do("60×", |a| plant(a, |p| p.blow && p.melted() > 0.0))).hold(2).show(pouring).needs(&[STUCK, SAVED]),
        s("Zobacz, czego zabrakło", "Rdzeń się topi. Oba komplety pomp stoją bez prądu, a wozy ruszyły późno i tłoczą ok. 10 razy wolniej niż zbiornik. Gdyby nikt nie otworzył zaworów, woda zakrywałaby rdzeń przez pierwszą godzinę.", Read).show(ruin),
        s("Wróć do początku awarii", "Ta sama elektrownia i ta sama awaria, tylko ruch wybierzesz sam. Naprawa diesla trwa 20 minut.", Do("Od nowa", |a| calm(a, false))).fresh(),
        Step { crew: Some(strike), ..s("Uratuj rdzeń", "Sieć zniknęła, a diesel nie ruszył. Co tu masz, a czego brakuje? Wybierz jeden ruch.", Try(sent)).guide(next).show(stock).needs(&[WRECK]).advice(astray) },
        s("Poczekaj na diesla", "Zawory są zamknięte, więc woda ubywa powoli. Ekipa ma dość czasu.", Do("60×", |a| duty(a).is_some_and(mended) && plant(a, |p| p.ac() && p.bare() == 0.0))).hold(1).show(pouring)
            .needs(&[WRECK, (|p| p.blow, "Zawory są otwarte i woda ucieka, a nie ma jej kto dolać. Zamknij je tym samym przyciskiem.", "Otwórz zawory")]),
        s("Porównaj obie elektrownie", "Jest prąd, więc wtrysk znowu działa. Awaria była ta sama. W pierwszej elektrowni zawory i wozy uratowały rdzeń, a w drugiej stopiły go po ok. 20 minutach. Zdecydowało to, co zbudowano.", Read).show(stock),
    ],
    end: "Zanim coś klikniesz, zapytaj: co tu działa bez prądu, skąd wezmę wodę i ile mam czasu? Ekipę do diesla wysyłaj zawsze i od razu. W BWR zawory otwieraj, gdy masz zbiornik pod azotem. Z samymi akumulatorami też stopisz nimi rdzeń, bo wypuszczą parę, która napędza pompę wtrysku. Taka awaria może przyjść na dyżurze w zleceniach od 950 MW, ale tam psują się naraz dwa urządzenia, a naprawa trwa dłużej.",
};
