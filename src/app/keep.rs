//! Praca gracza na dysku: projekty, rysunki zlecen, program z dyzuru i kopie robocze.
//! Kopia robocza zapisuje sie sama po kazdej zmianie i znika, gdy gracz zapisze projekt.

use super::*;
use crate::pilot::Program;
use serde::{Deserialize, Serialize};

/// Najkrotszy odstep miedzy zapisami w czasie pisania [s]. Pamiec przegladarki jest szybka, a karte mozna zamknac w kazdej chwili.
const PACE: f32 = if cfg!(target_arch = "wasm32") { 0.0 } else { 1.0 };

/// Plik projektu i suma tresci, ktora gra tam widziala. Inna tresc to juz inny projekt i nie wolno jej nadpisac.
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Home {
    file: String,
    sum: u64,
    /// Nazwa projektu i nazwa, pod ktora lezy w pliku: przy zajetej nazwie dochodzi numer.
    name: String,
    title: String,
}
/// Projekt albo kopia robocza na liscie w menu.
#[derive(Clone)]
pub(super) struct Saved {
    pub file: String,
    pub name: String,
    pub copy: bool,
}

pub(super) fn sum(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}
fn file_of(name: &str) -> String {
    let n: String = name.chars().map(|c| if c.is_alphanumeric() || c == '-' { c } else { '_' }).collect();
    format!("{n}.json")
}
fn number(file: &str) -> Option<u32> {
    file.strip_prefix("kopia-")?.strip_suffix(".txt")?.parse().ok()
}
/// Kopia robocza: w pierwszej linii skad jest projekt, a dalej projekt.
fn unwrap(text: &str) -> Option<(Option<Home>, Plan)> {
    let (home, plan) = text.split_once('\n')?;
    Some((serde_json::from_str(home).ok()?, Plan::load(plan).ok()?))
}

impl App {
    fn ours(&self, file: &str, known: u64) -> bool {
        let p = self.folder.join(file);
        !store::taken(&p) || store::read(&p).is_some_and(|t| sum(&t) == known)
    }
    fn duty_program(&self) -> std::path::PathBuf {
        self.folder.join("dyzur-program.txt")
    }
    /// Program, ktory gracz napisal na dyzurze. Czeka wylaczony, zeby nowy dyzur byl gracza, a nie programu.
    pub(super) fn duty_code(&self) -> Option<Program> {
        let old = if self.post { self.plan.program.clone() } else { store::read(&self.duty_program()).and_then(|t| serde_json::from_str(&t).ok()) };
        old.filter(|p| p.mine().is_some()).map(|p| Program { on: false, ..p })
    }

    /// Miejsce dla projektu o tej nazwie: jego wlasny plik albo pierwszy wolny, z numerem. Zwraca tytul i plik.
    fn vacant(&self, name: &str) -> (String, String) {
        if let Some(h) = self.home.as_ref().filter(|h| h.name == name && self.ours(&h.file, h.sum)) { return (h.title.clone(), h.file.clone()) }
        for n in 1.. {
            let title = if n == 1 { name.to_string() } else { format!("{} {n}", tr(name)) };
            let (file, plan) = (file_of(&title), Plan { name: title.clone(), ..self.plan.clone() });
            if self.ours(&file, sum(&plan.save())) { return (title, file) }
        }
        unreachable!()
    }
    pub fn save(&mut self) {
        // Po wczytaniu zostalby sam element, bez magii.
        if self.plan.bench.is_some() { return self.say(tr("Warsztatu nie da się zapisać. Dostępny jest zawsze z ekranu Projekty.")) }
        if self.deal().is_some() { self.put_by(); }
        let mut name = self.plan.name.trim().to_string();
        if name.is_empty() { name = tr("Nowy projekt").into() }
        // Rysunek z lekcji nazywa sie jak gotowiec, a to nie to samo.
        if self.lesson.is_some() && !name.ends_with("(lekcja)") { name = format!("{name} ({})", tr("lekcja")) }
        let (title, file) = self.vacant(&name);
        let text = Plan { name: title.clone(), ..self.plan.clone() }.save();
        if let Err(e) = store::write(&self.folder.join(&file), &text) {
            self.put_by();
            return self.say(format!("{} {e}", tr("Nie udało się zapisać:")));
        }
        self.say(if title == name { format!("{} {}", tr("Zapisano:"), self.folder.join(&file).display()) } else { format!("{} {title}", tr("Jest już inny projekt o tej nazwie, więc ten zapisano jako:")) });
        // Zlecenie i lekcja maja swoje nazwy, a w pliku jest tylko odpis.
        if self.order.is_none() && self.lesson.is_none() {
            self.plan.name = title.clone();
            name = title.clone();
        }
        self.home = Some(Home { file, sum: sum(&text), name, title });
        self.base = self.plan.clone();
        self.saved = true;
        self.shelf = None;
        self.drop_copy();
    }

