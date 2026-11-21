//! Whom a foe targets and where it aims: src/characters/enemy/enemyTargets.js.
//!
//! CLIENT-DECIDES: `get_targets` picks a page-hosted foe's target (src/characters/enemy/enemyTargets.js:198); the server would need the
//! foe's candidates, their teams and its own line-of-sight test to pick it. The classic tick around it
//! (`runTargetMachine`) mutates the host's foe objects in place and stays with the host port.

use crate::shared::jsmath;
use dfo_motor::motor::CAPSULE_HEIGHT;

/// `MOBILE_TEAMS`, index = DFU's enum value.
pub const MOBILE_TEAMS: [&str; 22] = [
    "PlayerEnemy",
    "PlayerAlly",
    "Vermin",
    "Spriggans",
    "Bears",
    "Tigers",
    "Spiders",
    "Orcs",
    "Centaurs",
    "Werecreatures",
    "Nymphs",
    "Aquatic",
    "Harpies",
    "Undead",
    "Giants",
    "Scorpions",
    "Magic",
    "Daedra",
    "Dragonlings",
    "KnightsAndMages",
    "Criminals",
    "CityWatch",
];

pub const COMPANION_ASSIST_PRIORITY: f64 = 20.0;
pub const STAR_HUNT_PRIORITY: f64 = 40.0;
pub const RAID_GOAL_PRIORITY: f64 = 40.0;
pub const ARROW_ORIGIN_FORWARD: f64 = 0.6;
pub const ARROW_ORIGIN_HEIGHT_DIVISOR: f64 = 3.0;
pub const ARROW_CROUCH_DIP: f64 = 0.05;

/// `staticTeamOf(mobileType)`: the base table's team (src/characters/enemy/enemyBasics.js); a mod's kind the dex adds reads PlayerEnemy
/// here, so a caller holding the dex's row passes its team instead.
pub fn static_team_of(mobile_type: i64) -> &'static str {
    match mobile_type {
        0 | 3 => "Vermin",
        1 | 22 | 35..=38 => "Magic",
        2 => "Spriggans",
        4 => "Bears",
        5 => "Tigers",
        6 => "Spiders",
        7 | 12 | 21 | 24 => "Orcs",
        8 => "Centaurs",
        9 | 14 => "Werecreatures",
        10 => "Nymphs",
        11 | 41 | 42 => "Aquatic",
        13 => "Harpies",
        15 | 17 | 18 | 19 | 23 | 28 | 30 | 32 | 33 => "Undead",
        16 => "Giants",
        20 => "Scorpions",
        25 | 26 | 27 | 29 | 31 => "Daedra",
        34 | 40 => "Dragonlings",
        133 | 135 | 136 | 138 | 139 | 143 => "Criminals",
        128..=132 | 134 | 137 | 140..=142 | 144 | 145 => "KnightsAndMages",
        146 => "CityWatch",
        _ => "PlayerEnemy",
    }
}

/// A target on the wire (`wireRecipient`): "." the local player, a peer's id, "" none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Recipient<'a> {
    Nobody,
    LocalPlayer,
    Peer(&'a str),
    Foe,
}

/// `wireRecipient(t)`.
pub fn wire_recipient(t: Recipient<'_>) -> &str {
    match t {
        Recipient::Peer(id) => id,
        Recipient::LocalPlayer => ".",
        Recipient::Nobody | Recipient::Foe => "",
    }
}

/// `bumpAtkCount(a, ranged)`: the count in the high bits, the ranged bit low.
pub fn bump_atk_count(a: f64, ranged: bool) -> i32 {
    let c = crate::shared::to_i32(a) >> 1;
    (c.wrapping_add(1) << 1) | ranged as i32
}

/// `targetPriority(targetHasNoTarget, seen, distance)`.
pub fn target_priority(no_target: bool, seen: bool, distance: f64) -> f64 {
    let mut p = 0.0;
    if no_target {
        p += 5.0;
    }
    if seen {
        p += 10.0;
    }
    p + jsmath::max(0.0, 30.0 - distance)
}

/// A bout tag (`entity.bout`, the player's `setPlayerBout`): ids compare as strings, sides as Int32.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bout {
    pub id: String,
    pub side: f64,
    pub out: bool,
    pub hold: bool,
}

/// `boutGate(self, c, isPlayer, playerBout)` given both sides' bouts: `Some(true)` a bout's pair, `Some(false)`
/// never, `None` the classic chain decides.
pub fn bout_gate(own: Option<&Bout>, theirs: Option<&Bout>) -> Option<bool> {
    match (own, theirs) {
        (None, None) => None,
        (Some(a), Some(b)) => {
            if a.id != b.id || a.out || b.out || a.hold || b.hold {
                Some(false)
            } else {
                Some(crate::shared::to_i32(a.side) != crate::shared::to_i32(b.side))
            }
        }
        _ => Some(false),
    }
}

