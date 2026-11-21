//! The watch's stop and the law's notices (src/scenes/standingHost.js): once a second on the street the watch may
//! halt a known criminal (pay the fine, come quietly, or refuse), and each move of the law's standing is said. Whether
//! a stop is due and what it costs are the law's: the world hands the stop ([`WindowRows::challenge`]), the host
//! stands its box and sends the answer.

use super::feed::WindowRows;
use super::{ask, HostBox, WinFrame, WinOut};

pub const SCREEN: &str = "standing";

/// The watch looks this often, ms.
pub const STANDING_LOOK_MS: f64 = 1000.0;

pub const UNPORTED: &[(&str, &str)] = &[];

// pkg-winrows-smallports
/// src/scenes/cityGuards.js GUARD_NPC_SPAWN_RANGE, GUARD_SEEN_ANGLE.
pub const GUARD_NPC_SPAWN_RANGE: f64 = 77.5;
pub const GUARD_SEEN_ANGLE: f64 = 95.0;

/// A wandering NPC of the pool as the watch's eye reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Watcher {
    pub guard: bool,
    pub pos: [f64; 3],
    pub fwd_yaw: f64,
}

fn angle_deg(v: [f64; 3], fwd: [f64; 3]) -> f64 {
    let l = v[0].hypot(v[2]);
    let l = if l == 0.0 { 1e-9 } else { l };
    let f = fwd[0].hypot(fwd[2]);
    let f = if f == 0.0 { 1e-9 } else { f };
    let cos = (v[0] * fwd[0] + v[2] * fwd[2]) / (l * f);
    cos.clamp(-1.0, 1.0).acos() * 180.0 / std::f64::consts::PI
}

// pkg-winrows-smallports
/// src/scenes/cityGuards.js:guardSeesPlayer: the first guard of the pool within GUARD_NPC_SPAWN_RANGE, facing the player
/// within GUARD_SEEN_ANGLE, whose eye (0.7 up) reaches the player's chest (0.6 up) unblocked (`raycast`, the collider's
/// hit distance, NaN/inf none) and uncovered (`cover`, ai/cover.js coverDistance with sight). Its index, or None.
/// CLIENT-DECIDES: the watch's stop is asked of the world only when a guard sees.
pub fn guard_sees_player(
    feet: [f64; 3],
    pool: &[Watcher],
    raycast: &dyn Fn([f64; 3], [f64; 3], f64) -> f64,
    cover: &dyn Fn([f64; 3], [f64; 3], f64) -> f64,
) -> Option<usize> {
    for (i, p) in pool.iter().enumerate() {
        if !p.guard {
            continue;
        }
        let to = [feet[0] - p.pos[0], feet[1] - p.pos[1], feet[2] - p.pos[2]];
        let dist = (to[0] * to[0] + to[1] * to[1] + to[2] * to[2]).sqrt();
        if dist > GUARD_NPC_SPAWN_RANGE {
            continue;
        }
        if angle_deg(to, [p.fwd_yaw.sin(), 0.0, p.fwd_yaw.cos()]) > GUARD_SEEN_ANGLE {
            continue;
        }
        let eye = [p.pos[0], p.pos[1] + 0.7, p.pos[2]];
        let d = if dist == 0.0 { 1.0 } else { dist };
        let dir = [to[0] / d, (to[1] + 0.6) / d, to[2] / d];
        let hit = raycast(eye, dir, dist);
        if (!hit.is_finite() || hit >= dist - 1e-3)
            && cover(eye, dir, dist).partial_cmp(&(dist - 1e-3)) != Some(std::cmp::Ordering::Less)
        {
            return Some(i);
        }
    }
    None
}

/// A stop the world says (`open(region, clocks)`'s reads).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Challenge {
    pub region: i64,
    pub region_name: String,
    pub banished: bool,
    pub fine: f64,
    pub can_pay: bool,
}

/// What the stop reads of the character in one region (`frame`/`open`'s reads).
pub struct LawRead<'a> {
    pub book: &'a dfo_sysb::sw::standing::Standing,
    pub rep: f64,
    pub condition: Option<dfo_sysb::sw::standing::RegionCondition>,
    pub region: i64,
    pub region_name: String,
    pub own_now: f64,
    pub world_now: f64,
    pub gold: f64,
}

