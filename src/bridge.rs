//! Most miedzy gra a swiatem 3D na stronie: web/bryla.js wczytuje go przy pierwszym wejsciu, a web/vr/live.js rysuje pod plotnem gry.

use elektrownia::app::deep::Eye;
use elektrownia::app::App;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    /// Przed klatka: mysz w pikselach plotna. Odpowiedz opisuje `App::deep_hear`.
    #[wasm_bindgen(catch, js_namespace = ["window", "bryla"])]
    fn ask(x: f32, y: f32) -> Result<Vec<f32>, JsValue>;
    #[wasm_bindgen(catch, js_namespace = ["window", "bryla"])]
    fn build(layout: &str) -> Result<(), JsValue>;
    /// Po klatce: stan elektrowni i reszta z `App::deep_meta`. Strona od razu rysuje swiat, wiec oba plotna pokazuja te sama chwile.
    #[wasm_bindgen(catch, js_namespace = ["window", "bryla"])]
    fn show(state: &[f32], meta: &[f32]) -> Result<(), JsValue>;
    #[wasm_bindgen(catch, js_namespace = ["window", "bryla"])]
    fn order(text: &str) -> Result<(), JsValue>;
    /// Lista przekrojow i ujec, gdy sie zmienila.
    #[wasm_bindgen(catch, js_namespace = ["window", "bryla"])]
    fn panes() -> Result<Option<String>, JsValue>;
    /// Nacisk w nastawni swiata 3D: patrz `App::deep_press`.
    #[wasm_bindgen(catch, js_namespace = ["window", "bryla"])]
    fn press() -> Result<Option<String>, JsValue>;
    /// To, co maja pokazac klawisze nastawni: patrz `App::deep_desk`.
    #[wasm_bindgen(catch, js_namespace = ["window", "bryla"])]
    fn desk(text: &str) -> Result<(), JsValue>;
    /// Telefon: widok 3D ma wlasna strone, zeby jego klopoty nie zabraly pamieci grze.
    #[wasm_bindgen(catch, js_namespace = ["window", "bryla"])]
    fn apart() -> Result<bool, JsValue>;
    /// Bity: 1 urzadzenie zglasza gogle, 2 to telefon, 4 gracz ma gogle na glowie, 8 swiat stoi i ma karte.
    #[wasm_bindgen(catch, js_namespace = ["window", "bryla"])]
    fn device() -> Result<u32, JsValue>;
    /// Gracz patrzy na plaski rysunek; `press`: gra chce teraz calej pamieci karty dla siebie.
    #[wasm_bindgen(catch, js_namespace = ["window", "bryla"])]
    fn rest(press: bool) -> Result<(), JsValue>;
}

/// Wielkosc plotna gry, gdy gracz w goglach trzyma ja jak tablet, i gestosc jego ekranu: patrz web/vr/desk.js.
pub const DESK: ([u32; 2], f32) = ([1080, 1440], 2.4);

/// Czy strona ma w ogole ten most; stara kopia w pamieci przegladarki moze go nie miec.
pub fn there() -> bool {
    web_sys::window().is_some_and(|w| w.get("bryla").is_some()) && !apart().unwrap_or(false)
}
/// Czy swiat stoi i ma swoja karte.
pub fn whole() -> bool {
    device().is_ok_and(|bits| bits & 8 != 0)
}

#[derive(Default)]
pub struct Bridge {
    /// Czy przy ostatnim odpoczynku gra chciala calej karty.
    pressed: bool,
}
impl Bridge {
    /// Przed klatka: co strona ma do powiedzenia.
    pub fn listen(&mut self, app: &mut App, mouse: [f32; 2]) {
        let bits = device().unwrap_or(0);
        app.deep_device(bits & 1 != 0, bits & 2 != 0, bits & 4 != 0);
        if !app.deep_wanted() {
            for o in app.deep.orders.drain(..) { let _ = order(&o); }
            let press = app.lush();
            if app.deep.awake || press != self.pressed { let _ = rest(press); }
            (app.deep.awake, self.pressed) = (false, press);
            return;
        }
        app.deep.awake = true;
        match ask(mouse[0], mouse[1]) {
            Ok(said) => app.deep_hear(&said),
            Err(e) => {
                web_sys::console::error_1(&e);
                app.deep.eye = Eye::Flat;
            }
        }
        if let Ok(Some(list)) = panes() { app.deep_panes(&list) }
        if let Ok(Some(t)) = press() { app.deep_press(&t) }
    }
    /// Po klatce: stan elektrowni. Idzie takze, zanim swiat jest gotowy, bo z niego powstaje.
    pub fn tell(&mut self, app: &mut App, size: [f32; 2], dt: f32) {
        if !app.deep_wanted() { return }
        let fail = |e: JsValue| web_sys::console::error_1(&e);
        if let Some(p) = app.deep_plan() { build(&p).unwrap_or_else(fail) }
        for o in std::mem::take(&mut app.deep.orders) { order(&o).unwrap_or_else(fail) }
        app.deep_state(dt);
        if let Some(t) = app.deep_desk() { let _ = desk(&t); }
        let meta = app.deep_meta(size[0], size[1], dt);
        show(&app.deep.state, &meta).unwrap_or_else(fail);
    }
}
