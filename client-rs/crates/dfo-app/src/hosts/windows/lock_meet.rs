//! A locked dungeon door met online (pkg-winrows-locksig): the Activate that reaches an action door with a lock makes
//! the lockpick host's [`HostWord::LockMet`] (src/scenes/lockpickHost.js `wire` -> `inside`, the action graph's
//! src/world/actionSystem.js `toggleDoor`/`onLockpickAttempt`), and the opened lock is zeroed here as the graph's
//! `lockpicked` does. The world is told through the lockpick door's own `opened` press; the swing stays the world's.
//! The window's sounds are src/systems/lockpick/lockpickSounds.js `createLockEar` (dfo-audio's [`LockEar`]).

use std::collections::HashSet;
use std::path::Path;

use dfo_audio::cues::Cue;
use dfo_audio::ears::{lock_sfx_files, LockEar};
use dfo_audio::made::Dice;
use dfo_intent::Place;
use dfo_motor::camera::interaction::Mode;
use dfo_scene::dungeon::DungeonLayout;
use dfo_sheet::character::{Character, Stat};
use dfo_trades::lockpick::host::{interior_lockpicking_chance, look_at_lock_text, LockAsk, Tail};
use serde_json::Value;

use super::feed::HostWord;

/// How far a door is reached from the eye (metres): DFU's PlayerActivate DefaultActivationDistance.
pub const REACH_M: f64 = 2.3;
/// How far off the view's line a door's centre may be (metres): the model's half width.
const AIM_SLACK_M: f64 = 0.9;

/// One action door with a lock: its world point, its starting lock and its key (`door:<mapId>:<loadID>`).
#[derive(Clone, Debug, PartialEq)]
pub struct LockedDoor {
    pub pos: [f64; 3],
    pub lock: f64,
    pub key: String,
}

/// The laid dungeon's locked action doors (src/world/rdbLayout.js startingLockValue, dungeonContext.js's graph);
/// a door the overlap pass took out is not one.
pub fn locked_doors(laid: &DungeonLayout, map_id: u32) -> Vec<LockedDoor> {
    let mut out = Vec::new();
    for b in &laid.blocks {
        for (p, i) in b.layout.action_doors.iter().zip(&b.layout.door_info) {
            let lock = f64::from(i.starting_lock.unwrap_or(0));
            if i.disabled || lock <= 0.0 {
                continue;
            }
            let m = p.matrix;
            let pos = [f64::from(m[12]) + b.origin[0], f64::from(m[13]), f64::from(m[14]) + b.origin[1]];
            out.push(LockedDoor { pos, lock, key: format!("door:{map_id}:{}", i.load_id) });
        }
    }
    out
}

/// The picker's live reads off the online player (src/scenes/lockpickHost.js `player`): level, the live Lockpicking
/// (`skillValue`: softcap, mentor and mods) and the live Agility (`liveStat`: its effects).
pub fn picker_of(entity: &Value) -> (Vec<dfo_items::Item>, f64, f64, f64) {
    let items = entity["items"].as_array().into_iter().flatten().filter_map(dfo_items::Item::from_value).collect();
    let me: Character = serde_json::from_value(entity.clone()).unwrap_or_default();
    let level = entity["level"].as_f64().unwrap_or(1.0);
    let skill = dfo_sheet::skills::skill_value(&me, dfo_sheet::skills::id::LOCKPICKING);
    let agility = dfo_sheet::stats::live_stat(&me, Stat::Agility);
    (items, level, skill, agility)
}

/// The dice the ear rolls (a local xorshift: the ear's pick and pitch are the client's).
struct Xor(u64);
impl Dice for Xor {
    fn roll(&mut self) -> f64 {
        let mut x = self.0.max(1);
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x >> 11) as f64 / (1u64 << 53) as f64
    }
}

impl Default for Xor {
    fn default() -> Self {
        Xor(0x9E37_79B9_7F4A_7C15)
    }
}

