#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_arch = "wasm32")]
mod bridge;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use elektrownia::app::{App, Input, Key};
use elektrownia::audio::{Mixer, SR};
#[cfg(target_arch = "wasm32")]
use elektrownia::guard::{self, Level, Probe};
use elektrownia::keyboard::Keyboard;
use elektrownia::paint::Press;
use elektrownia::touch::{Fingers, Phase};
#[cfg(target_arch = "wasm32")]
use elektrownia::tr::tr;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use web_time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
#[cfg(not(target_arch = "wasm32"))]
use winit::window::Fullscreen;
use winit::window::{Window, WindowId};

/// Czy Windows wyswietla teraz w HDR, i jaka jasnosc szczytowa zglasza monitor.
#[cfg(windows)]
fn hdr_peak() -> Option<f32> {
    use windows::core::Interface;
    use windows::Win32::Graphics::Dxgi::Common::DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020 as PQ;
    use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1, IDXGIOutput6};
    unsafe {
        let f: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        let mut best = None;
        for a in 0.. {
            let Ok(ad) = f.EnumAdapters1(a) else { break };
            for o in 0.. {
                let Ok(out) = ad.EnumOutputs(o) else { break };
                if let Some(d) = out.cast::<IDXGIOutput6>().ok().and_then(|o| o.GetDesc1().ok()) {
                    if d.ColorSpace == PQ {
                        best = Some(d.MaxLuminance.clamp(400.0, 1000.0));
                    }
                }
            }
        }
        best
    }
}
#[cfg(not(windows))]
fn hdr_peak() -> Option<f32> {
    None
}

/// Gdzie zapisywac projekty: w katalogu ze zrodlami albo obok programu. Aplikacja na Macu
/// startuje w katalogu systemowym i nie moze pisac do siebie, wiec tam sluza Dokumenty.
fn folder() -> std::path::PathBuf {
    let here = std::path::PathBuf::from("projekty");
    if cfg!(target_arch = "wasm32") {
        return here;
    }
    if here.is_dir() || std::path::Path::new("Cargo.toml").exists() {
        return here;
    }
    if cfg!(target_os = "macos") {
        return std::env::var_os("HOME").map_or(here, |h| std::path::Path::new(&h).join("Documents").join("Elektrownia"));
    }
    std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join("projekty"))).unwrap_or(here)
}

/// Tekst ze schowka systemu. Osobna biblioteka nie jest potrzebna: Windows ma do tego kilka funkcji, a reszta wlasne polecenia.
#[cfg(windows)]
mod clipboard {
    use windows::Win32::Foundation::{HANDLE, HGLOBAL, HWND};
    use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData};
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE};
    /// CF_UNICODETEXT.
    const TEXT: u32 = 13;

    /// Schowek jest wspolny, wiec inny program moze go przez chwile trzymac.
    fn open() -> bool {
        (0..10).any(|n| { if n > 0 { std::thread::sleep(std::time::Duration::from_millis(5)) } unsafe { OpenClipboard(HWND::default()) }.is_ok() })
    }
    pub fn read() -> Option<String> {
        if !open() { return None }
        unsafe {
            let t = GetClipboardData(TEXT).ok().and_then(|h| {
                let h = HGLOBAL(h.0);
                let p = GlobalLock(h) as *const u16;
                if p.is_null() { return None }
                let all = std::slice::from_raw_parts(p, GlobalSize(h) / 2);
                let t = String::from_utf16_lossy(all.split(|c| *c == 0).next().unwrap_or(&[]));
                let _ = GlobalUnlock(h);
                Some(t)
            });
            let _ = CloseClipboard();
            t
        }
    }
    pub fn write(t: &str) {
        let all: Vec<u16> = t.replace('\n', "\r\n").encode_utf16().chain([0]).collect();
        if !open() { return }
        unsafe {
            let _ = EmptyClipboard();
            if let Ok(h) = GlobalAlloc(GMEM_MOVEABLE, all.len() * 2) {
                let p = GlobalLock(h) as *mut u16;
                if !p.is_null() {
                    std::ptr::copy_nonoverlapping(all.as_ptr(), p, all.len());
                    let _ = GlobalUnlock(h);
                    // Od tej chwili pamiec nalezy do systemu.
                    let _ = SetClipboardData(TEXT, HANDLE(h.0));
                }
            }
            let _ = CloseClipboard();
        }
    }
}
#[cfg(not(any(windows, target_arch = "wasm32")))]
mod clipboard {
    use std::io::Write;
    use std::process::{Command, Stdio};

    #[cfg(target_os = "macos")]
    const TOOLS: [[&[&str]; 2]; 1] = [[&["pbpaste"], &["pbcopy"]]];
    #[cfg(not(target_os = "macos"))]
    const TOOLS: [[&[&str]; 2]; 3] = [
        [&["wl-paste", "-n"], &["wl-copy"]],
        [&["xclip", "-selection", "clipboard", "-o"], &["xclip", "-selection", "clipboard"]],
        [&["xsel", "-b", "-o"], &["xsel", "-b", "-i"]],
    ];
    fn tool(c: &[&str]) -> Command {
        let mut t = Command::new(c[0]);
        // Bez tego Mac gubi polskie litery.
        t.args(&c[1..]).env("LC_CTYPE", "UTF-8").stderr(Stdio::null());
        t
    }
    pub fn read() -> Option<String> {
        TOOLS.iter().filter_map(|t| tool(t[0]).stdin(Stdio::null()).output().ok()).find(|o| o.status.success()).and_then(|o| String::from_utf8(o.stdout).ok())
    }
    pub fn write(text: &str) {
        for t in TOOLS {
            let Ok(mut c) = tool(t[1]).stdin(Stdio::piped()).stdout(Stdio::null()).spawn() else { continue };
            let sent = c.stdin.take().is_some_and(|mut i| i.write_all(text.as_bytes()).is_ok());
            if c.wait().is_ok_and(|s| s.success()) && sent { return }
        }
    }
}

