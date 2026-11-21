//! The town watch's host (src/scenes/wagon/wagonWardenHost.js): my parked wagon's stamp kept, the cell's throws of my
//! team taken on the next street frame and told ("Your wagon was thrown ..." and the walk-out line), and offline the
//! road's clock on the stamp (dfo-trades' [`WardenBook`]). Moving the save to the landing is the world's
//! (`adoptYeet`): asked here, never done. The throw's show and the town under a scene point have no seam yet.

use dfo_trades::wagon::warden::{thrown_text, TownAt, WardenBook, WardenWorld, Yeet, FETCH_TEXT};
use serde_json::Value;

use super::feed::WindowRows;
use super::{ask, WinFrame, WinOut};

pub const SCREEN: &str = "wagonWarden";

pub const UNPORTED: &[(&str, &str)] = &[
    ("warden", "src/scenes/wagon/wagonWardenShow.js:createWardenShow (the throw played: the guard and the lift)"),
    ("warden", "src/systems/horse/horseCart.js:adoptYeet (the save moved to the landing: the world's)"),
];

/// The world with no built town fed: every point is unbuilt ground, so no town stamp is made (a wagon out of any
/// town is stamped as such once the seam says so).
struct NoTowns;

impl WardenWorld for NoTowns {
    fn town_at(&self, _x: f64, _z: f64) -> TownAt {
        TownAt::NotBuilt
    }
    fn weight_at(&self, _gx: i64, _gy: i64) -> f64 {
        0.0
    }
    fn to_scene(&self, wire: [f64; 3]) -> [f64; 3] {
        wire
    }
    fn to_wire(&self, scene: [f64; 3]) -> [f64; 3] {
        scene
    }
    fn map_pixel_of_wire(&self, _x: f64, _z: f64) -> [f64; 2] {
        [0.0; 2]
    }
    fn cell_room_of_wire(&self, _x: f64, _z: f64) -> String {
        String::new()
    }
}

/// `{ at, from: [x, z], to: [x, z] }` off the relay's park-yeet word.
fn yeet_of(v: &Value) -> Option<Yeet> {
    let pt = |k: &str| -> Option<[f64; 2]> {
        let a = v.get(k)?.as_array()?;
        Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?])
    };
    Some(Yeet { at: v.get("at")?.as_f64()?, from: pt("from")?, to: pt("to")? })
}

#[derive(Default)]
pub struct WagonWarden {
    pub book: WardenBook,
}

impl WagonWarden {
    /// One street frame: the cell's words kept, then the throws due told and asked of the world.
    pub fn tick(&mut self, f: &WinFrame, rows: &dyn WindowRows) -> WinOut {
        for y in rows.park_yeets() {
            if let Some(t) = yeet_of(&y) {
                // shortcut: my park key (net/wire.js parkKeyOf) has no seam, so a word naming any team is taken as mine.
                self.book.on_park_yeet(t, y.get("k").and_then(Value::as_str), None);
            }
        }
        let mine = rows.wagon_anchor().map(|anchor| dfo_trades::wagon::warden::MyPark {
            anchor,
            heading: [0.0, 1.0],
            bounds: None,
        });
        let town = self.book.stamp.as_ref().and_then(|s| s.tw).and_then(|t| rows.town_name(t)).unwrap_or_default();
        let mut out = WinOut::default();
        for (from, to) in self.book.tick(&NoTowns, mine.as_ref(), rows.online(), f.wall_ms) {
            let n = |v: f64| v.to_string();
            out.intents.push(ask(SCREEN, "adoptYeet", &[&n(from[0]), &n(from[1]), &n(to[0]), &n(to[1])]));
            out.says.push(thrown_text(&town));
            out.says.push(FETCH_TEXT.into());
        }
        out
    }
}

impl WagonWarden {
    /// wagonWardenHost.js:keptWord, called with the cell's word about another's team before the pool moves the record:
    /// the throw to play (dfo-rulesp's law), or none. Playing it is the show's (DRAWING).
    pub fn kept_word(
        &self,
        host: &dyn dfo_rulesp::kept_word::KeptWordHost,
        e: &Value,
    ) -> Option<dfo_rulesp::kept_word::KeptShow> {
        dfo_rulesp::kept_word::kept_word(host, e)
    }
}

/// wagonWardenHost.js:wardenTownIn (dfo-rulesj's): the town a watch keeps under scene point (`x`, `z`).
pub fn warden_town_in(
    built: &[dfo_rulesj::warden_town::BuiltPixel],
    translate: impl Fn(i64, i64) -> [f64; 3],
    size: f64,
    x: f64,
    z: f64,
) -> dfo_rulesj::warden_town::WardenTown {
    dfo_rulesj::warden_town::warden_town_in(built, translate, size, x, z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_word_without_a_team_record_plays_no_throw() {
        struct Pool;
        impl dfo_rulesp::kept_word::KeptWordHost for Pool {
            fn kept(&self) -> Vec<(Value, Value)> {
                Vec::new()
            }
            fn playing(&self, _key: &str) -> bool {
                false
            }
            fn street(&self) -> bool {
                true
            }
            fn kept_owner(&self, _k: &str) -> Value {
                Value::Null
            }
            fn team_snapshot(&self, _o: &Value, _h: bool) -> Option<[f64; 3]> {
                None
            }
            fn eye(&self) -> Option<[f64; 3]> {
                None
            }
            fn to_wire(&self, at: [f64; 3]) -> [f64; 3] {
                at
            }
        }
        let w = WagonWarden::default();
        assert!(w.kept_word(&Pool, &json!({ "k": "p1", "y": 3 })).is_none());
        assert!(w.kept_word(&Pool, &json!({ "k": "p1", "y": 3, "r": { "ly": [], "w": [] } })).is_none());
    }

    #[test]
    fn no_built_pixel_is_unbuilt() {
        assert_eq!(warden_town_in(&[], |_, _| [0.0; 3], 10.0, 1.0, 1.0), dfo_rulesj::warden_town::WardenTown::Unbuilt);
    }

    struct Thrown;
    impl WindowRows for Thrown {
        fn park_yeets(&self) -> Vec<Value> {
            vec![json!({ "k": "x", "at": 5, "from": [1, 2], "to": [3, 4] })]
        }
        fn online(&self) -> bool {
            true
        }
    }

    #[test]
    fn the_cells_throw_is_told_once_and_asked_of_the_world() {
        let view = dfo_intent::WorldView::default();
        let f = WinFrame { now_ms: 0.0, wall_ms: 0.0, view: &view, player: None, covered: false };
        let mut w = WagonWarden::default();
        let out = w.tick(&f, &Thrown);
        assert_eq!(out.says, vec![thrown_text(""), FETCH_TEXT.to_string()]);
        assert_eq!(out.intents, vec![ask(SCREEN, "adoptYeet", &["1", "2", "3", "4"])]);
        assert!(w.tick(&f, &super::super::feed::NoRows).says.is_empty(), "taken once");
    }
}
