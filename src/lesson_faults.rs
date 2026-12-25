//! Lekcje o awariach, ktorych brakowalo: rura zasilajaca, slabnaca pompa, PWR bez pradu i wyrwany pret.

use super::*;
use crate::app::sievert;
use crate::plant::Source;
use crate::shift::{Place as Spot, Shift};

/// Pekla rura zasilajaca: przed pompa albo za nia.
fn cut(a: &App, behind: bool) -> bool {
    a.run.as_ref().is_some_and(|r| r.hole.is_some_and(|h| h.2 == Role::Feed) && r.plant.hole.is_some() == behind)
}
fn off(p: &Plant) -> f64 {
    p.scram.map_or(0.0, |s| p.time - s.1)
}
fn spill(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Wyciek", format!("{} kg/s", num(r.plant.leak, 0))), ("Poziom wody", format!("{} m", num(r.plant.level(), 1))), ("Dawka na zewnątrz", sievert(r.plant.dose.outside))]
}
const LATE: Need = (|p| p.bare() > 0.02, "Rdzeń zdążył się odsłonić. Zacznij od nowa i wyłącz reaktor zaraz po pęknięciu rury.", "Od nowa");

pub const FEED: Course = Course {
    name: "Pęknięta rura zasilająca",
    about: "Woda nie wraca do reaktora. Liczą się sekundy i to, po której stronie pompy pękła rura.",
    fuel: Fuel::Bwr,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "Rurą zasilającą woda wraca ze skraplacza do reaktora. Pompa wpycha w nią dwie tony wody na sekundę.", Start),
        s("Wybierz awarię", "Za pierwszym razem nic nie rób. Wszystko zostawimy automatowi.", Do("Pęknięcie rury", |a| a.breaking || cut(a, false))),
        s("Rozerwij rurę przed pompą", "To strona skraplacza. Woda wyleje się na podłogę, a pompa nie będzie miała czego tłoczyć.", Do("Rura przed pompą", |a| cut(a, false))).hold(1),
        s("Patrz na wodę", "Reaktor pracuje dalej i wciąż wysyła parę do turbiny. Wody ubywa, a nowej nie ma.", Do("10×", |a| cut(a, false) && plant(a, |p| p.bare() > 0.5))).hold(2).show(depth),
        s("Policz sekundy", "Automat wyłączył reaktor dopiero po minucie, bo czekał na niski poziom. Potem otworzył zawory, żeby wtrysk mógł dolać wodę. Połowa rdzenia zdążyła się odsłonić.", Read).show(depth),
        s("Zacznij od nowa", "Teraz ty będziesz szybszy.", Do("Od nowa", |a| plant(a, |p| p.scram.is_none() && p.feed_on))).fresh(),
        s("Wybierz tę samą awarię", "Przygotuj się: zaraz po pęknięciu wyłącz reaktor.", Do("Pęknięcie rury", |a| a.breaking || cut(a, false))),
        s("Rozerwij tę samą rurę", "Masz ok. pół minuty.", Do("Rura przed pompą", |a| cut(a, false))).hold(1),
        s("Naciśnij SCRAM", "Wyłączony reaktor gotuje wodę 30 razy wolniej.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some()))).show(depth).needs(&[LATE]),
        s("Poczekaj dziesięć minut", "Rura dalej jest pęknięta, a pompa dalej nic nie tłoczy.", Do("60×", |a| plant(a, |p| off(p) > 600.0 && p.bare() == 0.0))).hold(1).show(depth).needs(&[LATE]),
        s("Porównaj obie próby", "Rdzeń cały czas był pod wodą. Ta sama dziura, a zdecydowało pół minuty. Dopóki reaktor pracuje, każda sekunda kosztuje go dwie tony wody.", Read).show(depth),
        s("Zacznij od nowa", "Jest jeszcze druga strona pompy.", Do("Od nowa", |a| plant(a, |p| p.scram.is_none() && p.feed_on))).fresh(),
        s("Wybierz awarię trzeci raz", "Za pompą rura łączy się wprost z reaktorem.", Do("Pęknięcie rury", |a| a.breaking || cut(a, true))),
        s("Rozerwij rurę za pompą", "W reaktorze jest 70 barów, a na zewnątrz jeden. Zgadnij, w którą stronę popłynie woda.", Do("Rura za pompą", |a| cut(a, true))).hold(1),
        s("Patrz na dawkę", "Woda ucieka z samego reaktora, a dziura jest poza obudową.", Do("1×", |a| cut(a, true) && plant(a, |p| p.dose.outside > 10.0))).hold(2).show(spill),
        s("Zobacz różnicę", "Dawka wzrosła sto razy. SCRAM tego nie zatrzyma, bo woda dalej ucieka. Prawdziwe elektrownie mają w tej rurze zawór zwrotny: przepuszcza wodę tylko w stronę reaktora.", Read).show(spill),
    ],
    end: "Zapamiętaj: gdy woda przestaje wracać, najpierw SCRAM. Nie czekaj na automat, bo on reaguje dopiero na niski poziom. W zwykłej grze rozerwij tę rurę w PWR i sprawdź, co robi wytwornica.",
};

