// Port of src/render/eliteGates/egSkyPass.js EG_SKY_VS + EG_SKY_FS: THE FETCH over the painted map - one triangle at the
// far plane, drawn only where nothing nearer has. Each pixel: the ray snapped to a world-fixed cell of Daggerfall's own
// sky pixel on the ring grid (render/orderedDither.js ringSnap), one tap of the map at the cell's centre, the frame's
// fog mixed over the realm's light by the share the map holds, the whole through the pixel law in its square root.
struct Fetch {
  a: vec4<f32>,   // x = uLift, y = uSteps
  fog: vec4<f32>, // uFog: the frame's own fog colour, the haze over the realm
};
@group(1) @binding(0) var sky_map: texture_2d<f32>;
@group(1) @binding(1) var<uniform> fetch: Fetch;

const MAP: f32 = 512.0;
const CELL: f32 = 0.00613592;   // SKY_ANGLE_PER_PIXEL: pi / 512

struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) ray: vec3<f32>,
};

@vertex
fn vs_main(@location(0) a_pos: vec2<f32>) -> VsOut {
  var o: VsOut;
  let v = frame.view;
  let p = frame.proj;
  let right = vec3<f32>(v[0].x, v[1].x, v[2].x);
  let up = vec3<f32>(v[0].y, v[1].y, v[2].y);
  let fwd = -vec3<f32>(v[0].z, v[1].z, v[2].z);
  o.ray = right * ((a_pos.x + p[2].x) / p[0].x) + up * ((a_pos.y + p[2].y) / p[1].y) + fwd;
  o.pos = vec4<f32>(a_pos, 1.0, 1.0);
  return o;
}

fn oct_encode(d: vec3<f32>) -> vec2<f32> {
  let n = d / (abs(d.x) + abs(d.y) + abs(d.z));
  var p = n.xz;
  if (n.y < 0.0) {
    p = (1.0 - abs(n.zx)) * vec2<f32>(select(-1.0, 1.0, n.x >= 0.0), select(-1.0, 1.0, n.z >= 0.0));
  }
  return p * 0.5 + 0.5;
}

struct Snap {
  dir: vec3<f32>,
  cell: vec2<f32>,
};

// ringSnap: rings of constant elevation, each step_rad tall, each holding as many cells as fit at one step_rad wide
// (rounded to a multiple of four, so the dither's tile meets itself across the azimuth's wrap). The cell is continuous:
// floor() is its id.
fn ring_snap(dir: vec3<f32>, step_rad: f32) -> Snap {
  let el = asin(clamp(dir.y, -1.0, 1.0));
  let rings = floor(3.14159265 / step_rad + 0.5);
  let ring = min(floor((el + 1.57079633) / step_rad), rings - 1.0);
  let el_c = (ring + 0.5) * step_rad - 1.57079633;
  let ce = cos(el_c);
  let m = max(4.0, 4.0 * floor(6.28318531 * ce / step_rad * 0.25 + 0.5));
  var az = 0.0;
  if (!(dir.x == 0.0 && dir.z == 0.0)) { az = atan2(dir.x, dir.z); }
  az -= 6.28318531 * floor(az / 6.28318531);
  let g = az * m / 6.28318531;
  let az_c = (floor(g) + 0.5) * 6.28318531 / m;
  var s: Snap;
  s.cell = vec2<f32>(g, ring + fract((el + 1.57079633) / step_rad));
  s.dir = vec3<f32>(sin(az_c) * ce, sin(el_c), cos(az_c) * ce);
  return s;
}

// what the map holds at a direction: the realm's colour (kept in its square root) and the haze's share
fn eg_sky_tap(c: vec3<f32>) -> vec4<f32> {
  let tx = clamp(vec2<i32>(floor(oct_encode(c) * MAP)), vec2<i32>(0), vec2<i32>(i32(MAP) - 1));
  let t = textureLoad(sky_map, tx, 0);
  return vec4<f32>(t.rgb * t.rgb, t.a);
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  let s = ring_snap(normalize(i.ray), CELL);
  let t = eg_sky_tap(s.dir);
  let hazed = mix(t.rgb * fetch.a.x, fetch.fog.rgb, t.a);
  let p = sd_pixel(sqrt(max(hazed, vec3<f32>(0.0))), floor(s.cell), fetch.a.y);
  return vec4<f32>(p * p, 1.0);
}
