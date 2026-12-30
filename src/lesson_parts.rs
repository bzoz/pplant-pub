//! Lekcje o czesciach elektrowni: zawory, zasilanie awaryjne, proby awarii, automatyka i powiekszanie.

use super::*;
use crate::auto::{defaults, Act, Rule, Sensor};
use crate::plant::{Break, Circle, Source};
use crate::trial::{cost, BUDGET};

/// Gotowy BWR z elementem dostawionym w podanym miejscu.
fn with(p: &mut Plan, k: Kind, at: V2) {
    let id = p.equip(k, 0.0);
    if let Some(i) = p.item_mut(id) { i.at = at }
}
/// Akumulatory ponad fala.
fn charged() -> Plan {
    let mut p = Plan::preset(Fuel::Bwr);
    with(&mut p, Kind::Battery, [-150.0, 250.0]);
    p
}
/// Diesel ponad fala, zbiornik pod azotem i filtr. Filtr gracz dobiera sam.
fn safe() -> Plan {
    let mut p = Plan::preset(Fuel::Bwr);
    if let Some(d) = p.first(Kind::Diesel).map(|d| d.id) { if let Some(d) = p.item_mut(d) { d.at = [870.0, 170.0] } }
    with(&mut p, Kind::Accumulator, [-140.0, 541.0]);
    with(&mut p, Kind::Filter, [-130.0, 200.0]);
    p
}

fn bar(v: f64) -> String {
    format!("{} bar", num(v, 0))
}
fn steam(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Ciśnienie pary", bar(r.plant.vessel.s.p)), ("Moc reaktora", mw(r.plant.power()))]
}
fn vent(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Ciśnienie pary", bar(r.plant.vessel.s.p)), ("Zawór bezpieczeństwa", tr(if r.plant.relief > 0.02 { "otwarty" } else { "zamknięty" }).into())]
}
fn dark(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    let mut v = depth(r);
    if p.backup.has(Source::Battery) { v.push(("Akumulatory", format!("{} {}", num(p.backup.hours(), 1), tr("godz.")))) }
    v.push(("Czas pracy", format!("{} {}", num(p.time / 3600.0, 1), tr("godz."))));
    v
}
fn vacuum(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Ciśnienie w skraplaczu", format!("{} kPa", num(100.0 * r.plant.back(), 0))), ("Moc generatora", mw(r.plant.electric))]
}
fn grid(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Moc reaktora", mw(r.plant.power())), ("Moc generatora", mw(r.plant.electric))]
}
/// Czy diesle sa odciete, a sieci nie ma.
fn flooded(p: &Plant) -> bool {
    p.lost && !p.backup.on[Source::Diesel as usize]
}
/// Regula dodana przez gracza do fabrycznych.
fn own(a: &App, f: impl Fn(&Rule) -> bool) -> bool {
    let Some((book, spec)) = a.check.rules.as_ref().zip(a.check.spec.as_ref()) else { return false };
    book.len() > defaults(spec).len() && book.last().is_some_and(f)
}

