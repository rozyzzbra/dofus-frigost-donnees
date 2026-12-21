//! fenetre : fleches (clavier ou bords) = carte voisine, glisser = deplacer, molette = zoom, N nuit, O ombres, L lumieres, R pluie, + / - intensite, V vectoriel / image HD / image d'origine, PgUp/PgDn carte, Echap
use crate::{lumiere::{self, Reglages}, rendu::{Rendu, Vue}, scene, voyage::{self, Nouvelle, Plume}, vue_defaut};
use std::{path::PathBuf, sync::Arc, time::Instant};
use winit::{application::ApplicationHandler, dpi::LogicalSize, event::*, event_loop::*, keyboard::*, window::*};

struct App { va: Voyage, d: PathBuf, vu: (Instant, Option<std::time::SystemTime>), souci: String, cartes: Vec<String>, nom: String, v: Vue, but: f32, lampe: bool, mode: u8, sour: [f64; 2], tire: bool, t0: Instant, der: Instant, f: Option<(Arc<Window>, wgpu::Surface<'static>, wgpu::SurfaceConfiguration, Rendu)> }
/// passage d'une carte a l'autre : `noir` = fondu (0 clair, 1 noir), `cible` = carte ou l'on va
struct Voyage { plume: Plume, voisins: [u64; 4], survol: Option<usize>, texte: String, noir: f32, cible: Option<String>, attend: Option<String>, jusqua: Option<Instant>, sale: bool, dem: std::sync::mpsc::Sender<String>, nouv: std::sync::mpsc::Receiver<Nouvelle> }
pub fn ouvrir(d: PathBuf, cartes: Vec<String>, nom: String) {
    let e = EventLoop::new().unwrap(); e.set_control_flow(ControlFlow::Poll);
    let mut v = vue_defaut(); v.zoom = 1.2; v.vecteur = false; v.carte = nom.clone();
    let but = match lumiere::regler(&d) { Ok(r) => { let n = r.nuit_au_demarrage; appliquer(&mut v, r); if n { 1.0 } else { 0.0 } } Err(e) => { eprintln!("{e}"); 0.0 } };
    let vu = (Instant::now(), date(&d));
    let (dem, nouv) = voyage::ouvrier(d.clone());
    let va = Voyage { plume: Plume::new(1.0), voisins: [0; 4], survol: None, texte: String::new(), noir: 1.0, cible: None, attend: None, jusqua: None, sale: true, dem, nouv };
    e.run_app(&mut App { va, d, vu, souci: String::new(), cartes, nom, v, but, lampe: true, mode: 1, sour: [0.0; 2], tire: false, t0: Instant::now(), der: Instant::now(), f: None }).unwrap();
}
fn date(d: &std::path::Path) -> Option<std::time::SystemTime> { lumiere::fichier(d).metadata().and_then(|m| m.modified()).ok() }
fn appliquer(v: &mut Vue, r: Reglages) { v.lumiere = r.intensite; v.ombre = r.ombres; v.lucioles = r.lucioles.nombre; if r.pluie != v.reg.pluie || r.pluie.active { v.pluie = if r.pluie.active { r.pluie.force } else { 0.0 }; } v.reg = r; }
fn place(n: usize, t: [f32; 2], c: f32) -> [f32; 2] { let (mx, my, b) = ((t[0] - c) / 2.0, (t[1] - c) / 2.0, 14.0); [[mx, b], [mx, t[1] - c - b], [b, my], [t[0] - c - b, my]][n] }
impl App {
    /// eclairage.json modifie : applique tout de suite ; fichier invalide : garde l'ancien et le dit dans le titre
    fn relire(&mut self) {
        if self.vu.0.elapsed().as_millis() < 400 { return; } self.vu.0 = Instant::now();
        let t = date(&self.d); if t == self.vu.1 { return; } self.vu.1 = t;
        match lumiere::regler(&self.d) {
            Ok(r) => { self.souci.clear(); let (images, nuit) = (r.images_eteintes != self.v.reg.images_eteintes, r.nuit_au_demarrage != self.v.reg.nuit_au_demarrage);
                if nuit { self.but = if r.nuit_au_demarrage { 1.0 } else { 0.0 }; }
                appliquer(&mut self.v, r); if !self.lampe { self.v.lucioles = 0; } if images { self.charger() } else { self.titre("") } }
            Err(e) => { eprintln!("{e}"); self.souci = e; self.titre(""); }
        }
    }
    fn titre(&self, plus: &str) { if let Some((w, ..)) = &self.f { w.set_title(&if !self.souci.is_empty() { format!("ERREUR {}", self.souci) } else { format!("Frigost - carte {}{plus} | N nuit  O ombres  L lucioles  R pluie  +/- intensite  P position  V : {}", self.nom, ["vectoriel", "image HD", "image d'origine"][self.mode as usize]) }); } }
    fn charger(&mut self) {
        let Some((.., r)) = &mut self.f else { return };
        match scene::charger(&self.d, &self.nom, self.mode == 1, &self.v.reg.images_eteintes) { Ok(s) => { r.poser(s); self.v.carte = self.nom.clone(); self.va.voisins = voyage::voisins(&self.d, &self.nom); self.va.sale = true; self.titre(""); } Err(e) => { eprintln!("{e}"); std::process::exit(1) } }
    }
    /// `n` : 0 haut, 1 bas, 2 gauche, 3 droite
    fn partir(&mut self, n: usize) { let id = self.va.voisins[n]; if id == 0 { return; } let nom = voyage::nommer(&self.d, &self.cartes, id); self.aller(nom); }
    fn aller(&mut self, nom: String) {
        if self.va.cible.is_some() { return; }
        if !voyage::prete(&self.d, &nom) { let _ = self.va.dem.send(nom.clone()); }
        if voyage::exportee(&self.d, &nom) { self.va.attend = None; self.va.cible = Some(nom); } else { self.dire("Lecture de la carte dans Dofus 3...", None); self.va.attend = Some(nom); }
    }
    fn dire(&mut self, t: &str, secondes: Option<u64>) { self.va.texte = t.into(); self.va.jusqua = secondes.map(|s| Instant::now() + std::time::Duration::from_secs(s)); self.va.sale = true; }
    /// nouvelles de la preparation, fondu, fleches et message
    fn voyager(&mut self, dt: f32) {
        while let Ok(n) = self.va.nouv.try_recv() { match n {
            Nouvelle::Etape(t) => self.dire(&t, None),
            Nouvelle::Visible(c) => { if !self.cartes.contains(&c) { self.cartes.push(c.clone()); self.cartes.sort(); } if self.va.attend.as_ref() == Some(&c) { self.va.attend = None; self.va.cible = Some(c); } }
            Nouvelle::Finie(c) => { self.dire("", None); if self.nom == c && self.va.cible.is_none() { self.charger(); } }
            Nouvelle::Erreur(e) => { self.va.attend = None; self.dire(&format!("Carte impossible à ouvrir : {e}"), Some(8)); }
        } }
        if self.va.jusqua.is_some_and(|t| Instant::now() > t) { self.dire("", None); }
        if let Some(c) = self.va.cible.clone() {
            self.va.noir = (self.va.noir + dt * 5.0).min(1.0);
            if self.va.noir >= 1.0 { self.nom = c; self.v.centre = [0.0; 2]; self.va.cible = None; self.charger(); self.der = Instant::now(); }
        } else { self.va.noir = (self.va.noir - dt * 4.0).max(0.0); }
        let s = self.fleche(); if s != self.va.survol { self.va.survol = s; self.va.sale = true; self.f.as_ref().unwrap().0.set_cursor(if s.is_some() { CursorIcon::Pointer } else { CursorIcon::Default }); }
        let (_, _, _, r) = self.f.as_mut().unwrap(); let t = r.taille.map(|x| x as f32);
        if self.va.sale { self.va.sale = false; r.hud.clear();
            for n in 0..4 { if self.va.voisins[n] != 0 { let im = self.va.plume.fleche(n, self.va.survol == Some(n)); let p = place(n, t, im.width() as f32); let h = r.afficher(&im, p[0], p[1], 0.92); r.hud.push(h); } }
            if !self.va.texte.is_empty() { let im = self.va.plume.message(&self.va.texte); let h = r.afficher(&im, 16.0, 16.0, 1.0); r.hud.push(h); }
            let mut h = r.afficher(&image::RgbaImage::from_pixel(1, 1, image::Rgba([0, 0, 0, 255])), 0.0, 0.0, 0.0); h.zone = [0.0, 0.0, t[0], t[1]]; r.hud.push(h);
        }
        r.hud.last_mut().unwrap().alpha = self.va.noir;
    }
    fn fleche(&self) -> Option<usize> {
        let t = self.f.as_ref()?.3.taille.map(|x| x as f32); let c = self.va.plume.cote();
        (0..4).find(|&n| self.va.voisins[n] != 0 && { let p = place(n, t, c); (0..2).all(|k| (self.sour[k] as f32 - p[k]) >= 0.0 && (self.sour[k] as f32 - p[k]) <= c) })
    }
    fn monde(&self) -> [f32; 2] { let t = self.f.as_ref().unwrap().3.taille; [0, 1].map(|k| self.v.centre[k] + (self.sour[k] as f32 - t[k] as f32 / 2.0) / self.v.zoom) }
}
impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.f.is_some() { return; }
        let w = Arc::new(el.create_window(Window::default_attributes().with_title("Frigost").with_inner_size(LogicalSize::new(1400, 860))).unwrap());
        let i = wgpu::Instance::new(&wgpu::InstanceDescriptor { backends: wgpu::Backends::VULKAN | wgpu::Backends::DX12, ..Default::default() });
        let s = i.create_surface(w.clone()).unwrap();
        let ad = pollster::block_on(i.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, compatible_surface: Some(&s), ..Default::default() })).expect("carte graphique");
        let t = w.inner_size(); let mut c = s.get_default_config(&ad, t.width.max(1), t.height.max(1)).unwrap();
        c.format = s.get_capabilities(&ad).formats.into_iter().find(|f| !f.is_srgb()).unwrap_or(c.format); c.present_mode = wgpu::PresentMode::AutoVsync;
        self.va.plume = Plume::new(w.scale_factor() as f32); if !voyage::prete(&self.d, &self.nom) { let _ = self.va.dem.send(self.nom.clone()); }
        let r = Rendu::new(&ad, c.format, [c.width, c.height]); s.configure(&r.dev, &c);
        self.f = Some((w, s, c, r)); self.charger();
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        match e {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(t) if t.width > 0 && t.height > 0 => { let (_, s, c, r) = self.f.as_mut().unwrap(); c.width = t.width; c.height = t.height; s.configure(&r.dev, c); r.redim([t.width, t.height]); self.va.sale = true; }
            WindowEvent::CursorMoved { position: p, .. } => { if self.tire { self.v.centre[0] -= (p.x - self.sour[0]) as f32 / self.v.zoom; self.v.centre[1] -= (p.y - self.sour[1]) as f32 / self.v.zoom; } self.sour = [p.x, p.y]; }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => match self.fleche().filter(|_| state.is_pressed()) { Some(n) => self.partir(n), None => self.tire = state.is_pressed() },
            WindowEvent::MouseWheel { delta, .. } => { let n = match delta { MouseScrollDelta::LineDelta(_, y) => y, MouseScrollDelta::PixelDelta(p) => p.y as f32 / 100.0 }; let a = self.monde(); self.v.zoom = (self.v.zoom * 1.15f32.powf(n)).clamp(0.3, 12.0); let b = self.monde(); for k in 0..2 { self.v.centre[k] += a[k] - b[k]; } }
            WindowEvent::KeyboardInput { event, .. } if event.state.is_pressed() && !event.repeat => match event.logical_key.as_ref() {
                Key::Character("n" | "N") => self.but = 1.0 - self.but,
                Key::Character("o" | "O") => self.v.ombre = if self.v.ombre > 0.0 { 0.0 } else { self.v.reg.ombres.max(0.1) },
                Key::Character("p" | "P") => { let m = self.monde(); let t = format!(" | \"x\": {:.0}, \"y\": {:.0}", m[0], m[1]); println!("carte {}{t}", self.nom); self.titre(&t); }
                Key::Character("l" | "L") => { self.lampe = !self.lampe; self.v.lucioles = if self.lampe { self.v.reg.lucioles.nombre } else { 0 }; }
                Key::Character("r" | "R") => self.v.pluie = if self.v.pluie > 0.0 { 0.0 } else { self.v.reg.pluie.force.max(0.1) },
                Key::Character("+" | "=") => self.v.lumiere = (self.v.lumiere + 0.25).min(2.0),
                Key::Character("-") => self.v.lumiere = (self.v.lumiere - 0.25).max(0.0),
                Key::Character("v" | "V") => { self.mode = (self.mode + 1) % 3; self.v.vecteur = self.mode == 0; self.charger(); },
                Key::Named(NamedKey::ArrowUp) => self.partir(0), Key::Named(NamedKey::ArrowDown) => self.partir(1), Key::Named(NamedKey::ArrowLeft) => self.partir(2), Key::Named(NamedKey::ArrowRight) => self.partir(3),
                Key::Named(NamedKey::Escape) => el.exit(),
                Key::Named(k @ (NamedKey::PageUp | NamedKey::PageDown)) if !self.cartes.is_empty() => { let n = self.cartes.len(); let i = self.cartes.iter().position(|c| *c == self.nom).unwrap_or(0); let c = self.cartes[(i + if k == NamedKey::PageDown { 1 } else { n - 1 }) % n].clone(); self.aller(c); }
                _ => {}
            },
            WindowEvent::RedrawRequested => {
                self.relire();
                { let dt = self.der.elapsed().as_secs_f32().min(0.1); self.voyager(dt); }
                let dt = self.der.elapsed().as_secs_f32().min(0.1); self.der = Instant::now(); self.v.temps = self.t0.elapsed().as_secs_f32();
                self.v.nuit += (self.but - self.v.nuit).clamp(-dt / 2.0, dt / 2.0); self.v.souris = self.lampe.then(|| self.monde());
                let (_, s, c, r) = self.f.as_ref().unwrap();
                match s.get_current_texture() { Ok(t) => { let b = r.dessiner(&t.texture.create_view(&Default::default()), &self.v); r.file.submit([b]); t.present(); } Err(_) => s.configure(&r.dev, c) }
            }
            _ => {}
        }
    }
    fn about_to_wait(&mut self, _: &ActiveEventLoop) { if let Some(f) = &self.f { f.0.request_redraw(); } }
}
