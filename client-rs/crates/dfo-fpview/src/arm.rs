//! The Morrowind arm's pace and pose tables, ported from src/combat/fpArm.js: which weapon type the arm's clips
//! play (rule 8), the idle group, a spell's attack group, a clip's completion, a stride's other half, a blow's
//! section rate, and the window of the arm's frame the screen shows. The arm's meshes, skeleton and clips are
//! dfo-mw's (`fp_rig`, `fp_tables`, `anim`); these are the numbers that pace them to the swing machine.

/// MW_WEAPON_TYPE (src/formats/morrowind/mwFirstPerson.js): the reference's weapon types and the port's three.
pub mod mw_type {
    pub const PICK_PROBE: i32 = -4;
    pub const HAND_TO_HAND: i32 = -3;
    pub const SPELL: i32 = -2;
    pub const NONE: i32 = -1;
}

/// animWeaponType: a readied spell is a stance first; a sheathed weapon is no weapon; bare drawn hands fight hand
/// to hand.
pub fn anim_weapon_type(mw_type: i32, sheathed: bool, spell_ready: bool) -> i32 {
    if spell_ready {
        mw_type::SPELL
    } else if sheathed {
        mw_type::NONE
    } else if mw_type == mw_type::NONE {
        mw_type::HAND_TO_HAND
    } else {
        mw_type
    }
}

pub const FP_IDLE_BASE: &str = "idle";
pub const FP_IDLE_SNEAK: &str = "idlesneak";
pub const TORCH_GROUP: &str = "torch";

/// idleBaseFor: the sneak idle while sneaking out of a jump, when the arm's clips have it.
pub fn idle_base_for(sneaking: bool, in_jump: bool, has_group: impl Fn(&str) -> bool) -> &'static str {
    if sneaking && !in_jump && has_group(FP_IDLE_SNEAK) {
        FP_IDLE_SNEAK
    } else {
        FP_IDLE_BASE
    }
}

/// spellAttackType: a spell's range type to its attack group.
pub fn spell_attack_type(range_type: i32) -> &'static str {
    match range_type {
        1 => "touch",
        0 | 3 => "self",
        _ => "target",
    }
}

/// A clip's playhead window (an AnimState's fields the tables read).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClipWindow {
    pub start_time: f64,
    pub stop_time: f64,
    pub time: f64,
    pub playing: bool,
}

/// clipCompletion (AnimState::getCompletion): unclamped; a zero-length clip is done once it stops playing.
pub fn clip_completion(state: Option<&ClipWindow>) -> f64 {
    let Some(s) = state else { return 0.0 };
    let span = s.stop_time - s.start_time;
    if span > 0.0 {
        (s.time - s.start_time) / span
    } else if s.playing {
        0.0
    } else {
        1.0
    }
}

/// A text key: `"<group>: <name>"` at a time.
#[derive(Clone, Debug, PartialEq)]
pub struct TextKey {
    pub text: String,
    pub time: f64,
}

/// strideOppositeTime: `time` half the group's repeating window on (its loop keys inside the clip, else the clip's
/// own start to stop), or None with no window.
pub fn stride_opposite_time(group: &str, state: &ClipWindow, time: f64, keys: &[TextKey]) -> Option<f64> {
    if !time.is_finite() {
        return None;
    }
    let key_in = |name: &str| {
        let want = format!("{group}: {name}");
        keys.iter()
            .find(|k| k.text == want && k.time >= state.start_time && k.time <= state.stop_time)
            .map_or(f64::NAN, |k| k.time)
    };
    let (mut a, mut b) = (key_in("loop start"), key_in("loop stop"));
    if !(b > a) {
        a = state.start_time;
        b = state.stop_time;
    }
    let span = b - a;
    if !(span > 0.0) {
        return None;
    }
    Some(a + ((((time - a + span / 2.0) % span) + span) % span))
}

pub const BLOW_RATE_MAX: f64 = 12.0;
pub const BLOW_RATE_MIN: f64 = 0.1;
pub const BLOW_LEFT_MIN: f64 = 1.0 / 60.0;

pub fn blow_rate(span: f64, left: f64) -> f64 {
    if !(span > 0.0) {
        return 1.0;
    }
    // Math.max and Math.min keep a NaN `left`, where f64's drop it.
    if left.is_nan() {
        return f64::NAN;
    }
    BLOW_RATE_MAX.min(BLOW_RATE_MIN.max(span / left.max(BLOW_LEFT_MIN)))
}

/// The render target's side the arm's frame is drawn into (src/render/renderer.js CHAR_SPRITE_RT_SIZE).
pub const CHAR_SPRITE_RT_SIZE: i64 = 1024;

/// fpFrameWindow's answer: the first column and row of the frame the screen shows, how many, and where they land.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameWindow {
    pub k0: i64,
    pub r0: i64,
    pub nx: i64,
    pub ny: i64,
    pub dst: [f64; 4],
}

/// fpFrameWindow: of a `pw` x `ph` frame laid over `rect` on a `w` x `h` screen, the part the screen shows, at most
/// `cap` pixels a side.
pub fn fp_frame_window(rect: [f64; 4], w: f64, h: f64, pw: f64, ph: f64, cap: i64) -> FrameWindow {
    let (cw, ch) = (rect[2] / pw, rect[3] / ph);
    let k0 = (-rect[0] / cw + 1e-9).floor();
    let r0 = (-rect[1] / ch + 1e-9).floor();
    let nx = (cap as f64).min((((w - rect[0]) / cw) - 1e-9).ceil() - k0);
    let ny = (cap as f64).min((((h - rect[1]) / ch) - 1e-9).ceil() - r0);
    FrameWindow {
        k0: k0 as i64,
        r0: r0 as i64,
        nx: nx as i64,
        ny: ny as i64,
        dst: [rect[0] + k0 * cw, rect[1] + r0 * ch, nx * cw, ny * ch],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blow_late_finishes_at_the_cap_and_no_span_plays_at_one() {
        assert_eq!(blow_rate(1.0, 0.0), BLOW_RATE_MAX);
        assert_eq!(blow_rate(0.0, 1.0), 1.0);
        assert_eq!(blow_rate(1.0, 2.0), 0.5);
    }
}
