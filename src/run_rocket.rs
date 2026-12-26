//! Silnik statku w ruchu: droga wodoru i gazu na rysunku, historia do wykresow, kroki rozruchu, efekty i dzwieki.

use super::*;
use crate::plant::rocket::{FLOW, HOT};

/// Ile sekund trwa zdarzenie, przy ktorym odzywa sie alarm.
const RING: f64 = 6.0;

impl Run {
    /// Punkt historii silnika: moc, ciag [kN], przeplyw [kg/s], wodor [%], impuls wlasciwy [s], zysk predkosci [m/s], najgoretsze paliwo i gaz w komorze [K], bebny [stopnie].
    pub(super) fn flown(&self) -> Point {
        let (p, r) = (&self.plant, &self.plant.rocket);
        let left = 100.0 * r.tank / p.spec.engine.map_or(1.0, |e| e.tank);
        [p.power(), r.thrust, r.flow, left, r.isp, r.gained, r.peak, r.chamber, r.angle(), p.neutrons.max(1.0e-9).log10()].map(|v| v as f32)
    }
    /// Kroki rozruchu: zimne rury, reakcja, pompa, goracy gaz i pelny ciag.
    pub(super) fn ignition(p: &Plant) -> [bool; 5] {
        let r = &p.rocket;
        [r.open && r.wet() > 0.9, p.neutrons > 1.0e-4, r.pump > 0.15, r.chamber > 0.95 * HOT, r.flow > 0.93 * FLOW * p.spec.scale() * p.target.max(0.1)]
    }

    pub(super) fn soar(&mut self, dt: f32, plan: &Plan) {
        let p = &self.plant;
        let r = &p.rocket;
        let pace = dt * self.speed.min(4.0);
        let part = (r.flow / FLOW / p.spec.scale()).min(1.3) as f32;
        self.fx.begin(dt);
        self.fx.adrift = true;
        let m = &mut self.motion;
        let on = |v: &mut f32, by: f32| *v = (*v + by) % 8192.0;
        m.rush = [100.0 * part.powf(0.7), 260.0 * part.sqrt()];
        on(&mut m.liquid, 5.0 * part.powf(0.6) * pace);
        on(&mut m.gas, 9.0 * part.sqrt() * pace);
        on(&mut m.jet, 5.5 * part.powf(0.3) * pace);
        m.rotor = (m.rotor + 1.1 * r.pump as f32 * pace).fract();
        // Po zgaszeniu silnika wodor powoli odplywa od dna zbiornika.
        let press = (r.thrust > 0.4) as u8 as f32;
        m.settled += (press - m.settled) * (pace * if press > 0.0 { 0.9 } else { 0.25 }).min(1.0);

        for n in self.seen..p.events.len() {
            let e = p.events[n].1;
            let say = match e {
                e if e.starts_with("SCRAM") => (Snd::Click, 0.8, 0.8),
                "Staje turbopompa" => (Snd::Groan, 0.6, 1.4),
                "Zawór wodoru zacina się zamknięty" | "Bęben obraca się sam do końca i zacina" => (Snd::Groan, 0.4, 1.8),
                "Otwiera się zawór wodoru" | "Zamyka się zawór wodoru" => (Snd::Click, 0.5, 0.6),
                "Paliwo pęka od zbyt szybkiego grzania" | "Wodór ucieka z pękniętej rury" => (Snd::Crack, 0.8, 1.0),
                "Stopiony rdzeń wypływa przez dyszę" => (Snd::Groan, 0.9, 0.6),
                _ => { self.news = true; continue }
            };
            self.sounds.push(say);
            self.news = true;
        }
        self.seen = p.events.len();

        // Dziura jest w polowie drogi miedzy zaworem a pompa.
        self.hole = if r.leak { self.hole.or_else(|| plan.leak()) } else { None };
        self.motion.hole = self.hole;
        if let Some((at, dir, role)) = self.hole {
            let push = (r.valve * (r.tank / 100.0).min(1.0)) as f32;
            let off = crate::scene::pipe_width(role) / 2.0 + 9.0;
            let at = [at[0] + dir[0] * off, at[1] + dir[1] * off];
            if push > 0.02 {
                // W prozni ciecz od razu wrze, wiec leci mgla i troche kropel.
                self.fx.jet(Puff::Steam, at, 4.0, [dir[0] * 380.0 * push, dir[1] * 380.0 * push], 120.0, 330.0 * push, dt);
                self.fx.jet(Puff::Water, at, 3.0, [dir[0] * 300.0 * push, dir[1] * 300.0 * push], 70.0, 60.0 * push, dt);
            }
        }
        // Drobiny paliwa leca z gazem.
        if let (Some((end, half)), Some(n)) = (plan.exhaust(), plan.first(Kind::Nozzle)) {
            let much = (2.0 * r.cracks * (r.haste > 20.0 || r.peak > crate::plant::rocket::EDGE) as u8 as f64 + 3.0 * r.slag.sqrt()).min(1.0) as f32 * part.min(1.0);
            let way = (end[0] - n.center()[0]).signum();
            if much > 0.01 {
                let throat = [end[0] - way * 0.8 * n.size[0], end[1]];
                self.fx.jet(Puff::Spark, throat, 4.0, [way * 620.0, 0.0], 0.9 * half, 260.0 * much, dt);
            }
        }
        self.fx.shake = self.fx.shake.max(0.05 * (part - 0.9).max(0.0));
        self.fx.step(dt);

        self.loops[BOIL] = 0.05 * part;
        self.loops[HUM] = 0.22 * r.pump.min(1.0) as f32;
        self.loops[STEAM] = (0.42 * part.min(1.0).sqrt() * (r.chamber / HOT) as f32 + if r.leak { 0.2 * r.valve as f32 } else { 0.0 }).min(0.7);
        self.loops[ALARM] = if p.scram.is_some_and(|s| p.time - s.1 < RING * self.speed as f64) { 0.16 } else { 0.0 };
        if self.paused { self.loops = [0.0; LOOPS] }
    }
}

impl Plan {
    /// Miejsce, w ktorym peka rura miedzy zaworem a turbopompa, i kierunek wycieku.
    fn leak(&self) -> Option<(V2, V2, Role)> {
        let pump = self.first(Kind::Turbopump)?.id;
        let q = self.pipes.iter().find(|q| [q.from, q.to].contains(&(pump, 0)))?;
        let mut path = self.path(q);
        if q.to.0 != pump { path.reverse() }
        let [.., a, b] = path[..] else { return None };
        let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(1.0);
        let k = (l - 45.0f32.min(0.4 * l)) / l;
        let side = [(b[1] - a[1]).abs() / l, (b[0] - a[0]).abs() / l];
        Some(([a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k], side, Role::Suction))
    }
}
