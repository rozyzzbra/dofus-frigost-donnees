//! passage d'une carte a l'autre : voisines, preparation en arriere-plan, fleches et message
use crate::convertir; use fontdue::{Font, FontSettings}; use image::{Rgba, RgbaImage}; use serde::Deserialize;
use std::{path::{Path, PathBuf}, process::Command, sync::mpsc::{channel, Receiver, Sender}};

// ---- cartes
#[derive(Deserialize)] struct Fiche { d3: Option<u64>, #[serde(default)] voisins: Option<[u64; 4]>, elements: Vec<Gfx> }
#[derive(Deserialize)] struct Gfx { gfx: u32 }
fn fiche(d: &Path, nom: &str) -> Option<Fiche> { serde_json::from_slice(&std::fs::read(d.join("cartes").join(format!("{nom}.json"))).ok()?).ok() }
/// haut, bas, gauche, droite ; 0 = pas de passage
pub fn voisins(d: &Path, nom: &str) -> [u64; 4] { fiche(d, nom).and_then(|f| f.voisins).unwrap_or_default() }
/// nom de la carte deja exportee qui a cet id Dofus 3 (elle peut porter un autre nom)
pub fn nommer(d: &Path, cartes: &[String], id: u64) -> String { let s = id.to_string(); if cartes.contains(&s) { return s; } cartes.iter().find(|n| n.len() < 7 && fiche(d, n).and_then(|f| f.d3) == Some(id)).cloned().unwrap_or(s) }
pub fn exportee(d: &Path, nom: &str) -> bool { fiche(d, nom).is_some_and(|f| f.voisins.is_some()) }
pub fn prete(d: &Path, nom: &str) -> bool { fiche(d, nom).is_some_and(|f| f.voisins.is_some() && f.elements.iter().all(|e| d.join("formes").join(format!("{}.bin", e.gfx)).exists())) }

pub enum Nouvelle { Etape(String), Visible(String), Finie(String), Erreur(String) }
/// un seul ouvrier : exporte d'abord (carte visible tout de suite), agrandit et convertit ensuite
pub fn ouvrier(d: PathBuf) -> (Sender<String>, Receiver<Nouvelle>) {
    let (dem, attente) = channel::<String>(); let (dit, nouvelles) = channel();
    std::thread::spawn(move || while let Ok(nom) = attente.recv() {
        let base = d.join(".."); let mut file = vec![nom]; let mut faites = vec![];
        while !file.is_empty() || { file.extend(attente.try_iter()); !file.is_empty() } {
            let nom = file.remove(0); if faites.contains(&nom) { continue; }
            if !exportee(&d, &nom) {
                let _ = dit.send(Nouvelle::Etape("Lecture de la carte dans Dofus 3...".into()));
                let arg = match fiche(&d, &nom).and_then(|f| f.d3) { Some(i) => format!("{nom}={i}"), None => nom.clone() };
                if let Err(e) = python(&base, &["exporter.py", &arg]) { let _ = dit.send(Nouvelle::Erreur(e)); continue; }
            }
            let _ = dit.send(Nouvelle::Visible(nom.clone())); faites.push(nom);
        }
        if faites.is_empty() { continue; }
        let _ = dit.send(Nouvelle::Etape("Mise en HD en cours...".into()));
        if let Err(e) = python(&base, &["agrandir_ia.py"]) { eprintln!("HD impossible : {e}"); }
        let _ = dit.send(Nouvelle::Etape("Calcul des ombres et des lumières...".into()));
        convertir::masse(&d.join("sprites"), &d.join("formes"), false, false, false);
        for n in faites { let _ = dit.send(Nouvelle::Finie(n)); }
    });
    (dem, nouvelles)
}
fn python(base: &Path, a: &[&str]) -> Result<(), String> {
    let mut c = Command::new("python"); c.arg("-W").arg("ignore").args(a).current_dir(base).env("PYTHONIOENCODING", "utf-8");
    #[cfg(windows)] { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); }
    let o = c.output().map_err(|e| format!("Python introuvable ({e})"))?;
    if o.status.success() { return Ok(()); }
    let t = String::from_utf8_lossy(&if o.stderr.is_empty() { o.stdout } else { o.stderr }).trim().to_string(); eprintln!("{t}"); Err(t.lines().last().unwrap_or("echec").chars().take(140).collect())
}

