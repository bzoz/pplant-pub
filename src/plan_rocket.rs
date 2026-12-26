//! Statek z silnikiem jadrowym na rysunku. Lezy poziomo: dziob z lewej, a gaz ucieka dysza w prawo.
//! Zbiornik wodoru jest narysowany w mniejszej skali niz silnik, bo prawdziwy mialby kilkanascie metrow.

use super::*;
use crate::plant::rocket::{Engine, FLOW, ROCKET};

/// Tyle gazu za dysza widac w zwyklym widoku i tyle miejsca zostaje na kadlub z trzech pozostalych stron.
const PLUME: f32 = 330.0;
const ROOM: f32 = 40.0;

impl Plan {
    /// Czy ten projekt leci w kosmosie: bez nieba, gruntu, hali, chlodni i miasta. Jedyne miejsce, ktore o tym decyduje.
    pub fn space(&self) -> bool {
        self.first(Core).map_or_else(|| self.items.iter().any(|i| i.kind.only_flies()), |c| c.fuel == Fuel::Rocket)
    }
    /// Obrys calego napedu z rurami, bez strumienia gazu: na nim opiera sie kadlub.
    pub fn engine_box(&self) -> Option<[f32; 4]> {
        if !self.space() { return None }
        let mut e = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        let ends = self.items.iter().map(|i| i.bounds());
        let bends = self.pipes.iter().flat_map(|p| self.path(p)).map(|p| [p[0], p[1], p[0], p[1]]);
        for b in ends.chain(bends) { e = [e[0].min(b[0]), e[1].min(b[1]), e[2].max(b[2]), e[3].max(b[3])] }
        Some(e)
    }
    /// Os silnika, wylot dyszy i polowa jego wysokosci: stad leci gaz.
    pub fn exhaust(&self) -> Option<(V2, f32)> {
        let n = self.first(Nozzle).filter(|_| self.space())?;
        Some(([if n.flip { n.at[0] } else { n.at[0] + n.size[0] }, n.center()[1]], 0.5 * n.size[1]))
    }
    /// Kadr zwyklego widoku.
    pub(super) fn sight(&self) -> Option<[f32; 4]> {
        self.engine_box().map(|b| [b[0] - ROOM, b[1] - ROOM, b[2] + PLUME, b[3] + ROOM])
    }

