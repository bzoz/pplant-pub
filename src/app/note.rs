//! Uwaga do gry: zrzut ekranu, po ktorym gracz rysuje i pisze, a obok niego zapisany stan elektrowni. Tylko na komputerze.

use super::*;
use serde_json::json;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mark {
    Pen,
    Arrow,
    Frame,
}
const MARKS: [(Mark, &str); 3] = [(Mark::Pen, "Rysuj"), (Mark::Arrow, "Strzałka"), (Mark::Frame, "Ramka")];
const RED: Col = hex(0xFF3B4E);

pub struct Note {
    /// Ile ksztaltow ma zamrozony obraz; reszta to znaczniki i panel.
    base: usize,
    frame: Frame,
    /// Stan z chwili zrzutu.
    state: serde_json::Value,
    tool: Mark,
    marks: Vec<(Mark, Vec<V2>)>,
    drawing: bool,
    text: String,
    /// Panel lezy u gory, zeby nie zaslanial dolu.
    high: bool,
    /// Zapis trwa: najpierw czysty obraz, potem ze znacznikami.
    saving: Option<usize>,
    name: String,
}

impl App {
    pub fn noting(&self) -> bool {
        self.note.is_some()
    }
    /// Prosba o uwage: obraz zamarza w nastepnej klatce, zeby nie bylo na nim wcisnietego przycisku.
    pub fn remark(&mut self) {
        if !self.small && !cfg!(target_arch = "wasm32") { self.wish = true }
    }
    /// Klatka juz narysowana staje sie tlem uwagi.
    pub(super) fn freeze(&mut self, frame: Frame) {
        if !std::mem::take(&mut self.wish) { return }
        let state = self.state(frame.screen);
        let p = self.paint();
        if let Some(w) = &mut p.world { w.dt = 0.0 }
        let base = p.shapes.len();
        self.loops = [0.0; LOOPS];
        self.drag = Drag::None;
        self.note = Some(Note { base, frame, state, tool: Mark::Pen, marks: vec![], drawing: false, text: String::new(), high: false, saving: None, name: String::new() });
    }
    /// Wszystko, czego trzeba, zeby odtworzyc te chwile.
    pub(super) fn state(&self, size: V2) -> serde_json::Value {
        let run = self.run.as_ref().map(|r| json!({
            "plant": r.plant, "speed": r.speed, "paused": r.paused, "rods_goal": r.rods_goal, "fuku": r.fuku,
            "ruin": r.motion.ruin, "pour": r.motion.pour, "wave": r.motion.wave, "rift": r.motion.rift,
        }));
        json!({
            "version": env!("CARGO_PKG_VERSION"), "plan": self.plan, "run": run,
            "view": { "cam": self.cam, "zoom": self.zoom, "fit": self.fit, "real": self.real, "map": self.map, "layer": self.layer, "rules": self.rules, "menu": self.menu, "size": size, "english": english() },
            "lesson": self.lesson.as_ref().map(|l| json!({ "name": l.course().name, "step": l.at })),
            "order": self.order,
        })
    }
    /// Odtwarza chwile z pliku uwagi (dla nagrywarki).
    pub fn recall(&mut self, text: &str) -> Result<(), String> {
        let bad = |e: serde_json::Error| e.to_string();
        let v: serde_json::Value = serde_json::from_str(text).map_err(bad)?;
        self.open(Plan::load(&v["plan"].to_string())?);
        let take = |v: &serde_json::Value| v.as_f64().unwrap_or(0.0) as f32;
        if !v["run"].is_null() {
            self.start();
            self.revive(&v["run"])?;
        }
        let w = &v["view"];
        (self.cam, self.zoom, self.fit) = ([take(&w["cam"][0]), take(&w["cam"][1])], take(&w["zoom"]), w["fit"] == true);
        (self.real, self.map, self.layer) = (w["real"] == true, w["map"] == true, w["layer"].as_u64().unwrap_or(0) as usize);
        Ok(())
    }
    /// Uruchomiona przed chwila elektrownia przejmuje stan zapisany w pliku.
    pub(super) fn revive(&mut self, q: &serde_json::Value) -> Result<(), String> {
        let bad = |e: serde_json::Error| e.to_string();
        let take = |v: &serde_json::Value| v.as_f64().unwrap_or(0.0) as f32;
        let r = self.run.as_mut().ok_or("projekt nie działa")?;
        let mut plant = q["plant"].clone();
        fill(&mut plant, &serde_json::to_value(&r.plant).map_err(bad)?);
        let plant: Plant = serde_json::from_value(plant).map_err(bad)?;
        r.restore(plant);
        (r.speed, r.paused, r.rods_goal, r.fuku) = (take(&q["speed"]), q["paused"] == true, q["rods_goal"].as_f64().unwrap_or(0.0), q["fuku"] == true);
        (r.motion.ruin, r.motion.pour, r.motion.wave) = (take(&q["ruin"]), take(&q["pour"]), take(&q["wave"]));
        r.motion.rift = serde_json::from_value(q["rift"].clone()).unwrap_or_default();
        Ok(())
    }

