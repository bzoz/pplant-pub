//! Lekcje o rodzajach reaktorow.

use super::*;
use crate::steam::at_p;

fn bars(v: f64) -> String {
    format!("{} bar", num(v, 0))
}
fn knots(v: f64) -> String {
    format!("{} {}", num(v, 1), tr("w."))
}
/// Lustro w stabilizatorze i to, od czego zalezy, czy woda zawrze.
fn cushion(r: &Run) -> Vec<(&'static str, String)> {
    let c = &r.plant.primary;
    vec![("Woda w stabilizatorze", percent(c.level)), ("Woda w reaktorze ma", deg(c.t)), ("Ciśnienie w reaktorze", bars(c.p))]
}

pub const TWO_LOOPS: Course = Course {
    name: "Dwa obiegi wody",
    about: "Budujesz w PWR obieg, z którego woda nigdy nie trafia do turbiny.",
    fuel: Fuel::Pwr,
    given: Given::Loop,
    calm: false,
    rough: false,
    steps: &[
        s("Postaw wytwornicę pary", "Reaktor i maszynownia już stoją. W PWR woda z reaktora nie idzie do turbiny. W wytwornicy odda ciepło drugiej wodzie i dopiero ta zamieni się w parę. Rury do turbiny podłączą się same.", Place(Kind::Boiler)),
        s("Wyprowadź gorącą wodę", "Ta woda dotyka paliwa, więc jest trochę promieniotwórcza. Będzie krążyć tylko wewnątrz obudowy.", Join(Role::HotLeg, (Kind::Vessel, 1), (Kind::Boiler, 3), &[[330.0, 290.0], [330.0, 410.0]])),
        s("Zamknij pierwszy obieg", "Ochłodzona woda wraca pod rdzeń.", Join(Role::ColdLeg, (Kind::Boiler, 4), (Kind::Vessel, 2), &[[230.0, 500.0]])),
        s("Wstaw pompę obiegową", "Przepchnie przez rdzeń ponad 17 ton wody na sekundę.", Gear(Kind::Pump, Role::ColdLeg)),
        s("Postaw stabilizator ciśnienia", "Woda w tym obiegu ma mieć ponad 300 °C i nie wrzeć, więc potrzebuje ogromnego ciśnienia. Pilnuje go ten zbiornik: na dole ma wodę, a u góry poduszkę pary.", Place(Kind::Pressurizer)),
        s("Połącz go z gorącą rurą", "Wystarczy jedna odnoga od rury między reaktorem a wytwornicą. Jakie ciśnienie będzie w stabilizatorze, takie będzie w całym obiegu.", Fork(Role::Surge, Role::HotLeg, [295.0, 290.0], (Kind::Pressurizer, 0), &[[295.0, 250.0]])),
        s("Uruchom elektrownię", "Dwa obiegi są gotowe. Rozdzielają je tylko cienkie ścianki rurek w wytwornicy.", Start),
        s("Zgadnij, czy woda wrze", "W czajniku woda wrzała w 100 °C, a w tym reaktorze jest trzy razy gorętsza. Kliknij ciśnienie i przeczytaj wzór pod wskaźnikami.", Do("Ciśnienie w reaktorze", |a| a.topic == 2)),
        s("Porównaj oba obiegi", "Pod ciśnieniem 150 barów woda wrze dopiero w 342 °C, dlatego w reaktorze pozostaje cieczą. W drugim obiegu ciśnienie jest ponad dwa razy mniejsze i tam woda wrze.", Read)
            .show(|r| vec![("Obieg reaktora", format!("{}, {}", deg(r.plant.primary.t), bars(r.plant.primary.p))), ("Obieg turbiny", format!("{}, {}", deg(r.plant.vessel.s.t), bars(r.plant.vessel.s.p)))]),
        s("Znajdź poduszkę pary", "Wody prawie nie da się ścisnąć, a parę tak. Dlatego poduszka działa jak sprężyna. Zapamiętaj, ile wody jest teraz w stabilizatorze.", Do("Woda w stabilizatorze", |a| a.topic == 7)),
        s("Ostudź reaktor", "Chłodniejsza woda zajmuje mniej miejsca. Zgadnij, co zrobi poziom w stabilizatorze, i naciśnij SCRAM.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some()))).show(cushion),
        s("Patrz na stabilizator", "Woda w obiegu stygnie i się kurczy, a stabilizator oddaje jej swoją. Poduszka pary się rozpręża i łagodzi spadek ciśnienia.", Do("1×", |a| plant(a, |p| p.primary.level < 0.2))).hold(1).show(cushion),
        s("Sprawdź, czy woda zawrzała", "Ostygła tylko o kilkanaście stopni, a stabilizator oddał większość swojej wody. Ciśnienie spadło, ale do wrzenia wciąż daleko. Bez poduszki spadłoby gwałtownie i w rdzeniu pojawiłaby się para.", Read)
            .show(|r| vec![("Woda w reaktorze ma", deg(r.plant.primary.t)), ("Zawrzałaby w", deg(at_p(r.plant.primary.p).t))]),
    ],
    end: "Drugi obieg to dodatkowe pompy i wytwornice, ale do turbiny idzie czysta para. Co się dzieje, gdy puści ścianka między obiegami, zobaczysz w lekcji Pęknięta rurka.",
};

fn sailing(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Moc reaktora", mw(r.plant.power())), ("Prędkość okrętu", knots(r.plant.knots))]
}

pub const SUBMARINE: Course = Course {
    name: "Cisza pod wodą",
    about: "Reaktor, który kręci śrubą. Zatrzymaj pompy i płyń dalej.",
    fuel: Fuel::Sub,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom reaktor", "To mały PWR w okręcie podwodnym. Pod wodą nie ma powietrza na chłodnię, więc skraplacz chłodzi morze. Para kręci śrubą, a przy okazji robi prąd dla załogi.", Start),
        s("Zatrzymaj pompę obiegową", "Okręt ma być cichy, a pompy hałasują. Zatrzymaj tę, która pcha wodę przez rdzeń, i zobacz, co z tego wyniknie.", Do("Pompa obiegowa", |a| plant(a, |p| !p.recirc_on))).show(sailing),
        s("Poczekaj na skutek", "Woda ledwo płynie, a rdzeń grzeje pełną mocą.", Do("1×", |a| plant(a, |p| p.scram.is_some())))
            .hold(1).show(|r| vec![("Woda w reaktorze ma", deg(r.plant.primary.t)), ("Ciśnienie w reaktorze", bars(r.plant.primary.p))]),
        s("Zobacz, za co płacisz", "Jest cicho, ale reaktor się wyłączył i śruba stanęła. Woda nie nadążała z odbieraniem ciepła, więc spuchła, a ciśnienie wzrosło za bardzo. Trzeba to zrobić inaczej.", Read).show(sailing),
        s("Zacznij od nowa", "Druga próba, tym razem z planem.", Do("Od nowa", |a| plant(a, |p| p.scram.is_none() && p.grid && p.recirc_on))).fresh(),
        s("Sprawdź prędkość", "Przy pełnej mocy okręt w grze płynie 25 węzłów, czyli 46 km/h. Prawdziwa prędkość jest tajna. Kliknij wskaźnik i zobacz, od czego zależy.", Do("Prędkość okrętu", |a| a.topic == 14)),
        s("Zmniejsz moc", "Mniej ciepła łatwiej odebrać. Ustaw mniej więcej 30% mocy i zgadnij, ile zostanie z prędkości.", Set("Moc zadana", |r| r.plant.target, [0.25, 0.3, 0.33])).show(sailing),
        s("Poczekaj, aż okręt zwolni", "Automat wsuwa pręty, pary jest coraz mniej i śruba słabnie.", Do("10×", |a| plant(a, |p| p.scram.is_none() && p.grid && p.power() < 0.333 * p.spec.rated && p.knots < 16.0))).hold(1).show(sailing),
        s("Policz, ile zostało", "Mocy jest mniej niż jedna trzecia, a prędkości ponad połowa. Woda stawia opór, który rośnie bardzo szybko: dwa razy szybciej to osiem razy więcej mocy. Dlatego powolny okręt potrzebuje jej tak mało.", Read).hold(2).show(sailing),
        s("Zatrzymaj pompę jeszcze raz", "Teraz rdzeń grzeje słabiej. Sprawdź, czy tym razem reaktor wytrzyma.", Do("Pompa obiegowa", |a| plant(a, |p| !p.recirc_on))).hold(3),
        s("Poczekaj, aż woda ruszy sama", "Woda w reaktorze robi się cieplejsza, a okręt na chwilę zwalnia. Obserwuj, czy się podniesie.", Do("10×", |a| plant(a, |p| p.recirc < 0.05 && p.primary.t > 300.0 && p.knots > 14.5)))
            .hold(4).show(|r| vec![("Woda w reaktorze ma", deg(r.plant.primary.t)), ("Prędkość okrętu", knots(r.plant.knots))]),
        s("Zobacz, co pcha wodę", "Pompa stoi, a okręt płynie prawie tak szybko jak przedtem. Gorąca woda jest lżejsza i sama unosi się do wytwornicy, a ochłodzona opada pod rdzeń. To obieg naturalny.", Read).hold(5).show(sailing),
    ],
    end: "Tak samo działają reaktory amerykańskich okrętów typu Ohio: znaczną część mocy oddają bez pomp obiegowych. Obieg naturalny przydaje się też na lądzie, bo chłodzi wyłączony reaktor, gdy zabraknie prądu do pomp.",
};

