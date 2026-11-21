//! The game's staff hook (src/net/staffHook.js): the one door the Staff Panel uses into the game, and the invisible
//! follow it drives. The follow's two links are the host's sockets on follow tokens the panel mints; the camera
//! copies the target only after the hub itself said `on` - the relay-checked flag.
//!
//! In the browser the door is window messages from the panel's extension. This crate ports what the door decides
//! (`door_word`, `valid_tags`) and the follow's state (`FollowHook`); how a native client meets the panel is the
//! host's.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::{json, Value};

use super::follow::{id_ok, note_room};
use super::rooms::{cell_room_of_wire, is_cell_room, is_chat_room, is_social_room};
use super::teleport::note_place;
use crate::js::{is_integer, js_len};

/// `STAFF_HOOK_VERSION`: the panel reads it and refuses a build it does not know.
pub const STAFF_HOOK_VERSION: f64 = 1.0;
/// `TAGS_MAX`: the most rows of the panel's tags answer read.
pub const TAGS_MAX: usize = 200;
/// `TAG_WHY_MAX`: a flag's words at most, UTF-16 units.
pub const TAG_WHY_MAX: usize = 80;
/// `TAG_LEVELS`: the urgencies, most urgent first.
pub const TAG_LEVELS: [&str; 3] = ["high", "medium", "low"];
/// `NAMEPLATE_DISTS`: the nameplate distances Your settings offers (m).
pub const NAMEPLATE_DISTS: [f64; 4] = [50.0, 100.0, 200.0, 350.0];
/// `NAMEPLATE_DIST`: the distance when the answer names none of them.
pub const NAMEPLATE_DIST: f64 = 100.0;
/// `STAFF_TOKEN_WAIT_MS`: how long the hook waits for the panel's token.
pub const STAFF_TOKEN_WAIT_MS: f64 = 5000.0;
/// `STAFF_RELINK_GAP_MS`: the least time between two relinks.
pub const STAFF_RELINK_GAP_MS: f64 = 3000.0;
/// The longest room key or socket id a pick's hint may carry.
const ROOM_HINT_MAX: usize = 128;
/// src/net/identityToken.js `TOKEN_MAX_CHARS`: the longest token the panel may hand back.
pub const TOKEN_MAX_CHARS: usize = 1024;

/// One account's flag on the staff view.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TagFlag {
    pub level: Option<String>,
    pub why: String,
    pub watch: bool,
}

/// The panel's tags answer, as the game keeps it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Tags {
    pub dist: f64,
    pub esp: bool,
    pub lines: bool,
    /// By account; the most urgent flag the rows give each, and whether a watch names it.
    pub flags: BTreeMap<String, TagFlag>,
}

/// `validTags(m)`: the panel's tags answer read strictly, or `None` for one with no list.
pub fn valid_tags(m: &Value) -> Option<Tags> {
    let list = m.get("list")?.as_array()?;
    let rank = |l: &Option<String>| l.as_deref().and_then(|l| TAG_LEVELS.iter().position(|x| *x == l)).unwrap_or(3);
    let mut flags: BTreeMap<String, TagFlag> = BTreeMap::new();
    for r in list.iter().take(TAGS_MAX) {
        let Some(sub) = r.get("sub").and_then(Value::as_str).filter(|s| id_ok(s)) else { continue };
        let level = r.get("level").and_then(Value::as_str).filter(|l| TAG_LEVELS.contains(l)).map(str::to_string);
        let watch = r.get("watch") == Some(&Value::Bool(true));
        if level.is_none() && !watch {
            continue;
        }
        let why = r
            .get("why")
            .and_then(Value::as_str)
            .filter(|w| level.is_some() && js_len(w) <= TAG_WHY_MAX)
            .unwrap_or("")
            .to_string();
        match flags.get_mut(sub) {
            None => {
                flags.insert(sub.into(), TagFlag { level, why, watch });
            }
            Some(had) => {
                if rank(&level) < rank(&had.level) {
                    had.level = level;
                    had.why = why;
                }
                had.watch = had.watch || watch;
            }
        }
    }
    let dist = m.get("dist").and_then(Value::as_f64).filter(|d| NAMEPLATE_DISTS.contains(d)).unwrap_or(NAMEPLATE_DIST);
    Some(Tags {
        dist,
        esp: m.get("esp") != Some(&Value::Bool(false)),
        lines: m.get("lines") != Some(&Value::Bool(false)),
        flags,
    })
}