/// Straznik karty graficznej na stronie (web/index.html).
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window)]
    fn karta_stan() -> u32;
    #[wasm_bindgen(js_namespace = window)]
    fn karta_odrzucone() -> String;
    #[wasm_bindgen(js_namespace = window)]
    fn karta_plotno() -> web_sys::HtmlCanvasElement;
    #[wasm_bindgen(js_namespace = window)]
    fn karta_w_tle() -> bool;
    /// Zwalnia plotno WebGL: to podane albo ostatnie. Karte WebGPU zwalnia samo `Device::destroy`.
    fn karta_oddaj(sheet: Option<web_sys::HtmlCanvasElement>);
    #[wasm_bindgen(js_namespace = window)]
    async fn karta_czekaj(gl: bool, failed: u32) -> wasm_bindgen::JsValue;
    /// Obraz z procesora na zwyklym plotnie nad gra; pusty je zdejmuje.
    #[wasm_bindgen(js_namespace = window)]
    fn karta_rysuj(wide: u32, high: u32, rgba: &[u8]);
    #[wasm_bindgen(js_namespace = window)]
    fn karta_raport(text: &str, english: bool);
    #[wasm_bindgen(js_namespace = window)]
    fn karta_czas() -> f32;
    #[wasm_bindgen(js_namespace = window)]
    fn karta_wpis(text: &str);
}

/// Pole tekstowe strony (web/index.html): dostaje stan edytora, oddaje to, co zrobil gracz.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_namespace = window)]
    fn kod(state: &str) -> Result<String, wasm_bindgen::JsValue>;
}

fn start_audio(mix: Arc<Mutex<Mixer>>) -> Option<cpal::Stream> {
    let dev = cpal::default_host().default_output_device()?;
    let cfg = dev.default_output_config().ok()?;
    let ch = cfg.channels() as usize;
    let ratio = SR as f32 / cfg.sample_rate().0 as f32;
    let (mut a, mut b, mut pos) = (0.0f32, 0.0f32, 1.0f32);
    let s = dev
        .build_output_stream(
            &cfg.into(),
            move |out: &mut [f32], _: &_| {
                let mut m = mix.lock().unwrap();
                for frame in out.chunks_mut(ch) {
                    while pos >= 1.0 {
                        a = b;
                        b = m.sample();
                        pos -= 1.0;
                    }
                    frame.fill(a + (b - a) * pos);
                    pos += ratio;
                }
            },
            |e| eprintln!("dzwiek: {e}"),
            None,
        )
        .ok()?;
    s.play().ok()?;
    Some(s)
}

struct Screen {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    press: Press,
    /// Format, w ktorym rysujemy; w przegladarce plotno samo nie umie sRGB.
    view: wgpu::TextureFormat,
}

/// Co zrobic, gdy karta zawodzi: kolejne stopnie widoku, probki obrazu i odtwarzanie po utracie karty.
#[cfg(target_arch = "wasm32")]
struct Watch {
    level: Level,
    /// Rysujemy przez WebGL, bo WebGPU zawiodlo calkiem.
    gl: bool,
    probe: Option<Probe>,
    /// Ile klatek widoku realistycznego pokazal ten stopien i przy ktorej nastepna probka.
    shown: u32,
    next: u32,
    /// Ktory rozruch byl na ostatniej probce: nowa elektrownia to nowy obraz.
    key: u32,
    /// Ile zlych probek z rzedu i ile razy przepadla karta.
    bad: u32,
    lost: Vec<Instant>,
    /// ?diagnoza: raport na ekranie.
    open: bool,
    /// ?diagnoza=czajnik: w kuchni zamiast w elektrowni.
    kettle: bool,
    told: Instant,
    sample: Vec<String>,
    history: Vec<String>,
    /// Czas klatki [ms]: srednia i najdluzszy ostatnio.
    beat: [f32; 2],
    /// Od ktorej klatki tempo jest wiarygodne.
    calm: u32,
}
#[cfg(target_arch = "wasm32")]
const MEMORY: &str = "grafika.txt";
#[cfg(target_arch = "wasm32")]
impl Watch {
    fn new(folder: &std::path::Path) -> Watch {
        let asked = web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default();
        let open = asked.contains("diagnoza");
        // Diagnoza sprawdza wszystko od poczatku.
        let level = elektrownia::store::read(&folder.join(MEMORY)).and_then(|t| guard::read(&t)).filter(|_| !open).unwrap_or(if asked.contains("prosty") { Level::Plain } else { Level::Full });
        Watch { level, gl: false, probe: None, shown: 0, next: 4, key: 0, bad: 0, lost: vec![], open, kettle: asked.contains("czajnik"), told: Instant::now(), sample: vec![], history: vec![], beat: [16.0, 0.0], calm: 90 }
    }
    /// `keep` zapamietuje stopien takze na nastepny raz.
    fn settle(&mut self, level: Level, folder: &std::path::Path, keep: bool) {
        (self.level, self.probe, self.shown, self.next, self.bad, self.calm) = (level, None, 0, 4, 0, 90);
        // Bez zapisu gra przy nastepnym starcie sprobuje od nowa, wiec nie ma o czym mowic graczowi.
        if !keep { return }
        let _ = elektrownia::store::write(&folder.join(MEMORY), &guard::write(level));
    }
}

struct Shell {
    #[cfg(target_arch = "wasm32")]
    watch: Watch,
    window: Option<Arc<Window>>,
    /// Karta przygotowuje sie w tle i sama odklada tu gotowy ekran.
    ready: Rc<RefCell<Option<Screen>>>,
    s: Option<Screen>,
    /// Od kiedy przegladarka nie daje karty. Do jej powrotu schemat rysuje procesor.
    #[cfg(target_arch = "wasm32")]
    dark: Rc<std::cell::Cell<Option<Instant>>>,
    #[cfg(target_arch = "wasm32")]
    soft: Option<elektrownia::soft::Soft>,
    /// Gracz otworzyl widok 3D w karcie obok i jeszcze nie wrocil do gry.
    #[cfg(target_arch = "wasm32")]
    visited: bool,
    /// Gra w tle oddala karte widokowi 3D z karty obok.
    #[cfg(target_arch = "wasm32")]
    given: bool,
    /// Numer ostatniego pytania o karte: odpowiedz na starsze pytanie do niczego sie juz nie przyda.
    #[cfg(target_arch = "wasm32")]
    turn: Rc<std::cell::Cell<u32>>,
    fingers: Fingers,
    keyboard: Keyboard,
    app: App,
    input: Input,
    /// Ostatnio skopiowany tekst, gdyby schowek systemu nie dzialal.
    #[cfg(not(target_arch = "wasm32"))]
    copied: String,
    #[cfg(not(target_arch = "wasm32"))]
    server: Option<elektrownia::serve::Server>,
    mix: Arc<Mutex<Mixer>>,
    audio: Option<cpal::Stream>,
    last: Instant,
    checked: Instant,
    #[cfg(target_arch = "wasm32")]
    bridge: bridge::Bridge,
    /// Wielkosc plotna na stronie, gdy gra lezy na tablecie w goglach.
    #[cfg(target_arch = "wasm32")]
    page: Option<[u32; 2]>,
}

