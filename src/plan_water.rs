//! Gotowce i zwyczaje blokow na zwykla wode (BWR i PWR): obejscie za zaworem odcinajacym, stabilizator w goracej rurze,
//! rury przestawione razem z elementami, ktore zmienily wymiary.

use super::*;

/// Na jakiej czesci wysokosci zbiornika wchodzi do niego woda.
const INLET: f32 = 0.45;

impl Plan {
    /// Odnoga od rury `pipe`: rozgalezienie w punkcie `at`, a z niego w dol do przylacza `to`.
    pub(super) fn sprout(&mut self, pipe: u32, at: V2, to: End, via: &[V2]) -> u32 {
        let j = self.gear(Joint, at[0], at[1], pipe);
        self.join((j, 1), to, via)
    }
    /// Wysokosc krocca wody `n` w zbiorniku BWR albo PWR: nad paliwem, a pod zwyklym lustrem. Z peknietej rury nie wyplywa wtedy woda znad rdzenia.
    /// Inne reaktory maja go tam, gdzie dotad.
    pub(super) fn inlet(&self, i: &Item, n: usize) -> Option<f32> {
        self.first(Core).filter(|c| i.kind == Vessel && matches!(n, 2 | 3) && matches!(c.fuel, Fuel::Bwr | Fuel::Pwr))?;
        Some(((i.at[1] + INLET * i.size[1]) / SNAP).round() * SNAP)
    }
    /// Drugi wtrysk, jak `equip`, ale z wlasna rura pod zbiornikiem do krocca z drugiej strony: jedno pekniecie nie zabiera obu.
    pub(crate) fn across(&mut self) -> u32 {
        let (e, s) = (self.extent(), Injection.size());
        let id = self.put(Injection, e[0] - s[0] - 40.0, e[3] - s[1], s[0], s[1]);
        if let Some(v) = self.first(Vessel).cloned() {
            let (b, y) = (v.bounds(), self.plug(&v, 2).at[1]);
            let (low, x) = (((b[3] + 24.0) / SNAP).ceil() * SNAP, b[2] + 20.0);
            let out = self.item(id).unwrap().socket(0).at;
            self.join((id, 0), (v.id, 2), &[[out[0] + 30.0, out[1]], [out[0] + 30.0, low], [x, low], [x, y]]);
        }
        self.arm(id);
        id
    }
    /// Stary rysunek: rury wody BWR i PWR wchodzily do zbiornika na wysokosci paliwa. Poziomy odcinek idzie teraz wyzej razem z armatura.
    pub(super) fn lift(&mut self) {
        for v in self.items.iter().filter(|i| i.kind == Vessel).cloned().collect::<Vec<_>>() { for n in [2, 3] {
            let (Some(new), old) = (self.inlet(&v, n), v.socket(n).at[1]) else { continue };
            let (mut at, mut seen) = (vec![(v.id, n)], vec![]);
            while let Some(e) = at.pop() {
                for k in 0..self.pipes.len() {
                    let q = &mut self.pipes[k];
                    if seen.contains(&q.id) || q.from != e && q.to != e { continue }
                    seen.push(q.id);
                    let back = q.to == e;
                    if back { q.via.reverse() }
                    let flat = |p: &V2| (p[1] - old).abs() < 6.0;
                    let run = q.via.iter().take_while(|p| flat(p)).count();
                    for p in &mut q.via[..run] { p[1] = new }
                    let (whole, far) = (run == q.via.len(), if back { q.from } else { q.to });
                    if back { q.via.reverse() }
                    // Zawor albo pompa na tym samym odcinku jedzie razem z rura.
                    if !whole { continue }
                    let Some(g) = self.item_mut(far.0).filter(|g| g.kind.inline() && (g.center()[1] - old).abs() < 6.0) else { continue };
                    g.at[1] += new - old;
                    at.push((far.0, 1 - far.1));
                }
            }
        } }
    }
    /// Przesuwa armature i zakrety rur za przylaczami, ktore zmienily miejsce razem ze swoim elementem. `was` to rysunek sprzed zmiany.
    pub(crate) fn settle(&mut self, was: &Plan) {
        self.trail(was);
        self.squeeze();
    }
    pub(super) fn trail(&mut self, was: &Plan) {
        // Zawor bezpieczenstwa i pierwszy zawor na parze stoja w obudowie, w tej samej odleglosci od sciany.
        let c = was.check();
        let house = |p: &Plan| p.first(Containment).map(|b| (b.bounds(), b.socket(0).at[0]));
        if let (Some((a, x)), Some((b, y))) = (house(was), house(self)) {
            for i in self.items.iter_mut().filter(|i| i.kind == Relief && (i.center()[0] - x).abs() < 6.0) { i.at[0] += y - i.center()[0] }
            for i in self.items.iter_mut().filter(|i| i.kind == Valve && c.gear(i.id).0 == Role::Main && was.item(i.id).is_some_and(|w| w.center()[0] < a[2])) { i.at[0] += b[2] - a[2] }
        }
        // Pompa przy samym wlocie chlodni zostaje na jego wysokosci.
        for p in &was.pipes {
            for (e, g) in [(p.from, p.to), (p.to, p.from)] {
                let (Some(a), Some(b), true) = (was.end(e), self.end(e), was.item(e.0).is_some_and(|i| i.kind == Tower)) else { continue };
                let d = b.at[1] - a.at[1];
                if let Some(i) = self.item_mut(g.0).filter(|i| i.kind == Pump && (i.center()[1] - a.at[1]).abs() < 6.0) { i.at[1] += d }
            }
        }
        self.elbows(was);
    }
    /// Zakrety rur ida za przylaczami, ktore zmienily miejsce.
    pub(super) fn elbows(&mut self, was: &Plan) {
        let moved: Vec<(End, V2, V2, usize)> = was.pipes.iter().flat_map(|p| [p.from, p.to]).filter_map(|e| {
            let (a, b) = (was.end(e)?, self.end(e)?);
            Some((e, a.at, b.at, if a.dir[0] != 0.0 { 1 } else { 0 }))
        }).collect();
        for p in &mut self.pipes {
            for back in [false, true] {
                let e = if back { p.to } else { p.from };
                let Some(&(_, a, b, k)) = moved.iter().find(|m| m.0 == e) else { continue };
                if back { p.via.reverse() }
                for v in p.via.iter_mut() { if (v[k] - a[k]).abs() < 6.0 { v[k] = b[k] } else { break } }
                if back { p.via.reverse() }
            }
        }
    }
}