    /// Sprawdza silnik i przelicza jego wymiary na liczby dla modelu.
    pub(super) fn engine_check(&self, core: &Item, mut c: Check) -> Check {
        use Level::*;
        c.cooling = 1.0;
        let model = rocket();
        let ratio = |i: &Item, axis: usize| (i.size[axis] / model.first(i.kind).unwrap().size[axis]) as f64;
        let bulk = |i: &Item| (ratio(i, 0), ratio(i, 1));
        let mut notes: Vec<(Level, &str)> = vec![];
        let has = |r: Role| c.chains.iter().any(|x| x.role == r);
        let mut k = ROCKET;
        // Os rdzenia lezy poziomo, wiec jego srednica to wysokosc na rysunku.
        let (l, d) = bulk(core);
        let size = l * d * d;
        for x in [&mut k.rated, &mut k.fuel_c, &mut k.core_flow] { *x *= size }
        let mut e: Engine = k.engine.unwrap();
        match self.first(Reflector) {
            Some(r) if core.inside(r) => notes.push((Good, "Reflektor odbija neutrony z powrotem do rdzenia")),
            _ => notes.push((Bad, "Rdzeń musi stać w reflektorze z bębnami: bez nich nie ma czym sterować")),
        }
        match self.first(Tank) {
            Some(t) => { let (l, d) = bulk(t); e.tank *= l * d * d }
            None => notes.push((Bad, "Brak zbiornika z wodorem")),
        }
        match (self.first(Nozzle), self.first(Reflector)) {
            (Some(n), Some(r)) => {
                e.bell *= (ratio(n, 1) / d.max(0.1)).powi(2).max(0.02);
                let (a, b) = (r.bounds(), n.bounds());
                if (b[0] - a[2]).abs() > 30.0 || (n.center()[1] - r.center()[1]).abs() > 25.0 { notes.push((Bad, "Dysza nie styka się z reflektorem: gorący gaz musi trafiać prosto z rdzenia do dyszy")) }
            }
            (None, _) => notes.push((Bad, "Brak dyszy: gaz nie ma czym pchać statku")),
            _ => {}
        }
        e.pump *= self.first(Turbopump).map_or(0.0, |p| p.power as f64) / size;
        notes.push(match (self.first(Turbopump).is_some(), has(Role::Suction) && has(Role::Propellant), has(Role::Drive) && has(Role::Spent)) {
            (false, _, _) => (Bad, "Brak turbopompy: sam zbiornik nie wtłoczy wodoru do rdzenia"),
            (_, false, _) => (Bad, "Wodór nie dochodzi do dyszy: potrzebna jest rura ze zbiornika do turbopompy i z niej do dyszy"),
            (_, _, false) => (Bad, "Turbina pompy stoi: potrzebuje gazu z reflektora i rury z powrotem do rdzenia"),
            _ => (Good, "Wodór płynie przez pompę, dyszę, reflektor i rdzeń"),
        });
        if e.pump < 1.0 { notes.push((Warn, "Turbopompa jest za słaba na pełny ciąg tego rdzenia")) }
        if !c.chains.iter().any(|x| x.role == Role::Suction && x.gear.iter().any(|g| self.item(g.0).is_some_and(|i| i.kind == Valve))) { notes.push((Bad, "Między zbiornikiem a pompą brakuje zaworu: wodór uciekałby cały czas")) }
        let covered = self.first(Shield).zip(self.first(Tank)).is_some_and(|(s, t)| {
            let x = s.center()[0];
            (x - t.center()[0]) * (x - core.center()[0]) < 0.0 && s.size[1] >= core.size[1]
        });
        notes.push(if covered { (Good, "Tarcza osłania zbiornik i statek przed promieniowaniem") } else { (Warn, "Między rdzeniem a zbiornikiem nie ma tarczy: promieniowanie będzie grzać wodór i niszczyć elektronikę") });
        if e.tank * 0.9 < 600.0 * FLOW * size { notes.push((Warn, "Wodoru wystarczy na mniej niż 10 minut pełnego ciągu")) }
        if self.items.iter().any(|i| !i.kind.flies()) { notes.push((Warn, "Części zwykłej elektrowni nic tu nie robią")) }
        k.engine = Some(e);
        c.notes.extend(notes.into_iter().map(|(l, s)| (l, s.to_string())));
        c.spec = Some(k);
        c
    }
}

impl Kind {
    /// Czesci silnika statku; zawor jest wspolny ze zwyklymi elektrowniami.
    pub const FLIES: [Kind; 7] = [Tank, Shield, Reflector, Core, Nozzle, Turbopump, Valve];
    pub fn flies(self) -> bool {
        Self::FLIES.contains(&self)
    }
    /// Element, ktory ma sens tylko w statku.
    pub fn only_flies(self) -> bool {
        self.flies() && !matches!(self, Core | Valve)
    }
}

pub(super) fn rocket() -> Plan {
    let mut p = Plan { name: "Silnik jądrowy statku".into(), unit: 250.0, ..Default::default() };
    let t = p.put(Tank, 0.0, 130.0, 460.0, 340.0);
    p.put(Shield, 500.0, 185.0, 50.0, 230.0);
    let r = p.put(Reflector, 610.0, 170.0, 270.0, 260.0);
    let c = p.put(Core, 635.0, 226.0, 220.0, 148.0);
    let n = p.put(Nozzle, 880.0, 140.0, 320.0, 320.0);
    let u = p.put(Turbopump, 640.0, 510.0, 130.0, 80.0);
    p.item_mut(c).unwrap().fuel = Fuel::Rocket;
    let inlet = p.join((t, 0), (u, 0), &[]);
    p.gear(Valve, 510.0, 550.0, inlet);
    p.join((u, 1), (n, 0), &[[670.0, 620.0], [1060.0, 620.0]]);
    p.join((r, 0), (u, 2), &[]);
    p.join((u, 3), (r, 1), &[[580.0, 480.0]]);
    p
}
