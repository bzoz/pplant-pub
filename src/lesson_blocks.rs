//! Lekcja o dwoch blokach jednego miasta: chory blok widac dopiero obok zdrowego, a naprawa wymaga postoju, na ktory trzeba wybrac pore.

use super::*;
use crate::shift::{Pair, Place as Spot, Shift, CALM, MEND};

/// Ile pradu chce to miasto na szczycie [MW]. Zdrowy blok na pelnej mocy i chory na 80% daja razem w sam raz tyle.
const CITY: f64 = 2130.0;
/// Doba taka jak na zwyklym dyzurze, tylko bez losowych odchylek.
const LOAD: [f64; 25] = [1.0, 0.98, 0.97, 0.93, 0.86, 0.77, 0.69, 0.64, 0.62, 0.61, 0.62, 0.66, 0.74, 0.83, 0.89, 0.90, 0.89, 0.87, 0.86, 0.84, 0.83, 0.85, 0.90, 0.96, 0.98];
/// Tak pracuja oba bloki, gdy zaczyna sie dyzur.
const SHARE: f64 = 0.8;
/// Chory jest zawsze drugi blok, wiec zeby to zobaczyc, trzeba do niego zajrzec.
const SICK: usize = 1;
const NAMES: [&str; 2] = ["Blok 1", "Blok 2"];
const POWER: [&str; 2] = ["Blok 1: moc zadana", "Blok 2: moc zadana"];
/// Kto zacznie postoj miedzy 23:00 a 2:30, skonczy przed porankiem, a miastu prawie wystarczy jeden blok [s od 18:00].
const NIGHT: [f64; 2] = [5.0 * 3600.0, 8.5 * 3600.0];
/// Osma rano: miasto znowu chce wiecej, niz daje jeden blok.
const MORNING: f64 = 14.0 * 3600.0;
const FULL: f64 = 0.97;

/// Dyzur w obu blokach: z zaworu obejscia od dawna ucieka tyle samo pary.
pub fn post() -> Shift {
    let mut d = Shift::drill(CITY, Spot::Bypass);
    (d.load, d.from) = (LOAD.to_vec(), -2.0 * 3600.0);
    d.pair = Some(Pair { here: 0, sick: SICK, sent: 0, rest: 0.0, mend: None, calm: false });
    d
}
/// Tuz po rozruchu oba bloki stoja juz na swojej mocy. `here` to blok na ekranie.
pub fn settle(r: &mut Run, o: &mut Run, here: usize) {
    for (n, r) in [(here, &mut *r), (1 - here, &mut *o)] {
        let p = &mut r.plant;
        (p.target, p.seep) = (SHARE, if n == SICK { 0.3 } else { 0.0 });
        p.run(60.0);
        p.time = 0.0;
        r.rods_goal = p.rods;
    }
    if let Some(q) = r.shift.as_mut().and_then(|d| d.pair.as_mut()) { (q.here, q.rest) = (here, o.plant.electric) }
}

fn duty(a: &App) -> Option<&Shift> {
    a.run.as_ref()?.shift.as_ref()
}
/// Oba bloki w kolejnosci numerow.
fn both(a: &App) -> Option<[&Plant; 2]> {
    let (r, o) = (&a.run.as_ref()?.plant, &a.twin.as_ref()?.run.as_ref()?.plant);
    Some(if a.block == 0 { [r, o] } else { [o, r] })
}
fn on(a: &App, f: impl Fn(&Shift, [&Plant; 2]) -> bool) -> bool {
    duty(a).zip(both(a)).is_some_and(|(d, p)| f(d, p))
}
fn found(d: &Shift) -> bool {
    d.fixed.is_some() || d.mending().is_some()
}
fn sent(d: &Shift) -> bool {
    found(d) || d.team.is_some_and(|t| t.0 == Spot::Bypass) && d.pair.as_ref().is_some_and(|q| q.sent == SICK)
}
/// Kto zaczyna ten kawalek od nowa, ma juz znaleziona usterke.
fn known(r: &mut Run) {
    let now = r.plant.time;
    let Some(d) = r.shift.as_mut().filter(|d| !found(d)) else { return };
    d.team = None;
    if let Some(q) = &mut d.pair { q.mend = Some((now, MEND)) }
}
/// Postoj trwa i zaczal sie w nocy, a nie wieczorem. Krotka pomylka, juz naprawiona, nie przeszkadza.
fn timed(d: &Shift, now: f64) -> bool {
    let stood = d.mending().unwrap_or(1.0) * MEND;
    (NIGHT[0]..=NIGHT[1]).contains(&now) && d.pair.as_ref().is_some_and(|q| q.calm) && stood <= now - NIGHT[0] + 3600.0
}

