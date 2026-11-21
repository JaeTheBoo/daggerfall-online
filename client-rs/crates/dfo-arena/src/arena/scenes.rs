//! The rule parts of the arena's scenes and screens: the gate's reach and the recruiters online
//! (`src/scenes/arena/arenaGate.js`), the online lane's waits and wire kinds (`src/scenes/arena/arenaOnline.js`), the
//! bout scene's measures (`src/scenes/arena/arenaBouts.js`), the HUD's model (`src/ui/arena/arenaHud.js`) and the session
//! button's key (`src/ui/arena/arenaSessionButton.js`). The scene drivers, sockets and drawing are the host's.

use super::bout::{bout_time_left, fighter_share, Bout, BoutFighter, YIELD_SHARE};
use super::crowd::{darling_of, mood_band, villain_of, Crowd};
use super::js::{number, round, string_of, truthy};
use super::text::{self, hud, online as o, recruiter as r, teams as t};
use super::{Choice, ChoiceOption};
use dfo_motor::jsmath;
use serde::Serialize;
use serde_json::{Map, Value};

/// `AT_GATE_M`: how near the Herald the window's Watch, Fight and Wager may be pressed, metres.
pub const AT_GATE_M: f64 = 60.0;
/// `nearArenaGate(feet, herald)`: whether feet stand within [`AT_GATE_M`] of the Herald (`None` herald: no gate).
pub fn near_arena_gate(feet: Option<[f64; 3]>, herald: Option<[f64; 3]>) -> bool {
    match (feet, herald) {
        (Some(f), Some(h)) => jsmath::hypot2(f[0] - h[0], f[2] - h[2]) <= AT_GATE_M,
        _ => false,
    }
}
/// `RECRUITER_BANNER`: the banner a recruiter's office keeps.
pub fn recruiter_banner(role: &str) -> Option<&'static str> {
    match role {
        "redRecruiter" => Some("red"),
        "blueRecruiter" => Some("blue"),
        _ => None,
    }
}

fn get<'a>(v: Option<&'a Value>, k: &str) -> Option<&'a Value> {
    v.and_then(|v| v.get(k))
}
/// JS's `${v}` of a field that may be missing.
fn tpl(v: Option<&Value>) -> String {
    v.map_or_else(|| "undefined".into(), string_of)
}
/// JS's `v ?? d` over a JSON field, as a number.
fn or_num(v: Option<&Value>, d: f64) -> f64 {
    match v {
        None | Some(Value::Null) => d,
        v => number(v),
    }
}