/// Whom a candidate foe is itself after, as seen from the foe choosing (`targetAi.target`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TargetOf {
    #[default]
    Nobody,
    /// A player (the local one or a peer).
    Player,
    /// A companion (its `companion` set).
    Companion,
    /// The foe that is choosing.
    Chooser,
    /// Any other foe.
    Other,
}

/// The entity fields the target chain reads (`entity.*`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TeamEntity {
    /// The live team (`entity.team`); `None` reads PlayerEnemy where the JS defaults it.
    pub team: Option<String>,
    /// `mobileTeamOf(entity)`: `mobileTeam ?? basics.team ?? 'PlayerEnemy'`.
    pub mobile_team: Option<String>,
    pub suppress_infighting: bool,
    /// `campId`, as a string (`None`: null).
    pub camp_id: Option<String>,
    pub is_class: bool,
    pub spells: usize,
    pub bout: Option<Bout>,
}

impl TeamEntity {
    fn mobile(&self) -> &str {
        self.mobile_team.as_deref().unwrap_or("PlayerEnemy")
    }
}

/// A foe's own AI fields the chain reads (`c.ai`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FoeAi {
    pub is_hostile: bool,
    pub target: TargetOf,
    pub feet: Option<[f64; 3]>,
    pub height: Option<f64>,
    pub centre_offset: Option<f64>,
    pub would_be_spawned: bool,
}

/// What a candidate is.
#[derive(Clone, Debug, PartialEq)]
pub enum Who {
    /// The local player (`PLAYER_TARGET`): measured at the caller's feet and height.
    LocalPlayer,
    /// A peer: its own feet, height and bout.
    Peer { feet: Option<[f64; 3]>, height: Option<f64>, bout: Option<Bout> },
    /// A foe (or a townsperson, a star, a raid's goal): its entity and AI.
    Foe { entity: Option<TeamEntity>, ai: FoeAi },
}

/// One candidate of the target chain, or the foe choosing (`self`).
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub who: Who,
    /// The chooser itself in the list (skipped by identity).
    pub is_self: bool,
    pub yielded: bool,
    pub executing: bool,
    pub sparing: bool,
    pub leaving: bool,
    pub civilian: bool,
    pub star_ward: bool,
    /// The star's site (`site`), a ward's own.
    pub site: Option<String>,
    pub raid_goal: Option<String>,
    pub companion: bool,
    pub is_quest_foe: bool,
    pub quest_attackable: bool,
}

impl Candidate {
    /// A plain candidate of `who`, every flag off.
    pub fn new(who: Who) -> Self {
        Self {
            who,
            is_self: false,
            yielded: false,
            executing: false,
            sparing: false,
            leaving: false,
            civilian: false,
            star_ward: false,
            site: None,
            raid_goal: None,
            companion: false,
            is_quest_foe: false,
            quest_attackable: false,
        }
    }
}

/// The foe choosing (`self` in getTargets): its own entity and AI and the fields only a chooser carries.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chooser {
    pub entity: Option<TeamEntity>,
    pub ai: FoeAi,
    pub companion: bool,
    pub is_quest_foe: bool,
    pub quest_attackable: bool,
    /// `caster` truthy.
    pub caster: bool,
    /// `mobile.basics.hasRangedAttack1`.
    pub ranged: bool,
    pub star_site: Option<String>,
    pub star_turned: bool,
    pub raid_key: Option<String>,
    pub raid_turned: bool,
}

/// `huntsCivilians(self)`.
pub fn hunts_civilians(s: &Chooser) -> bool {
    if !s.ai.is_hostile || s.is_quest_foe || s.companion {
        return false;
    }
    let e = s.entity.as_ref();
    let team = e.and_then(|e| e.team.as_deref());
    let mobile = e.map_or("PlayerEnemy", |e| e.mobile());
    if team == Some("PlayerAlly") || mobile == "PlayerAlly" || mobile == "CityWatch" || e.is_some_and(|e| e.is_class) {
        return false;
    }
    if s.caster || e.is_some_and(|e| e.spells > 0) {
        return false;
    }
    !s.ranged
}

/// `huntsStar(self, ward)`.
pub fn hunts_star(s: &Chooser, ward_site: Option<&str>) -> bool {
    s.star_site.is_some() && s.star_site.as_deref() == ward_site && hunts_civilians(s)
}

/// The chain's options (getTargets' third argument).
#[derive(Clone, Debug, PartialEq)]
pub struct TargetOpts {
    pub no_target_mode: bool,
    pub drop_local: bool,
    pub infighting: bool,
    pub player_height: f64,
    pub player_bout: Option<Bout>,
}

