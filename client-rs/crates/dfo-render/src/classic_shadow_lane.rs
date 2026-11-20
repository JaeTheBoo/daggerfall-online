//! Port of src/render/classicShadowLane.js: Improved Interior Lighting's shadows without Enhanced Lighting's look.
//! The lane is the Enhanced Lighting lane's programs with their look put back to Daggerfall's (no colour decode, a
//! clamp for the tonemap, the classic (1 - d/r)^2 falloff, no highlight, no eye adaptation) and no air pass; what
//! stays is every light's shadow map and the billboards casting.
//!
//! The Rust shaders are WGSL, so the rewrite works on WGSL text: `replace_function` is the JS's brace-matched body
//! swap (it reads only braces, so it serves either language) and CLASSIC_LOOK holds the five overrides as WGSL
//! functions under the `el_` names a WGSL lane will use. No Enhanced Lighting lane is ported yet, so nothing
//! rewrites one; the sync decision and the lane's look values are what a host needs now.

/// The lane's key, as renderer.installedLaneKey reports it.
pub const CLASSIC_SHADOWS_KEY: &str = "classic-shadows";

/// Replaces a function's body, found by its signature, brace-matched. Errs if the signature is missing: a lane
/// shader that changed shape must fail here, not ship with the Enhanced look half undone.
pub fn replace_function(src: &str, signature: &str, body: &str) -> Result<String, String> {
    let at = src.find(signature).ok_or_else(|| format!("classic shadow lane: '{signature}' is not in the shader"))?;
    let open = at + src[at..].find('{').ok_or_else(|| format!("classic shadow lane: '{signature}' has no body"))?;
    let mut depth = 0;
    let mut end = src.len();
    for (i, c) in src[open..].char_indices() {
        if c == '{' {
            depth += 1;
        } else if c == '}' {
            depth -= 1;
            if depth == 0 {
                end = open + i;
                break;
            }
        }
    }
    let rest = src.get(end + 1..).unwrap_or("");
    Ok(format!("{}{{\n  {body}\n}}{rest}", &src[..open]))
}

/// One override: signature, body, and whether a shader may lack it (the far ring has no highlight to lose).
pub struct LookOverride {
    pub signature: &'static str,
    pub body: &'static str,
    pub optional: bool,
}

/// The overrides (the JS's GLSL ones, in WGSL).
pub const CLASSIC_LOOK: [LookOverride; 6] = [
    LookOverride { signature: "fn el_decode(c: vec3<f32>) -> vec3<f32>", body: "return c;", optional: false },
    LookOverride {
        signature: "fn el_encode(c: vec3<f32>) -> vec3<f32>",
        body: "return clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));",
        optional: false,
    },
    LookOverride {
        signature: "fn el_tonemap_rgb(c: vec3<f32>) -> vec3<f32>",
        body: "return clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));",
        optional: false,
    },
    LookOverride {
        signature: "fn el_attenuation(d: f32, range: f32) -> f32",
        body: "let a = clamp(1.0 - d / max(range, 1e-4), 0.0, 1.0); return a * a;",
        optional: false,
    },
    LookOverride { signature: "fn el_adapt() -> f32", body: "return 1.0;", optional: false },
    LookOverride { signature: "fn el_spec_lobe(x: f32) -> f32", body: "return 0.0;", optional: true },
];

/// One lane shader with the classic look.
pub fn classic_look(src: &str) -> Result<String, String> {
    let mut out = src.to_string();
    for o in &CLASSIC_LOOK {
        if o.optional && !out.contains(o.signature) {
            continue;
        }
        out = replace_function(&out, o.signature, o.body)?;
    }
    Ok(out)
}

/// The lane's look values beside its programs: it lights with shadows, no air pass, no in-scatter, no colour
/// decode, and the renderer reports it as no lane (`classic_look`), so the hosts keep their classic colours.
pub struct ClassicShadowLane;

impl ClassicShadowLane {
    pub const KEY: &'static str = CLASSIC_SHADOWS_KEY;
    pub const CLASSIC_LOOK: bool = true;
    pub const SHADOWS: bool = true;
    pub const AIR: bool = false;
    pub const SCATTER: f64 = 0.0;
    pub const EXPOSURE: f64 = 1.0;
    /// The lane's colour decode is the identity.
    pub fn decode3(c: [f32; 3]) -> [f32; 3] {
        c
    }
    pub fn scatter_density() -> f64 {
        0.0
    }
}

/// What a frame's sync asks of the renderer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneSync {
    /// Leave the lanes as they are.
    Keep,
    /// Install the classic shadow lane; exposure 1, air, contact shadows, volumetrics and haze off.
    Install,
    /// Take the lane off (back to no lane).
    Remove,
}

/// syncClassicShadowLane: `installed` the renderer's lane key, `want` this frame should take the mod's shadows.
/// Enhanced Lighting's own lane is never touched. Answers the action and whether the classic lane lights.
pub fn sync_classic_shadow_lane(installed: Option<&str>, want: bool) -> (LaneSync, bool) {
    match installed {
        Some(k) if k != CLASSIC_SHADOWS_KEY => (LaneSync::Keep, false),
        Some(_) if !want => (LaneSync::Remove, false),
        None if want => (LaneSync::Install, true),
        _ => (LaneSync::Keep, want),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sync_leaves_enhanced_lighting_alone() {
        assert_eq!(sync_classic_shadow_lane(Some("enhanced"), true), (LaneSync::Keep, false));
        assert_eq!(sync_classic_shadow_lane(None, true), (LaneSync::Install, true));
        assert_eq!(sync_classic_shadow_lane(Some(CLASSIC_SHADOWS_KEY), true), (LaneSync::Keep, true));
        assert_eq!(sync_classic_shadow_lane(Some(CLASSIC_SHADOWS_KEY), false), (LaneSync::Remove, false));
        assert_eq!(sync_classic_shadow_lane(None, false), (LaneSync::Keep, false));
    }

    #[test]
    fn bodies_swap_brace_matched() {
        let src = "fn el_adapt() -> f32 { if (true) { return 2.0; } return 3.0; }\nfn k() {}";
        let out = replace_function(src, "fn el_adapt() -> f32", "return 1.0;").unwrap();
        assert_eq!(out, "fn el_adapt() -> f32 {\n  return 1.0;\n}\nfn k() {}");
        assert!(classic_look("fn x() {}").is_err());
    }
}