impl Shell {
    /// Otwiera widok 3D w przegladarce. Serwer rusza za pierwszym razem i konczy sie razem z gra.
    #[cfg(not(target_arch = "wasm32"))]
    fn visit(&mut self, to: &str) {
        use elektrownia::serve::{browse, pages, Server};
        if self.server.is_none() { self.server = Server::open(pages(), self.app.folder.clone()).ok() }
        let address = self.server.as_ref().map(|s| s.address(to));
        if !address.as_ref().is_some_and(|a| browse(a)) { self.app.unopened(address) }
    }
    /// Ten stopien widoku realistycznego zawiodl: nastepny jest lzejszy, a ostatni to schemat.
    #[cfg(target_arch = "wasm32")]
    fn lower(&mut self, why: &str, keep: bool) {
        let w = &mut self.watch;
        let line = format!("{}: {why}", w.level.name());
        karta_wpis(&line);
        w.history.push(line);
        w.settle(w.level.lower(), &self.app.folder, keep);
        if let Some(s) = &mut self.s { s.press.settle(w.level) }
        if w.level == Level::Flat { self.app.plain() }
    }
    /// Karta przepadla, na przyklad gdy system odebral ja przegladarce: nowe plotno, nowa karta, a gra trwa dalej.
    #[cfg(target_arch = "wasm32")]
    fn revive(&mut self, why: &str) {
        let Some(s) = self.s.take() else { return };
        let w = &mut self.watch;
        w.history.push(format!("{}: {why}", tr("odtworzenie karty")));
        w.lost.retain(|t| t.elapsed() < Duration::from_secs(300));
        w.lost.push(Instant::now());
        // Pierwsza utrata moze byc przypadkiem, chyba ze przyszla zaraz po wlaczeniu widoku. Gdy obok dziala swiat 3D albo gry
        // nikt nie widzi, winny jest kto inny i widok realistyczny nie traci stopnia.
        let blame = self.app.vivid() && !self.visited && !self.app.deep.awake && !karta_w_tle() && (w.lost.len() > 1 || w.shown < 600);
        // WebGPU, ktore ciagle pada, zastepuje WebGL.
        w.gl |= s.press.flat || w.lost.len() > 3 || why.contains("ekran");
        (w.probe, w.shown, w.next, w.bad) = (None, 0, 4, 0);
        let (window, gl) = (s.window.clone(), w.gl);
        drop(s);
        // Jedna utrata moze sie juz nie powtorzyc, wiec zapamietujemy dopiero druga.
        let often = w.lost.len() > 1;
        if blame { self.lower(tr("karta przepadła"), often) }
        self.app.ready = false;
        self.seek(window, gl);
    }
    /// Prosi o karte na nowym plotnie, a do jej przyjscia rysuje procesor.
    #[cfg(target_arch = "wasm32")]
    fn seek(&mut self, window: Arc<Window>, gl: bool) {
        self.dark.set(Some(Instant::now()));
        self.turn.set(self.turn.get() + 1);
        window.request_redraw();
        wasm_bindgen_futures::spawn_local(Screen::obtain(window, gl, true, self.ready.clone(), self.dark.clone(), self.turn.clone()));
    }
    /// Klatka bez karty: ta sama gra, a schemat rysuje procesor.
    #[cfg(target_arch = "wasm32")]
    fn by_hand(&mut self) {
        let (Some(from), Some(w)) = (self.dark.get(), self.window.clone()) else { return };
        w.request_redraw();
        // Zwykla utrata karty mija w ulamku sekundy i nie warto dla niej zmieniac obrazu.
        if from.elapsed() < Duration::from_millis(700) { return }
        if self.soft.is_none() {
            self.last = Instant::now();
            self.watch.history.push(tr("obraz z procesora").into());
        }
        let dt = self.last.elapsed().as_secs_f32().min(0.05);
        self.last = Instant::now();
        (self.app.hdr, self.app.dpi, self.app.flat) = (None, w.scale_factor() as f32, true);
        self.app.dim(true);
        let size = w.inner_size();
        let f = self.play([size.width.max(1) as f32, size.height.max(1) as f32], dt);
        let soft = self.soft.get_or_insert_with(Default::default);
        let from = Instant::now();
        soft.draw(self.app.paint(), &f);
        soft.paced(1000.0 * from.elapsed().as_secs_f32());
        karta_rysuj(soft.size[0] as u32, soft.size[1] as u32, &soft.rgba);
        self.tell();
    }
    /// Przed klatka: czy karta jest i czy widok realistyczny jest gotowy.
    #[cfg(target_arch = "wasm32")]
    fn guard(&mut self) {
        let state = karta_stan();
        if state & 2 != 0 { return self.revive(tr("utrata")) }
        if std::mem::take(&mut self.app.again) {
            self.watch.settle(Level::Plain, &self.app.folder, true);
            if let Some(s) = &mut self.s { s.press.settle(Level::Plain) }
        }
        if state & 4 != 0 {
            let names = karta_odrzucone();
            let real = self.s.as_ref().is_some_and(|s| s.press.real.is_some());
            if names.contains("ekran") && !self.watch.gl { return self.revive(&format!("{}: ekran", tr("odrzucone"))) }
            if real { self.lower(&format!("{}: {names}", tr("odrzucone")), true) }
        } else if state & 8 != 0 {
            // Blad poza przygotowaniem: czy naprawde szkodzi, powie probka.
            karta_odrzucone();
            self.watch.next = self.watch.next.min(self.watch.shown + 1);
        }
        let Some(s) = &mut self.s else { return };
        s.press.level = self.watch.level;
        self.app.ready = false;
        // Telefon nie ma pamieci na oba widoki naraz: ten, na ktory nikt nie patrzy, oddaje ja drugiemu.
        if self.app.deep.frugal && self.app.deep_wanted() && s.press.real.is_some() { s.press.settle(self.watch.level) }
        if self.app.vivid() {
            let new = s.press.real.is_none();
            s.press.prepare();
            self.app.ready = !new && karta_stan() & 1 == 0;
        }
    }
    /// Po klatce: probka obrazu i raport.
    #[cfg(target_arch = "wasm32")]
    fn inspect(&mut self, f: &elektrownia::paint::Frame, dt: f32) {
        let ms = 1000.0 * dt;
        let w = &mut self.watch;
        w.beat = [w.beat[0] + (ms - w.beat[0]) * 0.05, (w.beat[1] * 0.99).max(ms)];
        let field = self.app.paint().world.as_ref().map(|w| (w.field, w.key));
        let mut slow = false;
        if let (Some((field, key)), Some(s)) = (field, &mut self.s) {
            w.shown += 1;
            if key != w.key { (w.key, w.next) = (key, w.next.min(w.shown + 60)) }
            // Karta nie nadaza, a nie procesor: najpierw oszczedniejsze liczenie, potem lzejszy stopien. Zawsze po spokojnym pomiarze.
            let work = karta_czas();
            if w.shown > w.calm && w.beat[0] > 25.0 && work > 0.7 * w.beat[0] {
                w.calm = w.shown + 90;
                if let Some(r) = s.press.real.as_mut().filter(|r| r.level == Level::Full) {
                    if r.thrift < elektrownia::real::THRIFT { r.thrift += 1 } else { slow = w.beat[0] > 40.0 }
                    w.history.push(format!("{} {:.0} ms, {} {}", tr("klatka"), w.beat[0], tr("oszczędzanie"), r.thrift));
                }
            }
            if w.probe.is_none() && w.shown >= w.next {
                w.probe = s.press.probe(field, f.screen);
                // Najczesciej na poczatku, a potem mniej wiecej co pol minuty.
                w.next = w.shown + if w.shown < 60 { 40 } else { 1800 };
            }
        }
        if let Some(sample) = w.probe.as_ref().and_then(|p| p.result()) {
            w.probe = None;
            let fault = sample.fault();
            let what = fault.clone().unwrap_or(tr("obraz jest").into());
            w.sample = std::iter::once(format!("{} ({}): {what}", tr("Próbka"), w.level.name())).chain(sample.maps.iter().map(|m| format!("  {}", m.line()))).collect();
            w.bad = if fault.is_some() { w.bad + 1 } else { 0 };
            if fault.is_some() { w.next = w.shown + 1 }
            if let (Some(why), true) = (fault, w.bad > 1) { self.lower(&why, true) }
        }
        if slow { self.lower(tr("za wolno"), false) }
        self.tell();
    }
    /// ?diagnoza: co widac i dlaczego.
    #[cfg(target_arch = "wasm32")]
    fn tell(&mut self) {
        let w = &mut self.watch;
        if w.open && w.told.elapsed() > Duration::from_millis(500) {
            w.told = Instant::now();
            let now = tr(if self.s.is_none() { "schemat z procesora, przeglądarka nie daje karty" } else if self.app.flat { "schemat (WebGL)" } else if !self.app.vivid() { "schemat" } else if self.app.ready { "realistyczny" } else { "przygotowanie potoków" });
            let mut text = vec![
                format!("{}: {now} | {}: {}", tr("Widok"), tr("stopień"), w.level.name()),
                format!("{} {:.1} ms, {} {:.0} ms, {} {:.1} ms, {} {}", tr("klatka"), w.beat[0], tr("najdłuższa"), w.beat[1], tr("praca karty"), karta_czas(), tr("oszczędzanie"), self.s.as_ref().and_then(|s| s.press.real.as_ref()).map_or(0, |r| r.thrift)),
            ];
            text.extend(w.sample.iter().cloned());
            if !w.history.is_empty() { text.push(format!("{}: {}", tr("Przebieg"), w.history.join("; "))) }
            karta_raport(&text.join("\n"), elektrownia::tr::english());
        }
    }

