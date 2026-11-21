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

/// A blow told up to the server (gsToldHost.js): the foe's number, the blow's kind and the health it took.
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    pub n: i64,
    pub kind: String,
    pub taken: f64,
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
            self.told.push(Told { n: dungeon_led_number(f.seq), kind: kind.to_owned(), taken: damage });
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
        assert_eq!(led.told, vec![Told { n: 5, kind: "fall".into(), taken: 6.0 }]);
        let mut seen = 0.0;
        led.land(&f, || seen = 1.0);
        assert_eq!(seen, 1.0);
        led.step(None, false);
        assert_eq!((led.kept(&f, 3.0, "melee", true, false), led.feet()), (3.0, Some([1.0, 0.0, 2.0])), "door gone");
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