    /// Zapisuje w tle to, co gracz zmienil: rysunek zlecenia, program z dyzuru albo kopie robocza.
    /// Falsz, gdy sie nie udalo, wiec jest co stracic.
    pub fn put_by(&mut self) -> bool {
        self.stale = false;
        // Lekcja jest na niby, a bez katalogu (w testach) nie ma dokad zapisywac.
        if self.lesson.is_some() || self.plan.bench.is_some() || self.folder.as_os_str().is_empty() { return true }
        let Err(e) = self.write_down() else {
            self.stuck = false;
            return true;
        };
        if !self.stuck { self.say(format!("{} {e}", tr("Nie udało się zapisać:"))) }
        (self.stuck, self.stale, self.put_at) = (true, true, self.time);
        false
    }
    fn write_down(&mut self) -> Result<(), String> {
        if let Some(n) = self.deal() {
            self.jot(self.sheet_of(n, self.block), self.plan.save())?;
            // Drugi blok ma wlasny plik.
            let file = self.sheet_of(n, 1 - self.block);
            let Some(t) = &mut self.twin else { return Ok(()) };
            let text = t.plan.save();
            if t.kept != text {
                store::write(&file, &text)?;
                t.kept = text;
            }
            return Ok(());
        }
        let mut same = self.plan == self.base;
        if self.post {
            if let Some(p) = self.plan.program.as_ref().filter(|p| p.mine().is_some()) { self.jot(self.duty_program(), serde_json::to_string(p).expect("json"))? }
            // Sam program ma juz swoje miejsce, wiec elektrownia bez zmian nie potrzebuje kopii.
            same |= Plan { program: self.base.program.clone(), ..self.plan.clone() } == self.base;
        }
        if same {
            self.drop_copy();
            return Ok(());
        }
        let text = format!("{}\n{}", serde_json::to_string(&self.home).expect("json"), self.plan.save());
        let now = sum(&text);
        if self.copy.as_ref().is_some_and(|c| c.1 == now) { return Ok(()) }
        let file = self.copy.as_ref().filter(|c| self.ours(&c.0, c.1)).map_or_else(|| self.next_copy(), |c| c.0.clone());
        store::write(&self.folder.join(&file), &text)?;
        (self.copy, self.shelf, self.put_at) = (Some((file, now)), None, self.time);
        Ok(())
    }
    /// Zapisuje plik zlecenia albo dyzuru, jezeli cos sie w nim zmienilo.
    fn jot(&mut self, file: std::path::PathBuf, text: String) -> Result<(), String> {
        if self.kept == text { return Ok(()) }
        store::write(&file, &text)?;
        (self.kept, self.put_at) = (text, self.time);
        Ok(())
    }
    fn next_copy(&self) -> String {
        format!("kopia-{}.txt", store::all(&self.folder).iter().filter_map(|f| number(f)).max().unwrap_or(0) + 1)
    }
    /// Usuwa kopie otwartego projektu, bo nic w niej juz nie ma ponad to, co jest gdzie indziej.
    fn drop_copy(&mut self) {
        if let Some((file, _)) = self.copy.take().filter(|c| self.ours(&c.0, c.1)) {
            store::remove(&self.folder.join(file));
            self.shelf = None;
        }
    }
    /// Odklada do kopii tresc pliku, ktorej gra nie umie uzyc, zanim ktos zapisze w nim cos nowego.
    pub(super) fn rescue_file(&mut self, text: &str) {
        let _ = store::write(&self.folder.join(self.next_copy()), &format!("null\n{text}"));
        self.shelf = None;
    }
    /// Po kazdej klatce: ruch mysza zapisuje sie od razu, a pisanie co chwile.
    pub(super) fn tend(&mut self, click: bool, typed: bool) {
        self.stale |= typed;
        if click || self.stale && self.time - self.put_at >= PACE { self.put_by(); }
    }
    /// Czy mozna zostawic ten projekt. Gdy nie ma go na dysku, za pierwszym razem ostrzega.
    pub fn leave(&mut self) -> bool {
        if !self.forsake() { return false }
        if self.put_by() || self.warned > self.time { return true }
        self.warned = self.time + 10.0;
        self.message = Some((tr("Nie udało się zapisać tego projektu. Zrób to jeszcze raz, a go stracisz.").into(), 10.0));
        false
    }
    /// Przypomina na starcie o projektach, ktorych gracz nie zapisal.
    pub fn remind(&mut self) {
        if self.shelf().iter().any(|p| p.copy) {
            self.message = Some((tr("Niezapisany projekt czeka na liście Twoje projekty.").into(), 8.0));
        }
    }