    fn redraw(&mut self) {
        if self.s.is_none() {
            self.s = self.ready.borrow_mut().take();
            if let Some(s) = &mut self.s {
                self.last = Instant::now();
                // Okno moglo zmienic wielkosc, gdy karta sie przygotowywala.
                let size = s.window.inner_size();
                (s.config.width, s.config.height) = (size.width.max(1), size.height.max(1));
                s.surface.configure(&s.press.device, &s.config);
                self.app.flat = s.press.flat;
                #[cfg(target_arch = "wasm32")]
                {
                    // Nowa karta nie zna ani liter, ani wody.
                    self.app.paint().renew();
                    let back = self.dark.take().is_some();
                    if self.soft.take().is_some() { karta_rysuj(0, 0, &[]) }
                    self.app.dim(false);
                    // Swiat 3D przepadl razem z karta: druga awaria pod rzad zabralaby gre na dwie minuty, wiec wraca do niego dopiero gracz.
                    if back && self.app.deep_wanted() && !bridge::whole() { self.app.deep_fell() }
                }
                if s.press.flat && self.app.real { self.app.plain() }
            }
        }
        #[cfg(target_arch = "wasm32")]
        self.guard();
        #[cfg(target_arch = "wasm32")]
        if self.s.is_none() { return self.by_hand() }
        let Some(s) = &mut self.s else { return };
        if self.checked.elapsed() > Duration::from_secs(2) {
            self.app.hdr = hdr_peak();
            self.checked = Instant::now();
        }
        // Po przerwie (np. przesuwanie okna) nie nadrabiamy calego czasu naraz.
        let gone = self.last.elapsed().as_secs_f32();
        let dt = gone.min(0.05);
        self.last = Instant::now();
        let float = s.view == wgpu::TextureFormat::Rgba16Float;
        if !float {
            self.app.hdr = None;
        }
        #[cfg(target_arch = "wasm32")]
        {
            // Tablet w goglach ma stala wielkosc, a po ich zdjeciu plotno wraca do rozmiaru strony.
            let size = if self.app.deep.worn { self.page.get_or_insert([s.config.width, s.config.height]); Some(bridge::DESK.0) } else { self.page.take() };
            if let Some([w, h]) = size.filter(|q| [s.config.width, s.config.height] != *q) {
                (s.config.width, s.config.height) = (w, h);
                s.surface.configure(&s.press.device, &s.config);
            }
        }
        self.app.dpi = s.window.scale_factor() as f32;
        #[cfg(target_arch = "wasm32")]
        if self.app.deep.worn { self.app.dpi = bridge::DESK.1 }
        let size = [s.config.width as f32, s.config.height as f32];
        let f = self.play(size, dt);
        let Some(s) = &mut self.s else { return };
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(to) = self.app.snap.take() {
            let data = s.press.shoot(self.app.paint(), &f);
            // Kodowanie duzego obrazu trwa, wiec nie zatrzymuje gry.
            let [w, h] = f.screen;
            std::thread::spawn(move || elektrownia::store::picture(&to, w as u32, h as u32, &data).unwrap_or_else(|e| eprintln!("zrzut: {e}")));
        }
        match s.surface.get_current_texture() {
            Ok(t) => {
                s.press.draw(self.app.paint(), &f, &t.texture.create_view(&wgpu::TextureViewDescriptor { format: Some(s.view), ..Default::default() }));
                t.present();
                #[cfg(target_arch = "wasm32")]
                self.inspect(&f, gone);
                #[cfg(not(target_arch = "wasm32"))]
                let _ = gone;
            }
            Err(_) => s.surface.configure(&s.press.device, &s.config),
        }
        if let Some(w) = &self.window { w.request_redraw() }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(to) = self.app.visit.take() { self.visit(&to) }
    }
    /// Jedna chwila gry bez samego rysowania: ruch, wejscie, dzwiek i rozmowa ze strona.
    fn play(&mut self, size: [f32; 2], dt: f32) -> elektrownia::paint::Frame {
        #[cfg(target_arch = "wasm32")]
        if self.input.pressed { self.visited = false }
        self.app.full = self.window.as_ref().and_then(|w| screen_state(w));
        if !self.app.noting() && !self.app.deep() { self.app.flow(dt) }
        #[cfg(target_arch = "wasm32")]
        self.bridge.listen(&mut self.app, self.input.mouse);
        let f = self.app.frame(&self.input, size[0], size[1], dt);
        #[cfg(target_arch = "wasm32")]
        self.bridge.tell(&mut self.app, size, dt);
        if let (true, Some(w)) = (std::mem::take(&mut self.app.fill), &self.window) { fill_screen(w, self.app.full == Some(true)) }
        #[cfg(target_arch = "wasm32")]
        if let Some(to) = self.app.visit.take() {
            self.visited = true;
            visit(&to);
        }
        #[cfg(target_arch = "wasm32")]
        if self.app.naming() && self.input.touch {
            // Prompt przegladarki, bo plotno nie wysunie klawiatury telefonu.
            let name = web_sys::window().and_then(|w| w.prompt_with_message_and_default("", &self.app.plan.name).ok()?);
            self.app.rename(name);
        }
        #[cfg(target_arch = "wasm32")]
        // Odpowiedz na klawisz wraca do pola w tej samej klatce, zeby nie zderzyla sie z nastepnym.
        for _ in 0..4 {
            let state = self.app.sheet().and_then(|s| serde_json::to_string(&s).ok()).unwrap_or_default();
            if !kod(&state).is_ok_and(|said| self.app.hear(&said)) { break }
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(t) = self.app.copied.take() {
            clipboard::write(&t);
            self.copied = t;
        }
        self.input.settle();
        let mut m = self.mix.lock().unwrap();
        for (snd, v, r) in self.app.sounds.drain(..) {
            m.play(snd, v, r);
        }
        m.target = self.app.loops;
        f
    }
}

fn key(c: KeyCode) -> Option<Key> {
    Some(match c {
        KeyCode::Space => Key::Space,
        KeyCode::Escape => Key::Escape,
        KeyCode::Delete => Key::Delete,
        KeyCode::Enter | KeyCode::NumpadEnter => Key::Enter,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::KeyF => Key::F,
        KeyCode::KeyR => Key::R,
        KeyCode::KeyS => Key::S,
        KeyCode::KeyV => Key::V,
        KeyCode::KeyZ => Key::Z,
        KeyCode::KeyY => Key::Y,
        KeyCode::KeyH => Key::H,
        KeyCode::KeyL => Key::L,
        KeyCode::ArrowLeft => Key::Left,
        KeyCode::ArrowRight => Key::Right,
        KeyCode::ArrowUp => Key::Up,
        KeyCode::ArrowDown => Key::Down,
        KeyCode::Digit1 => Key::One,
        KeyCode::Digit2 => Key::Two,
        KeyCode::Digit3 => Key::Three,
        KeyCode::Digit4 => Key::Four,
        KeyCode::Home => Key::Home,
        KeyCode::End => Key::End,
        KeyCode::PageUp => Key::PageUp,
        KeyCode::PageDown => Key::PageDown,
        KeyCode::Tab => Key::Tab,
        KeyCode::KeyA => Key::A,
        KeyCode::KeyC => Key::C,
        KeyCode::KeyX => Key::X,
        _ => return None,
    })
}

impl Screen {
    /// WebGPU, a gdy przegladarka go obiecuje, ale nie daje, WebGL na nowym plotnie. Gdy nie daje niczego, czeka, az znowu da:
    /// w tym czasie `dark` mowi grze, ze rysuje procesor.
    #[cfg(target_arch = "wasm32")]
    async fn obtain(window: Arc<Window>, mut gl: bool, again: bool, ready: Rc<RefCell<Option<Screen>>>, dark: Rc<std::cell::Cell<Option<Instant>>>, turn: Rc<std::cell::Cell<u32>>) {
        let mine = turn.get();
        for n in 0.. {
            let fresh = n == 0 && !again;
            let api = if fresh { 0.0 } else { karta_czekaj(gl, n).await.as_f64().unwrap_or(1.0) };
            if turn.get() != mine { return }
            let sheet = (!fresh).then(karta_plotno);
            if let Some(s) = Screen::new(window.clone(), sheet.clone(), gl || api == 1.0).await {
                if turn.get() != mine {
                    // W tym czasie gracz przeszedl do karty obok.
                    s.press.device.destroy();
                    drop(s);
                    return sheet.into_iter().for_each(|c| karta_oddaj(Some(c)));
                }
                *ready.borrow_mut() = Some(s);
                return window.request_redraw();
            }
            if turn.get() != mine { return }
            // Adapter byl, a urzadzenia nie ma: to WebGPU do niczego sie nie nadaje.
            gl |= api == 2.0;
            if dark.get().is_none() { dark.set(Some(Instant::now())) }
            window.request_redraw();
        }
    }
    /// `sheet` to osobne plotno, gdy to od okna juz sie do niczego nie nadaje. Brak, gdy nie ma karty.
    async fn new(window: Arc<Window>, #[cfg(target_arch = "wasm32")] sheet: Option<web_sys::HtmlCanvasElement>, #[cfg(target_arch = "wasm32")] gl: bool) -> Option<Screen> {
        // W przegladarce WebGPU, a gdy go nie ma, WebGL.
        let backends = if cfg!(target_arch = "wasm32") { wgpu::Backends::BROWSER_WEBGPU | wgpu::Backends::GL } else { wgpu::Backends::PRIMARY };
        #[cfg(target_arch = "wasm32")]
        let backends = {
            // Adres z ?gl na koncu wymusza WebGL, gdyby WebGPU nic nie pokazywalo.
            let forced = web_sys::window().and_then(|w| w.location().search().ok()).is_some_and(|q| q.contains("gl"));
            if forced || gl { wgpu::Backends::GL } else { backends }
        };
        let inst = wgpu::util::new_instance_with_webgpu_detection(&wgpu::InstanceDescriptor { backends, ..Default::default() }).await;
        #[cfg(target_arch = "wasm32")]
        let surface = match sheet { Some(c) => inst.create_surface(wgpu::SurfaceTarget::Canvas(c)), None => inst.create_surface(window.clone()) }.ok()?;
        #[cfg(not(target_arch = "wasm32"))]
        let surface = inst.create_surface(window.clone()).expect("powierzchnia");
        let ad = inst
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await?;
        let caps = surface.get_capabilities(&ad);
        // Mieszanie kolorow jest liniowe, wiec potrzebny jest format liniowy albo sRGB.
        // HDR rozpoznajemy tylko w Windows, wiec gdzie indziej format zmiennoprzecinkowy nic nie daje.
        let want = [wgpu::TextureFormat::Rgba16Float, wgpu::TextureFormat::Bgra8UnormSrgb, wgpu::TextureFormat::Rgba8UnormSrgb];
        let want = &want[if cfg!(windows) { 0 } else { 1 }..];
        let format = want.iter().copied().find(|f| caps.formats.contains(f)).unwrap_or(caps.formats[0]);
        let view = format.add_srgb_suffix();
        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            // W przegladarce pod plotnem gry lezy swiat 3D. WebGL ma przezroczyste plotno samo z siebie i nie zna tego ustawienia.
            alpha_mode: if ad.get_info().backend == wgpu::Backend::BrowserWebGpu { wgpu::CompositeAlphaMode::PreMultiplied } else { caps.alpha_modes[0] },
            view_formats: if view == format { vec![] } else { vec![view] },
        };
        let press = Press::open(&ad, view).await?;
        surface.configure(&press.device, &config);
        window.request_redraw();
        Some(Screen { window, surface, config, press, view })
    }
}

