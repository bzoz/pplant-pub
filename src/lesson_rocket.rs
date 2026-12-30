//! Lekcja o silniku statku kosmicznego: rozruch, lot ze slabszym ciagiem, wylaczenie i dochladzanie.

use super::*;
use crate::plant::rocket::HOT;

pub fn cold(k: f64) -> String {
    deg(k - 273.15)
}
pub fn push(r: &Run) -> (&'static str, String) {
    ("Ciąg silnika", format!("{} kN", num(r.plant.rocket.thrust, if r.plant.rocket.thrust < 9.95 { 1 } else { 0 })))
}
pub fn heating(r: &Run) -> Vec<(&'static str, String)> {
    let e = &r.plant.rocket;
    vec![("Gaz przed dyszą", cold(e.chamber)), ("Tempo grzania", format!("{} °C/s", num(e.haste.max(0.0), 0)))]
}
pub fn flight(r: &Run) -> Vec<(&'static str, String)> {
    vec![push(r), ("Impuls właściwy", format!("{} s", num(r.plant.rocket.isp, 0)))]
}
fn after(r: &Run) -> Vec<(&'static str, String)> {
    vec![("Moc reaktora", mw(r.plant.power())), ("Najgorętsze paliwo", cold(r.plant.rocket.peak)), push(r)]
}
/// Awarie, ktore gracz moze wlaczyc sam, i automat potrzebny w calej lekcji.
const NEEDS: &[Need] = &[
    (|p| p.rocket.hasty, "Automat grzeje rdzeń za szybko i paliwo może popękać. Wyłącz tę awarię.", "Za szybki rozruch"),
    (|p| p.rocket.dead, "Turbopompa jest zepsuta. Napraw ją tym samym przyciskiem.", "Staje turbopompa"),
    (|p| p.rocket.shut, "Zawór się zaciął. Napraw go tym samym przyciskiem.", "Zacięty zawór"),
    (|p| p.rocket.jam.is_some(), "Jeden bęben się zaciął. Napraw go tym samym przyciskiem.", "Zacięty bęben"),
    (|p| p.rocket.leak, "Wodór ucieka w kosmos. Zatkaj dziurę tym samym przyciskiem.", "Wyciek wodoru"),
    (|p| !p.auto, "Bębnami i pompą steruje automat, a teraz jest wyłączony.", "Automat"),
];

