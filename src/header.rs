//! CANDU: dwa kolektory nad zbiornikiem moderatora. Grube rury obiegu koncza sie na nich, a z nich cienkie rurki ida do kanalow
//! z paliwem. Goraca woda nigdzie nie wchodzi wiec do zimnego moderatora, choc obie wody dzieli tylko scianka rury.
//! Tu sa same miejsca na rysunku; rysuje je `scene_header.rs`, a wode w nich liczy `flow`.

use crate::paint::V2;
use crate::plan::{Fuel, Item, Kind, Plan, Socket, SNAP};
use crate::plant::Plant;

/// Srednica kolektora od srodka i grubosc jego scianki.
pub const WIDE: f32 = 34.0;
pub const WALL: f32 = 4.0;
/// O ile osie kolektorow leza nad zbiornikiem: goracy wyzej.
const UP: [f32; 2] = [90.0, 40.0];
/// Srednica rurki od kolektora do kanalow.
pub const FEEDER: f32 = 3.4;
/// Numery obrazow wody z `flow`: kolektory i rurki, zawsze najpierw goracy.
pub const LANES: [u8; 2] = [1, 3];
pub const THIN: [u8; 2] = [4, 5];

/// Czy to zbiornik moderatora w reaktorze na ciezka wode.
pub fn has(plan: &Plan, i: &Item) -> bool {
    i.kind == Kind::Vessel && plan.first(Kind::Core).is_some_and(|c| c.fuel == Fuel::Heavy)
}
/// Osie kolektorow od lewej do prawej: goracy i zimny.
pub fn pair(i: &Item) -> [[V2; 2]; 2] {
    let b = i.bounds();
    UP.map(|up| { let y = ((b[1] - up) / SNAP).round() * SNAP; [[b[0], y], [b[2], y]] })
}
/// Przylacze zbiornika przeniesione na koniec kolektora: gorne pary (rura goraca i stabilizator) na goracy, dolne (powrot i wtrysk) na zimny.
pub fn plug(i: &Item, n: usize, s: Socket) -> Socket {
    let [hot, cold] = pair(i);
    let at = match n {
        0 => [(hot[0][0] + hot[1][0]) / 2.0, hot[0][1] - WIDE / 2.0 - WALL],
        1 | 4 => hot[(s.dir[0] > 0.0) as usize],
        _ => cold[(s.dir[0] > 0.0) as usize],
    };
    Socket { at, ..s }
}
/// Kanaly z paliwem, ktore mieszcza sie w okraglym zbiorniku: kolumna, pietro od dolu, srodek. Rdzen CANDU tez jest z grubsza okragly.
pub fn holes(home: &Item, core: &Item, [nx, nz]: [usize; 2]) -> Vec<(usize, usize, V2)> {
    let (b, c, o) = (core.bounds(), core.center(), home.center());
    let (w, h) = (core.size[0] / nx as f32, core.size[1] / nz as f32);
    let most = 0.5 * home.size[0].min(home.size[1]) - 11.0 - 0.5 * w.min(h);
    let near = |p: V2, q: V2| (p[0] - q[0]).hypot(p[1] - q[1]);
    let all = (0..nx).flat_map(|x| (0..nz).map(move |z| (x, z)));
    all.map(|(x, z)| (x, z, [b[0] + (x as f32 + 0.5) * w, b[3] - (z as f32 + 0.5) * h]))
        .filter(|&(.., p)| near(p, o) <= most && ((p[0] - c[0]) / (0.5 * core.size[0] + 3.0)).hypot((p[1] - c[1]) / (0.5 * core.size[1] + 3.0)) <= 1.0)
        .collect()
}
/// Kolumny kanalow: numer, x oraz gorny i dolny kanal. Z tej strony reaktora co druga kolumna oddaje goraca wode, a co druga bierze zimna.
pub fn columns(holes: &[(usize, usize, V2)]) -> Vec<(usize, f32, [f32; 2])> {
    let mut out: Vec<(usize, f32, [f32; 2])> = vec![];
    for &(x, _, p) in holes {
        match out.last_mut() {
            Some(c) if c.0 == x => c.2 = [c.2[0].min(p[1]), c.2[1].max(p[1])],
            _ => out.push((x, p[0], [p[1]; 2])),
        }
    }
    out
}
/// Rurki goracego (0) albo zimnego (1) kolektora ida w dol az tu: do najnizszego kanalu.
pub fn stem(i: &Item, k: usize) -> [V2; 2] {
    let b = i.bounds();
    [[0.0, pair(i)[k][0][1]], [0.0, b[3] - 11.0]]
}
/// Gdzie peka goracy kolektor, gdy cisnienie rozerwie obieg, i w ktora strone leci woda.
pub fn burst(i: &Item) -> (V2, V2) {
    let [a, b] = pair(i)[0];
    ([a[0] + 0.9 * (b[0] - a[0]), a[1] - WIDE / 2.0 - WALL], [0.0, -1.0])
}
/// Czy woda siega jeszcze goracego kolektora.
pub fn wet(plan: &Plan, i: &Item, p: &Plant) -> bool {
    crate::scene::primary_line(plan, i, p).is_none_or(|y| y < pair(i)[0][0][1] + WIDE / 2.0)
}
/// Najwyzsze miejsce, do ktorego siega woda obiegu: strop goracego kolektora.
pub fn top(i: &Item) -> f32 {
    pair(i)[0][0][1] - WIDE / 2.0 + 2.0
}
/// Otwor w koncu kolektora: do niego dochodzi rura.
pub fn mouth(plan: &Plan, i: &Item, n: usize) -> crate::scene::Mouth {
    let (q, long) = (plan.plug(i, n), i.size[0] - 2.0 * WALL);
    let side = if q.dir[0] != 0.0 { WIDE } else { long };
    crate::scene::Mouth { at: q.at, dir: [-q.dir[0], -q.dir[1]], wall: WALL, r: 0.0, from: side / 2.0, side }
}
/// Uklad jak w CANDU 6: rury schodza sie na kolektorach nad reaktorem, a pompa stoi wyzej niz paliwo. Zmieniaja sie same miejsca, bez rozmiarow.
pub fn arrange(p: &mut Plan) {
    let ids = |p: &Plan, k: Kind| p.first(k).map(|i| i.id);
    let (Some(v), Some(c), Some(z), Some(g)) = (ids(p, Kind::Vessel), ids(p, Kind::Core), ids(p, Kind::Pressurizer), ids(p, Kind::Boiler)) else { return };
    for (id, x, low) in [(v, 220.0, 540.0), (c, 220.0, 506.0), (z, 95.0, 230.0), (g, 490.0, 450.0)] {
        let i = p.item_mut(id).unwrap();
        i.at = [x - i.size[0] / 2.0, low - i.size[1]];
    }
    let chains = p.chains();
    let edge = { let i = p.item(v).unwrap(); [i.at[0], i.at[0] + i.size[0]] };
    for c in &chains {
        // Miejsce armatury i zakrety kolejnych rur, zgodnie z biegiem.
        let (gear, bends): (Vec<V2>, Vec<Vec<V2>>) = match c.role {
            crate::plan::Role::ColdLeg => (vec![[edge[1] + 30.0, 370.0]], vec![vec![[edge[1] + 30.0, 490.0]], vec![]]),
            crate::plan::Role::Relief => (vec![[35.0, 340.0]], vec![vec![], vec![[35.0, 560.0]]]),
            crate::plan::Role::Injection => (vec![[-30.0, 470.0], [edge[0] - 20.0, 390.0]], vec![vec![], vec![[-30.0, 530.0], [edge[0] - 20.0, 530.0]], vec![]]),
            crate::plan::Role::Main => (vec![[670.0, 70.0]], vec![vec![[490.0, 70.0]], vec![]]),
            crate::plan::Role::Bypass => (vec![[750.0, 200.0]], vec![vec![[640.0, 200.0]], vec![]]),
            crate::plan::Role::Feed => (vec![[730.0, 460.0]], vec![vec![], vec![[640.0, 460.0]]]),
            _ => continue,
        };
        for (g, at) in c.gear.iter().zip(gear) {
            let i = p.item_mut(g.0).unwrap();
            i.at = [at[0] - i.size[0] / 2.0, at[1] - i.size[1] / 2.0];
            // Pompa obiegowa i zawor wtrysku stoja na pionowych rurach, w ktorych woda idzie w gore.
            if at[1] < 400.0 && at[0] > 60.0 && at[0] < 400.0 { (i.rot, i.flip) = (3, false) }
        }
        for (q, mut via) in c.pipes.iter().zip(bends) {
            if !q.1 { via.reverse() }
            if let Some(q) = p.pipes.iter_mut().find(|x| x.id == q.0) { q.via = via }
        }
    }
}
/// Gotowiec sprzed kolektorow, z pompa pod reaktorem. Kto nic w nim nie przesunal, dostaje nowy uklad, bo w starym rury zachodzilyby na siebie.
pub fn renew(p: &mut Plan) {
    if !p.first(Kind::Vessel).is_some_and(|v| has(p, v)) { return }
    let at = |k: Kind, low: V2| p.items.iter().any(|i| { let b = i.bounds(); i.kind == k && ((b[0] + b[2]) / 2.0 - low[0]).abs() < 0.5 && (b[3] - low[1]).abs() < 0.5 });
    let old = [(Kind::Vessel, [245.0, 525.0]), (Kind::Boiler, [460.0, 450.0]), (Kind::Pressurizer, [105.0, 230.0])].into_iter().all(|(k, low)| at(k, low));
    let pump = p.items.iter().any(|i| i.kind == Kind::Pump && i.center() == [420.0, 500.0]);
    if old && pump { arrange(p) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gotowiec sprzed kolektorow, zapisany z gry.
    const OLD: &str = include_str!("../tests/candu-stary.json");
    /// Stary projekt po wczytaniu wyglada jak nowy gotowiec, a kosztuje i dziala tak samo jak przedtem.
    #[test]
    fn stary_zapis_dostaje_nowy_uklad() {
        let new = Plan::preset(Fuel::Heavy);
        let old = Plan::load(OLD).unwrap();
        let raw: Plan = serde_json::from_str(OLD).unwrap();
        assert_ne!(raw.items, old.items);
        assert_eq!((&old.items, &old.pipes), (&new.items, &new.pipes));
        assert_eq!(crate::order::cost(&raw), crate::order::cost(&new));
        let (a, b) = (raw.check(), new.check());
        assert!(a.ready() && a.notes == b.notes, "{:?} {:?}", a.notes, b.notes);
        let run = |c: &crate::plan::Check| { let mut p = c.plant().unwrap(); p.run(600.0); [p.power(), p.electric, p.primary.p, p.bath.t] };
        assert_eq!(run(&a), run(&b));
        // Przesuniety przez gracza zostaje tam, gdzie byl, i tez dziala.
        let mut own = raw.clone();
        let g = own.first(Kind::Boiler).unwrap().id;
        own.item_mut(g).unwrap().at[0] += 10.0;
        let back = Plan::load(&serde_json::to_string(&own).unwrap()).unwrap();
        assert_eq!(back.items, own.items);
        assert_eq!(run(&back.check()), run(&b));
    }
    /// Kazdy narysowany kanal miesci sie w zbiorniku, takze w mniejszym ze zlecen, i jest ich blisko tylu, ile zostawia kolo.
    #[test]
    fn kanaly_mieszcza_sie_w_zbiorniku() {
        for d in [170.0, 200.0f32] {
            let mut p = Plan::preset(Fuel::Heavy);
            let v = p.first(Kind::Vessel).unwrap().id;
            let v = p.item_mut(v).unwrap();
            v.at = [v.at[0] + (v.size[0] - d) / 2.0, v.at[1] + v.size[1] - d];
            v.size = [d; 2];
            let (v, c) = (p.first(Kind::Vessel).unwrap(), p.first(Kind::Core).unwrap());
            let mesh = p.check().spec.unwrap().grid;
            let all = holes(v, c, mesh);
            let r = 0.36 * (c.size[0] / mesh[0] as f32).min(c.size[1] / mesh[1] as f32);
            for (.., q) in &all { assert!((q[0] - v.center()[0]).hypot(q[1] - v.center()[1]) + r < d / 2.0 - 11.0, "{d} {q:?}") }
            let part = all.len() as f32 / (mesh[0] * mesh[1]) as f32;
            assert!((0.7..0.85).contains(&part) && columns(&all).len() == mesh[0], "{d}: {part}");
        }
    }
    /// Zadna rura gotowca nie wchodzi do zbiornika moderatora: wszystkie koncza sie na kolektorach nad nim.
    #[test]
    fn rury_omijaja_moderator() {
        let p = Plan::preset(Fuel::Heavy);
        let (v, check) = (p.first(Kind::Vessel).unwrap(), p.check());
        for q in &p.pipes {
            let half = crate::scene::pipe_width(check.role(q.id).0) / 2.0 + 3.0;
            for s in p.path(q).windows(2) {
                let c = v.center();
                let near = [0, 1].map(|k| c[k].clamp(s[0][k].min(s[1][k]), s[0][k].max(s[1][k])) - c[k]);
                assert!(near[0].hypot(near[1]) > v.size[0] / 2.0 + half, "{:?} {s:?}", check.role(q.id).0);
            }
        }
        let pump = check.chains.iter().find(|c| c.role == crate::plan::Role::ColdLeg).unwrap().gear[0].0;
        assert!(p.item(pump).unwrap().center()[1] < p.first(Kind::Core).unwrap().at[1]);
    }
}
