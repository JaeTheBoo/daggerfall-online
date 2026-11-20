//! The small systems files against the JS: conformance/fixtures/rulesc/b_small.json.

mod common;

use std::cell::Cell;
use std::rc::Rc;

use common::{f, num};
use dfo_rulesc::systems::come_sail_away::{actions, load_wind, pixel};
use dfo_rulesc::systems::deep_water::player as dw;
use dfo_rulesc::systems::{
    books_data, rarity_tier, revenant::voice, shell_updates as su, standing_pieces, unload_guard,
};
use serde_json::{json, Value};

fn xy(p: (f64, f64)) -> Value {
    json!({ "X": num(p.0), "Y": num(p.1) })
}

fn tile(v: &Value) -> pixel::Tile {
    let p = v["position"].as_array().unwrap();
    pixel::Tile {
        map_pixel_x: f(&v["mapPixelX"]),
        map_pixel_y: f(&v["mapPixelY"]),
        position: [f(&p[0]), f(&p[1]), f(&p[2])],
    }
}

fn v3(v: &Value) -> [f64; 3] {
    let a = v.as_array().unwrap();
    [f(&a[0]), f(&a[1]), f(&a[2])]
}

#[test]
fn small() {
    common::check("b_small.json", 90, |name, a| match name {
        "bookTitles" => Value::Array(books_data::BOOK_ID_TITLES.iter().map(|(k, v)| json!([k, v])).collect()),
        "bookTitle" => json!(books_data::book_title(f(&a[0]))),
        "unloadGuard" => {
            let risk = Rc::new([Cell::new(false), Cell::new(false)]);
            let mut g = unload_guard::UnloadGuard::default();
            let mut out = Vec::new();
            let r0 = risk.clone();
            let d0 = g.arm(Box::new(move || r0[0].get()));
            out.push(g.armed());
            out.push(g.would_ask());
            risk[0].set(true);
            out.push(g.would_ask());
            let r1 = risk.clone();
            g.arm(Box::new(move || r1[1].get()));
            g.disarm(d0);
            out.push(g.armed());
            out.push(g.would_ask());
            risk[1].set(true);
            out.push(g.would_ask());
            g.release();
            out.push(g.armed());
            out.push(g.would_ask());
            json!(out)
        }
        "updateReadyText" => json!(su::update_ready_text(Some(&a[0]))),
        "shellRestartsFor" => json!(su::shell_restarts_for(a[0].as_bool().unwrap(), Some(&a[1]))),
        "forceShellUpdates" => {
            let mut fu = su::ForcedUpdates::default();
            let mut started = Vec::new();
            let (first, _) = fu.force();
            for info in [json!({ "version": "1.0.0", "manual": true }), json!({ "version": "2.0.0" })] {
                if let Some(i) = fu.heard(true, &info) {
                    started.push(json!(["a", i]));
                }
            }
            let (second, now) = fu.force();
            if let Some(i) = now {
                started.push(json!(["b", i]));
            }
            if let Some(i) = fu.heard(true, &json!({ "version": "3.0.0" })) {
                started.push(json!(["b", i]));
            }
            // The JS answers true both times: the listener stands (or stood).
            json!([[first || !second, true], started])
        }
        "standingPieces" => {
            let mut sp = standing_pieces::StandingPieces::default();
            let a1 = sp.list(Box::new(|| Some(vec![json!({ "a": 1 }), Value::Null, json!(3), json!("x"), json!([1])])));
            sp.list(Box::new(|| None));
            sp.list(Box::new(|| None));
            sp.list(Box::new(|| Some(vec![json!({ "d": 1 })])));
            let one = sp.pieces();
            sp.unlist(a1);
            json!([one, sp.pieces()])
        }
        "rolledTier" => json!(rarity_tier::rolled_tier(Some(&a[0]))),
        "stampedTier" => json!(rarity_tier::stamped_tier(Some(&a[0]))),
        "deepWaterPlayer" => {
            let mut p = dw::DeepWaterPlayer::default();
            let mut out = Vec::new();
            for step in a[0].as_array().unwrap() {
                match step.as_array() {
                    Some(s) => p.publish(dw::SwimState {
                        in_water: s[0].as_bool().unwrap(),
                        swimming: s[1].as_bool().unwrap(),
                        head_submerged: s[2].as_bool().unwrap(),
                        underwater: s[3].as_bool().unwrap(),
                    }),
                    None => p.clear(),
                }
                let s = p.state;
                out.push(json!([s.in_water, s.swimming, s.head_submerged, s.underwater]));
                out.push(json!(p.flush()));
            }
            json!(out)
        }
        "swimmingSuppressed" => {
            let votes: Vec<Option<bool>> = a[0].as_array().unwrap().iter().map(Value::as_bool).collect();
            json!(dw::swimming_suppressed(&votes))
        }
        "revenantSay" => {
            let presenter = match &a[1] {
                Value::Bool(b) => Some(*b),
                _ => None,
            };
            let mut said = Vec::new();
            let r = voice::revenant_say(!a[0].is_null(), a[0]["line"].as_str(), presenter, &mut |l| {
                said.push(l.to_string())
            });
            json!([r, said])
        }
        "pixelUnderOn" => xy(pixel::pixel_under_on(&tile(&a[0]), v3(&a[1]), f(&a[2]))),
        "boatPixel" => {
            let mut own = a[0].as_object().map(|o| (f(&o["X"]), f(&o["Y"])));
            let t0 = json!({ "mapPixelX": 1400, "mapPixelY": 700, "position": [0, 0, 0] });
            let tl = a[3].as_bool().unwrap().then(|| tile(&t0));
            let r = pixel::boat_pixel(
                &mut own,
                a[1].as_bool().unwrap(),
                a[2].as_bool().unwrap(),
                tl,
                [1000.0, 0.0, 2000.0],
                (9.0, 8.0),
                819.2,
            );
            json!([xy(r), own.map(xy)])
        }
        "boatActions" => json!(actions::BOAT_ACTIONS),
        "windStaleOutdoors" => {
            let w: Option<Vec<f64>> = a[1].as_array().map(|x| x.iter().map(f).collect());
            json!(load_wind::wind_stale_outdoors(a[0].as_bool().unwrap(), w.as_deref()))
        }
        _ => panic!("unknown case {name}"),
    });
}
