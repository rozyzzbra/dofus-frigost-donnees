struct Lum { pos: vec2f, rayon: f32, force: f32, coul: vec4f, dir: f32, taille: f32, genre: u32, _p: u32 }   // genre 0 = halo peint, 1 = luciole, 2 = fenetre ou lampe, 3 = lampe ajoutee
struct Uni {
  centre: vec2f, ecran: vec2f,          // centre de la vue (monde, y vers le bas), taille en pixels
  zoom: f32, nuit: f32, ombre: f32, nb: u32,
  pente: vec2f, lumiere: f32, temps: f32,     // direction des ombres
  coul_nuit: vec4f, fen: vec4f, coul_halo: vec4f, pluie: vec4f, coul_pluie: vec4f,         // coul_nuit.a = halos du jeu ; fen = sol, halo, rayons, lucioles
  lum: array<Lum, 64>,
}
@group(0) @binding(0) var<uniform> u: Uni;
@group(0) @binding(1) var masque: texture_2d<f32>;
@group(0) @binding(2) var ech: sampler;
@group(1) @binding(0) var img: texture_2d<f32>;

struct Inst {
  @location(0) m: vec4f, @location(1) t: vec2f, @location(2) taille: vec2f,
  @location(3) teinte: vec4f, @location(4) base: f32, @location(5) drap: u32,   // 1 = recoit les ombres, 2 = lumiere additive, 4 = halo, 8 = contient une fenetre allumee
}
struct VS { @builtin(position) p: vec4f, @location(0) uv: vec2f, @location(1) c: vec4f, @location(2) monde: vec2f, @location(3) @interpolate(flat) drap: u32 }

fn proj(w: vec2f) -> vec4f { let s = (w - u.centre) * u.zoom / (u.ecran * 0.5); return vec4f(s.x, -s.y, 0.0, 1.0); }
fn coin(i: u32) -> vec2f { return vec2f(f32(i & 1u), f32(i >> 1u)); }
fn monde(i: Inst, p: vec2f) -> vec2f { return vec2f(i.m.x * p.x + i.m.y * p.y, i.m.z * p.x + i.m.w * p.y) + i.t; }

@vertex fn vs_image(@builtin(vertex_index) n: u32, i: Inst) -> VS {
  let c = coin(n); let w = monde(i, c * i.taille);
  return VS(proj(w), c, i.teinte, w, i.drap);
}
@vertex fn vs_forme(@location(6) p: vec2f, @location(7) coul: vec4f, i: Inst) -> VS {
  let w = monde(i, p); return VS(proj(w), vec2f(0.0), vec4f(coul.rgb * i.teinte.rgb, i.teinte.a), w, i.drap);
}
fn eclaire(rgb: vec3f, v: VS) -> vec3f {
  var amb = mix(vec3f(1.0), u.coul_nuit.rgb, u.nuit);
  amb *= mix(vec3f(1.0), mix(vec3f(0.72, 0.78, 0.86), vec3f(0.86, 0.92, 1.0), u.nuit), u.pluie.x);     // ciel couvert
  if ((v.drap & 1u) != 0u) {
    let o = textureSample(masque, ech, v.p.xy / u.ecran).r * u.ombre;
    amb *= mix(vec3f(1.0), mix(vec3f(0.55, 0.62, 0.78), vec3f(0.22, 0.26, 0.38), u.nuit), o);
  }
  var lum = vec3f(0.0);
  for (var k = 0u; k < u.nb; k++) {
    let l = u.lum[k]; var c = l.pos; if (l.genre == 2u) { c += vec2f(l.dir * 0.12, 0.22) * l.rayon; }     // une fenetre eclaire surtout devant elle
    let d = (v.monde - c) * vec2f(1.0, 1.5) / l.rayon;             // sol vu de biais : lumiere ovale
    let f = max(0.0, 1.0 - dot(d, d)); lum += l.coul.rgb * (f * f * l.force * select(select(select(1.0, u.fen.x, l.genre == 2u), u.fen.w, l.genre == 1u), u.coul_nuit.a, l.genre == 0u));
  }
  lum = lum / (1.0 + max(lum.r, max(lum.g, lum.b)) * 0.35);
  amb += lum * u.lumiere * mix(0.08, 1.05, u.nuit);
  let c = min(rgb, vec3f(1.0)); var o = c * amb;
  if ((v.drap & 8u) != 0u) {                                       // vitre allumee : ne s'assombrit pas la nuit
    let e = smoothstep(0.70, 0.95, c.r) * smoothstep(0.25, 0.5, c.r - c.b) * smoothstep(0.40, 0.6, c.g) * min(u.lumiere, 1.0);
    o = mix(o, c * vec3f(1.25, 1.12, 1.0), e * mix(0.5, 1.0, u.nuit));
  }
  return o / (1.0 + max(max(o.r, max(o.g, o.b)) - 1.0, 0.0) * 0.6);  // tres clair : garde la couleur au lieu de virer au blanc
}
@fragment fn fs_image(v: VS) -> @location(0) vec4f {
  let t = textureSample(img, ech, v.uv); let a = t.a * v.c.a;       // texture en alpha premultiplie
  if ((v.drap & 2u) != 0u) {
    var h = min(t.rgb * v.c.rgb, vec3f(t.a)); if ((v.drap & 4u) != 0u && u.coul_halo.a > 0.5) { h = u.coul_halo.rgb * max(h.r, max(h.g, h.b)); }
    return vec4f(h * v.c.a * select(mix(0.3, 0.18, u.nuit), mix(0.32, 0.36, u.nuit) * u.lumiere * u.coul_nuit.a, (v.drap & 4u) != 0u), 0.0); }
  if ((v.drap & 16u) != 0u) { return vec4f(t.rgb * v.c.a, a); }      // bulles, fleches : toujours pleine lumiere
  let rgb = t.rgb / max(t.a, 0.001) * v.c.rgb;
  return vec4f(eclaire(rgb, v) * a, a);
}
@fragment fn fs_forme(v: VS) -> @location(0) vec4f { return vec4f(eclaire(v.c.rgb, v) * v.c.a, v.c.a); }