#[derive(Default)]
pub struct LockMeet {
    /// The place and the dungeon's map id the doors were read for.
    place: Option<Place>,
    map: Option<u32>,
    pub doors: Vec<LockedDoor>,
    /// The doors opened here (`lockpicked`'s lock zeroed), by key.
    pub opened: HashSet<String>,
    /// The words made this frame, drained into the rows.
    pub words: Vec<HostWord>,
    /// The mid-screen lines a locked door said outside Steal mode (lookAtLockText), drained by the windows host.
    pub said: Vec<String>,
    ear: LockEar,
    dice: Xor,
    /// The lock clips registered with the sound bank.
    pub clips_loaded: bool,
}

impl LockMeet {
    /// A new place: the locked doors of the dungeon the dungeon host laid (`laid`, its layout read once on entry:
    /// a Bay dungeon or a lair past the Bay). A room's action doors start unlocked (src/scenes/interiorContext.js adds
    /// them with no lock; only RDB records carry one, src/world/rdbLayout.js startingLockValue), so none is met indoors.
    pub fn arrive(&mut self, place: Option<&Place>, laid: Option<&crate::hosts::dungeon::site::DungeonData>) {
        let dungeon = matches!(place, Some(Place::Dungeon { .. }));
        let map = laid.filter(|_| dungeon).map(|d| d.map_id);
        if self.place.as_ref() == place && self.map == map {
            return;
        }
        if self.place.as_ref() != place {
            self.opened.clear();
        }
        (self.place, self.map) = (place.cloned(), map);
        self.doors = match laid.filter(|_| dungeon) {
            Some(d) => locked_doors(&d.laid, d.map_id),
            None => Vec::new(),
        };
    }

    /// The locked door the eye aims at within reach, nearest first; an opened one is passed over.
    pub fn aimed(&self, eye: [f64; 3], dir: [f64; 3]) -> Option<&LockedDoor> {
        let n = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt().max(1e-9);
        let d = dir.map(|v| v / n);
        let mut best: Option<(&LockedDoor, f64)> = None;
        for door in self.doors.iter().filter(|x| !self.opened.contains(&x.key)) {
            let v = [door.pos[0] - eye[0], door.pos[1] - eye[1], door.pos[2] - eye[2]];
            let along = v[0] * d[0] + v[1] * d[1] + v[2] * d[2];
            if !(0.0..=REACH_M).contains(&along) {
                continue;
            }
            let off = [v[0] - along * d[0], v[1] - along * d[1], v[2] - along * d[2]];
            // a door's point is its hinge-side base: the height is let go, only the floor's spread is aimed
            if (off[0] * off[0] + off[2] * off[2]).sqrt() > AIM_SLACK_M {
                continue;
            }
            if best.is_none_or(|(_, b)| along < b) {
                best = Some((door, along));
            }
        }
        best.map(|(x, _)| x)
    }

    /// An Activate at a locked door in `mode`: in Steal mode the lockpick host's word (src/scenes/lockpickHost.js
    /// `wire` -> `inside`) at DFU's interior chance; in the others the door says lookAtLockText (actionSystem.js
    /// `activate`: no steal, `toggleDoor` refuses the lock). `gentle` is the Gentle acts setting. None when nothing
    /// locked is aimed at.
    pub fn activate(&mut self, eye: [f64; 3], dir: [f64; 3], entity: &Value, mode: Mode, gentle: bool) -> bool {
        let Some(door) = self.aimed(eye, dir).cloned() else { return false };
        let (items, level, skill, agility) = picker_of(entity);
        if mode != Mode::Steal {
            let w = dfo_society::guild_words::English;
            self.said.push(look_at_lock_text(&w, door.lock, level, skill));
            return true;
        }
        let ask = LockAsk {
            lock: door.lock,
            chance: interior_lockpicking_chance(level, door.lock, skill),
            key: door.key,
            what: None,
            exterior: false,
            tail: Tail::Graph { has_result: true },
        };
        self.words.push(HostWord::LockMet { items, level, skill, agility, ask, gentle });
        true
    }