impl ApplicationHandler for Shell {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let look = Window::default_attributes().with_title("Elektrownia");
        #[cfg(not(target_arch = "wasm32"))]
        let look = look.with_inner_size(winit::dpi::PhysicalSize::new(2560, 1300)).with_maximized(true);
        #[cfg(target_arch = "wasm32")]
        let look = {
            use winit::platform::web::WindowAttributesExtWebSys;
            look.with_append(true).with_prevent_default(false)
        };
        let window = Arc::new(el.create_window(look).expect("okno"));
        self.window = Some(window.clone());
        #[cfg(not(target_arch = "wasm32"))]
        {
            let s = pollster::block_on(Screen::new(window)).expect("karta graficzna z DirectX 12, Vulkan albo Metal");
            s.window.request_redraw();
            *self.ready.borrow_mut() = Some(s);
        }
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(Screen::obtain(window, false, false, self.ready.clone(), self.dark.clone(), self.turn.clone()));
    }

    /// Koniec gry inna droga niz przycisk okna, na przyklad Cmd+Q.
    fn exiting(&mut self, _: &ActiveEventLoop) {
        self.app.put_by();
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        // Przegladarka pozwala grac dzwiekom dopiero po pierwszym kliknieciu.
        let touched = matches!(e, WindowEvent::Touch(t) if t.phase == TouchPhase::Ended);
        if self.audio.is_none() && cfg!(target_arch = "wasm32") && (touched || matches!(e, WindowEvent::MouseInput { .. } | WindowEvent::KeyboardInput { .. })) {
            self.audio = start_audio(self.mix.clone());
        }
        if !matches!(e, WindowEvent::ModifiersChanged(_)) { self.keyboard.pass() }
        let i = &mut self.input;
        match e {
            WindowEvent::CloseRequested => if self.app.leave() { el.exit() },
            #[cfg(target_arch = "wasm32")]
            WindowEvent::Resized(size) if self.page.is_some() => self.page = Some([size.width.max(1), size.height.max(1)]),
            WindowEvent::Resized(size) => {
                if let Some(s) = self.s.as_mut().filter(|_| size.width > 0 && size.height > 0) {
                    s.config.width = size.width;
                    s.config.height = size.height;
                    s.surface.configure(&s.press.device, &s.config);
                }
            }
            WindowEvent::RedrawRequested => self.redraw(),
            WindowEvent::ModifiersChanged(m) => {
                // Windows zglasza AltGr jako Ctrl z Alt, a to nim pisze sie polskie litery.
                let m = m.state();
                let ctrl = m.control_key() && !m.alt_key() || cfg!(target_os = "macos") && m.super_key();
                self.keyboard.hold(i, ctrl, m.shift_key(), cfg!(target_arch = "wasm32"));
            }
            WindowEvent::CursorMoved { position, .. } => {
                i.mouse = [position.x as f32, position.y as f32];
                i.touch = false;
            }
            WindowEvent::Touch(t) => {
                let phase = match t.phase {
                    TouchPhase::Started => Phase::Down,
                    TouchPhase::Moved => Phase::Move,
                    TouchPhase::Ended => Phase::Up,
                    TouchPhase::Cancelled => Phase::Lost,
                };
                let dpi = self.window.as_ref().map_or(1.0, |w| w.scale_factor() as f32);
                self.fingers.event(i, t.id, phase, [t.location.x as f32, t.location.y as f32], dpi);
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let down = state == ElementState::Pressed;
                match button {
                    MouseButton::Left => {
                        i.left = down;
                        i.pressed |= down;
                        i.shift |= down && self.keyboard.shift;
                        i.released |= !down;
                    }
                    MouseButton::Right | MouseButton::Middle => i.pan = down,
                    _ => {}
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                i.wheel += match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.0,
                };
            }
            // Klawisz trzymany przy powrocie do okna wcisnieto gdzie indziej.
            WindowEvent::KeyboardInput { is_synthetic: true, .. } => {}
            // W edytorze programu klawisze pisza, a nie steruja gra.
            #[cfg(not(target_arch = "wasm32"))]
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed && self.app.writing() && event.physical_key != KeyCode::F11 => {
                let k = if let PhysicalKey::Code(c) = event.physical_key { key(c) } else { None };
                let text = if self.keyboard.ctrl && k == Some(Key::V) { clipboard::read().unwrap_or_else(|| self.copied.clone()) } else { event.text.map(|t| t.to_string()).unwrap_or_default() };
                i.strokes.push(self.keyboard.stroke(k, text));
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                let code = if let PhysicalKey::Code(c) = event.physical_key { Some(c) } else { None };
                self.keyboard.press(i, code.and_then(key), event.text.as_deref().unwrap_or_default(), event.repeat);
                if code == Some(KeyCode::F11) && !event.repeat {
                    if let Some(s) = &self.s { fill_screen(&s.window, screen_state(&s.window) == Some(true)) }
                }
                if code == Some(KeyCode::F9) && !event.repeat { self.app.remark() }
            }
            _ => {}
        }
    }
}