/// `recruiterChoiceOnline({ banner, board, guest, window, wait })`: a banner's recruiter over the account's membership
/// (`board.me`) and the realm's season and standing; `board` `None` the roll not yet in (`wait` the line said).
pub fn recruiter_choice_online(
    banner: &str,
    board: Option<&Value>,
    guest: bool,
    window: bool,
    wait: Option<&str>,
) -> Choice {
    let other = if banner == "red" { "blue" } else { "red" };
    let mut lines: Vec<String> = r::greet(banner).iter().map(|s| s.to_string()).collect();
    lines.push(String::new());
    let the = |b: &str| t::the(b).unwrap_or("undefined");
    let mut why: Option<&str> = None;
    match board.filter(|b| truthy(Some(b))) {
        None => {
            lines.push(wait.unwrap_or(o::ROLL_WAIT).into());
            why = Some("wait");
        }
        Some(board) => {
            let me = board.get("me").filter(|m| !m.is_null());
            let st = get(board.get("team"), "standings").filter(|s| !s.is_null());
            lines.push(format!("Season {}, day {} of 56.", tpl(board.get("season")), tpl(board.get("day"))));
            let (red, blue) = match st {
                Some(st) => (or_num(st.get("red"), 0.0), or_num(st.get("blue"), 0.0)),
                None => (0.0, 0.0),
            };
            lines.push(format!("Red Banner {} - Blue Banner {}", super::js::num_str(red), super::js::num_str(blue)));
            let my_banner = get(me, "banner");
            let left = get(me, "left");
            if my_banner.and_then(Value::as_str) == Some(banner) {
                why = Some("already");
                lines.push(r::yours(the(banner)));
                let pts = or_num(get(me, "points"), 0.0);
                lines.push(format!(
                    "You have {} point{} this season.",
                    super::js::num_str(pts),
                    if pts == 1.0 { "" } else { "s" }
                ));
                if get(board.get("team"), "laurel").and_then(Value::as_str) == Some(banner) {
                    lines.push(t::LAUREL_YOU.into());
                }
            } else if truthy(my_banner) {
                why = Some("other");
                lines.push(r::theirs(&tpl_the(my_banner)));
            } else if truthy(left)
                && left.and_then(Value::as_str) != Some(banner)
                && number(get(me, "leftSeason")) >= number(board.get("season"))
            {
                why = Some("season");
                lines.push(r::wait(the(other)));
            } else if guest {
                why = Some("guest");
                lines.push(o::GUEST_BANNER.into());
            } else {
                lines.push(r::PITCH.into());
                lines.push(r::RULE.into());
            }
        }
    }
    let mut options = Vec::new();
    if why.is_none() {
        options.push(ChoiceOption::new("KeyJ", Some(r::join(the(banner))), "join"));
    }
    if why == Some("already") {
        options.push(ChoiceOption::new("KeyQ", Some(r::quit(the(banner))), "quit"));
    }
    if window {
        options.push(ChoiceOption::new("KeyA", Some(r::WINDOW.into()), "window"));
    }
    options.push(ChoiceOption::new("KeyL", Some(r::LEAVE.into()), "leave"));
    options.push(ChoiceOption::new("Escape", None, "leave"));
    Choice { lines, options }
}
/// `T.the[me.banner]` for a banner field of any JSON value.
fn tpl_the(v: Option<&Value>) -> String {
    v.and_then(Value::as_str).and_then(t::the).unwrap_or("undefined").into()
}

/// `BOARD_STALE_MS`: a board older than this is asked again.
pub const BOARD_STALE_MS: f64 = 20_000.0;
/// `HALL_IDLE_MS`.
pub const HALL_IDLE_MS: f64 = 60_000.0;
/// `BOUT_ARRIVE_MS`.
pub const BOUT_ARRIVE_MS: f64 = 60_000.0;
/// `LIVE_ASK_MS`.
pub const LIVE_ASK_MS: f64 = 8000.0;
/// `CLIMB_WAIT_MS`.
pub const CLIMB_WAIT_MS: f64 = 15_000.0;
/// `OWED_KEEP_MS`.
pub const OWED_KEEP_MS: f64 = 600_000.0;
/// `EX_WAIT_MS`.
pub const EX_WAIT_MS: f64 = 20_000.0;
/// `EX_RETRY_MS`.
pub const EX_RETRY_MS: f64 = 30_000.0;

