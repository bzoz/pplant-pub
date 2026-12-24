#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use elektrownia::app::{App, Input, Key};
use elektrownia::audio::{Mixer, SR};
use elektrownia::paint::Press;
use elektrownia::touch::{Fingers, Phase};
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

struct Shell {
    window: Option<Arc<Window>>,
    /// Karta przygotowuje sie w tle i sama odklada tu gotowy ekran.
    ready: Rc<RefCell<Option<Screen>>>,
    s: Option<Screen>,
    fingers: Fingers,
    app: App,
    input: Input,
    mix: Arc<Mutex<Mixer>>,
    audio: Option<cpal::Stream>,
    last: Instant,
    checked: Instant,
}

impl Shell {
    fn redraw(&mut self) {
        if self.s.is_none() {
            self.s = self.ready.borrow_mut().take();
            self.last = Instant::now();
            if let Some(s) = &mut self.s {
                // Okno moglo zmienic wielkosc, gdy karta sie przygotowywala.
                let size = s.window.inner_size();
                (s.config.width, s.config.height) = (size.width.max(1), size.height.max(1));
                s.surface.configure(&s.press.device, &s.config);
                self.app.flat = s.press.flat;
            }
        }
        let Some(s) = &mut self.s else { return };
        if self.checked.elapsed() > Duration::from_secs(2) {
            self.app.hdr = hdr_peak();
            self.checked = Instant::now();
        }
        // Po przerwie (np. przesuwanie okna) nie nadrabiamy calego czasu naraz.
        let dt = self.last.elapsed().as_secs_f32().min(0.05);
        self.last = Instant::now();
        let float = s.view == wgpu::TextureFormat::Rgba16Float;
        if !float {
            self.app.hdr = None;
        }
        self.app.dpi = s.window.scale_factor() as f32;
        self.app.full = screen_state(&s.window);
        self.app.flow(dt);
        let f = self.app.frame(&self.input, s.config.width as f32, s.config.height as f32, dt);
        if std::mem::take(&mut self.app.fill) { fill_screen(&s.window, self.app.full == Some(true)) }
        #[cfg(target_arch = "wasm32")]
        if self.app.naming() && self.input.touch {
            // Prompt przegladarki, bo plotno nie wysunie klawiatury telefonu.
            let name = web_sys::window().and_then(|w| w.prompt_with_message_and_default("", &self.app.plan.name).ok()?);
            self.app.rename(name);
        }
        self.input.settle();
        {
            let mut m = self.mix.lock().unwrap();
            for (snd, v, r) in self.app.sounds.drain(..) {
                m.play(snd, v, r);
            }
            m.target = self.app.loops;
        }
        match s.surface.get_current_texture() {
            Ok(t) => {
                s.press.draw(self.app.paint(), &f, &t.texture.create_view(&wgpu::TextureViewDescriptor { format: Some(s.view), ..Default::default() }));
                t.present();
            }
            Err(_) => s.surface.configure(&s.press.device, &s.config),
        }
        s.window.request_redraw();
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
        _ => return None,
    })
}

impl Screen {
    async fn new(window: Arc<Window>) -> Screen {
        // W przegladarce WebGPU, a gdy go nie ma, WebGL.
        let backends = if cfg!(target_arch = "wasm32") { wgpu::Backends::BROWSER_WEBGPU | wgpu::Backends::GL } else { wgpu::Backends::PRIMARY };
        #[cfg(target_arch = "wasm32")]
        let backends = {
            // Adres z ?gl na koncu wymusza WebGL, gdyby WebGPU nic nie pokazywalo.
            let forced = web_sys::window().and_then(|w| w.location().search().ok()).is_some_and(|q| q.contains("gl"));
            if forced { wgpu::Backends::GL } else { backends }
        };
        let inst = wgpu::util::new_instance_with_webgpu_detection(&wgpu::InstanceDescriptor { backends, ..Default::default() }).await;
        let surface = inst.create_surface(window.clone()).expect("powierzchnia");
        let ad = inst
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .expect("karta graficzna z DirectX 12, Vulkan, Metal, WebGPU albo WebGL");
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
            alpha_mode: caps.alpha_modes[0],
            view_formats: if view == format { vec![] } else { vec![view] },
        };
        let press = Press::new(&ad, view).await;
        surface.configure(&press.device, &config);
        window.request_redraw();
        Screen { window, surface, config, press, view }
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
        let ready = self.ready.clone();
        let make = async move {
            let s = Screen::new(window).await;
            s.window.request_redraw();
            *ready.borrow_mut() = Some(s);
        };
        #[cfg(not(target_arch = "wasm32"))]
        pollster::block_on(make);
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(make);
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        // Przegladarka pozwala grac dzwiekom dopiero po pierwszym kliknieciu.
        let touched = matches!(e, WindowEvent::Touch(t) if t.phase == TouchPhase::Ended);
        if self.audio.is_none() && cfg!(target_arch = "wasm32") && (touched || matches!(e, WindowEvent::MouseInput { .. } | WindowEvent::KeyboardInput { .. })) {
            self.audio = start_audio(self.mix.clone());
        }
        let i = &mut self.input;
        match e {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(size) => {
                if let Some(s) = self.s.as_mut().filter(|_| size.width > 0 && size.height > 0) {
                    s.config.width = size.width;
                    s.config.height = size.height;
                    s.surface.configure(&s.press.device, &s.config);
                }
            }
            WindowEvent::RedrawRequested => self.redraw(),
            WindowEvent::ModifiersChanged(m) => i.ctrl = m.state().control_key() || cfg!(target_os = "macos") && m.state().super_key(),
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
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                if let Some(t) = &event.text {
                    i.text.push_str(t);
                }
                let PhysicalKey::Code(c) = event.physical_key else { return };
                if c == KeyCode::F11 && !event.repeat {
                    if let Some(s) = &self.s { fill_screen(&s.window, screen_state(&s.window) == Some(true)) }
                }
                if let Some(k) = key(c).filter(|&k| !event.repeat || k == Key::Backspace) {
                    i.keys.push(k);
                }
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
    let shell = Shell {
        window: None,
        ready: Default::default(),
        s: None,
        fingers: Fingers::default(),
        app,
        input: Input::default(),
        mix,
        audio,
        last: Instant::now(),
        checked: Instant::now(),
    };
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut shell = shell;
        el.run_app(&mut shell).expect("okno");
    }
    #[cfg(target_arch = "wasm32")]
    winit::platform::web::EventLoopExtWebSys::spawn_app(el, shell);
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
