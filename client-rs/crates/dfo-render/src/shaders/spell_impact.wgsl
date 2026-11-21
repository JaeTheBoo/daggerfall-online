// Port of src/render/spellImpactFx.js SPELL_FX_VS + SPELL_FX_FS: a landing spell's sparks, bolts, glints, flares, rings
// and pools, one quad each, added onto the frame (ONE, ONE), depth-tested, never writing depth. uVP, uEye, uRight and
// uUp come off the frame (proj * view, cam_pos, the view's first two rows). Fogged by fog.wgsl, without the focus and
// the jungle haze.
const MIN_RAD: f32 = 0.0016; // FX_MIN_RAD

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) q: vec2<f32>,
  @location(1) b: vec2<f32>,
  @location(2) world: vec3<f32>,
  @location(3) color: vec3<f32>,
  @location(4) inten: f32,
  @location(5) len: f32,
  @location(6) @interpolate(flat) shape: i32,
};

@vertex
fn vs_main(
  @location(0) ac: vec2<f32>,   // the quad's corner, -1..1
  @location(1) ia: vec3<f32>,
  @location(2) ib: vec3<f32>,
  @location(3) iwc: vec4<f32>,  // width, colour
  @location(4) iis: vec2<f32>,  // intensity, shape
  @location(5) inrm: vec3<f32>, // the plane a ring or a pool lies in (up: the floor)
) -> VsOut {
  var o: VsOut;
  let eye = frame.cam_pos.xyz;
  let right = vec3<f32>(frame.view[0].x, frame.view[1].x, frame.view[2].x);
  let up = vec3<f32>(frame.view[0].y, frame.view[1].y, frame.view[2].y);
  let shape = i32(iis.y + 0.5);
  let w = max(iwc.x, 1e-4);
  var inten = iis.x;
  var p: vec3<f32>;
  o.b = ib.xy;
  if (shape >= 4) {   // a ring or a pool, lying in its plane
    let nrm = normalize(inrm);
    let t1 = normalize(cross(nrm, select(vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(1.0, 0.0, 0.0), abs(nrm.x) < 0.9)));
    let t2 = cross(nrm, t1);
    p = ia + (t1 * ac.x + t2 * ac.y) * w;
    o.q = ac;
    o.len = 0.0;
  } else {            // a quad stood facing the eye, stretched along its length
    var a = ia;
    let d = ib - ia;
    var len = length(d);
    let mid = a + 0.5 * d;
    let dist = length(eye - mid);
    let wm = max(w, dist * MIN_RAD);
    inten *= w / wm;                         // drawn wider than it is far off: as bright in all, not brighter
    inten *= smoothstep(0.12, 0.55, dist);   // nothing blinds the eye it passes
    var axis = up;
    var side = right;
    if (len > 1e-4) {
      let ax = d / len;
      let sd = cross(ax, normalize(eye - mid));
      let sl = length(sd);
      if (sl > 1e-3) { axis = ax; side = sd / sl; } else { len = 0.0; a = ib; }   // seen end-on: the head, as a point
    } else {
      len = 0.0;
    }
    let t = (ac.y * 0.5 + 0.5) * len + ac.y * wm;
    p = a + axis * t + side * (ac.x * wm);
    o.q = vec2<f32>(ac.x, t / wm);
    o.len = len / wm;
  }
  o.shape = shape;
  o.color = iwc.yzw;
  o.inten = inten;
  o.world = p;
  o.pos = frame.proj * frame.view * vec4<f32>(p, 1.0);
  return o;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  var k: f32;
  var core = 0.0;
  if (i.shape >= 4) {
    let r = length(i.q);
    if (r >= 1.0) { discard; }
    if (i.shape == 4) {
      let x = (r - i.b.x) / max(i.b.y, 1e-3);
      k = exp(-x * x) * (1.0 - smoothstep(0.85, 1.0, r));
      core = k * 0.35;
    } else {
      let f = 1.0 - r;
      k = f * f * (0.55 + 0.45 * f);
    }
  } else {
    let da = max(0.0, max(-i.q.y, i.q.y - i.len));
    let r = length(vec2<f32>(i.q.x, da));
    if (r >= 1.0) { discard; }
    let f = 1.0 - r;
    if (i.shape == 0) {
      k = f * f;
      core = 1.0 - smoothstep(0.0, 0.45, r);
    } else if (i.shape == 1) {
      k = f * f * f * 0.7 + (1.0 - smoothstep(0.0, 0.35, r)) * 1.6;
      core = 1.0 - smoothstep(0.0, 0.4, r);
    } else if (i.shape == 2) {
      let q = abs(i.q);
      let rays = max(0.0, 1.0 - q.x * 9.0) * (1.0 - q.y) + max(0.0, 1.0 - q.y * 9.0) * (1.0 - q.x);
      k = rays * 1.2 + pow(f, 4.0) * 1.4;
      core = pow(f, 6.0);
    } else {
      k = pow(f, 2.2);
      core = pow(f, 5.0) * 0.8;
    }
  }
  let c = mix(i.color, vec3<f32>(1.0), clamp(core, 0.0, 1.0) * 0.75);
  return vec4<f32>(c * (k * i.inten * fog_factor_at(i.world)), 1.0);
}