fn vacuum(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Moc reaktora", mw(r.plant.power())), ("Prąd do sieci", mw(r.plant.electric)), ("Ciśnienie w skraplaczu", format!("{} kPa", num(100.0 * r.plant.back(), 0)))]
}
fn duty(a: &App, f: impl Fn(&Shift, &Plant) -> bool) -> bool {
    a.run.as_ref().is_some_and(|r| r.shift.as_ref().is_some_and(|d| f(d, &r.plant)))
}

pub const PUMP: Course = Course {
    name: "Skraplacz traci próżnię",
    about: "Dyżur, na którym prądu ubywa, a panel mówi, że wszystko działa. Znajdź winnego po próżni.",
    fuel: Fuel::Bwr,
    given: Given::Shift(Spot::Cooling),
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "Zaczynasz dyżur. Coś już się psuje, ale żadna lampka się nie świeci.", Start),
        s("Ustaw moc dla miasta", "Miasto chce 80% prądu. Ustaw mniej więcej tyle.", Set("Moc zadana", |r| r.plant.target, [0.77, 0.80, 0.83])).calm().show(vacuum),
        s("Znajdź miernik próżni", "Za turbiną ma być prawie pusto, wtedy para mocno pcha łopatki. Ten miernik mówi, ile pary tam zostało: im mniej, tym lepiej.", Do("Ciśnienie w skraplaczu", |a| a.topic == 4)).calm(),
        s("Pilnuj obu liczb", "Reaktor zejdzie do 80% i dalej będzie grzał tak samo. Porównuj prąd i ciśnienie w skraplaczu.", Do("60×", |a| duty(a, |d, p| p.back() > 0.2 || d.fixed.is_some()))).calm().show(vacuum),
        s("Znajdź usterkę", "Prądu ubyło, a w skraplaczu przybyło pary. Co powinno ją skraplać? Wyślij tam ekipę.", Try(|a| duty(a, |d, _| d.team.is_some_and(|t| t.0 == Spot::Cooling) || d.fixed.is_some()))).calm()
            .hint("Pompa chłodząca", "Zimna woda, którą tłoczy pompa chłodząca. Panel mówi, że pompa pracuje, ale robi to coraz słabiej.").show(|r| vacuum(r).split_off(2)),
        s("Poczekaj na ekipę", "Sprawdzenie trwa 20 minut, a próżnia dalej słabnie. Gdyby zanikła do końca, automat odciąłby turbinę.", Do("60×", |a| duty(a, |d, _| d.fixed.is_some()))).hold(1).calm().show(vacuum),
        s("Patrz, jak wraca prąd", "Pompa znów tłoczy pełną parą i skraplacz stygnie.", Do("60×", |a| plant(a, |p| p.back() < 0.1))).calm().show(vacuum),
        s("Zatrzymaj pompę zupełnie", "Teraz sprawdź, przed czym ekipa cię uratowała.", Do("Pompa chłodząca", |a| plant(a, |p| p.cooling_set == 0.0))).show(vacuum),
        s("Patrz na próżnię", "Ciśnienie w skraplaczu rośnie teraz z sekundy na sekundę.", Do("10×", |a| plant(a, |p| p.cooling_set == 0.0 && p.scram.is_some()))).hold(1).show(vacuum),
        s("Zobacz kolejność", "Najpierw znikła próżnia i automat odciął turbinę. Obejście też prowadzi do skraplacza, więc para nie miała dokąd płynąć. Ciśnienie w reaktorze wzrosło i automat go wyłączył.", Read)
            .show(|r| vec![("Ciśnienie w skraplaczu", format!("{} kPa", num(100.0 * r.plant.back(), 0))), ("Ciśnienie w reaktorze", format!("{} bar", num(r.plant.vessel.s.p, 0)))]),
    ],
    end: "Na dyżurze porównuj trzy rzeczy. Prądu mniej, a próżnia dobra: ucieka para, sprawdź obejście. Prądu mniej i próżnia słaba: sprawdź pompę chłodzącą. Prąd dobry, a woda na rysunku opada: kłamie czujnik. Tak samo próżnię psuje powietrze, gdy pęknie rura za turbiną.",
};

