//! affichage wgpu : masque d'ombres -> flou -> decor eclaire -> halos
use crate::{convertir::Sommet, scene::{Inst, Scene}};
use wgpu::{util::DeviceExt, *};

#[repr(C)] #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Lum { pos: [f32; 2], rayon: f32, force: f32, coul: [f32; 4], dir: f32, taille: f32, genre: u32, _p: u32 }
#[repr(C)] #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Uni { centre: [f32; 2], ecran: [f32; 2], zoom: f32, nuit: f32, ombre: f32, nb: u32, pente: [f32; 2], lumiere: f32, temps: f32, coul_nuit: [f32; 4], fen: [f32; 4], coul_halo: [f32; 4], pluie: [f32; 4], coul_pluie: [f32; 4], lum: [Lum; 64] }

#[derive(Clone)]
pub struct Vue { pub centre: [f32; 2], pub zoom: f32, pub nuit: f32, pub ombre: f32, pub pente: [f32; 2], pub vecteur: bool, pub lucioles: u32, pub lumiere: f32, pub pluie: f32, pub reg: crate::lumiere::Reglages, pub carte: String, pub souris: Option<[f32; 2]>, pub temps: f32 }

struct Cibles { msaa: TextureView, masque: [TextureView; 2], g_plein: BindGroup, g_flou: [BindGroup; 2] }
struct Donnees { inst: Buffer, som: Buffer, ind: Buffer, tex: Vec<(BindGroup, Option<BindGroup>)>, scene: Scene }
pub struct Hud { tex: BindGroup, pub zone: [f32; 4], pub alpha: f32 }    // zone en pixels de l'ecran : x, y, l, h
pub struct Rendu {
    pub dev: Device, pub file: Queue, pub format: TextureFormat, pub taille: [u32; 2],
    uni: Buffer, ech: Sampler, l0: BindGroupLayout, l1: BindGroupLayout, g_vide: BindGroup,
    p_image: RenderPipeline, p_forme: RenderPipeline, p_ombre: RenderPipeline, p_flou: [RenderPipeline; 2], p_halo: RenderPipeline, p_rayon: RenderPipeline, p_pluie: RenderPipeline,
    cib: Cibles, don: Option<Donnees>,
    pub hud: Vec<Hud>,
}