/// Czy gra zajmuje caly ekran. Brak, gdy przegladarka na to nie pozwala, jak Safari na iPhonie.
#[cfg(not(target_arch = "wasm32"))]
fn screen_state(w: &Window) -> Option<bool> {
    Some(w.fullscreen().is_some())
}
#[cfg(not(target_arch = "wasm32"))]
fn fill_screen(w: &Window, on: bool) {
    w.set_fullscreen((!on).then_some(Fullscreen::Borderless(None)));
}
#[cfg(target_arch = "wasm32")]
fn screen_state(_: &Window) -> Option<bool> {
    let d = web_sys::window()?.document()?;
    d.fullscreen_enabled().then(|| d.fullscreen_element().is_some())
}
#[cfg(target_arch = "wasm32")]
fn fill_screen(_: &Window, on: bool) {
    let Some(d) = web_sys::window().and_then(|w| w.document()) else { return };
    // Cala strona, nie samo plotno, zeby widac bylo takze komunikaty.
    if on { d.exit_fullscreen() } else if let Some(e) = d.document_element() { let _ = e.request_fullscreen(); }
}
#[cfg(target_arch = "wasm32")]
fn has_view() -> bool {
    true
}
#[cfg(not(target_arch = "wasm32"))]
fn has_view() -> bool {
    elektrownia::serve::there()
}
/// Otwiera widok 3D w karcie obok gry, zawsze tej samej. Gdy przegladarka na to nie pozwala, to w tej samej: praca gracza jest juz zapisana.
#[cfg(target_arch = "wasm32")]
fn visit(to: &str) {
    let Some(w) = web_sys::window() else { return };
    if !matches!(w.open_with_url_and_target(to, "widok-3d"), Ok(Some(_))) { let _ = w.location().set_href(to); }
}

