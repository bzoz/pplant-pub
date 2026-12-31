//! Lekcje o awariach.

use super::*;
use crate::app::sievert;
use crate::shift::{Place as Spot, Shift, SLACK};

fn bars(v: f64) -> String {
    format!("{} bar", num(v, 0))
}
fn metres(v: f64) -> String {
    format!("{} m", num(v, 1))
}
fn flow(v: f64) -> String {
    format!("{} kg/s", num(v, 0))
}
/// Dwa mierniki dawki: w obudowie i przy ogrodzeniu.
fn doses(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Dawka w obudowie", sievert(r.plant.dose.inside)), ("Dawka na zewnątrz", sievert(r.plant.dose.outside))]
}
/// Cisnienia po obu stronach rurki wytwornicy.
fn sides(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Ciśnienie w reaktorze", bars(r.plant.primary.p)), ("Ciśnienie w wytwornicy", bars(r.plant.vessel.s.p))]
}
/// To, co widziala zaloga w Three Mile Island.
fn panel(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Woda w stabilizatorze", percent(r.plant.primary.level)), ("Ciśnienie w reaktorze", bars(r.plant.primary.p))]
}
/// To samo i jeszcze para, ktorej zaden wskaznik tam nie pokazywal.
fn inner(r: &Run) -> Vec<(&'static str, String)> {
    let mut v = panel(r);
    v.push(("Para w wodzie reaktora", percent(r.plant.primary.void)));
    v
}
fn squeeze(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Ciśnienie w reaktorze", bars(r.plant.pressure())), ("Woda z wozów", flow(r.plant.hosed))]
}
fn sinking(r: &Run) -> Vec<(&'static str, String)> {
    let mut v = depth(r);
    v.push(("Ciśnienie w reaktorze", bars(r.plant.pressure())));
    v
}
fn falling(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Pręty wsunięte", percent(r.plant.rods)), ("Moc reaktora", mw(r.plant.power()))]
}
fn record(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Najwyższa moc", mw(r.plant.peak)), ("Pełna moc", mw(r.plant.spec.rated))]
}
fn supply(r: &Run) -> Vec<(&'static str, String)> {
    let want = r.shift.as_ref().map_or(0.0, |d| d.demand(r.plant.time));
    vec![("Moc reaktora", mw(r.plant.power())), ("Miasto chce", mw(want)), ("Dajesz", mw(r.plant.electric))]
}
fn gauge(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Dajesz", mw(r.plant.electric)), ("Poziom wody według wskaźnika", metres(r.plant.gauge()))]
}

/// Stan z nocy 26 kwietnia, z pretami starymi albo przerobionymi.
fn night(a: &App, blunt: bool) -> bool {
    a.plan.first(Kind::Core).is_some_and(|c| c.blunt == blunt) && plant(a, |p| p.events.iter().any(|e| e.1.starts_with("Mała moc, pręty wyciągnięte")))
}
/// Od ilu sekund reaktor jest wylaczony.
fn off(p: &Plant) -> f64 {
    p.scram.map_or(0.0, |s| p.time - s.1)
}
fn duty(a: &App, f: impl Fn(&Shift, &Plant) -> bool) -> bool {
    a.run.as_ref().is_some_and(|r| r.shift.as_ref().is_some_and(|d| f(d, &r.plant)))
}
fn sent(d: &Shift, to: Spot) -> bool {
    d.team.is_some_and(|t| t.0 == to)
}

