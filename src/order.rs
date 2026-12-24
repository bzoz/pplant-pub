//! Zlecenia: miasto zamawia elektrownie o podanej mocy, gracz projektuje ja w budzecie, zdaje odbior i dyzur.
//! Ceny i budzety sa przyjete dla gry. Porazka nic nie kosztuje.

use crate::plan::{Fuel, Item, Kind, Plan};
use crate::trial::Case;

pub struct Order {
    pub name: &'static str,
    pub about: &'static str,
    /// Tyle pradu ma dawac przy pelnej mocy [MW].
    pub mw: f64,
    /// Ile wolno wydac na cala elektrownie [mln zl].
    pub budget: f64,
    /// Proby na odbiorze. Pierwsza to zawsze praca pelna moca.
    pub cases: &'static [Case],
}

pub const ORDERS: [Order; 3] = [
    Order {
        name: "Miasteczko: 450 MW",
        about: "Małe miasto, mały budżet. Zmniejsz gotowy BWR, aż zmieści się w cenie.",
        mw: 450.0,
        budget: 1900.0,
        cases: &[Case::Full, Case::Grid],
    },
    Order {
        name: "Wojewódzkie miasto: 1350 MW",
        about: "Zwykły duży blok, ale odbiór jest surowszy: sama moc nie wystarczy.",
        mw: 1350.0,
        budget: 2950.0,
        cases: &[Case::Full, Case::Grid, Case::Break, Case::Pumps],
    },
    Order {
        name: "Stolica: 2000 MW",
        about: "Większy niż jakikolwiek prawdziwy reaktor. Musi przetrwać każdą próbę.",
        mw: 2000.0,
        budget: 3900.0,
        cases: &[Case::Full, Case::Grid, Case::Wave, Case::Break, Case::Pumps, Case::Worst],
    },
];
/// Od tylu punktow z dyzuru zlecenie jest wykonane.
pub const PASS: u32 = 60;
/// Premia do nastepnego budzetu za kazdy punkt ponad zaliczenie [mln zl].
const BONUS: f64 = 5.0;

/// Najlepsze wyniki dyzurow, po jednym na zlecenie; zero to jeszcze niewykonane.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Book(pub [u32; ORDERS.len()]);

impl Book {
    pub fn load(text: &str) -> Book {
        let mut b = Book::default();
        for (to, w) in b.0.iter_mut().zip(text.split_whitespace()) { *to = w.parse::<u32>().unwrap_or(0).min(100) }
        b
    }
    pub fn save(&self) -> String {
        self.0.map(|v| v.to_string()).join(" ")
    }
    pub fn done(&self, n: usize) -> bool {
        self.0[n] >= PASS
    }
    /// Zlecenia przychodza po kolei.
    pub fn open(&self, n: usize) -> bool {
        n == 0 || self.done(n - 1)
    }
    pub fn count(&self) -> usize {
        (0..ORDERS.len()).filter(|&n| self.done(n)).count()
    }
    pub fn bonus(&self, n: usize) -> f64 {
        if n == 0 { 0.0 } else { BONUS * self.0[n - 1].saturating_sub(PASS) as f64 }
    }
    pub fn budget(&self, n: usize) -> f64 {
        ORDERS[n].budget + self.bonus(n)
    }
}

/// Cena elementu [mln zl]: zabezpieczenia tak jak w probach awarii, reszta wedlug wielkosci.
pub fn worth(plan: &Plan, i: &Item) -> f64 {
    let std = i.kind.size();
    let (w, h) = ((i.size[0] / std[0]) as f64, (i.size[1] / std[1]) as f64);
    let own = match i.kind {
        Kind::Core => 700.0 * w * w * h,
        Kind::Vessel => 450.0 * w * w * h,
        Kind::Containment => 400.0 * w * w * h,
        Kind::Turbine => 450.0 * w * h,
        // Generator musi przyjac moc turbiny, wiec placi sie za nia, a nie za rysunek.
        Kind::Generator => plan.first(Kind::Turbine).map_or(100.0, |t| 100.0 * (t.size[0] * t.size[1] / (180.0 * 110.0)) as f64),
        Kind::Condenser | Kind::Exchanger => 150.0 * w * h,
        Kind::Tower => 220.0 * w * w * h.sqrt(),
        Kind::Sea => 100.0 * w * h,
        Kind::Boiler | Kind::Pressurizer => 200.0 * w * w * h,
        Kind::Pump => 40.0 * i.power as f64,
        Kind::Valve => 5.0,
        Kind::Relief => 15.0,
        Kind::Lid => 40.0 * w * h,
        _ => 0.0,
    };
    own + plan.price(i)
}
/// Cena takiego elementu, jaki daje lista: zwyklej wielkosci i nisko nad ziemia.
pub fn fresh(k: Kind) -> f64 {
    let mut p = Plan { unit: 20.0, ..Default::default() };
    p.add(k, [0.0; 2]);
    cost(&p)
}
pub fn cost(plan: &Plan) -> f64 {
    plan.items.iter().map(|i| worth(plan, i)).sum()
}

