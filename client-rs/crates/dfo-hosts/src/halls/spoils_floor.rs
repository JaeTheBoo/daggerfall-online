//! src/scenes/spoilsPool.js, its floor's display: the pieces leave on their schedule, fly with the thrown torch's physics
//! (dfo-scene gate::spew), clatter and rest; a resting piece is a press target with its name, a Rare-or-better one
//! lights, and each stands in its tier's loot line. The roll, the device records, the spent word, the pack and the
//! mailbox are the rule thread's (see the report's flagged list).

use super::sd_end::RAY_DISTANCE;
use crate::marks::Rarity;
use dfo_scene::gate::spew::{fly_spew, Flight, Hit, Piece};

/// An item's picture stands this many metres a texel tall, and never taller than the most.
pub const SPOILS_ICON_M_PER_PX: f64 = 0.022;
pub const SPOILS_ICON_MAX_M: f64 = 1.1;
/// The port's own pseudo-archive the pieces' pictures are uploaded under.
pub const SPOILS_ICON_ARCHIVE: u32 = 38121;
/// The press keys, and the box about a resting piece (half-width, least height) (m).
pub const SPOIL_KEY: &str = "spoil:";
pub const SPOIL_GOLD_KEY: &str = "spoilGold:";
pub const SPOIL_BOX_HALF_M: f64 = 0.45;
pub const SPOIL_BOX_MIN_H: f64 = 0.5;
/// src/player/activate.js TREASURE_ACTIVATION_DISTANCE: a piece is taken this near.
pub const TREASURE_ACTIVATION_DISTANCE: f64 = 128.0 * 0.025;
/// The glow rises over this long once a piece rests (ms).
pub const SPOILS_RISE_MS: f64 = 400.0;
/// A Rare-or-better resting piece's light: its reach, its strength and how high over the piece.
pub const SPOILS_LIGHT_RANGE: f64 = 5.0;
pub const SPOILS_LIGHT_K: f64 = 1.3;
pub const SPOILS_LIGHT_UP: f64 = 0.6;
/// The clatter's and the rare chime's reach (m).
pub const SPOILS_DROP_REACH_M: f64 = 24.0;
pub const SPOILS_CHIME_REACH_M: f64 = 30.0;

type V3 = [f64; 3];

/// iconSize: a picture's size on the floor (w, h metres) from its texels, its own aspect, the most on its longer side.
pub fn icon_size(width: f64, height: f64) -> (f64, f64) {
    let k = SPOILS_ICON_M_PER_PX.min(SPOILS_ICON_MAX_M / 1f64.max(width).max(height));
    (1f64.max(width) * k, 1f64.max(height) * k)
}

/// One piece on the floor. `tier` None stands as Common; `h` its picture's height once loaded (0 before).
#[derive(Clone, Debug)]
pub struct FloorPiece {
    pub fly: Piece,
    /// When it leaves, ms after the spew began.
    pub leave_at: f64,
    pub gold: bool,
    pub tier: Option<Rarity>,
    pub h: f64,
    pub left: bool,
    pub rest_at: f64,
    pub taken: bool,
}
impl FloorPiece {
    fn shines(&self) -> bool {
        self.tier.is_some_and(|t| t >= Rarity::Rare)
    }
    fn resting(&self) -> bool {
        !self.taken && self.left && self.fly.rest
    }
}

/// What a frame did that is heard or seen once.
#[derive(Clone, Debug, PartialEq)]
pub enum SpoilEvent {
    /// The torch's drop clip at the piece (a bounce or its rest), reach SPOILS_DROP_REACH_M.
    Clatter(V3),
    /// The rare chime (SOUND.MakeItem) as a Rare-or-better piece rests, reach SPOILS_CHIME_REACH_M.
    Chime(V3),
    /// A piece came to rest: the court's sparks.
    Rest { at: V3, tier: Option<Rarity>, gold: bool },
}

/// A press target over a resting piece (the loot piles' shape).
#[derive(Clone, Debug, PartialEq)]
pub struct SpoilTarget {
    pub key: String,
    pub min: V3,
    pub max: V3,
    pub distance: f64,
    pub reach: f64,
}
/// A resting Rare-or-better piece's light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpoilLight {
    pub at: V3,
    pub range: f64,
    pub color: [f64; 3],
}
/// A loot line out of the top of a resting piece.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpoilLine {
    pub root: V3,
    pub tier: Option<Rarity>,
    pub alpha: f64,
}