    /// src/world/actionSystem.js `lockpicked`: the opened lock zeroed. A door already open is left as it stands.
    // CLIENT-DECIDES: the zeroed lock is the client's intent only; the world swings the door and keeps its lock.
    pub fn lockpicked(&mut self, key: &str) -> bool {
        if !self.doors.iter().any(|d| d.key == key) {
            return false;
        }
        self.opened.insert(key.to_string())
    }

    /// createLockEar `cue`: what a machine answer sounds (`plus` the Plus skin's clips, else DAGGER.SND's).
    pub fn cue(&mut self, answer: &str, plus: bool) -> Option<Cue> {
        self.ear.cue(answer, plus, &mut self.dice)
    }
}

/// The lock clips (lockpickSounds.js LOCK_SFX) off public/sfx as (key, mono samples, rate); a file not found or not
/// read is left out, and its key plays nothing.
pub fn lock_clips(sfx_dir: &Path) -> Vec<(&'static str, Vec<f32>, f64)> {
    lock_sfx_files()
        .into_iter()
        .filter_map(|(key, file)| {
            let bytes = std::fs::read(sfx_dir.join(file)).ok()?;
            let d = dfo_audio::packs::decode_audio(bytes, Some("wav"))?;
            Some((key, d.mono(), d.sample_rate))
        })
        .collect()
}