/// Cennik od najdrozszego: rodzaj, ile sztuk i ile kosztuja razem.
pub fn prices(plan: &Plan) -> Vec<(Kind, usize, f64)> {
    let mut all: Vec<(Kind, usize, f64)> = vec![];
    for i in &plan.items {
        let v = worth(plan, i);
        match all.iter_mut().find(|a| a.0 == i.kind) {
            Some(a) => (a.1, a.2) = (a.1 + 1, a.2 + v),
            None => all.push((i.kind, 1, v)),
        }
    }
    all.retain(|a| a.2 > 0.0);
    all.sort_by(|a, b| b.2.total_cmp(&a.2));
    all
}
/// Tyle razy wieksze niz w gotowcu, liczac na moc rdzenia, moga byc zbiornik i obudowa, zanim gra to wypomni.
const ROOMY: f32 = 1.8;
/// Za co miasto placi bez potrzeby. Wielkosc obudowy w modelu nic nie zmienia, a zbiornika tylko zapas wody.
pub fn waste(plan: &Plan) -> Vec<&'static str> {
    let model = Plan::preset(Fuel::Bwr);
    let ratio = |k: Kind| plan.first(k).zip(model.first(k)).map_or(0.0, |(i, was)| (i.size[0] / was.size[0]).powi(2) * i.size[1] / was.size[1]);
    let over = |k: Kind| ratio(k) > ROOMY * ratio(Kind::Core) && ratio(Kind::Core) > 0.0;
    [
        (Kind::Vessel, "Zbiornik jest o wiele za duży na ten rdzeń. Węższy kosztuje mniej, ale ma też mniej wody na czas awarii."),
        (Kind::Containment, "Obudowa jest o wiele za duża na ten rdzeń. Wystarczy, że obejmie cały zbiornik."),
    ].into_iter().filter(|w| over(w.0)).map(|w| w.1).collect()
}

