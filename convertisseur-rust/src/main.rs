mod convertir; mod fenetre; mod lumiere; mod rendu; mod scene; mod voyage;
use rendu::{Rendu, Vue};
use std::{path::{Path, PathBuf}, time::Instant};

const AIDE: &str = "frigost : decors Dofus 3 en vectoriel, avec ombres, nuit et lumieres

  frigost convertir [--tout] [--svg] [--json]     donnees/sprites/*.png -> donnees/formes (saute ce qui est fait ; --tout refait)
  frigost voir [carte]                            ouvre la fenetre
  frigost capture <carte> <sortie.png> [options]  image sans fenetre
      --nuit 0..1  --ombre 0..1  --zoom Z  --centre X,Y  --taille LxH  --pente X,Y  --lucioles N  --lumiere 0..2  --pluie 0..3  --lampe X,Y  --mode hd|vecteur|origine
  frigost cartes [--json]                         cartes exportees
  --donnees DOSSIER  (defaut : donnees)

Lumieres : modifier eclairage.json (relu en direct par la fenetre)
Exporter une carte du jeu : python exporter.py <nom>=<id Dofus 3>
Codes de sortie : 0 = ok, 1 = echec, 2 = mauvaise commande";

pub fn cartes(d: &Path) -> Vec<String> {
    let mut l: Vec<String> = std::fs::read_dir(d.join("cartes")).into_iter().flatten().filter_map(|e| { let p = e.ok()?.path(); (p.extension()? == "json").then(|| p.file_stem().unwrap().to_string_lossy().into()) }).collect(); l.sort(); l
}
pub fn vue_defaut() -> Vue { Vue { centre: [0.0, 0.0], zoom: 1.0, nuit: 0.0, ombre: 1.0, pluie: 0.0, reg: Default::default(), carte: String::new(), pente: [0.55, 0.5], vecteur: true, lucioles: 14, lumiere: 1.0, souris: None, temps: 0.0 } }
fn quitter(code: i32, m: &str) -> ! { eprintln!("{m}"); std::process::exit(code) }

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let a_ = |n: &str| a.iter().any(|x| x == n);
    let val = |n: &str| a.iter().position(|x| x == n).map(|i| a.get(i + 1).cloned().unwrap_or_else(|| quitter(2, &format!("valeur manquante apres {n}"))));
    let nb = |n: &str, d: f32| val(n).map_or(d, |v| v.parse().unwrap_or_else(|_| quitter(2, &format!("{n} : nombre attendu"))));
    let deux = |n: &str, s: char| val(n).map(|v| { let q: Vec<f32> = v.split(s).filter_map(|x| x.parse().ok()).collect(); if q.len() == 2 { [q[0], q[1]] } else { quitter(2, &format!("{n} : deux nombres separes par '{s}'")) } });
    let d = PathBuf::from(val("--donnees").unwrap_or("donnees".into()));
    match a.first().map(String::as_str) {
        Some("convertir") => { if !convertir::masse(&d.join("sprites"), &d.join("formes"), a_("--tout"), a_("--svg"), a_("--json")) { std::process::exit(1) } }
        Some("cartes") => { let l = cartes(&d); if a_("--json") { println!("{}", serde_json::json!(l)) } else { println!("{}", l.join("\n")) } }
        Some("voir") => { let l = cartes(&d); let n = a.get(1).filter(|x| !x.starts_with("--")).cloned().or(l.first().cloned()).unwrap_or_else(|| quitter(1, "aucune carte exportee")); fenetre::ouvrir(d, l, n); }
        Some("capture") if a.len() >= 3 => {
            let t = deux("--taille", 'x').unwrap_or([1600.0, 1000.0]);
            let mode = val("--mode").unwrap_or(if a_("--images") { "origine" } else { "hd" }.into());
            if !["vecteur", "hd", "origine"].contains(&mode.as_str()) { quitter(2, "--mode : vecteur, hd ou origine") }
            let reg = lumiere::regler(&d).unwrap_or_else(|e| quitter(1, &e));
            let s = scene::charger(&d, &a[1], mode == "hd", &reg.images_eteintes).unwrap_or_else(|e| quitter(1, &e));
            let i = wgpu::Instance::new(&wgpu::InstanceDescriptor { backends: wgpu::Backends::VULKAN | wgpu::Backends::DX12, ..Default::default() });
            let ad = pollster::block_on(i.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() })).unwrap_or_else(|| quitter(1, "aucune carte graphique"));
            let mut r = Rendu::new(&ad, wgpu::TextureFormat::Rgba8Unorm, [t[0] as u32, t[1] as u32]); r.poser(s);
            let b = vue_defaut();
            let v = Vue { nuit: nb("--nuit", b.nuit), ombre: nb("--ombre", reg.ombres), zoom: nb("--zoom", 1.0), centre: deux("--centre", ',').unwrap_or(b.centre), pente: deux("--pente", ',').unwrap_or(b.pente), vecteur: mode == "vecteur", lucioles: nb("--lucioles", reg.lucioles.nombre as f32) as u32, lumiere: nb("--lumiere", reg.intensite), souris: deux("--lampe", ','), carte: a[1].clone(), pluie: nb("--pluie", if reg.pluie.active { reg.pluie.force } else { 0.0 }), temps: nb("--temps", 0.0), reg, ..b };
            let t0 = Instant::now(); let im = r.capture(&v);
            im.save(&a[2]).unwrap_or_else(|e| quitter(1, &e.to_string()));
            println!("{} : {}x{} en {:.0} ms ({})", a[2], im.width(), im.height(), t0.elapsed().as_secs_f32() * 1e3, ad.get_info().name);
        }
        Some("aide" | "--help" | "-h") => println!("{AIDE}"),
        _ => quitter(2, AIDE),
    }
}
