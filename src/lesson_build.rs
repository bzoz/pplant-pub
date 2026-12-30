//! Lekcje o budowaniu reaktorow innych niz BWR i PWR: okret, kule, ciezka woda i grafit.

use super::*;
use crate::app::sievert;

fn sub() -> Plan {
    Plan::preset(Fuel::Sub)
}
fn pebble() -> Plan {
    Plan::preset(Fuel::Pebble)
}
fn heavy() -> Plan {
    Plan::preset(Fuel::Heavy)
}
fn rbmk() -> Plan {
    Plan::preset(Fuel::Rbmk)
}

fn sailing(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Ciśnienie w skraplaczu", format!("{} kPa", num(100.0 * r.plant.back(), 0))), ("Obroty turbiny", percent(r.plant.speed)), ("Prędkość okrętu", format!("{} {}", num(r.plant.knots, 0), tr("w.")))]
}

pub const SHIP: Course = Course {
    name: "Zbuduj okręt podwodny",
    about: "Reaktor musi zmieścić się w kadłubie, a zamiast chłodni masz morze.",
    fuel: Fuel::Sub,
    given: Given::Less(sub, &[Kind::Vessel, Kind::Core, Kind::Sea]),
    calm: true,
    rough: false,
    steps: &[
        s("Postaw zbiornik reaktora", "Wytwornica, turbina i śruba już stoją. Kadłub nie urośnie, więc wszystko musi się w nim zmieścić. Rury do reaktora podłączą się same.", Place(Kind::Vessel)),
        s("Wstaw mały rdzeń", "Ma tylko 1,5 m szerokości, trzy razy mniej niż w elektrowni. Działa, bo uran jest wzbogacony do 93%. Dzięki temu wystarcza też na wiele lat.", Place(Kind::Core)),
        s("Postaw czerpnię", "Na lądzie ciepło zabiera chłodnia. Tutaj zrobi to morze. Czerpnia jest otworem w dnie, dlatego wystaje poza kadłub.", Place(Kind::Sea)),
        s("Oddaj ciepło morzu", "Ciepła woda ze skraplacza wypływa na zewnątrz.", Join(Role::Hot, (Kind::Condenser, 2), (Kind::Sea, 0), TRACK)),
        s("Nabierz zimnej wody", "Drugą rurą zimna woda płynie z morza do skraplacza. Morska woda nie miesza się z wodą z reaktora.", Join(Role::Cold, (Kind::Sea, 1), (Kind::Condenser, 3), TRACK)),
        s("Wstaw pompę", "Stoi nisko, przy samej czerpni. Pompa dobrze pcha wodę, ale źle ją zasysa.", Gear(Kind::Pump, Role::Cold)),
        s("Uruchom reaktor", "Kadłub jest pełny, okręt może płynąć.", Start),
        s("Zatrzymaj pompę morskiej wody", "Śrubą kręci para, a nie ta pompa. Zgadnij, czy okręt popłynie dalej.", Do("Pompa chłodząca", |a| plant(a, |p| p.cooling_set == 0.0))).show(sailing),
        s("Patrz na skraplacz", "Nikt nie zabiera ciepła, więc para się nie skrapla.", Do("10×", |a| plant(a, |p| p.cooling_set == 0.0 && !p.turbine_on && p.knots < 10.0))).hold(1).show(sailing),
        s("Włącz pompę", "Para stłoczyła się za turbiną, więc automat ją odciął i śruba staje. Przywróć chłodzenie.", Do("Pompa chłodząca", |a| plant(a, |p| p.cooling_set > 0.0))).show(sailing),
        s("Poczekaj na próżnię", "Para znów zamienia się w wodę, a woda zajmuje o wiele mniej miejsca. Tak powstaje próżnia.", Do("10×", |a| plant(a, |p| p.back() < 0.1))).hold(1).show(sailing),
        s("Włącz turbinę", "Reaktor cały czas pracował, więc para już czeka.", Do("Turbina", |a| plant(a, |p| p.turbine_on))).hold(1).show(sailing),
        s("Poczekaj na obroty", "Wał rozpędza się powoli.", Do("60×", |a| plant(a, |p| p.in_step() || p.grid))).hold(1).show(sailing),
        s("Połącz wał ze śrubą", "Na lądzie w tym miejscu byłaby sieć.", Do("Wał śruby", |a| plant(a, |p| p.grid))).hold(2).show(sailing),
        s("Płyń", "Śruba łapie wodę i okręt przyspiesza.", Do("10×", |a| plant(a, |p| p.grid && p.knots > 20.0))).hold(1).show(sailing),
    ],
    end: "Okręt to PWR w miniaturze: te same dwa obiegi, tylko chłodnią jest morze. Jak płynąć po cichu, pokazuje lekcja Cisza pod wodą. W zwykłej grze otwórz gotowy okręt i sprawdź, co jeszcze zmieści się w kadłubie.",
};