/// A panel message, as the door reads it (`staffHookDoor`'s branches).
#[derive(Clone, Debug, PartialEq)]
pub enum DoorWord {
    /// `hook?`: answer `{ dfoStaff: 'hook', v: STAFF_HOOK_VERSION }`.
    Hello,
    /// `follow`: follow that account at once.
    Follow(Value),
    /// `unlock`: let go.
    Unlock,
    /// `relink`: Hide me or Show myself was pressed.
    Relink,
    /// `token`: the panel's follow token for `sub|room` (`None` refused or too long).
    Token { sub: String, room: String, tok: Option<String> },
    /// `tags`: the panel's tags answer (`None` keeps the last).
    Tags(Option<Tags>),
    /// `map?`: watch that region, or stop.
    Map(Value),
    /// `regions?`.
    Regions,
    /// `places?`: a region's places.
    Places(Value),
    /// `here?`: where the staff member stands.
    Here,
    /// `pilot`: Play as boss or Leave boss.
    Pilot(Value),
    /// `pull`: bring that account's player here.
    Pull(String),
}

impl DoorWord {
    /// Whether this word shows a panel speaks on this page (`panel()`): a `/tp` follows on only then.
    pub fn marks_panel(&self) -> bool {
        matches!(
            self,
            DoorWord::Hello | DoorWord::Follow(_) | DoorWord::Map(_) | DoorWord::Pilot(_) | DoorWord::Pull(_)
        )
    }
}

/// `staffHookDoor`'s reading of one message, or `None` for a word it ignores. Messages from another window or
/// origin never reach here. Whether the door has a relink, pilot or pull handler is the host's to say.
pub fn door_word(m: &Value, relink: bool, pilot: bool, pull: bool) -> Option<DoorWord> {
    let word = m.get("dfoStaff")?.as_str()?;
    let s = |k: &str| m.get(k).map(crate::js::js_string).unwrap_or_else(|| "undefined".into());
    Some(match word {
        "hook?" => DoorWord::Hello,
        "follow" => DoorWord::Follow(m.get("sub").cloned().unwrap_or(Value::Null)),
        "unlock" => DoorWord::Unlock,
        "relink" if relink => DoorWord::Relink,
        "token" if m.get("tok").is_some() => DoorWord::Token {
            sub: s("sub"),
            room: s("room"),
            tok: m.get("tok").and_then(Value::as_str).filter(|t| js_len(t) <= TOKEN_MAX_CHARS).map(str::to_string),
        },
        "tags" => DoorWord::Tags(valid_tags(m)),
        "map?" => DoorWord::Map(m.get("region").cloned().unwrap_or(Value::Null)),
        "regions?" => DoorWord::Regions,
        "places?" => DoorWord::Places(m.get("region").cloned().unwrap_or(Value::Null)),
        "here?" => DoorWord::Here,
        "pilot"
            if pilot
                && m.get("on").is_some_and(Value::is_boolean)
                && m.get("boss").is_none()
                && m.get("why").is_none() =>
        {
            DoorWord::Pilot(m.clone())
        }
        "pull" if pull => DoorWord::Pull(m.get("sub").and_then(Value::as_str).filter(|s| id_ok(s))?.to_string()),
        _ => return None,
    })
}

/// The door's relink pacing: at most one relink a `STAFF_RELINK_GAP_MS`; one asked inside the gap runs at its end.
#[derive(Clone, Debug, PartialEq)]
pub struct RelinkGap {
    at: f64,
    waiting: bool,
}