/// `newBoutId(rand)`: a bout id, 16 hex, from eight random bytes the caller draws.
pub fn new_bout_id(bytes: [u8; 8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
/// `hitKindOf(kind)`: a blow's kind on the wire (`src/net/arena/arenaLaw.js` ARENA_HIT: Melee 0, Shaft 1, Spell 2).
pub fn hit_kind_of(kind: &str) -> i64 {
    match kind {
        "arrow" => 1,
        "spell" => 2,
        _ => 0,
    }
}

/// `CRIT_SHARE`.
pub const CRIT_SHARE: f64 = 0.15;
/// `RESOLUTION_MS`.
pub const RESOLUTION_MS: f64 = 400.0;
/// `MARK_ARRIVE_M`.
pub const MARK_ARRIVE_M: f64 = 0.6;
/// `WALK_PACE`.
pub const WALK_PACE: f64 = 0.7;
/// `CROWD_SCALE`: a crowd sprite's scale by archive (185: -128).
pub const CROWD_SCALE: [(i64, i64); 1] = [(185, -128)];
/// `YOU`: the player's fighter id.
pub const YOU: &str = "you";
/// `LEAVE_AFTER_MS`.
pub const LEAVE_AFTER_MS: f64 = 2500.0;
/// `CROWD_STAYS_MS`.
pub const CROWD_STAYS_MS: f64 = 25_000.0;
/// `NEAR_M`.
pub const NEAR_M: f64 = 40.0;
/// `FAR_M`.
pub const FAR_M: f64 = 140.0;
/// `BARK_SHOWN_MS`.
pub const BARK_SHOWN_MS: f64 = 2400.0;
/// `THROW_MS`.
pub const THROW_MS: f64 = 900.0;
/// `CITY_SNAP_M`.
pub const CITY_SNAP_M: f64 = 3.0;
/// `CHEER_SLACK_MS`.
pub const CHEER_SLACK_MS: f64 = 250.0;
/// `CHEER_GAP_MS`: `src/net/arena/arenaLaw.js` ARENA_CHEER_MS (1500) and the slack.
pub const CHEER_GAP_MS: f64 = 1500.0 + CHEER_SLACK_MS;

/// `ARENA_HUD_WIDTH`.
pub const ARENA_HUD_WIDTH: f64 = 560.0;
/// `HUD_ROWS_MAX`.
pub const HUD_ROWS_MAX: usize = 3;
/// `STANDS_KEYS`: Cheer and Boo by key code.
pub fn stands_key(code: &str) -> Option<i64> {
    match code {
        "Equal" => Some(1),
        "Minus" => Some(-1),
        _ => None,
    }
}
/// `ARENA_SESSION_KEY`.
pub const ARENA_SESSION_KEY: &str = "Slash";
/// `ARENA_SESSION_LABEL`.
pub const ARENA_SESSION_LABEL: &str = "Arena";
/// `ARENA_SESSION_KEY_TEXT`.
pub const ARENA_SESSION_KEY_TEXT: &str = "/";

/// A fighter's row on the HUD.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HudRow {
    /// The fighter id.
    pub id: String,
    /// The name.
    pub name: String,
    /// The health share, to a thousandth.
    pub frac: f64,
    /// The word for how it went out, or empty.
    pub out: &'static str,
    /// Whether it is mine.
    pub you: bool,
    /// Darling, Villain or empty.
    pub tag: &'static str,
    /// `you`/`them` when I fight, `a`/`b` when I watch.
    pub banner: &'static str,
    /// `red`, `blue` or empty.
    pub team: String,
}
/// The crowd's meter.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HudCrowd {
    /// The mood's place on the meter, to a thousandth.
    pub frac: f64,
    /// The mood's band.
    pub band: &'static str,
    /// The band's word.
    pub word: &'static str,
}
/// The stands' presses while I watch.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HudStands {
    /// Cheer's word.
    pub cheer: &'static str,
    /// Boo's word.
    pub boo: &'static str,
    /// Cheer's key.
    pub cheer_key: &'static str,
    /// Boo's key.
    pub boo_key: &'static str,
    /// Whether the allowance lets one now.
    pub ready: bool,
}
/// `arenaHudModel`'s answer.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HudModel {
    /// The bout's phase.
    pub phase: &'static str,
    /// My side's rows (or the first fighter's).
    pub left: Vec<HudRow>,
    /// The other rows.
    pub right: Vec<HudRow>,
    /// The timer's words.
    pub timer: String,
    /// `vs`, or `each alone` for a grand melee.
    pub vs: &'static str,
    /// The meter, `None` with no crowd.
    pub crowd: Option<HudCrowd>,
    /// My fatigue's share, when I fight.
    pub stamina: Option<f64>,
    /// The yield hint, or empty.
    pub hint: &'static str,
    /// The crowd's last shout.
    pub bark: String,
    /// The stands' presses.
    pub stands: Option<HudStands>,
}
/// `arenaHudModel`'s options.
#[derive(Clone, Debug, Default)]
pub struct HudIn<'a> {
    /// My fighter's id when I fight.
    pub you: Option<&'a str>,
    /// My fatigue's share.
    pub stamina: Option<f64>,
    /// The crowd's last shout.
    pub bark: &'a str,
    /// No crowd (the training pit).
    pub quiet: bool,
    /// Each fighter's banner by id.
    pub teams: Option<&'a Map<String, Value>>,
    /// `Some(ready)` while I watch a relay's bout from the stands.
    pub stands: Option<bool>,
}
/// `arenaHudModel(bout, crowd, now, o)`: what the HUD says, or `None` (no bout, or one done).
pub fn arena_hud_model(bout: Option<&Bout>, crowd: Option<&Crowd>, now: f64, o: &HudIn) -> Option<HudModel> {
    let bout = bout.filter(|b| b.phase != "done")?;
    let first = bout.fighters.first()?;
    let mine = o.you.and_then(|y| bout.fighters.iter().find(|f| f.id == y));
    let left_side = mine.map_or(first.side, |m| m.side);
    let darling = crowd.and_then(darling_of);
    let villain = crowd.and_then(villain_of);
    let row = |f: &BoutFighter| HudRow {
        id: f.id.clone(),
        name: f.name.clone(),
        frac: round(fighter_share(f) * 1000.0) / 1000.0,
        out: f.out.and_then(hud::out).unwrap_or(""),
        you: mine.is_some_and(|m| m.id == f.id),
        tag: if darling.as_deref() == Some(&f.id) {
            hud::DARLING
        } else if villain.as_deref() == Some(&f.id) {
            hud::VILLAIN
        } else {
            ""
        },
        banner: match (f.side == left_side, mine.is_some()) {
            (true, true) => "you",
            (true, false) => "a",
            (false, true) => "them",
            (false, false) => "b",
        },
        team: match o.teams.and_then(|t| t.get(&f.id)).and_then(Value::as_str) {
            Some(b @ ("red" | "blue")) => b.into(),
            _ => String::new(),
        },
    };
    let mut sides: Vec<i64> = bout.fighters.iter().map(|f| f.side).collect();
    sides.sort_unstable();
    sides.dedup();
    let melee = bout.fighters.len() > 2 && sides.len() == bout.fighters.len();
    let left = bout.fighters.iter().filter(|f| f.side == left_side).take(HUD_ROWS_MAX).map(row).collect();
    let right = bout.fighters.iter().filter(|f| f.side != left_side).take(HUD_ROWS_MAX).map(row).collect();
    let secs = (bout_time_left(bout, now) / 1000.0).ceil();
    let mood = jsmath::max(-1.0, jsmath::min(1.0, crowd.map_or(0.0, |c| c.mood)));
    let band = mood_band(mood);
    let live = bout.phase == "fight";
    let secs = jsmath::max(0.0, secs);
    Some(HudModel {
        phase: bout.phase,
        left,
        right,
        timer: hud::time_left(if secs.is_finite() { secs as i64 } else { 0 }),
        vs: if melee { hud::EACH_ALONE } else { hud::VS },
        crowd: if o.quiet {
            None
        } else {
            Some(HudCrowd { frac: round((mood + 1.0) / 2.0 * 1000.0) / 1000.0, band, word: text::mood(band) })
        },
        stamina: match (mine, o.stamina) {
            (Some(_), Some(s)) if s.is_finite() => Some(round(s.clamp(0.0, 1.0) * 1000.0) / 1000.0),
            _ => None,
        },
        hint: match mine {
            Some(m) if live && m.out.is_none() && fighter_share(m) <= YIELD_SHARE => hud::YIELD_HINT,
            _ => "",
        },
        bark: o.bark.into(),
        stands: match o.stands {
            Some(ready) if mine.is_none() && !o.quiet => {
                Some(HudStands { cheer: o::CHEER, boo: o::BOO, cheer_key: o::CHEER_KEY, boo_key: o::BOO_KEY, ready })
            }
            _ => None,
        },
    })
}
