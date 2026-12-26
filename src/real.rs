//! Widok realistyczny: ksztalty elektrowni zamienione na piksele sceny, a na nich gaz, swiatlo i poswiata.
//! Sluzy tylko do ogladania. Skad i ile czego leci, mowi model elektrowni.

use crate::paint::{Frame, Press, Shape, LAYOUT, V2};
use bytemuck::{Pod, Zeroable};
use wgpu::BindingResource as R;

/// Scena w pikselach; siatka predkosci gazu jest dwa razy rzadsza.
pub const SCENE: [u32; 2] = [1920, 1344];
const GRID: [u32; 2] = [SCENE[0] / 2, SCENE[1] / 2];
const HDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// Iteracje cisnienia gazu, parzyscie: wynik ma wrocic do pierwszej tekstury.
const RELAX: usize = 40;
const MIPS: u32 = 5;
const RAYS: u32 = 645_120;
const BLOOM: usize = 6;
const EMITS: usize = 256;

/// Skad leci gaz: miejsce i predkosc w jednostkach rysunku, promien, ile czego.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, Debug)]
pub struct Emit {
    pub at: V2,
    pub r: f32,
    /// Rozpychanie: ile gazu przybywa w komorce na klatke.
    pub push: f32,
    /// Para, dym, kurz, zar.
    pub what: [f32; 4],
    pub v: V2,
    /// Jak mocno narzuca predkosc, 0..1.
    pub hold: f32,
    pub pad: f32,
}

/// Wycinek swiata, ktory zamieniamy na piksele.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Window {
    /// Punkt rysunku w lewym gornym rogu sceny.
    pub from: V2,
    /// Jednostek rysunku na piksel sceny.
    pub unit: f32,
}

impl Window {
    /// Okno, w ktorym caly projekt miesci sie z zapasem na boki i na pare nad chlodnia.
    pub fn around(e: [f32; 4]) -> Self {
        let unit = ((e[2] - e[0] + 180.0) / 1540.0).max((e[3] - e[1] + 420.0) / 1130.0).max(0.6);
        let (w, h) = (SCENE[0] as f32 * unit, SCENE[1] as f32 * unit);
        Window { from: [(e[0] + e[2]) / 2.0 - w / 2.0, (e[1] + e[3]) / 2.0 - h / 2.0 + 10.0 * unit], unit }
    }
    /// Okno na okret: im szerzej patrzymy, tym wiecej morza i tym wieksze piksele, az do calego kadluba.
    /// Skoki sa rzadkie, bo zmiana okna czysci gaz.
    pub fn along(near: [f32; 4], whole: [f32; 4], seen: [f32; 2]) -> Self {
        let mut w = Window::around(near);
        let most = Window::entire(whole);
        if seen[0] >= w.from[0] && seen[1] <= w.from[0] + w.size()[0] { return w }
        while seen[1] - seen[0] > 0.7 * w.size()[0] {
            let (size, unit) = (w.size(), w.unit * std::f32::consts::SQRT_2);
            if unit >= most.unit { return most }
            let grow = (unit / w.unit - 1.0) / 2.0;
            w = Window { from: [w.from[0] - size[0] * grow, w.from[1] - size[1] * grow], unit };
        }
        // Dalej wzdluz okretu okno przesuwa sie skokami, wiec dziob widac tak samo ostro jak reaktor.
        let wide = w.size()[0];
        let step = 0.3 * wide;
        w.from[0] += (((seen[0] + seen[1] - wide) / 2.0 - w.from[0]) / step).round() * step;
        w
    }
    /// Caly okret, z waskim pasem morza po bokach.
    pub fn entire(e: [f32; 4]) -> Self {
        let unit = (e[2] - e[0]) / (0.88 * SCENE[0] as f32);
        let half = SCENE.map(|n| n as f32 * unit / 2.0);
        Window { from: [(e[0] + e[2]) / 2.0 - half[0], (e[1] + e[3]) / 2.0 - half[1]], unit }
    }
    pub fn size(&self) -> V2 {
        [SCENE[0] as f32 * self.unit, SCENE[1] as f32 * self.unit]
    }
}

