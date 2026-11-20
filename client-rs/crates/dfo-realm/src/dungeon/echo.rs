//! Dungeon echoes (`src/systems/dungeon/dungeonEcho.js`): what a lever moved, heard and said which way, the examine's
//! line, and the book of echoes not yet found. Objects are the action system's (loose JSON); a chain is walked by
//! index through `next`.

use super::Aabb;
use dfo_motor::jsmath;
use serde_json::Value;

/// `ECHO_NEAR_M`.
pub const ECHO_NEAR_M: f64 = 3.0;
/// `ECHO_VERT_M`.
pub const ECHO_VERT_M: f64 = 2.5;
/// `ECHO_FLAT_M`.
pub const ECHO_FLAT_M: f64 = 1.5;
/// `ECHO_FIND_M`.
pub const ECHO_FIND_M: f64 = 12.0;
/// `ECHO_MAP_MAX`.
pub const ECHO_MAP_MAX: usize = 8;
/// `ECHO_LOOK_S`.
pub const ECHO_LOOK_S: f64 = 0.25;
/// `ECHO_CHAIN_MAX` (src/world/actionSystem.js PLAY_DEPTH_MAX).
// shortcut: private copy of src/world/actionSystem.js:PLAY_DEPTH_MAX, dedupe at merge.
pub const ECHO_CHAIN_MAX: usize = 32;
/// `ECHO_PREF`.
pub const ECHO_PREF: &str = "dungeonEchoes";

// shortcut: private copy of src/systems/compassWords.js:COMPASS_WORDS, dedupe at merge.
const COMPASS_WORDS: [&str; 8] =
    ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"];

/// src/systems/compassWords.js `sceneCompassWord(dx, dz)`.
pub fn scene_compass_word(dx: f64, dz: f64) -> &'static str {
    let r = crate::js::round(jsmath::atan2(dx, dz) * 180.0 / std::f64::consts::PI / 45.0);
    let i = ((r % 8.0) + 8.0) % 8.0;
    COMPASS_WORDS.get(i as usize).copied().unwrap_or("north")
}

/// `wayWord(dx, dy, dz, who)`: "to the north-east", "above you", "below it, to the west", "close by".
pub fn way_word(dx: f64, dy: f64, dz: f64, who: &str) -> String {
    let up = if dy > ECHO_VERT_M {
        format!("above {who}")
    } else if dy < -ECHO_VERT_M {
        format!("below {who}")
    } else {
        String::new()
    };
    let way = if jsmath::hypot2(dx, dz) >= ECHO_FLAT_M {
        format!("to the {}", scene_compass_word(dx, dz))
    } else {
        String::new()
    };
    match (up.is_empty(), way.is_empty()) {
        (false, false) => format!("{up}, {way}"),
        (false, true) => up,
        (true, false) => way,
        _ => "close by".into(),
    }
}

fn kind(o: Option<&Value>) -> Option<&str> {
    o.and_then(|o| o.get("kind")).and_then(Value::as_str)
}

/// `isEchoMover(o)`: a placed model's tween, an acting flat, a door.
pub fn is_echo_mover(o: Option<&Value>) -> bool {
    matches!(kind(o), Some("action" | "moveFlat" | "door"))
}

/// `echoState(o)`: its tween's state and its move state, before its play.
pub fn echo_state(o: Option<&Value>) -> String {
    let part = |k: &str| match o.and_then(|o| o.get(k)) {
        None | Some(Value::Null) => String::new(),
        Some(v) => crate::js::to_js_string(Some(v)),
    };
    format!("{}|{}", part("state"), part("moveState"))
}

/// `echoMoved(o, before)`.
pub fn echo_moved(o: Option<&Value>, before: &str) -> bool {
    echo_state(o) != before
}

/// `echoVerb(o)`.
pub fn echo_verb(o: Option<&Value>) -> &'static str {
    if super::sense::is_action_door_object(o) {
        "A door swings"
    } else if kind(o) == Some("moveFlat") {
        "Something shifts"
    } else {
        "Stone grinds"
    }
}

