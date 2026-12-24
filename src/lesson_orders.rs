//! Lekcje o pracy dla miasta: pierwsze zlecenie i noc, w ktorej prawie nikt nie chce pradu.

use super::*;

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
    given: Given::Order(0),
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
    end: "Tę dobę zagrasz naprawdę, gdy weźmiesz zlecenie. Zlecenia są ostatnią zakładką na ekranie Projekty. Po miasteczku czeka 1350 MW, a potem 2000 MW, i tam trzeba już powiększać. Zawsze tak samo: najpierw rdzeń, potem to, co odbiera ciepło, na końcu cena.",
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
