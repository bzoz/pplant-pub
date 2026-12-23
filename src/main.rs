#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use elektrownia::app::{App, Input, Key};
use elektrownia::audio::{Mixer, SR};
use elektrownia::paint::Press;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Fullscreen, Window, WindowId};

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
}

struct Shell {
    s: Option<Screen>,
    app: App,
    input: Input,
    mix: Arc<Mutex<Mixer>>,
    _audio: Option<cpal::Stream>,
    last: Instant,
    checked: Instant,
}

impl Shell {
    fn redraw(&mut self) {
        let Some(s) = &mut self.s else { return };
        if self.checked.elapsed() > Duration::from_secs(2) {
            self.app.hdr = hdr_peak();
            self.checked = Instant::now();
        }
        // Po przerwie (np. przesuwanie okna) nie nadrabiamy calego czasu naraz.
        let dt = self.last.elapsed().as_secs_f32().min(0.05);
        self.last = Instant::now();
        let float = s.config.format == wgpu::TextureFormat::Rgba16Float;
        if !float {
            self.app.hdr = None;
        }
        let f = self.app.frame(&self.input, s.config.width as f32, s.config.height as f32, dt);
        self.input.pressed = false;
        self.input.released = false;
        self.input.wheel = 0.0;
        self.input.keys.clear();
        self.input.text.clear();
        {
            let mut m = self.mix.lock().unwrap();
            for (snd, v, r) in self.app.sounds.drain(..) {
                m.play(snd, v, r);
            }
            m.target = self.app.loops;
        }
        match s.surface.get_current_texture() {
            Ok(t) => {
                s.press.draw(self.app.paint(), &f, &t.texture.create_view(&Default::default()));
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
        KeyCode::Digit1 => Key::One,
        KeyCode::Digit2 => Key::Two,
        KeyCode::Digit3 => Key::Three,
        KeyCode::Digit4 => Key::Four,
        _ => return None,
    })
}

impl ApplicationHandler for Shell {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.s.is_some() {
            return;
        }
        let look = Window::default_attributes().with_title("Elektrownia").with_inner_size(winit::dpi::PhysicalSize::new(2560, 1300)).with_maximized(true);
        let window = Arc::new(el.create_window(look).expect("okno"));
        let inst = wgpu::Instance::new(&wgpu::InstanceDescriptor { backends: wgpu::Backends::PRIMARY, ..Default::default() });
        let surface = inst.create_surface(window.clone()).expect("powierzchnia");
        let ad = pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .expect("karta graficzna z DirectX 12, Vulkan albo Metal");
        let caps = surface.get_capabilities(&ad);
        // Mieszanie kolorow jest liniowe, wiec potrzebny jest format liniowy albo sRGB.
        // HDR rozpoznajemy tylko w Windows, wiec gdzie indziej format zmiennoprzecinkowy nic nie daje.
        let want = [wgpu::TextureFormat::Rgba16Float, wgpu::TextureFormat::Bgra8UnormSrgb, wgpu::TextureFormat::Rgba8UnormSrgb];
        let want = &want[if cfg!(windows) { 0 } else { 1 }..];
        let format = want.iter().copied().find(|f| caps.formats.contains(f)).unwrap_or(caps.formats[0]);
        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
        };
        let press = Press::new(&ad, format);
        surface.configure(&press.device, &config);
        window.request_redraw();
        self.s = Some(Screen { window, surface, config, press });
        self.last = Instant::now();
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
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
            WindowEvent::CursorMoved { position, .. } => i.mouse = [position.x as f32, position.y as f32],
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
                    if let Some(s) = &self.s {
                        let on = s.window.fullscreen().is_some();
                        s.window.set_fullscreen((!on).then_some(Fullscreen::Borderless(None)));
                    }
                }
                if let Some(k) = key(c).filter(|&k| !event.repeat || k == Key::Backspace) {
                    i.keys.push(k);
                }
            }
            _ => {}
        }
    }
}

fn main() {
    env_logger::init();
    let mix = Arc::new(Mutex::new(Mixer::new()));
    let audio = start_audio(mix.clone());
    let el = EventLoop::new().expect("petla zdarzen");
    el.set_control_flow(ControlFlow::Poll);
    let mut app = App::new();
    app.hdr = hdr_peak();
    app.folder = folder();
    let mut shell = Shell { s: None, app, input: Input::default(), mix, _audio: audio, last: Instant::now(), checked: Instant::now() };
    el.run_app(&mut shell).expect("okno");
}
