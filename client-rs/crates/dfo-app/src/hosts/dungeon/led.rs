//! The dungeon's own loose foes as a pool of the held-foe door (src/scenes/gsDungeonLed.js `createDungeonLed`): which
//! foes are the pool's, their numbers on the dungeon's lane, whether the game server holds one, and the damage this
//! client's copy of a held foe keeps of a blow it resolved (none: the server's numbers are whole). Each frame it is
//! stepped with the player's feet and asks the served doors whether the server holds foes here.
//!
//! The door's own traffic (its swing, maul, body and told frames, src/systems/ledDoor.js's host) is the game server
//! socket's: a told blow is queued here for it to say.

use std::collections::HashSet;

use crate::host::doors::led_number_of;

type V3 = [f64; 3];

/// What the pool reads of a dungeon foe.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LedFoe {
    /// Its number on the dungeon's own lane (`_ownSeq`, or the owner's `_ownI` on a puppet).
    pub seq: i64,
    /// Stood loose by this page (`_loose`): a quest's, an ambush, a pack, a vault's guards, a summon.
    pub loose: bool,
    /// The party member whose foe this puppet is (`_ownFrom`).
    pub own_from: Option<String>,
    pub dead: bool,
}

/// `looseStand(f)`: one of this page's own loose stands.
pub fn loose_stand(f: &LedFoe) -> bool {
    f.loose && f.own_from.is_none()
}

/// `dungeonLedNumber(seq)`: a foe's ask number, the same on its owner's page and a puppet's.
pub fn dungeon_led_number(seq: i64) -> i64 {
    led_number_of(seq)
}

/// `pool.puppetOf(owner, n, dead)`: my puppet of party member `owner`'s foe numbered `n`, standing or fallen.
pub fn puppet_of<'a>(foes: &'a [LedFoe], owner: &str, n: i64, dead: bool) -> Option<&'a LedFoe> {
    foes.iter().find(|f| f.own_from.as_deref() == Some(owner) && dungeon_led_number(f.seq) == n && f.dead == dead)
}

/// A held foe's health as the server's row says it (`pool.sync`'s numbers).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Synced {
    pub max: f64,
    pub health: f64,
    /// The row says it died: its fall lands (`ledDeathBlow`) - by a peer's hand, or by mine.
    pub dies: Option<(bool, bool)>,
}

/// `pool.sync(f, r, byOther, mine)`: the row `r`'s `k` (its most) and `h` (its health, taken only downward once the
/// server has spoken, `seen`), and `d` 1 its death. None for a puppet, a fallen foe or one with no body.
pub fn sync(
    f: &LedFoe,
    max: f64,
    health: f64,
    seen: bool,
    r: &serde_json::Value,
    by_other: bool,
    mine: bool,
) -> Option<Synced> {
    if f.own_from.is_some() || f.dead {
        return None;
    }
    let n = |k: &str| r.get(k).and_then(serde_json::Value::as_f64).filter(|v| v.is_finite());
    let max = n("k").filter(|k| *k >= 1.0).unwrap_or(max);
    let health = match n("h") {
        Some(h) if !seen || h < health => h.min(max),
        _ => health,
    };
    let dies = (n("d") == Some(1.0)).then_some((by_other, mine));
    Some(Synced { max, health, dies })
}

/// A blow told up to the server (gsToldHost.js): the foe's number, the blow's kind and the health it took, and what
/// `tell` reads beyond them: the striker (an own companion's blow goes up as `ally`), the door's word of the blow, the
/// cause the pool named, where the foe stands in the room and its facing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Told {
    pub n: i64,
    pub kind: String,
    pub taken: f64,
    pub striker: Option<dfo_rulesg::gs_foe_casts::Companion>,
    pub how: Option<dfo_wire::gs::pure::How>,
    pub cause: Option<dfo_rulesy::gs_told::Cause>,
    pub at: Option<[f64; 3]>,
    pub yaw: f64,
    /// The companion's blow was asked of the server as it came due.
    pub asked: bool,
}

/// The pool's door while the server holds foes in this dungeon.
#[derive(Default)]
pub struct DungeonLed {
    feet: Option<V3>,
    /// The server holds foes here (ledDoorOf answered a door this frame).
    door: bool,
    /// The numbers the server holds (its hold word).
    held: HashSet<i64>,
    /// The number a blow of the server's is landing on.
    landing: Option<i64>,
    /// Blows told this frame, for the game server's socket.
    pub told: Vec<Told>,
}