    /// Klatka uwagi: gra stoi, a mysz i klawiatura naleza do rysowania i opisu.
    pub(super) fn note_frame(&mut self, i: &Input) -> Frame {
        let mut n = self.note.take().expect("uwaga");
        let mut paint = self.paint.take().expect("pioro");
        paint.shapes.truncate(n.base);
        let [w, h] = n.frame.screen;
        let s = self.scale;
        // Poprzednia klatka byla juz gotowa do zapisu.
        if let Some(k) = n.saving {
            if k > 0 { n.draw(&mut paint, s) }
            let dir = self.folder.join("uwagi");
            self.snap = Some(dir.join(format!("{}{}.png", n.name, if k == 0 { "-czysty" } else { "" })));
            let frame = n.frame;
            if k == 0 { n.saving = Some(1) } else {
                let at = std::path::absolute(&dir).unwrap_or(dir);
                self.message = Some((format!("{} {}", tr("Uwaga zapisana:"), at.join(&n.name).display()), 10.0));
            }
            if k == 0 { self.note = Some(n) }
            self.paint = Some(paint);
            return frame;
        }
        let (wide, tall) = ((1500.0 * s).min(w - 40.0 * s), 150.0 * s);
        let r = [(w - wide) / 2.0, if n.high { 84.0 * s } else { h - tall - 24.0 * s }, wide, tall];
        let mut k = Ink { p: &mut paint, i, s, l: &WORK, point: "", spot: None, time: self.time, aside: None };
        let inside = k.over(r);
        // --- rysowanie ---
        if i.pressed && !inside {
            n.marks.push((n.tool, vec![i.mouse]));
            n.drawing = true;
        }
        if n.drawing {
            let (tool, pts) = n.marks.last_mut().expect("znacznik");
            let far = pts.last().is_none_or(|q| dist(i.mouse, *q, *q) > 3.0);
            if *tool == Mark::Pen { if far { pts.push(i.mouse) } } else { pts.truncate(1); pts.push(i.mouse) }
            if !i.left {
                n.drawing = false;
                // Klikniecie bez ruchu to pomylka, a nie znacznik.
                let (a, b) = pts.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(a, b), q| ([a[0].min(q[0]), a[1].min(q[1])], [b[0].max(q[0]), b[1].max(q[1])]));
                if (b[0] - a[0]).max(b[1] - a[1]) < 6.0 * s { n.marks.pop(); }
            }
        }
        // --- opis ---
        for q in &i.strokes {
            match q.key {
                Some(Key::Backspace) => { n.text.pop(); }
                Some(Key::Enter) => n.text.push('\n'),
                Some(Key::Z) if q.ctrl => { n.marks.pop(); }
                Some(Key::V) if q.ctrl => n.text.push_str(&q.text.replace("\r\n", "\n")),
                _ if !q.ctrl => n.text.extend(q.text.chars().filter(|c| !c.is_control())),
                _ => {}
            }
        }
        let escape = i.strokes.iter().any(|q| q.key == Some(Key::Escape));
        n.draw(k.p, s);
        // --- panel ---
        k.p.rect(r[0], r[1], r[2], r[3], 12.0 * s, alpha(INK, 0.96));
        k.p.frame(r[0], r[1], r[2], r[3], 12.0 * s, 1.5 * s, WORK.edge);
        let (mut x, y) = (r[0] + 16.0 * s, r[1] + 14.0 * s);
        for (m, name) in MARKS {
            if k.button([x, y, 110.0 * s, 38.0 * s], tr(name), n.tool == m) { n.tool = m }
            x += 118.0 * s;
        }
        if k.button([x + 10.0 * s, y, 110.0 * s, 38.0 * s], tr("Cofnij"), false) { n.marks.pop(); }
        if k.button([x + 128.0 * s, y, 150.0 * s, 38.0 * s], tr(if n.high { "Panel na dół" } else { "Panel do góry" }), false) { n.high = !n.high }
        let end = r[0] + r[2] - 16.0 * s;
        let cancel = k.button([end - 110.0 * s, y, 110.0 * s, 38.0 * s], tr("Anuluj"), false) || escape;
        let save = k.button([end - 268.0 * s, y, 150.0 * s, 38.0 * s], tr("Zapisz uwagę"), true);
        let b = [r[0] + 16.0 * s, y + 48.0 * s, r[2] - 32.0 * s, 76.0 * s];
        k.p.rect(b[0], b[1], b[2], b[3], 7.0 * s, WORK.deep);
        k.p.frame(b[0], b[1], b[2], b[3], 7.0 * s, 1.5 * s, ACCENT);
        if n.text.is_empty() {
            k.text(b[0] + 14.0 * s, b[1] + 28.0 * s, tr("Pisz tutaj, o co chodzi. Każdy znacznik ma numer, więc możesz napisać na przykład: 1 jest za małe."), 18.0, Regular, WORK.sub);
        } else {
            // Dlugi opis: widac jego koniec, bo tam gracz pisze.
            let (px, line) = (18.0 * s, format!("{}|", n.text));
            let mut from = 0;
            loop {
                let first = k.p.shapes.len();
                let low = line[from..].split('\n').fold(b[1] + 24.0 * s, |y, t| k.p.wrap(b[0] + 14.0 * s, y, b[2] - 28.0 * s, if t.is_empty() { " " } else { t }, px, WORK.text));
                if low <= b[1] + b[3] + 20.0 * s { break }
                let Some(cut) = line[from..].char_indices().skip(20).find(|c| c.1.is_whitespace()).map(|c| from + c.0 + 1) else { break };
                k.p.shapes.truncate(first);
                from = cut;
            }
        }
        let frame = n.frame;
        if save {
            n.name = self.write_note(&n);
            n.saving = Some(0);
        }
        if !cancel { self.note = Some(n) }
        self.paint = Some(paint);
        frame
    }
    /// Opis i stan trafiaja do pliku od razu, a obrazy, gdy karta je narysuje. Zwraca nazwe uwagi.
    fn write_note(&mut self, n: &Note) -> String {
        let dir = self.folder.join("uwagi");
        let last = store::all(&dir).iter().filter_map(|f| f.strip_prefix("uwaga-")?.get(..3)?.parse::<u32>().ok()).max().unwrap_or(0);
        let name = format!("uwaga-{:03}", last + 1);
        let marks: Vec<_> = n.marks.iter().enumerate().map(|(k, (m, pts))| json!({ "number": k + 1, "kind": format!("{m:?}"), "points": pts, "in_world": pts.iter().map(|q| [(q[0] - n.frame.org[0]) / n.frame.zoom, (q[1] - n.frame.org[1]) / n.frame.zoom]).collect::<Vec<_>>() })).collect();
        let mut all = json!({ "text": n.text, "marks": marks });
        for (k, v) in n.state.as_object().expect("stan") { all[k] = v.clone() }
        if let Err(e) = store::write(&dir.join(format!("{name}.json")), &serde_json::to_string_pretty(&all).expect("json")) { self.say(format!("{} {e}", tr("Nie udało się zapisać uwagi:"))) }
        name
    }
}