pub const PIPE: Course = Course {
    name: "Pęknięta rura",
    about: "Zawór zatrzyma wyciek albo nie. Zależy, po której stronie pękła rura.",
    fuel: Fuel::Bwr,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To BWR. Para z reaktora płynie grubą rurą przez ścianę obudowy, prosto do turbiny. Na rurze jest zawór.", Start),
        s("Wyłącz automat", "Automat zareagowałby w ułamku sekundy. Tym razem zrobisz to ręcznie.", Do("Automat", |a| plant(a, |p| !p.auto))),
        s("Wybierz awarię", "Rura pęknie za zaworem, już poza obudową.", Do("Pęknięcie rury", |a| a.breaking || plant(a, |p| p.hole.is_some()))),
        s("Rozerwij rurę", "Zaznaczone miejsce leży między zaworem a turbiną.", Do("Rura za zaworem", |a| plant(a, |p| p.hole.is_some() && p.guards))).hold(1),
        s("Patrz, co ucieka", "Para leci do hali zamiast do turbiny. Przed chwilą była w reaktorze i jest trochę promieniotwórcza, więc dawka przy ogrodzeniu rośnie.", Do("1×", |a| plant(a, |p| p.isolate || p.dose.outside > 0.4 || off(p) > 60.0)))
            .show(|r| vec![("Wyciek", flow(r.plant.leak)), ("Dawka na zewnątrz", sievert(r.plant.dose.outside))]),
        s("Zamknij zawór", "Dziura jest za zaworem, więc zawór odetnie ją od reaktora.", Do("Zawór na rurze parowej", |a| plant(a, |p| p.isolate)))
            .show(|r| vec![("Wyciek", flow(r.plant.leak))]),
        s("Wyłącz reaktor", "Wyciek ustaje. Ale tą samą rurą para płynęła do turbiny. Teraz nie ma dokąd iść i ciśnienie rośnie.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some()))).hold(1)
            .show(|r| vec![("Wyciek", flow(r.plant.leak)), ("Ciśnienie w reaktorze", bars(r.plant.pressure()))]),
        s("Zacznij od nowa", "Teraz ta sama rura pęknie przed zaworem, bliżej reaktora. Zgadnij, czy zawór znów pomoże.", Do("Od nowa", |a| plant(a, |p| p.hole.is_none()))).fresh(),
        s("Wybierz tę samą awarię", "Automat jest znów włączony i sam zamknie zawór.", Do("Pęknięcie rury", |a| a.breaking || plant(a, |p| p.hole.is_some()))),
        s("Rozerwij rurę przy reaktorze", "Zaznaczone miejsce leży w obudowie, przed zaworem.", Do("Rura przed zaworem", |a| plant(a, |p| p.hole.is_some() && !p.guards && !p.outside))).hold(1),
        s("Sprawdź, czy zawór pomógł", "Automat od razu go zamknął. Patrz na wyciek.", Do("10×", |a| plant(a, |p| p.hole.is_some() && p.vessel.s.p < 30.0)))
            .show(|r| vec![("Wyciek", flow(r.plant.leak)), ("Ciśnienie w reaktorze", bars(r.plant.pressure()))]),
        s("Zobacz, kto pomógł", "Dziura jest przed zaworem, więc para ucieka dalej. Zatrzymała ją obudowa, a pompy dolewają wodę do reaktora.", Read)
            .show(|r| { let mut v = doses(r); v.push(("Rdzeń pod wodą", percent(1.0 - r.plant.bare()))); v }),
    ],
    end: "Zawór chroni tylko przed dziurą, która jest za nim. Przed resztą chroni obudowa i zapas wody. W prawdziwym BWR każda rura parowa ma dwa takie zawory, po jednym z obu stron ściany obudowy. W zwykłej grze rozerwij inną rurę i zgadnij najpierw, co pomoże.",
};

