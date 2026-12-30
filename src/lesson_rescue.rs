//! Lekcje o tym, co robic po awarii: po czym ja poznac i jaka jest kolejnosc ruchow.

use super::*;
use crate::app::sievert;
use crate::plant::Source;

/// Woda w obiegu PWR przed awaria [m3].
const FULL: f64 = 315.0;

fn bars(v: f64) -> String {
    format!("{} bar", num(v, 0))
}
fn flow(v: f64) -> String {
    format!("{} kg/s", num(v, 0))
}
fn doses(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Dawka w obudowie", sievert(r.plant.dose.inside)), ("Dawka na zewnątrz", sievert(r.plant.dose.outside))]
}
/// Po czym poznac pekniecie: dwie dawki i ubytek wody.
fn signs(r: &Run) -> Vec<(&'static str, String)> {
    let mut v = doses(r);
    v.push(("Woda w stabilizatorze", percent(r.plant.primary.level)));
    v
}
fn sides(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Ciśnienie w reaktorze", bars(r.plant.primary.p)), ("Ciśnienie w wytwornicy", bars(r.plant.vessel.s.p))]
}
fn steam(r: &Run) -> Vec<(&'static str, String)> {
    let mut v = sides(r);
    v.push(("Para w wodzie reaktora", percent(r.plant.primary.void)));
    v
}
/// Ile ciezkiej wody ucieklo i ile kosztowala: 300 dolarow za kilogram.
fn bill(r: &Run) -> Vec<(&'static str, String)> {
    let t = r.plant.primary.lost / 1000.0;
    vec![("Uciekło wody", format!("{} t", num(t, 1))), ("Kosztowała", format!("{} {}", num(0.3 * t, 1), tr("mln dolarów"))), ("Rdzeń pod wodą", percent(1.0 - r.plant.bare()))]
}
/// W zadaniu: para, cisnienie i strata naraz.
fn escape(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant.primary;
    vec![("Para w wodzie reaktora", percent(p.void)), ("Ciśnienie w reaktorze", bars(p.p)), ("Uciekło wody", format!("{} t", num(p.lost / 1000.0, 1)))]
}
/// Wyscig wycieku z wtryskiem.
fn race(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Wyciek", flow(p.leak)), ("Wtrysk dolewa", flow(p.injection)), ("Woda w obiegu", format!("{} / {} m³", num(p.primary.water, 0), num(FULL, 0)))]
}
/// Cisnienie rzadzi jednym i drugim.
fn press(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Ciśnienie w reaktorze", bars(r.plant.primary.p)), ("Wyciek", flow(r.plant.leak)), ("Wtrysk dolewa", flow(r.plant.injection))]
}
fn pipes(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Rury pod wodą", percent(1.0 - r.plant.bare())), ("Najgorętsze paliwo", deg(r.plant.dry)), ("Moderator", deg(r.plant.bath.t))]
}
fn sink(r: &Run) -> Vec<(&'static str, String)> {
    let b = &r.plant.bath;
    vec![("Najgorętsze paliwo", deg(r.plant.dry)), ("Moderator", deg(b.t)), ("Moderator zabiera", mw(b.heat))]
}
fn boiling(r: &Run) -> Vec<(&'static str, String)> {
    let b = &r.plant.bath;
    vec![("Moderator", deg(b.t)), ("Ciężka woda w zbiorniku", percent(b.level)), ("Rury pod wodą", percent(1.0 - r.plant.bare()))]
}

