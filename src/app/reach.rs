//! Nastawnia w swiecie 3D: gracz stoi w srodku elektrowni i naciska guziki na pulpicie. Kazdy z nich to ten sam przycisk, ktory jest w panelu
//! obok rysunku: gra szuka go tam po nazwie i naciska za gracza. Dlatego lekcje, zlecenia, dyzury i proby blokuja go tak samo jak palec.

use super::*;
use serde_json::json;
use std::sync::{Arc, Mutex};

/// Przycisk, ktory gra ma nacisnac w tej klatce: jego mozliwe nazwy w jezyku gry i wartosc suwaka. Kopie wejscia dziela jeden, wiec dziala tylko raz.
#[derive(Clone, Default)]
pub struct Reach(Arc<Mutex<Option<(Vec<String>, f32)>>>);
impl Reach {
    fn new(names: &[&str], v: f32) -> Reach {
        Reach(Arc::new(Mutex::new(Some((names.iter().map(|n| tr(n).to_string()).collect(), v)))))
    }
    /// Czy to ten przycisk. Kto pyta pierwszy, ten go zabiera.
    pub fn take(&self, name: &str) -> Option<f32> {
        let mut r = self.0.lock().unwrap();
        r.as_ref().is_some_and(|q| q.0.iter().any(|n| n == name)).then(|| r.take()).flatten().map(|q| q.1)
    }
    pub fn waits(&self) -> bool {
        self.0.lock().unwrap().is_some()
    }
    fn missed(&self) -> bool {
        self.0.lock().unwrap().take().is_some()
    }
}

/// Nazwy tego samego suwaka mocy.
const POWER: [&str; 3] = ["Moc zadana", "Blok 1: moc zadana", "Blok 2: moc zadana"];
const PIPE: &str = "Pęknięcie rury";