/// The floor: the spew's start, the last frame and its pieces.
#[derive(Clone, Debug, Default)]
pub struct SpoilsFloor {
    pub t0: f64,
    pub last_t: f64,
    pub pieces: Vec<FloorPiece>,
}
impl SpoilsFloor {
    /// One frame at `t` (ms): each piece leaves on its schedule, flies over `ray` and rests where it lands.
    pub fn frame(&mut self, t: f64, ray: &dyn Fn(V3, V3, f64) -> Hit) -> Vec<SpoilEvent> {
        let dt = ((t - self.last_t) / 1000.0).clamp(0.0, 0.1);
        self.last_t = t;
        let mut out = Vec::new();
        for f in self.pieces.iter_mut().filter(|f| !f.taken) {
            if !f.left {
                if t - self.t0 < f.leave_at {
                    continue;
                }
                f.left = true;
            }
            if f.fly.rest {
                continue;
            }
            if matches!(fly_spew(&mut f.fly, dt, ray), Flight::Bounce | Flight::Rest) {
                out.push(SpoilEvent::Clatter(f.fly.pos));
            }
            if f.fly.rest {
                f.rest_at = t;
                if f.shines() {
                    out.push(SpoilEvent::Chime(f.fly.pos));
                }
                out.push(SpoilEvent::Rest { at: f.fly.pos, tier: f.tier, gold: f.gold });
            }
        }
        out
    }
    /// The resting pieces as the ray sees them: a box over each picture, keyed by its index.
    pub fn targets(&self) -> Vec<SpoilTarget> {
        let h = |f: &FloorPiece| SPOIL_BOX_MIN_H.max(f.h);
        (self.pieces.iter().enumerate().filter(|(_, f)| f.resting()))
            .map(|(i, f)| {
                let [x, y, z] = f.fly.pos;
                SpoilTarget {
                    key: format!("{}{i}", if f.gold { SPOIL_GOLD_KEY } else { SPOIL_KEY }),
                    min: [x - SPOIL_BOX_HALF_M, y, z - SPOIL_BOX_HALF_M],
                    max: [x + SPOIL_BOX_HALF_M, y + h(f), z + SPOIL_BOX_HALF_M],
                    distance: RAY_DISTANCE,
                    reach: TREASURE_ACTIVATION_DISTANCE,
                }
            })
            .collect()
    }
    /// The resting piece a key names, if one does.
    pub fn piece_at(&self, key: &str) -> Option<usize> {
        let i = key.strip_prefix(SPOIL_GOLD_KEY).or_else(|| key.strip_prefix(SPOIL_KEY))?.parse::<usize>().ok()?;
        self.pieces.get(i).filter(|f| f.resting() && key.starts_with(SPOIL_GOLD_KEY) == f.gold).map(|_| i)
    }
    /// A Rare-or-better resting piece's light, rising as it rests.
    pub fn lights(&self, t: f64) -> Vec<SpoilLight> {
        (self.pieces.iter().filter(|f| !f.taken && f.fly.rest && f.shines()))
            .map(|f| {
                let k = SPOILS_LIGHT_K * 1f64.min((t - f.rest_at) / SPOILS_RISE_MS);
                let c = f.tier.unwrap_or(Rarity::Common).colour();
                let [x, y, z] = f.fly.pos;
                SpoilLight {
                    at: [x, y + SPOILS_LIGHT_UP, z],
                    range: SPOILS_LIGHT_RANGE,
                    color: c.map(|v| f64::from(v) * k),
                }
            })
            .collect()
    }
    /// The loot lines, each out of the top of its own picture.
    pub fn lines(&self, t: f64) -> Vec<SpoilLine> {
        (self.pieces.iter().filter(|f| !f.taken && f.fly.rest))
            .map(|f| SpoilLine {
                root: [f.fly.pos[0], f.fly.pos[1] + f.h, f.fly.pos[2]],
                tier: f.tier,
                alpha: 1f64.min((t - f.rest_at) / SPOILS_RISE_MS),
            })
            .collect()
    }
}

