//! carte exportee (json) + sprites + formes -> donnees pretes pour la carte graphique
use crate::{convertir::{self, Sommet}, lumiere::{self, Sources}};
use serde::Deserialize;
use std::{collections::HashMap, path::Path};

#[derive(Deserialize)] struct Carte { elements: Vec<Elem> }
#[derive(Deserialize)] struct Elem { gfx: u32, couche: u32, x: f32, y: f32, sx: f32, sy: f32, rot: f32, px: f32, py: f32, w: f32, h: f32, teinte: [f32; 3], alpha: f32, mode: u32 }

#[repr(C)] #[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Inst { pub m: [f32; 4], pub t: [f32; 2], pub taille: [f32; 2], pub teinte: [f32; 4], pub base: f32, pub drap: u32, pub _p: [f32; 2] }
pub struct Sprite { pub image: image::RgbaImage, pub reste: Option<image::RgbaImage>, pub indices: std::ops::Range<u32>, pub debout: bool }
pub struct Scene { pub inst: Vec<Inst>, pub quel: Vec<usize>, pub sprites: Vec<Sprite>, pub sommets: Vec<Sommet>, pub indices: Vec<u32>, pub lampes: Vec<Lampe> }
/// genre : 0 = halo deja peint dans le decor, 2 = fenetre ou lampe (halo + rayon vers `dir`)
#[derive(Clone, Copy)] pub struct Lampe { pub pos: [f32; 2], pub rayon: f32, pub coul: [f32; 3], pub genre: u32, pub dir: f32, pub taille: f32, pub force: f32 }

/// corrections a la main : donnees/debout.json {"403533": true, "21593": false}
fn corrections(d: &Path) -> HashMap<String, bool> { std::fs::read(d.join("debout.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }

pub fn charger(d: &Path, nom: &str, hd: bool, eteintes: &[u32]) -> Result<Scene, String> {
    let f = d.join("cartes").join(format!("{nom}.json"));
    let c: Carte = serde_json::from_slice(&std::fs::read(&f).map_err(|e| format!("{} : {e} (lancer exporter.py)", f.display()))?).map_err(|e| e.to_string())?;
    let cor = corrections(d);
    let mut s = Scene { inst: vec![], quel: vec![], sprites: vec![], sommets: vec![], indices: vec![], lampes: vec![] };
    let mut vu: HashMap<u32, usize> = HashMap::new(); let mut tetes = vec![]; let mut src: Vec<Sources> = vec![];
    for e in &c.elements {
        let k = if let Some(&k) = vu.get(&e.gfx) { k } else {
            let ph = d.join("sprites_hd").join(format!("{}.png", e.gfx));
            let image = Some(ph).filter(|p| hd && p.exists()).and_then(|p| image::open(p).ok()).map_or_else(|| image::open(d.join("sprites").join(format!("{}.png", e.gfx))), Ok).map_err(|x| format!("sprite {} : {x}", e.gfx))?.to_rgba8();
            let (mut plage, mut tete, mut reste) = (0..0, convertir::Entete::default(), None);
            if let Some(f) = convertir::lire(&d.join("formes").join(format!("{}.bin", e.gfx))) {
                let (v0, i0) = (s.sommets.len() as u32, s.indices.len() as u32);
                s.sommets.extend(&f.sommets); s.indices.extend(f.indices.iter().map(|i| i + v0));
                plage = i0..s.indices.len() as u32; tete = f.tete;
                if tete.genre != 1 && !hd { reste = image::open(d.join("formes").join(format!("{}.png", e.gfx))).ok().map(|i| i.to_rgba8()); }
            }
            // debout = assez haut par rapport a sa largeur et surtout opaque
            let b = tete.boite; let (lw, lh) = (b[2].saturating_sub(b[0]) as f32, b[3].saturating_sub(b[1]) as f32);
            let debout = *cor.get(&e.gfx.to_string()).unwrap_or(&(tete.genre > 0 && lh >= 22.0 && lh > 0.62 * lw));
            s.sprites.push(Sprite { image, reste, indices: plage, debout }); tetes.push(tete);
            src.push(if eteintes.contains(&e.gfx) { Sources::default() } else { image::open(d.join("sprites").join(format!("{}.png", e.gfx))).map(|i| lumiere::chercher(&i.to_rgba8())).unwrap_or_default() });
            vu.insert(e.gfx, s.sprites.len() - 1); s.sprites.len() - 1
        };
        let (sn, cs) = e.rot.to_radians().sin_cos();
        let m = [cs * e.sx, -sn * e.sy, sn * e.sx, cs * e.sy];
        let (ax, ay) = (e.w * e.px, e.h * (1.0 - e.py));
        let t = [e.x - m[0] * ax - m[1] * ay, -e.y - m[2] * ax - m[3] * ay];
        let b = tetes[k].boite; let mut base = f32::MIN;
        for (x, y) in [(b[0], b[1]), (b[2], b[1]), (b[0], b[3]), (b[2], b[3])] { base = base.max(m[2] * x as f32 + m[3] * y as f32 + t[1]); }
        let larg = (b[2].saturating_sub(b[0])) as f32 * e.sx.abs(); let haut = (b[3].saturating_sub(b[1])) as f32 * e.sy.abs();
        base -= (larg * 0.18).min(haut * 0.2);                       // le pied est au milieu du socle, pas a son bord avant
        let debout = s.sprites[k].debout && e.couche >= 1 && e.mode != 1 && e.alpha > 0.9;
        let mut plus = 0; let ici = |x: f32, y: f32| [m[0] * x + m[1] * y + t[0], m[2] * x + m[3] * y + t[1]];
        if e.mode == 1 { if let Some(h) = src[k].halo { plus = 4;
            let c = [0, 1, 2].map(|i| h.coul[i] * e.teinte[i]); let f = c[0].max(c[1]).max(c[2]).max(0.01);
            s.lampes.push(Lampe { pos: ici(h.x, h.y), rayon: h.taille * e.sx.abs() * 0.6, coul: c.map(|x| x / f * f.min(1.0)), genre: 0, dir: 0.0, taille: 0.0, force: 0.55 });
        } } else if e.alpha > 0.9 && e.teinte[0] > 0.5 { for f in &src[k].fenetres { plus = 8;
            let p = ici(f.x, f.y); s.lampes.push(Lampe { pos: p, rayon: 120.0 + f.taille * 3.0, coul: f.coul, genre: 2, dir: if p[0] < ici(e.w / 2.0, 0.0)[0] { -1.0 } else { 1.0 }, taille: f.taille * e.sx.abs(), force: 1.0 });
        } }
        s.inst.push(Inst { m, t, taille: [e.w, e.h], teinte: [e.teinte[0], e.teinte[1], e.teinte[2], e.alpha], base, drap: plus + if e.mode == 1 { 2 } else if debout { 0 } else { 1 }, _p: [0.0; 2] });
        s.quel.push(k);
    }
    // fenetres proches : elles se partagent la lumiere, sinon la facade devient toute blanche
    let l = s.lampes.clone();
    for a in s.lampes.iter_mut().filter(|a| a.genre == 2) { let n: f32 = l.iter().filter(|b| b.genre == 2).map(|b| (1.0 - (b.pos[0] - a.pos[0]).hypot(b.pos[1] - a.pos[1]) / 300.0).max(0.0)).sum(); a.force = 1.0 / n.max(1.0).powf(0.8); }
    Ok(s)
}
