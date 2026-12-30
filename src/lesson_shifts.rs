//! Lekcje o usterkach, ktore zdarzaja sie tylko na dyzurze: po dwie podobne w HTR i w PWR i trzy w CANDU, do odroznienia z miernikow.

use super::*;
use crate::shift::{Place as Spot, Shift};

/// Ile usterka trwa juz przed dyzurem [s]: slady widac po pol godzinie, a do SCRAM jest jeszcze ponad poltorej.
fn age(fault: Spot, heavy: bool) -> f64 {
    match fault { Spot::Blower => 3600.0, Spot::Helium => 5100.0, Spot::Acid => 8100.0, Spot::Bath => 1500.0, Spot::Tube => 7800.0, _ if heavy => 8400.0, _ => 9600.0 }
}
/// Czy cwiczebny dyzur z ta usterka jest z tych lekcji.
pub fn ours(fault: Spot) -> bool {
    matches!(fault, Spot::Blower | Spot::Helium | Spot::Acid | Spot::Spray | Spot::Bath | Spot::Tube)
}
/// Dyzur z jedna usterka; druga wlacza krok lekcji.
pub fn post(p: &Plant, fault: Spot) -> Shift {
    let mut d = Shift::drill(p.electric, Spot::Cooling);
    (d.fault, d.from, d.list) = (fault, p.time - age(fault, p.spec.heavy), Spot::list(&p.spec));
    d
}
/// Nastepna zmiana: ta sama elektrownia, inna usterka.
fn swap(r: &mut Run, fault: Spot) {
    if r.shift.as_ref().is_some_and(|d| d.fault != fault) {
        r.plant.flaw = Default::default();
        r.shift = Some(post(&r.plant, fault));
    }
}
pub fn duty(a: &App, f: impl Fn(&Shift, &Plant) -> bool) -> bool {
    a.run.as_ref().is_some_and(|r| r.shift.as_ref().is_some_and(|d| f(d, &r.plant)))
}
pub fn sent(a: &App, to: Spot) -> bool {
    duty(a, |d, _| d.fault == to && (d.fixed.is_some() || d.team.is_some_and(|t| t.0 == to)))
}
pub fn mended(a: &App) -> bool {
    duty(a, |d, _| d.fixed.is_some())
}
/// Po naprawie, a przed nowa zmiana, ten warunek nie jest spelniony.
fn anew(a: &App, first: Spot) -> bool {
    duty(a, |d, p| d.fault == first && d.fixed.is_none() && p.scram.is_none())
}

/// Minelo zejscie do 80%, ktore tez rusza cisnieniem.
fn steady(p: &Plant) -> bool {
    p.time > 900.0
}

fn helium(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Najgorętsza kula", deg(p.dry)), ("Ciśnienie helu", format!("{} bar", num(p.pressure(), 0))), ("Dmuchawa", percent(p.recirc))]
}
const AUTO: Need = (|p| !p.auto, "Mocy pilnuje automat, a teraz jest wyłączony.", "Automat");
const GAS: &[Need] = &[AUTO, (|p| !p.recirc_on, "Dmuchawa stoi i hel nie płynie. Włącz ją.", "Dmuchawa helu")];

