//! Powiekszanie: element rosnie, a to, co do niego nalezy, idzie za nim. Rdzen zostaje w srodku zbiornika, generator na wale,
//! a pompy i zawory przy scianie, ktora sie przesunela.

use super::*;

/// Element z takim odstepem od sciany stoi jeszcze przy niej [jednostki rysunku].
const NEAR: f32 = 60.0;

impl Plan {
    /// Zmienia szerokosc (0) albo wysokosc (1) elementu na `v`.
    pub fn resize(&mut self, id: u32, n: usize, v: f32) {
        let was = self.clone();
        let shaft = self.item(id).and_then(|g| self.items.iter().filter(|t| matches!(t.kind, Turbine | LowTurbine)).find(|t| follows(t, g, t.flip)).map(|t| t.flip));
        let Some(i) = self.item_mut(id) else { return };
        // Rosnie od dolu i od srodka, zeby nie uciekal z miejsca.
        i.at[n] -= match i.kind {
            LowTurbine if n == 1 => AXLE * (v - i.size[1]),
            LowTurbine => if i.flip { v - i.size[0] } else { 0.0 },
            Turbine => (v - i.size[n]) / 2.0,
            // Generator zostaje na wale tuz za turbina.
            Generator if n == 1 && shaft.is_some() => (v - i.size[1]) / 2.0,
            Generator if shaft.is_some() => if shaft == Some(true) { v - i.size[0] } else { 0.0 },
            _ if n == 1 => v - i.size[1],
            _ => ((v - i.size[n]) / 2.0 / SNAP).round() * SNAP,
        };
        i.size[n] = v;
        self.follow(&was, id);
    }
    /// Zmienia element z rogu: nowe miejsce i wielkosc.
    pub fn stretch(&mut self, id: u32, at: V2, size: V2) {
        let was = self.clone();
        let Some(i) = self.item_mut(id) else { return };
        (i.at, i.size) = (at, size);
        self.follow(&was, id);
    }
    fn follow(&mut self, was: &Plan, id: u32) {
        let (Some(a), Some(b)) = (was.item(id).cloned(), self.item(id).cloned()) else { return };
        match b.kind {
            Turbine | LowTurbine => self.drag_shaft(was, &a, &b),
            Core | Vessel => self.nest(was, &a, &b),
            _ => {}
        }
        self.trail(was);
        self.budge(was, &a, &b);
        self.part(was, id);
        self.sink(was);
    }
    /// Wszystko, co stoi na wale dalej, zostaje na nim w tej samej odleglosci.
    fn drag_shaft(&mut self, was: &Plan, a: &Item, b: &Item) {
        let (mut last, mut at) = (a.clone(), [far(b, a.flip) - far(a, a.flip), axle(b) - axle(a)]);
        for k in [LowTurbine, Generator] {
            let Some(g) = was.items.iter().find(|g| g.kind == k && g.id != a.id && follows(&last, g, a.flip)) else { continue };
            // Generator, ktory zostal o krok nizej albo wyzej, tez wraca na wal.
            at[1] += axle(&last) - axle(g);
            if let Some(i) = self.item_mut(g.id) { i.at = [g.at[0] + at[0], g.at[1] + at[1]] }
            last = g.clone();
        }
    }
    /// Rdzen zostaje w srodku zbiornika, a pokrywa na jego brzegu.
    fn nest(&mut self, was: &Plan, a: &Item, b: &Item) {
        let (Some(c), Some(v)) = (self.first(Core).cloned(), self.first(Vessel).cloned()) else { return };
        if (was.first(Core).map_or(0.0, |c| c.center()[0]) - was.first(Vessel).map_or(0.0, |v| v.center()[0])).abs() <= SNAP { self.item_mut(c.id).unwrap().at[0] = v.center()[0] - c.size[0] / 2.0 }
        // W RBMK gorna plyta lezy na samym graficie.
        if b.kind == Core && v.drum { crate::rbmk::cover(self) }
        if b.kind == Vessel {
            let top = b.at[1] - a.at[1];
            for l in self.items.iter_mut().filter(|l| l.kind == Lid && (l.at[1] + l.size[1] - a.at[1]).abs() < NEAR && (l.center()[0] - a.center()[0]).abs() < NEAR) { l.at = [b.center()[0] - l.size[0] / 2.0, l.at[1] + top] }
        }
    }
    /// Pompa albo zawor tuz przy scianie, ktora urosla, odsuwa sie razem z nia.
    fn budge(&mut self, was: &Plan, a: &Item, b: &Item) {
        let (p, q) = (a.bounds(), b.bounds());
        for i in self.items.iter_mut().filter(|i| i.kind.inline()) {
            let Some(w) = was.item(i.id).filter(|w| w.at == i.at).map(|w| w.bounds()) else { continue };
            // Co stoi w srodku albo daleko, zostaje.
            if !touch(w, q) || touch(w, p) { continue }
            for n in 0..2 {
                if w[n] >= p[n + 2] { i.at[n] += q[n + 2] - p[n + 2]; break }
                if w[n + 2] <= p[n] { i.at[n] += q[n] - p[n]; break }
            }
        }
    }
    /// Pompa, ktora przez te zmiane znalazla sie nad lustrem wody, schodzi tak nisko, zeby znow go siegala.
    fn sink(&mut self, was: &Plan) {
        let deep = |p: &Motor| p.need <= if p.of == Circle::Feed { LOW } else { 1.0 } || p.of == Circle::Basin;
        let fine: Vec<u32> = was.check().pumps.iter().filter(|p| deep(p)).map(|p| p.id).collect();
        for _ in 0..30 {
            let dry: Vec<u32> = self.check().pumps.iter().filter(|p| !deep(p) && fine.contains(&p.id)).map(|p| p.id).collect();
            if dry.is_empty() { return }
            for id in dry { self.item_mut(id).unwrap().at[1] += SNAP }
        }
    }
    /// O ile poszerzyc albo podwyzszyc obudowe, zeby wytrzymala najwiekszy wyciek [m]. Brak, gdy juz wystarcza.
    pub fn snugger(&self, k: &Spec) -> Option<[f32; 2]> {
        let b = self.first(Containment).filter(|_| k.cramped())?;
        let used = (b.size[0] * b.size[0] * b.size[1]) as f64 - self.spare_room(b, b.size);
        // Potrzebna objetosc razem z tym, co w obudowie stoi.
        let want = (used + self.spare_room(b, b.size) * k.snug() / k.house * 1.001) as f32;
        let up = |v: f32| (v / SNAP).ceil() * SNAP;
        Some([up((want / b.size[1]).sqrt() - b.size[0]), up(want / b.size[0].powi(2) - b.size[1])].map(|v| v / self.unit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::order::{begin, tests::solved, CITY, ORDERS, TOWN};
    use crate::plan::Level::Good;

    /// Suwaki ida po kolei przez wszystkie wartosci od `small` do wymiarow z `big`; `turn` zmienia kolejnosc czesci.
    fn grown(small: &Plan, big: &Plan, turn: usize) -> Plan {
        let mut list: Vec<(u32, [f32; 2])> = small.items.iter().filter(|i| !i.kind.inline()).filter_map(|i| Some((i.id, big.first(i.kind)?.size))).collect();
        let half = turn % list.len();
        list.rotate_left(half);
        let mut p = small.clone();
        for (id, to) in list { for n in 0..2 { loop {
            let now = p.item(id).unwrap().size[n];
            if (now - to[n]).abs() < 1.0 { break }
            p.resize(id, n, if to[n] > now { (now + SNAP).min(to[n]) } else { (now - SNAP).max(to[n]) });
        } } }
        p
    }
    /// Rozbudowa z 515 na 1350 MW samymi suwakami, w dowolnej kolejnosci: nic nie wymaga potem przestawiania.
    #[test]
    fn rozbudowa_bez_poprawiania() {
        let (small, big) = (solved(TOWN), solved(CITY));
        for turn in 0..small.items.len() {
            let p = grown(&small, &big, turn);
            let c = p.check();
            assert!(c.output().unwrap().mw >= ORDERS[CITY].mw && c.notes.iter().all(|n| n.0 == Good), "{turn}: {:?} {:?}", c.output(), c.notes);
            let at = |k: Kind| p.first(k).unwrap();
            assert_eq!(at(Core).center()[0], at(Vessel).center()[0], "{turn}: rdzen");
            let (t, g, was) = (at(Turbine), at(Generator), [small.first(Turbine).unwrap(), small.first(Generator).unwrap()]);
            assert!((axle(t) - axle(g)).abs() < 1.0 && (far(t, t.flip) - far(g, !t.flip) - far(was[0], t.flip) + far(was[1], !t.flip)).abs() < 1.0, "{turn}: generator");
            for i in p.items.iter().filter(|i| i.kind.inline()) {
                for m in p.items.iter().filter(|m| matches!(m.kind, Turbine | Condenser | Tower | Generator)) { assert!(!touch(i.bounds(), m.bounds()), "{turn}: {:?} wchodzi na {:?}", i.kind, m.kind) }
            }
        }
    }
    /// W pozostalych zleceniach suwaki tez nie dokladaja uwag o tym, ze cos stoi w zlym miejscu.
    #[test]
    fn powiekszanie_nie_rozsypuje_projektu() {
        for n in 0..ORDERS.len() {
            let (small, big) = (begin(n), solved(n));
            let c = grown(&small, &big, 0).check();
            let old = [small.check(), big.check()];
            for t in c.notes.iter().filter(|t| t.0 != Good && ["Przesuń", "na wale", "wystaje", "poza obudową"].iter().any(|w| t.1.contains(w))) {
                assert!(old.iter().any(|o| o.notes.contains(t)), "{n}: {t:?}");
            }
            assert!(c.ready(), "{n}: {:?}", c.notes);
        }
    }
    /// Turbina, zbiornik i skraplacz o cwierc wieksze: pompy i zawory nie zostaja pod nimi. W HTR turbina najezdzala na zawor pary.
    #[test]
    fn armatura_schodzi_z_drogi() {
        for n in 0..ORDERS.len() { for old in [begin(n), solved(n)] { for k in [Turbine, Vessel, Condenser, Boiler, Generator] {
            let Some((id, size)) = old.first(k).map(|i| (i.id, i.size)) else { continue };
            for side in 0..2 {
                let mut p = old.clone();
                while p.item(id).unwrap().size[side] < 1.25 * size[side] { let v = p.item(id).unwrap().size[side]; p.resize(id, side, v + SNAP) }
                let over = |p: &Plan, i: u32| p.item(i).is_some_and(|i| touch(i.bounds(), p.item(id).unwrap().bounds()));
                for i in old.items.iter().filter(|i| i.kind.inline() && !over(&old, i.id)) { assert!(!over(&p, i.id), "zlecenie {n}, {k:?} {side}: {:?}", i.kind) }
            }
        } } }
    }
    /// Uwaga o obudowie podaje najmniejsza zmiane, ktora wystarcza: pol metra mniej to dalej za malo.
    #[test]
    fn obudowa_mowi_ile_brakuje() {
        for f in [Fuel::Bwr, Fuel::Pwr] {
            let mut p = Plan::preset(f);
            let id = p.first(Containment).unwrap().id;
            assert!(p.snugger(&p.check().spec.unwrap()).is_none());
            // Obudowa nisko nad zbiornikiem, a potem coraz wezsza.
            for n in [1, 0] { for _ in 0..200 {
                if p.check().spec.unwrap().cramped() { break }
                let old = p.clone();
                let now = p.item(id).unwrap().size[n];
                p.resize(id, n, now - SNAP);
                if !p.check().spec.unwrap().contained { p = old; break }
            } }
            assert!(p.check().spec.unwrap().cramped(), "{f:?}: {:?}", p.item(id).unwrap().bounds());
            let more = p.snugger(&p.check().spec.unwrap()).unwrap();
            for n in 0..2 {
                let (now, step) = (p.item(id).unwrap().size[n], more[n] * p.unit);
                let tight = |v: f32| { let mut q = p.clone(); q.resize(id, n, v); q.check().spec.unwrap().cramped() };
                assert!(step > 0.0 && !tight(now + step) && tight(now + step - SNAP), "{f:?} {n}: {more:?}");
            }
        }
    }
}