impl Default for TargetOpts {
    fn default() -> Self {
        Self {
            no_target_mode: false,
            drop_local: false,
            infighting: true,
            player_height: CAPSULE_HEIGHT,
            player_bout: None,
        }
    }
}

/// getTargets' answer: the winner's index in the walk (`candidates`, the local player appended last when the list
/// does not hold it), whether it was seen, its distance, and `sawSecondaryTarget`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Picked {
    pub target: Option<usize>,
    pub in_sight: bool,
    pub distance: f64,
    pub saw_secondary: bool,
}

/// `getTargets(self, candidates, playerFeet, opts)`. `see(index, targetFeet, targetHeight, distance)` is the host's
/// `canSeeTarget` for the walk's candidate at `index`. A list without `Who::LocalPlayer` has the player appended.
pub fn get_targets(
    me: &Chooser,
    candidates: &[Candidate],
    player_feet: Option<[f64; 3]>,
    o: &TargetOpts,
    see: &mut dyn FnMut(usize, [f64; 3], f64, f64) -> bool,
) -> Picked {
    let local = Candidate::new(Who::LocalPlayer);
    let appended = !candidates.iter().any(|c| c.who == Who::LocalPlayer);
    let walk: Vec<&Candidate> = candidates.iter().chain(appended.then_some(&local)).collect();
    let ai = &me.ai;
    let self_team = me.entity.as_ref().and_then(|e| e.team.as_deref()).unwrap_or("PlayerEnemy");
    let self_mobile = me.entity.as_ref().map_or("PlayerEnemy", |e| e.mobile());
    let self_bout = me.entity.as_ref().and_then(|e| e.bout.as_ref());
    let (mut best, mut best_p, mut second_p) = (None, -1.0, -1.0);
    let (mut saw_sel, mut saw_sec, mut sel_dist) = (false, false, 0.0);
    for (i, c) in walk.iter().enumerate() {
        let (is_player, entity, tai) = match &c.who {
            Who::LocalPlayer | Who::Peer { .. } => (true, None, None),
            Who::Foe { entity, ai } => (false, entity.as_ref(), Some(ai)),
        };
        if c.is_self {
            continue;
        }
        if !is_player && (c.yielded || c.executing || c.sparing || c.leaving) {
            continue;
        }
        let civilian = !is_player && c.civilian;
        if civilian && !hunts_civilians(me) {
            continue;
        }
        let star = !is_player && c.star_ward;
        if star && !hunts_star(me, c.site.as_deref()) {
            continue;
        }
        let goal = !is_player
            && !me.raid_turned
            && me.raid_key.is_some()
            && c.raid_goal.as_deref() == me.raid_key.as_deref()
            && ai.is_hostile;
        let theirs = match &c.who {
            Who::LocalPlayer => o.player_bout.as_ref(),
            Who::Peer { bout, .. } => bout.as_ref(),
            Who::Foe { .. } => entity.and_then(|e| e.bout.as_ref()),
        };
        let bout = bout_gate(self_bout, theirs);
        if bout == Some(false) {
            continue;
        }
        if bout != Some(true) && !civilian && !star && !goal {
            if (o.no_target_mode || !ai.is_hostile || self_mobile == "PlayerAlly" || me.companion) && is_player {
                continue;
            }
            if o.drop_local && c.who == Who::LocalPlayer {
                continue;
            }
            let t_team = entity.and_then(|e| e.team.as_deref());
            if !ai.is_hostile && t_team == Some("PlayerAlly") {
                continue;
            }
            if self_team == "PlayerAlly" && !is_player && tai.is_some_and(|t| !t.is_hostile) {
                continue;
            }
            let self_suppress = me.entity.as_ref().is_some_and(|e| e.suppress_infighting);
            if is_player && self_team == "PlayerAlly" {
                continue;
            } else if let Some(te) = entity.filter(|te| o.infighting && !self_suppress && !te.suppress_infighting) {
                if te.team.as_deref() == Some(self_team) {
                    continue;
                }
                let camp = me.entity.as_ref().and_then(|e| e.camp_id.as_deref());
                if camp.is_some() && te.camp_id.as_deref() == camp {
                    continue;
                }
            } else if !is_player && self_mobile != "PlayerAlly" && !(c.companion && ai.is_hostile) {
                continue;
            }
            if me.companion && (c.companion || t_team == Some("PlayerAlly")) {
                continue;
            }
            if c.companion && self_team == "PlayerAlly" {
                continue;
            }
            if me.is_quest_foe && !me.quest_attackable && !is_player && !c.companion {
                continue;
            }
            if tai.is_some() && c.is_quest_foe && !c.quest_attackable && !me.companion {
                continue;
            }
        }
        let (t_feet, t_height, t_off) = match &c.who {
            Who::LocalPlayer => match player_feet {
                Some(f) => (f, o.player_height, o.player_height / 2.0),
                None => continue,
            },
            Who::Peer { feet, height, .. } => match feet.or(player_feet) {
                Some(f) => {
                    let h = height.unwrap_or(o.player_height);
                    (f, h, h / 2.0)
                }
                None => continue,
            },
            Who::Foe { ai: t, .. } => match t.feet {
                Some(f) => {
                    // canSeeTarget's default stands in for a missing height
                    let h = t.height.unwrap_or(CAPSULE_HEIGHT);
                    (f, h, t.centre_offset.unwrap_or(t.height.unwrap_or(CAPSULE_HEIGHT) / 2.0))
                }
                None => continue,
            },
        };
        let Some(feet) = ai.feet else { continue };
        let s_off = ai.centre_offset.unwrap_or(ai.height.unwrap_or(CAPSULE_HEIGHT) / 2.0);
        let distance =
            jsmath::hypot3(t_feet[0] - feet[0], (t_feet[1] + t_off) - (feet[1] + s_off), t_feet[2] - feet[2]);
        let seen = see(i, t_feet, t_height, distance);
        if tai.is_some_and(|t| !t.would_be_spawned) && !seen {
            continue;
        }
        let no_target = tai.is_some_and(|t| t.target == TargetOf::Nobody) && !civilian && !star;
        let mut p = target_priority(no_target, seen, distance);
        if star && !me.star_turned {
            p += STAR_HUNT_PRIORITY;
        }
        if goal {
            p += RAID_GOAL_PRIORITY;
        }
        if me.companion
            && tai.is_some_and(|t| matches!(t.target, TargetOf::Player | TargetOf::Companion | TargetOf::Chooser))
        {
            p += COMPANION_ASSIST_PRIORITY;
        }
        if p > best_p {
            second_p = best_p;
            best_p = p;
            saw_sec = saw_sel;
            saw_sel = seen;
            sel_dist = distance;
            best = Some(i);
        } else if p > second_p {
            saw_sec = seen;
            second_p = p;
        }
    }
    Picked { target: best, in_sight: saw_sel, distance: sel_dist, saw_secondary: saw_sec }
}

