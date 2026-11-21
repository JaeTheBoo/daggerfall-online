//! The armed on the roads stood live about the player (src/scenes/roadStands.js): a road body that counts the player
//! hostile (or the law that would halt them) draws on them within DRAW_M; a friend comes to their side within HELP_M
//! while they fight, and goes back to the walk once the fight is CALM_S over. A stand that falls is struck down before
//! their party (by the player's hand), killed (by another's), or fallen at the player's side.
//!
//! The host's pool, spawns and the relations come in through [`StandHost`]; a spawn answers at once here (the JS's
//! promise, settled before the next frame).
//!
//! CLIENT-DECIDES: src/scenes/roadStands.js:150 notes 'slain' in the struck-down's party's regard on the client's word.

use dfo_motor::jsmath::hypot2;
use dfo_society::lw_lines::first_name_of;
use dfo_society::lw_trips::NATIVE_PER_M;

/// The reach a hostile road body draws on the player, metres.
pub const DRAW_M: f64 = 45.0;
/// The reach a friend comes to the player's side while they fight, metres.
pub const HELP_M: f64 = 70.0;
/// Past this a stand is let go, metres.
pub const KEEP_M: f64 = 200.0;
/// How long a friend stays once the fight is over, seconds.
pub const CALM_S: f64 = 8.0;
/// How near a fight counts as the player's, metres.
pub const FIGHT_NEAR_M: f64 = 30.0;

/// Which side a stand fights on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StandKind {
    Foe,
    Friend,
}

/// A road body that may stand: its resident, its party (membersAt, as the host reads it at the minute) and its place
/// (natives).
#[derive(Clone, Debug, PartialEq)]
pub struct StandCand {
    pub id: String,
    pub cls: Option<f64>,
    pub name: String,
    pub level: Option<f64>,
    pub sex: Option<String>,
    pub members: Vec<String>,
    pub x: f64,
    pub z: f64,
    pub yaw: Option<f64>,
}

/// What a stand asks of its host.
pub trait StandHost {
    fn scene_of(&self, x: f64, z: f64) -> [f64; 3];
    /// A body stood (None: it would not stand); `rec` the host's handle.
    fn spawn(&mut self, cls: f64, feet: [f64; 3], yaw: f64, level: f64, allied: bool, gender: &str) -> Option<usize>;
    fn in_pool(&self, rec: usize) -> bool;
    fn remove(&mut self, rec: usize);
    fn dead(&self, rec: usize) -> bool;
    /// hideouts.js killed: dead by a blow (a corpse) or executed.
    fn killed(&self, rec: usize) -> bool;
    fn killed_by_player(&self, rec: usize) -> bool;
    fn ready(&self) -> bool;
    fn fighting(&self) -> bool;
    fn has_relations(&self) -> bool;
    fn standing(&self, id: &str, day: f64) -> String;
    fn note(&mut self, id: &str, kind: &str, day: f64);
    fn dead_at(&self, id: &str, t: f64) -> bool;
    fn wanted(&self, id: &str) -> Option<String>;
    fn say(&mut self, line: String);
    /// struck down by the player before their party (seen)
    fn slay(&mut self, id: &str, t: f64);
    /// killed by another's hand
    fn killed_fate(&mut self, id: &str, t: f64);
    /// fallen at the player's side
    fn died(&mut self, id: &str, t: f64);
}

/// A stand live about the player.
#[derive(Clone, Debug, PartialEq)]
pub struct Stand {
    pub cand: StandCand,
    pub kind: StandKind,
    pub rec: Option<usize>,
    pub calm: f64,
    pub failed: bool,
}

/// The line a stand says as it stands.
pub fn stand_line(name: &str, kind: StandKind, halt: Option<&str>) -> String {
    let first = first_name_of(name);
    match (halt, kind) {
        (Some(h), _) => format!("{first}: \"{h}\""),
        (None, StandKind::Foe) => format!("{first} draws on you!"),
        (None, StandKind::Friend) => format!("{first} comes to your side."),
    }
}

/// Which way a road body stands, if it does: hostile (or halted by the law) within DRAW_M draws; a friend within
/// HELP_M while the player fights comes to their side.
pub fn stand_kind(standing: &str, dist_m: f64, halt: bool, fighting: bool) -> Option<StandKind> {
    if (standing == "hostile" || halt) && dist_m <= DRAW_M {
        Some(StandKind::Foe)
    } else if standing == "friend" && fighting && dist_m <= HELP_M {
        Some(StandKind::Friend)
    } else {
        None
    }
}