/// W obiegu nie ma juz pary.
fn full(p: &Plant) -> bool {
    !p.primary.boiling && p.primary.void < 0.01 && p.bare() == 0.0
}
/// Czy diesle sa wlaczone; po zaniku pradu ruszaja dopiero po chwili.
fn diesel(p: &Plant) -> bool {
    p.backup.on[Source::Diesel as usize]
}
/// Suwak obejscia, gdy trzyma go gracz.
fn valve(r: &Run) -> f64 {
    if r.plant.bypass_auto { f64::NAN } else { r.plant.bypass_set }
}
/// Ruchy, ktore schladzaja reaktor; nic, gdy obejscie jest juz otwarte.
fn cool(p: &Plant) -> Option<(&'static str, &'static str)> {
    if p.bypass_auto { Some(("Obejście turbiny", "Reaktor trzeba ostudzić, żeby spadło w nim ciśnienie. Zabierz obejście automatowi.")) }
    else if p.bypass_set < 0.4 { Some(("Otwarcie obejścia", "Otwórz obejście jak najszerzej. Para zabierze ciepło do skraplacza.")) }
    else { None }
}
const PACE: &str = "60×";

/// Co dalej z peknieta rurka: SCRAM, ciepło, woda, a wtrysk na koncu.
fn tube_next(r: &Run) -> (&'static str, &'static str) {
    let p = &r.plant;
    if p.scram.is_none() { return ("SCRAM", "Najpierw wyłącz reaktor. Bez tego nie da się go ostudzić.") }
    if let Some(h) = cool(p) { return h }
    if full(p) && p.primary.p < 20.0 { return ("Wtrysk awaryjny", "Reaktor jest chłodny i pełny. Teraz wtrysk tylko pcha wodę przez pękniętą rurkę, więc go wyłącz.") }
    if !p.injection_ok { return ("Wtrysk awaryjny", "Wtrysk jest wyłączony za wcześnie, bo w reaktorze jest jeszcze para. Włącz go.") }
    // Przy 60x pelny reaktor mignalby w trzy sekundy.
    (if r.speed != 10.0 { "10×" } else { "" }, "Poczekaj, aż ciśnienie spadnie, a wtrysk wypełni reaktor wodą.")
}
pub(super) fn leak_next(r: &Run) -> (&'static str, &'static str) {
    let p = &r.plant;
    if !p.injection_ok { return ("Wtrysk awaryjny", "Bez wtrysku nikt nie dolewa wody. Włącz go.") }
    if p.scram.is_none() { return ("SCRAM", "Najpierw wyłącz reaktor. Bez tego nie da się go ostudzić.") }
    if let Some(h) = cool(p) { return h }
    (if r.speed < 60.0 { PACE } else { "" }, "Ciśnienie spada, a wtrysk przybiera. Poczekaj, aż reaktor będzie pełny.")
}
fn pipes_next(r: &Run) -> (&'static str, &'static str) {
    let p = &r.plant;
    let pace = if r.speed < 60.0 { PACE } else { "" };
    if p.dark && diesel(p) { return (pace, "Diesle ruszają. Potrwa to kilkanaście sekund.") }
    if p.dark { return ("Diesle", "Pompa, która chłodzi moderator, stoi bez prądu. Włącz diesle.") }
    if !p.injection_ok { return ("Wtrysk awaryjny", "Moderator jest bezpieczny, ale rury dalej są suche. Włącz wtrysk, bo tylko on doleje do nich wodę.") }
    (pace, "Wtrysk zalewa rury. Poczekaj, aż paliwo ostygnie.")
}

/// Wtrysk wylaczony, zanim reaktor sie napelnil.
const THIRSTY: Need = (|p| !p.injection_ok, "Wtrysk jest wyłączony, a w reaktorze brakuje wody.", "Wtrysk awaryjny");
/// Rury mialy byc suche, a wtrysk je zalewa.
const FLOODED: Need = (|p| p.injection_ok, "Wtrysk zalewa rury, a teraz miały być suche. Wyłącz go.", "Wtrysk awaryjny");
const SPILT: Need = (|p| p.bath.open, "Moderator się wylewa, a tylko on chłodzi paliwo. Zamknij zawory pod zbiornikiem.", "Wylej moderator");

