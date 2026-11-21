//! One step of an emblem's tracing (src/render/iliacCardFaces.js GLYPHS, as glyphs.rs holds them) and its replay on a
//! canvas.

use crate::gambit_draw::canvas::Ctx;

/// A canvas call a glyph makes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// moveTo
    M(f64, f64),
    /// lineTo
    L(f64, f64),
    /// quadraticCurveTo
    Q(f64, f64, f64, f64),
    /// arc, with the anticlockwise flag where the JS passes one
    A(f64, f64, f64, f64, f64, Option<bool>),
    /// closePath
    Z,
    /// beginPath
    B,
    /// fill(rule): true for evenodd
    F(bool),
    /// stroke
    S,
    Save,
    Restore,
    /// translate
    T(f64, f64),
    /// scale
    Sc(f64, f64),
    /// rotate
    R(f64),
    /// lineWidth =
    W(f64),
    /// globalAlpha =
    Alpha(f64),
}

/// Make the steps' calls on `ctx`.
pub fn play(ctx: &mut Ctx, steps: &[Step]) {
    for s in steps {
        match *s {
            Step::M(x, y) => ctx.move_to(x, y),
            Step::L(x, y) => ctx.line_to(x, y),
            Step::Q(a, b, x, y) => ctx.quad_to(a, b, x, y),
            Step::A(x, y, r, a0, a1, None) => ctx.arc(x, y, r, a0, a1),
            Step::A(x, y, r, a0, a1, Some(ccw)) => ctx.arc_dir(x, y, r, a0, a1, ccw),
            Step::Z => ctx.close_path(),
            Step::B => ctx.begin_path(),
            Step::F(odd) => ctx.fill_rule(if odd { "evenodd" } else { "nonzero" }),
            Step::S => ctx.stroke(),
            Step::Save => ctx.save(),
            Step::Restore => ctx.restore(),
            Step::T(x, y) => ctx.translate(x, y),
            Step::Sc(x, y) => ctx.scale(x, y),
            Step::R(a) => ctx.rotate(a),
            Step::W(w) => ctx.line_width(w),
            Step::Alpha(a) => ctx.global_alpha(a),
        }
    }
}