/// createRoadStands: the stands by resident id, in the order stood.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoadStands {
    pub stands: Vec<(String, Stand)>,
}

fn day_of(t: f64) -> f64 {
    ((t - 240.0) / 1440.0).floor()
}

impl RoadStands {
    fn get(&self, id: &str) -> Option<usize> {
        self.stands.iter().position(|(k, _)| k == id)
    }

    fn take_out(host: &mut dyn StandHost, rec: Option<usize>) {
        if let Some(r) = rec {
            if host.in_pool(r) {
                host.remove(r);
            }
        }
    }

    fn let_go(&mut self, host: &mut dyn StandHost, i: usize) {
        let (_, s) = self.stands.remove(i);
        if !s.rec.is_some_and(|r| host.dead(r)) {
            Self::take_out(host, s.rec);
        }
    }

    fn stand(&mut self, host: &mut dyn StandHost, c: &StandCand, kind: StandKind, halt: Option<String>) {
        let feet = host.scene_of(c.x, c.z);
        let gender = c.sex.as_deref().unwrap_or("male");
        let rec = host.spawn(
            c.cls.unwrap_or(0.0),
            feet,
            c.yaw.unwrap_or(0.0),
            c.level.unwrap_or(1.0),
            kind == StandKind::Friend,
            gender,
        );
        let failed = rec.is_none();
        self.stands.push((c.id.clone(), Stand { cand: c.clone(), kind, rec, calm: 0.0, failed }));
        host.say(stand_line(&c.name, kind, halt.as_deref()));
    }

    /// frame: stand who should stand, settle the fallen, let go the far and the calm.
    /// CLIENT-DECIDES: the 'slain' notes in the struck-down's party, src/scenes/roadStands.js:150.
    pub fn frame(
        &mut self,
        host: &mut dyn StandHost,
        cands: &[StandCand],
        here: Option<[f64; 2]>,
        t: f64,
        dt: f64,
        ground: bool,
    ) {
        let can = here.is_some() && ground && host.ready();
        let rel = host.has_relations();
        let day = day_of(t);
        if let (true, true, Some([hx, hz])) = (can, rel, here) {
            let fight = host.fighting();
            for c in cands {
                if c.cls.is_none() || self.get(&c.id).is_some() || host.dead_at(&c.id, t) {
                    continue;
                }
                let dist_m = hypot2(c.x - hx, c.z - hz) / NATIVE_PER_M;
                let standing = host.standing(&c.id, day);
                let halt = if dist_m <= DRAW_M { host.wanted(&c.id) } else { None };
                if let Some(kind) = stand_kind(&standing, dist_m, halt.is_some(), fight) {
                    self.stand(host, c, kind, halt);
                }
            }
        }
        let mut i = 0;
        while i < self.stands.len() {
            let s = &self.stands[i].1;
            let dead = s.rec.is_some_and(|r| host.dead(r));
            if dead && !host.killed(s.rec.unwrap()) {
                self.stands.remove(i);
                continue;
            }
            if dead {
                let (_, s) = self.stands.remove(i);
                let r = s.rec.unwrap();
                if s.kind == StandKind::Foe && host.killed_by_player(r) {
                    host.slay(&s.cand.id, t);
                    if rel {
                        for m in s.cand.members.iter().filter(|m| **m != s.cand.id) {
                            host.note(m, "slain", day);
                        }
                    }
                } else if s.kind == StandKind::Foe {
                    host.killed_fate(&s.cand.id, t);
                } else {
                    host.died(&s.cand.id, t);
                }
                continue;
            }
            let far = here.is_none_or(|[hx, hz]| hypot2(s.cand.x - hx, s.cand.z - hz) / NATIVE_PER_M > KEEP_M);
            if s.kind == StandKind::Friend {
                let calm = if host.fighting() { 0.0 } else { s.calm + dt };
                self.stands[i].1.calm = calm;
            }
            let s = &self.stands[i].1;
            if far || !can || (s.kind == StandKind::Friend && s.calm >= CALM_S) {
                self.let_go(host, i);
                continue;
            }
            i += 1;
        }
    }

    /// stood: a stand for the resident, its body stood.
    pub fn stood(&self, id: &str) -> bool {
        self.get(id).is_some_and(|i| !self.stands[i].1.failed)
    }

    /// clear: every stand let go.
    pub fn clear(&mut self, host: &mut dyn StandHost) {
        while !self.stands.is_empty() {
            self.let_go(host, 0);
        }
    }
}