fn gauges(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Moc reaktora", percent(p.power() / p.spec.rated)), ("Moc generatora", mw(p.electric)), ("Ciśnienie w skraplaczu", format!("{} kPa", num(100.0 * p.back(), 0)))]
}
fn city(r: &Run) -> Vec<(&'static str, String)> {
    r.shift.as_ref().map_or(vec![], |d| vec![("Miasto chce", mw(d.demand(r.plant.time))), ("Oba bloki", mw(d.given(&r.plant)))])
}
fn repair(r: &Run) -> Vec<(&'static str, String)> {
    let mut v = city(r);
    if let Some(p) = r.shift.as_ref().and_then(|d| d.mending()) { v.push(("Naprawa", percent(p))) }
    v
}

type Advice = Option<(&'static str, &'static str)>;
/// Cos stanelo w jednym z blokow, takze w tym, ktorego nie widac.
fn upset(a: &App) -> Advice {
    let p = both(a)?;
    if p.iter().any(|p| p.scram.is_some() || !p.grid) { return Some(("Jeden z bloków stanął i nie daje prądu. Zacznij ten kawałek od nowa.", "Od nowa")) }
    let n = p.iter().position(|p| !p.auto)?;
    Some(if n == a.block { ("Mocy pilnuje automat, a teraz jest wyłączony.", "Automat") } else { ("W drugim bloku automat jest wyłączony. Przejdź tam i włącz go.", NAMES[n]) })
}
/// Ekipa pojechala nie tam: dlaczego to nie moze byc to miejsce.
fn astray(a: &App) -> Advice {
    if let Some(t) = upset(a) { return Some(t) }
    let d = duty(a)?;
    let (to, _) = d.team.filter(|_| !sent(d))?;
    let why = match to {
        _ if d.pair.as_ref()?.sent != SICK => "W bloku 1 wszystko się zgadza: 80% mocy i 1100 MW. Ekipa nic tu nie znajdzie. Poczekaj, aż wróci, i sprawdź drugi blok.",
        Spot::Cooling => "Gdy słabnie ta pompa, najpierw mocno rośnie ciśnienie w skraplaczu, a prądu ubywa niewiele. Tu jest odwrotnie. Poczekaj na ekipę i wybierz inne miejsce.",
        Spot::Relief => "Ten zawór wypuszcza parę do obudowy. A w bloku 2 w skraplaczu jest jej więcej niż w bloku 1. Poczekaj na ekipę i wybierz inne miejsce.",
        _ => "To miejsce nie zabiera turbinie pary, a reaktor robi jej tyle, ile trzeba. Poczekaj na ekipę i wybierz inne.",
    };
    Some((why, if a.run.as_ref()?.speed < 60.0 { "60×" } else { "" }))
}
fn trace(r: &Run) -> (&'static str, &'static str) {
    let here = r.shift.as_ref().and_then(|d| d.pair.as_ref()).map_or(0, |q| q.here);
    (if here == SICK { Spot::Bypass.name() } else { NAMES[SICK] }, "Chory jest blok 2: tyle samo ciepła, a o 400 MW mniej prądu. Para omija turbinę i wpada prosto do skraplacza, dlatego ciśnienie jest tam trochę wyższe. Którym zaworem wpada?")
}
fn spare(a: &App) -> Advice {
    if let Some(t) = upset(a) { return Some(t) }
    let [one, two] = both(a)?.map(|p| p.target);
    Some((if one < CALM {
        "Zatrzymujesz zdrowy blok, a miasto żyje głównie z niego. Podnieś jego moc."
    } else if two > SHARE + 0.03 {
        "W bloku 2 prawie co trzecia tona pary i tak omija turbinę. Więcej prądu z tej samej pary daje blok 1."
    } else if one < SHARE - 0.03 {
        "Gdy prądu jest za dużo, zmniejszaj moc chorego bloku, a nie zdrowego."
    } else { return None }, POWER[0]))
}
fn halted(a: &App) -> Advice {
    if let Some(t) = upset(a) { return Some(t) }
    let (d, [_, p]) = (duty(a)?, both(a)?);
    let (now, low, stood) = (p.time, p.target < CALM, d.mending().unwrap_or(1.0) * MEND);
    if stood > (now - NIGHT[0]).max(0.0) + 3600.0 && (d.fixed.is_some() || low && now >= NIGHT[0]) {
        return Some(("Postój zaczął się za wcześnie i miastu zabrakło mnóstwo prądu. Zacznij wieczór od nowa i poczekaj dłużej.", "Od nowa"));
    }
    if now < NIGHT[0] && low { return Some(("Za wcześnie. Miasto chce teraz dużo więcej, niż da sam blok 1, a postój potrwa 4 godziny. Podnieś z powrotem moc bloku 2.", POWER[SICK])) }
    if now > NIGHT[1] { return Some(("Za późno. Naprawa trwa 4 godziny, a miasto wstaje przed siódmą. Zacznij wieczór od nowa.", "Od nowa")) }
    (low && a.run.as_ref()?.paused).then_some(("Czas stoi.", "600×"))
}
fn when(r: &Run) -> (&'static str, &'static str) {
    if r.plant.time < NIGHT[0] { return (if r.speed < 600.0 || r.paused { "600×" } else { "" }, "Sam blok 1 da najwyżej 1390 MW. Znajdź na żółtej linii 4 godziny, w których miasto chce mniej więcej tyle. Przyspiesz czas do 23:00 albo do północy.") }
    (POWER[SICK], "Teraz miasto prawie obejdzie się bez bloku 2, a przed siódmą będzie po naprawie. Zejdź z jego mocą do 5%.")
}
fn stalled(a: &App) -> Advice {
    if let Some(t) = upset(a) { return Some(t) }
    let (d, [one, two]) = (duty(a)?, both(a)?);
    if two.target >= CALM { return Some(("Naprawa stoi, bo blok 2 pracuje. Zmniejsz jego moc poniżej 15%.", POWER[SICK])) }
    (d.lack(&a.run.as_ref()?.plant) > 0.0 && one.target < FULL).then_some(("Miasto żyje teraz z bloku 1. Daj mu pełną moc.", POWER[0]))
}
/// Czy przy tych nastawach miasto dostanie o osmej tyle, ile chce.
fn enough(a: &App) -> bool {
    on(a, |_, [one, two]| one.target + two.target >= 1.38)
}
fn dawn(a: &App) -> Advice {
    if let Some(t) = upset(a) { return Some(t) }
    let two = both(a)?[1].target;
    (two > 0.1 && !enough(a)).then_some(("To jeszcze za mało. Dolicz do tego 1390 MW z bloku 1 i porównaj z 1900 MW.", POWER[SICK]))
}

