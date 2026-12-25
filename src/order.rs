//! Zlecenia: miasto zamawia elektrownie o podanej mocy, gracz projektuje ja w budzecie, zdaje odbior i dyzur.
//! Ceny i budzety sa przyjete dla gry. Porazka nic nie kosztuje.

use crate::plan::{Fuel, Item, Kind, Plan, Role};
use crate::trial::Case;

pub struct Order {
    pub name: &'static str,
    pub about: &'static str,
    /// Reaktor, ktory miasto zamawia; gracz dostaje jego gotowca.
    pub fuel: Fuel,
    /// Miejsce wyniku w pliku i numer pliku z rysunkiem, liczac od zera. Nie zmienia sie, gdy miedzy zlecenia wchodzi nowe.
    pub slot: usize,
    /// Tyle pradu ma dawac przy pelnej mocy [MW].
    pub mw: f64,
    /// Ile wolno wydac na cala elektrownie [mln zl].
    pub budget: f64,
    /// Proby na odbiorze. Pierwsza to zawsze praca pelna moca.
    pub cases: &'static [Case],
}

/// Zlecenia z lekcji.
pub const TOWN: usize = 0;
pub const CITY: usize = 2;
/// Od najmniejszej mocy.
pub const ORDERS: [Order; 5] = [
    Order {
        name: "Miasteczko: 450 MW",
        about: "Małe miasto, mały budżet. Zmniejsz gotowy BWR, aż zmieści się w cenie.",
        fuel: Fuel::Bwr,
        slot: 0,
        mw: 450.0,
        budget: 1900.0,
        cases: &[Case::Full, Case::Grid],
    },
    Order {
        name: "Nadmorskie miasto: 950 MW",
        about: "PWR nad samym morzem. Musi przetrwać trzęsienie ziemi i falę.",
        fuel: Fuel::Pwr,
        slot: 3,
        mw: 950.0,
        budget: 2450.0,
        cases: &[Case::Full, Case::Grid, Case::Wave, Case::Break],
    },
    Order {
        name: "Wojewódzkie miasto: 1350 MW",
        about: "Zwykły duży BWR, ale odbiór jest surowszy: sama moc nie wystarczy.",
        fuel: Fuel::Bwr,
        slot: 1,
        mw: 1350.0,
        budget: 2950.0,
        cases: &[Case::Full, Case::Grid, Case::Break, Case::Pumps],
    },
    Order {
        name: "Okręg hutniczy: 1600 MW",
        about: "PWR tak duży jak największe prawdziwe bloki. Musi przetrwać każdą próbę.",
        fuel: Fuel::Pwr,
        slot: 4,
        mw: 1600.0,
        budget: 3750.0,
        cases: &[Case::Full, Case::Grid, Case::Wave, Case::Break, Case::Pumps, Case::Worst],
    },
    Order {
        name: "Stolica: 2000 MW",
        about: "BWR większy niż jakikolwiek prawdziwy reaktor. Musi przetrwać każdą próbę.",
        fuel: Fuel::Bwr,
        slot: 2,
        mw: 2000.0,
        budget: 3900.0,
        cases: &[Case::Full, Case::Grid, Case::Wave, Case::Break, Case::Pumps, Case::Worst],
    },
];
/// Od tylu punktow z dyzuru zlecenie jest wykonane.
pub const PASS: u32 = 60;
/// Premia do nastepnego budzetu za kazdy punkt ponad zaliczenie [mln zl].
const BONUS: f64 = 5.0;

/// Najlepsze wyniki dyzurow, po jednym na zlecenie i w tej samej kolejnosci; zero to jeszcze niewykonane.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Book(pub [u32; ORDERS.len()]);

impl Book {
    pub fn load(text: &str) -> Book {
        let all: Vec<u32> = text.split_whitespace().map(|w| w.parse::<u32>().unwrap_or(0).min(100)).collect();
        Book(std::array::from_fn(|n| all.get(ORDERS[n].slot).copied().unwrap_or(0)))
    }
    pub fn save(&self) -> String {
        let mut all = [0; ORDERS.len()];
        for (o, v) in ORDERS.iter().zip(self.0) { all[o.slot] = v }
        all.map(|v| v.to_string()).join(" ")
    }
    pub fn done(&self, n: usize) -> bool {
        self.0[n] >= PASS
    }
    /// Po ktorym zleceniu przychodzi to: poprzednim na ten sam reaktor, a pierwszy PWR po zleceniu, ktore stoi przed nim.
    pub fn before(n: usize) -> Option<usize> {
        (0..n).rev().find(|&m| ORDERS[m].fuel == ORDERS[n].fuel).or(n.checked_sub(1))
    }
    pub fn open(&self, n: usize) -> bool {
        self.done(n) || Book::before(n).is_none_or(|m| self.done(m))
    }
    pub fn count(&self) -> usize {
        (0..ORDERS.len()).filter(|&n| self.done(n)).count()
    }
    pub fn bonus(&self, n: usize) -> f64 {
        Book::before(n).map_or(0.0, |m| BONUS * self.0[m].saturating_sub(PASS) as f64)
    }
    pub fn budget(&self, n: usize) -> f64 {
        ORDERS[n].budget + self.bonus(n)
    }
}