fn helium(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Ciśnienie helu", format!("{} bar", num(r.plant.pressure(), 0))), ("Najgorętsza kula", deg(r.plant.dry)), ("Dawka na zewnątrz", sievert(r.plant.dose.outside))]
}

pub const PEBBLES: Course = Course {
    name: "Zbuduj reaktor z kul",
    about: "Zamiast wody chłodzi go hel. Zbudujesz obieg gazu, a potem pozwolisz mu uciec.",
    fuel: Fuel::Pebble,
    given: Given::Less(pebble, &[Kind::Vessel, Kind::Core, Kind::Boiler]),
    calm: false,
    rough: false,
    steps: &[
        s("Postaw wysoki zbiornik", "Jest wysoki i wąski. Zaraz się okaże, po co.", Place(Kind::Vessel)),
        s("Wsyp kule", "Rdzeń to stos grafitowych kul wielkości piłki tenisowej. W każdej są tysiące ziarenek uranu w twardych otoczkach.", Place(Kind::Core)),
        s("Postaw wytwornicę pary", "Hel odda w niej ciepło wodzie. Rury z parą podłączą się same.", Place(Kind::Boiler)),
        s("Wyprowadź gorący hel", "Wychodzi spod złoża i ma 750 °C. Woda w PWR ma tylko trochę ponad 300 °C.", Join(Role::HotLeg, (Kind::Vessel, 2), (Kind::Boiler, 3), TRACK)),
        s("Zawróć chłodny hel", "Wraca nad złoże i przeciska się między kulami w dół. Taka rura idzie więc naokoło.", Join(Role::ColdLeg, (Kind::Boiler, 4), (Kind::Vessel, 4), TRACK)),
        s("Wstaw dmuchawę", "Gaz też trzeba pchać. Robi to dmuchawa, w grze ta sama część co pompa.", Gear(Kind::Pump, Role::ColdLeg)),
        s("Uruchom elektrownię", "Obieg helu jest zamknięty. Obudowy nie ma, bo promieniotwórczość trzymają otoczki ziarenek.", Start),
        s("Rozerwij rurę z helem", "W BWR i PWR po pęknięciu rury zaczyna się wyścig: trzeba dolewać wodę, zanim rdzeń się odsłoni. Zgadnij, co trzeba zrobić tutaj.", Do("Pęknięcie rury", |a| plant(a, |p| p.hole.is_some()))),
        s("Patrz na ciśnienie helu", "Hel ucieka i zabiera ze sobą trochę promieniotwórczości.", Do("10×", |a| plant(a, |p| p.hole.is_some() && p.scram.is_some()))).hold(1).show(helium),
        s("Poczekaj, aż hel ucieknie", "Automat wyłączył reaktor. Gazu ubywa jeszcze przez trzy kwadranse, a nikt go nie dolewa.", Do("600×", |a| plant(a, |p| p.hole.is_some() && p.pressure() < 2.0))).hold(2).show(helium),
        s("Sprawdź dawkę", "Przy ogrodzeniu wzrosła na krótko kilka razy i już wróciła do zwykłej. Sam hel nie robi się promieniotwórczy.", Read).show(helium),
        s("Poczekaj na najgorętszą chwilę", "Paliwo dalej grzeje, a chłodziwa nie ma. Temperatura rośnie. Nic nie rób, potrwa to ok. ośmiu godzin.", Do("600×", |a| plant(a, |p| p.hole.is_some() && p.time > 8.25 * 3600.0 && p.dry < p.bed.top))).hold(3).show(helium),
        s("Porównaj z granicą", "Otoczki ziarenek wytrzymują 1620 °C, a najgorętsza kula doszła do ok. 900 °C i już stygnie. Ciepło wyszło przez ścianę zbiornika, bo złoże jest wąskie. W o połowę szerszym, z tą samą dmuchawą, byłoby ponad 1500 °C.", Read)
            .show(|r| vec![("Najgorętsza kula do tej pory", deg(r.plant.bed.top)), ("Granica", deg(1620.0))]),
    ],
    end: "Nie trzeba było robić nic. Dlatego ten reaktor obywa się bez wtrysku i bez obudowy. Ceną jest mała moc: niecałe 100 MW prądu, a BWR daje prawie 1400 MW. W zwykłej grze poszerz złoże i zobacz, kiedy ostrzeże cię Sprawdzenie projektu.",
};