pub const VALVES: Course = Course {
    name: "Po co są zawory",
    about: "Turbina staje, a para dalej napiera. Zobacz, co robi obejście, zawór bezpieczeństwa i zawór na rurze.",
    fuel: Fuel::Bwr,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To gotowa elektrownia z reaktorem wrzącym. Sprawdzimy trzy zawory po kolei, każdy w kłopocie, na który czeka.", Start),
        s("Zatrzymaj turbinę", "Turbina bierze całą parę z reaktora. Zgadnij, co się stanie z reaktorem, gdy nagle stanie.", Do("Turbina", |a| plant(a, |p| !p.turbine_on))),
        s("Patrz na ciśnienie", "Automat otworzył obejście i para płynie obok turbiny, prosto do skraplacza.", Do("10×", |a| plant(a, |p| p.power() < 0.65 * p.spec.rated))).hold(1).calm()
            .show(|r| vec![("Ciśnienie pary", bar(r.plant.vessel.s.p)), ("Obejście turbiny", percent(r.plant.bypass_shown())), ("Moc reaktora", mw(r.plant.power()))]),
        s("Odbierz obejście automatowi", "Reaktor nawet się nie wyłączył, tylko zszedł do ok. 60% mocy. Teraz zabierzemy parze tę drogę.", Do("Obejście turbiny", |a| plant(a, |p| !p.bypass_auto))).hold(2).calm().show(steam),
        s("Zamknij obejście", "Para nie będzie miała dokąd pójść. Patrz na ciśnienie.", Set("Otwarcie obejścia", |r| if r.plant.bypass_auto { f64::NAN } else { r.plant.bypass_set }, [0.0, 0.0, 0.05])).hold(1).show(steam),
        s("Poczekaj chwilę", "Ciśnienie rośnie bardzo szybko.", Do("1×", |a| plant(a, |p| p.scram.is_some() && p.relief > 0.02))).hold(2).show(vent),
        s("Zobacz, co zadziałało", "Najpierw SCRAM wyłączył reaktor. Chwilę później, przy ok. 80 barach, otworzył się zawór bezpieczeństwa. Wypuszcza parę do wody na dnie obudowy, a potem sam się zamknie.", Read).show(vent),
        s("Zablokuj zawór bezpieczeństwa", "Reaktor jest wyłączony, więc może już nie trzeba go pilnować? Sprawdź.", Do("Zawór bezpieczeństwa", |a| plant(a, |p| !p.relief_ok))).show(vent),
        s("Poczekaj kilka minut", "Paliwo dalej grzeje, choć reakcja ustała. Pary przybywa, a zbiornik pęka przy 180 barach.", Do("60×", |a| plant(a, |p| p.vessel.s.p > 115.0))).hold(1).show(vent),
        s("Odblokuj zawór", "Ciśnienie wciąż rośnie i samo nie przestanie. Oddaj parze jej ostatnią drogę ucieczki.", Do("Zawór bezpieczeństwa", |a| plant(a, |p| p.relief_ok))).show(vent),
        s("Patrz, jak ciśnienie spada", "Nadmiar pary ucieka do wody w obudowie i tam się skrapla.", Do("10×", |a| plant(a, |p| p.relief_ok && p.vessel.s.p < 82.0))).hold(1).show(vent),
        s("Rozerwij rurę parową", "Został zawór na rurze do turbiny. Pokaże, co umie, gdy rura pęknie za nim, poza obudową.", Do("Pęknięcie rury", |a| plant(a, |p| matches!(p.hole, Some(Break::Steam(_)))))).show(steam),
        s("Patrz na wyciek", "Automat zauważył uciekającą parę i zamyka zawór.", Do("1×", |a| plant(a, |p| p.hole.is_some() && p.closed > 0.95)))
            .show(|r| vec![("Wyciek pary z rury", format!("{} kg/s", num(r.plant.leak, 0))), ("Ciśnienie pary", bar(r.plant.vessel.s.p))]),
    ],
    end: "Obejście oszczędza reaktorowi nagłych postojów, zawór bezpieczeństwa broni zbiornika, a zawór na rurze zatrzymuje parę w środku. Zawór też może zawieść. Zobaczysz to w rozdziale Wielkie wypadki.",
};