fn tank(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Ciężka woda w zbiorniku", percent(r.plant.bath.level)), ("Moc reaktora", mw(r.plant.power()))]
}

pub const HEAVY_WATER: Course = Course {
    name: "Ciężka woda",
    about: "Reaktor na zwykły uran. Pręty się zacinają, a ty masz jeszcze jeden sposób.",
    fuel: Fuel::Heavy,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To CANDU, reaktor z Kanady. Pracuje na naturalnym uranie, takim jak z kopalni. W BWR ani w PWR taki uran by nie ruszył, bo zwykła woda łapie za dużo neutronów.", Start),
        s("Znajdź ciężką wodę", "Ciężka woda zwalnia neutrony, ale prawie ich nie łapie. Najwięcej jest jej w osobnym zbiorniku wokół rur z paliwem. Nazywa się moderator.", Do("Moderator", |a| a.topic == 17)),
        s("Rozróżnij dwie wody", "W rurach płynie gorąca woda i zabiera ciepło, tak jak w PWR. Dookoła rur stoi chłodna, która tylko zwalnia neutrony. Jedna z drugą się nie miesza.", Read)
            .show(|r| vec![("Woda w rurach", deg(r.plant.primary.t)), ("Moderator", deg(r.plant.bath.t))]),
        s("Zatnij pręty", "W grudniu 1952 roku w kanadyjskim reaktorze NRX pręty bezpieczeństwa nie wpadły do końca. Zrób to samo: zablokuj pręty tam, gdzie stoją.", Do("Zacięte pręty", |a| plant(a, |p| p.bath.jammed && p.rods < 0.9))),
        s("Spróbuj wyłączyć reaktor", "Normalnie po SCRAM reakcja gaśnie w kilka sekund.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some()))).hold(1),
        s("Zobacz, że nic się nie stało", "SCRAM był, a pręty stoją i moc prawie się nie zmieniła. Reakcję trzeba zgasić inaczej. Zastanów się, czego jeszcze potrzebują neutrony.", Read)
            .hold(2).show(|r| vec![("Pręty wsunięte", percent(r.plant.rods)), ("Moc reaktora", mw(r.plant.power()))]),
        s("Wylej moderator", "W innych reaktorach ucieczka wody to początek kłopotów. Tutaj otwórz zawory pod zbiornikiem celowo. Woda w rurach zostanie i dalej będzie chłodzić paliwo.", Do("Wylej moderator", |a| plant(a, |p| p.bath.open))).hold(3).show(tank),
        s("Patrz na moc", "Zbiornik opróżnia się w pół minuty.", Do("1×", |a| plant(a, |p| p.bath.level < 0.01 && p.power() < 0.1 * p.spec.rated))).hold(4).show(tank),
        s("Zrozum, co zgasiło reakcję", "Pręty nie drgnęły. Bez ciężkiej wody neutrony są za szybkie i uran prawie ich nie łapie. Tak samo zatrzymano NRX. Została resztka ciepła z rozpadu.", Read).hold(5).show(tank),
        s("Odblokuj pręty", "Kolejność jest ważna. Gdyby najpierw wlać ciężką wodę, a pręty dalej stały, reakcja mogłaby ruszyć od nowa.", Do("Zacięte pręty", |a| plant(a, |p| !p.bath.jammed))),
        s("Wlej ciężką wodę", "Pręty wpadły na dół i trzymają rdzeń. Naciśnij ten sam przycisk jeszcze raz, a zawory się zamkną i ruszą pompy.", Do("Wylej moderator", |a| plant(a, |p| !p.bath.open))).hold(1),
        s("Poczekaj na pompy", "Wylanie trwało pół minuty, a napełnianie potrwa prawie kwadrans.", Do("60×", |a| plant(a, |p| !p.drained()))).hold(2).show(tank),
    ],
    end: "Reaktor można znów uruchomić. Dzisiejszy CANDU nie wylewa moderatora. Ma dwa niezależne sposoby: pręty i wtrysk gadolinu, metalu, który łapie neutrony. W zwykłej grze wyłącz wtrysk i pęknij rurę: paliwo ochłodzi wtedy sam moderator.",
};

