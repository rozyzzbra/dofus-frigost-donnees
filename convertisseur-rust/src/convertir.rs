//! PNG -> formes vectorielles triangulees, en masse.
//! donnees/sprites/<gfx>.png -> donnees/formes/<gfx>.bin (+ <gfx>.png : partie floue gardee en image)
use image::{imageops, ImageBuffer, Rgba};
use lyon_tessellation::{geom::point, path::Path as LPath, *};
use rayon::prelude::*;
use std::{fs, path::Path, time::Instant};

pub const VERSION: u32 = 5;
const MARGE: usize = 2;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Sommet { pub pos: [f32; 2], pub coul: [u8; 4] }

/// entete du fichier .bin
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Default, Debug)]
pub struct Entete {
    pub version: u32,
    pub genre: u32,           // 0 = image seule, 1 = vectoriel, 2 = vectoriel + partie floue en image
    pub w: u32, pub h: u32,
    pub boite: [u32; 4],      // zone opaque x0,y0,x1,y1
    pub opaque: f32,          // part opaque des pixels visibles
    pub formes: u32, pub sommets: u32, pub indices: u32,
}
pub struct Forme { pub tete: Entete, pub sommets: Vec<Sommet>, pub indices: Vec<u32> }

pub fn lire(p: &Path) -> Option<Forme> {
    let b = fs::read(p).ok()?;
    let n = std::mem::size_of::<Entete>();
    let tete: Entete = bytemuck::pod_read_unaligned(b.get(..n)?);
    if tete.version != VERSION { return None; }
    let m = n + tete.sommets as usize * 12;
    let sommets = b.get(n..m)?.chunks_exact(12).map(bytemuck::pod_read_unaligned).collect();
    let indices = b.get(m..m + tete.indices as usize * 4)?.chunks_exact(4).map(bytemuck::pod_read_unaligned).collect();
    Some(Forme { tete, sommets, indices })
}

type Img = ImageBuffer<Rgba<f32>, Vec<f32>>;

/// lissage qui garde les bords (bilateral) : fond les petites taches voisines
fn lisse(v: &[[f32; 3]], al: &[f32], w: usize, h: usize, r: i32) -> Vec<[f32; 3]> {
    let mut o = v.to_vec();
    for y in 0..h as i32 { for x in 0..w as i32 {
        let i = y as usize * w + x as usize; if al[i] < 0.4 { continue; }
        let (mut s, mut t) = ([0f32; 3], 0f32);
        for b in (y - r).max(0)..=(y + r).min(h as i32 - 1) { for a in (x - r).max(0)..=(x + r).min(w as i32 - 1) {
            let j = b as usize * w + a as usize; if al[j] < 0.4 { continue; }
            let d: f32 = (0..3).map(|k| (v[j][k] - v[i][k]).powi(2)).sum();
            let p = 1.0 / (1.0 + d * 900.0).powi(2);
            for k in 0..3 { s[k] += v[j][k] * p; } t += p;
        } }
        o[i] = s.map(|x| x / t);
    } }
    o
}