pub const TUBE: Course = Course {
    name: "Pęknięta rurka",
    about: "Obudowa jest cała, a promieniotwórcza woda i tak wydostaje się na zewnątrz.",
    fuel: Fuel::Pwr,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To PWR. Woda z reaktora płynie w cienkich rurkach wytwornicy, a dookoła nich czysta woda zamienia się w parę dla turbiny.", Start),
        s("Otwórz miernik dawki", "Ten miernik stoi przy ogrodzeniu. Pokaże, czy coś wydostaje się z elektrowni.", Do("Dawka na zewnątrz", |a| a.topic == 13)).calm(),
        s("Przebij jedną rurkę", "Ścianka rurki to jedyna granica między wodą z reaktora a czystą wodą.", Do("Pęknięta rurka wytwornicy", |a| plant(a, |p| p.tube))).calm(),
        s("Patrz na mierniki", "Jeden miernik jest w obudowie, a drugi przy ogrodzeniu. Zgadnij, który się ruszy.", Do("10×", |a| plant(a, |p| p.dose.outside > 0.25))).hold(1).calm().show(doses),
        s("Zobacz drogę ucieczki", "W obudowie nic się nie zmieniło, a na zewnątrz dawka wzrosła. Woda z reaktora wpada do czystej wody, a stamtąd razem z parą wychodzi z obudowy rurą do turbiny.", Read).show(doses),
        s("Wyłącz reaktor", "To zmniejszy wyciek, ale go nie zatrzyma.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some()))),
        s("Porównaj ciśnienia", "Woda przecieka, bo w reaktorze ciśnienie jest większe niż w wytwornicy. Patrz, co się z nim stanie, gdy automat włączy wtrysk awaryjny.", Do("10×", |a| plant(a, |p| off(p) > 120.0 && (p.primary.p > 118.0 || p.primary.p < p.vessel.s.p + 5.0)))).hold(1).show(sides),
        s("Zatrzymaj wyciek", "Ciśnienie w reaktorze znów rośnie i pcha wodę przez pękniętą rurkę. Znajdź to, co je podnosi, i wyłącz.", Try(|a| plant(a, |p| !p.injection_ok)))
            .hint("Wtrysk awaryjny", "Wtrysk pcha do reaktora wodę z zapasu. Dopóki pracuje, ciśnienie nie spadnie.").show(sides),
        s("Poczekaj na równowagę", "Gdy po obu stronach rurki będzie tyle samo barów, nic nie będzie pchało wody.", Do("10×", |a| plant(a, |p| p.primary.p < p.vessel.s.p + 2.0))).hold(1).show(sides),
        s("Sprawdź, czy rdzeń ma wodę", "Wyciek prawie ustał, a rdzeń jest cały przykryty. Prawdziwa załoga najpierw schładza reaktor, a wtrysk zatrzymuje dopiero po sprawdzeniu, że to bezpieczne.", Read)
            .show(|r| vec![("Rdzeń pod wodą", percent(1.0 - r.plant.bare())), ("Dawka na zewnątrz", sievert(r.plant.dose.outside))]),
    ],
    end: "Obudowa nie zatrzyma tego, co wychodzi rurą parową. Zapamiętaj też wtrysk: tutaj jego wyłączenie pomogło. W Three Mile Island ten sam ruch doprowadził do stopienia części rdzenia. Zobaczysz to w rozdziale Wielkie wypadki.",
};

pub const TMI: Course = Course {
    name: "Three Mile Island",
    about: "Wskaźnik mówi, że wody jest pełno, a reaktor cały czas ją traci.",
    fuel: Fuel::Pwr,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To PWR, ten sam typ, co w Three Mile Island w USA. Woda w reaktorze nie wrze, bo ściska ją 150 barów.", Start),
        s("Cofnij się do 1979 roku", "Jest 4 rano, 28 marca. Stają pompy, które dają wodę wytwornicy.", Do("Three Mile Island", |a| plant(a, |p| p.stuck))).fresh(),
        s("Poczekaj na SCRAM", "Wytwornica wysycha i przestaje odbierać ciepło. Ciśnienie w reaktorze rośnie, aż automat go wyłączy.", Do("10×", |a| plant(a, |p| p.scram.is_some())))
            .show(|r| vec![("Ciśnienie w reaktorze", bars(r.plant.primary.p))]),
        s("Znajdź wskaźnik załogi", "Stabilizator to zbiornik połączony z reaktorem. Żaden wskaźnik nie mówił, ile wody jest w samym reaktorze, więc załoga patrzyła na ten.", Do("Woda w stabilizatorze", |a| a.topic == 7)),
        s("Patrz tak, jak załoga", "Stabilizator jest pełny, więc załoga uznała, że wody jest za dużo, i prawie wyłączyła wtrysk awaryjny. Nic nie ruszaj i patrz na ciśnienie.", Do("60×", |a| plant(a, |p| p.time > 900.0))).show(panel),
        s("Znajdź wyciek", "Wskaźnik pokazuje pełno, a ciśnienie spadło o połowę i w reaktorze jest para. Woda gdzieś ucieka. Znajdź to miejsce i je zamknij.", Try(|a| plant(a, |p| !p.relief_ok)))
            .hint("Zawór bezpieczeństwa", "Ten zawór otworzył się i już nie zamknął. Lampka mówi co innego, ale zbiornik zrzutowy pod nim ma pękniętą membranę. Pękła, bo wpadło tam za dużo pary i wody.")
            .show(|r| vec![("Woda w stabilizatorze", percent(r.plant.primary.level)), ("Para w wodzie reaktora", percent(r.plant.primary.void)), ("Zbiornik zrzutowy", tr(if r.plant.quench.burst { "pęknięta membrana" } else { "cały" }).into())]),
        s("Włącz wtrysk", "Nic już nie ucieka, ale stracona woda sama nie wróci.", Do("Wtrysk awaryjny", |a| plant(a, |p| p.injection_ok))).hold(1).show(inner),
        s("Poczekaj, aż para zniknie", "Zimna woda wypełnia reaktor. Zobacz, co robi przy tym stabilizator.", Do("60×", |a| plant(a, |p| !p.primary.boiling && p.primary.void < 0.01))).hold(2).show(inner),
        s("Porównaj z 1979 rokiem", "Rdzeń jest cały. Prawdziwa załoga odcięła wyciek dopiero po mniej więcej dwóch godzinach, a potem stopiła się prawie połowa rdzenia.", Read)
            .show(|r| vec![("Rdzeń pod wodą", percent(1.0 - r.plant.bare()))]),
    ],
    end: "Wskaźnik nie był zepsuty. Stabilizator naprawdę był pełny, bo para w reaktorze wypchnęła do niego wodę. Dlatego jeden wskaźnik to za mało. Wyciek zdradzał też zbiornik zrzutowy, ale jego wskaźnik był z tyłu pulpitu. W zwykłej grze włącz tę awarię jeszcze raz, zostaw zawór otwarty i zobacz, kiedy odsłoni się rdzeń.",
};