pub const HOT_BALLS: Course = Course {
    name: "Dyżur przy kulach",
    about: "Dwie usterki w HTR i oba razy chodzi o hel. Naucz się je odróżniać, zanim wyślesz ekipę.",
    fuel: Fuel::Pebble,
    given: Given::Shift(Spot::Blower),
    calm: true,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "Zaczynasz dyżur w HTR. Ciepło z kul zabiera hel, który tłoczy dmuchawa. Coś już się psuje, ale nikt nie wie co.", Start),
        s("Znajdź najgorętszą kulę", "Gdy hel zabiera za mało ciepła, ona powie o tym pierwsza.", Do("Najgorętsza kula", |a| a.topic == 15)),
        s("Ustaw moc dla miasta", "Miasto chce 80% prądu. Ustaw mniej więcej tyle.", Set("Moc zadana", |r| r.plant.target, [0.77, 0.80, 0.83])).show(helium).needs(GAS),
        s("Porównuj trzy liczby", "Reaktor zejdzie do 80% i tam zostanie. Patrz, która liczba rośnie, która spada, a która prawie stoi.", Do("60×", |a| duty(a, |d, p| p.dry > 950.0 || d.fixed.is_some()))).hold(1).show(helium).needs(GAS),
        s("Znajdź usterkę", "Kule są o 100 °C za gorące, a ciśnienie helu prawie stoi. Hel więc nie ucieka. Co jest z nim nie tak? Wyślij tam ekipę.", Try(|a| sent(a, Spot::Blower)))
            .hint("Dmuchawa helu", "Helu jest tyle co zawsze, tylko płynie coraz wolniej. Przy 80% mocy dmuchawa ma pracować na 80%.").show(helium),
        s("Poczekaj na ekipę", "Sprawdzenie trwa 20 minut. Przy 1200 °C automat sam wyłączyłby reaktor.", Do("60×", mended)).hold(1).show(helium).needs(GAS),
        s("Patrz, jak stygną kule", "Dmuchawa znów tłoczy tyle helu, ile trzeba.", Do("60×", |a| plant(a, |p| p.dry < 860.0))).show(helium).needs(GAS),
        s("Zacznij następny dyżur", "Ta sama elektrownia, inna usterka.", Do("Od nowa", |a| anew(a, Spot::Blower))).fresh(),
        Step { crew: Some(|r| swap(r, Spot::Helium)), ..s("Znajdź ciśnienie helu", "Hel jest ściśnięty do ponad 60 barów, bo gęsty zabiera więcej ciepła.", Do("Ciśnienie helu", |a| a.topic == 2)) },
        s("Ustaw moc dla miasta", "Miasto znów chce 80% prądu.", Set("Moc zadana", |r| r.plant.target, [0.77, 0.80, 0.83])).show(helium).needs(GAS),
        s("Porównuj trzy liczby", "Tym razem kule prawie nic nie pokażą. Gdy moc zejdzie do 80%, sprawdź, co dalej się zmienia.", Do("60×", |a| duty(a, |d, p| d.fault == Spot::Helium && p.pressure() < 60.0 || d.fixed.is_some()))).hold(1).show(helium).needs(GAS),
        s("Znajdź drugą usterkę", "Dmuchawa pracuje tak, jak powinna, a ciśnienie spada. Wyślij ekipę we właściwe miejsce.", Try(|a| sent(a, Spot::Helium)))
            .hint("Rury z helem", "Ciśnienie spada, bo helu ubywa. Gdzieś jest szczelina w rurze.").show(helium),
        s("Poczekaj na ekipę", "Poniżej 55 barów automat wyłączyłby reaktor.", Do("60×", mended)).hold(1).show(helium).needs(GAS),
        s("Patrz, jak przybywa helu", "Ekipa zatkała szczelinę i dopuszcza nowy hel.", Do("60×", |a| plant(a, |p| p.pressure() > 64.0))).show(helium).needs(GAS),
        s("Zapamiętaj różnicę", "Za pierwszym razem zwalniała dmuchawa i grzały się kule. Za drugim dmuchawa trzymała 80%, a spadało ciśnienie. Kule prawie nic nie pokazały.", Read).show(helium),
    ],
    end: "Na dyżurze nie patrz tylko na jedną liczbę. Winnego pokazuje ta, która się zmienia, choć moc stoi. Dwa HTR dostaniesz też w zleceniu dla wyspy.",
};

fn acid(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Pręty wsunięte", percent(p.rods)), ("Bor w wodzie", format!("{} ppm", num(p.boron, 0))), ("Moc generatora", mw(p.electric))]
}
fn keeper(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Ciśnienie w reaktorze", format!("{} bar", num(p.primary.p, 0))), ("Grzałki", percent(p.keeper.heating)), ("Woda w stabilizatorze", percent(p.primary.level))]
}