impl Plan {
    /// Waska obudowa BWR: rura wody i rura zaworu bezpieczenstwa nie mieszcza sie obok siebie. Woda idzie wtedy w gore dopiero za sciana,
    /// a zawor stoi pod nia.
    fn squeeze(&mut self) {
        let (Some(v), Some(h), Some(_)) = (self.first(Vessel).cloned(), self.first(Containment).map(|h| h.bounds()), self.first(Core).filter(|c| c.fuel == Fuel::Bwr)) else { return };
        let Some(r) = self.items.iter().find(|i| i.kind == Relief && i.rot % 2 == 1).map(|i| (i.id, i.center())) else { return };
        if r.1[0] - v.bounds()[2] > 60.0 { return }
        let y = self.plug(&v, 2).at[1];
        let Some(k) = self.pipes.iter().position(|q| q.to == (v.id, 2) && q.via.iter().all(|p| p[0] < h[2])) else { return };
        let Some(from) = self.end(self.pipes[k].from) else { return };
        let x = ((h[2] + 20.0) / SNAP).round() * SNAP;
        if from.at[0] < x + 20.0 { return }
        self.pipes[k].via = vec![[x, from.at[1]], [x, y]];
        if (r.1[1] - y).abs() < 40.0 { self.item_mut(r.0).unwrap().at[1] += y + 50.0 - r.1[1] }
    }
}