/// Where public/sfx stands: DFO_SFX_DIR, else the repo's own beside client-rs.
pub fn sfx_dir() -> std::path::PathBuf {
    std::env::var_os("DFO_SFX_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../public/sfx"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn meet_with(door: LockedDoor) -> LockMeet {
        LockMeet { doors: vec![door], ..Default::default() }
    }

    fn door() -> LockedDoor {
        LockedDoor { pos: [0.0, 0.0, 2.0], lock: 4.0, key: "door:9:12".into() }
    }

    fn picker() -> Value {
        json!({"level": 5, "skills": vec![30; 35], "stats": {"agility": 60}, "items": []})
    }

    #[test]
    fn an_activate_in_steal_mode_makes_lock_met_at_the_live_reads() {
        let mut m = meet_with(door());
        let e = picker();
        assert!(!m.activate([0.0, 1.0, 0.0], [0.0, 0.0, -1.0], &e, Mode::Steal, false), "behind the eye");
        assert!(m.activate([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], &e, Mode::Steal, true));
        let [HostWord::LockMet { ask, skill, agility, gentle, .. }] = &m.words[..] else { panic!("{:?}", m.words) };
        let me: Character = serde_json::from_value(e.clone()).unwrap();
        let live = dfo_sheet::skills::skill_value(&me, dfo_sheet::skills::id::LOCKPICKING);
        assert_eq!((*skill, *agility), (live, dfo_sheet::stats::live_stat(&me, Stat::Agility)));
        assert_eq!((ask.key.as_str(), ask.lock, *gentle), ("door:9:12", 4.0, true));
        assert_eq!(ask.chance, interior_lockpicking_chance(5.0, 4.0, live));
        assert!(m.said.is_empty());
    }

    #[test]
    fn the_other_modes_say_the_lock_and_start_no_pick() {
        let e = picker();
        for mode in [Mode::Grab, Mode::Info, Mode::Dialogue] {
            let mut m = meet_with(door());
            assert!(m.activate([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], &e, mode, false));
            assert!(m.words.is_empty(), "{mode:?}");
            let (_, level, skill, _) = picker_of(&e);
            let w = dfo_society::guild_words::English;
            assert_eq!(m.said, vec![look_at_lock_text(&w, 4.0, level, skill)]);
        }
    }

    #[test]
    fn a_picked_door_is_not_met_again() {
        let mut m = meet_with(door());
        assert!(m.lockpicked("door:9:12"));
        assert!(!m.lockpicked("door:9:12"), "already open");
        assert!(!m.lockpicked("door:9:99"), "no such door");
        assert!(!m.activate([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], &json!({}), Mode::Steal, false));
    }

    #[test]
    fn a_far_door_is_out_of_reach() {
        let mut m = meet_with(LockedDoor { pos: [0.0, 0.0, 5.0], ..door() });
        assert!(!m.activate([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], &json!({}), Mode::Steal, false));
    }

    #[test]
    fn the_ear_answers_a_cue_and_the_clips_load() {
        let mut m = LockMeet::default();
        assert!(m.cue("break", true).is_some() && m.cue("break", false).is_some());
        assert!(m.cue("none", true).is_none());
        let clips = lock_clips(&sfx_dir());
        assert_eq!(clips.len(), lock_sfx_files().len(), "public/sfx lock-*.wav");
    }

    /// The dungeon host's layout for a place, read as the client hands it on.
    fn laid(a: &Path, p: &Place) -> Option<crate::hosts::dungeon::site::DungeonData> {
        crate::hosts::dungeon::site::dungeon_of(a, p)
    }

    #[test]
    fn a_lair_past_the_bay_meets_a_lock() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        // Past the Bay: a lair laid as the dungeon host lays it (its climate fixed here: the ground's climate needs the
        // continent bake), its doors keyed by the lair's place id.
        let lair = |c: u32, kind: u32| {
            let (px, py) = dfo_scene::dungeon::lair_site(c);
            let site = dfo_scene::build::lair_site(&a, px, py, kind, 231).ok()?;
            let d = crate::hosts::dungeon::site::laid_site(&a, &site, json!({ "hasDungeon": true }))?;
            let p = Place::Dungeon { px, py, kind: kind as u8, region: String::new(), location: String::new() };
            Some((p, d))
        };
        let found = (0..4000u32)
            .step_by(97)
            .flat_map(|c| (0..18u32).map(move |k| (c, k)))
            .filter(|&(c, _)| {
                let (px, py) = dfo_scene::dungeon::lair_site(c);
                !dfo_terrain::in_bay(px, py)
            })
            .find_map(|(c, k)| lair(c, k).filter(|(_, d)| !locked_doors(&d.laid, d.map_id).is_empty()));
        let (p, d) = found.expect("a lair past the Bay with a locked door");
        let mut m = LockMeet::default();
        m.arrive(Some(&p), Some(&d));
        let door = m.doors[0].clone();
        assert!(door.key.starts_with(&format!("door:{}:", d.map_id)));
        let eye = [door.pos[0], door.pos[1] + 1.0, door.pos[2] - 1.0];
        assert!(m.activate(eye, [0.0, 0.0, 1.0], &picker(), Mode::Steal, false));
        assert!(matches!(&m.words[..], [HostWord::LockMet { ask, .. }] if ask.key == door.key));
        // The same place keeps what was opened; another place clears the doors and it.
        m.lockpicked(&door.key);
        m.arrive(Some(&p), Some(&d));
        assert!(m.opened.contains(&door.key));
        m.arrive(None, None);
        assert!(m.doors.is_empty() && m.opened.is_empty());
        // The whole road (the ground's climate) where the continent bake stands.
        if let Some(full) = crate::hosts::dungeon::site::dungeon_of(&a, &p) {
            assert_eq!(full.map_id, d.map_id);
        }
    }

    #[test]
    fn a_bay_dungeon_is_read_from_the_hosts_layout() {
        let Some(a) = dfo_assets::arena2_path() else { return };
        let p = Place::Dungeon { px: 109, py: 158, kind: 0, region: String::new(), location: String::new() };
        let Some(d) = laid(&a, &p) else { return };
        let mut m = LockMeet::default();
        m.arrive(Some(&p), Some(&d));
        assert_eq!(m.doors, locked_doors(&d.laid, d.map_id));
    }
}
