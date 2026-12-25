//! Lekcje o usterkach, ktore zdarzaja sie tylko na dyzurze w HTR i w PWR: po dwie podobne w kazdej, do odroznienia z miernikow.

use super::*;
use crate::shift::{Place as Spot, Shift};

/// Ile usterka trwa juz przed dyzurem [s]: slady widac po pol godzinie, a do SCRAM jest jeszcze ponad poltorej.
fn age(fault: Spot) -> f64 {
    match fault { Spot::Blower => 3600.0, Spot::Helium => 5100.0, Spot::Acid => 8100.0, _ => 9600.0 }
}
/// Czy cwiczebny dyzur z ta usterka jest z tych lekcji.
pub fn ours(fault: Spot) -> bool {
    matches!(fault, Spot::Blower | Spot::Helium | Spot::Acid | Spot::Spray)
}
/// Dyzur z jedna usterka; druga wlacza krok lekcji.
pub fn post(p: &Plant, fault: Spot) -> Shift {
    let mut d = Shift::drill(p.electric, Spot::Cooling);
    (d.fault, d.from, d.list) = (fault, p.time - age(fault), Spot::list(&p.spec));
    d
}
/// Nastepna zmiana: ta sama elektrownia, inna usterka.
fn swap(r: &mut Run, fault: Spot) {
    if r.shift.as_ref().is_some_and(|d| d.fault != fault) {
        r.plant.flaw = Default::default();
        r.shift = Some(post(&r.plant, fault));
    }
}
fn duty(a: &App, f: impl Fn(&Shift, &Plant) -> bool) -> bool {
    a.run.as_ref().is_some_and(|r| r.shift.as_ref().is_some_and(|d| f(d, &r.plant)))
}
fn sent(a: &App, to: Spot) -> bool {
    duty(a, |d, _| d.fault == to && (d.fixed.is_some() || d.team.is_some_and(|t| t.0 == to)))
}
fn mended(a: &App) -> bool {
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
    end: "Na dyżurze nie patrz tylko na jedną liczbę. Winnego pokazuje ta, która się zmienia, choć moc stoi. HTR dostaniesz też w zleceniu dla wyspy.",
};

fn acid(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Pręty wsunięte", percent(p.rods)), ("Bor w wodzie", format!("{} ppm", num(p.boron, 0))), ("Prąd do sieci", mw(p.electric))]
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