impl Default for RelinkGap {
    fn default() -> Self {
        Self { at: f64::NEG_INFINITY, waiting: false }
    }
}

impl RelinkGap {
    /// A relink asked at `now`: `Some(0)` relink now, `Some(ms)` relink after that wait (then `fire`), `None` one
    /// already waits.
    pub fn ask(&mut self, now: f64) -> Option<f64> {
        if self.waiting {
            return None;
        }
        let wait = self.at + STAFF_RELINK_GAP_MS - now;
        if wait > 0.0 {
            self.waiting = true;
            Some(wait)
        } else {
            self.at = now;
            Some(0.0)
        }
    }
    /// The waited relink runs now.
    pub fn fire(&mut self, now: f64) {
        self.waiting = false;
        self.at = now;
    }
}

/// A pose, as a room shows the target (src/net/wire.js validPose's place and facing).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct HookPose {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub mv: f64,
}

/// What the follow's eye does this frame.
#[derive(Clone, Debug, PartialEq)]
pub struct EyeFrame {
    /// The room the eye should stand in.
    pub want: String,
    /// The pose it says there (where the target was seen, or their note's feet), if any.
    pub at: Option<HookPose>,
}

/// `createStaffHook`'s follow, without its sockets: the host holds the hub link and the eye.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct FollowHook {
    target: Option<String>,
    on: bool,
    note: Option<Value>,
    room: Option<String>,
    ly: f64,
    seen: Option<HookPose>,
    seen_in: Option<String>,
    pid: Option<String>,
}

impl FollowHook {
    fn close(&mut self) {
        let (target, seen_in) = (self.target.take(), self.seen_in.take());
        *self = Self { target, seen_in, ..Self::default() };
    }

    /// `follow(sub, hint)`: follow `sub` at once; another pick lets the last go. A pick off the staff member's own
    /// ground knows the target's room and socket there (`hint`). False for no account.
    pub fn follow(&mut self, sub: &Value, hint: Option<&Value>) -> bool {
        let Some(sub) = sub.as_str().filter(|s| id_ok(s)) else { return false };
        if self.target.as_deref() != Some(sub) {
            self.close();
            self.target = Some(sub.into());
            let r = hint.and_then(|h| h.get("room")).and_then(Value::as_str);
            if let Some(r) =
                r.filter(|r| (1..=ROOM_HINT_MAX).contains(&js_len(r)) && !is_social_room(r) && !is_chat_room(r))
            {
                self.room = Some(r.into());
                let ly = hint.and_then(|h| h.get("ly")).and_then(Value::as_f64);
                self.ly = ly.filter(|l| is_integer(*l) && *l > 0.0).unwrap_or(0.0);
                self.pid = hint
                    .and_then(|h| h.get("id"))
                    .and_then(Value::as_str)
                    .filter(|i| js_len(i) <= ROOM_HINT_MAX)
                    .map(str::to_string);
            }
        }
        true
    }

    /// `unlock()`: let go.
    pub fn unlock(&mut self) {
        self.close();
        self.target = None;
    }

    /// The hub dropped (no relay): the links close, the pick stands.
    pub fn links_closed(&mut self) {
        self.close();
    }

    /// `locked()`: whether the camera is the target's - a follow the hub said `on` to.
    pub fn locked(&self) -> bool {
        self.target.is_some() && self.on
    }
    /// `target()`.
    pub fn target(&self) -> Option<&str> {
        self.target.as_deref()
    }
    /// `room()` / `where()`: the room the follow watches from, or `None` while unknown.
    pub fn room(&self) -> Option<&str> {
        self.room.as_deref()
    }
    /// The layer the room is on (the eye's `layerHint`).
    pub fn layer(&self) -> f64 {
        self.ly
    }
    /// The target's socket id in that room, if a room said it.
    pub fn pid(&self) -> Option<&str> {
        self.pid.as_deref()
    }