pub const WAVE: Course = Course {
    name: "Fukushima: przed falą",
    about: "Za 51 minut fala zabierze prąd. O losie rdzenia zdecyduje to, co zrobisz wcześniej.",
    fuel: Fuel::Bwr,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To BWR, ten sam typ, co w Fukushimie. Ten dzień zobaczysz dwa razy.", Start),
        s("Zacznij 11 marca 2011", "Trzęsienie ziemi odcina sieć. Reaktor sam się wyłącza, a prąd dają generatory diesla.", Do("Fukushima", |a| a.run.as_ref().is_some_and(|r| r.fuku))).fresh(),
        s("Patrz na wodę", "Wyłączony rdzeń dalej grzeje i gotuje wodę. Za pierwszym razem nic nie rób.", Do("60×", |a| plant(a, |p| p.level() < 12.4 || p.backup.flooded))).show(depth),
        s("Poczekaj na falę", "Fala przyjdzie 51 minut po trzęsieniu. Do tego czasu diesle zasilają wtrysk awaryjny.", Do("600×", |a| plant(a, |p| p.backup.flooded && !p.blow))).show(depth),
        s("Podłącz wozy strażackie", "Generatory są zalane i żadna pompa w elektrowni nie działa. Zostały pompy na wozach.", Do("Wozy strażackie", |a| plant(a, |p| p.trucks))).show(depth),
        s("Sprawdź, ile wody płynie", "Wóz tłoczy wodę najwyżej pod ciśnieniem 9 barów, a w reaktorze jest o wiele wyższe. Nie wpłynie ani kropla.", Read).halt().show(squeeze),
        s("Obniż ciśnienie", "Zawory wypuszczą parę do wody na dnie obudowy.", Do("Otwórz zawory", |a| plant(a, |p| p.blow))).show(squeeze),
        s("Patrz, co robi woda", "Ciśnienie spada, ale woda gwałtownie wrze i ucieka jako para.", Do("10×", |a| plant(a, |p| p.bare() > 0.3))).hold(1).show(sinking),
        s("Spróbuj jeszcze raz", "Za późno. Rdzeń wystaje z wody, a wozy wciąż nie mogą tłoczyć. Zacznij ten dzień od nowa i zrób coś przed falą.", Do("Fukushima", |a| plant(a, |p| p.lost && !p.backup.flooded))).fresh().halt().show(sinking),
        s("Otwórz zawory przed falą", "Woda znów ucieknie jako para. Tylko że teraz diesle jeszcze pracują.", Do("Otwórz zawory", |a| plant(a, |p| p.blow))).show(sinking),
        s("Poczekaj na pompy", "Najmocniejsze pompy awaryjne tłoczą wodę tylko przy niskim ciśnieniu. Zaraz ruszą.", Do("60×", |a| plant(a, |p| p.level() > 12.9 && p.pressure() < 9.0))).hold(1).show(sinking),
        s("Znów poczekaj na falę", "Reaktor jest pełny i o wiele chłodniejszy. Teraz fala może przyjść.", Do("600×", |a| plant(a, |p| p.backup.flooded))).show(sinking),
        s("Podłącz wozy na czas", "Ciśnienie jest mniejsze niż 9 barów, więc woda popłynie od razu, gdy będzie potrzebna.", Do("Wozy strażackie", |a| plant(a, |p| p.trucks))).show(sinking),
        s("Przetrwaj cztery godziny", "Prądu nie ma, a rdzeń dalej grzeje. Gdyby nikt nic nie zrobił, po trzech godzinach już by się topił.", Do("600×", |a| plant(a, |p| p.time > 4.0 * 3600.0 && p.bare() == 0.0))).hold(1)
            .show(|r| { let mut v = depth(r); v.push(("Czas od trzęsienia", format!("{} h", num(r.plant.time / 3600.0, 1)))); v }),
    ],
    end: "Te same zawory, te same wozy, a rdzeń jest cały. Zdecydowała kolejność. W Fukushimie stopiły się rdzenie trzech bloków. W zwykłej grze postaw diesle wyżej, poza zasięgiem fali, i sprawdź, czy wozy będą w ogóle potrzebne.",
};

