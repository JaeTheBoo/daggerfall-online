//! A party's fight on the road stood live about the player (src/scenes/roadFights.js): its foes in a ring about the
//! party (seeded by the encounter), the party's armed beside the player (none who counts the player an enemy), the
//! verdict (won when every foe standing is gone and one was killed, lost when every ally is killed with foes standing),
//! the turns and regards it leaves, and when it is let go (far, late, walked on, or the player gone).
//!
//! The host's pool, spawns, relations and the lives' fates come in through [`FightHost`]; a spawn answers at once here
//! (the JS's promises, settled before the next frame).
//!
//! CLIENT-DECIDES: the client writes the fight's turns and regards on its own word: src/scenes/roadFights.js:206 (won),
//! :213 ('saved' / 'helped'), :220 (lost), :176 (fallen).

use dfo_motor::jsmath::{atan2, cos, hypot2, sin};
use dfo_society::lw_seed::{lw_seed, text_seed};
use dfo_society::lw_trips::NATIVE_PER_M;
use dfo_society::lw_wagons::{clear_of_team, CART_FOOT_N};

/// The reach a fight stands live, metres.
pub const LIVE_M: f64 = 150.0;
/// Past this a live fight is let go, metres.
pub const LIVE_KEEP_M: f64 = 260.0;
/// The foes' ring about the party, metres (near, far).
pub const FOE_STAND_M: [f64; 2] = [7.0, 13.0];
/// How long past its halt a fight is kept, minutes.
pub const LIVE_GRACE_MIN: f64 = 90.0;
/// How many ended fights are remembered (never stood again).
pub const ENDED_MAX: usize = 64;

/// A party member as the fight reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct FightMember {
    pub id: String,
    pub cls: Option<f64>,
    pub level: Option<f64>,
    pub sex: Option<String>,
}

/// A party's trip as the fight reads it: its people, the fallen (id, minute) and its encounter.
#[derive(Clone, Debug, PartialEq)]
pub struct FightTrip {
    pub id: String,
    pub party: Vec<FightMember>,
    pub fallen: Vec<(String, f64)>,
    pub enc_id: String,
    pub foes: Vec<f64>,
    pub level: f64,
    pub enc_x: f64,
    pub enc_z: f64,
    pub t1: f64,
}

impl FightTrip {
    /// trips.js membersAt: the party less those fallen by `t`.
    pub fn members_at(&self, t: f64) -> Vec<&FightMember> {
        self.party.iter().filter(|m| !self.fallen.iter().any(|(id, ft)| *id == m.id && *ft <= t)).collect()
    }
}

/// A team's wagons and horses, each (x, z, yaw) in natives.
pub type Team = (Vec<(f64, f64, f64)>, Vec<(f64, f64, f64)>);

/// A beset party about the player: its trip, its place (natives), whether it fights, and its team's wagons and horses
/// (x, z, yaw) its people keep clear of.
#[derive(Clone, Debug, PartialEq)]
pub struct FightParty {
    pub trip: FightTrip,
    pub x: f64,
    pub z: f64,
    pub fight: bool,
    pub team: Option<Team>,
}

/// What a fight asks of its host.
pub trait FightHost {
    fn scene_of(&self, x: f64, z: f64) -> [f64; 3];
    fn spawn(&mut self, kind: f64, feet: [f64; 3], yaw: f64, level: f64, allied: bool, gender: &str) -> Option<usize>;
    fn in_pool(&self, rec: usize) -> bool;
    fn remove(&mut self, rec: usize);
    fn dead(&self, rec: usize) -> bool;
    /// hideouts.js killed: dead by a blow (a corpse) or executed.
    fn killed(&self, rec: usize) -> bool;
    fn ready(&self) -> bool;
    /// whether this machine runs the fight's ground
    fn owner(&self, scene: [f64; 3]) -> bool;
    fn has_relations(&self) -> bool;
    fn standing(&self, id: &str, day: f64) -> String;
    fn note(&mut self, id: &str, kind: &str, day: f64);
    /// a turn of fate written; answers whether it was new
    fn turn(&mut self, kind: &str, key: &str) -> bool;
    fn on_turn(&mut self);
    /// the lives' own fall (`deps.died`), where the host has one
    fn has_died(&self) -> bool;
    fn died(&mut self, id: &str, t: f64);
    /// whether the member would have died (fated) but for the player
    fn dies(&self, id: &str) -> bool;
    fn turn_key_of(&self, id: &str) -> String;
}

/// A fight's state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FightState {
    Standing,
    Live,
    Won,
    Lost,
}

/// A fight stood live.
#[derive(Clone, Debug, PartialEq)]
pub struct Fight {
    pub trip: FightTrip,
    pub at: [f64; 3],
    pub foes: Vec<usize>,
    /// the party's armed beside the player, by member id, in the order stood
    pub allies: Vec<(String, usize)>,
    pub state: FightState,
    pub fell: Vec<String>,
}