impl DungeonLed {
    /// `pool.list()`: my loose stands and my puppets of a party member's.
    pub fn list<'a>(&self, foes: &'a [LedFoe]) -> Vec<&'a LedFoe> {
        foes.iter().filter(|f| f.loose || f.own_from.is_some()).collect()
    }

    /// The server's word that it holds (or lets go) a foe by its number.
    pub fn hold(&mut self, n: i64, on: bool) {
        if on {
            self.held.insert(n);
        } else {
            self.held.remove(&n);
        }
    }

    /// `held(f)`: whether the server holds `f`.
    pub fn held(&self, f: &LedFoe) -> bool {
        self.door && self.held.contains(&dungeon_led_number(f.seq))
    }

    /// Whether the server holds the foe of led number `n` (a maul's verdict names its foes so).
    pub fn holds(&self, n: i64) -> bool {
        self.door && self.held.contains(&n)
    }

    /// `mine(f)`: my own foe the server holds, with no blow of the server's landing on it now.
    fn mine(&self, f: &LedFoe) -> bool {
        let n = dungeon_led_number(f.seq);
        self.landing != Some(n) && f.own_from.is_none() && self.held(f)
    }

    /// `flown`: a player's shaft or spell on my own held foe, which the server flies and lands.
    pub fn flown(&self, f: &LedFoe, from_player: bool, kind: &str) -> bool {
        from_player && (kind == "arrow" || kind == "spell") && self.mine(f)
    }

    /// `kept(f, damage, kind, ..)`: the damage this copy of `f` takes of a blow it resolved. None on my held foe: a
    /// flown blow is the server's, any other is told up. `power` is a power's own blow (toldCause 'power').
    pub fn kept(&mut self, f: &LedFoe, damage: f64, kind: &str, from_player: bool, power: bool) -> f64 {
        if !power && self.flown(f, from_player, kind) {
            return 0.0;
        }
        if damage > 0.0 && self.mine(f) {
            let fall = kind == "fall";
            let how = dfo_wire::gs::pure::How { from_player, ..Default::default() };
            let cause = if power {
                Some(dfo_rulesy::gs_told::Cause::Power)
            } else {
                fall.then_some(dfo_rulesy::gs_told::Cause::Fall)
            };
            let n = dungeon_led_number(f.seq);
            self.told.push(Told { n, kind: kind.to_owned(), taken: damage, how: Some(how), cause, ..Told::default() });
            return 0.0;
        }
        damage
    }

    /// `pool.land`: a blow the server rolled lands on my foe `f`; while it lands, the foe is not "mine" to tell.
    pub fn land(&mut self, f: &LedFoe, apply: impl FnOnce()) {
        self.landing = Some(dungeon_led_number(f.seq));
        apply();
        self.landing = None;
    }

    /// `step(playerFeet)`: each frame of the dungeon, with the served doors' word on this room.
    pub fn step(&mut self, feet: Option<V3>, served_here: bool) {
        if feet.is_some() {
            self.feet = feet;
        }
        self.door = served_here;
        if !served_here {
            self.held.clear();
        }
        self.told.clear();
    }

    /// Where the player last stood, as the server's blows at him are rolled from.
    pub fn feet(&self) -> Option<V3> {
        self.feet
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn foe(seq: i64, loose: bool, own: Option<&str>) -> LedFoe {
        LedFoe { seq, loose, own_from: own.map(str::to_owned), dead: false }
    }

    #[test]
    fn a_held_foe_keeps_no_damage_and_the_blow_is_told() {
        let mut led = DungeonLed::default();
        let f = foe(4, true, None);
        led.step(Some([1.0, 0.0, 2.0]), true);
        assert_eq!(led.kept(&f, 10.0, "melee", true, false), 10.0, "not held yet");
        led.hold(dungeon_led_number(4), true);
        assert_eq!(led.kept(&f, 10.0, "arrow", true, false), 0.0, "flown");
        assert!(led.told.is_empty());
        assert_eq!(led.kept(&f, 6.0, "fall", false, false), 0.0);
        assert_eq!((led.told[0].n, led.told[0].kind.as_str(), led.told[0].taken), (5, "fall", 6.0));
        let mut seen = 0.0;
        led.land(&f, || seen = 1.0);
        assert_eq!(seen, 1.0);
        led.step(None, false);
        assert_eq!((led.kept(&f, 3.0, "melee", true, false), led.feet()), (3.0, Some([1.0, 0.0, 2.0])), "door gone");
    }

    #[test]
    fn a_row_syncs_health_downward_and_lands_a_death() {
        let f = foe(3, true, None);
        let s = sync(&f, 40.0, 30.0, true, &serde_json::json!({ "k": 50, "h": 35 }), false, true).unwrap();
        assert_eq!((s.max, s.health, s.dies), (50.0, 30.0, None), "once spoken, health only goes down");
        let s = sync(&f, 40.0, 30.0, false, &serde_json::json!({ "h": 99, "d": 1 }), true, false).unwrap();
        assert_eq!((s.health, s.dies), (40.0, Some((true, false))), "held to its most; the death lands");
        assert!(sync(&foe(3, false, Some("p")), 1.0, 1.0, false, &serde_json::json!({}), false, false).is_none());
        let foes = [foe(7, false, Some("p")), foe(7, false, Some("q"))];
        assert_eq!(puppet_of(&foes, "q", dungeon_led_number(7), false), Some(&foes[1]));
    }

    #[test]
    fn the_pool_is_my_loose_stands_and_my_puppets() {
        let led = DungeonLed::default();
        let foes = [foe(1, false, None), foe(2, true, None), foe(3, false, Some("p"))];
        assert_eq!(led.list(&foes).len(), 2);
        assert!(loose_stand(&foes[1]) && !loose_stand(&foes[2]));
        assert_eq!(dungeon_led_number(32767), 1);
    }
}
