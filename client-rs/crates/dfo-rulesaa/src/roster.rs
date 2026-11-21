//! The watch's roster (`src/scenes/cityGuards.js` createCityGuards): who stands, who is the crime's watch, the town's
//! defenders and their walk off, the frightened run, the witnesses' countdown, the crime clearing the street, and what
//! a blow on a watchman does to the player's record.
//!
//! The roster holds each watchman's flags only; his body, AI and entity are the host's. Each door answers what the
//! host must do next (seed a pursuit, take a body away, levy a crime).

use dfo_arena::pvp::villain::hunter_taken;
use dfo_js::round;
use dfo_motor::jsmath::{hypot3, max};

use crate::law::{CRIME_ASSAULT, CRIME_MURDER, DEFENDER_LEAVE_LEG_SECONDS, FRIGHTENED_RUN_SECONDS};

/// `POP_VISIBLE_RANGE` (townPopulation.js allowVisiblePopRange).
pub const POP_VISIBLE_RANGE: f64 = 120.0;
/// src/player/motor.js `FALL_DAMAGE_THRESHOLD` and `FALL_HP_PER_METRE`.
pub const FALL_DAMAGE_THRESHOLD: f64 = 5.0;
pub const FALL_HP_PER_METRE: f64 = 5.0;

/// `popAllowChange(dx, dz, viewYaw, dist)` (src/systems/town/townPopulation.js): a walker may go from the world beyond
/// the visible range or behind the player's view.
pub fn pop_allow_change(dx: f64, dz: f64, view_yaw: f64, dist: f64) -> bool {
    let ahead = dx * dfo_motor::jsmath::sin(view_yaw) + dz * dfo_motor::jsmath::cos(view_yaw);
    dist > POP_VISIBLE_RANGE || !(ahead > 0.0)
}

/// What a watchman holds as his target (`g.ai.target`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Target {
    #[default]
    None,
    Player,
    /// Another foe, and whether it is dead.
    Foe {
        dead: bool,
    },
}

/// One watchman's flags (the JS record's).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Watchman {
    /// `ai.feet` and `ai.height`.
    pub feet: [f64; 3],
    pub height: f64,
    pub dead: bool,
    /// A killed watchman's body still lies (a walk-away has none).
    pub corpse: bool,
    /// DISC19-F: the town's defender, the player's ally.
    pub defender: bool,
    /// WATCH-LEAVES: a defender stood down, walking off.
    pub leaving: bool,
    /// Set upon on his walk off.
    pub beset: bool,
    /// A raid's Standard-Bearer.
    pub raid_bearer: bool,
    /// PVP-GUARDS: a villain's hunter.
    pub hunter: bool,
    /// WERE-FRIGHT: running from a beast.
    pub fleeing: bool,
    /// `ai.isHostile`.
    pub hostile: bool,
    /// `entity.team === 'PlayerAlly'`.
    pub ally: bool,
    /// `ai.fleeLeft`: seconds of a run left.
    pub flee_left: f64,
    pub target: Target,
}

impl Watchman {
    /// A watchman as `spawnGuardAt` stands him: his feet a hair over `pos`, hostile, a defender on the player's team.
    pub fn stood(pos: [f64; 3], height: f64, defender: bool, hunter: bool, bearer: bool) -> Self {
        Watchman {
            feet: [pos[0], pos[1] + 0.1, pos[2]],
            height,
            dead: false,
            corpse: false,
            defender,
            leaving: false,
            beset: false,
            raid_bearer: bearer,
            hunter,
            fleeing: false,
            hostile: true,
            ally: defender,
            flee_left: 0.0,
            target: Target::None,
        }
    }

    /// `watchStands(g)`: the watch standing after the player - alive, the crime's (no defender, no fleer), hostile and
    /// not on the player's team.
    pub fn stands(&self) -> bool {
        !self.dead && !self.defender && !self.fleeing && self.hostile && !self.ally
    }
}

/// The frame's facts `update` reads before it drives the watch.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub dt: f64,
    /// `playerEntity.crimeCommitted` truthy, `playerEntity.arrested`, a transformed lycanthrope.
    pub crime: bool,
    pub arrested: bool,
    pub lycanthrope: bool,
    /// `playerEntity.haveShownSurrenderDialogue`.
    pub surrender_shown: bool,
    /// The host's streamed pixel now (`currentPixelKey()`).
    pub pixel: Option<String>,
}