pub const POWER: Course = Course {
    name: "Gdy zabraknie prądu",
    about: "Wyłączony reaktor bez prądu. Ile ma czasu i co ten czas wydłuża.",
    fuel: Fuel::Bwr,
    given: Given::Fix(charged),
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "Elektrownia robi prąd, ale sama też go potrzebuje. Bierze go z sieci, a gdy sieci nie ma, z diesla.", Start),
        s("Odetnij prąd", "Burza zrywa linie. Reaktor sam zrobi SCRAM, ale pompy staną.", Do("Brak prądu", |a| plant(a, |p| p.lost))),
        s("Poczekaj na diesla", "Generator awaryjny rusza po kilkunastu sekundach.", Do("1×", |a| plant(a, |p| p.lost && (p.ac() || flooded(p))))).hold(1)
            .show(|r| vec![("Czas pracy", format!("{} s", num(r.plant.time, 0))), ("Moc reaktora", mw(r.plant.power()))]),
        s("Wyłącz diesla", "Udało się, pompy znów mają prąd. A gdyby diesel stał w piwnicy i zalała go woda, tak jak w Fukushimie?", Do("Diesle", |a| plant(a, flooded))).hold(2).show(dark),
        s("Patrz na poziom wody", "Reaktor jest wyłączony, ale paliwo dalej gotuje wodę, a nikt nie dolewa nowej.", Do("600×", |a| plant(a, |p| flooded(p) && p.level() < p.spec.core[1] + 0.3))).hold(3).show(dark),
        s("Policz czas", "Minęła ok. godzina i woda sięga czubka rdzenia. Za mniej więcej pół godziny paliwo zacznie się topić. Wszystko zależało od jednego diesla.", Read).show(dark),
        s("Wróć do projektu", "Dodamy jej zapas prądu.", Do("Projekt", |a| a.run.is_none())),
        s("Postaw akumulatory", "Dużych pomp nie uciągną. Wystarczą jednak do pompy, którą napędza para z reaktora: ona potrzebuje prądu tylko do sterowania. Stawiamy je wysoko, żeby nie zalała ich woda.", Place(Kind::Battery)),
        s("Uruchom jeszcze raz", "Ta sama elektrownia, a obok pełne akumulatory.", Start),
        s("Znowu odetnij prąd", "Powtarzamy tę samą awarię.", Do("Brak prądu", |a| plant(a, |p| p.lost))),
        s("Znowu wyłącz diesla", "Od teraz pracują tylko akumulatory.", Do("Diesle", |a| plant(a, flooded))).hold(1).show(dark),
        s("Poczekaj, aż się wyczerpią", "Wtrysk co jakiś czas uzupełnia wodę. Porównaj jej poziom z czubkiem rdzenia.", Do("600×", |a| plant(a, |p| flooded(p) && p.backup.hours() < 0.05))).hold(2).show(dark),
        s("Porównaj oba wyniki", "Minęły cztery godziny zamiast jednej, a rdzeń jest dalej pod wodą. Akumulatory nie usuwają awarii, tylko dają czas na naprawę.", Read).show(dark),
        s("Przywróć prąd", "Przez te cztery godziny ekipa naprawiła linię.", Do("Brak prądu", |a| plant(a, |p| !p.lost))).show(dark),
    ],
    end: "Prąd wrócił na czas i rdzeń jest cały. W Fukushimie woda zalała diesle i prąd nie wrócił na czas. Ten dzień ma własną lekcję w rozdziale Wielkie wypadki.",
};

pub const TRIALS: Course = Course {
    name: "Przejdź próby awarii",
    about: "Pięć wypadków i ograniczony budżet. Popraw elektrownię tak, żeby przeżyła wszystkie.",
    fuel: Fuel::Bwr,
    given: Given::Fix(safe),
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom próby awarii", "Ta elektrownia ma jeden wtrysk i jednego diesla w piwnicy. Komputer policzy, co się z nią stanie w pięciu różnych awariach. Zgadnij, ile przeżyje.", Do("Próby awarii", |a| a.trials.as_ref().is_some_and(|t| t.iter().all(|t| t.done.is_some())))),
        s("Przeczytaj wyniki", "Zdała dwie z pięciu. Przy każdej niezdanej jest napisane, co się stało i co zwykle pomaga. Naprawimy je po kolei.", Read),
        s("Podnieś generator", "Trzęsienie ziemi zerwało linię, a potem fala zalała diesla w piwnicy. Musi stać co najmniej 7,5 m nad ziemią. To droższe, ale działa.", Lift(Kind::Diesel)),
        s("Postaw zbiornik pod azotem", "W innej próbie psuje się jedyny wtrysk. W tym zbiorniku wodę wypycha sprężony gaz, więc nie potrzeba ani pompy, ani prądu.", Place(Kind::Accumulator)),
        s("Połącz go z reaktorem", "Woda popłynie sama, gdy ciśnienie w reaktorze spadnie.", Join(Role::Reserve, (Kind::Accumulator, 0), (Kind::Vessel, 3), &[])),
        s("Zdaj wszystkie próby", "Uruchom próby jeszcze raz. Jedna dalej się nie uda, więc przeczytaj jej wynik i dostaw to, czego brakuje. Zmieść się w 350 mln zł.", Try(|a| cost(&a.plan) <= BUDGET && a.trials.as_ref().is_some_and(|t| t.iter().all(|t| t.done.is_some_and(|d| d.good))))),
        s("Zobacz, za co płacisz", "Pięć na pięć. Każde zabezpieczenie zdaje inną próbę: diesel broni przed falą, zbiornik zastępuje zepsuty wtrysk, a filtr zatrzymuje to, co ucieka, gdy zawiodło już wszystko.", Read),
    ],
    end: "Da się taniej: drugi wtrysk zamiast zbiornika kosztuje 20 mln zł mniej i też wystarcza. W zwykłej grze przycisk prób jest w panelu Sprawdzenie projektu. Spróbuj zdać je z reaktorem PWR.",
};