/// `frame`'s `challengeDue` and `open`'s reads (src/systems/standing.js `challengeDue`, `challengeFine`, `isBanished`):
/// the stop a known criminal is due, with its fine; None where none is due. CLIENT-DECIDES: offline only; online the
/// world hands the stop through [`WindowRows::challenge`].
pub fn challenge_of(l: &LawRead) -> Option<Challenge> {
    use dfo_sysb::sw::standing::{challenge_fine, is_banished};
    let region = l.region as f64;
    let mut rc = l.condition;
    if !l.book.challenge_due(l.rep, rc.as_mut(), region, l.own_now, l.world_now, None) {
        return None;
    }
    let banished = is_banished(rc.as_mut(), l.world_now, None);
    let fine = challenge_fine(l.rep, rc.as_mut(), l.world_now, None);
    Some(Challenge { region: l.region, region_name: l.region_name.clone(), banished, fine, can_pay: l.gold >= fine })
}

#[derive(Default)]
pub struct StandingWatch {
    next: f64,
    /// The stop standing, until it is answered.
    pub open: Option<Challenge>,
}

/// The stop's box (`open`): its two lines and its options.
pub fn challenge_box(c: &Challenge) -> HostBox {
    let name = &c.region_name;
    let first = if c.banished {
        format!("Halt! You are banished from {name}.")
    } else {
        format!("Halt! The watch of {name} knows your face.")
    };
    let second = if c.can_pay {
        format!("Pay a fine of {} gold{}, or come with me.", c.fine, if c.banished { " and be gone" } else { "" })
    } else {
        "You will come with me.".into()
    };
    let mut options = Vec::new();
    if c.can_pay {
        options.push(("KeyP".into(), format!("P - pay {} gold", c.fine)));
    }
    options.push(("KeyS".into(), "S - come quietly".into()));
    options.push(("KeyR".into(), "R - refuse".into()));
    HostBox { screen: SCREEN, lines: vec![first, second], options }
}

// shortcut: the legal notice and the paid line wait on the watch's answers in the feed; say them there.
/// `legalNoticeLine`: a move of the law's standing in a region, said.
#[allow(dead_code)]
pub fn legal_notice_line(name: &str, after: i32, delta: i32, cause: &str, crime: Option<&str>) -> String {
    let word = legal_standing_word(after);
    let by = format!("{}{delta}", if delta > 0 { "+" } else { "" });
    match cause {
        "crime" => {
            format!("{}: the law of {name} thinks less of you ({by}). You are {word}.", crime.unwrap_or("A crime"))
        }
        "sentence" => format!("Your debt to {name} is paid ({by}). You are {word}."),
        "acquittal" => format!("The court of {name} clears your name ({by}). You are {word}."),
        "penance" => format!("Your penance is accepted in {name} ({by}). You are {word}."),
        "served" => format!("Time served mends your name in {name} ({by}). You are {word}."),
        "contract" => format!("{name} thanks you for your work ({by}). You are {word}."),
        "raid" => format!("{name} thanks you for its defense ({by}). You are {word}."),
        _ => format!(
            "Your standing with the law of {name} {} ({by}). You are {word}.",
            if delta < 0 { "falls" } else { "rises" }
        ),
    }
}

// shortcut: a private copy of src/systems/legalBands.js:legalStandingWord (dfo-quest's macros keeps its own private);
// share one once a crate exports it.
#[allow(dead_code)]
fn legal_standing_word(rep: i32) -> &'static str {
    match rep {
        r if r > 80 => "revered",
        r if r > 60 => "esteemed",
        r if r > 40 => "honored",
        r if r > 20 => "admired",
        r if r > 10 => "respected",
        r if r > 0 => "dependable",
        0 => "a common citizen",
        r if r < -80 => "hated",
        r if r < -60 => "pond scum",
        r if r < -40 => "a villain",
        r if r < -20 => "a criminal",
        r if r < -10 => "a scoundrel",
        _ => "undependable",
    }
}

impl StandingWatch {
    /// One frame: once a second, on the street with nothing up, a stop the world says opens its box.
    pub fn frame(&mut self, f: &WinFrame, rows: &dyn WindowRows) -> WinOut {
        if f.now_ms < self.next {
            return WinOut::default();
        }
        self.next = f.now_ms + STANDING_LOOK_MS;
        let street = matches!(f.view.place, Some(dfo_intent::Place::Exterior { .. }));
        if self.open.is_some() || !street || f.covered {
            return WinOut::default();
        }
        let Some(c) = rows.challenge() else { return WinOut::default() };
        let b = challenge_box(&c);
        self.open = Some(c);
        WinOut { boxes: vec![b], ..Default::default() }
    }

