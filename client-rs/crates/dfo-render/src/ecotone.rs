//! Port of src/render/ecotoneGlsl.js: the ground's share of its neighbours' tile sets (biome edges fade into each
//! other), as the WGSL chunk `shaders/ecotone.wgsl`, the twin of src/world/ecotone.js term for term. `eco_weights`
//! answers the shares at a fragment and `ecotone` blends the neighbours' texels by them.
//!
//! Left to the including terrain program: its bind group (the JS binds the sets on GL units ECO_UNITS; here they
//! are three texture bindings, a sampler and the `Eco` uniform from `first_binding` on), and the lane's colour
//! decode named by `decode`. No terrain program is ported yet, so nothing includes it.
use crate::wet::{fill, wgsl_float};

/// The GL units the neighbours' tile sets bind on in the JS.
pub const ECO_UNITS: [u32; 3] = [3, 4, 5];

/// src/world/ecotone.js ECOTONE: the band (m) the neighbour's chance rises across either side of the seam.
pub const ECOTONE_BAND: f64 = 96.0;
/// The seam's wander, two octaves: (lattice cell in tiles, amplitude in m).
pub const ECOTONE_WARP: [(i32, f64); 2] = [(64, 48.0), (8, 16.0)];
/// The patches held against the chance, two octaves: (lattice cell in tiles, weight).
pub const ECOTONE_PATCH: [(i32, f64); 2] = [(8, 0.65), (2, 0.35)];
/// The patch noise's stretch about a half, and how soft a patch's rim is.
pub const ECOTONE_STRETCH: f64 = 2.0;
pub const ECOTONE_EDGE: f64 = 0.06;
/// Tile rows are counted from this map row north of the map, so every lattice index is positive.
pub const ECOTONE_ROW0: i32 = 512;
/// The hash's salts for the seams across x and across z.
pub const ECOTONE_SALT_X: u32 = 101;
pub const ECOTONE_SALT_Z: u32 = 211;
/// Past this many metres from an edge the shares are whole: the band and the seam's widest wander.
pub const ECOTONE_REACH: f64 = ECOTONE_BAND + ECOTONE_WARP[0].1 + ECOTONE_WARP[1].1;

/// The chunk for a program whose texels decode through `decode` ("" for display values), its bindings in
/// `group` from `first_binding`: the three sets, the sampler, the `Eco` uniform.
pub fn ecotone_wgsl(decode: &str, group: u32, first_binding: u32) -> String {
    let f = wgsl_float;
    let e = ECOTONE_EDGE;
    let bindings: Vec<(String, String)> =
        (0..5).map(|i| (format!("ECO_BINDING_{i}"), (first_binding + i).to_string())).collect();
    let mut tokens = vec![
        ("ECO_GROUP", group.to_string()),
        ("DECODE", decode.to_string()),
        ("ROW0", ECOTONE_ROW0.to_string()),
        ("WARP0_AMP", f(ECOTONE_WARP[0].1)),
        ("WARP0_CELL", ECOTONE_WARP[0].0.to_string()),
        ("WARP1_AMP", f(ECOTONE_WARP[1].1)),
        ("WARP1_CELL", ECOTONE_WARP[1].0.to_string()),
        ("BAND2", f(2.0 * ECOTONE_BAND)),
        ("PATCH0_WEIGHT", f(ECOTONE_PATCH[0].1)),
        ("PATCH0_CELL", ECOTONE_PATCH[0].0.to_string()),
        ("PATCH1_WEIGHT", f(ECOTONE_PATCH[1].1)),
        ("PATCH1_CELL", ECOTONE_PATCH[1].0.to_string()),
        ("STRETCH", f(ECOTONE_STRETCH)),
        ("EDGE_NEG", f(-e)),
        ("EDGE_POS", f(e)),
        ("EDGE_SPAN", f(1.0 + 2.0 * e)),
        ("REACH", f(ECOTONE_REACH)),
        ("SALT_X", format!("{ECOTONE_SALT_X}u")),
        ("SALT_Z", format!("{ECOTONE_SALT_Z}u")),
    ];
    tokens.extend(bindings.iter().map(|(k, v)| (k.as_str(), v.clone())));
    fill(include_str!("shaders/ecotone.wgsl"), &mut tokens)
}

/// The `Eco` uniform as the chunk reads it: side, corner, origin (x, z, blend flag, pad).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct EcoUniform {
    pub side: [i32; 4],
    pub corner: [i32; 4],
    pub origin: [i32; 4],
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chunk_is_filled() {
        let s = ecotone_wgsl("", 2, 7);
        assert!(s.contains("@group(2) @binding(11) var<uniform> eco: Eco;"));
        assert!(s.contains("smoothstep(-0.06, 0.06, -0.06 + 1.12 * p - n)"));
        assert!(s.contains("abs(ux) < 160.0"));
        assert!(!s.contains("DECODE") && !s.contains("WARP0"));
    }
}