// ---- dessin des fleches et du message
pub struct Plume { f: Option<Font>, k: f32 }
const FOND: [u8; 4] = [24, 32, 48, 238]; const BORD: [u8; 4] = [214, 170, 92, 255]; const CLAIR: [u8; 4] = [244, 240, 228, 255];
impl Plume {
    pub fn new(k: f32) -> Self {
        let dos = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into())).join("Fonts");
        let l = |n: &[&str]| n.iter().find_map(|x| Font::from_bytes(std::fs::read(dos.join(x)).ok()?, FontSettings::default()).ok());
        Self { f: l(&["segoeuib.ttf", "tahomabd.ttf", "arialbd.ttf"]), k }
    }
    fn large(&self, t: &str, h: f32) -> f32 { self.f.as_ref().map_or(0.0, |f| t.chars().map(|c| f.metrics(c, h).advance_width).sum()) }
    fn ecrire(&self, im: &mut RgbaImage, x: f32, base: f32, t: &str, h: f32, coul: [u8; 4]) {
        let Some(f) = &self.f else { return }; let mut x = x;
        for c in t.chars() { let (m, b) = f.rasterize(c, h);
            for j in 0..m.height { for i in 0..m.width { let a = b[j * m.width + i]; if a > 0 { meler(im, x as i32 + m.xmin + i as i32, base as i32 - m.ymin - m.height as i32 + j as i32, coul, a as f32 / 255.0); } } }
            x += m.advance_width; }
    }
    pub fn cote(&self) -> f32 { (52.0 * self.k).floor() }
    pub fn message(&self, t: &str) -> RgbaImage { let k = self.k; let l = self.large(t, 16.0 * k) + 36.0 * k; let mut im = RgbaImage::new(l as u32, (38.0 * k) as u32); boite(&mut im, [0.0, 0.0, l, 38.0 * k], 10.0 * k, 1.5 * k, FOND, BORD); self.ecrire(&mut im, 18.0 * k, 25.0 * k, t, 16.0 * k, CLAIR); im }
    /// 0 haut, 1 bas, 2 gauche, 3 droite
    pub fn fleche(&self, sens: usize, survol: bool) -> RgbaImage {
        let n = (52.0 * self.k) as u32; let mut im = RgbaImage::new(n, n); let f = n as f32; boite(&mut im, [0.0, 0.0, f, f], f / 2.0, 2.0 * self.k, if survol { [150, 96, 36, 245] } else { [24, 32, 48, 190] }, BORD);
        for y in 0..n { for x in 0..n { let (a, b) = ((x as f32 + 0.5) / f - 0.5, (y as f32 + 0.5) / f - 0.5); let (u, v) = match sens { 0 => (-b, a), 1 => (b, a), 2 => (-a, b), _ => (a, b) };
            let bord = ((0.20 - u) * 0.75 - v.abs()).min(u + 0.14); let c = (bord * f + 0.5).clamp(0.0, 1.0); if c > 0.0 { meler(&mut im, x as i32, y as i32, CLAIR, c); } } }
        im
    }
}
fn meler(im: &mut RgbaImage, x: i32, y: i32, c: [u8; 4], a: f32) {
    if x < 0 || y < 0 || x >= im.width() as i32 || y >= im.height() as i32 { return; }
    let p = im.get_pixel_mut(x as u32, y as u32); let a = a * c[3] as f32 / 255.0; let b = p[3] as f32 / 255.0; let o = a + b * (1.0 - a); if o <= 0.0 { return; }
    let m = |i: usize| ((c[i] as f32 * a + p[i] as f32 * b * (1.0 - a)) / o).round() as u8; *p = Rgba([m(0), m(1), m(2), (o * 255.0).round() as u8]);
}
fn boite(im: &mut RgbaImage, r: [f32; 4], rayon: f32, trait_: f32, fond: [u8; 4], bord: [u8; 4]) {
    let rayon = rayon.min(r[2] / 2.0).min(r[3] / 2.0);
    for y in r[1] as i32..(r[1] + r[3]).ceil() as i32 { for x in r[0] as i32..(r[0] + r[2]).ceil() as i32 {
        let (cx, cy) = (r[2] / 2.0, r[3] / 2.0); let (a, b) = ((x as f32 + 0.5 - r[0] - cx).abs() - cx + rayon, (y as f32 + 0.5 - r[1] - cy).abs() - cy + rayon);
        let d = a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - rayon;                 // distance au bord, negative dedans
        let c = (0.5 - d).clamp(0.0, 1.0); if c <= 0.0 { continue; } let t = (d + trait_ + 0.5).clamp(0.0, 1.0);
        meler(im, x, y, [0, 1, 2, 3].map(|i| (fond[i] as f32 * (1.0 - t) + bord[i] as f32 * t) as u8), c);
    } }
}