    /// Whether a room's peer (by account and socket id) is the target.
    pub fn is_target(&self, sub: Option<&str>, id: Option<&str>) -> bool {
        (sub.is_some() && sub == self.target.as_deref()) || (self.pid.is_some() && id == self.pid.as_deref())
    }

    /// `place()`: where the target's last note puts staff, while locked.
    pub fn place(&self) -> Option<Value> {
        if !self.locked() {
            return None;
        }
        let mut note = self.note.clone()?;
        if let (Some(room), Some(o)) = (&self.room, note.as_object_mut()) {
            o.insert("rk".into(), json!(room));
        }
        note_place(&note)
    }

    /// `heard(f)`: the hub's `fol` word (dfo-wire `valid_follow_out`), for this follow's target alone. `welcomed`
    /// is whether the eye's room has welcomed it.
    pub fn heard(&mut self, f: &Value, welcomed: bool) {
        if f.get("sub").and_then(Value::as_str) != self.target.as_deref() || self.target.is_none() {
            return;
        }
        match f.get("k").and_then(Value::as_str) {
            Some("on") => self.on = true,
            Some("note") => {
                let p = f.get("p").cloned().unwrap_or(Value::Null);
                if let Some(r) = note_room(&p) {
                    // a word naming the room the pose was seen in is no newer than that pose
                    if Some(&r.room) != self.seen_in.as_ref() || welcomed {
                        self.seen = None;
                    }
                    self.room = Some(r.room);
                    self.ly = r.ly;
                }
                self.note = Some(p);
            }
            Some("in") => {
                let room = f.get("room").and_then(Value::as_str).unwrap_or("").to_string();
                self.ly = f.get("ly").and_then(Value::as_f64).unwrap_or(0.0);
                if let Some(id) = f.get("id").and_then(Value::as_str) {
                    self.pid = Some(id.into());
                }
                if Some(&room) != self.seen_in.as_ref() {
                    self.seen = None;
                }
                self.room = Some(room);
            }
            Some("gone") => {
                self.room = None;
                self.seen = None;
                self.pid = None;
            }
            _ => {}
        }
    }

    /// The follow's frame once the hub said `on` (`tick`'s second half): `seen` the target as the eye's room shows
    /// them, `eye_room` the eye's room (`None` before the eye exists). Answers where the eye goes and what it says.
    pub fn frame(&mut self, seen: Option<HookPose>, eye_room: Option<&str>) -> Option<EyeFrame> {
        if !self.on {
            return None;
        }
        let room = self.room.clone();
        let same = eye_room.is_some() && eye_room == room.as_deref();
        let cells = eye_room.is_some_and(is_cell_room) && room.as_deref().is_some_and(is_cell_room);
        if let Some(v) = seen.filter(|_| same || cells) {
            self.seen = Some(v);
            self.seen_in = eye_room.map(str::to_string);
        } else if seen.is_none() && eye_room.is_some() && eye_room == self.seen_in.as_deref() {
            self.seen = None;
        }
        // outdoors the target's own pose names the next cell before their note does
        let want = match (&self.seen, &room) {
            (Some(s), Some(r)) if is_cell_room(r) => cell_room_of_wire(s.x, s.z),
            (_, Some(r)) => r.clone(),
            (_, None) => return None,
        };
        let feet = |k: &str| self.note.as_ref().and_then(|n| n.get(k)).and_then(Value::as_f64);
        let at = self.seen.or_else(|| {
            let wx = feet("wx").filter(|w| w.is_finite())?;
            Some(HookPose {
                x: wx,
                y: feet("wy").unwrap_or(f64::NAN),
                z: feet("wz").unwrap_or(f64::NAN),
                yaw: 0.0,
                pitch: 0.0,
                mv: 0.0,
            })
        });
        Some(EyeFrame { want, at })
    }
}
