//! Zakladka w lekcji: rysunek i elektrownia z poczatku kroku czekaja w pliku, bo telefon sam zamyka strone, gdy gracz przelaczy sie
//! na inna aplikacje. Po powrocie menu proponuje „Dokoncz lekcje”, a gra stawia dokladnie te elektrownie, przy ktorej stal krok.

use super::*;
use serde_json::{json, Value};

const FILE: &str = "lekcja.json";

/// Pierwsza linia pliku: lekcja, krok i jego tytul. Tytul odnajduje krok, gdy nowa wersja gry dolozyla cos przed nim.
fn place(head: &str) -> Option<(usize, usize)> {
    let v: Value = serde_json::from_str(head).ok()?;
    let n = COURSES.iter().position(|c| v["lesson"] == c.name)?;
    let steps = COURSES[n].steps;
    let at = v["step"].as_u64().map(|k| k as usize).filter(|&k| steps.get(k).is_some_and(|s| v["title"] == s.title));
    Some((n, at.or_else(|| steps.iter().position(|s| v["title"] == s.title))?))
}

impl App {
    fn mark_file(&self) -> std::path::PathBuf {
        self.folder.join(FILE)
    }
    /// Przerwana lekcja: numer i krok. Czyta plik raz na otwarcie menu.
    pub(super) fn halted_lesson(&mut self) -> Option<(usize, usize)> {
        if self.halted.is_none() { self.halted = Some(store::read(&self.mark_file()).and_then(|t| place(t.lines().next()?))) }
        self.halted.flatten()
    }
    /// Zapisuje lekcje, gdy zaczal sie nowy krok albo gracz zmienil cos na rysunku.
    pub(super) fn bookmark(&mut self, click: bool) {
        let Some(l) = self.lesson.as_ref().filter(|_| !self.folder.as_os_str().is_empty()) else { return };
        let (n, at, steps) = (l.n, l.at, l.course().steps);
        let fresh = self.pinned.is_none_or(|m| (m.0, m.1) != (n, at));
        if !fresh && !(click && self.run.is_none()) { return }
        // Kto tylko zajrzal do lekcji, nie traci zakladki z innej.
        if at == 0 && self.run.is_none() && self.undo.is_empty() { return }
        if at >= steps.len() {
            store::remove(&self.mark_file());
            self.halted = None;
            return self.pinned = Some((n, at, 0));
        }
        // Drugi blok i odbior nie maja tu swojego miejsca, wiec zostaje zakladka z ostatniego kroku przed nimi.
        if self.twin.as_ref().is_some_and(|t| t.run.is_some()) || self.trials.is_some() || self.examined() { return }
        let sum = keep::sum(&self.plan.save());
        if self.pinned == Some((n, at, sum)) { return }
        let head = json!({ "lesson": COURSES[n].name, "step": at, "title": steps[at].title });
        let mut state = self.state([self.wide, self.high]);
        state["extra"] = self.run.as_ref().map_or(Value::Null, |r| r.extra());
        state["flights"] = json!(l.flights);
        state["breaking"] = json!(self.breaking);
        state["pages"] = json!([self.topic, self.rule, self.program as usize, self.keeper as usize]);
        // Bez miejsca w pamieci przegladarki lekcja po prostu zacznie sie od nowa.
        let _ = store::write(&self.mark_file(), &format!("{head}\n{state}"));
        self.halted = None;
        self.pinned = Some((n, at, sum));
    }
    /// Wraca do przerwanej lekcji. Zakladka, ktorej nie da sie odczytac, zaczyna te lekcje od poczatku.
    pub fn finish_lesson(&mut self) {
        let Some(text) = store::read(&self.mark_file()) else { return };
        let Some(((n, at), (_, body))) = text.lines().next().and_then(place).zip(text.split_once('\n')) else { return };
        self.learn(n);
        if self.back_to(at, body).is_err() { self.learn(n) }
    }
    fn back_to(&mut self, at: usize, body: &str) -> Result<(), String> {
        let v: Value = serde_json::from_str(body).map_err(|e| e.to_string())?;
        // Warsztat nie jest zwyklym projektem, wiec plik o nim nie wie.
        let bench = self.plan.bench;
        let plan = Plan { bench, ..Plan::load(&v["plan"].to_string())? };
        let put = |a: &mut App| { a.plan = plan.clone(); a.check = a.plan.check() };
        put(self);
        self.lesson.as_mut().expect("lekcja").at = at;
        if !v["run"].is_null() {
            self.launch(Run::new);
            // Rozruch stawia elektrownie ze wzoru kroku, a zakladka pamieta te, ktora stala naprawde.
            put(self);
            self.revive(&v["run"])?;
            let r = self.run.as_mut().ok_or("projekt nie działa")?;
            r.regain(&v["extra"])?;
            // Program siada za sterami od nowa, z czystymi zmiennymi.
            crate::pilot::board(&mut r.plant, self.check.program.as_ref());
            self.breaking = v["breaking"] == true;
        }
        self.base = self.plan.clone();
        let l = self.lesson.as_mut().expect("lekcja");
        (l.launched, l.flights) = (self.launched, v["flights"].as_u64().unwrap_or(0) as u32);
        let (w, p) = (&v["view"], &v["pages"]);
        let num = |v: &Value| v.as_u64().map(|n| n as usize);
        (self.map, self.layer, self.rules) = (w["map"] == true, num(&w["layer"]).unwrap_or(0), w["rules"] == true);
        (self.topic, self.rule, self.program, self.keeper) = (num(&p[0]).unwrap_or(0), num(&p[1]), num(&p[2]) == Some(1), num(&p[3]) == Some(1));
        self.message = None;
        Ok(())
    }
}
