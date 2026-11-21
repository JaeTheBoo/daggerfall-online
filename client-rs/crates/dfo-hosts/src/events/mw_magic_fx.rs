//! Morrowind spell effects when its data is attached (src/scenes/mwMagicFx.js): where each visual stands. A cast at the
//! caster's feet (a creature's sized off its body), a bolt along its flight and spinning, a hit at the struck one's
//! feet, an area at twice Daggerfall's radius. Every placement is in the Morrowind world; [`MW_TO_PASS`] carries it
//! into the world pass. dfo-mw's `vfx` runs each effect's streams; the app keeps the live list (see the report's
//! dfo-app wiring) and drops an effect whose clock ran out, whose handle ended or whose placement went away.

use dfo_mw::fp_tables::MW_UNITS_PER_METER;
use dfo_mw::spellfx::{actor_fx_transform, area_visual_scale, bolt_attitude, bolt_spin};

const U: f64 = 1.0 / MW_UNITS_PER_METER;

/// An affine placement: a 3x3 (row-major, as the JS's Float32Array) and a translation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine {
    pub a: [f32; 9],
    pub t: [f64; 3],
}

/// MW_TO_PASS: the Morrowind world into the pass ((x, y, z) to (-u x, u z, -u y), u a metre's units).
pub const MW_TO_PASS: Affine =
    Affine { a: [-U as f32, 0.0, 0.0, 0.0, 0.0, U as f32, 0.0, -U as f32, 0.0], t: [0.0; 3] };

/// passToMw: a pass point in the Morrowind world.
pub fn pass_to_mw(p: [f64; 3]) -> [f64; 3] {
    [-p[0] / U, -p[2] / U, p[1] / U]
}
/// passDirToMw: a pass direction in the Morrowind world (unscaled).
pub fn pass_dir_to_mw(d: [f64; 3]) -> [f64; 3] {
    [-d[0], -d[2], d[1]]
}

fn translate(t: [f64; 3], k: f32) -> Affine {
    Affine { a: [k, 0.0, 0.0, 0.0, k, 0.0, 0.0, 0.0, k], t }
}
fn mul3(a: &[f32; 9], b: &[f32; 9]) -> [f32; 9] {
    let mut o = [0f32; 9];
    for r in 0..3 {
        for c in 0..3 {
            o[r * 3 + c] = a[r * 3] * b[c] + a[r * 3 + 1] * b[3 + c] + a[r * 3 + 2] * b[6 + c];
        }
    }
    o
}

/// An actor's body for its effect's size: height and radius (m). None for a person.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub height: f64,
    pub radius: f64,
}

/// atActor's placement: an actor's effect at its `feet` (a pass point), a creature's sized off its body.
pub fn actor_place(feet: [f64; 3], body: Option<Body>) -> Affine {
    let p = pass_to_mw(feet);
    match body {
        None => translate(p, 1.0),
        Some(b) => {
            let fx = actor_fx_transform(b.height, b.radius, MW_UNITS_PER_METER);
            translate([p[0], p[1], p[2] + fx.offset], fx.scale as f32)
        }
    }
}

/// A bolt's placement: along `dir` at `pos` (pass space), spun on the effects' clock (s).
pub fn bolt_place(pos: [f64; 3], dir: [f64; 3], clock: f64) -> Affine {
    Affine { a: mul3(&bolt_attitude(pass_dir_to_mw(dir)), &bolt_spin(clock)), t: pass_to_mw(pos) }
}

/// An area's placement: at `at` (pass space), the visual at twice Daggerfall's `radius` (m).
pub fn area_place(at: [f64; 3], radius: f64) -> Affine {
    translate(pass_to_mw(at), area_visual_scale(radius, MW_UNITS_PER_METER) as f32)
}

/// The renderer's eye for the effects' billboards: its position and the view matrix's look and up (column-major).
pub fn eye_of(view: &[f64; 16], cam: [f64; 3]) -> ([f64; 3], [f64; 3], [f64; 3]) {
    (cam, [-view[2], -view[6], -view[10]], [view[1], view[5], view[9]])
}

#[cfg(test)]
mod tests {
    use super::*;

    // Pinned from a Node run of src/scenes/mwMagicFx.js and src/formats/morrowind/mwSpellFx.js.
    #[test]
    fn placements_match_the_js() {
        let p = pass_to_mw([1.0, 2.0, 3.0]);
        assert!((p[0] + 69.99125109).abs() < 1e-9 && (p[1] + 209.97375327000003).abs() < 1e-9);
        assert!((p[2] - 139.98250218).abs() < 1e-9);
        assert_eq!(pass_dir_to_mw([0.6, 0.0, -0.8]), [-0.6, 0.8, 0.0]);
        assert_eq!(MW_TO_PASS.a[0], -0.014_287_5_f32);
        let a = actor_place([0.0; 3], Some(Body { height: 5.0, radius: 1.2 }));
        assert!((a.a[0] - 2.734_033).abs() < 1e-6 && a.t == [0.0; 3]);
        assert!((area_place([0.0; 3], 4.0).a[4] - 26.246_72).abs() < 1e-4);
        assert_eq!(actor_place([0.0; 3], None).a[8], 1.0);
        let b = bolt_place([0.0; 3], [0.0, 0.0, -1.0], 0.0);
        assert!(b.a.iter().all(|v| v.is_finite()));
    }
}
