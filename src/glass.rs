//! Szyba: interfejs gry nad swiatem 3D, ktory rysuje strona. Klatka powstaje obok, a na plotno trafia z przezroczystoscia taka, jaka liczy przegladarka.

pub struct Glass {
    pipe: wgpu::RenderPipeline,
    size: [u32; 2],
    view: Option<(wgpu::TextureView, wgpu::BindGroup)>,
    format: wgpu::TextureFormat,
}

impl Glass {
    pub fn new(d: &wgpu::Device, format: wgpu::TextureFormat) -> Glass {
        let m = d.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(include_str!("glass.wgsl").into()) });
        let pipe = d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState { module: &m, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState { module: &m, entry_point: Some("fs"), compilation_options: Default::default(), targets: &[Some(format.into())] }),
            multiview: None,
            cache: None,
        });
        Glass { pipe, size: [0; 2], view: None, format }
    }
    /// Obraz, na ktorym ma powstac klatka tej wielkosci.
    pub fn sheet(&mut self, d: &wgpu::Device, size: [u32; 2]) -> wgpu::TextureView {
        if self.size != size { self.view = None }
        self.size = size;
        self.view.get_or_insert_with(|| {
            let t = d.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let v = t.create_view(&Default::default());
            let g = d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &self.pipe.get_bind_group_layout(0), entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&v) }] });
            (v, g)
        }).0.clone()
    }
    /// Oddaje pamiec obrazu.
    pub fn clear(&mut self) {
        (self.size, self.view) = ([0; 2], None);
    }
    /// Kladzie gotowa klatke na plotnie `out`.
    pub fn lay(&self, e: &mut wgpu::CommandEncoder, out: &wgpu::TextureView) {
        let Some((_, group)) = &self.view else { return };
        let mut r = e.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: out, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } })],
            ..Default::default()
        });
        r.set_pipeline(&self.pipe);
        r.set_bind_group(0, group, &[]);
        r.draw(0..3, 0..1);
    }
}