pub const HEAVY_TUBE: Course = Course {
    name: "Pęknięta rurka w CANDU",
    about: "Ciężka woda ucieka z parą. Poznasz to po miernikach i zatrzymasz w czterech ruchach.",
    fuel: Fuel::Heavy,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To CANDU. Gorąca ciężka woda z reaktora płynie cienkimi rurkami wytwornicy. Dookoła nich zwykła woda zamienia się w parę dla turbiny.", Start),
        s("Przebij jedną rurkę", "W reaktorze jest 100 barów, a w wytwornicy 47. Zgadnij, w którą stronę poleci woda.", Do("Pęknięta rurka wytwornicy", |a| plant(a, |p| p.tube))),
        s("Patrz na trzy mierniki", "Stabilizator to zbiornik połączony z reaktorem. Gdy reaktor traci wodę, ubywa jej właśnie tam.", Do("10×", |a| plant(a, |p| p.dose.outside > 0.25 && p.primary.level < 0.5 || p.scram.is_some()))).hold(1).show(signs),
        s("Rozpoznaj awarię", "Wody ubywa, ale dawka w obudowie stoi, więc woda nie leje się na podłogę. Rośnie dawka na zewnątrz, bo woda wychodzi z parą. To pęknięta rurka wytwornicy.", Read).show(signs),
        s("Wyłącz reaktor", "To pierwszy ruch. Automat zrobiłby to dopiero po kwadransie, a przez ten czas uciekłoby kilkanaście ton wody.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some()))),
        s("Zabierz obejście automatowi", "Wodę przez rurkę pcha ciśnienie w reaktorze. Spadnie, gdy reaktor ostygnie. Najszybciej ostudzi go para, gdy popłynie obejściem turbiny prosto do skraplacza.", Do("Obejście turbiny", |a| plant(a, |p| !p.bypass_auto))).hold(1).show(sides),
        s("Otwórz obejście", "Przełącznik zgasł, a niżej pojawił się suwak. Automat otwierał obejście tylko trochę. Ty otwórz do końca.", Set("Otwarcie obejścia", valve, [0.4, 1.0, 1.0])).hold(2).show(sides),
        s("Poczekaj, aż zniknie para", "Woda w reaktorze zaraz zacznie wrzeć, a wtrysk awaryjny ruszy. Nie wyłączaj go, dopóki para się nie pojawi i nie zniknie.", Do("10×", |a| plant(a, |p| full(p) && p.primary.p < 20.0))).hold(3).show(steam).needs(&[THIRSTY]),
        s("Wyłącz wtrysk", "To ostatni ruch. Zrób go od razu: zwłoka przepełnia stabilizator i po minucie ucieknie potem dwa, trzy razy więcej wody.", Do("Wtrysk awaryjny", |a| plant(a, |p| !p.injection_ok))).show(sides),
        s("Policz straty", "Uciekło kilka ton. Bez ciebie w cztery godziny uciekłoby ok. 160 ton. Kilogram ciężkiej wody kosztuje ok. 300 dolarów, a zwykła woda z wtrysku rozcieńcza to, co zostało.", Read).show(bill),
        s("Zacznij od nowa", "Teraz zrobisz to bez prowadzenia.", Do("Od nowa", |a| plant(a, |p| !p.tube))).fresh(),
        s("Przebij rurkę jeszcze raz", "Reaktor znów pracuje na pełnej mocy.", Do("Pęknięta rurka wytwornicy", |a| plant(a, |p| p.tube))),
        s("Uratuj ciężką wodę", "Wyłącz i ostudź reaktor. Gdy para w nim zniknie, od razu wyłącz wtrysk: stabilizator nie musi być pełny. Czekaj przy 10×.", Try(|a| plant(a, |p| p.scram.is_some() && !p.injection_ok && full(p) && p.primary.p < 20.0))).hold(1).show(escape).guide(tube_next),
    ],
    end: "Zapamiętaj kolejność: SCRAM, obejście turbiny, pełny reaktor, wyłączony wtrysk. W PWR jest taka sama, choć w lekcji o nim wyłączyliśmy wtrysk wcześniej, żeby pokazać, co trzyma ciśnienie. Prawdziwa elektrownia ma kilka wytwornic, więc załoga odcina uszkodzoną, zanim zacznie studzić reaktor, i chłodzi go pozostałymi.",
};