/// agrandissement HD : bicubique en alpha premultiplie, puis chaque bord est resserre (deformation vers les zones plates)
/// -> bords nets et lisses, sans pixels visibles ni couleurs inventees ; les halos et la neige restent doux
fn agrandir(src: &image::RgbaImage, f: usize) -> (Vec<[f32; 4]>, usize, usize) {
    let mut p: Img = ImageBuffer::new(src.width() + 2 * MARGE as u32, src.height() + 2 * MARGE as u32);
    for (x, y, c) in src.enumerate_pixels() {
        let a = c[3] as f32 / 255.0;
        p.put_pixel(x + MARGE as u32, y + MARGE as u32, Rgba([c[0] as f32 / 255.0 * a, c[1] as f32 / 255.0 * a, c[2] as f32 / 255.0 * a, a]));
    }
    let (w, h) = (p.width() as usize * f, p.height() as usize * f);
    let g = imageops::resize(&p, w as u32, h as u32, imageops::FilterType::CatmullRom);
    let mut v: Vec<[f32; 4]> = g.pixels().map(|c| { let a = c[3].clamp(0.0, 1.0); [c[0].clamp(0.0, a), c[1].clamp(0.0, a), c[2].clamp(0.0, a), a] }).collect();
    if f == 1 { return (v, w, h); }
    let k = f as f32;
    for _ in 0..3 {
        // l = luminosite + alpha, legerement floutes (efface l'escalier des pixels d'origine)
        let l: Vec<f32> = v.iter().map(|c| 0.35 * c[0] + 0.5 * c[1] + 0.15 * c[2] + c[3]).collect();
        let l = moyenne(&moyenne(&l, w, h, f / 2), w, h, f / 2);
        let at = |t: &Vec<f32>, x: i32, y: i32| t[y.clamp(0, h as i32 - 1) as usize * w + x.clamp(0, w as i32 - 1) as usize];
        let mut e = vec![0f32; w * h];
        for y in 0..h as i32 { for x in 0..w as i32 { e[y as usize * w + x as usize] = ((at(&l, x + 1, y) - at(&l, x - 1, y)).hypot(at(&l, x, y + 1) - at(&l, x, y - 1)) * k * 0.5).min(0.6); } }
        let e = moyenne(&moyenne(&e, w, h, f / 2), w, h, f / 2);
        let n: Vec<[f32; 4]> = (0..w * h).map(|i| {
            let (x, y) = ((i % w) as i32, (i / w) as i32);
            let (gx, gy) = ((at(&e, x + 1, y) - at(&e, x - 1, y)) * k, (at(&e, x, y + 1) - at(&e, x, y - 1)) * k);
            let m = gx.hypot(gy); if m < 1e-4 { return v[i]; }
            let d = (m * 0.7).min(0.22) * k / m;                        // au plus 0,22 pixel d'origine par passe
            bilin(&v, w, h, x as f32 - gx * d, y as f32 - gy * d)
        }).collect();
        v = n;
    }
    (v, w, h)
}
fn bilin(v: &[[f32; 4]], w: usize, h: usize, x: f32, y: f32) -> [f32; 4] {
    let (x, y) = (x.clamp(0.0, w as f32 - 1.0), y.clamp(0.0, h as f32 - 1.0)); let (i, j) = (x as usize, y as usize); let (a, b) = (x - i as f32, y - j as f32);
    let (i2, j2) = ((i + 1).min(w - 1), (j + 1).min(h - 1)); let (p, q, r, s) = (v[j * w + i], v[j * w + i2], v[j2 * w + i], v[j2 * w + i2]);
    [0, 1, 2, 3].map(|k| (p[k] * (1.0 - a) + q[k] * a) * (1.0 - b) + (r[k] * (1.0 - a) + s[k] * a) * b)
}
fn moyenne(v: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let mut a = v.to_vec(); let r = r.max(1) as i32;
    for (pas, n, lim, saut) in [(1usize, w, h, w), (w, h, w, 1)] {
        let b = a.clone();
        for l in 0..lim { let o = l * saut; let g = |i: i32| b[o + i.clamp(0, n as i32 - 1) as usize * pas];
            let mut s: f32 = (-r..=r).map(g).sum();
            for i in 0..n as i32 { a[o + i as usize * pas] = s / (2 * r + 1) as f32; s += g(i + r + 1) - g(i - r); } }
    }
    a
}
/// image deja agrandie par IA (agrandir_ia.py) : on ajoute seulement la marge
fn depuis_ia(im: &image::RgbaImage, f: usize) -> (Vec<[f32; 4]>, usize, usize) {
    let m = MARGE * f; let (w, h) = (im.width() as usize + 2 * m, im.height() as usize + 2 * m); let mut v = vec![[0f32; 4]; w * h];
    for (x, y, c) in im.enumerate_pixels() { let a = c[3] as f32 / 255.0; v[(y as usize + m) * w + x as usize + m] = [c[0] as f32 / 255.0 * a, c[1] as f32 / 255.0 * a, c[2] as f32 / 255.0 * a, a]; }
    (v, w, h)
}
/// image HD -> aplats prets a tracer
fn preparer(v: &[[f32; 4]], w: usize, h: usize, f: usize, passes: usize, pres_flou: &dyn Fn(i32, i32) -> bool) -> visioncortex::ColorImage {
    let alpha: Vec<f32> = v.iter().map(|c| c[3]).collect();
    let mut rgb: Vec<[f32; 3]> = v.iter().map(|c| { let a = c[3].max(0.02); [0, 1, 2].map(|i| (c[i] / a).clamp(0.0, 1.0)) }).collect();
    for _ in 0..passes { rgb = lisse(&rgb, &alpha, w, h, (f as i32 / 3).max(1)); }
    let doux = moyenne(&alpha, w, h, 1);
    let mut out = visioncortex::ColorImage::new_w_h(w, h);
    for i in 0..w * h {
        let (x, y) = ((i % w / f) as i32 - MARGE as i32, (i / w / f) as i32 - MARGE as i32);
        if doux[i] > if pres_flou(x, y) { 0.9 } else { 0.4 } {
            for k in 0..3 { out.pixels[i * 4 + k] = (rgb[i][k] * 255.0).round() as u8; }
            out.pixels[i * 4 + 3] = 255;
        }
    }
    out
}
/// enregistre l'image HD (sans la marge) ; garde = poids par pixel d'origine
fn sauver_hd(v: &[[f32; 4]], w: usize, h: usize, f: usize, p: &Path, garde: &dyn Fn(i32, i32) -> bool) -> Result<(), String> {
    let m = MARGE * f; let mut o = image::RgbaImage::new((w - 2 * m) as u32, (h - 2 * m) as u32);
    for (x, y, c) in o.enumerate_pixels_mut() {
        let q = v[(y as usize + m) * w + x as usize + m];
        if q[3] > 0.002 && garde((x as usize / f) as i32, (y as usize / f) as i32) { for k in 0..3 { c[k] = (q[k] / q[3] * 255.0).round() as u8; } c[3] = (q[3] * 255.0).round() as u8; }
    }
    o.save(p).map_err(|e| e.to_string())
}

