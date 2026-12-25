//! Lekcje o pracy dla miasta: dwa zlecenia na BWR i noc, w ktorej prawie nikt nie chce pradu.

use super::*;
use crate::app::Tool;

/// Kto juz zaczal dyzur, ten odbior zdal.
fn accepted(a: &App) -> bool {
    let (paid, limit) = a.bill();
    on_duty(a) || paid <= limit && a.trials.as_ref().is_some_and(|t| t.iter().all(|t| t.done.is_some_and(|d| d.good)))
}
fn on_duty(a: &App) -> bool {
    a.run.as_ref().is_some_and(|r| r.shift.is_some())
}

pub const ORDER: Course = Course {
    name: "Pierwsze zlecenie",
    about: "Miasteczko zamawia 450 MW i ma mało pieniędzy. Zmniejsz gotowy BWR, aż zmieści się w cenie.",
    fuel: Fuel::Bwr,
    given: Given::Order(crate::order::TOWN),
    calm: false,
    rough: false,
    steps: &[
        s("Przeczytaj zamówienie", "Miasteczko chce elektrowni na 450 MW i ma na nią 1900 mln zł. Dostajesz gotowy BWR. Cenę widać niżej. Jest za wysoka. W zleceniu płaci się za każdy element, a duży kosztuje więcej.", Read),
        s("Zrób odbiór gotowca", "Przed zapłatą miasto sprawdza dwie rzeczy: czy elektrownia utrzyma 450 MW i czy przeżyje cztery godziny bez sieci. Zgadnij, co powie o tak wielkim bloku.", Do("Odbiór", |a| stock(a) && a.trials.as_ref().is_some_and(|t| t.iter().all(|t| t.done.is_some())))),
        s("Przeczytaj wynik", "Obie próby zdane, ale miasto nie zapłaci. Gotowiec daje 1385 MW, trzy razy więcej, niż trzeba. Porażka nic nie kosztuje, więc popraw projekt.", Read),
        s("Zwęź rdzeń do 3 m", "Zacznij od rdzenia, bo jest najdroższy, a od niego zależy cała reszta. Jest okrągły, więc zwężony o jedną trzecią straci ponad połowę mocy.", Tune(Kind::Core, "Szerokość", [2.8, 3.0, 3.2])),
        s("Obniż rdzeń do 3 m", "Trzy razy mniej prądu to trzy razy mniej ciepła. Brakuje jeszcze jednej czwartej wysokości.", Tune(Kind::Core, "Wysokość", [2.8, 3.0, 3.2])),
        s("Znajdź, co się nudzi", "Turbina, skraplacz, pompa i chłodnia mogą odebrać 300% tego, co daje mały rdzeń. Mówi o tym Sprawdzenie projektu. Płacisz za całe maszyny, a używasz jednej trzeciej.", Read),
        s("Zwęź turbinę do 5 m", "Turbina z generatorem kosztuje z nich najwięcej. Generator dopasuje się sam.", Tune(Kind::Turbine, "Szerokość", [4.8, 5.0, 5.2])),
        s("Obniż turbinę do 4 m", "Zostanie jej ok. 120%. Mały zapas się przyda, bo za mała turbina nie przyjmie całej pary.", Tune(Kind::Turbine, "Wysokość", [3.8, 4.0, 4.2])),
        s("Zmieść się w cenie", "Brakuje już niewiele. Skraplacz i chłodnia są dalej trzy razy za duże i drogie. Zmniejsz coś z nich, ale zostaw co najmniej 100%. Potem zdaj odbiór.", Try(accepted))
            .hint("", "Zwęź chłodnię do 7 m. To zabierze ok. 150 mln zł, a chłodnia dalej odbierze całe ciepło. Możesz też obniżyć skraplacz do 4 m."),
        s("Zacznij dyżur", "Miasto przyjęło elektrownię. Zlecenie nie jest jeszcze wykonane: teraz przez dobę trzeba ją prowadzić.", Do("Zacznij dyżur", on_duty)).hold(1),
        s("Zobacz, co cię czeka", "Żółta linia to prąd, którego chce miasto, godzina po godzinie. Prowadzisz za nią moc suwakiem, a po drodze coś się zepsuje. Od 60 punktów zlecenie jest wykonane. Każdy punkt ponad to dodaje 5 mln zł do następnego budżetu.", Read).hold(1),
    ],
    end: "Tę dobę zagrasz naprawdę, gdy weźmiesz zlecenie. Zlecenia są na górze ekranu Projekty. Po miasteczku otwierają się cztery: 150 MW z HTR, 650 MW z CANDU, 950 MW z PWR i 1350 MW z BWR. HTR trzeba powiększyć, tak jak później reaktory na 1600 MW i 2000 MW. Na końcu czekają dwa bloki na 3000 MW. Zawsze tak samo: najpierw rdzeń, potem to, co odbiera ciepło, na końcu cena.",
};

