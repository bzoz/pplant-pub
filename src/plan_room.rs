//! Miejsce na rysunku: co na co wchodzi i jak sasiedzi ustepuja elementowi, ktory urosl.
//!
//! Na zewnatrz obudowy rozsuwa sie caly rysunek po jednej stronie szczeliny, wiec hala maszyn jedzie w calosci, a rury razem z nia.
//! W obudowie ustepuje tylko to, na co cos weszlo, a gdy brakuje miejsca, rosnie obudowa. W gore ucieka to, co stoi wyzej.

use super::*;

/// Najwiekszy odstep, ktorego sasiad pilnuje, gdy cos do niego rosnie. Kto stal blizej, zostaje tak samo blisko.
const GAP: f32 = 20.0;
/// Suwnica wisi wyzej, bo pod nia miesci sie jeszcze podpis obudowy.
const ABOVE: f32 = 40.0;
/// Miedzy sciana obudowy a tym, przez co ona rosnie.
const LINING: f32 = 20.0;

/// Pary, ktore maja na siebie zachodzic: pierwszy element nalezy do drugiego.
const NESTED: [(Kind, Kind); 5] = [(Core, Vessel), (Core, Pool), (Lid, Vessel), (Lid, Pool), (Core, Reflector)];

type Box4 = [f32; 4];

