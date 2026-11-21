// The 2D layer's one program: src/render/renderer.js's screen quad (_ensureScreenQuadProgram VS + FS).
// Positions arrive already in clip space (the CPU maps window pixels as the JS VS does: x / w * 2 - 1, 1 - y / h * 2).
// Textured quads keep the classic art law: a texel under half alpha is discarded, the rest is opaque RGB times the
// tint. Solid quads are their colour, blended by its alpha (the pipeline blends SrcAlpha, OneMinusSrcAlpha).
// The opt-in soft-alpha arm (uBlendTex, `textured` 2) keeps the texel's alpha times the tint's, for glows and soft
// rims. Left out: the rotation (uRot, only the exterior automap turns its quads).

struct VsIn {
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) textured: f32,
};

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) textured: f32,
};

@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;

@vertex
fn vs_main(v: VsIn) -> VsOut {
    var o: VsOut;
    o.pos = vec4<f32>(v.pos, 0.0, 1.0);
    o.uv = v.uv;
    o.color = v.color;
    o.textured = v.textured;
    return o;
}

@fragment
fn fs_main(v: VsOut) -> @location(0) vec4<f32> {
    // sampled before the branch: textureSample needs uniform control flow
    let t = textureSample(tex, samp, v.uv);
    if (v.textured > 1.5) {
        return vec4<f32>(t.rgb * v.color.rgb, t.a * v.color.a);
    }
    if (v.textured > 0.5) {
        if (t.a < 0.5) {
            discard;
        }
        return vec4<f32>(t.rgb * v.color.rgb, 1.0);
    }
    return v.color;
}