pub const BIG_LEAK: Course = Course {
    name: "Duży wyciek",
    about: "Woda ucieka trzy razy szybciej, niż dolewa wtrysk. Jednym ruchem odwrócisz ten wyścig.",
    fuel: Fuel::Pwr,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To PWR. Woda w reaktorze ma ponad 300 °C i nie wrze tylko dlatego, że ściska ją 150 barów.", Start),
        s("Rozerwij rurę obiegu", "To gruba rura, którą woda wraca z wytwornicy do reaktora. Leży w obudowie. Pęknie w niej dziura wielkości spodka.", Do("Pęknięcie rury", |a| plant(a, |p| p.hole.is_some()))),
        s("Patrz na mierniki", "Zgadnij, która dawka wzrośnie i co zrobi automat.", Do("1×", |a| plant(a, |p| p.scram.is_some()))).hold(1).show(signs),
        s("Rozpoznaj awarię", "Dawka rośnie w obudowie, a na zewnątrz stoi. Przy pękniętej rurce było odwrotnie. Woda leje się więc do obudowy, która ją zatrzymuje. Automat wyłączył już reaktor.", Read).show(signs),
        s("Porównaj wyciek z wtryskiem", "Automat włączył wtrysk awaryjny. Ale przy ok. 70 barach woda ucieka szybko, a pompy wtrysku ledwo tłoczą.", Do("10×", |a| plant(a, |p| p.primary.water < 0.81 * FULL || p.primary.p < 30.0))).hold(3).show(press).needs(&[THIRSTY]),
        s("Zabierz obejście automatowi", "Ciśnienie trzyma gorąca woda, która wrze. Trzeba ją ostudzić. Zrobi to para, gdy popłynie obejściem turbiny do skraplacza.", Do("Obejście turbiny", |a| plant(a, |p| !p.bypass_auto))).show(press),
        s("Otwórz obejście", "Otwórz je do końca i patrz na wyciek i wtrysk.", Set("Otwarcie obejścia", valve, [0.4, 1.0, 1.0])).hold(1).show(press),
        s("Patrz, jak wtrysk wygrywa", "Im niższe ciśnienie, tym wolniej woda ucieka i tym więcej jej wpływa.", Do("10×", |a| plant(a, |p| p.primary.p < 15.0))).hold(2).show(press).needs(&[THIRSTY]),
        s("Poczekaj, aż reaktor się napełni", "Wtrysk tłoczy teraz ponad pięć razy więcej wody niż na początku.", Do("60×", |a| plant(a, |p| full(p) && p.primary.water > 0.99 * FULL))).show(race).needs(&[THIRSTY]),
        s("Zostaw wtrysk włączony", "Reaktor jest pełny, ale dziura została i woda dalej przez nią ucieka. Przy pękniętej rurce ciśnienia się wyrównały i wtrysk był zbędny. Tutaj wtrysku nie wyłączaj.", Read).show(race),
        s("Zacznij od nowa", "Teraz zrobisz to bez prowadzenia.", Do("Od nowa", |a| plant(a, |p| p.hole.is_none()))).fresh(),
        s("Rozerwij tę samą rurę", "Od tej chwili wody zacznie ubywać.", Do("Pęknięcie rury", |a| plant(a, |p| p.hole.is_some()))),
        s("Wygraj wyścig z wyciekiem", "Napełnij reaktor, zanim ucieknie z niego połowa wody. Automat sam by nie zdążył.", Try(|a| plant(a, |p| p.scram.is_some() && p.injection_ok && !p.bypass_auto && full(p) && p.primary.p < 20.0))).hold(1).show(race).guide(leak_next)
            .needs(&[(|p| p.primary.water < 0.5 * FULL, "Uciekła już połowa wody. Zacznij od nowa i obniż ciśnienie wcześniej.", "Od nowa")]),
    ],
    end: "Zapamiętaj: przy takim wycieku najpierw obniż ciśnienie, a wtrysku nie wyłączaj. Gdyby rura urwała się cała, ciśnienie spadłoby samo w pół minuty. Gdy rośnie dawka w obudowie, dziura jest w obudowie. Gdy rośnie dawka na zewnątrz, pękła rurka wytwornicy.",
};

