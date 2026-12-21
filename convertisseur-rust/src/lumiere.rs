//! repere les sources de lumiere dans les images : fenetres et lampes allumees (pixels jaune vif), halos peints du jeu
use image::RgbaImage;
/// centre et taille en pixels de l'image, couleur 0..1
#[derive(Clone, Copy)] pub struct Source { pub x: f32, pub y: f32, pub taille: f32, pub coul: [f32; 3] }
#[derive(Clone, Default)] pub struct Sources { pub fenetres: Vec<Source>, pub halo: Option<Source> }

fn vif(p: &[u8; 4]) -> bool { p[3] > 200 && p[0] >= 235 && p[1] >= 140 && p[2] <= 150 && p[0] - p[2] >= 100 }
fn franche(c: [f32; 3]) -> [f32; 3] {               // couleur plus vive, la plus forte composante a 1
    let m = c[0].max(c[1]).max(c[2]).max(0.01); c.map(|x| (x / m).powf(1.3))
}
pub fn chercher(im: &RgbaImage) -> Sources {
    let (w, h) = (im.width() as usize, im.height() as usize); let px = |i: usize| im.get_pixel((i % w) as u32, (i / w) as u32).0;
    let (mut vis, mut doux, mut c, mut sx, mut sy, mut sa) = (0usize, 0usize, [0f64; 3], 0f64, 0f64, 0f64);
    for i in 0..w * h { let p = px(i); if p[3] < 5 { continue; } vis += 1; if p[3] < 200 { doux += 1; }
        let a = p[3] as f64; sa += a; sx += a * (i % w) as f64; sy += a * (i / w) as f64; for k in 0..3 { c[k] += a * p[k] as f64; } }
    let mut s = Sources::default(); if vis == 0 { return s; }
    let moy = c.map(|x| (x / sa / 255.0) as f32); let flou = doux as f32 / vis as f32;
    if flou > 0.7 && w.min(h) >= 60 && w.max(h) < 3 * w.min(h) { s.halo = Some(Source { x: (sx / sa) as f32, y: (sy / sa) as f32, taille: w.max(h) as f32, coul: franche(moy) }); }
    // jaune vif : une fenetre dans un batiment, ou une lampe entouree de son halo ; ailleurs ce sont des fleurs, des fruits, de l'or
    if w * h < 90_000 && flou < 0.45 { return s; }
    let mut vu = vec![false; w * h];
    for d in 0..w * h {
        if vu[d] || !vif(&px(d)) { continue; }
        let (mut pile, mut n, mut x, mut y, mut c) = (vec![d], 0f32, 0f32, 0f32, [0f32; 3]); vu[d] = true;
        while let Some(i) = pile.pop() {
            let p = px(i); n += 1.0; x += (i % w) as f32; y += (i / w) as f32; for k in 0..3 { c[k] += p[k] as f32 / 255.0; }
            for dy in -3i32..=3 { for dx in -3i32..=3 {      // les barreaux ne coupent pas une fenetre en deux
                let (a, b) = ((i % w) as i32 + dx, (i / w) as i32 + dy);
                if a >= 0 && b >= 0 && a < w as i32 && b < h as i32 { let j = b as usize * w + a as usize; if !vu[j] && vif(&px(j)) { vu[j] = true; pile.push(j); } }
            } }
        }
        if n >= 60.0 { let c = c.map(|k| k / n); s.fenetres.push(Source { x: x / n, y: y / n, taille: n.sqrt(), coul: c }); }
    }
    s.fenetres.sort_by(|a, b| b.taille.total_cmp(&a.taille)); s.fenetres.truncate(4); s
}

/// eclairage.json : reglages modifiables sans recompiler (relu en direct par la fenetre)
use serde::Deserialize;
#[derive(Deserialize, Clone, PartialEq)] #[serde(default, deny_unknown_fields)]
pub struct Reglages { pub intensite: f32, pub nuit_au_demarrage: bool, pub couleur_nuit: [f32; 3], pub fenetres: Fenetres, pub halos_du_jeu: f32, pub couleur_halos_du_jeu: Option<[f32; 3]>, pub ombres: f32, pub lucioles: Lucioles, pub pluie: Pluie, pub images_eteintes: Vec<u32>, pub lampes_ajoutees: Vec<Ajout> }
#[derive(Deserialize, Clone, PartialEq)] #[serde(default, deny_unknown_fields)]
pub struct Fenetres { pub couleur: [f32; 3], pub portee: f32, pub sol: f32, pub halo: f32, pub rayons: f32, pub scintillement: f32 }
#[derive(Deserialize, Clone, PartialEq)] #[serde(default, deny_unknown_fields)]
pub struct Lucioles { pub nombre: u32, pub couleur: [f32; 3], pub force: f32 }
#[derive(Deserialize, Clone, PartialEq)] #[serde(default, deny_unknown_fields)]
pub struct Pluie { pub active: bool, pub force: f32, pub couleur: [f32; 3], pub vitesse: f32, pub inclinaison: f32, pub eclaboussures: f32 }
impl Default for Pluie { fn default() -> Self { Self { active: false, force: 1.0, couleur: [0.78, 0.87, 1.0], vitesse: 1.0, inclinaison: 0.05, eclaboussures: 1.0 } } }
#[derive(Deserialize, Clone, PartialEq)] #[serde(deny_unknown_fields)]
pub struct Ajout { pub carte: String, pub x: f32, pub y: f32, #[serde(default = "coul")] pub couleur: [f32; 3], #[serde(default = "portee")] pub portee: f32, #[serde(default = "un")] pub force: f32 }
fn coul() -> [f32; 3] { [1.0, 0.60, 0.22] } fn portee() -> f32 { 200.0 } fn un() -> f32 { 1.0 }
impl Default for Fenetres { fn default() -> Self { Self { couleur: coul(), portee: 1.0, sol: 1.0, halo: 1.0, rayons: 1.0, scintillement: 1.0 } } }
impl Default for Lucioles { fn default() -> Self { Self { nombre: 14, couleur: [1.0, 0.80, 0.25], force: 1.0 } } }
impl Default for Reglages { fn default() -> Self { Self { intensite: 1.0, nuit_au_demarrage: false, couleur_nuit: [0.17, 0.26, 0.47], fenetres: Default::default(), halos_du_jeu: 1.0, couleur_halos_du_jeu: None, ombres: 1.0, lucioles: Default::default(), pluie: Default::default(), images_eteintes: vec![], lampes_ajoutees: vec![] } } }
pub fn fichier(d: &std::path::Path) -> std::path::PathBuf { d.join("..").join("eclairage.json") }
pub fn regler(d: &std::path::Path) -> Result<Reglages, String> {
    let Ok(t) = std::fs::read_to_string(fichier(d)) else { return Ok(Default::default()) };
    serde_json::from_str(t.trim_start_matches('\u{feff}')).map_err(|e| format!("eclairage.json : {e}"))
}