/// A piece's words under the crosshair: gold as a sum, an item by its name with its tier below (none for Common).
pub fn spoil_name(gold: Option<f64>, item_name: &str, tier: Option<Rarity>) -> (String, Vec<String>) {
    if let Some(n) = gold {
        return (format!("{n} Gold Pieces"), Vec::new());
    }
    (item_name.into(), tier.filter(|t| *t != Rarity::Common).map(|t| vec![tier_label(t)]).unwrap_or_default())
}
/// The words a piece taken says.
pub fn spoil_taken_line(gold: Option<f64>, item_name: &str, tier: Option<Rarity>) -> String {
    match (gold, tier.filter(|t| *t != Rarity::Common)) {
        (Some(n), _) => format!("You take {n} gold pieces."),
        (None, Some(t)) => format!("You take {item_name} ({}).", tier_label(t)),
        (None, None) => format!("You take {item_name}."),
    }
}
fn tier_label(t: Rarity) -> String {
    let w = t.word();
    w[..1].to_uppercase() + &w[1..]
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_scene::gate::spew::{floor_ray_at, spew_piece, Launch};

    #[test]
    fn floor_frames_targets_lights_and_words() {
        // iconSize(32, 64) and iconSize(10, 20), by hand from the JS's sums
        let (w, h) = icon_size(32.0, 64.0);
        assert!((w - 0.55).abs() < 1e-12 && (h - 1.1).abs() < 1e-12);
        let (w, h) = icon_size(10.0, 20.0);
        assert!((w - 0.22).abs() < 1e-12 && (h - 0.44).abs() < 1e-12);

        let launch = |at| Launch { at, dir: [0.0, 0.6, 0.8], speed: 4.0 };
        let piece = |at, gold, tier| FloorPiece {
            fly: spew_piece([0.0, 1.0, 0.0], &launch(at)),
            leave_at: at,
            gold,
            tier,
            h: 0.0,
            left: false,
            rest_at: 0.0,
            taken: false,
        };
        let mut f = SpoilsFloor {
            t0: 0.0,
            last_t: 0.0,
            pieces: vec![piece(0.0, true, None), piece(500.0, false, Some(Rarity::Legendary))],
        };
        let ray = floor_ray_at(0.0);
        let mut events = Vec::new();
        let mut t = 0.0;
        while t < 20_000.0 && !f.pieces.iter().all(|p| p.fly.rest) {
            t += 50.0;
            events.extend(f.frame(t, &ray));
        }
        assert!(f.pieces.iter().all(|p| p.fly.rest && p.fly.pos[1].abs() < 1e-6));
        assert!(f.pieces[1].rest_at >= f.pieces[0].rest_at);
        assert_eq!(events.iter().filter(|e| matches!(e, SpoilEvent::Rest { .. })).count(), 2);
        assert_eq!(events.iter().filter(|e| matches!(e, SpoilEvent::Chime(_))).count(), 1);
        assert!(events.iter().any(|e| matches!(e, SpoilEvent::Clatter(_))));

        let tg = f.targets();
        assert_eq!(tg[0].key, "spoilGold:0");
        assert_eq!(tg[1].key, "spoil:1");
        assert!((tg[0].max[1] - tg[0].min[1] - SPOIL_BOX_MIN_H).abs() < 1e-12);
        assert_eq!(f.piece_at("spoil:1"), Some(1));
        assert_eq!(f.piece_at("spoil:0"), None);
        let at = f.pieces[1].rest_at;
        let l = f.lights(at + 200.0);
        assert_eq!(l.len(), 1);
        assert!((l[0].color[0] - f64::from(Rarity::Legendary.colour()[0]) * 0.65).abs() < 1e-9);
        assert_eq!(f.lines(at + 1000.0)[1].alpha, 1.0);

        assert_eq!(spoil_name(Some(120.0), "", None).0, "120 Gold Pieces");
        assert_eq!(spoil_name(None, "Ebony Dagger", Some(Rarity::Rare)).1, vec!["Rare".to_string()]);
        assert_eq!(spoil_taken_line(None, "Ebony Dagger", Some(Rarity::Rare)), "You take Ebony Dagger (Rare).");
        assert_eq!(spoil_taken_line(None, "Rope", Some(Rarity::Common)), "You take Rope.");
    }
}