pub const DRY_PIPES: Course = Course {
    name: "CANDU: rury bez wody",
    about: "Pęka rura, a wtrysk nie działa. Paliwo ratuje woda, która nigdy go nie dotyka.",
    fuel: Fuel::Heavy,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To CANDU. Paliwo leży w poziomych rurach, a rury przechodzą przez wielki zbiornik chłodnej ciężkiej wody. Nazywa się moderator.", Start),
        s("Wyłącz wtrysk", "Sprawdzisz najgorszy przypadek: pęknie rura, a wtrysk awaryjny nie zadziała.", Do("Wtrysk awaryjny", |a| plant(a, |p| !p.injection_ok))),
        s("Rozerwij rurę obiegu", "To gruba rura, którą woda wraca do reaktora. Woda z moderatora płynie osobno i nią nie ucieknie.", Do("Pęknięcie rury", |a| plant(a, |p| p.hole.is_some()))).hold(1),
        s("Patrz, jak rury wysychają", "Automat wyłączy reaktor, ale paliwo dalej grzeje. Przez ponad godzinę ubywa wody, potem paliwo zostaje bez niej.", Do("600×", |a| plant(a, |p| p.bare() > 0.95 && p.bath.heat > 8.0))).hold(2).show(pipes).needs(&[SPILT]),
        s("Zobacz, kto chłodzi paliwo", "W BWR i PWR suche paliwo zaczęłoby się topić. Tutaj gorące rury stoją w chłodnym moderatorze i oddają mu ciepło przez ścianki. Moderator to ostatni ratunek.", Read).show(sink),
        s("Otwórz miernik moderatora", "W tej awarii to najważniejszy miernik. Dopóki moderator jest chłodny, a jego zbiornik pełny, paliwo się nie stopi.", Do("Moderator", |a| a.topic == 17)).show(sink),
        s("Odetnij prąd z sieci", "Moderator chłodzi pompa na prąd. Gdy zniknie sieć, zasilą ją generatory awaryjne, czyli diesle.", Do("Brak prądu", |a| plant(a, |p| p.lost))).show(sink),
        s("Wyłącz diesle", "Teraz nikt nie chłodzi moderatora.", Do("Diesle", |a| plant(a, |p| !diesel(p)))).hold(1).show(sink),
        s("Patrz, jak moderator wrze", "Najpierw się nagrzewa. Od 100 °C zamienia się w parę i zaczyna go ubywać.", Do("600×", |a| plant(a, |p| p.bath.level < 0.93))).hold(2).show(boiling).needs(&[SPILT, FLOODED]),
        s("Uratuj rdzeń", "Im niżej opadnie moderator, tym więcej rur zostanie bez chłodzenia. Najpierw przywróć prąd jego pompie, a potem wlej wodę do rur.", Try(|a| plant(a, |p| !p.dark && p.injection_ok && p.bare() == 0.0 && p.dry < 350.0))).show(boiling).guide(pipes_next).needs(&[SPILT]),
    ],
    end: "Zapamiętaj kolejność: najpierw prąd, bo bez niego stoją wszystkie pompy. Potem wtrysk, bo on kończy awarię. Gdy wtrysk nie działa, pilnuj pompy moderatora, a masz wiele godzin na naprawę. I nigdy nie wylewaj moderatora, gdy rury są suche. Bez niego paliwo zacznie się topić po niecałych 10 minutach.",
};