/// Czego nauczyl ostatni odbior tego samego rysunku. Wyniki z poprzednich krokow lekcja juz omowila.
fn marks(a: &App) -> Option<Vec<(Case, bool)>> {
    let l = a.lesson.as_ref()?;
    l.marks(&a.plan).filter(|m| m.1 == l.at).map(|m| m.0.to_vec())
}
fn passed(m: &[(Case, bool)], c: Case) -> bool {
    m.iter().any(|m| m.0 == c && m.1)
}
fn close(a: &App) -> &'static str {
    if a.trials.is_some() { "Zamknij" } else { "" }
}
/// Co zawiodlo i czego zabraklo.
fn missing(a: &App) -> Option<(&'static str, &'static str)> {
    if a.trials.is_none() && a.check.notes.iter().any(|n| matches!(n.1.as_str(), "Wtrysk awaryjny nie jest połączony z reaktorem" | "Zbiornik pod azotem nie jest połączony z reaktorem")) {
        return Some(("Woda z nowego miejsca nie ma którędy popłynąć. Połącz je rurą z reaktorem.", if a.tool == Tool::Pipe { "" } else { "Rura" }));
    }
    let why = match marks(a)?.iter().find(|m| !m.1)?.0 {
        Case::Full => "Elektrownia nie dała 1350 MW. Coś jest za małe na ten rdzeń: cofnij tę zmianę.",
        Case::Grid => "Bez sieci stanął wtrysk. Coś musi dać mu prąd.",
        Case::Break => "Z pękniętej rury woda ucieka szybko. Nadąży wtrysk, gdy prąd da mu diesel.",
        _ => "Znowu zabrakło wody. Prąd i filtr jej nie dolewają.",
    };
    Some((why, close(a)))
}
/// Odbior z akumulatorami zamiast diesla: siec ma byc zdana, a peknieta rura nie.
fn thrifty(a: &App) -> bool {
    marks(a).is_some_and(|m| passed(&m, Case::Grid) && !passed(&m, Case::Break))
}
fn odd(a: &App) -> Option<(&'static str, &'static str)> {
    let m = marks(a)?;
    Some((if passed(&m, Case::Break) {
        "Zapas pod azotem jest tak duży, że wystarczył i bez diesla. Zostaw jeden zwykły zbiornik i zobacz, co potrafią same akumulatory."
    } else {
        "Te akumulatory nie wystarczyły nawet na sam brak sieci. Postaw większe."
    }, close(a)))
}