/// lit un trace SVG absolu (M, L, C, Z)
fn trace(d: &str, dx: f32, dy: f32, k: f32) -> LPath {
    let mut b = LPath::builder(); let mut ouvert = false;
    let mut t: Vec<String> = vec![]; let mut cur = String::new();
    for c in d.chars() {
        if c.is_ascii_alphabetic() && c != 'e' { if !cur.is_empty() { t.push(std::mem::take(&mut cur)); } t.push(c.to_string()); }
        else if c == ' ' || c == ',' { if !cur.is_empty() { t.push(std::mem::take(&mut cur)); } }
        else { if c == '-' && !cur.is_empty() && !cur.ends_with('e') { t.push(std::mem::take(&mut cur)); } cur.push(c); }
    }
    if !cur.is_empty() { t.push(cur); }
    let (mut i, mut cmd) = (0, ' ');
    let m = MARGE as f32;
    let pt = |i: usize, t: &Vec<String>| point((t[i].parse::<f32>().unwrap() + dx) * k - m, (t[i + 1].parse::<f32>().unwrap() + dy) * k - m);
    while i < t.len() {
        let c = t[i].chars().next().unwrap();
        if c.is_ascii_alphabetic() { cmd = c; i += 1; if c == 'Z' { if ouvert { b.end(true); ouvert = false; } } continue; }
        match cmd {
            'M' => { if ouvert { b.end(true); } b.begin(pt(i, &t)); ouvert = true; i += 2; cmd = 'L'; }
            'L' => { b.line_to(pt(i, &t)); i += 2; }
            'C' => { b.cubic_bezier_to(pt(i, &t), pt(i + 2, &t), pt(i + 4, &t)); i += 6; }
            _ => panic!("commande SVG {cmd}"),
        }
    }
    if ouvert { b.end(true); }
    b.build()
}

