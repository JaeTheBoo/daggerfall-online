//! Port of src/render/meshAlpha.js: a mesh seen through (the POI editor's materials). [`MESH_ALPHA_WGSL`] is the
//! mesh programs' alpha (0 the opaque world, alpha 1 written; above 0 a translucent draw, the texel's alpha times it),
//! and a texture's own sampling: its wrap per axis and its filter ([`sampler_desc`]), keyed apart ([`sampler_key`]).
// shortcut: the world program (world.wgsl) has no mesh alpha uniform and no translucent mesh draw yet, so nothing
// includes the chunk; add `mesh_alpha` to its draw block with the POI host's translucent draw.

/// meshAlphaOf, for a program that declares `mesh_alpha` (uMeshAlpha).
pub const MESH_ALPHA_WGSL: &str =
    "fn mesh_alpha_of(a: f32, mesh_alpha: f32) -> f32 { return select(1.0, a * mesh_alpha, mesh_alpha > 0.0); }\n";

/// SAMPLER_WRAPS and SAMPLER_FILTERS (poiLaw.js POI_WRAP, POI_FILTER).
pub const SAMPLER_WRAPS: [&str; 3] = ["repeat", "clamp", "mirror"];
pub const SAMPLER_FILTERS: [&str; 2] = ["nearest", "linear"];

/// A texture's asked-for sampling (any word unknown is the world's default: repeat, nearest).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SamplerAsk<'a> {
    pub wrap_s: Option<&'a str>,
    pub wrap_t: Option<&'a str>,
    pub filter: Option<&'a str>,
}

fn wrap_of(w: Option<&str>) -> wgpu::AddressMode {
    match w {
        Some("clamp") => wgpu::AddressMode::ClampToEdge,
        Some("mirror") => wgpu::AddressMode::MirrorRepeat,
        _ => wgpu::AddressMode::Repeat,
    }
}

/// samplerParams: the sampler's wrap per axis and filter, its mips the min filter's (nearest's mips nearest, the
/// world's own; linear's trilinear).
pub fn sampler_desc(s: &SamplerAsk, mips: bool) -> wgpu::SamplerDescriptor<'static> {
    let f = if s.filter == Some("linear") { wgpu::FilterMode::Linear } else { wgpu::FilterMode::Nearest };
    wgpu::SamplerDescriptor {
        address_mode_u: wrap_of(s.wrap_s),
        address_mode_v: wrap_of(s.wrap_t),
        mag_filter: f,
        min_filter: f,
        mipmap_filter: if mips {
            if f == wgpu::FilterMode::Linear {
                wgpu::MipmapFilterMode::Linear
            } else {
                wgpu::MipmapFilterMode::Nearest
            }
        } else {
            wgpu::MipmapFilterMode::Nearest
        },
        lod_max_clamp: if mips { 32.0 } else { 0.0 },
        ..Default::default()
    }
}

/// samplerKey: a sampler's suffix on a texture's cache key, `#s:<wrapS>,<wrapT>,<filter>`.
pub fn sampler_key(s: &SamplerAsk) -> String {
    let pick = |v: Option<&str>, of: &[&str], d: &str| v.filter(|w| of.contains(w)).unwrap_or(d).to_string();
    format!(
        "#s:{},{},{}",
        pick(s.wrap_s, &SAMPLER_WRAPS, "repeat"),
        pick(s.wrap_t, &SAMPLER_WRAPS, "repeat"),
        pick(s.filter, &SAMPLER_FILTERS, "nearest")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_and_samplers_match_js() {
        // node: samplerKey({ wrapS: 'mirror', filter: 'linear' }), samplerKey({ wrapT: 'bogus' }), samplerKey()
        let a = SamplerAsk { wrap_s: Some("mirror"), wrap_t: None, filter: Some("linear") };
        assert_eq!(sampler_key(&a), "#s:mirror,repeat,linear");
        assert_eq!(
            sampler_key(&SamplerAsk { wrap_t: Some("bogus"), ..Default::default() }),
            "#s:repeat,repeat,nearest"
        );
        assert_eq!(sampler_key(&SamplerAsk::default()), "#s:repeat,repeat,nearest");
        let d = sampler_desc(&a, true);
        assert_eq!((d.address_mode_u, d.address_mode_v), (wgpu::AddressMode::MirrorRepeat, wgpu::AddressMode::Repeat));
        assert_eq!((d.mag_filter, d.mipmap_filter), (wgpu::FilterMode::Linear, wgpu::MipmapFilterMode::Linear));
        let n = sampler_desc(&SamplerAsk { wrap_s: Some("clamp"), ..Default::default() }, false);
        assert_eq!(
            (n.address_mode_u, n.min_filter, n.lod_max_clamp),
            (wgpu::AddressMode::ClampToEdge, wgpu::FilterMode::Nearest, 0.0)
        );
        assert!(MESH_ALPHA_WGSL.contains("select(1.0, a * mesh_alpha, mesh_alpha > 0.0)"));
    }
}