pub const TWO_VALVES: Course = Course {
    name: "Dyżur przy PWR",
    about: "Prąd jest dobry, a dwa zawory po cichu przeciekają. Automat nadrabia, dopóki może.",
    fuel: Fuel::Pwr,
    given: Given::Shift(Spot::Acid),
    calm: true,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "Zaczynasz dyżur w PWR. Jeden zawór już przecieka, ale żadna lampka się nie świeci.", Start),
        s("Znajdź bor", "Bor w wodzie łapie neutrony, tak samo jak pręty. Zwykle automat rusza prętami, a boru prawie nie zmienia.", Do("Bor w wodzie", |a| a.topic == 8)),
        s("Ustaw moc dla miasta", "Miasto chce 80% prądu. Ustaw mniej więcej tyle.", Set("Moc zadana", |r| r.plant.target, [0.77, 0.80, 0.83])).show(acid),
        s("Patrz, co robi automat", "Prąd spadnie do 80% i stanie. Zobacz, co będzie się dalej zmieniać.", Do("60×", |a| duty(a, |d, p| p.boron > 865.0 || d.fixed.is_some()))).hold(1).show(acid),
        s("Znajdź usterkę", "Pręty są już prawie wyjęte, a moc wcale nie rośnie. Coś łapie neutrony zamiast nich. Wyślij tam ekipę.", Try(|a| sent(a, Spot::Acid)))
            .hint("Zawór z roztworem boru", "Boru w wodzie przybywa, bo zawór się nie domyka. Automat wyjmuje pręty, żeby to nadrobić.").show(acid),
        s("Poczekaj na ekipę", "Gdy pręty wyjdą całe, automatowi zabraknie zapasu i moc zacznie spadać.", Do("60×", mended)).hold(1).show(acid),
        s("Patrz, jak wracają pręty", "Automat dolewa czystej wody. Boru ubywa, więc pręty znów są potrzebne.", Do("60×", |a| plant(a, |p| p.rods > 0.09))).show(acid),
        s("Zacznij następny dyżur", "Ta sama elektrownia, inny zawór.", Do("Od nowa", |a| anew(a, Spot::Acid))).fresh(),
        Step { crew: Some(|r| swap(r, Spot::Spray)), ..s("Znajdź ciśnienie w reaktorze", "150 barów trzyma stabilizator: grzałki robią w nim parę, a prysznic ją skrapla.", Do("Ciśnienie w reaktorze", |a| a.topic == 2)) },
        s("Ustaw moc dla miasta", "Miasto znów chce 80% prądu.", Set("Moc zadana", |r| r.plant.target, [0.77, 0.80, 0.83])).show(keeper),
        s("Patrz na grzałki", "Najpierw to one nadrabiają usterkę. Zobacz, co się stanie, gdy będą już grzały z całej siły.", Do("60×", |a| duty(a, |d, p| d.fault == Spot::Spray && steady(p) && p.primary.p < 146.0 || d.fixed.is_some()))).hold(1).show(keeper),
        s("Znajdź drugą usterkę", "Grzałki pracują na 100%, a ciśnienie i tak spada. Wody nie ubywa, więc nic nie cieknie na zewnątrz. Co zjada parę?", Try(|a| sent(a, Spot::Spray)))
            .hint("Prysznic stabilizatora", "Prysznic się nie domyka. Zimne krople skraplają parę szybciej, niż grzałki ją robią.").show(keeper),
        s("Poczekaj na ekipę", "Gdyby ciśnienie spadło za nisko, automat wyłączyłby reaktor.", Do("60×", mended)).hold(1).show(keeper),
        s("Patrz, jak wraca ciśnienie", "Prysznic jest zamknięty, a grzałki dalej grzeją.", Do("60×", |a| plant(a, |p| p.primary.p > 149.0))).show(keeper),
        s("Zapamiętaj ślady", "Automat ukrywa usterkę tym, co ma pod ręką: prętami albo grzałkami. Patrz więc nie tylko na wynik, ale też na to, ile go kosztuje.", Read).show(keeper),
    ],
    end: "Trzecia podobna usterka to pęknięta rurka wytwornicy. Wtedy ubywa wody w stabilizatorze, a dawka na zewnątrz rośnie. W CANDU szukaj tych samych śladów, tylko zamiast boru pilnuj poziomu moderatora.",
};