/// What the frame's start did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FrameStart {
    /// Defenders turned into the crime's watch (the host seeds each one's pursuit of the player).
    pub enlisted: Vec<usize>,
    /// Watchmen who walked away (no body).
    pub walked: Vec<usize>,
    /// Clear the surrender dialogue's flag.
    pub surrender_reset: bool,
    /// The crime is clear: its charge and a slain watchman's refusal end (`chargedCrime = 0`, `watchSlain = false`).
    pub crime_clear: bool,
    /// The witnesses' countdown ran out here: the watch arrives on the ring (spawnCityGuards immediate, no pool).
    pub arrive: bool,
}

/// A stood-down defender's walk this frame (`update`'s leaving arm).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Walk {
    /// Not walking off.
    Not,
    /// Gone where nobody sees him go: no body.
    Gone,
    /// Set upon by a foe: he stands and fights.
    Beset,
    /// A new leg away from the player (`ai.flee(playerFeet, DEFENDER_LEAVE_LEG_SECONDS)`).
    Leg,
    /// Walking on.
    On,
}

/// A blow at the damage door, before the host's shield and health.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Blow {
    /// The player's own blow (`fromPlayer`), a peer's (`peer`).
    pub from_player: bool,
    pub peer: bool,
    /// A raid stands in this town (`raidHere()`).
    pub raid_here: bool,
    /// The villain's hunter mark on the struck entity (`entity.villainHunter`).
    pub hunter_mark: bool,
}

/// What the door made of a blow.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Struck {
    /// The damage that reaches the shield and health; `None`: the blow passes him by (a raid's defender).
    pub damage: Option<f64>,
    /// The player's hand on him (`handleAttackFromPlayer`): the area turns hostile first when he was not.
    pub turned: Option<Turned>,
}

/// `handleAttackFromPlayer`'s answer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Turned {
    /// Levy Assault (a blow on a defender, no crime held).
    pub assault: bool,
    /// Defenders enlisted into the crime's watch.
    pub enlisted: Vec<usize>,
    /// `makeAreaHostile()`: he was not hostile when struck.
    pub area_hostile: bool,
}

/// A watchman's death through the door.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Death {
    /// Report the player's kill (a set's "each kill").
    pub my_kill: bool,
    /// The body is stripped (a peer's kill, or a defender felled by no hand of the player's).
    pub stripped: bool,
    /// Murder, the Brotherhood's one, and the watch slain in this chase.
    pub murder: bool,
    /// `killedBy`: 0 the player, 1 a peer, 2 another.
    pub killed_by: u8,
}

/// The crime this module levies, by court.js's number.
pub fn crime_levied(death: &Death, turned: Option<&Turned>) -> Option<u32> {
    if death.murder {
        Some(CRIME_MURDER)
    } else if turned.is_some_and(|t| t.assault) {
        Some(CRIME_ASSAULT)
    } else {
        None
    }
}

/// The roster and its two clocks.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Watch {
    pub guards: Vec<Watchman>,
    /// `countdown`: the witnesses' seconds until the watch arrives, and where they were called.
    pub countdown: f64,
    pub countdown_location: Option<String>,
    /// Defenders still being minted, and summons waiting their turn (each a squad on its way).
    pub minting_defenders: usize,
    pub summons_waiting: usize,
}

impl Watch {
    /// `activeCount()`.
    pub fn active_count(&self) -> usize {
        self.guards.iter().filter(|g| !g.dead).count()
    }

    /// `anyWatchStanding()`: HowManyEnemiesOfType(Knight_CityWatch) without the pacified and the allied.
    pub fn any_watch_standing(&self) -> bool {
        self.guards.iter().any(Watchman::stands)
    }

    /// `defenderCount()`: the town's answer standing, minting or waiting - never one walking off, never a
    /// Standard-Bearer.
    pub fn defender_count(&self) -> usize {
        self.guards.iter().filter(|g| !g.dead && g.defender && !g.leaving && !g.raid_bearer).count()
            + self.minting_defenders
            + self.summons_waiting
    }

    /// `frighten(playerFeet)`: the crime's watch runs from a beast, and the countdown is called off. Answers who ran
    /// (the host starts each one's flight).
    pub fn frighten(&mut self) -> Vec<usize> {
        self.countdown = 0.0;
        let mut ran = Vec::new();
        for (i, g) in self.guards.iter_mut().enumerate() {
            if g.dead || g.defender || g.fleeing {
                continue;
            }
            g.flee_left = FRIGHTENED_RUN_SECONDS;
            g.fleeing = true;
            ran.push(i);
        }
        ran
    }

    /// `dismissDefenders()`: the defenders stand down and walk off; the Standard-Bearer holds. Answers how many.
    pub fn dismiss_defenders(&mut self) -> usize {
        let mut n = 0;
        for g in &mut self.guards {
            if g.dead || !g.defender || g.leaving || g.raid_bearer {
                continue;
            }
            g.leaving = true;
            g.target = Target::None;
            n += 1;
        }
        n
    }