fn day_of(t: f64) -> f64 {
    ((t - 240.0) / 1440.0).floor()
}

/// The foes' ring's turn for an encounter, radians.
pub fn foe_ring_turn(enc_id: &str) -> f64 {
    f64::from(lw_seed(&[f64::from(text_seed(enc_id)), f64::from(0x6c697665u32)]) % 628) / 100.0
}

/// Foe `i` of `n`'s place about the party (natives, before it keeps clear of the team).
pub fn foe_stand(enc_id: &str, i: usize, n: usize, x: f64, z: f64) -> [f64; 2] {
    let [near, far] = FOE_STAND_M;
    let a = ((i as f64 + 0.5) / n as f64) * std::f64::consts::PI * 2.0 + foe_ring_turn(enc_id);
    let r = (near
        + (f64::from(lw_seed(&[f64::from(text_seed(enc_id)), i as f64, f64::from(0x72u32)]) % 1000) / 1000.0)
            * (far - near))
        * NATIVE_PER_M;
    [x + sin(a) * r, z + cos(a) * r]
}

/// Ally `i` of `n` members' place and facing about the party (natives, before the team's clearing).
pub fn ally_stand(i: usize, n: usize, x: f64, z: f64) -> [f64; 3] {
    let a = (i as f64 / n.max(1) as f64) * std::f64::consts::PI * 2.0;
    [x + sin(a) * 64.0, z + cos(a) * 64.0, a]
}

/// createRoadFights: the live fights by encounter id, in the order stood, and the ended ones.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoadFights {
    pub fights: Vec<(String, Fight)>,
    pub ended: Vec<String>,
}

impl RoadFights {
    fn take_out(host: &mut dyn FightHost, rec: usize) {
        if host.in_pool(rec) {
            host.remove(rec);
        }
    }

    fn let_go(&mut self, host: &mut dyn FightHost, i: usize) {
        let (id, f) = self.fights.remove(i);
        for (_, rec) in &f.allies {
            if !host.dead(*rec) {
                Self::take_out(host, *rec);
            }
        }
        if f.state != FightState::Lost {
            for rec in &f.foes {
                Self::take_out(host, *rec);
            }
        }
        if f.state == FightState::Won || f.state == FightState::Lost {
            self.ended.push(id);
            if self.ended.len() > ENDED_MAX {
                self.ended.remove(0);
            }
        }
    }

    fn stand(&mut self, host: &mut dyn FightHost, p: &FightParty, t: f64) {
        let clear = |x: f64, z: f64| match &p.team {
            Some((w, h)) => clear_of_team(x, z, w, h, CART_FOOT_N),
            None => (x, z),
        };
        let trip = &p.trip;
        let at = host.scene_of(p.x, p.z);
        let mut f = Fight {
            trip: trip.clone(),
            at,
            foes: Vec::new(),
            allies: Vec::new(),
            state: FightState::Standing,
            fell: Vec::new(),
        };
        let n = trip.foes.len();
        for (i, kind) in trip.foes.iter().enumerate() {
            let [fx, fz] = foe_stand(&trip.enc_id, i, n, p.x, p.z);
            let (nx, nz) = clear(fx, fz);
            let feet = host.scene_of(nx, nz);
            let yaw = atan2(at[0] - feet[0], at[2] - feet[2]);
            if let Some(rec) = host.spawn(*kind, feet, yaw, trip.level, false, "male") {
                f.foes.push(rec);
            }
        }
        let members = trip.members_at(t);
        let rel = host.has_relations();
        for (i, m) in members.iter().enumerate() {
            let Some(cls) = m.cls else { continue };
            if rel {
                let s = host.standing(&m.id, day_of(t));
                if s == "enemy" || s == "hostile" {
                    continue;
                }
            }
            let [ax, az, a] = ally_stand(i, members.len(), p.x, p.z);
            let (cx, cz) = clear(ax, az);
            let feet = host.scene_of(cx, cz);
            let gender = m.sex.as_deref().unwrap_or("male");
            if let Some(rec) = host.spawn(cls, feet, a, m.level.unwrap_or(1.0), true, gender) {
                f.allies.push((m.id.clone(), rec));
            }
        }
        self.fights.push((trip.enc_id.clone(), f));
    }

    fn turn(host: &mut dyn FightHost, kind: &str, key: &str) {
        if host.has_relations() && host.turn(kind, key) {
            host.on_turn();
        }
    }