pub const STRICT: Course = Course {
    name: "Surowszy odbiór",
    about: "Miasto zamawia 1350 MW. Gotowiec daje tyle prądu i mieści się w cenie, a jednak go nie przyjmą.",
    fuel: Fuel::Bwr,
    given: Given::Order(crate::order::CITY),
    calm: false,
    rough: false,
    steps: &[
        s("Przeczytaj zamówienie", "Większe miasto chce 1350 MW i ma 2950 mln zł. Gotowy BWR daje 1385 MW i mieści się w cenie. Tyle że to miasto sprawdza więcej awarii. Zgadnij, czy gotowiec je przetrwa.", Read),
        s("Zrób odbiór gotowca", "Próby są cztery: pełna moc, brak sieci, pęknięta rura bez sieci i zepsuty główny wtrysk, czyli pompy, które dolewają wodę do reaktora.", Do("Odbiór", |a| stock(a) && marks(a).is_some())),
        s("Znajdź, czego zabrakło", "Trzy próby zdane. W czwartej rdzeń zaczął się topić po niecałych 20 minutach. Prąd był cały czas. Zabrakło wody, bo jedyny wtrysk nie działał.", Read),
        s("Otwórz cennik", "Do wydania zostało jeszcze ok. 250 mln zł. Zgadnij, co w tej elektrowni kosztuje najwięcej.", Do(PRICES, |a| a.prices)),
        s("Policz, na co cię stać", "Sam rdzeń kosztuje 700 mln zł, a diesel i wtrysk razem tylko 150. Ceny zabezpieczeń są też na liście elementów. Po jednym z każdego to 340 mln zł, czyli za dużo. Trzeba wybrać.", Read),
        s("Zdaj odbiór", "Wybierz to, co naprawi niezdaną próbę. Dostaw tylko to i zrób odbiór.", Try(accepted)).advice(missing)
            .hint("", "Woda musi mieć drugie źródło: wtrysk awaryjny za 70 mln zł albo zbiornik pod azotem za 90. Połącz je rurą z reaktorem."),
        s("Usuń generator awaryjny", "Miasto już by zapłaciło. A może da się taniej? Akumulatory też dają prąd, a kosztują 40 mln zł zamiast 80. Zgadnij, którą próbę wtedy oblejesz.", Drop(Kind::Diesel)),
        s("Postaw akumulatory", "Postaw je nisko. Wysoko kosztują o połowę więcej, a w tym odbiorze nie ma fali, która mogłaby je zalać.", Add(Kind::Battery)).hold(1),
        s("Zrób odbiór z akumulatorami", "Te same cztery próby. Gdy zniknie sieć, prąd dadzą już tylko akumulatory.", Do("Odbiór", thrifty)).hold(2).advice(odd),
        s("Porównaj diesla z akumulatorami", "Sam brak sieci akumulatory wytrzymały, bo wystarczą małej pompie, którą napędza para. Z pękniętej rury woda uciekała jednak za szybko, a dużych pomp akumulatory nie ruszą. Ta oszczędność zniszczyła rdzeń.", Read),
        s("Zdaj odbiór jeszcze raz", "Napraw to, co zawiodło tym razem, i dalej mieść się w cenie.", Try(accepted)).advice(missing)
            .hint("", "Postaw z powrotem generator awaryjny za 80 mln zł. Akumulatory możesz zostawić albo usunąć."),
    ],
    end: "Po każdym odbiorze pytaj tak samo: co zawiodło, czego zabrakło i co najtaniej to daje. W prawdziwym zleceniu czeka cię potem jeszcze dyżur. W zleceniach na 1600 MW i 2000 MW miasto sprawdza też falę i stopiony rdzeń, więc potrzeba tam innych zabezpieczeń.",
};

/// Dziesiata wieczorem: tu zaczyna sie noc.
const DUSK: f64 = 4.0 * 3600.0;
/// Czwarta rano na zegarze dyzuru: miasto zaczyna sie budzic.
const DAWN: f64 = 10.0 * 3600.0;
fn night(r: &Run) -> Vec<(&'static str, String)> {
    let mut v = xenon(r);
    v.push(("Pręty wsunięte", percent(r.plant.rods)));
    v
}
fn choice(r: &Run) -> (&'static str, &'static str) {
    if (0.6..=0.75).contains(&r.plant.target) { return ("600×", "Tyle wystarczy: ksenonu przybędzie, ale automat będzie miał jeszcze co wyciągać. Przyspiesz czas.") }
    ("Moc zadana", "Ustaw ok. 65%. Poniżej 60% automatowi zabraknie prętów przed świtem.")
}