pub struct World {
    pub shapes: Vec<Shape>,
    pub emits: Vec<Emit>,
    pub window: Window,
    /// Wysokosc gruntu na rysunku.
    pub ground: f32,
    /// Pole rysunku na ekranie.
    pub field: [f32; 4],
    pub dt: f32,
    pub time: f32,
    /// Ostatni wybuch: miejsce i ile sekund temu.
    pub blast: Option<(V2, f32)>,
    /// Zmienia sie, gdy elektrownia rusza od nowa: wtedy gaz znika.
    pub key: u32,
    /// Jaka czesc okien w miescie zgasla.
    pub dim: f32,
    /// Okret pod woda: ile juz przeplynal [jednostki rysunku].
    pub sea: Option<f32>,
    /// Naped statku w kosmosie: ciag silnika 0..1.
    pub space: Option<f32>,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
struct View {
    field: [f32; 4],
    org: V2,
    scale: f32,
    ground: f32,
    blast: V2,
    since: f32,
    dt: f32,
    time: f32,
    frame: f32,
    white: f32,
    top: f32,
    pad: [f32; 4],
}

struct Pass {
    pipe: wgpu::ComputePipeline,
    bind: wgpu::BindGroup,
    groups: [u32; 2],
}
struct Draw {
    pipe: wgpu::RenderPipeline,
    bind: wgpu::BindGroup,
}

pub struct Real {
    frame: wgpu::Buffer,
    view: wgpu::Buffer,
    shapes: wgpu::Buffer,
    room: usize,
    emits: wgpu::Buffer,
    stamp: Draw,
    source: Draw,
    maps: [wgpu::TextureView; 4],
    src: [wgpu::TextureView; 2],
    air: Vec<Pass>,
    light: Vec<Pass>,
    compose: Draw,
    bright: Draw,
    down: Vec<Draw>,
    up: Vec<Draw>,
    last: Draw,
    scene: wgpu::TextureView,
    bloom: Vec<wgpu::TextureView>,
    fluid: Vec<wgpu::TextureView>,
    seen: Option<(u32, Window)>,
    count: f32,
}

fn shader(d: &wgpu::Device, parts: &[&str]) -> wgpu::ShaderModule {
    d.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(parts.concat().into()) })
}

fn group(d: &wgpu::Device, layout: &wgpu::BindGroupLayout, res: &[(u32, R)]) -> wgpu::BindGroup {
    let entries: Vec<_> = res.iter().map(|(binding, r)| wgpu::BindGroupEntry { binding: *binding, resource: r.clone() }).collect();
    d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout, entries: &entries })
}

fn compute(d: &wgpu::Device, m: &wgpu::ShaderModule, name: &str, groups: [u32; 2], res: &[(u32, R)]) -> Pass {
    let pipe = d.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(name),
        layout: None,
        module: m,
        entry_point: Some(name),
        compilation_options: Default::default(),
        cache: None,
    });
    let bind = group(d, &pipe.get_bind_group_layout(0), res);
    Pass { pipe, bind, groups }
}

#[allow(clippy::too_many_arguments)]
fn draw(
    d: &wgpu::Device,
    m: &wgpu::ShaderModule,
    (vs, fs): (&str, &str),
    buffers: &[wgpu::VertexBufferLayout],
    strip: bool,
    targets: &[(wgpu::TextureFormat, Option<wgpu::BlendState>)],
    res: &[(u32, R)],
) -> Draw {
    let targets: Vec<_> = targets.iter().map(|&(format, blend)| Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })).collect();
    let topology = if strip { wgpu::PrimitiveTopology::TriangleStrip } else { wgpu::PrimitiveTopology::TriangleList };
    let pipe = d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(fs),
        layout: None,
        vertex: wgpu::VertexState { module: m, entry_point: Some(vs), compilation_options: Default::default(), buffers },
        primitive: wgpu::PrimitiveState { topology, ..Default::default() },
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState { module: m, entry_point: Some(fs), compilation_options: Default::default(), targets: &targets }),
        multiview: None,
        cache: None,
    });
    let bind = group(d, &pipe.get_bind_group_layout(0), res);
    Draw { pipe, bind }
}