fn texture(d: &Device, t: [u32; 2], f: TextureFormat, n: u32, u: TextureUsages) -> Texture {
    d.create_texture(&TextureDescriptor { label: None, size: Extent3d { width: t[0].max(1), height: t[1].max(1), depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: n, dimension: TextureDimension::D2, format: f, usage: u, view_formats: &[] })
}

impl Rendu {
    pub fn new(ad: &Adapter, format: TextureFormat, taille: [u32; 2]) -> Self {
        let (dev, file) = pollster::block_on(ad.request_device(&DeviceDescriptor { required_limits: ad.limits(), ..Default::default() }, None)).expect("carte graphique");
        let sh = dev.create_shader_module(include_wgsl!("shader.wgsl"));
        let uni = dev.create_buffer(&BufferDescriptor { label: None, size: std::mem::size_of::<Uni>() as u64, usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST, mapped_at_creation: false });
        let ech = dev.create_sampler(&SamplerDescriptor { mag_filter: FilterMode::Linear, min_filter: FilterMode::Linear, mipmap_filter: FilterMode::Linear, ..Default::default() });
        let tex = |b| BindGroupLayoutEntry { binding: b, visibility: ShaderStages::FRAGMENT, ty: BindingType::Texture { sample_type: TextureSampleType::Float { filterable: true }, view_dimension: TextureViewDimension::D2, multisampled: false }, count: None };
        let l0 = dev.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries: &[
            BindGroupLayoutEntry { binding: 0, visibility: ShaderStages::VERTEX_FRAGMENT, ty: BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None }, count: None },
            tex(1), BindGroupLayoutEntry { binding: 2, visibility: ShaderStages::FRAGMENT, ty: BindingType::Sampler(SamplerBindingType::Filtering), count: None }] });
        let l1 = dev.create_bind_group_layout(&BindGroupLayoutDescriptor { label: None, entries: &[tex(0)] });
        let pl = dev.create_pipeline_layout(&PipelineLayoutDescriptor { label: None, bind_group_layouts: &[&l0, &l1], push_constant_ranges: &[] });
        let ia = vertex_attr_array![0 => Float32x4, 1 => Float32x2, 2 => Float32x2, 3 => Float32x4, 4 => Float32, 5 => Uint32];
        let sa = vertex_attr_array![6 => Float32x2, 7 => Unorm8x4];
        let bi = VertexBufferLayout { array_stride: std::mem::size_of::<Inst>() as u64, step_mode: VertexStepMode::Instance, attributes: &ia };
        let bs = VertexBufferLayout { array_stride: 12, step_mode: VertexStepMode::Vertex, attributes: &sa };
        let pipe = |vs: &str, fs: &str, bufs: &[VertexBufferLayout], bande: bool, f: TextureFormat, n: u32, blend: Option<BlendState>| dev.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(fs), layout: Some(&pl),
            vertex: VertexState { module: &sh, entry_point: Some(vs), compilation_options: Default::default(), buffers: bufs },
            primitive: PrimitiveState { topology: if bande { PrimitiveTopology::TriangleStrip } else { PrimitiveTopology::TriangleList }, ..Default::default() },
            depth_stencil: None, multisample: MultisampleState { count: n, ..Default::default() },
            fragment: Some(FragmentState { module: &sh, entry_point: Some(fs), compilation_options: Default::default(), targets: &[Some(ColorTargetState { format: f, blend, write_mask: ColorWrites::ALL })] }),
            multiview: None, cache: None });
        let pre = Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        let mx = BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::One, operation: BlendOperation::Max };
        let r8 = TextureFormat::R8Unorm;
        let p_image = pipe("vs_image", "fs_image", &[bi.clone()], true, format, 4, pre);
        let p_forme = pipe("vs_forme", "fs_forme", &[bi.clone(), bs], false, format, 4, pre);
        let p_ombre = pipe("vs_ombre", "fs_ombre", &[bi], true, r8, 1, Some(BlendState { color: mx, alpha: mx }));
        let p_flou = [pipe("vs_plein", "fs_flou_h", &[], false, r8, 1, None), pipe("vs_plein", "fs_flou_v", &[], false, r8, 1, None)];
        let p_halo = pipe("vs_halo", "fs_halo", &[], true, format, 4, pre);
        let p_rayon = pipe("vs_rayon", "fs_rayon", &[], true, format, 4, pre);
        let p_pluie = pipe("vs_pluie", "fs_pluie", &[], true, format, 4, pre);
        let vide = texture(&dev, [1, 1], r8, 1, TextureUsages::TEXTURE_BINDING).create_view(&Default::default());
        let g_vide = Self::g0(&dev, &l0, &uni, &vide, &ech);
        let cib = Self::cibles(&dev, format, taille, &l0, &l1, &uni, &ech);
        Self { dev, file, format, taille, uni, ech, l0, l1, g_vide, p_image, p_forme, p_ombre, p_flou, p_halo, p_rayon, p_pluie, cib, don: None, hud: vec![] }
    }
    fn g0(d: &Device, l: &BindGroupLayout, u: &Buffer, v: &TextureView, s: &Sampler) -> BindGroup {
        d.create_bind_group(&BindGroupDescriptor { label: None, layout: l, entries: &[BindGroupEntry { binding: 0, resource: u.as_entire_binding() }, BindGroupEntry { binding: 1, resource: BindingResource::TextureView(v) }, BindGroupEntry { binding: 2, resource: BindingResource::Sampler(s) }] })
    }
    fn g1(d: &Device, l: &BindGroupLayout, v: &TextureView) -> BindGroup { d.create_bind_group(&BindGroupDescriptor { label: None, layout: l, entries: &[BindGroupEntry { binding: 0, resource: BindingResource::TextureView(v) }] }) }
    fn cibles(d: &Device, f: TextureFormat, t: [u32; 2], l0: &BindGroupLayout, l1: &BindGroupLayout, u: &Buffer, s: &Sampler) -> Cibles {
        let m = || texture(d, t, TextureFormat::R8Unorm, 1, TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT).create_view(&Default::default());
        let masque = [m(), m()];
        Cibles { msaa: texture(d, t, f, 4, TextureUsages::RENDER_ATTACHMENT).create_view(&Default::default()), g_plein: Self::g0(d, l0, u, &masque[0], s), g_flou: [Self::g1(d, l1, &masque[0]), Self::g1(d, l1, &masque[1])], masque }
    }
    pub fn redim(&mut self, t: [u32; 2]) { self.taille = t; self.cib = Self::cibles(&self.dev, self.format, t, &self.l0, &self.l1, &self.uni, &self.ech); }
    fn envoyer(&self, im: &image::RgbaImage) -> BindGroup {
        let mut o = im.clone();
        for p in o.pixels_mut() { let a = p[3] as u32; for k in 0..3 { p[k] = ((p[k] as u32 * a + 127) / 255) as u8; } }
        let (w, h) = o.dimensions(); let n = 32 - w.max(h).leading_zeros();       // reductions successives : net aussi de loin
        let mut d = o.as_raw().clone(); let mut p = o;
        for i in 1..n { p = image::imageops::resize(&p, (w >> i).max(1), (h >> i).max(1), image::imageops::FilterType::Triangle); d.extend_from_slice(p.as_raw()); }
        let t = self.dev.create_texture_with_data(&self.file, &TextureDescriptor { label: None, size: Extent3d { width: w, height: h, depth_or_array_layers: 1 }, mip_level_count: n, sample_count: 1, dimension: TextureDimension::D2, format: TextureFormat::Rgba8Unorm, usage: TextureUsages::TEXTURE_BINDING, view_formats: &[] }, util::TextureDataOrder::LayerMajor, &d);
        Self::g1(&self.dev, &self.l1, &t.create_view(&Default::default()))
    }
    pub fn afficher(&self, im: &image::RgbaImage, x: f32, y: f32, alpha: f32) -> Hud { Hud { tex: self.envoyer(im), zone: [x.round(), y.round(), im.width() as f32, im.height() as f32], alpha } }
    pub fn poser(&mut self, scene: Scene) {
        let b = |c: &[u8], u| self.dev.create_buffer_init(&util::BufferInitDescriptor { label: None, contents: if c.is_empty() { &[0; 16] } else { c }, usage: u });
        let tex = scene.sprites.iter().map(|s| (self.envoyer(&s.image), s.reste.as_ref().map(|r| self.envoyer(r)))).collect();
        self.don = Some(Donnees { inst: b(bytemuck::cast_slice(&scene.inst), BufferUsages::VERTEX), som: b(bytemuck::cast_slice::<Sommet, u8>(&scene.sommets), BufferUsages::VERTEX), ind: b(bytemuck::cast_slice(&scene.indices), BufferUsages::INDEX), tex, scene });
    }
    pub fn dessiner(&self, but: &TextureView, v: &Vue) -> CommandBuffer {
        let d = self.don.as_ref().unwrap(); let zero = Lum { pos: [0.0; 2], rayon: 1.0, force: 0.0, coul: [0.0; 4], dir: 0.0, taille: 0.0, genre: 0, _p: 0 };
        let mut l = vec![]; let (lu, fe) = (v.reg.lucioles.couleur, &v.reg.fenetres);
        for i in 0..v.lucioles.min(24) {                            // lucioles : elles derivent doucement
            let (k, t) = (i as f32, v.temps * 0.25); let a = k * 2.399;
            l.push(Lum { pos: [a.cos() * (120.0 + 33.0 * k) + (t + k * 1.7).sin() * 45.0, a.sin() * (70.0 + 20.0 * k) + (t * 1.3 + k).cos() * 28.0], rayon: 46.0, force: 0.17 + 0.04 * (v.temps * 2.0 + k * 3.0).sin(), coul: [lu[0], lu[1], lu[2], 1.0], genre: 1, ..zero });
        }
        if let Some(p) = v.souris { l.push(Lum { pos: p, rayon: 230.0, force: 0.7, coul: [1.0, 0.72, 0.34, 1.0], genre: 1, ..zero }); }
        for a in v.reg.lampes_ajoutees.iter().filter(|a| a.carte == v.carte).take(20) { l.push(Lum { pos: [a.x, a.y], rayon: a.portee.clamp(20.0, 900.0), force: a.force, coul: [a.couleur[0], a.couleur[1], a.couleur[2], 1.0], genre: 3, ..zero }); }
        // lampes du decor visibles a l'ecran, fenetres d'abord
        let vues = |g: u32| d.scene.lampes.iter().filter(move |p| p.genre == g && (0..2).all(|k| (p.pos[k] - v.centre[k]).abs() < self.taille[k] as f32 * 0.5 / v.zoom + p.rayon * 1.3));
        let mut halos = l.len() as u32;
        for (g, max) in [(2, 56), (0, 64)] {
            for (i, p) in vues(g).enumerate() { if l.len() >= max { break; }
                let feu = if g == 2 { 1.0 + fe.scintillement * (0.05 * (v.temps * 5.0 + i as f32 * 2.1).sin() + 0.03 * (v.temps * 11.0 + i as f32).sin()) } else { 1.0 };
                let c = if g == 2 { fe.couleur } else { v.reg.couleur_halos_du_jeu.unwrap_or(p.coul) };
                l.push(Lum { pos: p.pos, rayon: p.rayon.clamp(70.0, 420.0) * if g == 2 { fe.portee } else { 1.0 }, force: feu * p.force, coul: [c[0], c[1], c[2], 1.0], dir: p.dir, taille: p.taille, genre: g, _p: 0 }); }
            if g == 2 { halos = l.len() as u32; }
        }
        let n = v.reg.couleur_nuit; let nb = l.len() as u32; l.resize(64, zero);
        self.file.write_buffer(&self.uni, 0, bytemuck::bytes_of(&Uni { centre: v.centre, ecran: self.taille.map(|x| x as f32), zoom: v.zoom, nuit: v.nuit, ombre: v.ombre, nb, pente: v.pente, lumiere: v.lumiere, temps: v.temps, coul_nuit: [n[0], n[1], n[2], v.reg.halos_du_jeu], fen: [v.reg.fenetres.sol, v.reg.fenetres.halo, v.reg.fenetres.rayons, v.reg.lucioles.force], coul_halo: v.reg.couleur_halos_du_jeu.map_or([0.0; 4], |c| [c[0], c[1], c[2], 1.0]), pluie: [v.pluie.min(1.0), v.reg.pluie.vitesse, v.reg.pluie.inclinaison, v.reg.pluie.eclaboussures], coul_pluie: { let c = v.reg.pluie.couleur; [c[0], c[1], c[2], 0.0] }, lum: l.try_into().ok().unwrap() }));
        let hi: Vec<Inst> = self.hud.iter().map(|h| { let z = v.zoom; let p = |k: usize| v.centre[k] + (h.zone[k] - self.taille[k] as f32 / 2.0) / z;
            Inst { m: [1.0, 0.0, 0.0, 1.0], t: [p(0), p(1)], taille: [h.zone[2] / z, h.zone[3] / z], teinte: [1.0, 1.0, 1.0, h.alpha], base: 0.0, drap: 16, _p: [0.0; 2] } }).collect();
        let hb = self.dev.create_buffer_init(&util::BufferInitDescriptor { label: None, contents: if hi.is_empty() { &[0; 16] } else { bytemuck::cast_slice(&hi) }, usage: BufferUsages::VERTEX });
        let mut e = self.dev.create_command_encoder(&Default::default());
        fn passe<'a>(e: &'a mut CommandEncoder, v: &TextureView, r: Option<&TextureView>) -> RenderPass<'a> {
            e.begin_render_pass(&RenderPassDescriptor { label: None, color_attachments: &[Some(RenderPassColorAttachment { view: v, resolve_target: r, ops: Operations { load: LoadOp::Clear(Color::BLACK), store: StoreOp::Store } })], depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None })
        }
        { let mut p = passe(&mut e, &self.cib.masque[0], None);
          if v.ombre > 0.0 { p.set_pipeline(&self.p_ombre); p.set_bind_group(0, &self.g_vide, &[]); p.set_vertex_buffer(0, d.inst.slice(..));
            for (i, &k) in d.scene.quel.iter().enumerate() { if d.scene.inst[i].drap == 0 { p.set_bind_group(1, &d.tex[k].0, &[]); p.draw(0..4, i as u32..i as u32 + 1); } } } }
        for k in 0..2 { let mut p = passe(&mut e, &self.cib.masque[1 - k], None); p.set_pipeline(&self.p_flou[k]); p.set_bind_group(0, &self.g_vide, &[]); p.set_bind_group(1, &self.cib.g_flou[k], &[]); p.draw(0..3, 0..1); }
        { let mut p = passe(&mut e, &self.cib.msaa, Some(but)); p.set_bind_group(0, &self.cib.g_plein, &[]); p.set_vertex_buffer(0, d.inst.slice(..)); p.set_vertex_buffer(1, d.som.slice(..)); p.set_index_buffer(d.ind.slice(..), IndexFormat::Uint32);
          for (i, &k) in d.scene.quel.iter().enumerate() {
            let s = &d.scene.sprites[k]; let n = i as u32..i as u32 + 1; let o = &d.scene.inst[i];
            let vec = v.vecteur && !s.indices.is_empty() && o.teinte[3] > 0.99 && o.drap & 2 == 0;     // transparent : image (les formes se superposent)
            let hd = v.vecteur.then_some(d.tex[k].1.as_ref()).flatten().filter(|_| vec || s.indices.is_empty());
            if !vec || hd.is_some() { p.set_pipeline(&self.p_image); p.set_bind_group(1, hd.unwrap_or(&d.tex[k].0), &[]); p.draw(0..4, n.clone()); }
            if vec { p.set_pipeline(&self.p_forme); p.set_bind_group(1, &d.tex[k].0, &[]); p.draw_indexed(s.indices.clone(), 0, n); }
          }
          if halos > 0 { p.set_pipeline(&self.p_rayon); p.set_bind_group(1, &d.tex[0].0, &[]); p.draw(0..4, 0..halos); p.set_pipeline(&self.p_halo); p.draw(0..4, 0..halos); }
          if v.pluie > 0.0 { p.set_pipeline(&self.p_pluie); p.set_bind_group(1, &d.tex[0].0, &[]); p.draw(0..4, 0..(560.0 * v.pluie.min(3.0)) as u32 * 2); }
          if !hi.is_empty() { p.set_pipeline(&self.p_image); p.set_vertex_buffer(0, hb.slice(..)); for (i, h) in self.hud.iter().enumerate() { if h.alpha > 0.0 { p.set_bind_group(1, &h.tex, &[]); p.draw(0..4, i as u32..i as u32 + 1); } } } }
        e.finish()
    }
    pub fn capture(&self, v: &Vue) -> image::RgbaImage {
        let [w, h] = self.taille; let t = texture(&self.dev, self.taille, self.format, 1, TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC);
        let c = self.dessiner(&t.create_view(&Default::default()), v);
        let l = (w * 4).div_ceil(256) * 256; let b = self.dev.create_buffer(&BufferDescriptor { label: None, size: (l * h) as u64, usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut e = self.dev.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(t.as_image_copy(), TexelCopyBufferInfo { buffer: &b, layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(l), rows_per_image: Some(h) } }, t.size());
        self.file.submit([c, e.finish()]); b.slice(..).map_async(MapMode::Read, |r| r.unwrap()); let _ = self.dev.poll(Maintain::Wait);
        let m = b.slice(..).get_mapped_range(); let mut o = image::RgbaImage::new(w, h);
        for y in 0..h { for x in 0..w { let i = (y * l + x * 4) as usize; o.put_pixel(x, y, image::Rgba([m[i], m[i + 1], m[i + 2], 255])); } }
        o
    }
}
