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
    /// Ile blokow razem daje te moc i miesci sie w tej cenie: jeden albo dwa. Kazdy to osobny projekt.
    pub blocks: usize,
    /// Proby na odbiorze. Pierwsza to zawsze praca pelna moca.
    pub cases: &'static [Case],
}

/// Od takiej mocy zlecenia [MW] na dyzurze zdarzaja sie nagle awarie.
pub const RISKY: f64 = 950.0;
/// Taka czesc zamowionej mocy musi dac kazdy z dwoch blokow. Inaczej drugi moglby byc atrapa, ktora przy usterce wystarczy zatrzymac.
const SHARE: f64 = 0.4;

impl Order {
    /// Tyle pradu ma utrzymac na odbiorze kazdy blok [MW].
    pub fn floor(&self) -> f64 {
        if self.blocks > 1 { SHARE * self.mw } else { self.mw }
    }
    /// Zadanie dodatkowe: stoi na koncu listy i nie jest potrzebne, zeby wykonac wszystkie zlecenia.
    pub fn extra(&self) -> bool {
        self.blocks > 1
    }
}

/// Zlecenia z lekcji. Pierwsze otwiera wszystkie reaktory.
pub const TOWN: usize = 1;
pub const CITY: usize = 4;
/// Dwa bloki.
pub const METRO: usize = 7;
/// Od najmniejszej mocy.
pub const ORDERS: [Order; 8] = [
    Order {
        name: "Wyspa: 150 MW",
        about: "HTR z kulami. Gdy ucieknie hel i zgaśnie prąd, ma ostygnąć sam.",
        fuel: Fuel::Pebble,
        slot: 6,
        mw: 150.0,
        budget: 1090.0,
        blocks: 1,
        cases: &[Case::Full, Case::Wave, Case::Helium],
    },
    Order {
        name: "Miasteczko: 450 MW",
        about: "Małe miasto, mały budżet. Zmniejsz gotowy BWR, aż zmieści się w cenie.",
        fuel: Fuel::Bwr,
        slot: 0,
        mw: 450.0,
        budget: 1900.0,
        blocks: 1,
        cases: &[Case::Full, Case::Grid],
    },
    Order {
        name: "Kopalnia uranu: 650 MW",
        about: "CANDU na uranie prosto z kopalni. Ma zgasnąć nawet wtedy, gdy zatną się pręty.",
        fuel: Fuel::Heavy,
        slot: 5,
        mw: 650.0,
        budget: 2100.0,
        blocks: 1,
        cases: &[Case::Full, Case::Grid, Case::Pumps, Case::Jam],
    },
    Order {
        name: "Nadmorskie miasto: 950 MW",
        about: "PWR nad samym morzem. Musi przetrwać trzęsienie ziemi i falę.",
        fuel: Fuel::Pwr,
        slot: 3,
        mw: 950.0,
        budget: 2450.0,
        blocks: 1,
        cases: &[Case::Full, Case::Grid, Case::Wave, Case::Break],
    },
    Order {
        name: "Wojewódzkie miasto: 1350 MW",
        about: "Zwykły duży BWR, ale odbiór jest surowszy: sama moc nie wystarczy.",
        fuel: Fuel::Bwr,
        slot: 1,
        mw: 1350.0,
        budget: 2950.0,
        blocks: 1,
        cases: &[Case::Full, Case::Grid, Case::Break, Case::Pumps],
    },
    Order {
        name: "Okręg hutniczy: 1600 MW",
        about: "PWR tak duży jak największe prawdziwe bloki. Musi przetrwać każdą próbę.",
        fuel: Fuel::Pwr,
        slot: 4,
        mw: 1600.0,
        budget: 3750.0,
        blocks: 1,
        cases: &[Case::Full, Case::Grid, Case::Wave, Case::Break, Case::Pumps, Case::Worst],
    },
    Order {
        name: "Stolica: 2000 MW",
        about: "BWR większy niż jakikolwiek prawdziwy reaktor. Musi przetrwać każdą próbę.",
        fuel: Fuel::Bwr,
        slot: 2,
        mw: 2000.0,
        budget: 3900.0,
        blocks: 1,
        cases: &[Case::Full, Case::Grid, Case::Wave, Case::Break, Case::Pumps, Case::Worst],
    },
    Order {
        name: "Aglomeracja: 3000 MW",
        about: "Dwa BWR dla jednego miasta. Gdy jeden stoi, prąd daje drugi.",
        fuel: Fuel::Bwr,
        slot: 7,
        mw: 3000.0,
        budget: 6300.0,
        blocks: 2,
        cases: &[Case::Full, Case::Grid, Case::Break, Case::Pumps],
    },
];
/// Od tylu punktow z dyzuru zlecenie jest wykonane.
pub const PASS: u32 = 60;
/// Premia do nastepnego budzetu za kazdy punkt ponad zaliczenie [mln zl].
const BONUS: f64 = 5.0;
/// Taka czesc pieniedzy oszczedzonych na zaliczonym projekcie przechodzi do nastepnego budzetu.
const SAVED: f64 = 0.3;
/// Najwyzej tyle [mln zl], zeby oszczednosc nie byla warta wiecej niz wzorowy dyzur.
const MOST: f64 = 150.0;

/// Najlepsze wyniki dyzurow i najnizsze ceny zaliczonych projektow [mln zl], po jednym na zlecenie i w tej samej kolejnosci;
/// zero to jeszcze niewykonane. Wynik i cena moga pochodzic z roznych dyzurow.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Book(pub [u32; ORDERS.len()], pub [u32; ORDERS.len()]);

impl Book {
    pub fn load(text: &str) -> Book {
        // Dawny zapis ma tylko pierwszy wiersz.
        let row = |k: usize, most: u32| {
            let all: Vec<u32> = text.lines().nth(k).unwrap_or("").split_whitespace().map(|w| w.parse::<u32>().unwrap_or(0).min(most)).collect();
            std::array::from_fn(|n| all.get(ORDERS[n].slot).copied().unwrap_or(0))
        };
        Book(row(0, 100), row(1, 99_999))
    }
    pub fn save(&self) -> String {
        let row = |of: [u32; ORDERS.len()]| {
            let mut all = [0; ORDERS.len()];
            for (o, v) in ORDERS.iter().zip(of) { all[o.slot] = v }
            all.map(|v| v.to_string()).join(" ")
        };
        if self.1 == [0; ORDERS.len()] { row(self.0) } else { format!("{}\n{}", row(self.0), row(self.1)) }
    }
    pub fn done(&self, n: usize) -> bool {
        self.0[n] >= PASS
    }
    /// Po ktorym zleceniu przychodzi to: poprzednim na ten sam reaktor, a pierwsze na inny reaktor po miasteczku.
    pub fn before(n: usize) -> Option<usize> {
        (0..n).rev().find(|&m| ORDERS[m].fuel == ORDERS[n].fuel).or((n != TOWN).then_some(TOWN))
    }
    pub fn open(&self, n: usize) -> bool {
        self.done(n) || Book::before(n).is_none_or(|m| self.done(m))
    }
    /// Ile zlecen jest wykonanych, bez dodatkowych.
    pub fn count(&self) -> usize {
        (0..ORDERS.len()).filter(|&n| !ORDERS[n].extra() && self.done(n)).count()
    }
    /// Czy wykonane sa wszystkie zlecenia, nie liczac dodatkowych.
    pub fn over(&self) -> bool {
        self.count() == ORDERS.iter().filter(|o| !o.extra()).count()
    }
    /// Zapisuje dyzur na projekcie za `price` [mln zl]. Mowi, czy cos sie poprawilo.
    pub fn enter(&mut self, n: usize, score: u32, price: f64) -> bool {
        let was = *self;
        self.0[n] = self.0[n].max(score);
        let price = price.ceil().max(1.0) as u32;
        if score >= PASS && (self.1[n] == 0 || price < self.1[n]) { self.1[n] = price }
        *self != was
    }
    pub fn bonus(&self, n: usize) -> f64 {
        Book::before(n).map_or(0.0, |m| BONUS * self.0[m].saturating_sub(PASS) as f64 + self.saved(m))
    }
    /// Ile z oszczednosci na tym zleceniu przechodzi dalej. Liczy sie wobec budzetu bez premii, zeby premia nie rosla sama z siebie.
    pub fn saved(&self, m: usize) -> f64 {
        if self.1[m] == 0 { 0.0 } else { (SAVED * (ORDERS[m].budget - self.1[m] as f64)).clamp(0.0, MOST).round() }
    }
    pub fn budget(&self, n: usize) -> f64 {
        ORDERS[n].budget + self.bonus(n)
    }
}