    /// `recallDefender(g)`: one walking off turns back (the host sends him at the threat).
    pub fn recall(&mut self, i: usize) {
        let g = &mut self.guards[i];
        g.leaving = false;
        g.flee_left = 0.0;
    }

    /// `enlistDefender(g)`: a crime turns a defender into the crime's watch; false for the Standard-Bearer, who holds.
    pub fn enlist(&mut self, i: usize) -> bool {
        let g = &mut self.guards[i];
        if g.raid_bearer {
            return false;
        }
        g.defender = false;
        g.leaving = false;
        g.flee_left = 0.0;
        g.ally = false;
        g.hostile = true;
        true
    }

    /// PVP-GUARDS: the villain's hunters still standing (pvpGuardsHost.js `standing`); its `end` removes each.
    pub fn hunters(&self) -> Vec<usize> {
        (0..self.guards.len()).filter(|&i| self.guards[i].hunter && !self.guards[i].dead).collect()
    }

    /// `removeGuard(g)`: taken off the scene, no body.
    pub fn remove(&mut self, i: usize) {
        let g = &mut self.guards[i];
        if !g.dead {
            g.dead = true;
        }
    }

    /// CLIENT-DECIDES: src/scenes/cityGuards.js:1197 - the witnesses' countdown and the watch's walk-away.
    ///
    /// `update`'s start: the crime enlists the defenders, a clear crime (or an arrest) walks the watch away unless the
    /// player is a beast, the surrender flag resets once no watch stands, the crime's charge ends with it, and the
    /// witnesses' countdown runs - arriving only where it was called.
    pub fn begin_frame(&mut self, f: &Frame) -> FrameStart {
        let mut out = FrameStart::default();
        if f.crime {
            for i in 0..self.guards.len() {
                let g = &self.guards[i];
                if !g.dead && g.defender && self.enlist(i) {
                    out.enlisted.push(i);
                }
            }
        }
        if (!f.crime || f.arrested) && !f.lycanthrope {
            for (i, g) in self.guards.iter_mut().enumerate() {
                if !g.dead && !g.defender && !g.hunter {
                    g.dead = true;
                    out.walked.push(i);
                }
            }
        }
        out.surrender_reset = f.surrender_shown && !self.any_watch_standing();
        out.crime_clear = !f.crime;
        if self.countdown > 0.0 {
            self.countdown -= f.dt;
            out.arrive = self.countdown <= 0.0 && f.pixel == self.countdown_location;
        }
        out
    }

    /// `update`'s leaving arm for watchman `i`, before his AI steps: gone where no one sees, set upon, or a new leg.
    /// `view_yaw` `None` (or not finite): the host reads no view, and only the distance lets him go.
    pub fn walk_off(&mut self, i: usize, player_feet: [f64; 3], view_yaw: Option<f64>) -> Walk {
        let g = &mut self.guards[i];
        g.beset = false;
        if !g.leaving {
            return Walk::Not;
        }
        let (dx, dz) = (g.feet[0] - player_feet[0], g.feet[2] - player_feet[2]);
        let dist = hypot3(dx, g.feet[1] - player_feet[1], dz);
        let go = match view_yaw.filter(|y| y.is_finite()) {
            Some(yaw) => pop_allow_change(dx, dz, yaw, dist),
            None => dist > POP_VISIBLE_RANGE,
        };
        if go {
            g.dead = true;
            return Walk::Gone;
        }
        g.beset = matches!(g.target, Target::Foe { dead: false });
        if g.beset {
            g.flee_left = 0.0;
            Walk::Beset
        } else if !(g.flee_left > 0.0) {
            g.flee_left = DEFENDER_LEAVE_LEG_SECONDS;
            Walk::Leg
        } else {
            Walk::On
        }
    }

    /// After his AI stepped: a frightened watchman whose run is over is gone (no body).
    pub fn run_over(&mut self, i: usize) -> bool {
        let g = &mut self.guards[i];
        if g.fleeing && !(g.flee_left > 0.0) {
            g.dead = true;
            return true;
        }
        false
    }

    /// Whether watchman `i` swings at anything this frame: a fleer selects nothing, nor one walking off unless set upon.
    pub fn swings(&self, i: usize) -> bool {
        let g = &self.guards[i];
        !(g.fleeing || (g.leaving && !g.beset))
    }

    /// `update`'s prune: the dead with no body left are gone from the roster.
    pub fn prune(&mut self) {
        self.guards.retain(|g| !(g.dead && !g.corpse));
    }