    /// Otwiera projekt albo kopie robocza z listy.
    pub fn open_file(&mut self, file: &str) {
        // Ten sam plik mogl jeszcze nie dostac ostatniej zmiany.
        self.put_by();
        let same = self.copy.as_ref().is_some_and(|c| c.0 == file);
        let copy = number(file).is_some();
        let text = store::read(&self.folder.join(file)).unwrap_or_default();
        let Some((home, plan)) = (if copy { unwrap(&text) } else { Plan::load(&text).ok().map(|p| (None, p)) }) else {
            self.shelf = None;
            return self.say(tr("Nie udało się otworzyć tego projektu."));
        };
        let name = plan.name.clone();
        self.open(plan);
        if same { self.message = None }
        if copy {
            (self.home, self.copy, self.base, self.saved) = (home, Some((file.into(), sum(&text))), Plan::default(), false);
        } else {
            self.home = Some(Home { file: file.into(), sum: sum(&text), title: name.clone(), name });
        }
    }
    /// Usuwa kopie robocza na prosbe gracza.
    pub(super) fn discard(&mut self, file: &str) {
        store::remove(&self.folder.join(file));
        self.shelf = None;
        // Otwarty projekt dostanie nowa kopie dopiero po nastepnej zmianie.
        if self.copy.as_ref().is_some_and(|c| c.0 == file) { (self.copy, self.base) = (None, self.plan.clone()) }
    }
    /// Lista w menu: najpierw kopie robocze od najnowszej, potem projekty. Czyta pliki raz na otwarcie menu.
    pub(super) fn shelf(&mut self) -> Vec<Saved> {
        if self.shelf.is_none() {
            let mut v: Vec<Saved> = store::all(&self.folder).into_iter().filter_map(|file| {
                let copy = number(&file).is_some();
                if !copy && !file.ends_with(".json") { return None }
                let text = store::read(&self.folder.join(&file))?;
                let plan = if copy { unwrap(&text)?.1 } else { Plan::load(&text).ok()? };
                Some(Saved { file, name: plan.name, copy })
            }).collect();
            v.sort_by(|a, b| number(&b.file).cmp(&number(&a.file)).then_with(|| (&a.name, &a.file).cmp(&(&b.name, &b.file))));
            self.shelf = Some(v);
        }
        self.shelf.clone().unwrap()
    }
}
