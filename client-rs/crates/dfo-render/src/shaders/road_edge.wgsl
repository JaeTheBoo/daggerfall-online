// Port of src/render/roadEdgeGlsl.js roadEdgeGlsl() and EDGE_NOISE_GLSL: a road's edge blends into its ground, term for
// term the law of dfo-terrain roadedge.rs (src/world/road/roadEdge.js). A chunk, not a program: the terrain program
// that includes it declares `t_tilemap: texture_2d<u32>` (the pixel's tile bytes), `t_tile_arr: texture_2d_array<f32>`
// with `s_tile`, the turns `TILE_ROT: array<mat2x2<f32>, 4>` and `TILE_TRANS: array<vec2<f32>, 4>`, and
// `fn road_edge_switch() -> f32` (the frame's uRoadEdge: 0 draws every tile its own, as DFU does). `re_decode` is the
// classic program's (display values as they are); the lane's elDecode takes its place there.

const RE_WET: vec2<u32> = vec2<u32>(3774350321u, 465791u);   // the records that carry water, 0-31 and 32-63

fn re_decode(c: vec3<f32>) -> vec3<f32> { return c; }
fn re_road(d: u32) -> bool { return (d >> 2u) == 46u; }
fn re_stone(d: u32) -> bool { let r = d >> 2u; return r == 46u || r == 47u || r == 55u; }
fn re_takes(d: u32) -> bool {
  let r = d >> 2u;
  var bit = 0u;
  if (r < 32u) { bit = RE_WET.x >> r; } else { bit = RE_WET.y >> min(r - 32u, 31u); }
  return r < 56u && (bit & 1u) == 0u;
}

fn re_hash(c: vec2<i32>, salt: u32) -> f32 {
  var h = (u32(c.x) * 0x8da6b343u) ^ (u32(c.y) * 0xd8163841u) ^ (salt * 0xcb1ab31fu);
  h ^= h >> 16u; h *= 0x7feb352du; h ^= h >> 15u; h *= 0x846ca68bu; h ^= h >> 16u;
  return f32(h >> 8u) * (1.0 / 16777216.0);
}
// value noise on a lattice of `n` cells a pixel's side, its indices taken modulo the pixel
fn re_noise(p: vec2<f32>, n: i32, salt: u32) -> f32 {
  let q = p * (f32(n) / 128.0);
  let fl = floor(q);
  let i = vec2<i32>(fl);   // never negative: p is the pixel's own, 0..128
  let i0 = i % n;
  let i1 = (i + 1) % n;
  let fr = q - fl;
  let u = fr * fr * (3.0 - 2.0 * fr);
  let a = re_hash(i0, salt);
  let b = re_hash(vec2<i32>(i1.x, i0.y), salt);
  let c = re_hash(vec2<i32>(i0.x, i1.y), salt);
  let d = re_hash(i1, salt);
  let top = a + (b - a) * u.x;
  let bot = c + (d - c) * u.x;
  return top + (bot - top) * u.y;
}
fn re_wander(p: vec2<f32>) -> f32 {
  return 0.12 * (2.0 * re_noise(p, 32, 213u) - 1.0) + 0.06 * (2.0 * re_noise(p, 128, 214u) - 1.0)
    + 0.05 * (2.0 * re_noise(p, 512, 215u) - 1.0);
}
fn re_near(d: f32) -> f32 { let w = max(0.5 - d, 0.0); return w * w / max(d * d, 1e-6); }
fn re_cell(c: vec2<i32>) -> u32 { return textureLoad(t_tilemap, clamp(c, vec2<i32>(0), vec2<i32>(127)), 0).r; }
// a cell's picture at p, mirrored about the cell's own square and turned by its own transform, at the fragment's gradient
fn re_texel(d: u32, c: vec2<i32>, p: vec2<f32>, dux: vec2<f32>, duy: vec2<f32>) -> vec3<f32> {
  var l = p - vec2<f32>(c);
  l = vec2<f32>(select(select(l.x, 2.0 - l.x, l.x > 1.0), -l.x, l.x < 0.0), select(select(l.y, 2.0 - l.y, l.y > 1.0), -l.y, l.y < 0.0));
  let t = i32(d & 3u);
  let rot = TILE_ROT[t];
  return re_decode(textureSampleGrad(t_tile_arr, s_tile, rot * l + TILE_TRANS[t], i32(d >> 2u), rot * dux, rot * duy).rgb);
}

fn re_wx(c: i32, k: f32, s: f32) -> f32 { return select(1.0 - s, s, f32(c) == k); }