/// PWR jak naprawde: stabilizator stoi miedzy reaktorem a wytwornica i laczy sie z goraca rura, a obejscie turbiny odchodzi za zaworem.
/// Szczelina miedzy nimi jest tak szeroka, zeby rura zrzutowa zmiescila sie takze w najwiekszym zleceniu.
pub(super) fn pwr() -> Plan {
    let mut p = Plan { name: "PWR, wodny ciśnieniowy".into(), unit: 20.0, ..Default::default() };
    let b = p.put(Containment, -50.0, 0.0, 610.0, 640.0);
    let v = p.put(Vessel, 60.0, 210.0, 130.0, 330.0);
    let core = p.put(Core, 80.0, 400.0, 90.0, 80.0);
    p.item_mut(core).unwrap().fuel = Fuel::Pwr;
    let z = p.put(Pressurizer, 260.0, 60.0, 70.0, 170.0);
    p.item_mut(z).unwrap().flip = true;
    let g = p.put(Boiler, 400.0, 100.0, 120.0, 350.0);
    let (t, c) = machines(&mut p, 730.0, 10.0);
    let hot = p.join((v, 1), (g, 3), &[[330.0, 290.0], [330.0, 410.0]]);
    let j = p.gear(Joint, 295.0, 290.0, hot);
    let cold = p.join((g, 4), (v, 2), &[[230.0, 500.0]]);
    p.gear(Pump, 290.0, 500.0, cold);
    p.join((z, 0), (j, 3), &[]);
    // Zrzut idzie w dol miedzy stabilizatorem a wytwornica, do zbiornika na podlodze. Droga paliwa z reaktora do basenu, po lewej, jest wolna.
    let relief = p.join((z, 1), (b, 0), &[[365.0, 80.0], [365.0, 540.0], [470.0, 540.0]]);
    p.gear(Relief, 365.0, 150.0, relief);
    let main = p.join((g, 0), (t, 0), &[[460.0, 70.0]]);
    p.gear(Valve, 590.0, 70.0, main);
    let main = p.pipes.last().unwrap().id;
    let by = p.sprout(main, [650.0, 70.0], (c, 4), &[[650.0, 200.0]]);
    p.gear(Valve, 720.0, 200.0, by);
    let feed = p.join((c, 1), (g, 2), &[[590.0, 420.0], [590.0, 280.0]]);
    p.gear(Pump, 730.0, 420.0, feed);
    p.inject(v, [-220.0, 320.0], 530.0, -5.0);
    p.put(Diesel, 850.0, 570.0, 100.0, 70.0);
    p
}

/// O ile czesci gotowca PWR staly dawniej w prawo: przed zbiornikiem zrzutowym rura z zaworu stabilizatora szla gora nad reaktorem.
const MOVED: [(u32, V2); 9] = [(2, [20.0, 0.0]), (3, [20.0, 0.0]), (44, [20.0, 0.0]), (46, [20.0, 0.0]), (49, [20.0, 0.0]), (4, [35.0, 0.0]), (17, [35.0, 0.0]), (21, [90.0, 0.0]), (26, [-270.0, -70.0])];
/// Zalamania rur, ktore sie wtedy zmienily.
const BENT: [(u32, &[V2]); 7] = [
    (19, &[[355.0, 290.0], [355.0, 420.0]]),
    (23, &[[230.0, 500.0], [230.0, 360.0]]),
    (27, &[]),
    (28, &[[-20.0, 80.0], [-20.0, 581.6], [40.0, 581.6]]),
    (47, &[[-80.0, 410.0]]),
    (50, &[[-80.0, 530.0]]),
    (51, &[[60.0, 530.0], [60.0, 360.0]]),
];