/// Cena elementu [mln zl]: zabezpieczenia tak jak w probach awarii, reszta wedlug wielkosci.
pub fn worth(plan: &Plan, i: &Item) -> f64 {
    let std = i.kind.size();
    let (w, h) = ((i.size[0] / std[0]) as f64, (i.size[1] / std[1]) as f64);
    // Rdzen i maszyny tej samej wielkosci na rysunku maja w PWR mniejsza moc, a placi sie za moc.
    let double = plan.first(Kind::Boiler).is_some();
    let g = plan.first(Kind::Core).filter(|_| double).map_or(1.0, |c| c.fuel.spec().rated / 3926.0);
    let own = match i.kind {
        Kind::Core => 700.0 * w * w * h * g,
        Kind::Vessel => 450.0 * w * w * h,
        // Obudowa PWR jest wieksza, ale prosta, wiec metr szescienny kosztuje mniej.
        Kind::Containment => (if double { 170.0 } else { 400.0 }) * w * w * h,
        Kind::Turbine => 450.0 * w * h * g,
        // Generator musi przyjac moc turbiny, wiec placi sie za nia, a nie za rysunek.
        Kind::Generator => plan.first(Kind::Turbine).map_or(100.0, |t| 100.0 * g * (t.size[0] * t.size[1] / (180.0 * 110.0)) as f64),
        Kind::Condenser | Kind::Exchanger => 150.0 * w * h * g,
        Kind::Tower => 220.0 * w * w * h.sqrt() * g,
        Kind::Sea => 100.0 * w * h,
        Kind::Boiler => 200.0 * w * w * h,
        Kind::Pressurizer => 40.0 * w * w * h,
        // Pompa obiegowa pcha dziesiec razy wiecej wody niz zasilajaca i to pod cisnieniem 150 barow.
        Kind::Pump => (if double && plan.chains().iter().any(|c| matches!(c.role, Role::HotLeg | Role::ColdLeg) && c.gear.iter().any(|x| x.0 == i.id)) { 60.0 } else { 40.0 * g }) * i.power as f64,
        Kind::Valve => 5.0,
        Kind::Relief => 15.0,
        Kind::Lid => 40.0 * w * h,
        _ => 0.0,
    };
    own + plan.price(i)
}
/// Cena takiego elementu, jaki daje lista: zwyklej wielkosci i nisko nad ziemia.
pub fn fresh(k: Kind, f: Fuel) -> f64 {
    let mut p = Plan { unit: 20.0, ..Default::default() };
    p.add(k, [0.0; 2]);
    cost(&p) * if k == Kind::Core { f.spec().rated / 3926.0 } else { 1.0 }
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
/// Za co miasto placi bez potrzeby. Mniejszy zbiornik to mniej wody, a mniejsza obudowa to wyzsze cisnienie; przed za mala ostrzega Sprawdzenie projektu.
pub fn waste(plan: &Plan) -> Vec<&'static str> {
    let model = Plan::preset(plan.first(Kind::Core).map_or(Fuel::Bwr, |c| c.fuel));
    let ratio = |k: Kind| plan.first(k).zip(model.first(k)).map_or(0.0, |(i, was)| (i.size[0] / was.size[0]).powi(2) * i.size[1] / was.size[1]);
    let over = |k: Kind| ratio(k) > ROOMY * ratio(Kind::Core) && ratio(Kind::Core) > 0.0;
    [
        (Kind::Vessel, "Zbiornik jest o wiele za duży na ten rdzeń. Węższy kosztuje mniej, ale ma też mniej wody na czas awarii."),
        (Kind::Containment, "Obudowa jest o wiele za duża na ten rdzeń. Możesz ją zmniejszać, dopóki Sprawdzenie projektu nie ostrzega."),
    ].into_iter().filter(|w| over(w.0)).map(|w| w.1).collect()
}

