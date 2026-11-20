// Port of src/render/lowPolyTreesGlsl.js: the billboard program's fragment half of a low-poly tree (LPT_FS_TEXEL with
// LPT_FS_KEEP's kept texel, TREE_SEE's canopy veil). A chunk: the billboard program that includes it declares
// `bayer4(p: vec2<f32>) -> f32` (orderedDither.js's) and calls `lpt_texel` on the texel after both maps are sampled and
// the quad's margin cleared. Every flat hands shade 1, alpha 1 and fade 1, so its texel is what it was.

// TREE_SEE: the veil's cone (core, core + rim; rad), how near the traveller it is whole and where its ease starts (m), how
// far over the head it opens (m), the eye's climb it opens over (m) and the share of fragments a veiled tree keeps.
const TREE_SEE_CORE: f32 = 0.1100;
const TREE_SEE_SHUT: f32 = 0.1700;
const TREE_SEE_NEAR: f32 = 2.0000;
const TREE_SEE_FAR: f32 = 12.0000;
const TREE_SEE_ABOVE: f32 = 3.0000;
const TREE_SEE_RISE: f32 = 12.0000;
const TREE_SEE_RISEN: f32 = 30.0000;
const TREE_SEE_CUT: f32 = 0.7500;

// `tex` the texel with the margin cleared, `kept` it as sampled (a tree's uv wraps past 1), `frag` the fragment's
// position, `world` its world point (vBBWorld), `cam` the eye, `focus` the travel view's traveller (w 1 when it is on)
fn lpt_texel(tex_in: vec4<f32>, kept: vec4<f32>, shade: vec3<f32>, alpha: f32, fade: f32, frag: vec2<f32>,
             world: vec3<f32>, cam: vec3<f32>, focus: vec4<f32>) -> vec4<f32> {
  var tex = tex_in;
  if (fade > 1.5) { tex = kept; }
  tex = vec4<f32>(tex.rgb * shade, select(1.0, tex.a * alpha, alpha > 0.0));
  let d = bayer4(frag) + 0.03125;
  if (fade < 1.0) {
    if (d >= fade) { discard; }
  } else if (fade > 1.5 && fade < 3.0 && d < 3.0 - fade) {
    discard;
  }
  // CANOPY-SEE: a 3D tree between the travel view's eye and its traveller, seen through
  if (fade > 1.5 && focus.w > 0.5) {
    let ax = focus.xyz - cam;
    let r = world - cam;
    let len = max(length(ax), 1e-3);
    let along = dot(r, ax) / len;
    let off = length(r - ax * (along / len));
    let open = step(0.0, along) * (1.0 - smoothstep(TREE_SEE_CORE, TREE_SEE_SHUT, atan2(off, max(along, 1e-3))))
      * (1.0 - smoothstep(len - TREE_SEE_FAR, len - TREE_SEE_NEAR, along))
      * smoothstep(focus.y, focus.y + TREE_SEE_ABOVE, world.y) * smoothstep(TREE_SEE_RISE, TREE_SEE_RISEN, len);
    if (d < TREE_SEE_CUT * open) { discard; }
  }
  return tex;
}