impl Plan {
    /// Czy te dwa elementy moga zachodzic na siebie z zalozenia.
    fn nested(&self, a: &Item, b: &Item) -> bool {
        let one = |a: &Item, b: &Item| NESTED.contains(&(a.kind, b.kind))
            // Obudowa miesci w sobie reszte. Zawor i rozgalezienie moga stac takze w jej scianie, bo przechodzi tamtedy rura.
            || b.kind == Containment && (a.inside(b) || matches!(a.kind, Valve | Relief | Joint));
        one(a, b) || one(b, a)
    }
    /// Prostokaty elementu: walczak i podziemie RBMK licza sie do reaktora.
    fn parts(i: &Item) -> Vec<Box4> {
        std::iter::once(i.bounds()).chain(crate::rbmk::Body::of(i).into_iter().flat_map(|b| b.annex())).collect()
    }
    fn span(i: &Item) -> Box4 {
        Plan::parts(i).into_iter().reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]).unwrap()
    }
    /// Pary elementow, ktore wchodza na siebie, chociaz nie powinny.
    pub fn clashes(&self) -> Vec<(u32, u32)> {
        let all: Vec<(&Item, Vec<Box4>)> = self.items.iter().map(|i| (i, Plan::parts(i))).collect();
        let mut out = vec![];
        for (n, (a, p)) in all.iter().enumerate() { for (b, q) in &all[n + 1..] {
            if p.iter().any(|p| q.iter().any(|q| touch(*p, *q))) && !self.nested(a, b) { out.push((a.id, b.id)) }
        } }
        out
    }
    /// Robi miejsce po zmianie elementu `id`: to, co przedtem stalo osobno, a teraz na siebie wchodzi, odsuwa sie. `was` to rysunek sprzed zmiany.
    /// Co zachodzilo na siebie juz wtedy, zostaje, bo tak ustawil to gracz.
    pub(super) fn part(&mut self, was: &Plan, id: u32) {
        // Na okrecie i w warsztacie nie ma dokad sie rozsunac.
        if self.hull.is_some() || self.bench.is_some() || self.space() { return }
        let old = was.clashes();
        let known = |a: u32, b: u32| old.contains(&(a, b)) || old.contains(&(b, a));
        // Co i w ktora strone juz odsunieto w obudowie: gdy trzeba by z powrotem, ustepuje to, co stoi dalej od reaktora.
        let mut sent = vec![];
        self.overhead(was, id);
        for _ in 0..60 {
            // Duze czesci najpierw: z nimi rusza sie zwykle takze armatura.
            let mut all = self.crowded(was);
            all.retain(|&(a, b)| !known(a, b));
            all.sort_by_key(|&(a, b)| [a, b].iter().filter(|&&i| self.item(i).is_some_and(|i| i.kind.fitting())).count());
            if !all.into_iter().any(|(a, b)| self.separate(was, id, a, b, &mut sent)) { break }
        }
        self.align(was);
        self.elbows(was);
    }
    /// Element urosl w gore: rury, ktore wchodza do niego z gory, biegna dalej nad nim, a nie przez niego.
    fn overhead(&mut self, was: &Plan, id: u32) {
        let (Some(a), Some(b)) = (was.item(id).map(|i| i.bounds()[1]), self.item(id).cloned()) else { return };
        let y = ((b.bounds()[1] - 20.0) / SNAP).floor() * SNAP;
        if b.bounds()[1] >= a || b.kind == Containment { return }
        let low = |v: f32| v > y && v <= a;
        for (n, _) in b.sockets().enumerate().filter(|s| s.1.dir[1] < 0.0) {
            let mut at = Some((id, n));
            // Przez zawor albo pompe na poziomym kawalku rura idzie dalej.
            while let Some(e) = at.take() {
                let Some(k) = self.pipes.iter().position(|q| q.from == e || q.to == e) else { break };
                let far = if self.pipes[k].from == e { self.pipes[k].to } else { self.pipes[k].from };
                for v in self.pipes[k].via.iter_mut().filter(|v| low(v[1])) { v[1] = y }
                let Some(g) = self.item_mut(far.0).filter(|g| g.kind.inline() && g.rot % 2 == 0 && low(g.center()[1])) else { break };
                g.at[1] += y - g.center()[1];
                at = Some((far.0, 1 - far.1));
            }
        }
    }
    /// Rozgalezienie, ktore stalo na wprost przylacza, dalej tam stoi: jedzie wzdluz rury, od ktorej odchodzi.
    fn align(&mut self, was: &Plan) {
        for q in was.pipes.iter().filter(|q| q.via.is_empty()) { for (e, o) in [(q.from, q.to), (q.to, q.from)] {
            let (Some(a), Some(b), Some(c), Some(d)) = (was.end(e), was.end(o), self.end(e), self.end(o)) else { continue };
            let k = if a.dir[0] != 0.0 { 1 } else { 0 };
            let off = c.at[k] - d.at[k];
            if self.item(o.0).is_none_or(|j| j.kind != Joint) || (a.at[k] - b.at[k]).abs() > 1.0 || off.abs() < 1.0 || off.abs() > 60.0 { continue }
            // Tylko po prostej: pozostale rury rozgalezienia musza isc w te sama strone, w ktora ono jedzie.
            let along = |p: &Pipe| [p.from, p.to].into_iter().filter(|x| x.0 == o.0 && x.1 != o.1).all(|x| DIRS[x.1][k] != 0.0);
            if !self.pipes.iter().all(along) { continue }
            let mut p = self.clone();
            p.item_mut(o.0).unwrap().at[k] += off;
            if p.clashes().len() <= self.clashes().len() { *self = p }
        } }
    }
    /// Pary, ktore na siebie wchodza albo stoja za blisko w porownaniu z `was`.
    fn crowded(&self, was: &Plan) -> Vec<(u32, u32)> {
        let mut out = self.clashes();
        for (n, a) in self.items.iter().enumerate() { for b in &self.items[n + 1..] {
            if a.kind.fitting() || b.kind.fitting() || out.contains(&(a.id, b.id)) || self.nested(a, b) { continue }
            let (Some(p), Some(q)) = (was.item(a.id), was.item(b.id)) else { continue };
            let (p, q, r, s) = (Plan::span(p), Plan::span(q), Plan::span(a), Plan::span(b));
            let Some((k, gap)) = apart(p, q) else { continue };
            let o = 1 - k;
            let now = (r[k].max(s[k]) - r[k + 2].min(s[k + 2])).max(0.0);
            if r[o] < s[o + 2] && s[o] < r[o + 2] && now < gap.min(most(a, b)) - 0.5 { out.push((a.id, b.id)) }
        } }
        out
    }
    /// Odsuwa od siebie te dwa elementy. Mowi, czy cos sie ruszylo.
    fn separate(&mut self, was: &Plan, id: u32, a: u32, b: u32, sent: &mut Vec<(u32, bool)>) -> bool {
        let (Some(a), Some(b)) = (self.item(a).cloned(), self.item(b).cloned()) else { return false };
        let house = self.first(Containment).cloned();
        // Nowy podgrzewacz nalezy do hali maszyn, nawet gdy w polowie stanal na scianie obudowy.
        let within = |i: &Item| (i.kind != Heater || was.item(i.id).is_some()) && house.as_ref().is_some_and(|h| h.id != i.id && was.item(i.id).unwrap_or(i).within(was.item(h.id).unwrap_or(h)));
        // Cos z obudowy wyszlo za jej sciane: obudowa rosnie. Gdy to ja zmniejszono, zostaje tak, jak chcial gracz.
        if let Some((h, i)) = [(&a, &b), (&b, &a)].into_iter().find(|(h, i)| h.kind == Containment && within(i)) {
            return id != h.id && self.widen(h.id, i.bounds());
        }
        let before = |i: &Item| was.item(i.id).map_or(Plan::span(i), Plan::span);
        let (p, q, r, s) = (before(&a), before(&b), Plan::span(&a), Plan::span(&b));
        let over = |k: usize| r[k + 2].min(s[k + 2]) - r[k].max(s[k]);
        // Rozsuwaja sie tam, gdzie przedtem byla miedzy nimi przerwa.
        let k = match apart(p, q) { Some((k, _)) => k, None => (over(1) < over(0) && a.kind != Heater && b.kind != Heater) as usize };
        let gap = apart(p, q).map_or(0.0, |x| x.1.min(most(&a, &b)));
        // `lo` stoi z lewej albo wyzej.
        let first = p[k] + p[k + 2] <= q[k] + q[k + 2];
        let (lo, hi) = if first { (&a, &b) } else { (&b, &a) };
        let d = ((over_edge(lo, hi, k) + gap) / SNAP - 0.01).ceil() * SNAP;
        if d <= 0.0 { return false }
        let inner = within(&a) && within(&b);
        // Suwnica jest nad wszystkim, wiec zawsze ustepuje w gore.
        if k == 1 || [a.kind, b.kind].contains(&Crane) {
            let up = if hi.kind == Crane { hi } else { lo };
            if up.kind == Crane && k == 0 { let d = ((Plan::span(up)[3] - Plan::span(if up.id == lo.id { hi } else { lo })[1]) / SNAP).ceil() * SNAP; return self.lift_up(was, up.id, d) }
            // Armatura pod elementem, ktory urosl, schodzi w dol.
            if hi.kind.fitting() && !lo.kind.fitting() && lo.kind != Crane { return self.nudge(hi.id, 1, d) }
            return self.lift_up(was, up.id, d);
        }
        let heart = was.first(Vessel).or(was.first(Pool)).or(was.first(Core)).map_or(0.0, |i| i.center()[0]);
        let away = (before(lo)[2] + before(hi)[0]) / 2.0 >= heart;
        if inner || a.kind.fitting() && b.kind.fitting() {
            let c = |i: u32| self.item(i).map_or(0.0, |i| i.center()[0]);
            let right = if lo.id == id { true } else if hi.id == id { false } else if hi.kind.fitting() != lo.kind.fitting() { hi.kind.fitting() } else { c(hi.id) >= c(id) };
            let who = |right: bool| if right { hi.id } else { lo.id };
            let right = if sent.contains(&(who(right), !right)) { away } else { right };
            sent.push((who(right), right));
            return self.nudge(who(right), 0, if right { d } else { -d });
        }
        // Reaktor stoi w miejscu, a rozsuwa sie to, co jest dalej od niego.
        self.spread(was, if away { lo } else { hi }, if away { hi } else { lo }, if away { 1.0 } else { -1.0 }, d);
        true
    }
    /// Robi szczeline szerokosci `d` za elementem `fixed`: wszystko, co stoi dalej w strone `s`, odsuwa sie razem z rurami.
    fn spread(&mut self, was: &Plan, fixed: &Item, pushed: &Item, s: f32, d: f32) {
        let old = |i: &Item| was.item(i.id).map_or(Plan::span(i), Plan::span);
        // Bliska i daleka strona, liczone w kierunku ruchu.
        let ends = |b: Box4| if s > 0.0 { [b[0], b[2]] } else { [-b[2], -b[0]] };
        let (cut, mate) = (ends(old(fixed))[1] - 1.0, ends(old(pushed)));
        let house = was.first(Containment).cloned();
        let goes = |i: &Item| {
            let e = ends(old(i));
            // Skraplacz pod turbina zostaje pod nia, chociaz siega przed szczeline.
            let under = !i.kind.fitting() && !matches!(i.kind, Crane | Containment | Core | Vessel | Lid | Pool) && e[0] < cut && e[1] > cut && e[0] < mate[1] && mate[0] < e[1];
            i.id != fixed.id && (i.id == pushed.id || e[0] >= cut || under && !house.as_ref().is_some_and(|h| i.within(h)))
        };
        let ids: Vec<u32> = self.items.iter().filter(|i| goes(i)).map(|i| i.id).collect();
        for i in &mut self.items {
            if i.kind == Crane {
                // Tor zostaje nad tym samym: odsuwaja sie tylko jego konce.
                let b = was.item(i.id).unwrap_or(i).bounds();
                if ends(b)[1] >= cut && ends(b)[0] < cut { i.size[0] += d; if s < 0.0 { i.at[0] -= d } } else if ends(b)[0] >= cut { i.at[0] += s * d }
            } else if ids.contains(&i.id) { i.at[0] += s * d }
        }
        for q in &mut self.pipes {
            let w = was.pipes.iter().find(|w| w.id == q.id && w.via.len() == q.via.len());
            for (n, v) in q.via.iter_mut().enumerate() { if w.map_or(v[0], |w| w.via[n][0]) * s >= cut { v[0] += s * d } }
        }
    }
    /// Podnosi element, a z turbina wszystko, co stoi na jej wale.
    fn lift_up(&mut self, was: &Plan, id: u32, d: f32) -> bool {
        let shaft = |k: Kind| matches!(k, Turbine | LowTurbine | Generator);
        let on = self.item(id).is_some_and(|i| shaft(i.kind)) && was.first(Turbine).is_some();
        for i in &mut self.items { if i.id == id || on && shaft(i.kind) { i.at[1] -= d } }
        true
    }
    fn nudge(&mut self, id: u32, k: usize, d: f32) -> bool {
        self.item_mut(id).map(|i| i.at[k] += d).is_some()
    }
    /// Powieksza obudowe tak, zeby zmiescil sie w niej ten prostokat. Dno zostaje na miejscu.
    fn widen(&mut self, id: u32, b: Box4) -> bool {
        let was = self.clone();
        let Some(h) = self.item_mut(id) else { return false };
        let a = h.bounds();
        let (down, up) = (|v: f32| (v / SNAP).floor() * SNAP, |v: f32| (v / SNAP).ceil() * SNAP);
        let n = [if b[0] < a[0] { down(b[0] - LINING) } else { a[0] }, if b[1] < a[1] { down(b[1] - LINING) } else { a[1] }, if b[2] > a[2] { up(b[2] + LINING) } else { a[2] }];
        if n == [a[0], a[1], a[2]] { return false }
        (h.at, h.size) = ([n[0], n[1]], [n[2] - n[0], a[3] - n[1]]);
        self.trail(&was);
        true
    }
}
/// Odstep, ktorego te dwa elementy pilnuja.
fn most(a: &Item, b: &Item) -> f32 {
    if a.kind == Crane || b.kind == Crane { ABOVE } else { GAP }
}
/// Os, na ktorej te prostokaty stoja osobno, i odstep na niej. W poziomie, gdy stoja osobno na obu.
fn apart(p: Box4, q: Box4) -> Option<(usize, f32)> {
    (0..2).map(|k| (k, p[k].max(q[k]) - p[k + 2].min(q[k + 2]))).filter(|x| x.1 >= -0.5).max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| (x.0, x.1.max(0.0)))
}
/// Jak gleboko `lo` wchodzi na `hi`, liczac od jego dalszego brzegu; ujemne to odstep.
fn over_edge(lo: &Item, hi: &Item, k: usize) -> f32 {
    Plan::span(lo)[k + 2] - Plan::span(hi)[k]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::order::{begin, later, tests::solved, ORDERS};

    fn names(p: &Plan) -> Vec<String> {
        p.clashes().into_iter().map(|(a, b)| { let (a, b) = (p.item(a).unwrap(), p.item(b).unwrap()); let o = { let (x, y) = (a.bounds(), b.bounds()); [x[2].min(y[2]) - x[0].max(y[0]), x[3].min(y[3]) - x[1].max(y[1])] }; format!("{:?}+{:?} {:?}", a.kind, b.kind, o.map(|v| v.round())) }).collect()
    }
    fn slide(p: &mut Plan, id: u32, n: usize, to: f32) {
        loop {
            let Some(now) = p.item(id).map(|i| i.size[n]) else { return };
            if (now - to).abs() < 1.0 { return }
            p.resize(id, n, if to > now { (now + SNAP).min(to) } else { (now - SNAP).max(to) });
        }
    }
    /// Suwaki od `small` do wymiarow z `big`, od czesci numer `turn`.
    fn grown(small: &Plan, big: &Plan, turn: usize) -> Plan {
        let mut list: Vec<(u32, [f32; 2])> = small.items.iter().filter(|i| !i.kind.inline()).filter_map(|i| Some((i.id, big.first(i.kind)?.size))).collect();
        let half = turn % list.len();
        list.rotate_left(half);
        let mut p = small.clone();
        for (id, to) in list { for n in 0..2 { slide(&mut p, id, n, to[n]) } }
        // Nowe czesci gracz stawia na koncu: modul wskakuje na wal, a podgrzewacz w rure.
        if let (Some(m), None, Some(t)) = (big.first(LowTurbine), p.first(LowTurbine), p.first(Turbine).cloned()) {
            let id = p.add(LowTurbine, [t.at[0] + t.size[0] + 20.0, t.at[1]]);
            assert!(p.mount(id));
            for n in 0..2 { slide(&mut p, id, n, m.size[n]) }
        }
        if let (Some(h), None) = (big.first(Heater), p.first(Heater)) { p.warm_up(h.size) }
        p
    }
    fn check(bad: &mut Vec<String>, what: &str, p: &Plan) {
        bad.extend(names(p).into_iter().map(|t| format!("{what}: {t}")));
        assert!(p.check().ready(), "{what}: {:?}", p.check().notes);
    }
    /// Gotowce, poczatki zlecen i wzorcowe elektrownie.
    #[test]
    fn nic_nie_wchodzi_na_nic_na_poczatku() {
        let mut bad = vec![];
        for f in Fuel::ALL { bad.extend(names(&Plan::ready(f)).into_iter().map(|t| format!("{f:?}: {t}"))) }
        for n in 0..ORDERS.len() { check(&mut bad, &format!("poczatek {n}"), &begin(n)); check(&mut bad, &format!("wzor {n}"), &solved(n)) }
        assert!(bad.is_empty(), "{bad:#?}");
    }
    /// Kazde zlecenie zbudowane suwakami w kazdej kolejnosci czesci, a potem ta sama elektrownia rozbudowana do nastepnego.
    #[test]
    fn rozbudowa_robi_miejsce() {
        let bad = std::thread::scope(|s| (0..ORDERS.len()).map(|n| s.spawn(move || {
            let (mut bad, a, b) = (vec![], begin(n), solved(n));
            let first = grown(&a, &b, 0);
            for turn in 0..a.items.len() {
                check(&mut bad, &format!("{n}, kolejnosc {turn}"), &grown(&a, &b, turn));
                if let Some(m) = later(n) { check(&mut bad, &format!("{n} -> {m}, kolejnosc {turn}"), &grown(&first, &solved(m), turn)) }
            }
            bad
        })).collect::<Vec<_>>().into_iter().flat_map(|t| t.join().unwrap()).collect::<Vec<_>>());
        assert!(bad.is_empty(), "{bad:#?}");
    }
    /// Kazdy suwak z osobna: do cwierci wiecej i do konca, krokami i jednym ruchem.
    #[test]
    fn kazdy_suwak_robi_miejsce() {
        let bad = std::thread::scope(|s| (0..ORDERS.len()).map(|n| s.spawn(move || {
            let mut bad = vec![];
            for old in [begin(n), solved(n)] { for i in old.items.iter().filter(|i| !i.kind.fitting()) { for side in 0..2 { for to in [1.25 * i.size[side], 2.2 * i.kind.size()[side]] {
                let to = (to / SNAP).round() * SNAP;
                if to <= i.size[side] { continue }
                let mut p = old.clone();
                slide(&mut p, i.id, side, to);
                bad.extend(names(&p).into_iter().map(|t| format!("{n} {:?} {side} do {to}: {t}", i.kind)));
                let mut p = old.clone();
                p.resize(i.id, side, to);
                bad.extend(names(&p).into_iter().map(|t| format!("{n} {:?} {side} naraz do {to}: {t}", i.kind)));
            } } } }
            bad
        })).collect::<Vec<_>>().into_iter().flat_map(|t| t.join().unwrap()).collect::<Vec<_>>());
        assert!(bad.is_empty(), "{bad:#?}");
    }
    /// Zapisany projekt, w ktorym cos juz na siebie wchodzi, wczytuje sie bez zmian. O basenie mowi uwaga, a „Dopasuj” go odstawia.
    #[test]
    fn stary_zapis_zostaje_a_basen_da_sie_odstawic() {
        let text = include_str!("../tests/bwr-1381.json");
        let (p, raw): (Plan, Plan) = (Plan::load(text).unwrap(), serde_json::from_str(text).unwrap());
        assert!(p.items == raw.items && p.pipes == raw.pipes);
        let on = |p: &Plan| p.clashes().iter().any(|&(a, b)| [a, b].iter().any(|&i| p.item(i).unwrap().kind == Store));
        let k = p.check().spec.unwrap();
        assert!(on(&p) && crate::refuel::notes(&p, &k).iter().any(|n| n.brief == "basen wchodzi na inne części"));
        let q = crate::refuel::fit(&p, &k).unwrap();
        assert!(!on(&q) && crate::refuel::notes(&q, &k).is_empty());
    }
    /// Podpisy po rozbudowie na komputerze i na telefonie w obu ukladach: nie leza na sobie, na tabliczkach ani na cudzych czesciach,
    /// a najwazniejszy, turbiny, widac zawsze, gdy widac ja sama.
    #[test]
    fn podpisy_po_rozbudowie() {
        use crate::app::{App, Input};
        let part = |a: Box4, b: Box4| { let side = |n: usize| (a[n + 2].min(b[n + 2]) - a[n].max(b[n])).max(0.0); side(0) * side(1) / ((a[2] - a[0]) * (a[3] - a[1])) };
        let look = |n: usize| {
            let p = grown(&begin(n), &solved(n), 0);
            let mut all = vec![(format!("wzor {n}"), solved(n))];
            if let Some(m) = later(n) { all.push((format!("{n} -> {m}"), grown(&p, &solved(m), 0))) }
            all.push((format!("{n}"), p));
            let mut bad = vec![];
            for (name, plan) in &all { for (w, h, dpi) in [(1600.0, 900.0, 1.0), (1920.0, 1080.0, 1.0), (1080.0, 2340.0, 3.0), (2340.0, 1080.0, 3.0)] { for (run, real) in [(false, false), (true, false), (true, true)] {
                let mut a = App::new();
                a.folder = std::env::temp_dir().join("elektrownia-podpisy-rozbudowa");
                a.dpi = dpi;
                a.open(plan.clone());
                a.real = real;
                if run { a.start() }
                for _ in 0..3 { a.frame(&Input { mouse: [-1.0e6; 2], ..Default::default() }, w, h, 1.0 / 60.0); }
                let (names, busy) = (a.paint().names.clone(), a.paint().busy.clone());
                let mut say = |t: String| bad.push(format!("{name}, {w}x{h}, praca {run}, realistyczny {real}: {t}"));
                for (k, p) in names.iter().enumerate() {
                    for q in &names[k + 1..] { if part(p.0, q.0) > 0.0 { say(format!("{} na podpisie {}", p.1, q.1)) } }
                    for b in &busy { if part(p.0, *b) > 0.03 { say(format!("{} na tabliczce", p.1)) } }
                    // Walczak i basen pod blokiem sa czescia reaktora RBMK.
                    if !a.plan.items.iter().any(|i| i.kind.name() == p.1) { continue }
                    // Wytwornica stoi w obudowie tuz za wyzszym stabilizatorem. Jest za wazna, zeby zniknac, wiec tylko jej podpis moze na nim lezec.
                    let known = |k: Kind| k == Containment || (k == Pressurizer && p.1 == Boiler.name());
                    for i in a.plan.items.iter().filter(|i| !known(i.kind) && i.kind.name() != p.1) {
                        let b = i.bounds();
                        let (u, v) = (a.screen([b[0], b[1]], w, h), a.screen([b[2], b[3]], w, h));
                        if part(p.0, [u[0], u[1], v[0], v[1]]) > 0.31 { say(format!("{} na czesci {:?}", p.1, i.kind)) }
                    }
                }
                // W oknie 1600 na 900 pismo podpisow byloby za male, wiec gra ich nie rysuje.
                let c = a.screen(a.plan.first(Turbine).unwrap().center(), w, h);
                if w != 1600.0 && c[0] > 0.0 && c[0] < w && !names.iter().any(|n| n.1 == Turbine.name()) { say("nie ma podpisu turbiny".into()) }
            } } }
            bad
        };
        let bad: Vec<String> = std::thread::scope(|s| (0..ORDERS.len()).map(|n| s.spawn(move || look(n))).collect::<Vec<_>>().into_iter().flat_map(|t| t.join().unwrap()).collect());
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
