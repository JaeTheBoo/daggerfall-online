// Windfall's particles (src/render/windfallParticles.js VS/FS): each an instanced quad turned in the screen's plane,
// a tile of its 8 x 8 sheet (or the whole flake), cut out at 0.5 and lit by the flats' light.
struct Wind {
  right: vec4<f32>,  // uRight
  up: vec4<f32>,     // uUp
  light: vec4<f32>,  // uLight
};
@group(1) @binding(0) var<uniform> wind: Wind;
@group(2) @binding(0) var sheet: texture_2d<f32>;
@group(2) @binding(1) var sheet_sampler: sampler;

struct VOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@location(0) corner: vec2<f32>, @location(1) place: vec4<f32>, @location(2) turn: vec2<f32>) -> VOut {
  let c = corner - 0.5;
  let s = sin(turn.x);
  let k = cos(turn.x);
  let r = vec2<f32>(c.x * k - c.y * s, c.x * s + c.y * k) * place.w;
  let world = place.xyz + wind.right.xyz * r.x + wind.up.xyz * r.y;
  var o: VOut;
  if (turn.y < 0.0) {
    o.uv = vec2<f32>(corner.x, 1.0 - corner.y);
  } else {
    // the sheet's tile from the top (Unity's frame 0 is the top left)
    let col = turn.y - 8.0 * floor(turn.y / 8.0);
    let row = floor(turn.y / 8.0);
    o.uv = vec2<f32>((col + corner.x) / 8.0, (row + 1.0 - corner.y) / 8.0);
  }
  o.pos = frame.proj * frame.view * vec4<f32>(world, 1.0);
  return o;
}

@fragment
fn fs_main(v: VOut) -> @location(0) vec4<f32> {
  let t = textureSample(sheet, sheet_sampler, v.uv);
  if (t.a < 0.5) {
    discard;
  }
  return vec4<f32>(t.rgb * wind.light.xyz, 1.0);
}
