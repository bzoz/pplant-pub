//! Model elektrowni dla dioramy w przegladarce (`web/vr`). Sam liczy: nie otwiera okna i nie rysuje.
//! Budowanie: `cargo build --release --bin vr --target wasm32-unknown-unknown`, razem ze strona robi to `tools/web.sh`.

#[cfg(target_arch = "wasm32")]
mod page {
    use elektrownia::{tr, vr};
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    pub struct Model(vr::Vr);

    #[wasm_bindgen]
    impl Model {
        /// Gotowy projekt; `hall` dostawia basen na paliwo, suwnice i plac.
        pub fn ready(n: usize, hall: bool) -> Result<Model, String> {
            vr::Vr::ready(n, hall).map(Model)
        }
        /// Cale wyposazenie obudowy albo zadne; elektrownia zaczyna od nowa, a uklad trzeba wczytac jeszcze raz.
        pub fn equip(&mut self, on: bool) {
            self.0.equip(on)
        }
        /// Plik zapisany w grze.
        pub fn load(text: &str) -> Result<Model, String> {
            vr::Vr::load(text).map(Model)
        }
        pub fn layout(&self) -> String {
            self.0.layout().to_string()
        }
        pub fn step(&mut self, dt: f32) {
            self.0.step(dt)
        }
        /// Tempo czasu; 0 to pauza.
        pub fn pace(&mut self, speed: f32) {
            self.0.run.paused = speed <= 0.0;
            if speed > 0.0 { self.0.run.speed = speed.min(600.0) }
        }
        /// Adres tablicy ze stanem w pamieci programu; dlugosc jest w ukladzie.
        pub fn state(&self) -> *const f32 {
            self.0.state().as_ptr()
        }
        pub fn info(&self, id: u32) -> Option<String> {
            self.0.info(id).map(|v| v.to_string())
        }
        pub fn summary(&self) -> String {
            self.0.summary().to_string()
        }
        /// Awaria o tym kluczu; zwraca tempo, przy ktorym warto na nia patrzec.
        pub fn act(&mut self, what: &str) -> f32 {
            self.0.act(what)
        }
        pub fn scram(&mut self) {
            self.0.scram()
        }
        pub fn power(&mut self, part: f64) {
            self.0.power(part)
        }
        /// Wymiana paliwa: "pokaz", "stop", "open", "close" albo miejsce dla haka, np. "rack 5".
        pub fn refuel(&mut self, what: &str) -> bool {
            self.0.refuel(what)
        }
        pub fn again(&mut self) {
            self.0.again()
        }
        pub fn panel(&self) -> String {
            self.0.panel().to_string()
        }
        /// Ta chwila pracy jako tekst i powrot do niej: na czas ponownego wczytania strony.
        pub fn save(&self) -> String {
            self.0.save()
        }
        pub fn restore(&mut self, text: &str) -> Result<(), String> {
            self.0.restore(text)
        }
    }

    #[wasm_bindgen]
    pub fn names() -> String {
        serde_json::to_string(&vr::names()).unwrap()
    }
    /// Zapis gry na liste: `{kind, at, name}`; brak, gdy nie ma czego pokazac.
    #[wasm_bindgen]
    pub fn entry(file: &str, text: &str) -> Option<String> {
        vr::entry(file, text).map(|v| v.to_string())
    }
    #[wasm_bindgen]
    pub fn english(on: bool) {
        tr::set_english(on)
    }
}

fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    println!("Ten program dziala w przegladarce: tools/web.sh vr, a potem python tools/vr.py");
}