/// `targetAimPoint(target, playerFeet, playerHeight)` for a player (local or a peer at `peer_feet`).
pub fn player_aim_point(feet: Option<[f64; 3]>, height: f64) -> Option<[f64; 3]> {
    feet.map(|f| [f[0], f[1] + height / 2.0, f[2]])
}

/// `enemyTransformPoint(ai)` (and `targetAimPoint` for a foe): feet lifted by the sprite's centre.
pub fn enemy_transform_point(
    feet: Option<[f64; 3]>,
    height: Option<f64>,
    centre_offset: Option<f64>,
) -> Option<[f64; 3]> {
    let f = feet?;
    Some([f[0], f[1] + centre_offset.unwrap_or(height.unwrap_or(CAPSULE_HEIGHT) / 2.0), f[2]])
}

/// `enemyArrowOrigin(ai)`: where a foe's arrow leaves its bow.
pub fn enemy_arrow_origin(
    feet: Option<[f64; 3]>,
    height: Option<f64>,
    centre_offset: Option<f64>,
    yaw: Option<f64>,
) -> Option<[f64; 3]> {
    let f = feet?;
    let h = height.unwrap_or(CAPSULE_HEIGHT);
    let centre = centre_offset.unwrap_or(h / 2.0);
    let yaw = yaw.unwrap_or(0.0);
    Some([
        f[0] + jsmath::sin(yaw) * ARROW_ORIGIN_FORWARD,
        f[1] + centre + h / ARROW_ORIGIN_HEIGHT_DIVISOR,
        f[2] + jsmath::cos(yaw) * ARROW_ORIGIN_FORWARD,
    ])
}

/// `|| 1` on a length.
fn or1(l: f64) -> f64 {
    if l == 0.0 || l.is_nan() {
        1.0
    } else {
        l
    }
}

/// `missileAimDirection(from, aimPoint)`.
pub fn missile_aim_direction(from: [f64; 3], aim: [f64; 3]) -> [f64; 3] {
    let d = [aim[0] - from[0], aim[1] - from[1], aim[2] - from[2]];
    let l = or1(jsmath::hypot3(d[0], d[1], d[2]));
    [d[0] / l, d[1] / l, d[2] / l]
}

/// `arrowAimDirection(casterTransform, aimPoint, { targetIsPlayer, playerCrouching })`: the dip after the normalise.
pub fn arrow_aim_direction(
    from: Option<[f64; 3]>,
    aim: Option<[f64; 3]>,
    target_is_player: bool,
    crouching: bool,
) -> Option<[f64; 3]> {
    let mut d = missile_aim_direction(from?, aim?);
    if target_is_player && crouching {
        d[1] -= ARROW_CROUCH_DIP;
    }
    Some(d)
}
