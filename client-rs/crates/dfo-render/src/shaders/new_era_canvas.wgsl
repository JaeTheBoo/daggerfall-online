// The New Era's white canvas (src/ui/newEraCanvas.js), painted as triangles: xy in clip space, a colour each vertex.
struct VsOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) c: vec4<f32>,
};

@vertex
fn vs_main(@location(0) p: vec2<f32>, @location(1) c: vec4<f32>) -> VsOut {
  var o: VsOut;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.c = c;
  return o;
}

@fragment
fn fs_main(i: VsOut) -> @location(0) vec4<f32> {
  return i.c;
}
