struct Lum { pos: vec2f, rayon: f32, force: f32, coul: vec4f }
struct Uni {
  centre: vec2f, ecran: vec2f,          // centre de la vue (monde, y vers le bas), taille en pixels
  zoom: f32, nuit: f32, ombre: f32, nb: u32,
  pente: vec2f, halo: f32, _p: f32,     // direction des ombres
  lum: array<Lum, 48>,
}
@group(0) @binding(0) var<uniform> u: Uni;
@group(0) @binding(1) var masque: texture_2d<f32>;
@group(0) @binding(2) var ech: sampler;
@group(1) @binding(0) var img: texture_2d<f32>;

struct Inst {
  @location(0) m: vec4f, @location(1) t: vec2f, @location(2) taille: vec2f,
  @location(3) teinte: vec4f, @location(4) base: f32, @location(5) drap: u32,   // 1 = recoit les ombres, 2 = lumiere additive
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
  var amb = mix(vec3f(1.0), vec3f(0.20, 0.30, 0.50), u.nuit);
  if ((v.drap & 1u) != 0u) {
    let o = textureSample(masque, ech, v.p.xy / u.ecran).r * u.ombre;
    amb *= mix(vec3f(1.0), mix(vec3f(0.55, 0.62, 0.78), vec3f(0.22, 0.26, 0.38), u.nuit), o);
  }
  for (var k = 0u; k < u.nb; k++) {
    let l = u.lum[k]; let d = (v.monde - l.pos) * vec2f(1.0, 1.6) / l.rayon;   // sol vu de biais : lumiere ovale
    let f = max(0.0, 1.0 - dot(d, d)); amb += l.coul.rgb * (f * f * l.force * u.nuit);
  }
  return min(rgb, vec3f(1.0)) * amb;
}
@fragment fn fs_image(v: VS) -> @location(0) vec4f {
  let t = textureSample(img, ech, v.uv); let a = t.a * v.c.a;       // texture en alpha premultiplie
  if ((v.drap & 2u) != 0u) { return vec4f(min(t.rgb * v.c.rgb, vec3f(t.a)) * v.c.a * 0.3 * mix(1.0, 0.6, u.nuit), 0.0); }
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
// ---- petit halo visible autour des lucioles
@vertex fn vs_halo(@builtin(vertex_index) n: u32, @builtin(instance_index) k: u32) -> VS {
  let c = coin(n) * 2.0 - 1.0; let l = u.lum[k]; let r = 16.0;
  return VS(proj(l.pos + c * r), c, vec4f(l.coul.rgb, l.coul.a), l.pos, 0u);
}
@fragment fn fs_halo(v: VS) -> @location(0) vec4f {
  let d = length(v.uv); let g = pow(max(0.0, 1.0 - d), 2.0) * 0.5 + smoothstep(0.17, 0.05, d);
  return vec4f(mix(v.c.rgb, vec3f(1.0), smoothstep(0.15, 0.0, d)) * g * v.c.a * u.nuit, 0.0);
}