fn spare(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Moc reaktora", mw(r.plant.power())), ("Pręty wsunięte", percent(r.plant.rods))]
}
fn swaps(p: &Plant) -> usize {
    p.events.iter().filter(|e| e.1.starts_with("Maszyna wymieniła")).count()
}
/// Ile sekund temu maszyna skonczyla.
fn since(p: &Plant) -> f64 {
    p.events.iter().rev().find(|e| e.1.starts_with("Maszyna wymieniła")).map_or(0.0, |e| p.time - e.0)
}
const CHOKED: Need = (|p| spent(p) && p.power() < 0.15 * p.spec.rated, "To trwało za długo i reaktor zdusił ksenon. Zacznij od nowa i szybciej wymień paliwo.", "Od nowa");
fn spent(p: &Plant) -> bool {
    p.events.iter().any(|e| e.1.starts_with("Paliwo się kończy"))
}

pub const CANDU: Course = Course {
    name: "Zbuduj CANDU",
    about: "Reaktor na uran prosto z kopalni. Taki uran szybko się wypala, więc wymienisz go w czasie pracy.",
    fuel: Fuel::Heavy,
    given: Given::Less(heavy, &[Kind::Vessel, Kind::Core]),
    calm: true,
    rough: false,
    steps: &[
        s("Postaw okrągły zbiornik", "Wypełni go chłodna ciężka woda, czyli moderator. Zwalnia ona neutrony i prawie żadnego nie łapie.", Place(Kind::Vessel)),
        s("Włóż rury z paliwem", "Przez zbiornik przechodzą poziome rury. W środku leży zwykły uran, bez wzbogacania.", Place(Kind::Core)),
        s("Wyprowadź gorącą wodę", "Druga ciężka woda płynie tuż przy paliwie. Cienkie rurki zbierają ją w kolektorze nad zbiornikiem, a stąd niesie ciepło do wytwornicy.", Join(Role::HotLeg, (Kind::Vessel, 1), (Kind::Boiler, 3), TRACK)),
        s("Zamknij obieg", "Ochłodzona woda wraca do niższego kolektora, a z niego cienkimi rurkami do paliwa.", Join(Role::ColdLeg, (Kind::Boiler, 4), (Kind::Vessel, 2), TRACK)),
        s("Wstaw pompę obiegową", "Pcha wodę do zimnego kolektora. Stoi wyżej niż paliwo, tak jak w prawdziwym CANDU.", Gear(Kind::Pump, Role::ColdLeg)),
        s("Uruchom elektrownię", "Reaktor jest gotowy.", Start),
        s("Otwórz mapę rdzenia", "Każdy kwadrat to kawałek paliwa.", Do("Rdzeń", |a| a.map)),
        s("Pokaż zużycie", "Zielone paliwo jest świeże, a ciemne prawie zużyte.", Do("Zużycie", |a| a.map && a.layer == 4)).hold(1),
        s("Przeskocz miesiąc", "Uran z kopalni ma mało zapasu. Zgadnij, czy wystarczy na miesiąc.", Do("Miesiąc pracy", |a| plant(a, spent))).hold(2).show(spare),
        s("Patrz na moc", "Nie wystarczył. Automat wysunął już wszystkie pręty, a neutronów i tak brakuje.", Do("10×", |a| plant(a, |p| p.power() < 0.5 * p.spec.rated || swaps(p) > 0))).hold(1).show(spare),
        s("Wymień najstarsze paliwo", "Kliknij zaznaczoną, najciemniejszą kolumnę. Maszyna otworzy rury i włoży świeże paliwo, a reaktor będzie dalej pracował.", Do("Najciemniejsza kolumna", |a| a.map && a.layer == 4 && plant(a, |p| p.changing.is_some() || swaps(p) > 0))).show(spare).needs(&[CHOKED]),
        s("Poczekaj na maszynę", "Zajmie jej to pół godziny. Moc jeszcze trochę spadnie, zanim nowe paliwo zacznie działać.", Do("60×", |a| plant(a, |p| p.changing.is_none() && swaps(p) > 0 && p.power() > 0.98 * p.spec.rated))).show(spare)
            .needs(&[CHOKED, (|p| p.changing.is_none() && p.rods < 0.01 && since(p) > 600.0, "Jedna kolumna nie wystarczyła. Wymień następną, najciemniejszą.", "Najciemniejsza kolumna")]),
        s("Sprawdź, co się zatrzymało", "Nic. Wróciła pełna moc, automat znów wsuwa pręty, a reaktor ani razu się nie wyłączył. BWR i PWR trzeba do wymiany paliwa wyłączyć i otworzyć.", Read).show(spare),
    ],
    end: "Tani uran kosztuje pracę: prawdziwy CANDU dostaje świeże paliwo prawie codziennie. W grze wymieniaj je, zanim automat wysunie wszystkie pręty. Do czego jeszcze przydaje się moderator, pokazują lekcje Ciężka woda i CANDU: rury bez wody.",
};