pub const TWO: Course = Course {
    name: "Dwa bloki, jedno miasto",
    about: "Znajdź chory blok, porównując oba. Potem wybierz porę, o której miasto obejdzie się bez niego.",
    fuel: Fuel::Bwr,
    given: Given::Twins,
    calm: true,
    rough: false,
    steps: &[
        s("Uruchom oba bloki", "Dwa takie same BWR dają prąd jednemu miastu. W jednym z nich coś się już psuje, ale żadna lampka się nie świeci.", Start),
        s("Zapamiętaj trzy liczby", "Patrzysz na blok 1. Blok 2 jest taki sam i też ma nastawione 80% mocy. Jego liczby powinny więc być takie same.", Read).show(gauges),
        s("Zajrzyj do bloku 2", "Bloki przełączasz zakładkami nad rysunkiem. Drugi cały czas pracuje, także wtedy, gdy go nie widać.", Do(NAMES[1], |a| a.block == 1)).show(gauges).advice(upset),
        s("Znajdź chorego", "Porównaj te same trzy liczby w obu blokach. Które się zgadzają, a która nie? Przejdź do chorego bloku i wyślij ekipę tam, gdzie ginie para.", Try(|a| on(a, |d, _| sent(d)))).guide(trace).show(gauges).advice(astray),
        s("Poczekaj na ekipę", "Sprawdzenie trwa 20 minut. Para dalej ucieka, ale nic groźnego się nie dzieje.", Do("60×", |a| on(a, |d, _| found(d)))).hold(1).show(gauges).advice(upset),
        s("Przeczytaj, na co czeka ekipa", "Zawór się nie domyka. Miasto ma drugi blok, więc nikt nie będzie go naprawiał pod gorącą parą. Ekipa zacznie, gdy moc bloku 2 spadnie poniżej 15%, i potrzebuje 4 godzin postoju.", Read).show(city),
        Step { crew: Some(known), ..s("Uzupełnij brak prądu", "Miastu brakuje teraz ponad 300 MW, a do postoju jeszcze daleko. Oba bloki mają zapas mocy. Który lepiej podnieść do pełna?", Try(|a| on(a, |_, p| p[0].target >= FULL)))
            .guide(|_| (POWER[0], "Blok 1. W nim cała para trafia do turbiny, więc z tego samego uranu daje więcej prądu niż chory.")).fresh().show(city).advice(spare) },
        s("Wybierz porę postoju", "Żółta linia na dole to plan miasta na całą dobę. Kiedy na 4 godziny wystarczy mu sam blok 1? Przyspiesz czas i dopiero wtedy zejdź z mocą bloku 2 poniżej 15%.", Try(|a| on(a, |d, p| timed(d, p[0].time)))).hold(1).guide(when).show(city).advice(halted),
        s("Pilnuj naprawy", "Ekipa pracuje. Blok 2 ma stać, a blok 1 dawać wszystko, co może.", Do("600×", |a| on(a, |d, _| d.fixed.is_some()))).show(repair).advice(stalled),
        s("Przygotuj się na ranek", "Zawór znów się domyka. O 8:00 miasto zechce ok. 1900 MW, a blok 1 da najwyżej 1390. Na ile procent mocy ustawić blok 2?", Do(POWER[SICK], |a| enough(a))).show(city).advice(dawn),
        s("Poczekaj do ósmej", "Miasto wstaje.", Do("600×", |a| on(a, |d, p| p[0].time > MORNING && d.lack(p[a.block]) == 0.0))).hold(1).show(city).advice(upset),
        s("Policz, co dała cierpliwość", "Gdybyś zatrzymał chory blok od razu wieczorem, zabrakłoby ok. 2000 MWh, czyli tyle, ile miasto zużywa wtedy w godzinę. Naprawa była ta sama, tylko pora inna.", Read)
            .show(|r| r.shift.as_ref().map_or(vec![], |d| vec![("Zabrakło prądu", format!("{} MWh", num(d.short, 0)))])),
    ],
    end: "Tak samo zagraj zlecenie Aglomeracja na 3000 MW. Porównaj bloki, zdrowemu daj pełną moc, a chory zatrzymaj dopiero w nocy. Tam jeden blok daje tylko połowę prądu, więc nawet w nocy trochę zabraknie. Chory może być każdy z nich. Dwa małe bloki ma też Wyspa.",
};