pub const RULES: Course = Course {
    name: "Naucz elektrownię reagować",
    about: "Układasz własną regułę automatyki, a ona ratuje elektrownię bez twojej pomocy.",
    fuel: Fuel::Bwr,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "Automat umie tu sporo, na przykład zrobić SCRAM. Znajdziemy coś, czego nie umie, i nauczymy go tego.", Start),
        s("Zatrzymaj pompę chłodzącą", "Ta pompa daje skraplaczowi zimną wodę. Po zatrzymaniu nikt jej nie włączy z powrotem.", Do("Pompa chłodząca", |a| plant(a, |p| p.cooling_set == 0.0))),
        s("Patrz, co się stanie", "Skraplacz się nagrzewa i ciśnienie za turbiną rośnie. Nic nie rób, tylko obserwuj.", Do("10×", |a| plant(a, |p| p.scram.is_some()))).hold(1).show(vacuum),
        s("Zobacz, ile kosztuje jedna pompa", "Najpierw stanęła turbina, a po niej reaktor. Elektrownia nie daje już prądu. Wystarczyło włączyć pompę w ciągu pół minuty, ale automat o tym nie wie.", Read).show(vacuum),
        s("Wróć do projektu", "Dodamy mu nową regułę.", Do("Projekt", |a| a.run.is_none())),
        s("Otwórz automatykę", "Tu są wszystkie reguły tej elektrowni.", Do("Automatyka", |a| a.rules)),
        s("Dodaj regułę", "Każda reguła to jedno zdanie: gdy czujnik przekroczy próg, automat coś robi. Na liście są te fabryczne.", Do("Dodaj regułę", |a| own(a, |_| true))).hold(1),
        s("Wybierz czujnik", "Kłopot widać najwcześniej w skraplaczu, bo tam rośnie ciśnienie.", Do("Ciśnienie w skraplaczu", |a| own(a, |r| r.sensor == Sensor::Vacuum))).hold(2),
        s("Ustaw próg na ok. 20 kPa", "Zwykle jest tam ok. 12 kPa, a przy ok. 34 kPa turbina się odcina. Próg musi leżeć pomiędzy: za niski zadziała bez powodu, za wysoki będzie spóźniony.", Do("Próg", |a| own(a, |r| r.sensor == Sensor::Vacuum && r.above && (0.145..=0.30).contains(&r.at)))).hold(3),
        s("Wybierz, co ma zrobić", "Reguła ma włączyć to, co stanęło.", Do("Włącz pompy chłodzące", |a| own(a, |r| r.act == Act::Start(Circle::Cool)))).hold(4),
        s("Zamknij automatykę", "Gotowe zdanie jest na liście: gdy ciśnienie w skraplaczu przekroczy próg, włącz pompy chłodzące.", Do("Zamknij", |a| !a.rules)).hold(4),
        s("Uruchom jeszcze raz", "Ta sama elektrownia, ale z twoją regułą.", Start),
        s("Znowu zatrzymaj pompę", "Ta sama awaria. Tym razem potem niczego nie dotykaj.", Do("Pompa chłodząca", |a| plant(a, |p| p.cooling_set == 0.0))).show(vacuum),
        s("Patrz na regułę przy pracy", "Ciśnienie w skraplaczu znowu rośnie.", Do("10×", |a| plant(a, |p| p.cooling_set > 0.0 && p.grid && p.time > 30.0 && p.back() < 0.14))).calm().show(vacuum),
    ],
    end: "Pompa ruszyła sama i turbina nawet nie stanęła. Własne reguły działają w każdym projekcie, a przycisk Automatyka jest pod listą elementów. Źle ustawiona reguła też zadziała, więc każdą sprawdzaj w pracy.",
};

