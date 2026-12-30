//! Lekcja o laczeniu rur: odnoga od rury parowej, ktora para omija stojaca turbine.

use super::*;
/// Miejsce na rurze parowej za zaworem i zakret odnogi: pod turbina, a nad skraplaczem.
pub const SPOT: V2 = [460.0, 70.0];
pub const TURNS: &[V2] = &[[460.0, 200.0]];
pub const DOOR: Spot = (Kind::Condenser, 4);

fn forked() -> Plan {
    Plan::preset(Fuel::Bwr)
}

/// Ile pary bierze kazda z dwoch drog.
fn ways(r: &Run) -> Vec<(&'static str, String)> {
    let p = &r.plant;
    let t = |v: f64| format!("{} kg/s", num(v, 0));
    vec![("Para do turbiny", t(p.steam - p.around)), ("Para odnogą", t(p.around))]
}

const TAKEN: Need = (|p| !p.bypass_auto, "Zawór na odnodze miał otworzyć automat, a teraz nikt go nie pilnuje. Oddaj mu go.", "Obejście turbiny");

pub const FORK: Course = Course {
    name: "Rura odchodzi od rury",
    about: "Dobuduj parze drugą drogę i sprawdź, którędy popłynie, gdy turbina stanie.",
    fuel: Fuel::Bwr,
    given: Given::Less(forked, &[]),
    calm: true,
    rough: false,
    steps: &[
        s("Poprowadź odnogę", "Cała para z reaktora idzie jedną rurą do turbiny. Gdy turbina stanie, para musi mieć inną drogę: do skraplacza. Rura nie musi zaczynać się przy elemencie. Może odejść od innej rury.", Fork(Role::Bypass, Role::Main, SPOT, DOOR, TURNS)),
        s("Wstaw zawór na odnodze", "Dopóki turbina pracuje, zawór jest zamknięty i cała para idzie do niej. Gdy turbina stanie, otworzy go automat.", Gear(Kind::Valve, Role::Bypass)),
        s("Uruchom elektrownię", "Zobaczymy, którą z dwóch dróg wybierze para.", Start),
        s("Zatrzymaj turbinę", "Para płynie prosto do turbiny, a w odnodze stoi. Zgadnij, co się zmieni, gdy turbina przestanie ją brać.", Do("Turbina", |a| plant(a, |p| !p.turbine_on))).show(ways),
        s("Patrz na rozgałęzienie", "Droga do turbiny się zamyka, a automat otwiera zawór na odnodze.", Do("1×", |a| plant(a, |p| p.steam - p.around < 1.0 && p.around > 0.3 * p.spec.steam))).hold(1).show(ways).needs(&[TAKEN]),
        s("Zobacz, którędy idzie para", "Do rozgałęzienia idzie tą samą rurą co przedtem, a tam skręca w odnogę. W skraplaczu znów zamieni się w wodę i wróci do reaktora. Reaktor pracuje słabiej, ale dalej pracuje. Bez odnogi automat by go wyłączył.", Read).show(ways).needs(&[TAKEN]),
    ],
    end: "W zwykłej grze każdą rurę możesz zacząć albo skończyć na innej rurze. Pary z wodą tak nie połączysz. Odnogę prowadź zza zaworu na rurze parowej, tak jak w prawdziwej elektrowni. Zamknięty zawór odcina wtedy turbinę i skraplacz naraz, a parę wypuszczają zawory bezpieczeństwa.",
};
