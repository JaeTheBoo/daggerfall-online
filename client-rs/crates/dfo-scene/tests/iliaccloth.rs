//! Iliac Hand on the cloth (dfo_scene::cards::iliac) against src/world/iliacCloth.js (conformance/assets/iliaccloth.mjs): the
//! places for both viewers and a board's poses as cards land. Skips without the fixture.

mod sdcommon;

use std::collections::HashMap;

use dfo_scene::cards::iliac::*;
use sdcommon::{f64s, fixture, same};
use serde_json::json;

fn card(uid: u32, form: Option<&str>, down: bool) -> ClothCard {
    ClothCard { uid, id: Some(format!("c{uid}")), form: form.map(String::from), down }
}
fn hold(id: &str, a: Vec<ClothCard>, b: Vec<ClothCard>) -> Holding {
    Holding { id: Some(id.into()), sides: [a, b] }
}

fn views() -> Vec<Vec<Holding>> {
    vec![
        vec![
            hold("keep", vec![card(1, None, false)], vec![]),
            hold("ford", vec![], vec![card(2, None, true)]),
            hold("mill", vec![], vec![]),
        ],
        vec![
            hold("keep", vec![card(1, None, false), card(3, Some("rat"), false)], vec![card(4, None, false)]),
            hold("ford", vec![], vec![card(2, None, true)]),
            hold("mill", vec![card(5, None, false)], vec![]),
        ],
        vec![
            hold("keep", vec![card(3, Some("rat"), false)], vec![card(4, None, false)]),
            hold("ford", vec![], vec![]),
            hold("mill", vec![card(5, None, false), card(6, None, false)], vec![card(7, None, false)]),
        ],
    ]
}

#[test]
fn iliac_cloth_matches_the_js() {
    let Some(fx) = fixture("iliaccloth") else { return };
    for viewer in [0, 1] {
        let pl = IliacPlaces::new([2.0, 0.8, -1.0], Some(0.55), [2.3, 0.0, 0.2], [1.6, 0.0, -2.1], viewer);
        let mut landed = HashMap::new();
        let (mut rows, mut cards) = (Vec::new(), Vec::new());
        for (n, v) in views().iter().enumerate() {
            let n = n as f64;
            iliac_landed(&mut landed, v, n, n == 0.0);
            for t in [n, n + 0.1, n + 0.3, n + 0.5] {
                for p in iliac_poses(v, &pl, t, &landed) {
                    let uid = match p.of {
                        PoseOf::Holding(h) => format!("h{h}"),
                        PoseOf::Card(u) => u.to_string(),
                    };
                    cards.push(json!([p.card, uid]));
                    rows.extend(p.pos);
                    rows.push(p.yaw);
                }
            }
        }
        let mut spots: Vec<f64> =
            (0..3).flat_map(|h| [pl.holding(h), pl.side(h, 0, 2), pl.side(h, 1, 0)].concat()).collect();
        spots.extend(pl.edge(0));
        spots.extend(pl.edge(1));
        let got = json!({ "yaw": pl.yaw, "spots": f64s(&spots), "cards": cards, "poses": f64s(&rows) });
        same(&format!("viewer {viewer}"), &got, &fx[viewer.to_string()]);
    }
}