/// Czy system albo przegladarka mowi po polsku.
#[cfg(target_arch = "wasm32")]
fn polish_system() -> bool {
    web_sys::window().and_then(|w| w.navigator().language()).is_some_and(|l| elektrownia::tr::polish(&l))
}
#[cfg(windows)]
fn polish_system() -> bool {
    // Jezyk, w ktorym Windows pokazuje swoje okna. Mlodsze 10 bitow to sam jezyk, bez kraju.
    unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() & 0x3ff == 0x15 }
}
#[cfg(target_os = "macos")]
fn polish_system() -> bool {
    // Program otwarty z Findera nie dostaje zmiennej LANG. Pierwszy na liscie jest jezyk systemu.
    let Ok(o) = std::process::Command::new("defaults").args(["read", "-g", "AppleLanguages"]).output() else { return false };
    String::from_utf8_lossy(&o.stdout).split(['(', ')', ',', '"', '\n', ' ']).find(|t| !t.is_empty()).is_some_and(elektrownia::tr::polish)
}
#[cfg(not(any(target_arch = "wasm32", windows, target_os = "macos")))]
fn polish_system() -> bool {
    ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|v| std::env::var(v).ok()).find(|v| !v.is_empty()).is_some_and(|v| elektrownia::tr::polish(&v))
}

fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    env_logger::init();
    #[cfg(target_arch = "wasm32")]
    std::panic::set_hook(Box::new(broken));
    let mix = Arc::new(Mutex::new(Mixer::new()));
    let audio = if cfg!(target_arch = "wasm32") { None } else { start_audio(mix.clone()) };
    let el = EventLoop::new().expect("petla zdarzen");
    el.set_control_flow(ControlFlow::Poll);
    let mut app = App::new();
    app.hdr = hdr_peak();
    app.folder = folder();
    app.field = cfg!(target_arch = "wasm32");
    app.solid = has_view();
    app.greet(polish_system());
    #[cfg(target_arch = "wasm32")]
    {
        app.deep.there = bridge::there();
        // Adres z dopiskiem ?3d otwiera gre od razu w widoku 3D.
        let asked = web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default();
        if app.deep.there && asked.contains("3d") { app.straight() }
    }
    app.remind();
    #[cfg(target_arch = "wasm32")]
    let watch = Watch::new(&app.folder);
    #[cfg(target_arch = "wasm32")]
    if watch.open {
        // Raport ma mowic o widoku realistycznym, wiec strona od razu go wlacza na gotowej elektrowni.
        app.open(if watch.kettle { elektrownia::plan::Plan::kettle() } else { elektrownia::plan::Plan::ready(elektrownia::plan::Fuel::Pool) });
        app.start();
        app.real = true;
    } else {
        app.beaten = watch.level == Level::Flat;
    }
    let shell = Shell {
        #[cfg(target_arch = "wasm32")]
        watch,
        window: None,
        ready: Default::default(),
        s: None,
        #[cfg(target_arch = "wasm32")]
        dark: Default::default(),
        #[cfg(target_arch = "wasm32")]
        soft: None,
        #[cfg(target_arch = "wasm32")]
        visited: false,
        #[cfg(target_arch = "wasm32")]
        given: false,
        #[cfg(target_arch = "wasm32")]
        turn: Default::default(),
        fingers: Fingers::default(),
        keyboard: Keyboard::default(),
        app,
        input: Input::default(),
        #[cfg(not(target_arch = "wasm32"))]
        copied: String::new(),
        #[cfg(not(target_arch = "wasm32"))]
        server: None,
        mix,
        audio,
        last: Instant::now(),
        checked: Instant::now(),
        #[cfg(target_arch = "wasm32")]
        bridge: Default::default(),
        #[cfg(target_arch = "wasm32")]
        page: None,
    };
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut shell = shell;
        el.run_app(&mut shell).expect("okno");
    }
    #[cfg(target_arch = "wasm32")]
    {
        let game = Rc::new(RefCell::new(shell));
        GAME.with(|g| *g.borrow_mut() = Some(game.clone()));
        winit::platform::web::EventLoopExtWebSys::spawn_app(el, Shared(game));
    }
}

/// Gra jest wspolna dla okna i dla gogli: gdy gracz ma je na glowie, przegladarka nie rysuje strony, wiec klatki daje swiat 3D.
#[cfg(target_arch = "wasm32")]
struct Shared(Rc<RefCell<Shell>>);
#[cfg(target_arch = "wasm32")]
thread_local! {
    static GAME: RefCell<Option<Rc<RefCell<Shell>>>> = const { RefCell::new(None) };
}
#[cfg(target_arch = "wasm32")]
impl ApplicationHandler for Shared {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        self.0.borrow_mut().resumed(el);
    }
    fn exiting(&mut self, el: &ActiveEventLoop) {
        self.0.borrow_mut().exiting(el);
    }
    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, e: WindowEvent) {
        let mut g = self.0.borrow_mut();
        if g.app.deep.worn && matches!(e, WindowEvent::RedrawRequested | WindowEvent::CursorMoved { .. } | WindowEvent::MouseInput { .. } | WindowEvent::MouseWheel { .. } | WindowEvent::Touch(_)) { return }
        g.window_event(el, id, e);
    }
}
/// Jedna klatka gry na zyczenie gogli, z tym, co zrobil palec albo promien na tablecie: 0 nic, 1 dotyka, 2 jedzie, 3 puszcza.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn pulse(x: f32, y: f32, phase: u32) {
    let Some(game) = GAME.with(|g| g.borrow().clone()) else { return };
    let free = game.try_borrow_mut();
    if let Ok(mut g) = free {
        let g = &mut *g;
        if let Some(p) = [Phase::Down, Phase::Move, Phase::Up].get(phase.wrapping_sub(1) as usize) { g.fingers.event(&mut g.input, u64::MAX, *p, [x, y], bridge::DESK.1) }
        g.redraw();
    }
}
/// Gracz nacisnal Wstecz w telefonie. Zwraca, czy gra miala dokad sie cofnac.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn wstecz() -> bool {
    let Some(game) = GAME.with(|g| g.borrow().clone()) else { return false };
    let free = game.try_borrow_mut();
    let Ok(mut g) = free else { return true };
    let was = g.app.step_back();
    if let Some(w) = &g.window { w.request_redraw() }
    was
}
/// Strona zniknela z ekranu. Gdy gracz poszedl ogladac 3D w karcie obok (albo `other`: tamta karta sama o to prosi), telefon
/// potrzebuje tam calej pamieci grafiki, wiec gra oddaje swoja karte.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hidden(other: bool) {
    let Some(game) = GAME.with(|g| g.borrow().clone()) else { return };
    let free = game.try_borrow_mut();
    if let Ok(mut g) = free {
        let g = &mut *g;
        // Bez karty i bez obrazu z procesora gra dopiero startuje.
        if !(g.visited || other) || !g.app.deep.frugal || g.given || g.s.is_none() && g.dark.get().is_none() { return }
        // Po powrocie ta sama droga do karty co przedtem: pytanie o WebGPU, ktorego nie ma, trwaloby kilkanascie sekund.
        g.watch.gl |= g.s.as_ref().is_some_and(|s| s.press.flat);
        let s = g.s.take().or_else(|| g.ready.borrow_mut().take());
        g.turn.set(g.turn.get() + 1);
        g.dark.set(None);
        g.given = true;
        g.app.ready = false;
        if let Some(s) = s {
            s.press.device.destroy();
            drop(s);
            karta_oddaj(None);
        }
        g.watch.probe = None;
        g.watch.history.push(tr("karta oddana widokowi 3D").into());
    }
}
/// Strona znowu jest na ekranie: gra bierze karte z powrotem. Zwraca, czy to telefon, na ktorym druga karta ma teraz oddac swoja.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn shown() -> bool {
    let Some(game) = GAME.with(|g| g.borrow().clone()) else { return false };
    let free = game.try_borrow_mut();
    let Ok(mut g) = free else { return false };
    let g = &mut *g;
    if let (true, Some(w)) = (std::mem::take(&mut g.given), g.window.clone()) {
        let gl = g.watch.gl;
        g.seek(w, gl);
    }
    g.app.deep.frugal
}
/// Nazwa i liczby elementu dla karty w goglach.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn element(id: u32) -> Option<String> {
    GAME.with(|g| g.borrow().clone())?.try_borrow().ok()?.app.deep_element(id)
}

/// Blad w przegladarce: wpis w konsoli i komunikat na stronie zamiast martwego obrazu.
#[cfg(target_arch = "wasm32")]
fn broken(info: &std::panic::PanicHookInfo) {
    web_sys::console::error_1(&info.to_string().into());
    if let Some(e) = web_sys::window().and_then(|w| w.document()?.get_element_by_id("stan")) {
        let _ = e.remove_attribute("hidden");
        e.set_text_content(Some(&format!("Gra się zatrzymała. / The game has stopped.\n\n{info}")));
    }
}