fn sinks(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    vec![("Woda w wytwornicy", format!("{} m", num(p.level(), 1))), ("Woda w reaktorze ma", deg(p.primary.t)), ("Czas od awarii", format!("{} min", num(off(p) / 60.0, 0)))]
}
fn diesel(p: &Plant) -> bool {
    p.backup.on[Source::Diesel as usize]
}
fn revive(r: &Run) -> (&'static str, &'static str) {
    let p = &r.plant;
    if !diesel(p) && p.lost { return ("Diesle", "Wytwornica jest sucha, bo jej mała pompa nie ma prądu. Włącz diesle.") }
    if !p.injection_ok { return ("Wtrysk awaryjny", "W reaktorze ubyło wody. Włącz wtrysk, żeby ją uzupełnił.") }
    (if r.speed < 60.0 { "60×" } else { "" }, "Mała pompa napełnia wytwornicę, a wtrysk reaktor. Poczekaj, aż oba będą pełne.")
}
const LIT: Need = (|p| diesel(p) && p.lost, "Diesle pracują, a teraz miało ich nie być. Wyłącz je.", "Diesle");

pub const DARK: Course = Course {
    name: "PWR bez prądu",
    about: "Znika sieć i stają wielkie pompy. Zobacz, co i tak chłodzi rdzeń i kiedy przestaje.",
    fuel: Fuel::Pwr,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To PWR. Pompa obiegowa pcha 17 ton wody na sekundę przez rdzeń i wytwornicę pary. Potrzebuje do tego prądu z sieci.", Start),
        s("Odetnij prąd", "Burza zrywa linie. Reaktor sam zrobi SCRAM, ale paliwo dalej grzeje.", Do("Brak prądu", |a| plant(a, |p| p.lost))),
        s("Poczekaj kwadrans", "Diesle zaraz ruszą. Wielkiej pompy nie uciągną. Zasilą tylko małą, która dolewa wody do wytwornicy.", Do("60×", |a| plant(a, |p| p.lost && off(p) > 900.0))).hold(1).show(sinks).needs(&[(|p| p.lost && !diesel(p), "Diesle są wyłączone. Włącz je, żeby zobaczyć, co potrafią.", "Diesle")]),
        s("Znajdź to, co pcha wodę", "Pompa stoi, a woda w reaktorze nie grzeje się bardziej. Gorąca woda jest lżejsza i sama płynie w górę, do wytwornicy. Tam stygnie i opada pod rdzeń. To obieg naturalny.", Read).show(sinks),
        s("Wyłącz diesle", "Obieg naturalny nie potrzebuje prądu. A mała pompa?", Do("Diesle", |a| plant(a, |p| p.lost && !diesel(p)))).show(sinks),
        s("Patrz na wytwornicę", "Woda w niej wrze i zabiera ciepło, ale nikt nie dolewa nowej.", Do("60×", |a| plant(a, |p| p.level() < 0.3))).hold(1).show(sinks).needs(&[LIT]),
        s("Patrz na reaktor", "Wytwornica wyschła. Woda w reaktorze dalej krąży, tylko nie ma już komu oddać ciepła.", Do("60×", |a| plant(a, |p| p.primary.boiling))).show(sinks).needs(&[LIT]),
        s("Uratuj rdzeń", "Woda w reaktorze zaczyna wrzeć i ucieka zaworem stabilizatora. Za ok. godzinę paliwo zacznie się topić. Przywróć to, czego zabrakło.", Try(|a| plant(a, |p| !p.dark && p.injection_ok && p.level() > 6.0 && !p.primary.boiling && p.bare() == 0.0))).guide(revive).show(sinks),
        s("Zobacz, kto odebrał ciepło", "Wystarczyła jedna mała pompa. Wytwornica jest znów pełna, zabiera ciepło, a reaktor ostygł i wypełnił się wodą.", Read).show(sinks),
    ],
    end: "W PWR pilnuj wody w wytwornicy: dopóki tam jest, rdzeń jest bezpieczny. Małą pompę napędza też para, a wtedy wystarczą jej akumulatory. W tej elektrowni starczyłyby na cztery godziny. CANDU chłodzi się tak samo.",
};