/// Ile sekund po wyrwaniu preta cos sie stalo.
fn after(r: &Run, what: &str) -> String {
    let when = |t: &str| r.plant.events.iter().find(|e| e.1.starts_with(t)).map(|e| e.0);
    when(what).zip(when("Pręt wyrwany z rdzenia")).map_or("–".into(), |(a, b)| format!("{} s", num(a - b, 2)))
}

pub const NO_BRAKE: Course = Course {
    name: "Reaktor bez hamulca",
    about: "Dlaczego jeden pręt zniszczył reaktor SL-1. Tu zniszczenie jest częścią lekcji.",
    fuel: Fuel::Test,
    given: Given::All,
    calm: false,
    rough: true,
    steps: &[
        s("Uruchom reaktor", "Ma tylko 3 MW ciepła, ponad tysiąc razy mniej niż wielki BWR. Prądu robi ok. 270 kW, tyle, ile potrzebuje mała baza wojskowa. Stoi w szczelnym zbiorniku, a pokrywę trzymają śruby.", Start),
        s("Wyrwij pręt", "W basenie wyrwany pręt był niegroźny, bo gorące paliwo samo zgasiło reakcję. To paliwo prawie nie hamuje. Zostaje automat, który przy za dużej mocy robi SCRAM. Sprawdź, czy zdąży.", Do("Wyrwany pręt", |a| plant(a, |p| p.shattered && p.scram.is_some()))),
        s("Porównaj czasy", "Automat zareagował prawie od razu, ale pręty spadają ponad sekundę. Paliwo rozprysło się o wiele wcześniej. Żadna maszyna nie nadąży za taką mocą, więc hamulec musi być w samym paliwie.", Read)
            .show(|r| vec![("SCRAM po", after(r, "SCRAM")), ("Paliwo rozprysło się po", after(r, "Paliwo"))]),
        s("Zacznij od nowa", "Taki wypadek zdarzył się naprawdę. SL-1 był małym reaktorem amerykańskiej armii. 3 stycznia 1961 roku stał wyłączony, a trzy osoby szykowały go do rozruchu.", Do("Od nowa", |a| plant(a, |p| !p.shattered && p.lid[0] == 0.0))).fresh(),
        s("Wyłącz automat", "Środkowy pręt trzeba było unieść ręką, żeby połączyć go z napędem. Automat w tym nie uczestniczył, więc i tu go wyłącz. Reszta jest uproszczona: w grze reaktor pracuje.", Do("Automat", |a| plant(a, |p| !p.auto))),
        s("Wyrwij pręt jeszcze raz", "Pręt miał pójść w górę o ok. 10 cm. Według obliczeń wyjechał na ok. 50 cm.", Do("Wyrwany pręt", |a| plant(a, |p| p.lid[0] > 0.0 && p.shattered))).hold(1),
        s("Zobacz, co zrobiła para", "Paliwo oddało ciepło wodzie w ułamku sekundy. Para zerwała śruby i podrzuciła pokrywę. W SL-1 woda uderzyła w nią od spodu tak mocno, że cały zbiornik podskoczył o prawie trzy metry.", Read)
            .show(|r| vec![("Zwykła moc", mw(r.plant.spec.rated)), ("Najwyższa moc", mw(r.plant.peak))]),
        s("Sprawdź dawkę na zewnątrz", "Ten reaktor nie ma obudowy bezpieczeństwa. To, co uszło z paliwa, nie miało się na czym zatrzymać.", Do("Dawka na zewnątrz", |a| a.topic == 13)),
    ],
    end: "W SL-1 zginęły wszystkie trzy osoby. Od tamtej pory reaktory projektuje się tak, żeby były wyłączone nawet wtedy, gdy jeden, najsilniejszy pręt jest całkiem wyjęty. W zwykłej grze porównaj to z wyrwanym prętem w reaktorze w basenie.",
};