impl Plan {
    /// Gotowiec PWR z rura zrzutowa w poprzek drogi paliwa. Kto nic w nim nie przesunal, dostaje dzisiejszy uklad razem z hala paliwa,
    /// a moc pomp, automatyka i program zostaja jego.
    pub(super) fn reroute(&mut self) {
        if self.item(26).is_none_or(|i| i.kind != Relief || i.at != [70.0, 65.0]) || self.hull.is_some() { return }
        let new = pwr();
        let hall = |k: Kind| matches!(k, Store | Crane | Supply | Yard);
        let house = self.first(Containment).map_or([0.0; 4], |h| h.bounds());
        let same = new.items.iter().all(|n| {
            let d = MOVED.iter().find(|m| m.0 == n.id).map_or([0.0; 2], |m| m.1);
            self.item(n.id).is_some_and(|i| (i.kind, i.size, i.at) == (n.kind, n.size, [n.at[0] + d[0], n.at[1] + d[1]]))
        }) && self.items.iter().filter(|i| new.item(i.id).is_none() && !hall(i.kind)).all(|i| {
            let b = i.bounds();
            b[2] < house[0] || b[0] > house[2] || b[3] < house[1] || b[1] > house[3]
        }) && self.pipes.len() == new.pipes.len() && new.pipes.iter().all(|n| {
            let via = BENT.iter().find(|b| b.0 == n.id).map_or(&n.via[..], |b| b.1);
            self.pipes.iter().any(|q| q.id == n.id && q.via == via)
        });
        if !same { return }
        for i in &mut self.items {
            if let Some(n) = new.item(i.id) { (i.at, i.flip, i.rot) = (n.at, n.flip, n.rot) } else if hall(i.kind) { i.at[0] -= 20.0 }
        }
        self.pipes = new.pipes;
    }
    /// Gotowiec sprzed przerobki rur: obejscie wychodzi prosto z reaktora albo z wytwornicy, a stabilizator laczy sie ze zbiornikiem.
    /// Takie elektrownie sa w starych zapisach graczy i maja dalej dzialac.
    #[doc(hidden)]
    pub fn direct(f: Fuel) -> Plan {
        if f == Fuel::Pwr { let mut p = super::pwr(); p.lift(); return p }
        let mut p = Plan::preset(f);
        if f != Fuel::Bwr { return p }
        let c = p.check();
        p.pipes.retain(|q| c.role(q.id).0 != Role::Bypass);
        p.items.retain(|i| c.gear(i.id).0 != Role::Bypass);
        p.tidy();
        let (v, d) = (p.first(Vessel).unwrap().id, p.first(Condenser).unwrap().id);
        for i in p.items.iter_mut().filter(|i| i.kind == Valve && c.gear(i.id).0 == Role::Main) { i.at[0] += 100.0 }
        let by = p.join((v, 1), (d, 4), &[[340.0, 200.0], [500.0, 200.0]]);
        p.gear(Valve, 540.0, 200.0, by);
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::order::{begin, ORDERS};

    const BOTH: [Fuel; 2] = [Fuel::Bwr, Fuel::Pwr];

    /// Zamkniety zawor na parze zabiera turbine i skraplacz naraz, a cieplo idzie przez zawory bezpieczenstwa.
    #[test]
    fn zawor_na_parze_odcina_skraplacz() {
        for f in BOTH {
            let c = Plan::preset(f).check();
            assert!(c.cut == [true, false] && c.notes.iter().all(|n| n.0 == Level::Good), "{f:?} {:?}", c.notes);
            let base = c.plant().unwrap();
            let shut = |mut p: Plant| { p.run(60.0); let from = p.pool; p.isolate = true; p.run(1800.0); (p, from) };
            let (p, pool) = shut(base);
            println!("{f:?}: {:.1} bar, basen {pool:.1} -> {:.1}, {:?}", p.pressure(), p.pool, p.events);
            assert!(p.scram.is_some() && p.around == 0.0 && p.bare() == 0.0 && !p.events.iter().any(|e| e.1.contains("obejście")), "{f:?} {:?}", p.events);
            if f == Fuel::Bwr { assert!(p.pool > pool + 1.0 && p.pressure() > 60.0) }
            // Dawny uklad dziala po staremu: obejscie dalej oddaje cieplo skraplaczowi.
            let c = Plan::direct(f).check();
            assert!(c.cut == [false; 2] && c.ready() && c.notes.iter().all(|n| n.0 == Level::Good) && c.notes.iter().any(|n| n.1.starts_with("Obejście odchodzi przed")), "{f:?} {:?}", c.notes);
            assert_eq!(format!("{:?}", c.spec), format!("{:?}", Plan::preset(f).check().spec));
            let (p, _) = shut(c.plant().unwrap());
            assert!(p.around > 0.0 && p.events.iter().any(|e| e.1.contains("obejście")), "{f:?} {:?}", p.events);
        }
    }
    /// Zawor bezpieczenstwa stoi w obudowie w gotowcach i w kazdym zleceniu, a poza nia jest uwaga.
    #[test]
    fn zawor_bezpieczenstwa_w_obudowie() {
        let far = |p: &Plan| p.check().notes.iter().any(|n| n.1.starts_with("Zawór bezpieczeństwa stoi poza"));
        for f in BOTH {
            let mut p = Plan::preset(f);
            assert!(!far(&p));
            p.items.iter_mut().find(|i| i.kind == Relief).unwrap().at[0] -= 500.0;
            assert!(far(&p) && p.check().ready());
        }
        for (n, o) in ORDERS.iter().enumerate().filter(|o| BOTH.contains(&o.1.fuel)) {
            let p = begin(n);
            let (b, c) = (p.first(Containment).unwrap().bounds(), p.check());
            let r = p.items.iter().find(|i| i.kind == Relief).unwrap().bounds();
            assert!(r[0] >= b[0] + 14.0 && r[2] <= b[2] - 14.0 && !far(&p), "{}: {r:?} w {b:?}", o.name);
            assert!(c.cut == [true, false], "{}", o.name);
            // Zadna rura nie biegnie po zaworze bezpieczenstwa.
            for q in p.pipes.iter().filter(|q| c.role(q.id).0 != Role::Relief) { for s in p.path(q).windows(2) {
                let hit = |k: usize| s[0][k].min(s[1][k]) - 8.0 < r[k + 2] && s[0][k].max(s[1][k]) + 8.0 > r[k];
                assert!(!(hit(0) && hit(1)), "{}: {:?} {s:?} na zaworze {r:?}", o.name, c.role(q.id).0);
            } }
            // Rury chlodni nie krzyzuja sie ze soba.
            let ways = |r: Role| p.pipes.iter().filter(|q| c.role(q.id).0 == r).flat_map(|q| p.path(q).windows(2).map(|s| [s[0], s[1]]).collect::<Vec<_>>()).collect::<Vec<_>>();
            for a in ways(Role::Hot) { for b in ways(Role::Cold) {
                let hit = |k: usize| a[0][k].min(a[1][k]) - 4.0 < b[0][k].max(b[1][k]) && b[0][k].min(b[1][k]) - 4.0 < a[0][k].max(a[1][k]);
                assert!(!(hit(0) && hit(1)), "{}: {a:?} {b:?}", o.name);
            } }
        }
    }
    /// Woda wchodzi do zbiornika nad paliwem i pod zwyklym lustrem, w gotowcach i w kazdym zleceniu. Inne reaktory maja krocce po staremu.
    #[test]
    fn woda_wchodzi_nad_paliwem() {
        let mut all: Vec<Plan> = BOTH.into_iter().flat_map(|f| [Plan::preset(f), Plan::direct(f)]).collect();
        for (n, o) in ORDERS.iter().enumerate().filter(|o| BOTH.contains(&o.1.fuel)) { let _ = o; all.extend([begin(n), crate::order::tests::solved(n)]) }
        for p in &all {
            let (c, v, k) = (p.first(Core).unwrap().bounds(), p.first(Vessel).unwrap(), p.check().spec.unwrap());
            let y = p.plug(v, 2).at[1];
            println!("{}: krociec {y}, rdzen {:.0}, zbiornik {:?}, paliwo {:.1} m", p.name, c[1], v.bounds(), (c[3] - c[1]) / p.unit);
            assert!(y + 12.0 <= c[1] && y < v.socket(2).at[1] && y > v.socket(1).at[1] + 25.0, "{}", p.name);
            if k.primary.is_none() { let u = (c[3] - c[1]) / (k.core[1] - k.core[0]) as f32; assert!(y - 6.0 > c[3] + (k.core[0] - k.level) as f32 * u, "{}: nad woda", p.name) }
        }
        for f in Fuel::ALL.into_iter().filter(|f| !BOTH.contains(f)) { let p = Plan::preset(f); for i in &p.items { assert!((0..i.sockets().count()).all(|n| p.inlet(i, n).is_none())) } }
    }
    /// Stary zapis: poziomy odcinek rury przy zbiorniku jedzie w gore razem z armatura, a elektrownia dziala tak samo.
    #[test]
    fn stary_zapis_dostaje_wyzsze_krocce() {
        // Wersje 3 i 4 maja przerobki innych reaktorow, wiec BWR i PWR zapisane w nich sa jeszcze po staremu.
        for (f, age) in BOTH.into_iter().flat_map(|f| [2, 3, 4].map(|a| (f, a))) {
            let now = Plan::direct(f);
            let text = now.save().replace(&format!("\"age\": {}", super::super::AGE), &format!("\"age\": {age}"));
            assert!(text.contains(&format!("\"age\": {age}")));
            let p = Plan::load(&text).unwrap();
            let v = p.first(Vessel).unwrap();
            assert!(p.pipes.iter().flat_map(|q| [(q.from, p.path(q)[0]), (q.to, *p.path(q).last().unwrap())]).all(|(e, at)| e.0 != v.id || !matches!(e.1, 2 | 3) || Some(at[1]) == p.inlet(v, e.1)));
            assert!(p.check().ready() && p.check().notes.iter().all(|n| n.0 == Level::Good), "{f:?} {:?}", p.check().notes);
            assert_eq!(p.save(), Plan::load(&p.save()).unwrap().save());
            let c = p.check();
            for q in p.pipes.iter().filter(|q| q.from.0 == p.first(Vessel).unwrap().id || q.to.0 == p.first(Vessel).unwrap().id) {
                let way = p.path(q);
                println!("{f:?} {:?}: {way:?}", c.role(q.id).0);
                assert!(way.windows(2).all(|s| (s[0][0] - s[1][0]).abs() < 0.5 || (s[0][1] - s[1][1]).abs() < 0.5));
            }
        }
    }
    /// Dawny gotowiec PWR po wczytaniu wyglada jak dzisiejszy, a przesuniety przez gracza zostaje tam, gdzie byl, i tez dziala.
    #[test]
    fn dawny_pwr_dostaje_nowa_rure_zrzutowa() {
        const OLD: &str = include_str!("../tests/pwr-stary.json");
        let (raw, new): (Plan, _) = (serde_json::from_str(OLD).unwrap(), Plan::ready(Fuel::Pwr));
        let sort = |p: &Plan| { let mut v = p.items.clone(); v.sort_by_key(|i| i.id); v };
        let old = Plan::load(OLD).unwrap();
        assert_ne!(sort(&raw), sort(&new));
        assert_eq!((sort(&old), &old.pipes), (sort(&new), &new.pipes));
        assert_eq!(old, Plan::load(&old.save()).unwrap());
        // Moc pompy ustawiona przez gracza zostaje.
        let mut own = raw.clone();
        own.item_mut(21).unwrap().power = 1.2;
        let back = Plan::load(&serde_json::to_string(&own).unwrap()).unwrap();
        assert!(back.item(21).unwrap().power == 1.2 && back.item(26) == new.item(26));
        for id in [5, 26, 44] {
            let mut own = raw.clone();
            own.item_mut(id).unwrap().at[0] += 5.0;
            let back = Plan::load(&serde_json::to_string(&own).unwrap()).unwrap();
            assert_eq!((back.items, back.pipes), (own.items.clone(), own.pipes.clone()));
            assert!(own.check().ready() && own.check().relief, "{id}");
        }
    }
    /// Pekniecie jednej rury wtrysku zostawia drugi, bo wchodzi z innej strony.
    #[test]
    fn drugi_wtrysk_ma_wlasna_droge() {
        for n in (0..ORDERS.len()).filter(|n| BOTH.contains(&ORDERS[*n].fuel) && ORDERS[*n].cases.contains(&crate::trial::Case::Pumps)) {
            let p = crate::order::tests::solved(n);
            let (c, v) = (p.check(), p.first(Vessel).unwrap().id);
            let ends: Vec<usize> = c.chains.iter().filter(|x| x.role == Role::Injection).flat_map(|x| x.pipes.iter()).flat_map(|q| { let q = p.pipes.iter().find(|p| p.id == q.0).unwrap(); [q.from, q.to] }).filter(|e| e.0 == v).map(|e| e.1).collect();
            assert!(ends.contains(&2) && ends.contains(&3), "{}: {ends:?}", ORDERS[n].name);
        }
    }
    /// Stabilizator PWR laczy sie z goraca rura, takze w zleceniach.
    #[test]
    fn stabilizator_w_goracej_rurze() {
        let p = Plan::preset(Fuel::Pwr);
        let c = p.check();
        let of = |r: Role| c.chains.iter().find(|c| c.role == r).unwrap();
        assert!(of(Role::Surge).pipes.iter().any(|a| of(Role::HotLeg).pipes.iter().any(|b| a.0 == b.0)));
        assert!(p.pipes.iter().all(|q| ![q.from, q.to].contains(&(p.first(Vessel).unwrap().id, 4))));
    }
}
