//! Rysowanie wektorowe na karcie: ksztalty, tekst i materialy. Kolejnosc dodawania = kolejnosc na ekranie.

use crate::flow::SHEET;
use crate::guard::{Level, Probe};
use crate::real::{Real, World};
use bytemuck::{Pod, Zeroable};
use std::collections::HashMap;

pub type V2 = [f32; 2];
pub type Col = [f32; 4];

/// Kolor z zapisu 0xRRGGBB.
pub const fn hex(v: u32) -> Col {
    [((v >> 16) & 255) as f32 / 255.0, ((v >> 8) & 255) as f32 / 255.0, (v & 255) as f32 / 255.0, 1.0]
}
pub fn alpha(c: Col, a: f32) -> Col {
    [c[0], c[1], c[2], c[3] * a]
}
pub fn blend(a: Col, b: Col, k: f32) -> Col {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, Debug)]
pub struct Shape {
    pub ab: [f32; 4],
    pub geo: [f32; 4],
    pub col: Col,
    pub alt: [f32; 4],
    pub mat: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct Frame {
    pub screen: V2,
    pub org: V2,
    pub zoom: f32,
    pub time: f32,
    pub pad0: f32,
    pub white: f32,
    pub srgb: f32,
    /// O ile jasniej swieci srodek poswiaty na ekranie HDR.
    pub boost: f32,
    pub pad: [f32; 2],
    /// Przelamany okret i jego maly rysunek (shape.wgsl).
    pub rift: [f32; 4],
    pub bow: [f32; 4],
    pub mini: [f32; 4],
    /// Niebo za oknami hali, tylko w widoku realistycznym.
    pub pane: [[f32; 4]; 2],
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weight {
    Regular,
    Medium,
    Bold,
}
use Weight::*;

pub(crate) const SIDE: usize = 2048;

struct Glyph {
    uv: [f32; 4],
    off: V2,
    size: V2,
    step: f32,
}

/// Lista ksztaltow jednej klatki razem z czcionka.
pub struct Paint {
    pub shapes: Vec<Shape>,
    /// Widok realistyczny pod interfejsem; brak, gdy rysujemy schemat.
    pub world: Option<World>,
    /// Interfejs lezy na przezroczystym plotnie, bo to, co pod nim, rysuje strona.
    pub bare: bool,
    fonts: [fontdue::Font; 3],
    glyphs: HashMap<(char, u16, Weight), Glyph>,
    pub(crate) atlas: Vec<u8>,
    pen: (usize, usize, usize),
    dirty: bool,
    /// Woda i para piksel po pikselu oraz ile wierszy tego obrazu jest nowych.
    pub sheet: Vec<[u8; 4]>,
    pub rows: usize,
    /// Plakietki z liczbami, ktore juz leza na rysunku: podpisy je omijaja.
    pub busy: Vec<[f32; 4]>,
    /// Rozlozone podpisy elementow.
    pub names: Vec<([f32; 4], &'static str)>,
    /// Jak jasno jest za podpisami, 0..1. W dzien i w parze dostaja ciemne tlo.
    pub glare: f32,
    /// Przelamany okret: przelom, czesc dziobowa i maly rysunek calosci.
    pub rift: [f32; 4],
    pub bow: [f32; 4],
    pub mini: [f32; 4],
}

impl Default for Paint {
    fn default() -> Self {
        Self::new()
    }
}

impl Paint {
    pub fn new() -> Self {
        let f = |b: &[u8]| fontdue::Font::from_bytes(b, Default::default()).expect("czcionka");
        Paint {
            shapes: vec![],
            world: None,
            bare: false,
            fonts: [
                f(include_bytes!("../assets/font/Barlow-Regular.ttf")),
                f(include_bytes!("../assets/font/Barlow-Medium.ttf")),
                f(include_bytes!("../assets/font/Barlow-SemiBold.ttf")),
            ],
            glyphs: HashMap::new(),
            atlas: vec![0; SIDE * SIDE],
            pen: (0, 0, 0),
            dirty: true,
            sheet: vec![],
            rows: 0,
            busy: vec![],
            names: vec![],
            glare: 0.0,
            rift: [0.0; 4],
            bow: [0.0; 4],
            mini: [0.0; 4],
        }
    }

    /// Nowa karta nie zna ani liter, ani obrazu wody.
    pub fn renew(&mut self) {
        self.dirty = true;
        self.rows = self.sheet.len() / SHEET[0];
    }

    pub fn push(&mut self, s: Shape) {
        self.shapes.push(s);
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Col) {
        self.push(Shape { ab: [x, y, x + w, y + h], geo: [0.0, r, 0.0, 0.0], col: c, ..Default::default() });
    }
    pub fn frame(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, s: f32, c: Col) {
        self.push(Shape { ab: [x, y, x + w, y + h], geo: [0.0, r, s, 0.0], col: c, ..Default::default() });
    }
    pub fn line(&mut self, a: V2, b: V2, w: f32, c: Col) {
        self.push(Shape { ab: [a[0], a[1], b[0], b[1]], geo: [1.0, w, 0.0, 0.0], col: c, ..Default::default() });
    }
    pub fn dash(&mut self, a: V2, b: V2, w: f32, period: f32, c: Col) {
        self.push(Shape { ab: [a[0], a[1], b[0], b[1]], geo: [1.0, w, 0.0, period], col: c, ..Default::default() });
    }
    pub fn disc(&mut self, x: f32, y: f32, r: f32, c: Col) {
        self.push(Shape { ab: [x, y, x, y], geo: [7.0, r, 0.0, 0.0], col: c, ..Default::default() });
    }
    pub fn ring(&mut self, x: f32, y: f32, r: f32, s: f32, c: Col) {
        self.push(Shape { ab: [x, y, x, y], geo: [7.0, r, s, 0.0], col: c, ..Default::default() });
    }
    pub fn glow(&mut self, x: f32, y: f32, r: f32, c: Col) {
        self.push(Shape { ab: [x, y, x, y], geo: [5.0, r, 0.0, 0.0], col: c, ..Default::default() });
    }
    pub fn tri(&mut self, a: V2, b: V2, c: V2, s: f32, col: Col) {
        self.push(Shape { ab: [a[0], a[1], b[0], b[1]], geo: [3.0, 0.0, s, 0.0], col, alt: [c[0], c[1], 0.0, 0.0], ..Default::default() });
    }

    fn glyph(&mut self, c: char, px: u16, w: Weight) -> &Glyph {
        let key = (c, px, w);
        if !self.glyphs.contains_key(&key) {
            let (m, bits) = self.fonts[w as usize].rasterize(c, px as f32);
            let (mut x, mut y, mut row) = self.pen;
            if x + m.width + 1 > SIDE {
                (x, y, row) = (0, y + row + 1, 0);
            }
            if y + m.height >= SIDE {
                // Po wielu zmianach wielkosci okna litery sie nie mieszcza: zaczynamy od nowa.
                self.glyphs.clear();
                self.atlas.fill(0);
                (x, y, row) = (0, 0, 0);
            }
            for r in 0..m.height {
                let to = (y + r) * SIDE + x;
                self.atlas[to..to + m.width].copy_from_slice(&bits[r * m.width..(r + 1) * m.width]);
            }
            self.pen = (x + m.width + 1, y, row.max(m.height));
            self.dirty = true;
            let s = SIDE as f32;
            self.glyphs.insert(key, Glyph {
                uv: [x as f32 / s, y as f32 / s, (x + m.width) as f32 / s, (y + m.height) as f32 / s],
                off: [m.xmin as f32, -(m.ymin as f32) - m.height as f32],
                size: [m.width as f32, m.height as f32],
                step: m.advance_width,
            });
        }
        &self.glyphs[&key]
    }

    pub fn width(&mut self, s: &str, px: f32, w: Weight) -> f32 {
        s.chars().map(|c| self.glyph(c, px.round() as u16, w).step).sum()
    }
    /// Tekst od lewej; `y` to linia pisma.
    pub fn text(&mut self, x: f32, y: f32, s: &str, px: f32, w: Weight, col: Col) -> f32 {
        let (mut x, y) = (x, y.round());
        for c in s.chars() {
            let g = self.glyph(c, px.round() as u16, w);
            let (uv, off, size, step) = (g.uv, g.off, g.size, g.step);
            if size[0] > 0.0 {
                let (gx, gy) = ((x + off[0]).round(), y + off[1]);
                self.push(Shape { ab: [gx, gy, gx + size[0], gy + size[1]], geo: [2.0, 0.0, 0.0, 0.0], col, alt: uv, ..Default::default() });
            }
            x += step;
        }
        x
    }
    pub fn right(&mut self, x: f32, y: f32, s: &str, px: f32, w: Weight, col: Col) {
        let wide = self.width(s, px, w);
        self.text(x - wide, y, s, px, w, col);
    }
    pub fn center(&mut self, x: f32, y: f32, s: &str, px: f32, w: Weight, col: Col) {
        let wide = self.width(s, px, w);
        self.text(x - wide / 2.0, y, s, px, w, col);
    }
    /// Przycina litery dodane od `from` do prostokata od lewego gornego do prawego dolnego rogu.
    pub fn crop(&mut self, from: usize, to: [f32; 4]) {
        for q in self.shapes[from..].iter_mut().filter(|q| q.geo[0] == 2.0) {
            for n in 0..2 {
                let (a, b) = (q.ab[n], q.ab[n + 2]);
                let cut = |y: f32| y.clamp(to[n], to[n + 2]).clamp(a, b);
                let uv = |y: f32| q.alt[n] + (q.alt[n + 2] - q.alt[n]) * (y - a) / (b - a);
                let (y0, y1) = (cut(a), cut(b));
                (q.alt[n], q.alt[n + 2]) = (uv(y0), uv(y1));
                (q.ab[n], q.ab[n + 2]) = (y0, y1);
            }
        }
        let mut n = 0;
        self.shapes.retain(|q| { n += 1; n <= from || q.geo[0] != 2.0 || q.ab[3] > q.ab[1] && q.ab[2] > q.ab[0] });
    }
    /// Tekst lamany do szerokosci; zwraca y pod ostatnim wierszem.
    /// Wielkosc pisma, przy ktorej tekst zajmie najwyzej tyle linii.
    pub fn fitting(&mut self, wide: f32, s: &str, px: f32, w: Weight, lines: usize) -> f32 {
        let mut px = px;
        while px > 7.0 {
            let (mut n, mut at) = (1, 0.0);
            let gap = self.width(" ", px, w);
            for word in s.split(' ') {
                let one = self.width(word, px, w);
                if at > 0.0 && at + gap + one > wide { (n, at) = (n + 1, one) } else { at += one + if at > 0.0 { gap } else { 0.0 } }
            }
            if n <= lines && (lines > 1 || at <= wide) { break }
            px = px.round() - 1.0;
        }
        px
    }
    pub fn wrap(&mut self, x: f32, y: f32, wide: f32, s: &str, px: f32, col: Col) -> f32 {
        let (mut line, mut y) = (String::new(), y);
        for word in s.split(' ') {
            let next = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && self.width(&next, px, Regular) > wide {
                self.text(x, y, &line, px, Regular, col);
                y += (px * 1.4).round();
                line = word.to_string();
            } else {
                line = next;
            }
        }
        self.text(x, y, &line, px, Regular, col);
        y + (px * 1.4).round()
    }
}

/// Uklad jednego ksztaltu w buforze.
pub const LAYOUT: wgpu::VertexBufferLayout = wgpu::VertexBufferLayout {
    array_stride: std::mem::size_of::<Shape>() as u64,
    step_mode: wgpu::VertexStepMode::Instance,
    attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4],
};

/// Czesc na karcie.
pub struct Press {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pipe: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    shapes: wgpu::Buffer,
    room: usize,
    atlas: wgpu::Texture,
    sheet: wgpu::Texture,
    group: wgpu::BindGroup,
    format: wgpu::TextureFormat,
    glass: Option<crate::glass::Glass>,
    pub real: Option<Real>,
    /// Ile z widoku realistycznego ta karta ma liczyc.
    pub level: Level,
    /// Karta nie umie liczyc, wiec nie bedzie widoku realistycznego.
    pub flat: bool,
}

/// Liczba z 16 bitow, liniowa, jako bajt sRGB.
fn half(b: u16) -> u8 {
    let (e, m) = ((b >> 10 & 31) as i32, (b & 1023) as f32 / 1024.0);
    let v = if b >> 15 == 1 { 0.0 } else if e == 0 { m * 2.0f32.powi(-14) } else if e == 31 { 1.0 } else { (1.0 + m) * 2.0f32.powi(e - 15) };
    let v = v.min(1.0);
    (255.0 * if v <= 0.0031308 { 12.92 * v } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 } + 0.5) as u8
}

impl Press {
    pub async fn new(adapter: &wgpu::Adapter, format: wgpu::TextureFormat) -> Self {
        Self::open(adapter, format).await.expect("karta")
    }
    /// Brak, gdy karta odmawia urzadzenia.
    pub async fn open(adapter: &wgpu::Adapter, format: wgpu::TextureFormat) -> Option<Self> {
        // WebGL daje mniej niz WebGPU, ale schematowi to wystarcza.
        let flat = adapter.get_info().backend == wgpu::Backend::Gl;
        let limits = if flat {
            wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits())
        } else {
            wgpu::Limits::default()
        };
        let want = wgpu::DeviceDescriptor { required_limits: limits, ..Default::default() };
        let (device, queue) = adapter.request_device(&want, None).await.ok()?;
        let sh = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ekran"),
            source: wgpu::ShaderSource::Wgsl(concat!(include_str!("shape.wgsl"), include_str!("engine.wgsl"), include_str!("wreck.wgsl"), include_str!("paint.wgsl")).into()),
        });
        let pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ekran"),
            layout: None,
            vertex: wgpu::VertexState { module: &sh, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[LAYOUT] },
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &sh,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview: None,
            cache: None,
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: std::mem::size_of::<Frame>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let atlas = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: SIDE as u32, height: SIDE as u32, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let sheet = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: SHEET[0] as u32, height: SHEET[1] as u32, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let samp = device.create_sampler(&wgpu::SamplerDescriptor::default());
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipe.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&atlas.create_view(&Default::default())) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&samp) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&sheet.create_view(&Default::default())) },
            ],
        });
        let room = 4096;
        let shapes = Self::buffer(&device, room);
        Some(Press { device, queue, pipe, uniform, shapes, room, atlas, sheet, group, format, real: None, glass: None, level: Level::Full, flat })
    }

    pub(crate) fn buffer(d: &wgpu::Device, n: usize) -> wgpu::Buffer {
        d.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (n * std::mem::size_of::<Shape>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    /// Przygotowuje widok realistyczny, zanim bedzie potrzebny.
    pub fn prepare(&mut self) {
        if self.real.is_none() && !self.flat && self.level != Level::Flat { self.real = Some(Real::new(&self.device, self.format, &self.sheet, self.level)) }
    }
    /// Zmienia, ile karta ma liczyc; widok powstanie od nowa.
    pub fn settle(&mut self, level: Level) {
        self.level = level;
        if let Some(r) = self.real.take() { r.free() }
    }
    /// Probka tego, co `draw` wlasnie narysowal.
    pub fn probe(&self, field: [f32; 4], screen: V2) -> Option<Probe> {
        Some(self.real.as_ref()?.probe(&self.device, &self.queue, field, screen, self.format))
    }

    /// Rysuje klatke obok ekranu i oddaje jej piksele RGBA.
    pub fn shoot(&mut self, p: &mut Paint, f: &Frame) -> Vec<u8> {
        let (w, h) = (f.screen[0] as u32, f.screen[1] as u32);
        let size = wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 };
        let tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        // Plik nie zna HDR, wiec biel jest zwykla.
        self.draw(p, &Frame { white: 1.0, boost: 0.0, ..*f }, &tex.create_view(&Default::default()));
        let float = self.format == wgpu::TextureFormat::Rgba16Float;
        let bytes = if float { 8 } else { 4 };
        let row = (w * bytes).next_multiple_of(256);
        let buf = self.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (row * h) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut e = self.device.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(tex.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, size);
        self.queue.submit([e.finish()]);
        buf.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("mapowanie"));
        self.device.poll(wgpu::Maintain::Wait);
        let data = buf.slice(..).get_mapped_range();
        let swap = matches!(self.format, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb);
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for line in data.chunks(row as usize) {
            for q in line[..(w * bytes) as usize].chunks(bytes as usize) {
                let c = if float { std::array::from_fn(|n| half(u16::from_le_bytes([q[2 * n], q[2 * n + 1]]))) } else if swap { [q[2], q[1], q[0]] } else { [q[0], q[1], q[2]] };
                out.extend([c[0], c[1], c[2], 255]);
            }
        }
        out
    }

    pub fn draw(&mut self, p: &mut Paint, f: &Frame, out: &wgpu::TextureView) {
        if p.shapes.len() > self.room {
            self.room = p.shapes.len().next_power_of_two();
            self.shapes = Self::buffer(&self.device, self.room);
        }
        if std::mem::take(&mut p.dirty) {
            self.queue.write_texture(
                self.atlas.as_image_copy(),
                &p.atlas,
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(SIDE as u32), rows_per_image: None },
                self.atlas.size(),
            );
        }
        let rows = std::mem::take(&mut p.rows);
        if rows > 0 {
            self.queue.write_texture(
                self.sheet.as_image_copy(),
                bytemuck::cast_slice(&p.sheet[..rows * SHEET[0]]),
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * SHEET[0] as u32), rows_per_image: None },
                wgpu::Extent3d { width: SHEET[0] as u32, height: rows as u32, depth_or_array_layers: 1 },
            );
        }
        self.queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(f));
        self.queue.write_buffer(&self.shapes, 0, bytemuck::cast_slice(&p.shapes));
        let sheet = p.bare.then(|| {
            let (d, format) = (&self.device, self.format);
            self.glass.get_or_insert_with(|| crate::glass::Glass::new(d, format)).sheet(d, f.screen.map(|v| v as u32))
        });
        // Plaski rysunek nie potrzebuje szyby, a jej obraz jest wielkosci ekranu.
        if !p.bare { if let Some(g) = &mut self.glass { g.clear() } }
        let world = p.world.as_ref().filter(|_| !p.bare);
        if world.is_some() { self.prepare() }
        let real = self.real.as_mut().zip(world).map(|(r, w)| { r.draw(&self.device, &self.queue, w, f); &*r });
        let mut e = self.device.create_command_encoder(&Default::default());
        {
            let mut r = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: sheet.as_ref().unwrap_or(out),
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(if p.bare { wgpu::Color::TRANSPARENT } else { wgpu::Color::BLACK }), store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            if let Some(real) = real { real.show(&mut r) }
            r.set_pipeline(&self.pipe);
            r.set_bind_group(0, &self.group, &[]);
            r.set_vertex_buffer(0, self.shapes.slice(..));
            r.draw(0..4, 0..p.shapes.len() as u32);
        }
        if let Some(g) = self.glass.as_ref().filter(|_| p.bare) { g.lay(&mut e, out) }
        self.queue.submit([e.finish()]);
    }
}