// the stones' share at p (0 soil .. 1 paving and its edges), smeared by the same corner law the picture edge uses
fn road_amt(data: u32, p: vec2<f32>) -> f32 {
  let ra = re_stone(data);
  if (road_edge_switch() <= 0.0) { return select(0.0, 1.0, ra); }
  let c = clamp(vec2<i32>(floor(p)), vec2<i32>(0), vec2<i32>(127));
  let fr = p - vec2<f32>(c);
  let sg = vec2<i32>(select(1, -1, fr.x < 0.5), select(1, -1, fr.y < 0.5));
  let cb = c + vec2<i32>(sg.x, 0);
  let cc = c + vec2<i32>(0, sg.y);
  let cd = c + sg;
  let rb = re_stone(re_cell(cb));
  let rc = re_stone(re_cell(cc));
  let rd = re_stone(re_cell(cd));
  if (ra == rb && ra == rc && ra == rd) { return select(0.0, 1.0, ra); }
  let k = floor(p + 0.5);
  let s = p - (k - 0.5);
  let wxa = re_wx(c.x, k.x, s.x);
  let wxb = re_wx(cb.x, k.x, s.x);
  let wya = re_wx(c.y, k.y, s.y);
  let wyc = re_wx(cc.y, k.y, s.y);
  let lin = select(0.0, wxa * wya, ra) + select(0.0, wxb * wya, rb) + select(0.0, wxa * wyc, rc) + select(0.0, wxb * wyc, rd);
  return smoothstep(0.43, 0.57, lin + re_wander(p));
}

// `own` the fragment's own decoded texel, `data` its tile byte, `p` its pixel-local tile coordinate, `gx`/`gy` its own
// gradient (TILE_ROT[t] of the coordinate's), `t` its own turn
fn road_edge(own: vec3<f32>, data: u32, p: vec2<f32>, gx: vec2<f32>, gy: vec2<f32>, t: i32) -> vec3<f32> {
  if (road_edge_switch() <= 0.0 || !re_takes(data)) { return own; }
  let c = clamp(vec2<i32>(floor(p)), vec2<i32>(0), vec2<i32>(127));
  let fr = p - vec2<f32>(c);
  let sg = vec2<i32>(select(1, -1, fr.x < 0.5), select(1, -1, fr.y < 0.5));
  let cb = c + vec2<i32>(sg.x, 0);
  let cc = c + vec2<i32>(0, sg.y);
  let cd = c + sg;
  let db = re_cell(cb);
  let dc = re_cell(cc);
  let dd = re_cell(cd);
  let ra = re_road(data);
  let rb = re_road(db);
  let rc = re_road(dc);
  let rd = re_road(dd);
  if (ra == rb && ra == rc && ra == rd) { return own; }
  // the dual square about the nearest tile corner k: s runs 0..1 from the cells' centres west and south of it
  let k = floor(p + 0.5);
  let s = p - (k - 0.5);
  let wxa = re_wx(c.x, k.x, s.x);
  let wxb = re_wx(cb.x, k.x, s.x);
  let wya = re_wx(c.y, k.y, s.y);
  let wyc = re_wx(cc.y, k.y, s.y);
  let lin = select(0.0, wxa * wya, ra) + select(0.0, wxb * wya, rb) + select(0.0, wxa * wyc, rc) + select(0.0, wxb * wyc, rd);
  let rho = smoothstep(0.43, 0.57, lin + re_wander(p));
  let mine = select(1.0 - rho, rho, ra);
  if (mine >= 1.0) { return own; }
  let u = min(fr.x, 1.0 - fr.x);
  let v = min(fr.y, 1.0 - fr.y);
  let gb = select(0.0, re_near(u), rb != ra && re_takes(db));
  let gc = select(0.0, re_near(v), rc != ra && re_takes(dc));
  let gd = select(0.0, re_near(sqrt(u * u + v * v)), rd != ra && re_takes(dd));
  let gs = gb + gc + gd;
  if (gs <= 0.0) { return own; }
  // the coordinate's own gradient, back from the fragment's turn (the turns are orthonormal)
  let back = transpose(TILE_ROT[t]);
  let dux = back * gx;
  let duy = back * gy;
  var o = vec3<f32>(0.0);
  if (gb > 0.0) { o += gb * re_texel(db, cb, p, dux, duy); }
  if (gc > 0.0) { o += gc * re_texel(dc, cc, p, dux, duy); }
  if (gd > 0.0) { o += gd * re_texel(dd, cd, p, dux, duy); }
  return mix(o / gs, own, mine);
}