/// `echoLine(o, from, at)`.
pub fn echo_line(o: Option<&Value>, from: [f64; 3], at: [f64; 3]) -> String {
    format!("{} somewhere {}.", echo_verb(o), way_word(at[0] - from[0], at[1] - from[1], at[2] - from[2], "you"))
}

/// `chainMovers(next, o, max)`: the movers the chain from `o` reaches, in order, `o` excluded, a loop or `max` steps
/// ending it. Objects are indices; `next(i)` the next link; `mover(i)` isEchoMover.
pub fn chain_movers(
    next: &dyn Fn(usize) -> Option<usize>,
    mover: &dyn Fn(usize) -> bool,
    o: usize,
    max: usize,
) -> Vec<usize> {
    let mut out = Vec::new();
    let mut seen = vec![o];
    let mut n = next(o);
    let mut i = 0;
    while let Some(c) = n {
        if i >= max || seen.contains(&c) {
            break;
        }
        seen.push(c);
        if mover(c) {
            out.push(c);
        }
        n = next(c);
        i += 1;
    }
    out
}

/// `boxMiddle(box)`.
pub fn box_middle(b: &Aabb) -> [f64; 3] {
    [(b.min[0] + b.max[0]) / 2.0, (b.min[1] + b.max[1]) / 2.0, (b.min[2] + b.max[2]) / 2.0]
}

/// `examineLine(o, next, boxOf)`: the way from the lever to the first mover its chain reaches, or `None`.
pub fn examine_line(
    o: usize,
    next: &dyn Fn(usize) -> Option<usize>,
    mover: &dyn Fn(usize) -> bool,
    box_of: &dyn Fn(usize) -> Option<Aabb>,
) -> Option<String> {
    let from = box_of(o)?;
    for m in chain_movers(next, mover, o, ECHO_CHAIN_MAX) {
        let Some(b) = box_of(m) else { continue };
        let (a, c) = (box_middle(&from), box_middle(&b));
        let d = jsmath::hypot3(c[0] - a[0], c[1] - a[1], c[2] - a[2]);
        return Some(if d <= ECHO_NEAR_M {
            "Works something close by".into()
        } else {
            format!("Works something {}", way_word(c[0] - a[0], c[1] - a[1], c[2] - a[2], "it"))
        });
    }
    None
}

/// `createEchoBook({ max })`: the movers heard and not yet found, oldest first.
#[derive(Clone, Debug, PartialEq)]
pub struct EchoBook {
    /// The JS record's `max`.
    pub max: usize,
    list: Vec<(String, [f64; 3])>,
}

impl Default for EchoBook {
    fn default() -> Self {
        EchoBook { max: ECHO_MAP_MAX, list: Vec::new() }
    }
}

impl EchoBook {
    /// A book of at most `max`.
    pub fn new(max: usize) -> Self {
        EchoBook { max, list: Vec::new() }
    }

    /// `add(key, at)`: one heard again moves to the end; the oldest leave past `max`. Answers the size.
    pub fn add(&mut self, key: &str, at: [f64; 3]) -> usize {
        self.list.retain(|(k, _)| k != key);
        self.list.push((key.into(), at));
        if self.list.len() > self.max {
            let cut = self.list.len() - self.max;
            self.list.drain(..cut);
        }
        self.list.len()
    }

    /// `has(key)`.
    pub fn has(&self, key: &str) -> bool {
        self.list.iter().any(|(k, _)| k == key)
    }

    /// `take(found)`: removes and answers every entry `found` says is found.
    pub fn take(&mut self, found: &mut dyn FnMut(&str, [f64; 3]) -> bool) -> Vec<(String, [f64; 3])> {
        let (out, keep): (Vec<_>, Vec<_>) = std::mem::take(&mut self.list).into_iter().partition(|(k, a)| found(k, *a));
        self.list = keep;
        out
    }

    /// `points()`.
    pub fn points(&self) -> Vec<[f64; 3]> {
        self.list.iter().map(|(_, a)| *a).collect()
    }

    /// `size`.
    pub fn size(&self) -> usize {
        self.list.len()
    }

    /// `clear()`.
    pub fn clear(&mut self) {
        self.list.clear();
    }
}