    /// The box's answer (its key code): the pay, the surrender or the refusal, sent for the law to judge.
    pub fn pick(&mut self, code: &str) -> WinOut {
        let Some(c) = self.open.take() else { return WinOut::default() };
        let verb = match code {
            "KeyP" if c.can_pay => "pay",
            "KeyS" => "surrender",
            "KeyR" => "refuse",
            _ => {
                self.open = Some(c);
                return WinOut::default();
            }
        };
        WinOut { intents: vec![ask(SCREEN, verb, &[&c.region.to_string()])], ..Default::default() }
    }

    /// The fine's paid line.
    #[allow(dead_code)]
    pub fn paid_line(fine: f64) -> String {
        format!("You pay the watch {fine} gold.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stop_offers_the_fine_only_when_it_can_be_paid() {
        let c = Challenge { region: 17, region_name: "Daggerfall".into(), banished: true, fine: 560.0, can_pay: true };
        let b = challenge_box(&c);
        assert_eq!(
            b.lines,
            vec!["Halt! You are banished from Daggerfall.", "Pay a fine of 560 gold and be gone, or come with me."]
        );
        assert_eq!(b.options.len(), 3);
        let poor = challenge_box(&Challenge { can_pay: false, ..c.clone() });
        assert_eq!(poor.lines[1], "You will come with me.");
        assert_eq!(poor.options.len(), 2);
        let mut w = StandingWatch { open: Some(c), ..Default::default() };
        assert_eq!(w.pick("KeyX"), WinOut::default());
        assert_eq!(w.pick("KeyP").intents, vec![ask(SCREEN, "pay", &["17"])]);
        assert!(w.open.is_none());
    }

    #[test]
    fn a_known_criminal_is_stopped_with_the_conspiracy_fine() {
        use dfo_sysb::sw::standing::Standing;
        let book = Standing::default();
        let read = |rep: f64, gold: f64| LawRead {
            book: &book,
            rep,
            condition: None,
            region: 17,
            region_name: "Daggerfall".into(),
            own_now: 1000.0,
            world_now: 1000.0,
            gold,
        };
        // standing.js knownCriminal: rep < -10.
        assert!(challenge_of(&read(-10.0, 0.0)).is_none());
        let c = challenge_of(&read(-50.0, 10_000.0)).unwrap();
        assert!(!c.banished && c.can_pay);
        // court.js Criminal_Conspiracy: 500 - 5 * -50 = 750, to the 40 below: 720.
        assert_eq!(c.fine, 720.0);
        assert!(!challenge_of(&read(-50.0, 0.0)).unwrap().can_pay);
        let mut stopped = Standing::default();
        stopped.note_challenge(17.0, 950.0);
        // CHALLENGE_COOLDOWN_MINUTES 120: a stop at 950 holds until 1070.
        assert!(challenge_of(&LawRead { book: &stopped, ..read(-50.0, 0.0) }).is_none());
    }

    #[test]
    fn the_law_s_moves_are_said_by_cause() {
        assert_eq!(
            legal_notice_line("Wayrest", 5, 3, "raid", None),
            "Wayrest thanks you for its defense (+3). You are dependable."
        );
        assert_eq!(
            legal_notice_line("Wayrest", -15, -5, "crime", Some("Theft")),
            "Theft: the law of Wayrest thinks less of you (-5). You are a scoundrel."
        );
        assert_eq!(
            legal_notice_line("X", 0, -1, "", None),
            "Your standing with the law of X falls (-1). You are a common citizen."
        );
    }

    // pkg-winrows-smallports
    #[test]
    fn a_guard_sees_in_his_cone_and_range_past_no_wall() {
        let none = |_: [f64; 3], _: [f64; 3], _: f64| f64::INFINITY;
        let g = |guard| Watcher { guard, pos: [0.0, 0.0, 0.0], fwd_yaw: 0.0 };
        assert_eq!(guard_sees_player([0.0, 0.0, 10.0], &[g(false), g(true)], &none, &none), Some(1));
        assert_eq!(guard_sees_player([10.0, 0.0, 0.0], &[g(true)], &none, &none), Some(0)); // 90 deg <= 95
        assert_eq!(guard_sees_player([0.0, 0.0, -10.0], &[g(true)], &none, &none), None); // behind
        assert_eq!(guard_sees_player([0.0, 0.0, 78.0], &[g(true)], &none, &none), None); // past 77.5
        let wall = |_: [f64; 3], _: [f64; 3], _: f64| 5.0;
        assert_eq!(guard_sees_player([0.0, 0.0, 10.0], &[g(true)], &wall, &none), None);
        assert_eq!(guard_sees_player([0.0, 0.0, 10.0], &[g(true)], &none, &wall), None);
    }
}