/// Uwaga ze starszej gry nie zna nowych pol, wiec biora wartosc ze swiezej elektrowni.
fn fill(v: &mut serde_json::Value, fresh: &serde_json::Value) {
    let (Some(v), Some(fresh)) = (v.as_object_mut(), fresh.as_object()) else { return };
    // Jedno pole ma wariant wyliczenia, na przyklad rodzaj dziury.
    if v.len() < 2 { return }
    for (k, f) in fresh {
        match v.get_mut(k) { Some(old) => fill(old, f), None => { v.insert(k.clone(), f.clone()); } }
    }
}

impl Note {
    fn draw(&self, p: &mut Paint, s: f32) {
        let w = 5.0 * s;
        for (k, (tool, pts)) in self.marks.iter().enumerate() {
            let (a, b) = (pts[0], pts[pts.len() - 1]);
            // Ciemny brzeg pod spodem, zeby znacznik bylo widac takze na ogniu.
            for (wide, col) in [(w + 4.0 * s, alpha(INK, 0.75)), (w, RED)] {
                match tool {
                    Mark::Pen => pts.windows(2).for_each(|q| p.line(q[0], q[1], wide, col)),
                    Mark::Arrow => {
                        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                        let long = dx.hypot(dy).max(1.0);
                        let (u, head) = ([dx / long, dy / long], (0.35 * long).min(26.0 * s));
                        p.line(a, b, wide, col);
                        for t in [-0.6, 0.6] { p.line(b, [b[0] - head * (u[0] + t * u[1]), b[1] - head * (u[1] - t * u[0])], wide, col) }
                    }
                    Mark::Frame => {
                        let (x, y) = (a[0].min(b[0]), a[1].min(b[1]));
                        for (c, d) in [([x, y], [1.0, 0.0]), ([x, y], [0.0, 1.0]), ([a[0].max(b[0]), a[1].max(b[1])], [-1.0, 0.0]), ([a[0].max(b[0]), a[1].max(b[1])], [0.0, -1.0])] {
                            p.line(c, [c[0] + d[0] * (a[0] - b[0]).abs(), c[1] + d[1] * (a[1] - b[1]).abs()], wide, col);
                        }
                    }
                }
            }
            let c = [a[0], a[1] - 4.0 * s];
            p.disc(c[0], c[1], 16.0 * s, INK);
            p.disc(c[0], c[1], 14.0 * s, RED);
            p.center(c[0], c[1] + 6.5 * s, &(k + 1).to_string(), 19.0 * s, Bold, hex(0xFFFFFF));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gracz rysuje, pisze i zapisuje, a z pliku wraca ta sama elektrownia.
    #[test]
    fn uwaga_zapisuje_i_odtwarza_chwile() {
        let mut a = App::new();
        a.folder = std::env::temp_dir().join(format!("elektrownia-uwaga-{}", std::process::id()));
        a.open(Plan::ready(Fuel::Pwr));
        a.start();
        let r = a.run.as_mut().unwrap();
        r.plant.blackout();
        r.plant.run(30.0);
        let mut i = Input::default();
        let go = |a: &mut App, i: &mut Input| { a.frame(i, 1600.0, 900.0, 0.016); i.settle() };
        a.remark();
        go(&mut a, &mut i);
        let was = a.run.as_ref().unwrap().plant.time;
        assert!(a.noting() && a.writing());
        (i.mouse, i.pressed, i.left) = ([500.0, 300.0], true, true);
        go(&mut a, &mut i);
        i.mouse = [650.0, 340.0];
        go(&mut a, &mut i);
        i.left = false;
        i.strokes.push(Stroke { text: "za małe".into(), ..Default::default() });
        go(&mut a, &mut i);
        // Przycisk zapisu stoi przy prawym brzegu panelu.
        let s = a.scale;
        (i.mouse, i.pressed, i.left, i.released) = ([800.0 + 750.0 * s - 200.0 * s, 900.0 - 141.0 * s], true, false, true);
        go(&mut a, &mut i);
        let mut shots = vec![];
        for _ in 0..3 {
            go(&mut a, &mut i);
            shots.extend(a.snap.take().map(|p| p.file_name().unwrap().to_string_lossy().to_string()));
        }
        assert_eq!(shots, ["uwaga-001-czysty.png", "uwaga-001.png"]);
        assert!(!a.noting());
        let text = std::fs::read_to_string(a.folder.join("uwagi/uwaga-001.json")).unwrap();
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert!(v["text"] == "za małe" && v["marks"].as_array().unwrap().len() == 1);
        // Starsza gra nie zapisala jeszcze wszystkich pol.
        let mut old = v.clone();
        old["run"]["plant"].as_object_mut().unwrap().remove("holed").unwrap();
        old["run"]["plant"]["backup"].as_object_mut().unwrap().remove("gush").unwrap();
        App::new().recall(&old.to_string()).unwrap();
        let mut b = App::new();
        b.recall(&text).unwrap();
        let mut p = b.run.unwrap().plant;
        let mut q = a.run.unwrap().plant;
        assert_eq!((p.time, p.lost), (was, true));
        q.time = was;
        assert!((p.containment - q.containment).abs() < 0.05 && p.events[0] == q.events[0]);
        p.run(600.0);
        assert!(p.power().is_finite());
        std::fs::remove_dir_all(&a.folder).unwrap();
    }

    /// Zlamany okret wraca z uwagi w tej samej chwili tonienia, bez drugiego wybuchu.
    #[test]
    fn uwaga_odtwarza_wrak() {
        let mut a = App::new();
        a.open(Plan::preset(Fuel::Sub));
        a.start();
        let p = &mut a.run.as_mut().unwrap().plant;
        p.kindle();
        p.run(50.0);
        let text = a.state([1600.0, 900.0]).to_string();
        let mut b = App::new();
        b.recall(&text).unwrap();
        b.frame(&mut Input::default(), 1600.0, 900.0, 0.016);
        let r = b.run.as_ref().unwrap();
        assert!(r.plant.blast > 40.0 && r.plant.depth > 150.0, "{} {}", r.plant.blast, r.plant.depth);
        assert!((r.motion.blast - r.plant.blast as f32).abs() < 0.1 && (r.motion.sunk - r.plant.holed as f32).abs() < 0.1);
        assert!(r.fx.shake < 0.01, "{}", r.fx.shake);
    }
}
