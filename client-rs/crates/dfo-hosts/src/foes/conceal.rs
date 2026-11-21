//! Enhanced Combat Visuals (src/systems/combatVisuals.js, its numbers in src/systems/concealDraw.js): how a concealed foe
//! or player is drawn. Chameleon a translucent shimmer, a shade a dark silhouette, and a landed blow a short reveal.
//! Off, a concealed foe is not drawn at all (EntityConcealmentBehaviour disables the renderer).
//!
//! Who is concealed is the server's (the foe's effects, a peer's pose bits `cv`); this only says how it looks.

use dfo_render::{ConcealMode, FlatBlend};

pub const BLEND_ALPHA: f64 = 0.22;
pub const BLEND_SHIMMER: f64 = 0.08;
pub const BLEND_HZ: f64 = 1.3;
pub const SHADE_ALPHA: f64 = 0.55;
pub const SHADE_DARK: f64 = 0.12;
pub const REVEAL_SECONDS: f64 = 0.35;
pub const REVEAL_ALPHA: f64 = 0.8;
/// The golden angle: a running count times it spreads a pack's phases round the circle with no random draw.
pub const GOLDEN_ANGLE: f64 = std::f64::consts::PI * 0.7639320225002102;

/// The concealment a body carries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Conceal {
    pub invisible: bool,
    pub blending: bool,
    pub shade: bool,
}

/// The draw the shader takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConcealVisual {
    pub mode: ConcealMode,
    pub alpha: f64,
    /// The clock, wrapped to one turn.
    pub t: f64,
    pub phase: f64,
}

impl ConcealVisual {
    /// The batch's blend for dfo-render.
    pub fn blend(&self) -> FlatBlend {
        FlatBlend::Conceal {
            mode: self.mode,
            opacity: self.alpha as f32,
            seconds: self.t as f32,
            phase: self.phase as f32,
        }
    }
}

/// How a body is drawn this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Draw {
    Plain,
    Hidden,
    Conceal(ConcealVisual),
}

/// `combatVisualsOn`: the Enhanced skin, the pref, and no `?combatvisuals=off`.
pub fn combat_visuals_on(enhanced: bool, pref: bool, url_off: bool) -> bool {
    !url_off && enhanced && pref
}

/// `concealVisual`: a concealed body's look at `t` seconds, with its last landed hit at `hit_at` - or none (hidden).
pub fn conceal_visual(c: Conceal, t: f64, hit_at: f64, phase: f64) -> Option<ConcealVisual> {
    if !c.invisible && !c.blending && !c.shade {
        return None;
    }
    let tz = t % (2.0 * std::f64::consts::PI);
    let since = t - hit_at;
    if (0.0..REVEAL_SECONDS).contains(&since) {
        let alpha = REVEAL_ALPHA * (1.0 - since / REVEAL_SECONDS);
        return Some(ConcealVisual { mode: ConcealMode::HitReveal, alpha, t: tz, phase });
    }
    if c.invisible {
        return None;
    }
    if c.blending {
        let alpha = BLEND_ALPHA + BLEND_SHIMMER * (2.0 * std::f64::consts::PI * BLEND_HZ * t + phase).sin();
        return Some(ConcealVisual { mode: ConcealMode::Chameleon, alpha, t: tz, phase });
    }
    Some(ConcealVisual { mode: ConcealMode::Shade, alpha: SHADE_ALPHA, t: tz, phase })
}

/// A foe's own state for the look: its last landed hit and its phase, minted on its first concealed draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoeConceal {
    pub hit_at: f64,
    pub phase: Option<f64>,
}

impl Default for FoeConceal {
    fn default() -> Self {
        Self { hit_at: f64::NEG_INFINITY, phase: None }
    }
}

/// Mints the foes' phases in turn (`foePhase`'s running count).
#[derive(Clone, Copy, Debug, Default)]
pub struct PhaseCount(u64);

impl PhaseCount {
    /// `foePhase`: the foe's phase, minted once.
    pub fn phase(&mut self, foe: &mut FoeConceal) -> f64 {
        *foe.phase.get_or_insert_with(|| {
            let p = (self.0 as f64 * GOLDEN_ANGLE) % (2.0 * std::f64::consts::PI);
            self.0 += 1;
            p
        })
    }
}

/// `foeDraw`: plain, concealed or not at all. `crowd_hidden` is a foe of a player the crowd's count leaves undrawn.
pub fn foe_draw(
    foe: &mut FoeConceal,
    count: &mut PhaseCount,
    concealed: Option<Conceal>,
    crowd_hidden: bool,
    on: bool,
    t: f64,
) -> Draw {
    if crowd_hidden {
        return Draw::Hidden;
    }
    let Some(c) = concealed else { return Draw::Plain };
    if !on {
        return Draw::Hidden;
    }
    let phase = count.phase(foe);
    conceal_visual(c, t, foe.hit_at, phase).map_or(Draw::Hidden, Draw::Conceal)
}

/// `peerPhase`: a peer's phase, its id hashed onto the golden angle.
pub fn peer_phase(id: &str) -> f64 {
    let mut h: i32 = 0;
    for u in id.encode_utf16() {
        h = h.wrapping_mul(31).wrapping_add(u as i32);
    }
    (h as u32 as f64 * GOLDEN_ANGLE) % (2.0 * std::f64::consts::PI)
}

/// `peerDraw`: another player by their pose's `cv` bits (1 invisible, 2 blending, 4 a shade). Invisible is drawn as
/// the blend; all three at once (a staff member inside its event's boss) is not drawn; off, none is drawn.
pub fn peer_draw(bits: u32, on: bool, t: f64, id: &str) -> Draw {
    let b = bits & 7;
    if b == 0 {
        return Draw::Plain;
    }
    if !on || b == 7 {
        return Draw::Hidden;
    }
    let c = Conceal { invisible: false, blending: b & 3 != 0, shade: b & 4 != 0 };
    conceal_visual(c, t, f64::NEG_INFINITY, peer_phase(id)).map_or(Draw::Hidden, Draw::Conceal)
}