/// Nastepna zmiana w CANDU: zbiornik moderatora znow jest pelny, a moc od razu nastawiona na 80%.
fn next(r: &mut Run, fault: Spot) {
    if r.shift.as_ref().is_some_and(|d| d.fault == fault) { return }
    swap(r, fault);
    let p = &mut r.plant;
    (p.bath.mass, p.bath.level, p.target) = (1.0, 1.0, 0.8);
}
fn tank(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Moc generatora", mw(p.electric)), ("Woda w stabilizatorze", percent(p.primary.level)), ("Moderator w zbiorniku", percent(p.bath.level))]
}
fn pipes(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    let added = 12.0 * p.spec.primary.map_or(0.0, |l| l.scale) * p.keeper.flow.max(0.0);
    vec![("Moderator w zbiorniku", percent(p.bath.level)), ("Woda w stabilizatorze", percent(p.primary.level)), ("Dolewana woda", format!("{} kg/s", num(added, 1))), ("Dawka na zewnątrz", sievert(p.dose.outside))]
}
fn whole(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Moderator w zbiorniku", percent(p.bath.level)), ("Woda w stabilizatorze", percent(p.primary.level)), ("Ciśnienie w reaktorze", format!("{} bar", num(p.primary.p, 0))), ("Grzałki", percent(p.keeper.heating))]
}
const POST: &[Need] = &[
    (|p| p.scram.is_some(), "Reaktor się wyłączył i miasto nie ma prądu. Zacznij ten dyżur od nowa.", "Od nowa"),
    (|p| p.drained(), "Moderatora jest mniej niż 90%, więc automat wsunął pręty. Zacznij ten dyżur od nowa i wyślij ekipę wcześniej.", "Od nowa"),
    (|p| !p.grid, "Turbina stoi i miasto nie ma prądu. Zacznij ten dyżur od nowa.", "Od nowa"),
    AUTO,
];
/// Ekipa pojechala nie tam: dlaczego to nie moze byc to miejsce.
fn astray(a: &App) -> Option<(&'static str, &'static str)> {
    let r = a.run.as_ref()?;
    let d = r.shift.as_ref()?;
    let to = d.team?.0;
    let why = match (to, d.fault) {
        _ if to == d.fault => return None,
        (Spot::Gauge, _) => "Ten czujnik mierzy wodę w wytwornicy, a tam nic się nie zmienia. Poczekaj na ekipę i wybierz inne miejsce.",
        (Spot::Cooling, _) => "Gdy słabnie ta pompa, w skraplaczu rośnie ciśnienie i ubywa prądu. A prąd stoi w miejscu. Poczekaj na ekipę i wybierz inne miejsce.",
        (Spot::Tube, Spot::Bath) => "Przez pękniętą rurkę ucieka gorąca woda, więc ubywałoby jej w stabilizatorze. A tam stoi na 60%. Poczekaj na ekipę i wybierz inne miejsce.",
        (Spot::Tube, _) => "Przez pękniętą rurkę ucieka woda, a tu automat bez trudu trzyma w stabilizatorze 60%. Spada tylko ciśnienie. Poczekaj na ekipę i wybierz inne miejsce.",
        (Spot::Spray, Spot::Bath) => "Zepsuty prysznic obniża ciśnienie w reaktorze, a ono stoi w miejscu. Poczekaj na ekipę i wybierz inne miejsce.",
        (Spot::Spray, _) => "Zepsuty prysznic obniża ciśnienie, ale wody nie zabiera. Tu jest odwrotnie: ciśnienie stoi, a wody ubywa. Poczekaj na ekipę i wybierz inne miejsce.",
        _ => "Zbiornik moderatora jest pełny, więc stamtąd nic nie ucieka. Poczekaj na ekipę i wybierz inne miejsce.",
    };
    Some((why, if r.speed < 60.0 || r.paused { "60×" } else { "" }))
}
/// W trzecim dyzurze gracz sam decyduje, kiedy widac juz dosc.
fn alone(r: &Run) -> (&'static str, &'static str) {
    if !steady(&r.plant) || r.plant.primary.p > 98.0 { return (if r.speed < 60.0 || r.paused { "60×" } else { "" }, "Jeszcze za wcześnie. Przyspiesz czas i poczekaj, aż moc zejdzie do 80%, a automat dopełni stabilizator.") }
    ("Prysznic stabilizatora", "Moderatora i wody w stabilizatorze jest tyle co zawsze, więc nic nie ucieka. Spada ciśnienie, choć grzałki grzeją z całej siły. Coś skrapla parę.")
}

