// The film's last pass (introShaders.js POST_FRAGMENT): the scene, its bloom off its own mips, the sun's rays, a grade
// and a grain. `fs_down` is the mip chain's step (WebGL's generateMipmap) and the page's scale-down of the canvas.
// GL's texture and fragment y run up the screen, WebGPU's down: `gl` turns a WebGPU uv into GL's and back.

struct Post {
    res: vec4<f32>,      // res.xy, sun_uv.xy (GL's)
    sun: vec4<f32>,      // sun_vis, flare, time, warm
    ray_col: vec4<f32>,
};

@group(0) @binding(0) var<uniform> u: Post;
@group(0) @binding(1) var scene: texture_2d<f32>;
@group(0) @binding(2) var lin: sampler;

@vertex
fn vs_full(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

fn gl(uv: vec2<f32>) -> vec2<f32> { return vec2<f32>(uv.x, 1.0 - uv.y); }
fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.5453); }

@fragment
fn fs_post(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let res = u.res.xy;
    let uv = gl(frag.xy / res);
    var c = textureSampleLevel(scene, lin, gl(uv), 0.0).rgb;
    let b = textureSampleLevel(scene, lin, gl(uv), 2.0).rgb * 0.45 + textureSampleLevel(scene, lin, gl(uv), 4.0).rgb * 0.35
        + textureSampleLevel(scene, lin, gl(uv), 6.0).rgb * 0.3;
    c = c + max(b - 0.6, vec3<f32>(0.0)) * 0.85;
    let sun_uv = u.res.zw;
    let vis = u.sun.x;
    if (vis > 0.001) {
        let asp = vec2<f32>(res.x / res.y, 1.0);
        let d = (sun_uv - uv) / 40.0;
        var p = uv;
        var acc = 0.0;
        var wgt = 1.0;
        for (var i = 0; i < 40; i = i + 1) {
            p = p + d;
            let s = textureSampleLevel(scene, lin, gl(p), 0.0);
            acc = acc + s.a * max(dot(s.rgb, vec3<f32>(0.3, 0.5, 0.2)) - 0.35, 0.0) * wgt;
            wgt = wgt * 0.96;
        }
        let fall = 1.0 - smoothstep(0.0, 1.3, length((uv - sun_uv) * asp));
        c = c + u.ray_col.xyz * acc / 40.0 * vis * 2.2 * fall;
        c = c + u.ray_col.xyz * u.sun.y * exp(-length((uv - sun_uv) * asp) * 3.5) * 0.6;
    }
    c = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
    let l = dot(c, vec3<f32>(0.3, 0.55, 0.15));
    c = mix(c, c * c * (3.0 - 2.0 * c), 0.35);
    c = c * mix(vec3<f32>(0.94, 1.0, 1.05), vec3<f32>(1.05, 1.0, 0.92), smoothstep(0.15, 0.7, l));
    c = mix(c, vec3<f32>(l) * vec3<f32>(1.08, 0.98, 0.82), u.sun.w * 0.28);
    c = mix(vec3<f32>(0.012, 0.016, 0.022), c, 0.985);
    c = c + (hash(uv * res + fract(u.sun.z) * 61.0) - 0.5) * 0.022;
    return vec4<f32>(c, 1.0);
}

@fragment
fn fs_down(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    return textureSampleLevel(scene, lin, frag.xy / u.res.xy, 0.0);
}
