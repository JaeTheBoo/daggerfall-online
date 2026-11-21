//! The marks over the heads of the people who do something (src/scenes/npcMarksHost.js, src/render/npcMarkPass.js): a gold
//! "!" over a quest's person, a gold coin over a merchant, a blue gem over a guild's servant. Only bodies standing in
//! the Morrowind lane are marked (a classic sprite's picture is its own mark).
//!
//! What a person is (their click route, their quest, the work pool's offer) is the caller's input: the route is
//! staticNpcRoute's and the quest the quest machine's. This module only orders those answers as the click does, and
//! says where each mark stands, how it bobs and how faded it is.

/// The most marks a frame draws (the people lane's Near cap).
pub const NPC_MARKS_MAX: usize = 12;
/// Half the icon's width and height, metres.
pub const MARK_HALF_M: f64 = 0.16;
/// The narrowest half-width on the screen, as an angle of the eye's view (radians): two pixels a grid cell.
pub const MARK_MIN_RAD: f64 = 0.017;
/// How far the icon rises and falls (metres) and how often (cycles a second).
pub const MARK_BOB_M: f64 = 0.06;
pub const MARK_BOB_HZ: f64 = 1.0;
/// The icon's pixels a side (the fragment stage draws it on this grid; no picture is read).
pub const MARK_GRID: u32 = 16;
/// How far from the eye a mark stands (metres), and the share of that reach over which it fades out.
pub const NPC_MARKS_REACH: f64 = 30.0;
pub const NPC_MARKS_FADE: f64 = 0.2;
/// How far over the body's crown the icon's bottom stands (metres).
pub const MARK_OVER_HEAD_M: f64 = 0.2;
/// The most people a frame considers.
pub const NPC_MARKS_CANDIDATES: usize = 96;
/// The bob's clock period (src/render/duelWall.js DUEL_CLOCK_PERIOD): whole cycles over it, so the wrap never jumps the bob.
const CLOCK_PERIOD: f64 = 120.0;

/// The mark kinds, with the number the shader draws each by (NPC_MARK_KINDS).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkKind {
    Quest = 0,
    Merchant = 1,
    Service = 2,
}

/// What the caller knows of one standing person. Every field is someone else's answer.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MarkAsk {
    /// Not standing (inactive or dead), or the click cannot reach them (no width, a ShowText action's).
    pub unreachable: bool,
    /// They hold an arena office whose press opens its own window.
    pub arena_officer: bool,
    /// A live quest holds them (not ended, broken or set aside).
    pub quest: bool,
    /// The mark their click route earns (staticNpcRoute through routeMark): a merchant's coin, a guild's gem, or none.
    pub route: Option<MarkKind>,
    /// Where the click reaches talk, whether the work pool offers them a quest. Leave it false while the person's
    /// faction (or its row) is unknown: the JS gives such a person no mark.
    pub offers_work: bool,
}

/// markKindOf: a person's mark in the click's own order (an arena office, the quest, the route, then the work offer).
pub fn mark_kind(a: &MarkAsk) -> Option<MarkKind> {
    if a.unreachable {
        return None;
    }
    if a.arena_officer {
        return Some(MarkKind::Service);
    }
    if a.quest {
        return Some(MarkKind::Quest);
    }
    a.route.or(if a.offers_work { Some(MarkKind::Quest) } else { None })
}

fn clock(seconds: f64) -> f64 {
    ((seconds % CLOCK_PERIOD) + CLOCK_PERIOD) % CLOCK_PERIOD
}

/// markBob: the bob's lift (metres) at `seconds` for a mark of phase 0..1; none under reduced motion.
pub fn mark_bob(seconds: f64, phase: f64, still: bool) -> f64 {
    if still {
        return 0.0;
    }
    MARK_BOB_M * (2.0 * std::f64::consts::PI * (MARK_BOB_HZ * clock(seconds) + phase)).sin()
}

/// phaseOf: a stable bob phase 0..1 off a person's lane id, so a room's marks do not rise as one.
pub fn phase_of(id: &str) -> f64 {
    let mut h: i32 = 0;
    for u in id.encode_utf16() {
        h = h.wrapping_mul(31).wrapping_add(u as i32);
    }
    ((h as u32) % 1000) as f64 / 1000.0
}

/// One person offered to the marks this frame, with a mark kind already earned.
#[derive(Clone, Debug, PartialEq)]
pub struct MarkCandidate {
    /// The lane's id (the bob's phase).
    pub id: String,
    pub kind: MarkKind,
    /// Their feet in the scene.
    pub feet: [f64; 3],
    /// The height of the body the lane stands for them; 0 when none stands (no mark).
    pub height: f64,
}

/// One mark to draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NpcMark {
    /// The point the icon stands on (its bottom's middle), the bob in it.
    pub at: [f64; 3],
    pub kind: MarkKind,
    /// 0..1: faded out over the last fifth of the reach.
    pub alpha: f64,
    /// The eye's distance to the crown.
    pub distance: f64,
}