pub const TWO_WATERS: Course = Course {
    name: "Dyżur w CANDU",
    about: "W tym reaktorze są dwie osobne wody i każda może uciec. Prąd tego nie pokaże, więc szukaj śladów.",
    fuel: Fuel::Heavy,
    given: Given::Shift(Spot::Bath),
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "Zaczynasz dyżur w CANDU. Gorąca woda płynie w rurach z paliwem, a chłodna stoi w zbiorniku wokół nich. Coś już się psuje, ale żadna lampka się nie świeci.", Start),
        s("Znajdź moderator", "To ta chłodna woda ze zbiornika. Spowalnia neutrony i bez niej reakcja gaśnie.", Do("Moderator", |a| a.topic == 17)).needs(POST),
        s("Ustaw moc dla miasta", "Miasto chce 80% prądu. Ustaw mniej więcej tyle.", Set("Moc zadana", |r| r.plant.target, [0.77, 0.80, 0.83])).needs(POST).show(tank),
        s("Patrz, co się zmienia", "Reaktor zejdzie do 80%. Potem wszystko powinno stać w miejscu. Sprawdź, czy naprawdę stoi.", Do("60×", |a| duty(a, |d, p| steady(p) && p.bath.level < 0.97 || d.fixed.is_some()))).hold(1).needs(POST).show(tank),
        s("Znajdź usterkę", "Prądu jest w sam raz, a jednak jedna liczba powoli się zmienia. Wyślij ekipę we właściwe miejsce, zanim miasto cokolwiek zauważy.", Try(|a| sent(a, Spot::Bath))).needs(POST).advice(astray)
            .hint("Zbiornik moderatora", "Moderatora było 100%, a jest już mniej niż 97%. Ucieka ze zbiornika.").show(tank),
        s("Poczekaj na ekipę", "Sprawdzenie trwa 20 minut, a przez ten czas ubędzie ok. 1% moderatora. Granica to 90%, więc zdążysz.", Do("60×", mended)).hold(1).needs(POST).show(tank),
        s("Patrz, jak przybywa wody", "Ekipa zatkała dziurę i dolewa to, co uciekło.", Do("60×", |a| plant(a, |p| p.bath.level > 0.995))).needs(POST).show(tank),
        s("Zobacz, co się nie zmieniło", "Prąd był cały czas taki sam. Zmieniłby się dopiero przy 90% moderatora. Niżej zaczyna się rdzeń, więc automat wsunąłby pręty i w kilka minut miasto straciłoby cały prąd.", Read).show(tank),
        s("Zacznij następny dyżur", "Ta sama elektrownia, inna usterka.", Do("Od nowa", |a| anew(a, Spot::Bath))).fresh(),
        Step { crew: Some(|r| next(r, Spot::Tube)), ..s("Porównuj cztery liczby", "Moc właśnie schodzi do 80%. Woda stygnie, więc się kurczy i w stabilizatorze jej ubywa. Zdrowy automat w kwadrans dolewa ją do 60%. Sprawdź, czy teraz mu się uda.", Do("60×", |a| duty(a, |d, p| d.fault == Spot::Tube && steady(p) && p.primary.level < 0.46 || d.fixed.is_some()))).needs(POST).show(pipes) },
        s("Znajdź drugą usterkę", "Automat dolewa już tyle, ile umie, a wody i tak ubywa. W obudowie jest sucho. Którędy ta woda ucieka?", Try(|a| sent(a, Spot::Tube))).needs(POST).advice(astray)
            .hint("Rurki wytwornicy pary", "Na rysunku jest napis „skażona para”, a dawka na zewnątrz wzrosła. Woda z reaktora trafia więc do pary, a stykają się tylko w rurkach wytwornicy.").show(pipes),
        s("Poczekaj na ekipę", "Gdyby stabilizator się opróżnił, ciśnienie by spadło i automat wyłączyłby reaktor.", Do("60×", mended)).hold(1).needs(POST).show(pipes),
        s("Patrz, jak wraca woda", "Nic już nie ucieka, więc automat nadrabia straty.", Do("60×", |a| plant(a, |p| p.primary.level > 0.58))).needs(POST).show(pipes),
        s("Zacznij trzeci dyżur", "Teraz bez pomocy.", Do("Od nowa", |a| anew(a, Spot::Bath))).fresh(),
        Step { crew: Some(|r| next(r, Spot::Spray)), ..s("Znajdź trzecią usterkę", "Przyspiesz czas i porównuj cztery liczby. Gdy będziesz wiedzieć, co się dzieje, wyślij ekipę. Znasz już ślady obu wycieków.", Try(|a| sent(a, Spot::Spray))).guide(alone).needs(POST).advice(astray).show(whole) },
        s("Poczekaj na ekipę", "Poniżej 86 barów automat wyłączyłby reaktor.", Do("60×", mended)).hold(1).needs(POST).show(whole),
        s("Zapamiętaj trzy ślady", "Ubywa moderatora: cieknie zbiornik. Ubywa wody w stabilizatorze: pękła rurka. Wody nie ubywa, a spada ciśnienie: nie domyka się prysznic. Prąd za każdym razem był dobry.", Read).show(whole),
    ],
    end: "Taką dobę dostaniesz w zleceniu Kopalnia uranu na 650 MW. Przyjdzie jedna z tych trzech usterek albo zużyje się pompa chłodząca. Tylko ona od razu zabiera prąd. Zapamiętaj zdrowe liczby i często je porównuj.",
};