/// Projekt, od ktorego zaczyna sie zlecenie.
pub fn begin(n: usize) -> Plan {
    Plan { name: ORDERS[n].name.split(':').next().unwrap_or("").into(), ..Plan::preset(ORDERS[n].fuel) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trial::Trial;

    /// Tak projektuje rozsadny gracz: rdzen i to, co odbiera cieplo, dobrane do mocy, a do tego potrzebne zabezpieczenia.
    pub fn solved(n: usize) -> Plan {
        let mut p = begin(n);
        let pwr = ORDERS[n].fuel == Fuel::Pwr;
        let want = ORDERS[n].mw as f32 * 1.013 / if pwr { 963.0 } else { 1385.0 };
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
                Kind::Diesel => [up(100.0 * (r * if pwr { 0.706 } else { 1.0 }).max(1.0).sqrt()), 70.0],
                Kind::Boiler | Kind::Pressurizer => [up(i.size[0] * r.sqrt()), i.size[1]],
                _ => i.size,
            };
            match i.kind {
                Kind::Boiler | Kind::Pressurizer => i.at[0] -= (new[0] - i.size[0]) / 2.0,
                Kind::Core => i.at = [i.at[0] - (new[0] - i.size[0]) / 2.0, i.at[1] - (new[1] - i.size[1])],
                // Dno zostaje, bo pompa zasilajaca musi stac ponizej lustra wody.
                Kind::Condenser => i.at[1] -= new[1] - i.size[1],
                // Wal konczy sie tam, gdzie przedtem, czyli przy generatorze.
                Kind::Turbine => i.at = [i.at[0] - (new[0] - i.size[0]), i.at[1] - (new[1] - i.size[1]) / 2.0],
                _ => {}
            }
            i.size = new;
            if i.kind == Kind::Pump { i.power = r.max(0.8) }
        }
        let asks = |c: Case| ORDERS[n].cases.contains(&c);
        if asks(Case::Pumps) { p.equip(Kind::Injection, 0.0); }
        if asks(Case::Worst) && !pwr { p.equip(Kind::Filter, 0.0); }
        if asks(Case::Wave) {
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
    /// Dyzur na wlasnym PWR da sie zaliczyc z kazda usterka, a kto jej nie znajdzie, dostaje wyraznie mniej.
    #[test]
    fn dyzur_na_pwr_jest_uczciwy() {
        use crate::shift::{Place, Shift};
        let play = |n: usize, fault: Place, find: bool| {
            let mut p = solved(n).check().plant().unwrap();
            let mut s = Shift::new(7, ORDERS[n].mw);
            (s.fault, s.from) = (fault, 4.0 * 3600.0);
            p.run(1.0);
            p.target = (s.full / p.electric).min(1.0);
            p.time = 0.0;
            while !s.done && s.wreck.is_none() {
                if p.scram.is_none() && (p.time * 100.0).round() as u64 % 6000 == 0 { p.target = (p.target + 0.5 * (s.demand(p.time) - p.electric) / s.full).clamp(0.05, 1.0) }
                if find && p.time > s.from + 3600.0 && s.fixed.is_none() { s.send(fault, p.time) }
                p.step();
                s.step(&mut p, 0.01);
            }
            println!("{n} {fault:?} {find}: {} pkt {:?} {:?} {:?}", s.score(), s.lines(), s.wreck, p.events);
            s.score()
        };
        // Jeden dyzur to kilkadziesiat sekund liczenia, wiec kazda usterka jest tylko w jednym zleceniu.
        for some in [&[(1, Place::Bypass), (3, Place::Gauge)][..], &[(3, Place::Cooling)]] {
            std::thread::scope(|t| for &(n, f) in some { t.spawn(move || {
                let (good, bad) = std::thread::scope(|t| { let good = t.spawn(|| play(n, f, true)); let bad = play(n, f, false); (good.join().unwrap(), bad) });
                assert!(good >= 85 && bad + 14 < good, "{n} {f:?} {good} {bad}");
            }); });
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
        for p in [begin(0), solved(0), solved(4), begin(1), solved(3)] {
            let l = prices(&p);
            assert!((l.iter().map(|a| a.2).sum::<f64>() - cost(&p)).abs() < 1.0e-6 && l.windows(2).all(|w| w[0].2 >= w[1].2), "{l:?}");
            assert_eq!(l.iter().find(|a| a.0 == Kind::Pump).unwrap().1, p.items.iter().filter(|i| i.kind == Kind::Pump).count());
        }
        assert!(waste(&begin(0)).is_empty() && (1..ORDERS.len()).all(|n| waste(&solved(n)).is_empty()));
    }
    /// Po zmniejszeniu rdzenia gra wypomina zbiornik i obudowe, i ma racje: mniejsze sa o wiele tansze, a miasto je przyjmuje.
    #[test]
    fn uwaga_o_zbiorniku_mowi_prawde() {
        let mut p = solved(0);
        assert_eq!(waste(&p).len(), 2);
        let was = cost(&p);
        for (k, w, h) in [(Kind::Vessel, 110.0, 380.0), (Kind::Containment, 210.0, 560.0)] {
            let id = p.first(k).unwrap().id;
            let i = p.item_mut(id).unwrap();
            i.at = [i.at[0] + (i.size[0] - w) / 2.0, i.at[1] + i.size[1] - h];
            i.size = [w, h];
        }
        assert!(waste(&p).is_empty() && cost(&p) < was - 500.0, "{was} {}", cost(&p));
        assert!(!p.check().spec.unwrap().cramped());
        assert!(judge(0, &p).iter().all(|o| o.1.good));
        // Mniej wody naprawde skraca czas: ta sama usterka, ktorej w tym zleceniu miasto nie sprawdza.
        let last = |p: &Plan| { let mut t = Trial::new(Case::Pumps, &p.check()).unwrap(); while t.done.is_none() { t.go(60.0) } t.done.unwrap() };
        assert!(last(&solved(0)).good && !last(&p).good);
    }
    /// Rada o za duzej obudowie nie prowadzi do za malej, a na najciasniejszej dozwolonej oszczedza sie najwyzej ok. polowe jej ceny.
    #[test]
    fn obudowa_ma_swoja_granice() {
        for n in 0..ORDERS.len() {
            let mut p = begin(n);
            let id = p.first(Kind::Containment).unwrap().id;
            let (full, mut last) = (worth(&p, p.item(id).unwrap()), 0.0);
            assert!(!p.check().spec.unwrap().cramped());
            while !p.check().spec.unwrap().cramped() {
                last = worth(&p, p.item(id).unwrap());
                let i = p.item_mut(id).unwrap();
                i.at[0] += 5.0;
                i.size[0] -= 10.0;
                assert!(waste(&p).is_empty());
            }
            assert!(last > 0.45 * full, "{n}: {last} z {full}");
        }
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
        let set = |k: Kind, size: [f32; 2]| { let mut p = solved(CITY); let id = p.first(k).unwrap().id; let i = p.item_mut(id).unwrap(); let c = i.center(); i.size = size; i.at = [c[0] - size[0] / 2.0, c[1] - size[1] / 2.0]; p };
        assert!(solved(CITY).check().spec.unwrap().contained);
        assert!(!set(Kind::Containment, [40.0, 40.0]).check().spec.unwrap().contained);
        assert!(!set(Kind::Vessel, [70.0, 420.0]).check().ready());
        assert_eq!(cost(&set(Kind::Generator, [40.0, 40.0])), cost(&solved(CITY)));
    }
    #[test]
    fn premia_i_kolejnosc() {
        assert!(ORDERS.windows(2).all(|w| w[0].mw < w[1].mw && w[0].budget < w[1].budget));
        assert!(ORDERS[TOWN].slot == 0 && ORDERS[CITY].slot == 1);
        // Kazde zlecenie ma wlasne miejsce w pliku.
        let mut slots = ORDERS.map(|o| o.slot);
        slots.sort();
        assert_eq!(slots, std::array::from_fn(|n| n));
        let mut b = Book::default();
        assert!(b.open(0) && (1..ORDERS.len()).all(|n| !b.open(n)) && b.count() == 0);
        // Miasteczko otwiera pierwszy PWR i nastepny BWR.
        b.0[0] = 90;
        assert!(b.open(1) && b.open(2) && !b.open(3) && !b.open(4));
        assert!(b.bonus(1) == 150.0 && b.budget(2) == ORDERS[2].budget + 150.0 && b.bonus(3) == 0.0);
        b.0[1] = 70;
        assert!(b.open(3) && !b.open(4) && b.bonus(3) == 50.0);
        assert_eq!(Book::load(&b.save()), b);
        assert_eq!(Book::load("smieci 500"), Book([0, 0, 100, 0, 0]));
    }
    /// Zapis z czasow, gdy zlecenia byly trzy: 450, 1350 i 2000 MW.
    #[test]
    fn stary_zapis_zostaje() {
        let mw = |n: usize| ORDERS[n].mw;
        for (text, done, open) in [
            ("0 0 0", vec![], vec![450.0]),
            ("59 0 0", vec![], vec![450.0]),
            ("72 0 0", vec![450.0], vec![450.0, 950.0, 1350.0]),
            ("90 61 0", vec![450.0, 1350.0], vec![450.0, 950.0, 1350.0, 2000.0]),
            ("90 80 60", vec![450.0, 1350.0, 2000.0], vec![450.0, 950.0, 1350.0, 2000.0]),
        ] {
            let b = Book::load(text);
            let list = |f: &dyn Fn(usize) -> bool| (0..ORDERS.len()).filter(|&n| f(n)).map(mw).collect::<Vec<_>>();
            assert_eq!((list(&|n| b.done(n)), list(&|n| b.open(n))), (done, open), "{text}");
            assert!(b.save().starts_with(text), "stara gra tez go przeczyta: {}", b.save());
        }
        let b = Book::load("90 80 60");
        assert!(b.budget(2) == 2950.0 + 150.0 && b.budget(4) == 3900.0 + 100.0);
    }
}