// ---- ombre : silhouette couchee au sol a partir du pied
@vertex fn vs_ombre(@builtin(vertex_index) n: u32, i: Inst) -> VS {
  let c = coin(n); var w = monde(i, c * i.taille); let h = i.base - w.y;
  w = vec2f(w.x + h * u.pente.x, i.base + h * u.pente.y);
  return VS(proj(w), c, i.teinte, w, i.drap);
}
@fragment fn fs_ombre(v: VS) -> @location(0) vec4f {
  // rien au-dessus du pied (partie de l'image sous la base)
  return vec4f(textureSample(img, ech, v.uv).a * v.c.a);
}
// ---- flou separable du masque
@vertex fn vs_plein(@builtin(vertex_index) n: u32) -> VS {
  let c = vec2f(f32((n << 1u) & 2u), f32(n & 2u));
  return VS(vec4f(c * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0), c, vec4f(1.0), c, 0u);
}
fn flou(uv: vec2f, dir: vec2f) -> vec4f {
  let pas = dir * max(u.zoom * 0.55, 0.5) / u.ecran; var s = 0.0; var t = 0.0;
  for (var k = -6; k <= 6; k++) { let p = exp(-f32(k * k) / 14.0); s += textureSample(img, ech, uv + pas * f32(k)).r * p; t += p; }
  return vec4f(s / t);
}
@fragment fn fs_flou_h(v: VS) -> @location(0) vec4f { return flou(v.uv, vec2f(1.0, 0.0)); }
@fragment fn fs_flou_v(v: VS) -> @location(0) vec4f { return flou(v.uv, vec2f(0.0, 1.0)); }
// ---- halo visible autour des lucioles, des fenetres et des lampes
@vertex fn vs_halo(@builtin(vertex_index) n: u32, @builtin(instance_index) k: u32) -> VS {
  let c = coin(n) * 2.0 - 1.0; let l = u.lum[k]; let r = select(13.0, l.rayon * 0.62, l.genre >= 2u);
  return VS(proj(l.pos + c * r), c, vec4f(l.coul.rgb, l.force), l.pos, l.genre);
}
@fragment fn fs_halo(v: VS) -> @location(0) vec4f {
  let d = length(v.uv); let r = max(0.0, 1.0 - d);
  if (v.drap >= 2u) { return vec4f(v.c.rgb * (r * r * 0.15 + pow(r, 5.0) * 0.42) * v.c.a * u.lumiere * select(1.0, u.fen.y, v.drap == 2u) * mix(0.22, 1.0, u.nuit), 0.0); }
  let g = r * r * 0.7 + smoothstep(0.20, 0.06, d);
  return vec4f(mix(v.c.rgb, vec3f(1.0), smoothstep(0.17, 0.0, d)) * g * u.nuit * u.fen.w, 0.0);
}
// ---- rayon de lumiere : part de la fenetre, s'elargit vers le sol
@vertex fn vs_rayon(@builtin(vertex_index) n: u32, @builtin(instance_index) k: u32) -> VS {
  let c = coin(n); let l = u.lum[k]; let long = l.rayon * 0.95; let demi = 1.6 * l.taille * mix(0.45, 2.0, c.y);
  let p = l.pos + vec2f(l.dir * 0.62, 0.80) * long * c.y + vec2f(1.0, -0.5 * l.dir) * (c.x * 2.0 - 1.0) * demi;
  return VS(proj(select(vec2f(1e6), p, l.genre == 2u)), c, vec4f(l.coul.rgb, l.force), vec2f(mix(0.45, 2.0, c.y), 0.0), k);
}
@fragment fn fs_rayon(v: VS) -> @location(0) vec4f {
  let x = abs(v.uv.x * 2.0 - 1.0); let bord = smoothstep(1.0, 0.45, x); let loin = pow(1.0 - v.uv.y, 1.4) * smoothstep(0.0, 0.10, v.uv.y);
  let raie = 0.82 + 0.18 * sin(v.uv.x * 19.0 + f32(v.drap) + u.temps * 0.35);
  return vec4f(v.c.rgb * bord * loin * raie * 0.62 * u.fen.z * v.c.a * u.lumiere * mix(0.18, 1.0, u.nuit), 0.0);
}
// ---- pluie : chaque goutte tombe vers un point du sol (instance paire), puis eclabousse (impaire)
fn hasard(a: f32, b: f32) -> vec3f { let p = fract(vec3f(a, b, a + b) * vec3f(0.1031, 0.1030, 0.0973)); let q = p + dot(p, p.yzx + 33.33); return fract((q.xxy + q.yzz) * q.zyx); }
struct VP { @builtin(position) p: vec4f, @location(0) uv: vec2f, @location(1) c: vec4f, @location(2) @interpolate(flat) g: f32, @location(3) @interpolate(flat) f: f32 }
@vertex fn vs_pluie(@builtin(vertex_index) n: u32, @builtin(instance_index) k: u32) -> VP {
  let i = f32(k / 2u); let h = hasard(i, 7.0); let cyc = u.temps * u.pluie.y * mix(1.0, 1.35, h.x) * 1.15 + h.y * 9.0; let f = fract(cyc);
  let r = hasard(i + 3.0, floor(cyc) + 11.0); let vue = u.ecran / u.zoom;
  let sol = u.centre + (r.xy - 0.5) * vue * vec2f(1.15, 1.5) + vec2f(0.0, vue.y * 0.2);
  var lum = vec3f(0.0);                                            // la goutte prend la couleur des lampes proches
  for (var j = 0u; j < u.nb; j++) { let d = (sol - u.lum[j].pos) / (u.lum[j].rayon * 1.2); let a = max(0.0, 1.0 - dot(d, d)); lum += u.lum[j].coul.rgb * a * a * u.lum[j].force; }
  let coul = u.coul_pluie.rgb * mix(1.0, 0.72, u.nuit) + lum * u.lumiere * 0.5 * u.nuit; let c = coin(n); let t = max(u.zoom, 0.5);
  var p = sol; var a = 0.0;
  if ((k & 1u) == 0u) {
    let q = min(f / 0.72, 1.0); let dir = normalize(vec2f(u.pluie.z, 1.0)); let tete = sol - dir * 620.0 * (1.0 - q); let long = mix(50.0, 105.0, r.z);
    p = tete - dir * long * (1.0 - c.y) + vec2f(dir.y, -dir.x) * (c.x - 0.5) * 4.6 / t * max(1.0, t * 0.8); a = select(0.0, mix(0.42, 0.85, h.z), f < 0.72);
  } else {
    let q = (f - 0.72) / 0.28; p = sol + (c - vec2f(0.5, 0.62)) * vec2f(26.0, 20.0); a = select(0.0, 0.85 * (1.0 - q) * u.pluie.w, f >= 0.72);
  }
  return VP(select(vec4f(9.0, 9.0, 0.0, 1.0), proj(p), a > 0.0), c, vec4f(coul, a), f32(k & 1u), clamp((f - 0.72) / 0.28, 0.0, 1.0));
}
@fragment fn fs_pluie(v: VP) -> @location(0) vec4f {
  var a = 0.0;
  if (v.g < 0.5) { a = (1.0 - abs(v.uv.x * 2.0 - 1.0)) * smoothstep(0.0, 0.85, v.uv.y) * smoothstep(1.0, 0.96, v.uv.y); }
  else {
    let e = (v.uv - vec2f(0.5, 0.80)) * vec2f(26.0, 20.0); let r = mix(2.0, 11.0, sqrt(v.f));      // anneau au sol + trois gouttelettes
    a = smoothstep(1.3, 0.3, abs(length(e * vec2f(1.0, 2.2)) - r)) * 0.6;
    for (var j = -1; j <= 1; j++) { let x = f32(j); let g = vec2f(x * 8.0 * v.f, -(11.0 - 3.0 * abs(x)) * 4.0 * v.f * (1.0 - v.f)); a = max(a, smoothstep(1.7, 0.7, length(e - g))); }
  }
  a *= v.c.a; return vec4f(min(v.c.rgb, vec3f(1.0)) * a, a * 0.85);
}