pub const BUTTON: Course = Course {
    name: "Czarnobyl: przycisk awaryjny",
    about: "Dlaczego wyłączanie reaktora dodało mu mocy.",
    fuel: Fuel::Rbmk,
    given: Given::All,
    calm: false,
    rough: true,
    steps: &[
        s("Uruchom elektrownię", "To RBMK, taki jak w bloku 4 w Czarnobylu. Ta lekcja pokazuje prawdziwą katastrofę, w której zginęli ludzie. Reaktor zostanie zniszczony.", Start),
        s("Cofnij się do 26 kwietnia 1986", "Jest po pierwszej w nocy. Załoga przygotowuje próbę turbiny, a reaktor pracuje na bardzo małej mocy.", Do("Noc w Czarnobylu", |a| night(a, false))).fresh(),
        s("Znajdź ksenon", "Zatrzymaliśmy czas. Moc spadała od wielu godzin, więc w paliwie przybyło ksenonu, który łapie neutrony. Przy pełnej mocy jest go tu około 3000 pcm.", Do("Ksenon w paliwie", |a| a.topic == 6)).halt().show(xenon),
        s("Sprawdź pręty", "Żeby utrzymać moc mimo ksenonu, załoga wyciągnęła prawie wszystkie pręty. Pompy zwalniają, więc w wodzie przybywa pary, a w RBMK para dodaje mocy.", Read).show(falling),
        s("Naciśnij przycisk awaryjny", "Załoga nacisnęła go, żeby wsunąć pręty i wyłączyć reaktor. Zgadnij, co zrobi moc.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some() && !p.shattered))).show(falling),
        s("Puść czas", "Pręty jadą w dół powoli. Cała droga zajmuje 18 sekund.", Do("1×", |a| plant(a, |p| p.shattered))).show(falling),
        s("Zobacz, jak wysoko skoczyła moc", "Pręty mają na końcach grafit. Jadąc w dół, wypchnął z dna rdzenia wodę, która łapała neutrony. Moc przekroczyła pełną ponad dziesięć razy i para rozerwała reaktor.", Read).show(record),
        s("Usuń grafit z prętów", "Po katastrofie przerobiono pręty w pozostałych reaktorach RBMK. Zrób to samo i powtórz tę noc.", Do("Bez grafitu", |a| night(a, true))).fresh(),
        s("Naciśnij go jeszcze raz", "Ksenonu jest tyle samo, pręty są tak samo wysoko, a pompy tak samo zwalniają.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some() && !p.shattered))).halt().show(falling),
        s("Znów puść czas", "Patrz na moc.", Do("1×", |a| plant(a, |p| p.rods > 0.99 && p.power() < 100.0 && !p.shattered))).hold(1).show(falling),
        s("Porównaj obie próby", "Porównaj najwyższą moc z poprzednią próbą. Tym razem ten sam przycisk wyłączył reaktor.", Read).show(record),
    ],
    end: "Dwie osoby zginęły tej nocy, a 28 zmarło w następnych miesiącach od napromieniowania. Zawiodło kilka rzeczy naraz: ksenon, wyciągnięte pręty, para i grafit. Sama wymiana prętów to za mało. W zwykłej grze wybierz w projekcie rdzeń i pręty bez grafitu, włącz Noc w Czarnobylu i nie naciskaj SCRAM.",
};

pub const DRILL: Course = Course {
    name: "Ćwiczenia przed dyżurem",
    about: "Prąd dla miasta i dwie usterki, o których nikt nie powie.",
    fuel: Fuel::Bwr,
    given: Given::Shift(Spot::Bypass),
    calm: true,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "Na dyżurze miasto mówi, ile prądu chce, a ty prowadzisz moc reaktora.", Start),
        s("Ustaw moc dla miasta", "Miasto chce teraz mniej, niż dajesz. Ustaw mniej więcej 80%.", Set("Moc zadana", |r| r.plant.target, [0.77, 0.80, 0.83])).show(supply),
        s("Poczekaj na właściwą moc", "Małą różnicę sieć wyrówna sama.", Do("10×", |a| duty(a, |d, p| p.seep > 0.0 || d.fault != Spot::Bypass || (p.electric - d.demand(p.time)).abs() < SLACK * d.full))).hold(1).show(supply),
        s("Pilnuj prądu", "Niczego nie ruszaj i porównuj te liczby. Jedna z nich zacznie się zmieniać.", Do("60×", |a| duty(a, |d, p| d.fault != Spot::Bypass || p.electric < 0.72 * d.full))).hold(2).show(supply),
        s("Znajdź usterkę", "Reaktor grzeje tak samo, a prądu ubyło. Sprawdź na rysunku, którędy płynie para, i wyślij ekipę we właściwe miejsce.", Try(|a| duty(a, |d, _| sent(d, Spot::Bypass) || d.fault != Spot::Bypass)))
            .hint("Zawór obejścia turbiny", "Według panelu ten zawór jest zamknięty, a na rysunku płynie przez niego para i omija turbinę.")
            .show(|r| vec![("Moc reaktora", mw(r.plant.power())), ("Dajesz", mw(r.plant.electric))]),
        s("Poczekaj na ekipę", "Sprawdzenie jednego miejsca trwa 20 minut, także wtedy, gdy wszystko w nim działa.", Do("60×", |a| duty(a, |d, _| d.fault != Spot::Bypass))).hold(1).show(supply),
        s("Pilnuj dalej", "Prąd wrócił. Druga usterka jest podstępna, bo prądu nie rusza. Patrz na wodę w zbiorniku.", Do("600×", |a| duty(a, |d, p| p.drift > 1.5 || d.fixed.is_some()))).show(gauge),
        s("Znajdź drugą usterkę", "Miasto dostaje swój prąd, a jednak coś jest nie tak. Porównaj rysunek ze wskaźnikami i wyślij ekipę.", Try(|a| duty(a, |d, _| sent(d, Spot::Gauge) || d.fixed.is_some())))
            .hint("Czujnik poziomu wody", "Na rysunku wody w zbiorniku ubyło, a wskaźnik stoi w miejscu.").show(gauge),
        s("Poczekaj na naprawę", "Automat wierzy czujnikowi i dolewa za mało wody. Gdyby nikt tego nie zauważył, po kilku godzinach zabezpieczenia wyłączyłyby reaktor.", Do("60×", |a| duty(a, |d, _| d.fixed.is_some()))).hold(1).show(gauge),
        s("Patrz, jak wraca woda", "Czujnik znów mówi prawdę, więc automat dolewa to, czego brakowało.", Read).show(gauge),
    ],
    end: "Na dyżurze usterka jest jedna, ale nie wiadomo, kiedy przyjdzie. Może to być też słabnąca pompa chłodząca: poznasz ją po coraz gorszej próżni w skraplaczu. Dyżur zaczyna się z ekranu Projekty.",
};