fn spike(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Pełna moc", mw(r.plant.spec.rated)), ("Najwyższa moc", mw(r.plant.peak)), ("Moc reaktora", mw(r.plant.power()))]
}
fn pulled(p: &Plant) -> bool {
    p.core.pulled.is_some()
}
/// Od wyrwania preta minelo tyle sekund.
fn since(p: &Plant) -> f64 {
    p.events.iter().rev().find(|e| e.1.starts_with("Pręt wyrwany")).map_or(0.0, |e| p.time - e.0)
}

pub const ROD: Course = Course {
    name: "Wyrwany pręt w PWR",
    about: "Moc skacze czterokrotnie w ułamku sekundy. Sprawdź, kto ją zatrzyma: automat czy paliwo.",
    fuel: Fuel::Pwr,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "Pręty łapią neutrony. W PWR ciśnienie 150 barów mogłoby wypchnąć pręt z rdzenia, gdyby pękła jego obudowa na pokrywie reaktora.", Start),
        s("Wyrwij pręt", "Neutronów nagle przybędzie. Automat jest włączony.", Do("Wyrwany pręt", |a| plant(a, |p| pulled(p) && p.scram.is_some()))),
        s("Zobacz, jak wysoko skoczyła moc", "Prawie cztery razy powyżej pełnej. SCRAM ruszył od razu, ale pręty spadają ponad sekundę, a moc zaczęła opadać wcześniej. Sprawdź, kto był szybszy.", Read).show(spike),
        s("Zacznij od nowa", "Ta sama awaria, tylko bez automatu.", Do("Od nowa", |a| plant(a, |p| !pulled(p) && p.scram.is_none()))).fresh(),
        s("Wyłącz automat", "Teraz nikt nie zrobi SCRAM.", Do("Automat", |a| plant(a, |p| !p.auto))),
        s("Wyrwij pręt jeszcze raz", "Zgadnij, czy reaktor się rozpadnie.", Do("Wyrwany pręt", |a| plant(a, pulled))).hold(1).calm(),
        s("Poczekaj kilkanaście sekund", "Patrz na moc reaktora.", Do("1×", |a| plant(a, |p| pulled(p) && p.scram.is_none() && since(p) > 15.0))).hold(2).calm().show(spike),
        s("Znajdź hamulec", "Moc skoczyła i sama opadła. Rozgrzane paliwo łapie więcej neutronów i hamuje reakcję. Teraz stoi ok. 20% powyżej pełnej, bo tyle ciepła wystarcza, żeby zastąpić brakujący pręt.", Read)
            .show(|r| vec![("Moc reaktora", mw(r.plant.power())), ("Średnia temperatura paliwa", deg(r.plant.fuel))]),
        s("Wyłącz reaktor", "Hamulec w paliwie daje czas, ale nie gasi reakcji. Zrób to sam.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some()))).show(spike),
        s("Poczekaj na pręty", "Jednego brakuje, a pozostałe i tak wystarczą.", Do("1×", |a| plant(a, |p| p.scram.is_some() && p.power() < 0.1 * p.spec.rated))).hold(1).show(spike),
    ],
    end: "Paliwo zahamowało samo, a pręty dokończyły robotę. W BWR jest podobnie. W reaktorze testowym SL-1 paliwo prawie nie hamowało, a w RBMK moc dodawała jeszcze para. Oba zniszczysz tym samym przyciskiem w ich własnych lekcjach.",
};