pub const ROCKET: Course = Course {
    name: "Reaktor w rakiecie",
    about: "Uruchom silnik jądrowy statku, zmień ciąg i bezpiecznie go wyłącz.",
    fuel: Fuel::Rocket,
    given: Given::All,
    calm: false,
    rough: false,
    steps: &[
        s("Uruchom silnik", "To reaktor, który nie robi prądu, tylko pcha statek. Takie silniki stały na stanowiskach prób w USA w latach sześćdziesiątych.", Start),
        s("Zobacz, co pcha statek", "Zwykła rakieta spala paliwo. Tutaj nic się nie pali: rdzeń rozgrzewa wodór, a gorący gaz ucieka dyszą. Kliknij temperaturę gazu.", Do("Gaz przed dyszą", |a| a.topic == 23)).show(flight),
        s("Zacznij od zimnego silnika", "Teraz uruchomisz go po kolei. Bębny są zwrócone borem do rdzenia, a zawór wodoru jest zamknięty.", Do("Rozruch", |a| a.run.as_ref().is_some_and(|r| r.steps.is_some()))).fresh(),
        s("Otwórz zawór wodoru", "Ciekły wodór ma -253 °C. W ciepłych rurach od razu wrze, a pompa nie umie tłoczyć pary.", Do("Zawór wodoru", |a| plant(a, |p| p.rocket.open))).hold(1).calm().needs(NEEDS),
        s("Poczekaj, aż rury ostygną", "Pierwszy wodór zamienia się w parę i ucieka dyszą. Zabiera przy tym ciepło z rur.", Do("1×", |a| plant(a, |p| p.rocket.wet() > 0.9)))
            .hold(2).calm().needs(NEEDS).show(|r| vec![("Rury mają", cold(r.plant.rocket.pipe))]),
        s("Włącz turbopompę", "Ta pompa nie ma silnika elektrycznego. Kręci nią wodór, który ogrzał się w ściance dyszy i w reflektorze.", Do("Turbopompa", |a| plant(a, |p| p.rocket.spin))).hold(3).calm().needs(NEEDS),
        s("Rozgrzej rdzeń", "Automat obraca bębny borem na zewnątrz i pilnuje tempa. Powyżej 80 °C na sekundę środek prętów rozszerzałby się za szybko i paliwo by popękało.", Do("10×", |a| plant(a, |p| p.rocket.chamber > 0.6 * HOT && p.rocket.spin)))
            .hold(4).calm().needs(NEEDS).show(heating),
        s("Dojdź do pełnego ciągu", "Gaz jest już gorący, więc rośnie przepływ, a za nim ciąg. Wodór chłodzi rdzeń, więc moc może wzrosnąć dopiero razem z nim.", Do("10×", |a| plant(a, |p| p.rocket.flow > 0.93 * p.spec.core_flow || p.target < 0.5)))
            .hold(5).calm().needs(NEEDS).show(flight),
        s("Zmniejsz ciąg", "Statek jest coraz lżejszy, bo ubywa wodoru, więc przyspiesza coraz mocniej. Ustaw ciąg na około 40% i zapamiętaj impuls właściwy.", Set("Ciąg zadany", |r| r.plant.target, [0.35, 0.4, 0.45])).calm().needs(NEEDS).show(flight),
        s("Poczekaj, aż pompa zwolni", "Automat obniża przepływ i moc razem. Gdyby wodoru ubywało szybciej niż ciepła, rdzeń by się przegrzał.", Do("1×", |a| plant(a, |p| p.rocket.flow < 0.47 * p.spec.core_flow && p.rocket.chamber > 0.9 * HOT)))
            .hold(1).calm().needs(NEEDS).show(flight),
        s("Porównaj oba wskaźniki", "Ciąg spadł o ponad połowę, a impuls właściwy prawie się nie zmienił. Mówi on, jak dobrze silnik używa wodoru, i zależy od temperatury gazu, a nie od jego ilości. Najlepsze zwykłe silniki rakietowe mają około 450 s.", Read).show(flight),
        s("Wyłącz silnik", "Bębny odwrócą bor do rdzenia i reakcja zgaśnie. Zgadnij, czy można od razu zamknąć wodór.", Do("SCRAM", |a| plant(a, |p| p.scram.is_some()))).show(after),
        s("Patrz, jak rdzeń stygnie", "Reakcji już nie ma, ale produkty rozpadu dalej grzeją paliwo. Automat przepuszcza więc jeszcze trochę wodoru.", Do("10×", |a| plant(a, |p| p.rocket.peak < 900.0))).hold(1).needs(NEEDS).show(after),
        s("Zrozum, po co był zapas", "Po długim locie wyłączony rdzeń bez tej resztki wodoru by się stopił. Dlatego w zbiorniku zawsze zostaje zapas, a pilot dolicza do planu lotu słaby ciąg po wyłączeniu.", Read)
            .show(|r| vec![("Wodór w zbiorniku", format!("{} t", num(r.plant.rocket.tank / 1000.0, 1))), ("Zysk prędkości", format!("{} m/s", num(r.plant.rocket.gained, 0)))]),
    ],
    end: "Silnik jądrowy zużywa na ten sam lot około dwa razy mniej materiału pędnego niż najlepszy zwykły, dlatego myśli się o nim w wyprawach na Marsa. W zwykłej grze zatrzymaj turbopompę albo uruchom silnik za szybko i sprawdź, czy zdążysz go uratować.",
};
