// The frame's uniforms, shared by every world program (one bind group 0). Each JS program declares its own copies of
// these (renderer.js setFog/_uploadFog and the light uploads are their producers); here they live in one struct.
// Every vec3 rides in a vec4 so the Rust side needs no padding rules.
struct Frame {
  proj: mat4x4<f32>,          // uProj: perspective, mirrored in x (mat4.js mirrorProjectionX), depth mapped to 0..1
  view: mat4x4<f32>,          // uView
  cam_pos: vec4<f32>,         // uCamPos
  light_dir: vec4<f32>,       // uLightDir, w = uSunScale
  sun_color: vec4<f32>,       // uSunColor
  moon_dir: vec4<f32>,        // uMoonDir, w = uMoonScale
  moon_color: vec4<f32>,      // uMoonColor
  ambient: vec4<f32>,         // uAmbient, w = uTrilight
  ambient_sky: vec4<f32>,     // uAmbientSky
  ambient_ground: vec4<f32>,  // uAmbientGround
  fog_color: vec4<f32>,       // uFogColor, w = uFogDensity
  fog: vec4<f32>,             // x = uFogMode (0 off, 1 linear, 2 exp, 3 exp2), yz = uFogRange (start, end)
  indirect: vec4<f32>,        // uIndirect: xyz player pos, w range (0 = off)
  indirect_color: vec4<f32>,  // uIndirectColor
  bb_tint: vec4<f32>,         // BB_FS uTint: ambient (+ the moon's half)
  bb_sun: vec4<f32>,          // BB_FS uBBSun
  bb_right: vec4<f32>,        // BB_VS uRight
  bb_up: vec4<f32>,           // BB_VS uUp
  counts: vec4<f32>,          // x = uPointCount, yzw = uEmissionColor (the window style)
  points: array<vec4<f32>, 16>,       // uPointLights: xyz scene-space, w range
  point_colors: array<vec4<f32>, 16>, // uPointColors: colour x intensity
  jungle_haze: array<vec4<f32>, 2>,   // uJungleHaze (hazeGlsl.js): [1].x 0 is no haze
};
@group(0) @binding(0) var<uniform> frame: Frame;
