//! A boss's spoils' throw (dfo_scene::gate::spew) against src/world/gate/gateSpew.js (conformance/assets/gatespew.mjs): the launches,
//! each piece's flight frame by frame, its rest and the launches kept on a court. Skips without the fixture.

mod sdcommon;

use dfo_scene::dread::seeded_rng;
use dfo_scene::gate::spew::*;
use sdcommon::{f64s, fixture, same};
use serde_json::json;

const FROM: [f64; 3] = [3.0, 4.5, -2.0];

#[test]
fn spew_matches_the_js() {
    let Some(fx) = fixture("gatespew") else { return };
    let fans: Vec<Vec<Launch>> = [1, 2, 5, 9]
        .iter()
        .enumerate()
        .map(|(i, &n)| spew_launches(&mut seeded_rng(0x5e00 + i as u32), n, 0.7 * i as f64 - 1.0))
        .collect();
    let row = |l: &Launch| [l.at, l.dir[0], l.dir[1], l.dir[2], l.speed];
    let launches: Vec<String> = fans.iter().map(|f| f64s(&f.iter().flat_map(row).collect::<Vec<_>>())).collect();
    let flights: Vec<String> = fans
        .iter()
        .map(|f| {
            let mut rows = Vec::new();
            for l in f {
                let mut p = spew_piece(FROM, l);
                let ray = floor_ray_at(0.25);
                for _ in 0..420 {
                    let what = fly_spew(&mut p, 1.0 / 60.0, &ray) as u8 as f64;
                    rows.extend([what, p.pos[0], p.pos[1], p.pos[2], p.bounces as f64]);
                }
            }
            f64s(&rows)
        })
        .collect();
    let all: Vec<&Launch> = fans.iter().flatten().collect();
    let rests = f64s(&all.iter().flat_map(|l| rest_of(FROM, l, -1.0)).collect::<Vec<_>>());
    let keeps = [
        Keep { centre: [0.0, 0.0, 0.0], r: 30.0, floor_y: 0.0 },
        Keep { centre: [5.0, 0.0, 2.0], r: 4.0, floor_y: 0.0 },
        Keep { centre: [3.0, 0.0, -2.0], r: 0.5, floor_y: 0.0 },
        Keep { centre: [-20.0, 0.0, 9.0], r: 1.0, floor_y: 0.5 },
    ];
    let kept: Vec<f64> =
        keeps.iter().flat_map(|&k| all.iter().flat_map(move |&&l| row(&keep_launch(FROM, l, Some(k))))).collect();
    let got = json!({ "launches": launches, "flights": flights, "rests": rests, "kept": f64s(&kept) });
    same("gatespew", &got, &fx);
}