    /// CLIENT-DECIDES: src/scenes/cityGuards.js:918 - handleAttackFromPlayer: Assault on a defender.
    ///
    /// `handleAttackFromPlayer(g)`: a blow on a defender is Assault (unless a crime is held) and enlists the whole
    /// squad; a watchman not hostile turns the area first; he turns on the player, off the player's team.
    pub fn attacked_by_player(&mut self, i: usize, crime_held: bool) -> Turned {
        let mut out = Turned::default();
        if self.guards[i].defender {
            out.assault = !crime_held;
            for k in 0..self.guards.len() {
                let d = &self.guards[k];
                if !d.dead && d.defender && self.enlist(k) {
                    out.enlisted.push(k);
                }
            }
        }
        let g = &mut self.guards[i];
        out.area_hostile = !g.hostile;
        g.hostile = true;
        g.ally = false;
        out
    }

    /// `damageGuard`'s door up to the health: a corpse takes nothing (`None` answer), a hunter takes his share, a
    /// raid's defender lets the player's blow pass, and the player's hand turns him.
    pub fn door(&mut self, i: usize, damage: f64, b: Blow, crime_held: bool) -> Option<Struck> {
        if self.guards[i].dead {
            return None;
        }
        let damage = hunter_taken(b.hunter_mark, damage);
        if b.from_player && !b.peer && self.guards[i].defender && b.raid_here {
            return Some(Struck { damage: None, turned: None });
        }
        let turned = b.from_player.then(|| self.attacked_by_player(i, crime_held));
        Some(Struck { damage: Some(damage), turned })
    }

    /// CLIENT-DECIDES: src/scenes/cityGuards.js:954 - damageGuard's death: Murder when the player's hand felled him.
    ///
    /// The death the door rings when his health falls to 0 or under.
    pub fn fell(&mut self, i: usize, b: Blow) -> Death {
        let g = &mut self.guards[i];
        g.dead = true;
        g.corpse = true;
        Death {
            my_kill: b.from_player && !b.peer,
            stripped: b.peer || (g.defender && !b.from_player),
            murder: b.from_player,
            killed_by: if b.peer {
                1
            } else if b.from_player {
                0
            } else {
                2
            },
        }
    }

    /// The watchmen a save keeps (`snapshotWorld`): the living crime watch - never a defender nor a fleer.
    pub fn saved(&self) -> Vec<usize> {
        (0..self.guards.len())
            .filter(|&i| !self.guards[i].dead && !self.guards[i].defender && !self.guards[i].fleeing)
            .collect()
    }
}

/// `update`'s fall arm: the damage a watchman's landing bills, `trunc(FALL_HP_PER_METRE * (fall - threshold))`.
pub fn fall_damage(landed_fall: f64) -> f64 {
    (FALL_HP_PER_METRE * (landed_fall - FALL_DAMAGE_THRESHOLD)).trunc()
}

/// ZONE-WATCH (spawnGuardAt): a watchman posted `k` times as strong - `(maxHealth, damageScale, healthMult)` from
/// his rolled ones, or `None` when `k` is not over 1 (a hunter is never scaled).
pub fn zone_watch(max_health: f64, damage_scale: f64, health_mult: Option<f64>, k: f64) -> Option<(f64, f64, f64)> {
    if !(k > 1.0) {
        return None;
    }
    let mh = max(1.0, round((if max_health == 0.0 || max_health.is_nan() { 1.0 } else { max_health }) * k));
    let ds = (if damage_scale.is_finite() && damage_scale > 0.0 { damage_scale } else { 1.0 }) * k;
    Some((mh, ds, health_mult.unwrap_or(1.0) * k))
}

/// `ledSync`'s health: the server's whole once, never raised after. `(maxHealth, health)` from the record's `k` and
/// `h`, `synced` whether a server health was taken before.
pub fn led_health(max_health: f64, health: f64, k: f64, h: f64, synced: bool) -> (f64, f64) {
    let mh = if k.is_finite() && k >= 1.0 { k } else { max_health };
    let hp = if h.is_finite() && (!synced || h < health) { dfo_motor::jsmath::min(h, mh) } else { health };
    (mh, hp)
}

/// `playerSpares(g)`: a defender under friendly protection, or any defender while a raid is on here.
pub fn player_spares(defender: bool, protection: bool, raid_here: bool) -> bool {
    defender && (protection || raid_here)
}

/// `playerSparesPerson(person)`: a raid here, or the protection in a fight.
pub fn player_spares_person(raid_here: bool, protection: bool, fight_here: bool) -> bool {
    raid_here || (protection && fight_here)
}