/// Stala oplata za kazda nastepna pompe w obiegu [mln zl].
const SPARE: f64 = 15.0;

/// Cena elementu [mln zl]: zabezpieczenia tak jak w probach awarii, reszta wedlug wielkosci.
pub fn worth(plan: &Plan, i: &Item) -> f64 {
    let std = i.kind.size();
    let (w, h) = ((i.size[0] / std[0]) as f64, (i.size[1] / std[1]) as f64);
    // Rdzen i maszyny tej samej wielkosci na rysunku maja w PWR mniejsza moc, a placi sie za moc.
    let double = plan.first(Kind::Boiler).is_some();
    let fuel = plan.first(Kind::Core).map_or(Fuel::Bwr, |c| c.fuel);
    let g = if double { fuel.spec().rated / 3926.0 } else { 1.0 };
    // Pompa i zawor wtrysku sa juz w jego cenie.
    if matches!(i.kind, Kind::Pump | Kind::Valve) && plan.kit(i.id) { return 0.0 }
    let own = match i.kind {
        Kind::Core => {
            // Placi sie za moc, a te rdzenie maja w gotowcu inne wymiary. Kule z paliwem sa cztery razy drozsze.
            let (full, dear) = match i.fuel { Fuel::Heavy => (3.549, 1.0), Fuel::Pebble => (2.173, 4.0), _ => (1.0, 1.0) };
            700.0 * w * w * h / full * dear * i.fuel.spec().rated / 3926.0
        }
        // W CANDU wiekszosc tej ceny to ciezka woda, a zbiornik z helem ma dwa razy nizsze cisnienie niz PWR.
        Kind::Vessel => (match fuel { Fuel::Heavy => 560.0, Fuel::Pebble => 250.0, _ => 450.0 }) * w * w * h,
        // Obudowa PWR jest wieksza, ale prosta, wiec metr szescienny kosztuje mniej.
        Kind::Containment => (if double { 170.0 } else { 400.0 }) * w * w * h,
        Kind::Turbine => 450.0 * w * h * g,
        // Generator musi przyjac moc turbiny, wiec placi sie za nia, a nie za rysunek.
        Kind::Generator => plan.first(Kind::Turbine).map_or(100.0, |t| 100.0 * g * (t.size[0] * t.size[1] / (180.0 * 110.0)) as f64),
        Kind::Condenser | Kind::Exchanger => 150.0 * w * h * g,
        Kind::Tower => 220.0 * w * w * h.sqrt() * g,
        Kind::Sea => 100.0 * w * h,
        Kind::Boiler => (if fuel == Fuel::Pebble { 100.0 } else { 200.0 }) * w * w * h,
        Kind::Pressurizer => 40.0 * w * w * h,
        // Pompa obiegowa pcha dziesiec razy wiecej wody niz zasilajaca i to pod cisnieniem 150 barow.
        Kind::Pump => (if double && plan.chains().iter().any(|c| matches!(c.role, Role::HotLeg | Role::ColdLeg) && c.gear.iter().any(|x| x.0 == i.id)) { 60.0 } else { 40.0 * g }) * i.power as f64,
        Kind::Valve => 5.0,
        Kind::Relief => 15.0,
        Kind::Lid => 40.0 * w * h,
        _ => 0.0,
    };
    // Kazda nastepna pompa w tym samym obiegu to osobny silnik, fundament i zasilanie.
    let extra = i.kind == Kind::Pump && {
        let all = plan.chains();
        let role = |id: u32| all.iter().find(|c| c.gear.iter().any(|x| x.0 == id)).map(|c| c.role).filter(|r| *r != Role::None);
        let mine = role(i.id);
        mine.is_some() && plan.items.iter().any(|o| o.kind == Kind::Pump && o.id < i.id && role(o.id) == mine)
    };
    own + plan.price(i) + if extra { SPARE } else { 0.0 }
}
/// Cena takiego elementu, jaki daje lista: zwyklej wielkosci i nisko nad ziemia.
pub fn fresh(k: Kind, f: Fuel) -> f64 {
    let mut p = Plan { unit: 20.0, ..Default::default() };
    let id = p.add(k, [0.0; 2]);
    if let Some(i) = p.item_mut(id) { i.fuel = f }
    cost(&p)
}
pub fn cost(plan: &Plan) -> f64 {
    plan.items.iter().map(|i| worth(plan, i)).sum()
}

/// Cennik od najdrozszego: rodzaj, ile sztuk i ile kosztuja razem.
pub fn prices(plan: &Plan) -> Vec<(Kind, usize, f64)> {
    let mut all: Vec<(Kind, usize, f64)> = vec![];
    // Pompa i zawor wtrysku sa w cenie zbiornika, wiec nie licza sie osobno.
    for i in plan.items.iter().filter(|i| !(i.kind.inline() && plan.kit(i.id))) {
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
        (Kind::Vessel, if plan.pebbles() { "Zbiornik jest o wiele za duży na to złoże. Mniejszy kosztuje mniej." } else { "Zbiornik jest o wiele za duży na ten rdzeń. Węższy kosztuje mniej, ale ma też mniej wody na czas awarii." }),
        (Kind::Containment, "Obudowa jest o wiele za duża na ten rdzeń. Możesz ją zmniejszać, dopóki Sprawdzenie projektu nie ostrzega."),
    ].into_iter().filter(|w| over(w.0)).map(|w| w.1).collect()
}