/// Projekt, od ktorego zaczyna sie zlecenie.
pub fn begin(n: usize) -> Plan {
    Plan { name: ORDERS[n].name.split(':').next().unwrap_or("").into(), ..Plan::preset(Fuel::Bwr) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trial::Trial;

    /// Tak projektuje rozsadny gracz: rdzen i to, co odbiera cieplo, dobrane do mocy, a do tego potrzebne zabezpieczenia.
    pub fn solved(n: usize) -> Plan {
        let mut p = begin(n);
        let want = ORDERS[n].mw as f32 * 1.02 / 1385.0;
        // Najmniejszy wystarczajacy rdzen z siatki co pol metra; `r` to jego moc wzgledem gotowca.
        let sizes = (4..=14).flat_map(|w| (4..=9).map(move |h| [w as f32 * 10.0, h as f32 * 10.0]));
        let power = |c: [f32; 2]| (c[0] / 90.0).powi(2) * c[1] / 80.0;
        let core = sizes.filter(|&c| power(c) >= want).min_by(|&a, &b| power(a).total_cmp(&power(b))).unwrap();
        let r = power(core);
        let up = |v: f32| (v / 10.0 - 0.01).ceil() * 10.0;
        for i in &mut p.items {
            let new = match i.kind {
                Kind::Core => core,
                // Mala turbina jest tez nizsza, bo krotkiej nie da sie juz skrocic.
                Kind::Turbine if r < 1.0 => [up(180.0 * r.sqrt()), up(110.0 * r.sqrt())],
                Kind::Turbine => [up(180.0 * r), 110.0],
                Kind::Condenser => [240.0, up(160.0 * r)],
                Kind::Tower => [up(230.0 * r.sqrt()), 440.0],
                Kind::Diesel => [up(100.0 * r.max(1.0).sqrt()), 70.0],
                _ => i.size,
            };
            match i.kind {
                Kind::Core => i.at = [i.at[0] - (new[0] - i.size[0]) / 2.0, i.at[1] - (new[1] - i.size[1])],
                // Wal konczy sie tam, gdzie przedtem, czyli przy generatorze.
                Kind::Turbine => i.at = [i.at[0] - (new[0] - i.size[0]), i.at[1] - (new[1] - i.size[1]) / 2.0],
                _ => {}
            }
            i.size = new;
            if i.kind == Kind::Pump { i.power = r.max(0.8) }
        }
        if n > 0 { p.equip(Kind::Injection, 0.0); }
        if n == 2 {
            p.equip(Kind::Filter, 0.0);
            let foot = p.extent()[3];
            let d = p.first(Kind::Diesel).unwrap().id;
            p.item_mut(d).unwrap().at[1] = foot - 230.0;
        }
        p
    }
    fn judge(n: usize, p: &Plan) -> Vec<(Case, crate::trial::Outcome)> {
        let c = p.check();
        assert!(c.ready(), "{:?}", c.notes);
        std::thread::scope(|s| {
            let all: Vec<_> = Trial::some(&c, ORDERS[n].cases, ORDERS[n].mw).into_iter().map(|mut t| s.spawn(move || { while t.done.is_none() { t.go(60.0) } (t.case, t.done.unwrap()) })).collect();
            all.into_iter().map(|t| t.join().unwrap()).collect()
        })
    }

    #[test]
    fn kazde_zlecenie_da_sie_wykonac_w_budzecie() {
        let all: Vec<_> = std::thread::scope(|s| (0..ORDERS.len()).map(|n| s.spawn(move || { let p = solved(n); let r = judge(n, &p); (n, p, r) })).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap()).collect());
        for (n, p, r) in &all {
            let (n, paid) = (*n, cost(p));
            println!("{}: {paid:.0} z {:.0}, {r:?} {:?}", ORDERS[n].name, ORDERS[n].budget, p.check().notes.iter().filter(|n| n.0 != crate::plan::Level::Good).collect::<Vec<_>>());
            assert!(r.iter().all(|o| o.1.good), "{n}: {r:?}");
        }
        for (n, p, _) in &all {
            let (n, paid) = (*n, cost(p));
            // Ma byc ciasno, ale nie na styk.
            assert!((0.85..0.98).contains(&(paid / ORDERS[n].budget)), "{n}: {paid}");
        }
    }
    /// Sam gotowiec nie wykonuje zadnego zlecenia: za drogi, za slaby albo oblewa proby.
    #[test]
    fn gotowiec_nie_wystarcza() {
        for n in 0..ORDERS.len() {
            let p = begin(n);
            assert!(cost(&p) > ORDERS[n].budget || judge(n, &p).iter().any(|o| !o.1.good), "{n}");
        }
    }
    #[test]
    fn cennik_zgadza_sie_z_suma() {
        for p in [begin(0), solved(0), solved(2)] {
            let l = prices(&p);
            assert!((l.iter().map(|a| a.2).sum::<f64>() - cost(&p)).abs() < 1.0e-6 && l.windows(2).all(|w| w[0].2 >= w[1].2), "{l:?}");
            assert_eq!(l.iter().find(|a| a.0 == Kind::Pump).unwrap().1, 2);
        }
        assert!(waste(&begin(0)).is_empty() && waste(&solved(1)).is_empty() && waste(&solved(2)).is_empty());
    }
    /// Po zmniejszeniu rdzenia gra wypomina zbiornik i obudowe, i ma racje: mniejsze sa o wiele tansze, a miasto je przyjmuje.
    #[test]
    fn uwaga_o_zbiorniku_mowi_prawde() {
        let mut p = solved(0);
        assert_eq!(waste(&p).len(), 2);
        let was = cost(&p);
        for (k, w, h) in [(Kind::Vessel, 110.0, 380.0), (Kind::Containment, 200.0, 560.0)] {
            let id = p.first(k).unwrap().id;
            let i = p.item_mut(id).unwrap();
            i.at = [i.at[0] + (i.size[0] - w) / 2.0, i.at[1] + i.size[1] - h];
            i.size = [w, h];
        }
        assert!(waste(&p).is_empty() && cost(&p) < was - 500.0, "{was} {}", cost(&p));
        assert!(judge(0, &p).iter().all(|o| o.1.good));
        // Mniej wody naprawde skraca czas: ta sama usterka, ktorej w tym zleceniu miasto nie sprawdza.
        let last = |p: &Plan| { let mut t = Trial::new(Case::Pumps, &p.check()).unwrap(); while t.done.is_none() { t.go(60.0) } t.done.unwrap() };
        assert!(last(&solved(0)).good && !last(&p).good);
    }
    /// Nazwa projektu jest na gornym pasku, takze w lekcji.
    #[test]
    fn nazwa_projektu_ma_tlumaczenie() {
        for n in 0..ORDERS.len() {
            let name = begin(n).name;
            for t in [format!("{name} (lekcja)"), name] { assert!(crate::tr::table().contains_key(&t), "{t}") }
        }
    }
    /// Malenka obudowa i zbiornik wezszy od rdzenia byly prawie za darmo.
    #[test]
    fn nie_da_sie_oszczedzic_na_niby() {
        let set = |k: Kind, size: [f32; 2]| { let mut p = solved(1); let id = p.first(k).unwrap().id; let i = p.item_mut(id).unwrap(); let c = i.center(); i.size = size; i.at = [c[0] - size[0] / 2.0, c[1] - size[1] / 2.0]; p };
        assert!(solved(1).check().spec.unwrap().contained);
        assert!(!set(Kind::Containment, [40.0, 40.0]).check().spec.unwrap().contained);
        assert!(!set(Kind::Vessel, [70.0, 420.0]).check().ready());
        assert_eq!(cost(&set(Kind::Generator, [40.0, 40.0])), cost(&solved(1)));
    }
    #[test]
    fn premia_i_kolejnosc() {
        let mut b = Book::default();
        assert!(b.open(0) && !b.open(1) && b.count() == 0);
        b.0[0] = 90;
        assert!(b.open(1) && !b.open(2) && b.bonus(1) == 150.0 && b.budget(1) == ORDERS[1].budget + 150.0);
        assert_eq!(Book::load(&b.save()), b);
        assert_eq!(Book::load("smieci 500"), Book([0, 100, 0]));
    }
}