pub const GROW: Course = Course {
    name: "Powiększ elektrownię",
    about: "Większy rdzeń to dopiero początek. Znajdź, co go hamuje, i zrób 2000 MW prądu.",
    fuel: Fuel::Bwr,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "Najpierw zobaczmy, ile prądu daje teraz.", Start),
        s("Zapamiętaj tę liczbę", "Niecałe 1400 MW prądu z ponad 3900 MW ciepła. Miasto rośnie i prosi o 2000 MW.", Read).show(grid),
        s("Wróć do projektu", "Zaczniemy od rdzenia, bo stamtąd bierze się ciepło.", Do("Projekt", |a| a.run.is_none())),
        s("Poszerz rdzeń do 5,5 m", "Szerszy rdzeń mieści więcej paliwa. Moc rośnie szybciej niż szerokość, bo rdzeń jest okrągły: będzie jej o połowę więcej. Takiego olbrzyma nikt jeszcze nie zbudował.", Tune(Kind::Core, "Szerokość", [5.3, 5.5, 5.7])),
        s("Uruchom większy rdzeń", "Zgadnij, ile prądu będzie teraz.", Start),
        s("Sprawdź wynik", "Zero. Turbina jest ta sama i nie przyjmie tyle pary. Ciśnienie skoczyło, a wtedy woda w rdzeniu mniej wrze i moc rośnie jeszcze bardziej. Automat zrobił SCRAM.", Read).show(grid),
        s("Wróć do projektu", "W panelu Sprawdzenie projektu są teraz cztery liczby: jaką część ciepła odbiorą turbina, skraplacz, pompa chłodząca i chłodnia.", Do("Projekt", |a| a.run.is_none())),
        s("Poszerz turbinę do 13,5 m", "Najpierw to, co zatrzymało reaktor. Turbina też ma być o połowę większa.", Tune(Kind::Turbine, "Szerokość", [13.3, 13.5, 13.7])),
        s("Uruchom z większą turbiną", "Rdzeń i turbina pasują już do siebie.", Start),
        s("Poczekaj kilka minut", "Reaktor pracuje pełną mocą. Patrz na ciśnienie za turbiną.", Do("60×", |a| plant(a, |p| p.time > 300.0))).calm()
            .show(|r| { let mut v = grid(r); v.push(("Ciśnienie w skraplaczu", format!("{} kPa", num(100.0 * r.plant.back(), 0)))); v }),
        s("Znajdź, co jeszcze hamuje", "Prądu przybyło, ale wciąż jest go za mało. Skraplacz dostaje o połowę więcej pary, a jest taki jak przedtem. Robi się ciepły, próżnia słabnie i turbina traci moc.", Read).show(grid),
        s("Wróć do projektu", "Reszta należy do ciebie. Co nie nadąża, mówią liczby w panelu Sprawdzenie projektu.", Do("Projekt", |a| a.run.is_none())),
        s("Zrób 2000 MW", "Powiększ to, co nie nadąża. Kliknij element, a jego suwaki pokażą się w panelu. Elektrownia ma utrzymać 2000 MW przez dziesięć minut.", Try(|a| plant(a, |p| p.electric >= 2000.0 && p.time >= 600.0 && p.scram.is_none())))
            .show(|r| vec![("Moc generatora", mw(r.plant.electric)), ("Czas pracy", format!("{} / 10 min", num((r.plant.time / 60.0).min(10.0), 0)))]),
    ],
    end: "Elektrownia jest tak duża, jak jej najmniejsza część. Gdy rośnie rdzeń, tak samo muszą urosnąć turbina, skraplacz, pompa chłodząca i chłodnia. W zwykłej grze te cztery liczby pokażą się w każdym projekcie, w którym coś do siebie nie pasuje.",
};