    fn judge(host: &mut dyn FightHost, f: &mut Fight, t: f64) {
        if f.state != FightState::Live {
            return;
        }
        for (id, rec) in &f.allies {
            if !host.killed(*rec) || f.fell.contains(id) {
                continue;
            }
            f.fell.push(id.clone());
            if host.has_died() {
                host.died(id, t);
                host.on_turn();
            } else {
                let key = host.turn_key_of(id);
                Self::turn(host, "fallen", &key);
            }
        }
        let standing = f.foes.iter().filter(|r| !host.dead(**r) && host.in_pool(**r)).count();
        let fell = f.foes.iter().filter(|r| host.killed(**r)).count();
        if standing == 0 && fell > 0 {
            f.state = FightState::Won;
            Self::turn(host, "won", &f.trip.enc_id);
            let rel = host.has_relations();
            // the members walking, and every ally still standing (by id, in that order)
            let mut ids: Vec<String> = f.trip.members_at(t).iter().map(|m| m.id.clone()).collect();
            for (id, rec) in &f.allies {
                if !host.dead(*rec) && host.in_pool(*rec) && !ids.contains(id) {
                    ids.push(id.clone());
                }
            }
            for id in ids {
                if f.fell.contains(&id) {
                    continue;
                }
                let fated = host.dies(&id);
                if fated {
                    let key = host.turn_key_of(&id);
                    Self::turn(host, "spared", &key);
                }
                if rel {
                    host.note(&id, if fated { "saved" } else { "helped" }, day_of(t));
                }
            }
            return;
        }
        if !f.allies.is_empty() && f.allies.iter().all(|(_, r)| host.killed(*r)) && standing > 0 {
            f.state = FightState::Lost;
            Self::turn(host, "lost", &f.trip.enc_id);
        }
    }

    /// frame: stand the beset parties near the player whose ground this machine runs, judge the live ones and let go
    /// the far, the late, the walked on, or all of them when the player is gone.
    /// CLIENT-DECIDES: the turns and regards it writes, src/scenes/roadFights.js:206, :213, :220, :176.
    pub fn frame(
        &mut self,
        host: &mut dyn FightHost,
        parties: &[FightParty],
        here: Option<[f64; 2]>,
        t: f64,
        ground: bool,
    ) {
        let can = here.is_some() && host.ready();
        if let (true, true, Some([hx, hz])) = (can, ground, here) {
            for p in parties {
                let id = &p.trip.enc_id;
                if !p.fight || p.trip.foes.is_empty() || self.stood_enc(id) || self.ended.contains(id) {
                    continue;
                }
                if hypot2(p.x - hx, p.z - hz) / NATIVE_PER_M > LIVE_M {
                    continue;
                }
                if !host.owner(host.scene_of(p.x, p.z)) {
                    continue;
                }
                self.stand(host, p, t);
            }
        }
        let mut i = 0;
        while i < self.fights.len() {
            Self::judge(host, &mut self.fights[i].1, t);
            let f = &self.fights[i].1;
            let far =
                here.is_none_or(|[hx, hz]| hypot2(f.trip.enc_x - hx, f.trip.enc_z - hz) / NATIVE_PER_M > LIVE_KEEP_M);
            let late = t > f.trip.t1 + LIVE_GRACE_MIN;
            let walked_on = f.state == FightState::Won && t >= f.trip.t1;
            if far || late || walked_on || !can {
                self.let_go(host, i);
                continue;
            }
            i += 1;
        }
        // its bodies stood (the JS's promises settle before the next frame): the fight is live
        for (_, f) in &mut self.fights {
            if f.state == FightState::Standing {
                f.state = FightState::Live;
            }
        }
    }

    fn stood_enc(&self, enc_id: &str) -> bool {
        self.fights.iter().any(|(k, _)| k == enc_id)
    }

    /// stood: a fight live for the trip.
    pub fn stood(&self, trip_id: &str) -> bool {
        self.fights.iter().any(|(_, f)| f.trip.id == trip_id)
    }

    /// alliesOf: the trip's people fighting beside the player.
    pub fn allies_of(&self, trip_id: &str) -> Vec<String> {
        self.fights
            .iter()
            .find(|(_, f)| f.trip.id == trip_id)
            .map_or_else(Vec::new, |(_, f)| f.allies.iter().map(|(id, _)| id.clone()).collect())
    }

    /// peerStands: a fight near the player that another machine runs (stood there, seen here).
    pub fn peer_stands(host: &dyn FightHost, at: [f64; 2], here: Option<[f64; 2]>) -> bool {
        here.is_some_and(|[hx, hz]| {
            hypot2(at[0] - hx, at[1] - hz) / NATIVE_PER_M <= LIVE_M && !host.owner(host.scene_of(at[0], at[1]))
        })
    }

    /// clear: every fight let go.
    pub fn clear(&mut self, host: &mut dyn FightHost) {
        while !self.fights.is_empty() {
            self.let_go(host, 0);
        }
    }
}