#[derive(Default)]
pub struct Room {
    /// Naciski ze strony, po jednym na klatke.
    wishes: std::collections::VecDeque<String>,
    now: Reach,
    /// Przyciski awarii i ratunku, ktore sa teraz w panelu, i czy sa wlaczone.
    pub acts: Vec<(&'static str, bool)>,
    told: String,
    next: f32,
}

impl App {
    /// Nacisk w nastawni: `scram`, `power 0.05..1`, `pace 0|1|10|60|600`, `again` albo `fault <nazwa po polsku>`.
    pub fn deep_press(&mut self, text: &str) {
        if self.deep.room.wishes.len() < 8 { self.deep.room.wishes.push_back(text.into()) }
    }
    /// Na poczatku kazdej klatki interfejsu: nastepny nacisk.
    pub(super) fn deep_reach(&mut self) -> Reach {
        // W poprzedniej klatce tego przycisku nie bylo w panelu.
        if self.deep.room.now.missed() { self.say(tr("Teraz tego przycisku nie można użyć.")) }
        self.deep.room.now = Reach::default();
        let Some(t) = self.deep.room.wishes.pop_front() else { return Reach::default() };
        if self.menu || self.waiting() { return Reach::default() }
        let Some(r) = &mut self.run else { self.say(tr("Najpierw uruchom elektrownię.")); return Reach::default() };
        let (what, rest) = t.split_once(' ').unwrap_or((&t, ""));
        let v = rest.parse::<f32>().ok().filter(|v| v.is_finite());
        let down = r.plant.scram.is_some();
        self.deep.room.now = match (what, v) {
            ("scram", _) if down => { self.say(tr("Pręty już są w rdzeniu.")); return Reach::default() }
            ("scram", _) => Reach::new(&["SCRAM"], 0.0),
            // Po SCRAM pierwszy nacisk kasuje blokade, tak samo jak przycisk w panelu.
            ("power", Some(_)) if down => Reach::new(&["Skasuj SCRAM"], 0.0),
            ("power", Some(_)) if !r.plant.auto => { self.say(tr("Automat mocy jest wyłączony. Włącz go w panelu Sterowanie.")); return Reach::default() }
            ("power", Some(v)) => Reach::new(&POWER, v.clamp(0.05, 1.0)),
            ("pace", Some(v)) => { r.tempo(v); return Reach::default() }
            ("again", _) => Reach::new(&["Od nowa", "Jeszcze raz", "Na pewno?"], 0.0),
            // W srodku budynku nie ma jak wskazac rury na rysunku, wiec gra wybiera ja sama.
            ("fault", _) if rest == PIPE => {
                if self.deep.room.acts.iter().any(|a| a.0 == PIPE) { self.deep_break() } else { self.say(tr("Teraz tego przycisku nie można użyć.")) }
                return Reach::default();
            }
            ("fault", _) if !rest.is_empty() => Reach::new(&[rest], 0.0),
            _ => return Reach::default(),
        };
        self.deep.room.now.clone()
    }
    /// Peka najdluzszy poziomy odcinek glownej rury albo ten, ktory wskazuje lekcja.
    fn deep_break(&mut self) {
        let flat = |q: &crate::plan::Pipe| self.plan.path(q).windows(2).map(|s| ([(s[0][0] + s[1][0]) / 2.0, (s[0][1] + s[1][1]) / 2.0], (s[0][0] - s[1][0]).abs())).max_by(|a, b| a.1.total_cmp(&b.1));
        let strict = self.lesson.as_ref().is_some_and(|l| l.course().uses(PIPE));
        let at = if strict { self.aim().map(|(at, id)| (id, at)) } else {
            [Role::Main, Role::ColdLeg, Role::PoolOut].iter().find_map(|r| self.plan.pipes.iter().filter(|q| self.check.role(q.id).0 == *r).filter_map(|q| Some((q.id, flat(q)?))).max_by(|a, b| a.1.1.total_cmp(&b.1.1))).map(|(id, f)| (id, f.0))
        };
        match at {
            Some((id, at)) => self.snap(id, at, [0.0, -1.0]),
            None => self.say(tr("Teraz tego przycisku nie można użyć.")),
        }
    }
    /// Co pokazuja klawisze nastawni: te same pola, ktore oddaje model strony (`Vr::panel`), tempo i ostatni komunikat gry. Tylko gdy cos sie zmienilo.
    pub fn deep_desk(&mut self) -> Option<String> {
        if self.time < self.deep.room.next && self.time + 1.0 > self.deep.room.next { return None }
        self.deep.room.next = self.time + 0.2;
        let news = self.news().map_or(String::new(), |m| m.0);
        let t = match &self.run {
            None => json!({ "drives": false, "faults": [], "events": [], "clock": "", "news": news }),
            Some(r) => {
                let p = &r.plant;
                let time = |t: f64| if r.shift.is_some() { crate::shift::Shift::clock(t) } else { clock(t) };
                let faults: Vec<_> = self.deep.room.acts.iter().map(|(n, on)| json!({ "key": n, "name": tr(n), "on": on, "off": false })).collect();
                let events: Vec<_> = p.events.iter().rev().take(4).map(|e| json!([time(e.0), tr(e.1)])).collect();
                json!({
                    "target": p.target, "power": p.power() / p.spec.rated, "scram": p.scram.is_some(), "auto": p.auto, "calm": p.scram.is_none() && p.hole.is_none() && !p.lost,
                    "spent": p.exploded || p.popped || p.shattered || p.fallen, "clock": time(p.time), "drives": p.spec.engine.is_none() && !p.spec.magic,
                    "faults": faults, "events": events, "pace": if r.paused { 0.0 } else { r.speed }, "news": news, "duty": self.abroad(),
                })
            }
        }.to_string();
        (t != self.deep.room.told).then(|| { self.deep.room.told = t.clone(); t })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::deep::Eye;

    fn plant(fuel: Fuel) -> App {
        let mut a = App::new();
        a.folder = std::env::temp_dir().join(format!("elektrownia-nastawnia-{}-{fuel:?}", std::process::id()));
        a.open(Plan::ready(fuel));
        a.menu = false;
        a.start();
        go(&mut a, 3);
        a
    }
    fn go(a: &mut App, n: usize) {
        let i = Input { mouse: [-1.0e6; 2], touch: a.touched, ..Default::default() };
        let [w, h] = if a.touched { [420.0, 860.0] } else { [1600.0, 900.0] };
        for _ in 0..n { a.frame(&i, w, h, 0.016); }
    }
    fn press(a: &mut App, t: &str) {
        a.deep_press(t);
        go(a, 2);
    }
    fn desk(a: &mut App) -> serde_json::Value {
        a.deep.room.told.clear();
        a.time += 1.0;
        serde_json::from_str(&a.deep_desk().unwrap()).unwrap()
    }

    /// Guziki nastawni ruszaja te sama elektrownia, ktora gracz widzi na rysunku.
    #[test]
    fn guziki_steruja_gra() {
        for small in [false, true] {
            let mut a = plant(Fuel::Rbmk);
            a.touched = small;
            go(&mut a, 3);
            assert_eq!(a.small, small);
            press(&mut a, "power 0.7");
            assert!((a.run.as_ref().unwrap().plant.target - 0.7).abs() < 1.0e-6, "{small} {:?}", a.message);
            press(&mut a, "pace 60");
            assert!(a.run.as_ref().is_some_and(|r| r.speed == 60.0 && !r.paused));
            press(&mut a, "pace 0");
            assert!(a.run.as_ref().unwrap().paused);
            press(&mut a, "pace 1");
            a.deep.there = true;
            a.see(Eye::Solid);
            go(&mut a, 2);
            let d = desk(&mut a);
            assert!(d["drives"] == true && d["pace"] == 1.0 && d["faults"].as_array().is_some_and(|f| f.iter().any(|f| f["key"] == "Noc w Czarnobylu")), "{d}");
            press(&mut a, "fault Brak prądu");
            assert!(a.run.as_ref().unwrap().plant.lost);
            press(&mut a, "scram");
            assert!(a.run.as_ref().unwrap().plant.scram.is_some());
            // Drugi nacisk niczego nie kasuje.
            press(&mut a, "scram");
            assert!(a.run.as_ref().unwrap().plant.scram.is_some());
            press(&mut a, "again");
            assert!(a.run.as_ref().is_some_and(|r| r.plant.scram.is_none() && !r.plant.lost));
        }
    }
    /// Wylaczenie i brak pradu ze sterowni w 3D zostawiaja po powrocie do rysunku dokladnie te sama elektrownie, co te same guziki bez 3D.
    #[test]
    fn po_powrocie_do_rysunku_stan_jest_ten_sam() {
        let runs = [true, false].map(|solid| {
            let mut a = plant(Fuel::Rbmk);
            a.deep.there = true;
            if solid {
                a.see(Eye::Solid);
                let mut said = [0.0; crate::app::deep::SAID];
                said[0] = 2.0;
                said[3..12].copy_from_slice(&[1.0, 0.0, 800.0, 0.0, 1.0, 450.0, 0.0, 0.0, 1.0]);
                a.deep_hear(&said);
                a.deep_plan();
                assert!(a.deep());
            }
            press(&mut a, "scram");
            go(&mut a, 60);
            press(&mut a, "fault Brak prądu");
            go(&mut a, 60);
            a.see(Eye::Flat);
            assert!(!a.deep());
            go(&mut a, 60);
            let p = &a.run.as_ref().unwrap().plant;
            assert!(p.scram.is_some() && p.lost);
            (p.time, p.power(), p.rods, p.dry, p.scram, p.lost, p.dark, p.grid)
        });
        assert_eq!(runs[0], runs[1]);
    }
    /// Na dyzurze spacer dostaje to, czego chce miasto i ile daje blok, a poza nim nie ma czego porownywac.
    #[test]
    fn spacer_zna_dyzur() {
        let mut a = plant(Fuel::Bwr);
        assert!(desk(&mut a)["duty"].is_null());
        a.duty(1);
        go(&mut a, 3);
        let d = desk(&mut a);
        let (want, given) = (d["duty"]["want"].as_f64().unwrap(), d["duty"]["given"].as_f64().unwrap());
        assert!(want > 400.0 && given > 400.0 && d["pace"] == 60.0 && d["clock"] == "18:00", "{d}");
        a.run.as_mut().unwrap().plant.target = 0.4;
        a.run.as_mut().unwrap().plant.run(1800.0);
        go(&mut a, 1);
        let d = desk(&mut a);
        assert!(d["duty"]["tone"] == 2 && d["duty"]["say"] == "Za mało prądu", "{d}");
        assert!(d["duty"]["given"].as_f64().unwrap() < want);
    }
    /// Pekniecie rury wybiera miejsce samo, bo z nastawni nie widac rysunku.
    #[test]
    fn rura_peka_bez_wskazania() {
        for fuel in [Fuel::Rbmk, Fuel::Pwr, Fuel::Bwr] {
            let mut a = plant(fuel);
            press(&mut a, "fault Pęknięcie rury");
            assert!(a.run.as_ref().unwrap().plant.hole.is_some() && !a.breaking, "{fuel:?}");
        }
    }
    /// Przycisku, ktorego nie ma w panelu, nie da sie nacisnac takze w nastawni, a gracz dowiaduje sie dlaczego.
    #[test]
    fn blokady_sa_te_same() {
        let mut a = plant(Fuel::Bwr);
        a.message = None;
        press(&mut a, "fault Noc w Czarnobylu");
        assert!(a.message.is_some() && !a.run.as_ref().unwrap().plant.exploded);
        // Na dyzurze psuje sie samo: nie ma tam przyciskow awarii, a „Od nowa” najpierw pyta.
        a.run.as_mut().unwrap().plant.auto = true;
        a.new_duty();
        go(&mut a, 3);
        assert!(a.run.as_ref().is_some_and(|r| r.shift.is_some()));
        press(&mut a, "fault Wyrwany pręt");
        press(&mut a, "fault Pęknięcie rury");
        assert!(a.run.as_ref().unwrap().plant.hole.is_none());
        a.run.as_mut().unwrap().plant.time = 1000.0;
        let n = a.launched;
        press(&mut a, "again");
        assert_eq!(a.launched, n, "pierwszy nacisk tylko pyta");
        go(&mut a, 40);
        press(&mut a, "again");
        assert_ne!(a.launched, n);
        // Pod menu nic sie nie dzieje.
        a.menu = true;
        press(&mut a, "scram");
        assert!(a.run.as_ref().unwrap().plant.scram.is_none());
        // Bez uruchomionej elektrowni nie ma czym sterowac.
        let mut a = plant(Fuel::Rbmk);
        a.run = None;
        press(&mut a, "scram");
        assert!(a.message.is_some() && desk(&mut a)["drives"] == false);
    }
}