/// The host's draw: the nearest NPC_MARKS_MAX marks within the reach, nearest first. `still` is reduced motion.
pub fn place_marks(people: &[MarkCandidate], eye: [f64; 3], seconds: f64, still: bool) -> Vec<NpcMark> {
    let fade_from = NPC_MARKS_REACH * (1.0 - NPC_MARKS_FADE);
    let mut out: Vec<NpcMark> = Vec::new();
    for p in people.iter().take(NPC_MARKS_CANDIDATES) {
        if p.height.is_nan() || p.height <= 0.0 {
            continue;
        }
        let f = p.feet;
        let d = (f[0] - eye[0]).hypot(f[1] + p.height - eye[1]).hypot(f[2] - eye[2]);
        if d.is_nan() || d > NPC_MARKS_REACH {
            continue;
        }
        let alpha = if d <= fade_from { 1.0 } else { ((NPC_MARKS_REACH - d) / (NPC_MARKS_REACH - fade_from)).max(0.0) };
        let at = [f[0], f[1] + p.height + MARK_OVER_HEAD_M + mark_bob(seconds, phase_of(&p.id), still), f[2]];
        // A later one at the same distance stays behind an earlier one, as the JS's insertion keeps them.
        let slot = out.partition_point(|m| m.distance <= d);
        if slot < NPC_MARKS_MAX {
            out.insert(slot, NpcMark { at, kind: p.kind, alpha, distance: d });
            out.truncate(NPC_MARKS_MAX);
        }
    }
    out
}

/// The icon's half-size as the vertex stage draws it: MARK_HALF_M, or MARK_MIN_RAD of the eye's distance if wider.
pub fn mark_half(at: [f64; 3], eye: [f64; 3]) -> f64 {
    let d = ((eye[0] - at[0]).powi(2) + (eye[1] - at[1]).powi(2) + (eye[2] - at[2]).powi(2)).sqrt();
    MARK_HALF_M.max(d * MARK_MIN_RAD)
}

/// The icon's four corners (bottom-left, bottom-right, top-right, top-left): square to the eye along `right` (the
/// billboards' camRight), standing on `at`.
pub fn mark_quad(at: [f64; 3], right: [f64; 3], eye: [f64; 3]) -> [[f64; 3]; 4] {
    let h = mark_half(at, eye);
    let corner =
        |x: f64, y: f64| [at[0] + right[0] * x * h, at[1] + right[1] * x * h + (y + 1.0) * h, at[2] + right[2] * x * h];
    [corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_click_order_picks_the_mark() {
        let all = MarkAsk { arena_officer: true, quest: true, route: Some(MarkKind::Merchant), ..Default::default() };
        assert_eq!(mark_kind(&all), Some(MarkKind::Service), "an arena office first");
        assert_eq!(mark_kind(&MarkAsk { arena_officer: false, ..all }), Some(MarkKind::Quest));
        let shop = MarkAsk { route: Some(MarkKind::Merchant), offers_work: true, ..Default::default() };
        assert_eq!(mark_kind(&shop), Some(MarkKind::Merchant), "the route before the work offer");
        assert_eq!(mark_kind(&MarkAsk { offers_work: true, ..Default::default() }), Some(MarkKind::Quest));
        assert_eq!(mark_kind(&MarkAsk { unreachable: true, ..all }), None);
        assert_eq!(mark_kind(&MarkAsk::default()), None);
    }

    #[test]
    fn the_bob_and_phase_match_the_js() {
        // node: phaseOf('npc:12') and markBob(3.3, 0.25) / markBob(-1, 0.1).
        assert_eq!(phase_of("npc:12"), 0.578);
        assert_eq!(phase_of("abc"), 0.354);
        assert_eq!(mark_bob(3.3, 0.25, false), -0.018541019662495682);
        assert_eq!(mark_bob(-1.0, 0.1, false), 0.03526711513754404);
        assert_eq!(mark_bob(3.3, 0.25, true), 0.0);
    }

    #[test]
    fn the_nearest_twelve_stand_over_their_heads_and_fade_at_the_edge() {
        let mut people: Vec<MarkCandidate> = (0..20)
            .map(|i| MarkCandidate {
                id: format!("p{i}"),
                kind: MarkKind::Merchant,
                feet: [i as f64 * 1.5, 0.0, 0.0],
                height: 1.8,
            })
            .collect();
        people.push(MarkCandidate { id: "none".into(), kind: MarkKind::Quest, feet: [0.1, 0.0, 0.0], height: 0.0 });
        let m = place_marks(&people, [0.0, 1.8, 0.0], 0.0, true);
        assert_eq!(m.len(), NPC_MARKS_MAX);
        assert!(m.windows(2).all(|w| w[0].distance <= w[1].distance));
        assert_eq!(m[0].at, [0.0, 1.8 + MARK_OVER_HEAD_M, 0.0]);
        let far = place_marks(
            &[MarkCandidate { id: "f".into(), kind: MarkKind::Quest, feet: [27.0, 0.0, 0.0], height: 1.8 }],
            [0.0, 1.8, 0.0],
            0.0,
            true,
        );
        assert!((far[0].alpha - 0.5).abs() < 1e-12, "27 m is half through the last 6 m");
    }

    #[test]
    fn a_far_mark_widens_to_its_screen_floor() {
        assert_eq!(mark_half([0.0; 3], [1.0, 0.0, 0.0]), MARK_HALF_M);
        assert!((mark_half([0.0; 3], [20.0, 0.0, 0.0]) - 0.34).abs() < 1e-12);
        let q = mark_quad([0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        assert_eq!(q[0], [-0.16, 0.0, 0.0]);
        assert_eq!(q[2], [0.16, 0.32, 0.0]);
    }
}