/// Projekt, od ktorego zaczyna sie zlecenie.
pub fn begin(n: usize) -> Plan {
    Plan { name: ORDERS[n].name.split(':').next().unwrap_or("").into(), ..Plan::preset(ORDERS[n].fuel) }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::auto::{defaults, Act, Rule, Sensor, When};
    use crate::trial::Trial;

    /// Tak projektuje rozsadny gracz: rdzen i to, co odbiera cieplo, dobrane do mocy, a do tego potrzebne zabezpieczenia.
    pub fn solved(n: usize) -> Plan {
        let o = &ORDERS[n];
        // Z dwoch jednakowych blokow kazdy daje polowe i troche zapasu na czas, gdy drugi stoi.
        let mw = if o.blocks == 2 { 0.51 * o.mw } else { o.mw };
        Plan { name: begin(n).name, ..sized(o.fuel, mw, o.cases) }
    }
    fn sized(fuel: Fuel, mw: f64, cases: &[Case]) -> Plan {
        let mut p = Plan::preset(fuel);
        let (pwr, htr) = (fuel == Fuel::Pwr, fuel == Fuel::Pebble);
        let was = p.first(Kind::Core).unwrap().size;
        let want = mw as f32 * 1.013 / match fuel { Fuel::Pwr => 963.0, Fuel::Pebble => 96.3, Fuel::Heavy => 686.0, _ => 1385.0 };
        // Najmniejszy wystarczajacy rdzen z siatki co pol metra; `r` to jego moc wzgledem gotowca. Zloze kul rosnie tylko w gore, a CANDU juz wystarcza.
        let sizes = (4..=14).flat_map(|w| (4..=40).map(move |h| [w as f32 * 10.0, h as f32 * 10.0])).filter(|c| if htr { c[0] == was[0] } else { c[1] <= 90.0 }).chain([was]);
        let power = |c: [f32; 2]| (c[0] / was[0]).powi(2) * c[1] / was[1];
        let core = sizes.filter(|&c| power(c) >= want).min_by(|&a, &b| power(a).total_cmp(&power(b))).unwrap();
        let r = power(core);
        let up = |v: f32| (v / 10.0 - 0.01).ceil() * 10.0;
        for i in &mut p.items {
            let new = match i.kind {
                Kind::Core => core,
                Kind::Vessel if htr => [i.size[0], i.size[1] + core[1] - was[1]],
                Kind::Vessel if fuel == Fuel::Heavy => [170.0; 2],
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
                Kind::Core | Kind::Vessel => i.at = [i.at[0] - (new[0] - i.size[0]) / 2.0, i.at[1] - (new[1] - i.size[1])],
                // Dno zostaje, bo pompa zasilajaca musi stac ponizej lustra wody.
                Kind::Condenser => i.at[1] -= new[1] - i.size[1],
                // Wal konczy sie tam, gdzie przedtem, czyli przy generatorze.
                Kind::Turbine => i.at = [i.at[0] - (new[0] - i.size[0]), i.at[1] - (new[1] - i.size[1]) / 2.0],
                _ => {}
            }
            i.size = new;
            if i.kind == Kind::Pump { i.power = r.max(0.8) }
        }
        let asks = |c: Case| cases.contains(&c) && !htr;
        if asks(Case::Jam) {
            let mut r = defaults(&fuel.spec());
            r.push(Rule { when: When::AfterScram, ..Rule::new(Sensor::Flux, true, 0.2, Act::Dump) });
            p.rules = Some((fuel, r));
        } else if asks(Case::Pumps) { p.equip(Kind::Injection, 0.0); }
        if asks(Case::Worst) && !pwr { p.equip(Kind::Filter, 0.0); }
        if asks(Case::Wave) {
            let foot = p.extent()[3];
            let d = p.first(Kind::Diesel).unwrap().id;
            p.item_mut(d).unwrap().at[1] = foot - 230.0;
        }
        p
    }
    /// Cena calego zlecenia, gdy oba bloki sa takie same.
    fn paid(n: usize, p: &Plan) -> f64 { ORDERS[n].blocks as f64 * cost(p) }
    fn judge(n: usize, p: &Plan) -> Vec<(Case, crate::trial::Outcome)> {
        let c = p.check();
        assert!(c.ready(), "{:?}", c.notes);
        std::thread::scope(|s| {
            let all: Vec<_> = Trial::some(&c, ORDERS[n].cases, ORDERS[n].mw / ORDERS[n].blocks as f64).into_iter().map(|mut t| s.spawn(move || { while t.done.is_none() { t.go(60.0) } (t.case, t.done.unwrap()) })).collect();
            all.into_iter().map(|t| t.join().unwrap()).collect()
        })
    }

    /// Dwa jednakowe bloki dla miasta. Gracz prowadzi prad za zapotrzebowaniem i po godzinie od usterki wysyla ekipe,
    /// a chory blok zatrzymuje od razu albo dopiero wtedy, gdy miasto chce mniej niz `below` pelnej mocy.
    fn pair_duty(base: &crate::plant::Plant, fault: crate::shift::Place, below: f64) -> crate::shift::Shift {
        let mut p = [base.clone(), base.clone()];
        for q in &mut p { q.run(1.0); q.time = 0.0 }
        let full = ORDERS[METRO].mw;
        let mut s = crate::shift::Shift::twins(7, full, [&base.spec, &base.spec]);
        (s.fault, s.from) = (fault, 3600.0);
        let sick = s.pair.as_ref().unwrap().sick;
        // Do osmej rano widac cala naprawe i powrot na pelna moc.
        while p[0].time < 14.0 * 3600.0 && s.wreck.is_none() {
            let (now, want) = (p[0].time, s.demand(p[0].time));
            if now.round() as u64 % 60 == 0 {
                let e = 0.5 * (want - p[0].electric - p[1].electric) / p[0].full;
                let known = s.mending().is_some();
                let [mut ill, mut well] = [p[sick].target, p[1 - sick].target];
                if known && want < below * full { (ill, well) = (0.05, well + e) }
                // Zdrowy blok daje tyle, ile moze, a chory reszte.
                else if known { (ill, well) = (ill + e, well + 0.1) }
                else { (ill, well) = (ill + 0.5 * e, well + 0.5 * e) }
                if s.fixed.is_some() { let m = 0.1 * (well - ill); (ill, well) = (ill + m, well - m) }
                (p[sick].target, p[1 - sick].target) = (ill.clamp(0.05, 1.0), well.clamp(0.05, 1.0));
            }
            if now > s.from + 3600.0 && s.fixed.is_none() { s.pair.as_mut().unwrap().here = sick; s.send(fault, now) }
            for q in &mut p { q.run(1.0) }
            let [x, y] = &mut p;
            s.both([x, y], 1.0);
        }
        // Reszta doby jest juz zwykla.
        for h in 14..24 { s.need += s.demand((h as f64 + 0.5) * 3600.0) }
        println!("{fault:?} ponizej {below}: {} pkt {:?} naprawa {:?} {:?}", s.score(), s.lines(), s.fixed.map(|t| t / 3600.0), p[sick].events);
        s
    }
    /// Kto poczeka z postojem, az miasto zechce mniej, dostaje duzo. Kto zatrzyma blok w szczycie albo wcale, nie zalicza.
    #[test]
    fn dwa_bloki_wymagaja_decyzji() {
        use crate::shift::Place;
        let base = &solved(METRO).check().plant().unwrap();
        std::thread::scope(|t| {
            for f in [Place::Gauge, Place::Bypass, Place::Cooling] {
                t.spawn(move || { let s = pair_duty(base, f, 0.8); assert!(s.score() >= 80 && s.scrams == 0 && s.fixed.is_some(), "{f:?} {}", s.score()) });
            }
            t.spawn(|| { let s = pair_duty(base, Place::Bypass, 2.0); assert!(s.fixed.is_some() && s.score() < PASS, "od razu: {}", s.score()) });
            t.spawn(|| { let s = pair_duty(base, Place::Bypass, 0.0); assert!(s.fixed.is_none() && s.score() < PASS, "wcale: {}", s.score()) });
        });
    }

    #[test]
    fn kazde_zlecenie_da_sie_wykonac_w_budzecie() {
        let all: Vec<_> = std::thread::scope(|s| (0..ORDERS.len()).map(|n| s.spawn(move || { let p = solved(n); let r = judge(n, &p); (n, p, r) })).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap()).collect());
        for (n, p, r) in &all {
            let (n, paid) = (*n, paid(*n, p));
            println!("{}: {paid:.0} z {:.0}, {r:?} {:?}", ORDERS[n].name, ORDERS[n].budget, p.check().notes.iter().filter(|n| n.0 != crate::plan::Level::Good).collect::<Vec<_>>());
            assert!(r.iter().all(|o| o.1.good), "{n}: {r:?}");
            assert!(!p.check().spec.unwrap().cramped(), "{n}: miasto nie przyjmie takiej obudowy");
        }
        for (n, p, _) in &all {
            let (n, paid) = (*n, paid(*n, p));
            // Ma byc ciasno, ale nie na styk.
            assert!((0.85..0.98).contains(&(paid / ORDERS[n].budget)), "{n}: {paid}");
        }
    }
    /// Wzorce z PWR, CANDU i HTR: kto w godzine znajdzie usterke, dostaje duzo, a kto jej nie szuka, nie zalicza.
    #[test]
    fn dyzur_ma_usterki_tego_reaktora() {
        use crate::shift::{Place, Shift};
        let play = |n: usize, fault: Place, find: bool| {
            let mut p = solved(n).check().plant().unwrap();
            let mut s = Shift::new(7, ORDERS[n].mw).fit(&p.spec);
            assert!(Place::faults(&p.spec).contains(&fault));
            (s.fault, s.from) = (fault, 3600.0);
            p.run(1.0);
            p.target = (s.full / p.electric).min(1.0);
            p.time = 0.0;
            // Pol doby wystarcza, zeby bylo widac skutki.
            while p.time < 12.0 * 3600.0 && s.wreck.is_none() {
                if p.scram.is_none() && (p.time * 100.0).round() as u64 % 6000 == 0 { p.target = (p.target + 0.5 * (s.demand(p.time) - p.electric) / s.full).clamp(0.05, 1.0) }
                if find && p.time > s.from + 3600.0 && s.fixed.is_none() { s.send(fault, p.time) }
                p.step();
                s.step(&mut p, 0.01);
            }
            println!("{n} {fault:?} {find}: {} pkt {:?} {:?} {:?}", s.score(), s.lines(), s.wreck, p.events);
            s.score()
        };
        for some in [[(3, Place::Tube), (3, Place::Spray)], [(3, Place::Acid), (2, Place::Bath)], [(0, Place::Helium), (0, Place::Blower)]] {
            std::thread::scope(|t| for (n, f) in some { t.spawn(move || {
                let (good, bad) = std::thread::scope(|t| { let good = t.spawn(|| play(n, f, true)); let bad = play(n, f, false); (good.join().unwrap(), bad) });
                assert!(good >= 90 && bad < PASS, "{n} {f:?} {good} {bad}");
            }); });
        }
    }
    /// Dmuchawa w HTR i prysznic w CANDU bez naprawy zabieraja tyle pradu, ze dyzuru nie zaliczylby nawet ktos,
    /// komu nie odjeto by punktow za nieznaleziona usterke: takze noca i wtedy, gdy zaczynaja sie najpozniej, jak moga.
    #[test]
    fn pozna_usterka_tez_szkodzi() {
        use crate::shift::{Place, Shift, DAY};
        std::thread::scope(|t| for (n, fault) in [(0, Place::Blower), (2, Place::Spray)] { for from in [7.6, 14.0] { t.spawn(move || {
            let mut p = solved(n).check().plant().unwrap();
            let mut s = Shift::new(7, ORDERS[n].mw).fit(&p.spec);
            (s.fault, s.from) = (fault, from * 3600.0);
            let need: f64 = (0..24).map(|h| s.demand((h as f64 + 0.5) * 3600.0)).sum();
            p.run(1.0);
            // Do usterki nic sie nie dzieje.
            p.time = s.from - 900.0;
            p.target = (s.demand(p.time) / p.electric).min(1.0);
            let harm = |s: &Shift| (200.0 * s.short / need).min(60.0) + 10.0 * s.scrams as f64;
            while p.time < DAY && harm(&s) <= (100 - PASS) as f64 {
                if p.scram.is_none() && (p.time * 100.0).round() as u64 % 6000 == 0 { p.target = (p.target + 0.5 * (s.demand(p.time) - p.electric) / s.full).clamp(0.05, 1.0) }
                p.step();
                s.step(&mut p, 0.01);
            }
            println!("{n} {fault:?} od {from}: szkoda {:.0} o {} {:?}", harm(&s), Shift::clock(p.time), p.events);
            assert!(harm(&s) > (100 - PASS) as f64, "{n} {fault:?} od {from}: {}", harm(&s));
        }); } });
    }
    /// Przewidywany prad to ten, ktory elektrownia naprawde utrzymuje, a winny jest ten element, ktory nie dorasta do rdzenia.
    #[test]
    fn przewidywany_prad_zgadza_sie_z_modelem() {
        use crate::plan::{Brake, Role};
        // Gotowiec z jednym elementem wyzszym albo nizszym; dno zostaje na miejscu, a turbina na wale.
        let tall = |f: Fuel, k: Kind, m: f32| {
            let mut p = Plan::preset(f);
            let id = p.first(k).unwrap().id;
            let i = p.item_mut(id).unwrap();
            i.at[1] += i.size[1] * (1.0 - m) * if k == Kind::Turbine { 0.5 } else { 1.0 };
            i.size[1] *= m;
            p
        };
        let pump = |f: Fuel, role: Role, m: f32| {
            let mut p = Plan::preset(f);
            let c = p.check();
            p.items.iter_mut().find(|i| i.kind == Kind::Pump && c.gear(i.id).0 == role).unwrap().power = m;
            p
        };
        let mut all: Vec<(String, Plan, Brake)> = (0..ORDERS.len()).flat_map(|n| [(format!("wzorzec {n}"), solved(n), Brake::Core), (format!("gotowiec {n}"), begin(n), Brake::Core)]).collect();
        for f in [Fuel::Bwr, Fuel::Pwr, Fuel::Heavy, Fuel::Pebble] {
            for (name, p, b) in [
                ("rdzen", tall(f, Kind::Core, 0.7), Brake::Core),
                ("turbina", tall(f, Kind::Turbine, 0.8), Brake::Turbine),
                ("turbina wylacza reaktor", tall(f, Kind::Turbine, 0.6), Brake::Turbine),
                ("duzy rdzen", tall(f, Kind::Core, 1.3), Brake::Turbine),
                ("skraplacz", tall(f, Kind::Condenser, 0.5), Brake::Condenser),
                ("pompa chlodzaca", pump(f, Role::Cold, 0.4), Brake::Cooling),
                ("pompa zasilajaca", pump(f, Role::Feed, 0.5), Brake::Feed),
            ] { all.push((format!("{f:?} {name}"), p, b)) }
        }
        let narrow = |f: Fuel| { let mut p = Plan::preset(f); let id = p.first(Kind::Tower).unwrap().id; let i = p.item_mut(id).unwrap(); i.size[0] *= 0.7; p };
        for f in [Fuel::Bwr, Fuel::Pwr] { all.push((format!("{f:?} chlodnia"), narrow(f), Brake::Tower)) }
        for f in [Fuel::Heavy, Fuel::Pebble] { all.push((format!("{f:?} pompa obiegowa"), pump(f, Role::ColdLeg, 0.4), Brake::Ring)) }
        all.push(("Pwr wytwornica".into(), tall(Fuel::Pwr, Kind::Boiler, 0.4), Brake::Boiler));
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|s| for _ in 0..8 { s.spawn(|| while let Some((name, p, brake)) = all.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let c = p.check();
            let o = c.output().unwrap_or_else(|| panic!("{name}: {:?}", c.notes));
            let mut t = Trial::some(&c, &[Case::Full], 0.0).pop().unwrap();
            while t.done.is_none() { t.go(60.0) }
            let mw = t.done.unwrap().mw;
            println!("{name}: przewidziane {:.1} z {:.1} przez {:?}, model {mw:.1} {:?}", o.mw, o.best, o.brake, t.plant.events);
            // Hel nagrzewa sie dluzej, niz trwa proba.
            let near = if p.pebbles() { 0.015 } else { 0.005 };
            assert!((o.mw - mw).abs() < near * o.best && o.brake == *brake, "{name}: {o:?}, a model {mw}");
        }); });
        // Slabe paliwo: liczba mowi tylko, ile pradu na pewno nie bedzie.
        let mut p = Plan::preset(Fuel::Bwr);
        let id = p.first(Kind::Core).unwrap().id;
        p.item_mut(id).unwrap().enrich = 2.0;
        let c = p.check();
        let mut t = Trial::some(&c, &[Case::Full], 0.0).pop().unwrap();
        while t.done.is_none() { t.go(60.0) }
        assert!(c.output().is_some_and(|o| o.brake == Brake::Fuel && t.done.unwrap().mw < 0.97 * o.mw), "{:?} {:?}", c.output(), t.done);
        // Bez generatora na wale pradu nie ma wcale.
        let mut p = Plan::preset(Fuel::Bwr);
        let id = p.first(Kind::Generator).unwrap().id;
        p.item_mut(id).unwrap().at[1] += 200.0;
        assert!(p.check().output().is_some_and(|o| o.mw == 0.0 && o.brake == Brake::Generator));
    }
    /// Powieksza element, a dno (przy turbinie wal) zostaje na miejscu.
    fn resize(p: &mut Plan, k: Kind, size: [f32; 2]) {
        let id = p.first(k).unwrap().id;
        let i = p.item_mut(id).unwrap();
        let more = [size[0] - i.size[0], size[1] - i.size[1]];
        match k {
            Kind::Turbine => i.at = [i.at[0] - more[0], i.at[1] - more[1] / 2.0],
            Kind::Condenser => i.at[1] -= more[1],
            Kind::Core | Kind::Vessel | Kind::Boiler => i.at = [i.at[0] - more[0] / 2.0, i.at[1] - more[1]],
            _ => {}
        }
        i.size = size;
    }
    fn power(p: &mut Plan, role: crate::plan::Role, more: impl Fn(f32) -> f32) {
        let c = p.check();
        let i = p.items.iter_mut().find(|i| i.kind == Kind::Pump && c.gear(i.id).0 == role).unwrap();
        i.power = more(i.power);
    }
    /// Wysokie zloze ze slaba dmuchawa i mala wytwornica przechodzi pierwsza godzine, a potem hel ma za duze cisnienie.
    /// Prognoza patrzy na wiele godzin, wiec nie obiecuje pradu, ktorego nie bedzie.
    #[test]
    fn prognoza_wysokiego_zloza_nie_obiecuje_za_duzo() {
        use crate::plan::{Brake, Role};
        std::thread::scope(|t| for (boiler, blower, stops) in [(130.0, 1.1, true), (140.0, 1.6, false), (150.0, 1.7, false)] { t.spawn(move || {
            let mut p = Plan::preset(Fuel::Pebble);
            let (v, c) = (p.first(Kind::Vessel).unwrap().size, p.first(Kind::Core).unwrap().size);
            resize(&mut p, Kind::Vessel, [v[0], v[1] + 360.0 - c[1]]);
            resize(&mut p, Kind::Core, [80.0, 360.0]);
            let b = p.first(Kind::Boiler).unwrap().size;
            resize(&mut p, Kind::Boiler, [boiler, b[1]]);
            resize(&mut p, Kind::Turbine, [300.0, 110.0]);
            resize(&mut p, Kind::Condenser, [240.0, 260.0]);
            resize(&mut p, Kind::Tower, [300.0, 440.0]);
            for (role, v) in [(Role::ColdLeg, blower), (Role::Feed, 1.5), (Role::Cold, 1.5)] { power(&mut p, role, |_| v) }
            let c = p.check();
            let at = std::time::Instant::now();
            let o = c.output().unwrap();
            let took = at.elapsed();
            let mut m = c.plant().unwrap();
            m.run(12.0 * 3600.0);
            println!("{boiler} {blower}: {o:?} w {took:?}, model {:.1} {:?}", m.electric, m.scram);
            assert_eq!(m.scram.is_some(), stops);
            if stops { assert!(o.mw == 0.0 && matches!(o.brake, Brake::Ring | Brake::Boiler), "{o:?}") } else { assert!((o.mw - m.electric).abs() < 0.015 * o.best, "{o:?} {}", m.electric) }
        }); });
    }
    /// Gracz powieksza w duzym PWR tylko to, co wskazuje panel, i dochodzi do zamowionej mocy.
    #[test]
    fn panel_prowadzi_do_celu() {
        use crate::plan::{Brake, Role};
        let mut p = Plan::preset(Fuel::Pwr);
        resize(&mut p, Kind::Core, [90.0, 140.0]);
        let mut seen = vec![];
        for _ in 0..40 {
            let o = p.check().output().unwrap();
            if o.mw >= 1600.0 { return }
            seen.push(o.brake);
            let mut up = |k: Kind, d: [f32; 2]| { let s = p.first(k).unwrap().size; resize(&mut p, k, [s[0] + d[0], s[1] + d[1]]) };
            match o.brake {
                Brake::Turbine => up(Kind::Turbine, [20.0, 0.0]),
                Brake::Condenser => up(Kind::Condenser, [0.0, 20.0]),
                Brake::Tower => up(Kind::Tower, [20.0, 0.0]),
                Brake::Boiler => up(Kind::Boiler, [10.0, 0.0]),
                Brake::Cooling => power(&mut p, Role::Cold, |v| v + 0.1),
                Brake::Feed => power(&mut p, Role::Feed, |v| v + 0.1),
                Brake::Ring => power(&mut p, Role::ColdLeg, |v| v + 0.1),
                b => panic!("{b:?} po {seen:?}"),
            }
        }
        panic!("{seen:?}");
    }
    /// Nagla awaria: `act` to otwarte zawory i wozy po 10 minutach, a `crew` to miejsca, ktore ekipa sprawdza po kolei.
    fn crisis(n: usize, tank: Option<bool>, kind: crate::shift::Mishap, act: bool, crew: &[crate::shift::Place]) -> crate::shift::Shift {
        use crate::shift::{Shift, CRISIS};
        let mut p = solved(n);
        let old: Vec<u32> = p.items.iter().filter(|i| i.kind == Kind::Accumulator).map(|i| i.id).chain(p.items.iter().filter(|i| i.kind == Kind::Injection).skip(1).map(|i| i.id)).collect();
        for id in old { p.remove(id) }
        if let Some(t) = tank { p.equip(if t { Kind::Accumulator } else { Kind::Injection }, 0.0); }
        let mut p = p.check().plant().unwrap();
        p.run(10.0);
        let mut s = Shift::new(7, ORDERS[n].mw).fit(&p.spec).struck(kind, 60.0);
        let mut left = crew.iter();
        while !s.done && s.wreck.is_none() {
            let since = p.time - 60.0;
            if since > 600.0 {
                if act { (p.blow, p.trucks) = (true, true) }
                if s.team.is_none() { if let Some(&to) = left.next() { s.send(to, p.time) } }
            }
            p.step();
            s.step(&mut p, 0.01);
        }
        assert!(s.wreck.is_some() || p.time >= 60.0 + CRISIS);
        println!("{n} azot {tank:?} {kind:?} zawory {act} ekipa {crew:?}: {} pkt, {:?} {:?}", s.score(), s.lines(), s.lesson());
        s
    }
    /// Ta sama awaria chce innego ruchu zaleznie od projektu, a dobrze wyslana ekipa ratuje kazdy projekt po odbiorze.
    #[test]
    fn nagla_awaria_zalezy_od_projektu() {
        use crate::shift::{Mishap::*, Place::{Diesel, Injection}};
        let (pass, fail) = (PASS..=100, 0..=PASS - 1);
        let mut all = vec![
            // Bez pradu zawory i wozy ratuja projekt ze zbiornikiem, a topia ten z drugim wtryskiem.
            (4, Some(true), Grid, true, &[][..], pass.clone()),
            (4, Some(false), Grid, true, &[], fail.clone()),
            (4, Some(false), Grid, true, &[Diesel], fail.clone()),
            // Drugi wtrysk sam zastepuje pierwszy, a zbiornik z azotem tylko daje czas.
            (4, Some(false), Water, false, &[], pass.clone()),
            (4, Some(true), Water, false, &[], fail.clone()),
            (4, Some(true), Rupture, false, &[Diesel], fail.clone()),
            // W PWR wozy nic nie daja.
            (3, Some(true), Grid, true, &[], fail.clone()),
            (3, None, Rupture, false, &[Diesel, Injection], fail.clone()),
        ];
        for (n, tanks) in [(3, &[None, Some(true), Some(false)][..]), (4, &[Some(true), Some(false)]), (5, &[Some(true), Some(false)]), (6, &[Some(true), Some(false)])] {
            for &tank in tanks { for &kind in crate::shift::Mishap::list(&ORDERS[n].fuel.spec()) {
                all.push((n, tank, kind, false, if kind == Grid { &[Diesel] } else { &[Injection] }, 75..=100));
            } }
        }
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|t| for _ in 0..12 { t.spawn(|| while let Some((n, tank, kind, act, crew, want)) = all.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let s = crisis(*n, *tank, *kind, *act, crew);
            assert!(want.contains(&s.score()), "{n} {tank:?} {kind:?} {act} {crew:?}: {} zamiast {want:?}", s.score());
        }); });
    }
    /// Pompe tego obiegu zastepuje `count` pomp po `part` jej wydajnosci.
    fn split(n: usize, role: Role, count: usize, part: f32) -> Plan {
        let mut p = solved(n);
        let c = p.check();
        let id = p.items.iter().find(|i| i.kind == Kind::Pump && c.gear(i.id).0 == role).unwrap().id;
        let all = p.item(id).unwrap().power;
        p.item_mut(id).unwrap().power = all * part;
        for _ in 1..count {
            let c = p.check();
            // Nastepna pompa staje w srodku najdluzszego prostego odcinka.
            let (_, at, pipe, seg) = p.pipes.iter().filter(|q| c.role(q.id).0 == role)
                .flat_map(|q| p.path(q).windows(2).enumerate().map(|(n, g)| (crate::plan::dist(g[0], g[1], g[1]), [(g[0][0] + g[1][0]) / 2.0, (g[0][1] + g[1][1]) / 2.0], q.id, n)).collect::<Vec<_>>())
                .max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
            let new = p.insert(Kind::Pump, at, pipe, seg);
            p.item_mut(new).unwrap().power = all * part;
            if p.check().pumps.iter().find(|x| x.id == new).unwrap().power < 0.0 { p.item_mut(new).unwrap().flip ^= true }
        }
        p
    }
    /// W godzine po starcie staje jedna pompa. Gracz zmniejsza moc po `cut` sekundach albo wcale, a ekipe wysyla po minucie albo wcale.
    fn stall(n: usize, role: Role, count: usize, part: f32, cut: Option<f64>, crew: bool) -> crate::shift::Shift {
        use crate::{plant::Circle, shift::{Place, Shift}};
        let of = match role { Role::Feed => Circle::Feed, Role::Cold => Circle::Cool, _ => Circle::Recirc };
        let mut p = split(n, role, count, part).check().plant().unwrap();
        let mut d = Shift::new(7, ORDERS[n].mw).fit(&p.spec).stalled(of, 0.0, 600.0);
        p.run(1.0);
        p.target = (d.full / p.electric).min(1.0);
        p.time = 0.0;
        while !d.done && d.wreck.is_none() && p.time < 3.0 * 3600.0 {
            if (p.time * 100.0).round() as u64 % 100 == 0 && p.scram.is_none() {
                let since = p.time - 600.0;
                if crew && since > 60.0 && d.broken().is_some() { d.send(Place::Pump, p.time) }
                if d.stall.as_ref().unwrap().fixed.is_some() { for j in 0..p.pumps.len() { if !p.running(j) { p.press(j) } } }
                if d.broken().is_some() && cut.is_some_and(|c| since > c) { p.target = 0.45 }
                else if (p.time * 100.0).round() as u64 % 6000 == 0 { p.target = (p.target + (0.5 * (d.demand(p.time) - p.electric) / d.full).min(0.05)).clamp(0.05, 1.0) }
            } else if crew && p.scram.is_some() && d.broken().is_some() && p.time > 660.0 { d.send(Place::Pump, p.time) }
            p.step();
            d.step(&mut p, 0.01);
        }
        // Reszta doby jest juz zwykla, o ile blok pracuje.
        if d.stall.as_ref().unwrap().stopped.is_none() { for h in 3..24 { d.need += d.demand((h as f64 + 0.5) * 3600.0) } }
        println!("{n} {role:?} {count}x{part} ruch {cut:?} ekipa {crew}: {} pkt {:?} {:?} {:?}", d.score(), d.lines(), d.stall, d.wreck);
        d
    }
    /// Ta sama awaria pompy: jedna duza zatrzymuje blok, trzy po polowie daja spokoj, a dwie po polowie zaleza od obiegu i refleksu.
    /// W chlodzeniu trzecia pompa nic juz nie daje, wiec najdrozszy uklad nie zawsze sie oplaca. Nikt nie oblewa dyzuru przez sam pech.
    #[test]
    fn zapasowe_pompy_robia_roznice() {
        use Role::{Cold, ColdLeg, Feed};
        let (calm, halted, late) = (95..=100, PASS..=75, 0..=PASS - 1);
        let mut all = vec![
            (4, Feed, 2, 0.5, None, true, halted.clone()),
            (4, Feed, 2, 0.5, Some(20.0), true, calm.clone()),
            (4, Cold, 2, 0.5, None, true, calm.clone()),
            (3, Cold, 2, 0.5, None, true, calm.clone()),
            (3, ColdLeg, 2, 0.5, None, true, halted.clone()),
            (2, ColdLeg, 2, 0.5, None, true, calm.clone()),
            (4, Feed, 1, 1.0, None, false, late),
        ];
        for n in [2, 3, 4] { for role in [Feed, Cold, ColdLeg] { if n != 4 || role != ColdLeg { all.push((n, role, 3, 0.5, None, true, calm.clone())) } } }
        for n in (0..METRO).filter(|&n| n != TOWN) { for role in [Feed, Cold, ColdLeg] {
            if role != ColdLeg || ORDERS[n].fuel.spec().primary.is_some() { all.push((n, role, 1, 1.0, None, true, PASS..=90)) }
        } }
        let next = std::sync::atomic::AtomicUsize::new(0);
        let bad = std::sync::Mutex::new(vec![]);
        std::thread::scope(|t| for _ in 0..12 { t.spawn(|| while let Some((n, role, count, part, cut, crew, want)) = all.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let d = stall(*n, *role, *count, *part, *cut, *crew);
            if !want.contains(&d.score()) || d.wreck.is_some() { bad.lock().unwrap().push(format!("{n} {role:?} {count}x{part} {cut:?} {crew}: {} zamiast {want:?}", d.score())) }
        }); });
        let bad = bad.into_inner().unwrap();
        assert!(bad.is_empty(), "{bad:#?}");
    }
    /// Druga i trzecia pompa kosztuja po stalej oplacie, a panel mowi, co zostanie bez jednej.
    #[test]
    fn zapasowa_pompa_ma_swoja_cene() {
        let one = split(4, Role::Feed, 1, 1.0);
        let [two, three] = [2, 3].map(|c| split(4, Role::Feed, c, 0.5));
        assert!((cost(&two) - cost(&one) - SPARE).abs() < 0.01, "{} {}", cost(&two), cost(&one));
        assert!(cost(&three) > cost(&two) + SPARE);
        let says = |p: &Plan| { let c = p.check(); let id = c.pumps.iter().find(|x| x.of == crate::plant::Circle::Feed).unwrap().id; c.without(id).unwrap() };
        assert!(says(&one).contains("jedyna") && says(&two).contains("mogą nie wystarczyć") && says(&three).contains("wystarczą"));
    }
    /// Zepsuta pompa nie rusza ani z reki, ani z automatu, a po naprawie tak. Obieg nie zalezy od liczby pomp.
    #[test]
    fn zepsuta_pompa_czeka_na_ekipe() {
        use crate::{plant::Circle, shift::Shift};
        let mut p = split(4, Role::Feed, 2, 0.5).check().plant().unwrap();
        let n = p.pumps.iter().position(|x| x.of == Circle::Feed).unwrap();
        p.wreck_pump(n);
        p.press(n);
        assert!(!p.running(n) && p.spins(Circle::Feed) == Some(true));
        let m = p.pumps.iter().rposition(|x| x.of == Circle::Feed).unwrap();
        p.wreck_pump(m);
        p.order(Circle::Feed, true);
        assert!(!p.feed_on && !p.running(m));
        p.pumps[n].dead = false;
        p.press(n);
        assert!(p.running(n) && !p.running(m));
        let [a, b] = [1, 3].map(|c| split(4, Role::Feed, c, 0.5).check().plant().unwrap());
        let kinds = |p: &crate::plant::Plant| (0..400).map(|s| Shift::new(s, 1350.0).flaky(s, p).stall.map(|q| (q.of as u8, q.at as u64))).collect::<Vec<_>>();
        assert_eq!(kinds(&a), kinds(&b));
        assert!((150..250).contains(&kinds(&a).iter().flatten().count()));
    }
    /// Doba w zleceniu `n`: suwak idzie co minute za miastem albo raz na trzy godziny za prognoza, a obie usterki sa znalezione po godzinie.
    fn day(n: usize, seed: u64, awake: bool, moody: bool, two: Option<(crate::shift::Place, crate::shift::Place)>) -> crate::shift::Shift {
        use crate::shift::Shift;
        let mut p = solved(n).check().plant().unwrap();
        let mut d = Shift::new(seed, ORDERS[n].mw).fit(&p.spec);
        if moody { d = d.moody(seed) }
        d.from = 2.0 * crate::shift::DAY;
        if let Some((a, b)) = two { (d.fault, d.from, d.also) = (a, 2.0 * 3600.0, Some((b, 5.0 * 3600.0, None))) } else { d.fixed = Some(0.0) }
        p.run(1.0);
        let top = p.electric;
        p.target = (d.full / top).min(1.0);
        p.time = 0.0;
        let mut k = 0u64;
        while p.time < if two.is_some() { 12.0 } else { 24.0 } * 3600.0 && !d.done && d.wreck.is_none() {
            if p.scram.is_none() {
                if awake && k % 6000 == 0 { p.target = (p.target + 0.5 * (d.demand(p.time) - p.electric) / d.full).clamp(0.05, 1.0) }
                // Srodek nastepnych trzech godzin z wykresu.
                if !awake && k % 1_080_000 == 0 { p.target = (d.forecast(p.time + 5400.0) / top).clamp(0.05, 1.0) }
            }
            if d.fixed.is_none() && p.time > d.from + 3600.0 { d.send(d.fault, p.time) }
            if let Some((to, at, None)) = d.also { if p.time > at + 3600.0 { d.send(to, p.time) } }
            p.step();
            d.step(&mut p, 0.01);
            k += 1;
        }
        println!("{n} los {seed} pilnuje {awake} kaprysne {moody} {two:?}: {} pkt {:?}", d.score(), d.lines().iter().filter(|l| l.2 > 0.5).collect::<Vec<_>>());
        d
    }
    /// Kto przepisuje wykres raz na trzy godziny, traci w kaprysnym miescie wyraznie wiecej niz dotad, a kto pilnuje liczb, prawie nic.
    #[test]
    fn prognoza_nie_wystarcza() {
        let all: Vec<_> = std::thread::scope(|t| (1..=4).map(|s| t.spawn(move || std::thread::scope(|t| {
            let a = t.spawn(move || day(CITY, s, true, true, None).score());
            let b = t.spawn(move || day(CITY, s, false, false, None).score());
            let c = day(CITY, s, false, true, None).score();
            [a.join().unwrap(), b.join().unwrap(), c]
        }))).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap()).collect());
        println!("{all:?}");
        for [awake, before, after] in &all { assert!(*awake >= 95 && *after + 4 <= *before, "{all:?}") }
    }
    /// Dwie usterki naraz, w kazdej parze i kolejnosci: kto znajdzie obie w godzine, dostaje duzo, a za jedna nieznaleziona nie zalicza.
    #[test]
    fn dwie_usterki_da_sie_przezyc() {
        use crate::shift::{Place, Shift};
        let mut all = vec![];
        for n in [3, CITY] { let f = Place::faults(&ORDERS[n].fuel.spec()); for &a in &f { for &b in &f { if a != b { all.push((n, a, b)) } } } }
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|t| for _ in 0..12 { t.spawn(|| while let Some(&(n, a, b)) = all.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let mut d = day(n, 7, true, true, Some((a, b)));
            assert!(d.score() >= 75 && d.left() == 0 && d.wreck.is_none(), "{n} {a:?} {b:?}: {}", d.score());
            d.also.as_mut().unwrap().2 = None;
            assert!(d.score() < PASS);
        }); });
        // Druga usterka jest zawsze inna niz pierwsza, a bez obejscia nie ma w nim przecieku.
        let k = Fuel::Bwr.spec();
        let many = (0..200).filter_map(|s| { let d = Shift::new(s, 1.0).fit(&k); let d = if d.fault == Place::Bypass { return None } else { d.doubled(s, false, false, &k) }; Some((d.fault, d.also)) }).collect::<Vec<_>>();
        let two = many.iter().filter_map(|m| m.1.map(|o| (m.0, o.0))).collect::<Vec<_>>();
        assert!(two.iter().all(|(a, b)| a != b && *b != Place::Bypass) && (many.len() / 3..many.len() * 2 / 3).contains(&two.len()));
    }
    /// Gotowy program z jedna dopisana linia: ile dob w duzym zleceniu zalicza, gdy usterki sa dwie.
    #[test]
    fn jedna_linia_to_za_malo() {
        use crate::{pilot::{board, measure, Program}, shift::Shift};
        let all: Vec<(usize, u64)> = [3, CITY].into_iter().flat_map(|n| (1..=6).map(move |s| (n, s))).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let out = std::sync::Mutex::new(vec![]);
        std::thread::scope(|t| for _ in 0..12 { t.spawn(|| while let Some(&(n, seed)) = all.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let c = solved(n).check();
            let mut p = c.plant().unwrap();
            p.run(20.0);
            measure(&mut p);
            let text = crate::contest::lined(&p.spec);
            board(&mut p, Some(&Program { on: true, text, own: None }));
            let mut d = Shift::new(seed, ORDERS[n].mw).fit(&p.spec).moody(seed).doubled(seed, true, c.bypass, &p.spec);
            p.time = 0.0;
            p.target = (d.full / p.electric).min(1.0);
            while !d.done && d.wreck.is_none() { p.step(); d.step(&mut p, 0.01) }
            println!("{n} los {seed} {:?} {:?}: {} pkt {:?}", d.fault, d.also, d.score(), d.lines().iter().filter(|l| l.2 > 0.5).collect::<Vec<_>>());
            out.lock().unwrap().push((n, seed, d.score()));
        }); });
        let out = out.into_inner().unwrap();
        for n in [3, CITY] { assert!(out.iter().filter(|o| o.0 == n && o.2 >= PASS).count() <= 1, "{out:?}") }
    }
    /// Kaprysne miasto zmienia sie w rozsadnych granicach, a pierwsze dwie godziny ma jak w prognozie.
    #[test]
    fn kaprysy_miasta_maja_granice() {
        use crate::shift::Shift;
        for s in 0..300 {
            let d = Shift::new(s, 1000.0).moody(s);
            for m in 0..=288 { let t = m as f64 * 300.0; assert!((495.0..=1000.1).contains(&d.demand(t)) && (d.demand(t) - d.forecast(t)).abs() < 161.0, "{s} {m}: {}", d.demand(t)) }
            assert!(d.demand(3600.0) == d.forecast(3600.0) && d.swerve.iter().filter(|v| v.abs() > 0.05).count() >= 8, "{s} {:?}", d.swerve);
        }
    }
    /// Tani projekt i bezpieczny projekt daja rozne nagrody, a najwiecej ma ten, kto zrobi oba. Stary zapis sie wczytuje.
    #[test]
    fn oszczednosc_tez_jest_nagroda() {
        let entered = |all: &[(u32, f64)]| { let mut b = Book::default(); for &(s, p) in all { b.enter(CITY, s, p); } b };
        let full = ORDERS[CITY].budget;
        let (cheap, safe) = (entered(&[(70, 0.85 * full)]), entered(&[(100, full)]));
        let next = (0..ORDERS.len()).find(|&m| Book::before(m) == Some(CITY)).unwrap();
        assert!(cheap.saved(CITY) > 0.0 && safe.saved(CITY) == 0.0 && cheap.0[CITY] < safe.0[CITY]);
        let both = entered(&[(70, 0.85 * full), (100, full)]);
        assert!(both.bonus(next) > cheap.bonus(next).max(safe.bonus(next)));
        assert_eq!((both.0[CITY], both.1[CITY]), (100, (0.85 * full).ceil() as u32));
        // Niezaliczony dyzur nie daje ceny, a drozszy projekt jej nie psuje.
        assert_eq!(entered(&[(PASS - 1, 0.5 * full)]).bonus(next), 0.0);
        assert!(!both.clone().enter(CITY, 80, full));
        assert_eq!(Book::load(&both.save()), both);
        let old = Book::load("90 80 0 70 0 0 0 0");
        assert!(old.1 == [0; ORDERS.len()] && old.save() == "90 80 0 70 0 0 0 0");
    }
    /// Awaria bywa tylko czasem, zawsze miedzy pierwsza a szosta godzina, i tylko w BWR i PWR.
    #[test]
    fn nagla_awaria_przychodzi_czasem() {
        use crate::shift::Shift;
        for f in [Fuel::Bwr, Fuel::Pwr, Fuel::Heavy, Fuel::Pebble] {
            let k = f.spec();
            let all: Vec<_> = (0..400).filter_map(|n| Shift::new(n, 1000.0).fit(&k).risky(n, &k).crisis).collect();
            if matches!(f, Fuel::Bwr | Fuel::Pwr) {
                assert!((160..240).contains(&all.len()) && all.iter().all(|c| (3600.0..=6.0 * 3600.0).contains(&c.at)), "{f:?} {}", all.len());
                assert!(crate::shift::Mishap::list(&k).iter().all(|m| all.iter().filter(|c| c.kind == *m).count() > 40));
            } else { assert!(all.is_empty()) }
        }
    }
    /// Dwa bloki sa dla chetnych: nie sa potrzebne, zeby skonczyc, i same nie koncza.
    #[test]
    fn dwa_bloki_sa_dodatkowe() {
        assert!((0..ORDERS.len()).all(|n| ORDERS[n].extra() == (n == METRO)));
        let mut b = Book(std::array::from_fn(|n| if n == METRO { 0 } else { 100 }), Default::default());
        assert!(b.over() && b.count() == METRO && b.open(METRO));
        b.0[METRO] = 100;
        assert!(b.over() && b.count() == METRO);
        b.0[TOWN] = 0;
        assert!(!b.over());
        let extra = crate::lesson::COURSES.iter().filter(|c| c.extra()).count();
        assert_eq!(extra, 1);
    }
    /// Sam gotowiec nie wykonuje zadnego zlecenia: za drogi, za slaby albo oblewa proby.
    #[test]
    fn gotowiec_nie_wystarcza() {
        for n in 0..ORDERS.len() {
            let p = begin(n);
            assert!(paid(n, &p) > ORDERS[n].budget || judge(n, &p).iter().any(|o| !o.1.good), "{n}");
        }
    }
    #[test]
    fn cennik_zgadza_sie_z_suma() {
        for p in (0..ORDERS.len()).flat_map(|n| [begin(n), solved(n)]) {
            let l = prices(&p);
            assert!((l.iter().map(|a| a.2).sum::<f64>() - cost(&p)).abs() < 1.0e-6 && l.windows(2).all(|w| w[0].2 >= w[1].2), "{l:?}");
            assert_eq!(l.iter().find(|a| a.0 == Kind::Pump).unwrap().1, p.items.iter().filter(|i| i.kind == Kind::Pump).count() - p.standby().len());
        }
        assert!(waste(&begin(TOWN)).is_empty() && (0..ORDERS.len()).filter(|&n| n != TOWN).all(|n| waste(&solved(n)).is_empty()));
    }
    /// Po zmniejszeniu rdzenia gra wypomina zbiornik i obudowe, i ma racje: mniejsze sa o wiele tansze, a miasto je przyjmuje.
    #[test]
    fn uwaga_o_zbiorniku_mowi_prawde() {
        let mut p = solved(TOWN);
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
        assert!(judge(TOWN, &p).iter().all(|o| o.1.good));
        // Mniej wody naprawde skraca czas: ta sama usterka, ktorej w tym zleceniu miasto nie sprawdza.
        let last = |p: &Plan| { let mut t = Trial::new(Case::Pumps, &p.check()).unwrap(); while t.done.is_none() { t.go(60.0) } t.done.unwrap() };
        assert!(last(&solved(TOWN)).good && !last(&p).good);
    }
    /// Rada o za duzej obudowie nie prowadzi do za malej, a na najciasniejszej dozwolonej oszczedza sie najwyzej ok. polowe jej ceny.
    #[test]
    fn obudowa_ma_swoja_granice() {
        for n in 0..ORDERS.len() {
            let mut p = begin(n);
            // HTR nie ma obudowy i miasto jej nie wymaga.
            let Some(id) = p.first(Kind::Containment).map(|i| i.id) else { assert!(ORDERS[n].fuel == Fuel::Pebble); continue };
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
        assert!(ORDERS[METRO].blocks == 2 && ORDERS.iter().filter(|o| o.blocks == 1).count() == METRO);
        assert!(ORDERS[TOWN].slot == 0 && ORDERS[CITY].slot == 1 && ORDERS[TOWN].mw == 450.0 && ORDERS[CITY].mw == 1350.0);
        // Kazde zlecenie ma wlasne miejsce w pliku.
        let mut slots = ORDERS.map(|o| o.slot);
        slots.sort();
        assert_eq!(slots, std::array::from_fn(|n| n));
        let mut b = Book::default();
        let open = |b: &Book| (0..ORDERS.len()).filter(|&n| b.open(n)).collect::<Vec<_>>();
        assert!(open(&b) == [TOWN] && b.count() == 0);
        // Miasteczko otwiera pierwsze zlecenie na kazdy inny reaktor i nastepny BWR.
        b.0[TOWN] = 90;
        assert_eq!(open(&b), [0, 1, 2, 3, 4]);
        assert!([0, 2, 3, 4].iter().all(|&n| b.bonus(n) == 150.0) && b.budget(CITY) == ORDERS[CITY].budget + 150.0 && b.bonus(TOWN) == 0.0 && b.bonus(5) == 0.0);
        // HTR i CANDU niczego nie blokuja ani nie otwieraja.
        (b.0[0], b.0[2]) = (100, 100);
        assert_eq!(open(&b), [0, 1, 2, 3, 4]);
        b.0[3] = 70;
        assert!(b.open(5) && !b.open(6) && !b.open(METRO) && b.bonus(5) == 50.0);
        assert_eq!(b.save(), "90 0 0 70 0 100 100 0");
        assert_eq!(Book::load(&b.save()), b);
        assert_eq!(Book::load("smieci 500"), Book([0, 0, 0, 0, 100, 0, 0, 0], Default::default()));
    }
    /// Zapisy z czasow, gdy zlecenia byly trzy (450, 1350 i 2000 MW) albo piec, z PWR na koncu.
    #[test]
    fn stary_zapis_zostaje() {
        let mw = |n: usize| ORDERS[n].mw;
        for (text, done, open) in [
            ("0 0 0", vec![], vec![450.0]),
            ("59 0 0", vec![], vec![450.0]),
            ("72 0 0", vec![450.0], vec![150.0, 450.0, 650.0, 950.0, 1350.0]),
            ("90 61 0", vec![450.0, 1350.0], vec![150.0, 450.0, 650.0, 950.0, 1350.0, 2000.0]),
            ("90 80 60", vec![450.0, 1350.0, 2000.0], vec![150.0, 450.0, 650.0, 950.0, 1350.0, 2000.0, 3000.0]),
            ("72 0 0 81 0", vec![450.0, 950.0], vec![150.0, 450.0, 650.0, 950.0, 1350.0, 1600.0]),
            ("90 80 60 75 65", vec![450.0, 950.0, 1350.0, 1600.0, 2000.0], ORDERS.map(|o| o.mw).to_vec()),
        ] {
            let b = Book::load(text);
            let list = |f: &dyn Fn(usize) -> bool| (0..ORDERS.len()).filter(|&n| f(n)).map(mw).collect::<Vec<_>>();
            assert_eq!((list(&|n| b.done(n)), list(&|n| b.open(n))), (done, open), "{text}");
            assert!(b.save().starts_with(text), "stara gra tez go przeczyta: {}", b.save());
        }
        let b = Book::load("90 80 60");
        assert!(b.budget(CITY) == 2950.0 + 150.0 && b.budget(6) == 3900.0 + 100.0);
    }
}