fn blast(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Pełna moc", mw(r.plant.spec.rated)), ("Najwyższa moc", mw(r.plant.peak)), ("Dawka na zewnątrz", sievert(r.plant.dose.outside))]
}

pub const GRAPHITE: Course = Course {
    name: "Zbuduj RBMK",
    about: "Suchy grafit, rury z wodą i brak obudowy. Na końcu zniszczysz ten reaktor jednym prętem.",
    fuel: Fuel::Rbmk,
    given: Given::Less(rbmk, &[Kind::Vessel, Kind::Core, Kind::Lid]),
    calm: false,
    rough: true,
    steps: &[
        s("Postaw szyb reaktora", "RBMK z Czarnobyla nie ma zbiornika pod ciśnieniem, tylko betonowy szyb. Obok stoją walczak i pompa, a pod spodem jest basen. Prawdziwy ma cztery walczaki i osiem pomp.", Place(Kind::Vessel)),
        s("Włóż grafitowy rdzeń", "To suche bloki grafitu, które zwalniają neutrony. Woda i paliwo są tylko w pionowych rurach. Widać ich kilka, a w prawdziwym RBMK jest ich ponad 1600.", Place(Kind::Core)),
        s("Połóż pokrywę", "To gruba płyta, która waży 2000 ton i leży luzem. Przechodzą przez nią wszystkie rury. Każda ma własny korek, więc paliwo można wymieniać w czasie pracy.", Place(Kind::Lid)),
        s("Poprowadź parę do turbiny", "Z rur w graficie wychodzi woda z parą. W walczaku para zbiera się u góry i stąd idzie do turbiny.", Join(Role::Main, (Kind::Vessel, 1), (Kind::Turbine, 0), TRACK)),
        s("Wstaw zawór", "Odetnie parę, gdy rura pęknie za nim.", Gear(Kind::Valve, Role::Main)),
        s("Zawróć wodę do reaktora", "Skroplona woda wraca do walczaka. Stamtąd pompa obok reaktora tłoczy ją od dołu do rur w graficie.", Join(Role::Feed, (Kind::Condenser, 1), (Kind::Vessel, 2), TRACK)),
        s("Wstaw pompę zasilającą", "Ma stać nisko, pod skraplaczem. Woda sama do niej spłynie, a pompa będzie ją tylko pchać.", Gear(Kind::Pump, Role::Feed)),
        s("Uruchom elektrownię", "Sprawdzenie projektu ostrzega, że nie ma obudowy. Szczelne są tylko pomieszczenia na rury. Zobaczysz, czym to grozi.", Start),
        s("Wyrwij pręt", "W BWR para hamuje reakcję. Tutaj neutrony zwalnia grafit, więc im więcej pary, tym więcej mocy. Automat jest włączony. Sprawdź, czy zdąży.", Do("Wyrwany pręt", |a| plant(a, |p| p.shattered && p.lid[0] > 0.0))),
        s("Zobacz, co zostało", "Automat zrobił SCRAM, ale nie zdążył. Porównaj pełną i najwyższą moc: paliwo rozprysło się w wodzie, a para zerwała 2000 ton pokrywy. Nad nią był już tylko zwykły dach hali.", Read).show(blast),
    ],
    end: "RBMK dawał dużo prądu z taniego uranu, ale brakowało mu hamulca w rdzeniu i obudowy dookoła. Jak do katastrofy doszło naprawdę, zobaczysz w lekcji Czarnobyl: przycisk awaryjny. Wyrwij też pręt w PWR: ma o tym własną lekcję.",
};