fn begin<'a>(e: &'a mut wgpu::CommandEncoder, targets: &[&wgpu::TextureView], keep: bool) -> wgpu::RenderPass<'a> {
    let load = if keep { wgpu::LoadOp::Load } else { wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT) };
    let ops = wgpu::Operations { load, store: wgpu::StoreOp::Store };
    let list: Vec<_> = targets.iter().map(|view| Some(wgpu::RenderPassColorAttachment { view, resolve_target: None, ops })).collect();
    e.begin_render_pass(&wgpu::RenderPassDescriptor { color_attachments: &list, ..Default::default() })
}

fn full(e: &mut wgpu::CommandEncoder, d: &Draw, out: &wgpu::TextureView, keep: bool) {
    let mut r = begin(e, &[out], keep);
    r.set_pipeline(&d.pipe);
    r.set_bind_group(0, &d.bind, &[]);
    r.draw(0..3, 0..1);
}

impl Real {
    pub fn new(d: &wgpu::Device, format: wgpu::TextureFormat, sheet: &wgpu::Texture) -> Self {
        let texture = |w: u32, h: u32, mips: u32| {
            d.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: mips,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: HDR,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::STORAGE_BINDING,
                view_formats: &[],
            })
        };
        let target = |w, h| texture(w, h, 1).create_view(&Default::default());
        let big = || target(SCENE[0], SCENE[1]);
        let small = || target(GRID[0], GRID[1]);
        let buffer = |size: usize, usage| d.create_buffer(&wgpu::BufferDescriptor { label: None, size: size as u64, usage, mapped_at_creation: false });
        let uniform = wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST;
        let frame = buffer(std::mem::size_of::<Frame>(), uniform);
        let view = buffer(std::mem::size_of::<View>(), uniform);
        let emits = buffer(EMITS * std::mem::size_of::<Emit>(), wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST);
        let rays = buffer(RAYS as usize * MIPS as usize * 16, wgpu::BufferUsages::STORAGE);
        let sampler = d.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let common = include_str!("view.wgsl");
        let tv = R::TextureView;
        let (vw, sm) = ((0, view.as_entire_binding()), (1, R::Sampler(&sampler)));

        // --- mapy i zrodla gazu ---
        let over = Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        let maps = [big(), big(), big(), big()];
        let m = shader(d, &[include_str!("shape.wgsl"), include_str!("engine.wgsl"), include_str!("real.wgsl")]);
        let wet = sheet.create_view(&Default::default());
        let stamp = draw(d, &m, ("vs", "fs"), &[LAYOUT], true, &[(HDR, over); 4], &[(0, frame.as_entire_binding()), (3, tv(&wet))]);
        let src = [small(), small()];
        let m = shader(d, &[common, include_str!("source.wgsl")]);
        let one = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
        let add = Some(wgpu::BlendState { color: one, alpha: one });
        let emit = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Emit>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4],
        };
        let source = draw(d, &m, ("vs", "fs"), &[emit], true, &[(HDR, add), (HDR, add)], &[vw.clone()]);

        // --- gaz ---
        let (vel, press) = ([small(), small()], [small(), small()]);
        let (swirl, div) = (small(), small());
        let gas = [big(), big(), big()];
        let lo = GRID.map(|n| n.div_ceil(8));
        let hi = SCENE.map(|n| n.div_ceil(8));
        let m = shader(d, &[common, include_str!("air.wgsl")]);
        let make = |name: &str, groups, res: &[(u32, R)]| compute(d, &m, name, groups, res);
        let mut air = vec![
            make("curl", lo, &[(2, tv(&vel[0])), (6, tv(&swirl))]),
            make("force", lo, &[
                vw.clone(), sm.clone(), (2, tv(&vel[0])), (3, tv(&swirl)), (4, tv(&gas[0])), (5, tv(&maps[2])), (6, tv(&vel[1])), (7, tv(&src[1])),
            ]),
            make("diverge", lo, &[(2, tv(&vel[1])), (6, tv(&div))]),
        ];
        for k in 0..RELAX {
            air.push(make("relax", lo, &[vw.clone(), (2, tv(&press[k % 2])), (3, tv(&div)), (6, tv(&press[1 - k % 2]))]));
        }
        air.extend([
            make("project", lo, &[vw.clone(), (2, tv(&vel[1])), (3, tv(&press[0])), (6, tv(&vel[0]))]),
            make("advect", hi, &[vw.clone(), sm.clone(), (2, tv(&vel[0])), (3, tv(&gas[0])), (6, tv(&gas[1]))]),
            make("sharpen", hi, &[vw.clone(), sm.clone(), (2, tv(&vel[0])), (3, tv(&gas[0])), (4, tv(&gas[1])), (6, tv(&gas[2]))]),
            make("react", hi, &[vw.clone(), sm.clone(), (3, tv(&gas[2])), (5, tv(&maps[2])), (6, tv(&gas[0])), (7, tv(&src[0]))]),
        ]);

        // --- swiatlo ---
        let lamp = [target(GRID[0] / 2, GRID[1] / 2), target(GRID[0] / 2, GRID[1] / 2)];
        let medium = texture(GRID[0], GRID[1], MIPS);
        let all = medium.create_view(&Default::default());
        let levels: Vec<_> = (0..MIPS)
            .map(|k| medium.create_view(&wgpu::TextureViewDescriptor { base_mip_level: k, mip_level_count: Some(1), ..Default::default() }))
            .collect();
        let m = shader(d, &[common, include_str!("light.wgsl")]);
        let make = |name: &str, groups, res: &[(u32, R)]| compute(d, &m, name, groups, res);
        let mut light = vec![make("fog", lo, &[
            vw.clone(), sm.clone(), (2, tv(&maps[2])), (3, tv(&maps[1])), (4, tv(&gas[0])), (6, tv(&levels[0])),
        ])];
        for k in 1..MIPS as usize {
            light.push(make("mip", GRID.map(|n| (n >> k).div_ceil(8)), &[sm.clone(), (8, tv(&levels[k - 1])), (6, tv(&levels[k]))]));
        }
        for name in ["cast4", "cast3", "cast2", "cast1", "cast0"] {
            light.push(make(name, [RAYS.div_ceil(64), 1], &[vw.clone(), sm.clone(), (8, tv(&all)), (9, rays.as_entire_binding())]));
        }
        light.push(make("gather", GRID.map(|n| (n / 2).div_ceil(8)), &[(6, tv(&lamp[0])), (7, tv(&lamp[1])), (9, rays.as_entire_binding())]));

        // --- obraz ---
        let scene = big();
        let bloom: Vec<_> = (0..BLOOM).map(|k| target(GRID[0] >> k, GRID[1] >> k)).collect();
        let m = shader(d, &[common, include_str!("compose.wgsl"), include_str!("space.wgsl")]);
        let make = |fs: &str, format, blend, res: &[(u32, R)]| draw(d, &m, ("full_vs", fs), &[], false, &[(format, blend)], res);
        let compose = make("compose_fs", HDR, None, &[
            vw.clone(), sm.clone(), (2, tv(&maps[0])), (3, tv(&maps[1])), (4, tv(&gas[0])), (5, tv(&lamp[0])), (6, tv(&lamp[1])), (7, tv(&maps[2])), (8, tv(&maps[3])),
        ]);
        let bright = make("bright_fs", HDR, None, &[sm.clone(), (2, tv(&scene))]);
        let down = (1..BLOOM).map(|k| make("down_fs", HDR, None, &[sm.clone(), (2, tv(&bloom[k - 1]))])).collect();
        let up = (1..BLOOM).map(|k| make("up_fs", HDR, add, &[sm.clone(), (2, tv(&bloom[k]))])).collect();
        let last = make("final_fs", format, None, &[vw.clone(), sm.clone(), (2, tv(&scene)), (3, tv(&bloom[0]))]);
        let fluid = vel.into_iter().chain(press).chain(gas).collect();
        let room = 4096;
        Real {
            shapes: Press::buffer(d, room),
            room, frame, view, emits, stamp, source, maps, src, air, light, compose, bright, down, up, last, scene, bloom, fluid,
            seen: None,
            count: 0.0,
        }
    }

    pub fn draw(&mut self, d: &wgpu::Device, q: &wgpu::Queue, w: &World, f: &Frame, out: &wgpu::TextureView) {
        if w.shapes.len() > self.room {
            self.room = w.shapes.len().next_power_of_two();
            self.shapes = Press::buffer(d, self.room);
        }
        let (win, u) = (w.window, w.window.unit);
        let cell = |p: V2| [(p[0] - win.from[0]) / u / 2.0, (p[1] - win.from[1]) / u / 2.0];
        let steps = (w.dt * 60.0).min(2.0);
        self.count = (self.count + steps) % 100_000.0;
        q.write_buffer(&self.frame, 0, bytemuck::bytes_of(&Frame {
            screen: SCENE.map(|n| n as f32),
            org: [-win.from[0] / u, -win.from[1] / u],
            zoom: 1.0 / u,
            time: w.time,
            white: 1.0,
            ..Default::default()
        }));
        q.write_buffer(&self.view, 0, bytemuck::bytes_of(&View {
            field: w.field,
            org: [f.org[0] + win.from[0] * f.zoom, f.org[1] + win.from[1] * f.zoom],
            scale: f.zoom * u,
            ground: (w.ground - win.from[1]) / u,
            blast: w.blast.map_or([0.0; 2], |b| cell(b.0)),
            since: w.blast.map_or(-1.0, |b| b.1),
            dt: steps,
            time: w.time,
            frame: self.count,
            white: f.white,
            top: 1.0 + f.boost,
            pad: [w.space.map_or(0.0, |b| 1.0 + b), w.dim, w.sea.is_some() as u8 as f32, w.sea.unwrap_or(0.0) / u],
        }));
        q.write_buffer(&self.shapes, 0, bytemuck::cast_slice(&w.shapes));
        // Zrodla w komorkach i na klatke.
        let emits: Vec<Emit> = w.emits.iter().take(EMITS).map(|e| Emit {
            at: cell(e.at),
            r: (e.r / u / 2.0).max(1.5),
            v: e.v.map(|v| v / u / 120.0),
            ..*e
        }).collect();
        q.write_buffer(&self.emits, 0, bytemuck::cast_slice(&emits));

        let mut enc = d.create_command_encoder(&Default::default());
        let e = &mut enc;
        if self.seen != Some((w.key, win)) {
            self.seen = Some((w.key, win));
            for t in &self.fluid {
                begin(e, &[t], false);
            }
        }
        {
            let mut r = begin(e, &self.maps.each_ref(), false);
            r.set_pipeline(&self.stamp.pipe);
            r.set_bind_group(0, &self.stamp.bind, &[]);
            r.set_vertex_buffer(0, self.shapes.slice(..));
            r.draw(0..4, 0..w.shapes.len() as u32);
        }
        {
            let mut r = begin(e, &self.src.each_ref(), false);
            r.set_pipeline(&self.source.pipe);
            r.set_bind_group(0, &self.source.bind, &[]);
            r.set_vertex_buffer(0, self.emits.slice(..));
            r.draw(0..4, 0..emits.len() as u32);
        }
        let run = |e: &mut wgpu::CommandEncoder, passes: &[Pass]| {
            let mut c = e.begin_compute_pass(&Default::default());
            for p in passes {
                c.set_pipeline(&p.pipe);
                c.set_bind_group(0, &p.bind, &[]);
                c.dispatch_workgroups(p.groups[0], p.groups[1], 1);
            }
        };
        if steps > 0.0 {
            run(e, &self.air);
        }
        run(e, &self.light);
        full(e, &self.compose, &self.scene, false);
        full(e, &self.bright, &self.bloom[0], false);
        for (k, p) in self.down.iter().enumerate() {
            full(e, p, &self.bloom[k + 1], false);
        }
        for (k, p) in self.up.iter().enumerate().rev() {
            full(e, p, &self.bloom[k], true);
        }
        full(e, &self.last, out, false);
        q.submit([enc.finish()]);
    }
}