pub fn convertir(png: &Path, dos: &Path, svg: bool) -> Result<Entete, String> {
    let src = image::open(png).map_err(|e| e.to_string())?.to_rgba8();
    let (w, h) = (src.width() as i32, src.height() as i32);
    let a = |x: i32, y: i32| if x < 0 || y < 0 || x >= w || y >= h { 0 } else { src.get_pixel(x as u32, y as u32)[3] };
    // pixels flous = semi-transparents loin de tout bord franc (halo, brume, ombre peinte)
    let (mut vis, mut opa, mut nflou) = (0u32, 0u32, 0u32);
    let mut flou = vec![false; (w * h) as usize]; let mut bt = [w as u32, h as u32, 0, 0];
    for y in 0..h { for x in 0..w {
        let v = a(x, y); if v > 10 { vis += 1; }
        if v >= 235 { opa += 1; bt = [bt[0].min(x as u32), bt[1].min(y as u32), bt[2].max(x as u32 + 1), bt[3].max(y as u32 + 1)]; }
        else if v > 10 && ![(-2, 0), (2, 0), (0, -2), (0, 2)].iter().any(|&(i, j)| { let q = a(x + i, y + j); q >= 235 || q <= 10 }) { flou[(y * w + x) as usize] = true; nflou += 1; }
    } }
    
    let mut t = Entete { version: VERSION, w: w as u32, h: h as u32, boite: bt, opaque: opa as f32 / vis.max(1) as f32, ..Default::default() };
    let pres = |x: i32, y: i32| (-3..=3).any(|j| (-3..=3).any(|i| { let (u, v) = (x + i, y + j); u >= 0 && v >= 0 && u < w && v < h && flou[(v * w + u) as usize] }));
    let nom = png.file_stem().unwrap().to_string_lossy().to_string();
    let fia = png.parent().unwrap().with_file_name("sprites_hd").join(format!("{nom}.png"));
    let ia = fia.exists();
    let f = if ia { 4 } else { (if w.max(h) < 200 { 6 } else { 2400 / w.max(h) as usize }).clamp(1, 6) };
    let (hd, hw, hh) = if ia { depuis_ia(&image::open(&fia).map_err(|e| e.to_string())?.to_rgba8(), f) } else { agrandir(&src, f) };
    let (mut so, mut ix) = (vec![], vec![]);
    if t.opaque > 0.12 && opa >= 12 && (t.opaque > 0.65 || nflou as f32 / (vis as f32) < 0.15) && w.max(h) < 1400 {
        // traits plus fins qu'un pixel : trop pales pour etre traces, on les garde en image HD dessous
        let fin = |x: i32, y: i32| a(x, y) > 10 && !(-1..=1).any(|j| (-1..=1).any(|i| a(x + i, y + j) >= 235));
        let pres_fin = |x: i32, y: i32| (-2..=2).any(|j| (-2..=2).any(|i| fin(x + i, y + j)));
        let nfin = (0..w * h).filter(|i| fin(i % w, i / w)).count();
        t.genre = if nflou as f32 / vis as f32 > 0.03 || nfin > 2 { 2 } else { 1 };
        let s = vtracer::convert(preparer(&hd, hw, hh, f, if ia { 1 } else { 2 }, &pres), vtracer::Config {
            color_mode: vtracer::ColorMode::Color, hierarchical: vtracer::Hierarchical::Stacked,
            filter_speckle: if ia { 3 } else { f }, color_precision: 7, layer_difference: 8, mode: visioncortex::PathSimplifyMode::Spline,
            corner_threshold: 60, length_threshold: 4.0, max_iterations: 10, splice_threshold: 45, path_precision: Some(2),
        })?;
        t.formes = s.paths.len() as u32;
        if svg { fs::write(dos.join(format!("{nom}.svg")), s.to_string()).map_err(|e| e.to_string())?; }
        let mut tess = FillTessellator::new(); let mut buf: VertexBuffers<Sommet, u32> = VertexBuffers::new();
        for p in &s.paths {
            let (d, o) = p.path.to_svg_string(true, visioncortex::PointF64::default(), Some(2));
            let coul = [p.color.r, p.color.g, p.color.b, 255];
            tess.tessellate_path(&trace(&d, o.x as f32, o.y as f32, 1.0 / f as f32), &FillOptions::even_odd().with_tolerance(0.06),
                &mut BuffersBuilder::new(&mut buf, |v: FillVertex| Sommet { pos: v.position().to_array(), coul })).map_err(|e| format!("{e:?}"))?;
        }
        so = buf.vertices; ix = buf.indices;
        if t.genre == 2 {
            sauver_hd(&hd, hw, hh, f, &dos.join(format!("{nom}.png")), &|x, y| pres(x, y) || pres_fin(x, y))?;
        }
    }
    if t.genre == 0 && f > 1 { sauver_hd(&hd, hw, hh, f, &dos.join(format!("{nom}.png")), &|_, _| true)?; }
    t.sommets = so.len() as u32; t.indices = ix.len() as u32;
    let mut b = bytemuck::bytes_of(&t).to_vec(); b.extend_from_slice(bytemuck::cast_slice(&so)); b.extend_from_slice(bytemuck::cast_slice(&ix));
    fs::write(dos.join(format!("{nom}.bin")), b).map_err(|e| e.to_string())?;
    Ok(t)
}

/// convertit tout le dossier sur tous les coeurs ; saute ce qui est deja fait
pub fn masse(src: &Path, dos: &Path, tout: bool, svg: bool, json: bool) -> bool {
    fs::create_dir_all(dos).unwrap(); let t0 = Instant::now();
    let l: Vec<_> = fs::read_dir(src).unwrap().filter_map(|e| Some(e.ok()?.path())).filter(|p| p.extension().is_some_and(|e| e == "png"))
        .filter(|p| { let b = dos.join(p.with_extension("bin").file_name().unwrap()); let date = |f: &Path| f.metadata().and_then(|m| m.modified()).ok();
            tout || lire(&b).is_none() || date(&src.with_file_name("sprites_hd").join(p.file_name().unwrap())) > date(&b) }).collect();
    let r: Vec<_> = l.par_iter().map(|p| (p, std::panic::catch_unwind(|| convertir(p, dos, svg)).unwrap_or(Err("plantage".into())))).collect();
    let mut n = [0; 3]; let mut tri = 0u64; let mut rates = vec![];
    for (p, x) in &r { match x { Ok(t) => { n[t.genre as usize] += 1; tri += t.indices as u64 / 3; } Err(e) => rates.push(format!("{} : {e}", p.display())) } }
    if json {
        println!("{}", serde_json::json!({"images": l.len(), "secondes": t0.elapsed().as_secs_f32(), "vectorielles": n[1], "mixtes": n[2], "gardees_en_image": n[0], "triangles": tri, "ratees": rates}));
        return rates.is_empty();
    }
    println!("{} images en {:.1} s : {} vectorielles, {} mixtes, {} gardees en image, {} ratees, {} triangles", l.len(), t0.elapsed().as_secs_f32(), n[1], n[2], n[0], rates.len(), tri);
    for e in &rates { println!("  RATE {e}"); }
    rates.is_empty()
}