pub const NIGHT: Course = Course {
    name: "Miasto zasypia",
    about: "W nocy prawie nikt nie chce prądu, a rano wszyscy naraz. Sprawdź, czy reaktor za tym nadąży.",
    fuel: Fuel::Rbmk,
    given: Given::Night,
    calm: true,
    rough: false,
    steps: &[
        s("Uruchom elektrownię", "To RBMK. Jest 22:00 i miasto bierze cały jego prąd.", Start),
        s("Przeczytaj noc z wykresu", "Żółta linia to prąd, którego chce miasto. Jest święto, fabryki stoją: od 23:00 wystarczy 30%. O 5:00 miasto znowu chce wszystkiego. Zgadnij, co będzie trudniejsze: zejść w dół czy wrócić?", Read),
        s("Zejdź za miastem", "Zrób dokładnie to, o co prosi miasto. Ustaw 30%.", Set("Moc zadana", |r| r.plant.target, [0.25, 0.30, 0.35])),
        s("Patrz na pręty", "Moc schodzi bez kłopotu. Teraz pilnuj ksenonu, który łapie neutrony, i prętów.", Do("600×", |a| plant(a, |p| p.starved && p.power() < 0.05 * p.spec.rated))).hold(1).show(night),
        s("Zobacz, co zgasiło reaktor", "Mała moc niszczy mało ksenonu, a on dalej powstaje z jodu. Automat wyciągał pręty, żeby to wyrównać. Przy 20% musiał przestać, bo tyle ma zostać na SCRAM.", Read).show(night),
        s("Ratuj poranek", "Do 5:00 zostało sporo czasu. Poproś o pełną moc już teraz.", Set("Moc zadana", |r| r.plant.target, [0.95, 1.0, 1.0])).show(night),
        s("Poczekaj do piątej", "Zgadnij, czy reaktor zdąży.", Do("600×", |a| plant(a, |p| p.time > DAWN + 3600.0))).hold(1).show(night),
        s("Zobacz miasto bez prądu", "Ksenonu jest dwa razy tyle co wieczorem i nic go nie niszczy. Musi rozpaść się sam. Ten reaktor ruszy dopiero następnej nocy.", Read).show(night),
        s("Zacznij noc od nowa", "Znowu jest 22:00. Tym razem sam zdecydujesz, jak nisko zejść.", Do("Od nowa", |a| plant(a, |p| p.time < DUSK + 360.0 && !p.starved && p.scram.is_none()))).fresh(),
        s("Wybierz moc na noc", "Miasto dalej chce 30%. Zostaw więcej, żeby reaktor dotrwał do czwartej rano, ale bez przesady. Przyspiesz czas.", Try(|a| plant(a, |p| p.time > DAWN && !p.starved && p.target <= 0.8 && p.xenon > 1.05))).guide(choice).show(night)
            .needs(&[
                (|p| p.starved, "Ksenon znowu wygrał. Zacznij noc od nowa i zostaw więcej mocy.", "Od nowa"),
                (|p| p.time > DAWN && p.xenon <= 1.05, "Noc minęła, a reaktor cały czas dawał prawie wszystko. Zacznij ją od nowa i zejdź niżej.", "Od nowa"),
                (|p| !p.auto, "Mocy pilnuje automat, a teraz jest wyłączony.", "Automat"),
                (|p| p.target > 0.8, "Miasto już zasypia. Zejdź niżej.", "Moc zadana"),
            ]),
        s("Obudź reaktor", "Miasto wstaje. Wróć do pełnej mocy.", Set("Moc zadana", |r| r.plant.target, [0.95, 1.0, 1.0])).show(night),
        s("Poczekaj do piątej jeszcze raz", "Reaktor wróci do pełnej mocy w kilka minut. Poczekaj, aż miasto też będzie jej chciało.", Do("600×", |a| plant(a, |p| p.time > DAWN + 3600.0 && p.power() > 0.97 * p.spec.rated))).hold(1).show(night),
        s("Porównaj obie noce", "Miasto ma cały swój prąd. Pełna moc znowu niszczy ksenon, więc automat wsuwa pręty z powrotem. Ceną był nadmiar w nocy: dawałeś co najmniej dwa razy więcej, niż ktoś chciał.", Read).show(night),
    ],
    end: "Reaktor najlepiej pracuje równo, a za miastem niech chodzą elektrownie gazowe i wodne. PWR znosi taką noc lepiej: rano rozcieńcza bor w wodzie i po ok. pół godzinie znów daje pełną moc. Na zwykłym dyżurze miasto schodzi najniżej do ok. 60%.",
};
