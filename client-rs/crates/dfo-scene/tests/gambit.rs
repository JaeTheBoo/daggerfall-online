//! King's Gambit's board on the felt against the JS's (conformance/assets/gambit.mjs): the board's numbers, the cells
//! under points and pressed by rays, the lean and the cards' yaws, for every table and host. Skips without the fixture.

use dfo_scene::gambit::{
    gambit_card_yaw, gambit_lean, gambit_places, gambit_press_cell, ClearScreen, GambitPiece, GAMBIT_LEAN_PITCH,
};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(v: &[f64]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for b in v.iter().flat_map(|x| x.to_le_bytes()) {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn cell(c: Option<[i32; 2]>) -> Value {
    c.map_or(Value::Null, |c| json!(c))
}

#[test]
fn the_board_matches_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/gambit.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("gambit: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    let tiles: Vec<u8> = (0..15 * 13).map(|i| ((i * 7) % 5 % 4) as u8).collect();
    let pieces = [
        GambitPiece { id: Some(1), col: 7, row: 12 },
        GambitPiece { id: Some(2), col: 3, row: 9 },
        GambitPiece { id: Some(3), col: 7, row: 0 },
        GambitPiece { id: None, col: 11, row: 4 },
    ];
    let clears = [
        None,
        Some(ClearScreen { x0: 0.25, x1: 1.0, y0: 0.0, y1: 0.8 }),
        Some(ClearScreen { x0: 0.5, x1: 0.5, y0: 0.0, y1: 1.0 }),
    ];
    let cases = fx["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 32);
    for cs in cases {
        let yaw = cs["yaw"].as_f64().unwrap();
        let hf: [f64; 3] =
            std::array::from_fn(|i| f64::from_bits(u64::from_str_radix(cs["feet"][i].as_str().unwrap(), 16).unwrap()));
        let flip = cs["flip"].as_bool().unwrap();
        let centre = [10.5, 0.82, -4.25];
        let tag = format!("yaw {yaw} feet {hf:?} flip {flip}");
        let p = gambit_places(centre, yaw, hf, flip);
        assert_eq!(json!(p.end), cs["end"], "{tag}");
        let mut nums = vec![p.cell, p.top, p.right[0], p.right[1], p.to_host[0], p.to_host[1], p.width, p.depth];
        nums.extend(p.corners.iter().flatten());
        for r in (0..13).step_by(3) {
            for k in (0..15).step_by(2) {
                nums.extend(p.at(k, r));
            }
        }
        assert_eq!(json!(fnv(&nums)), cs["nums"], "{tag} nums");
        let under: Vec<Value> = (0..40)
            .map(|i| {
                let q = [
                    centre[0] + ((i * 37) % 23) as f64 * 0.05 - 0.55,
                    p.top,
                    centre[2] + ((i * 53) % 19) as f64 * 0.05 - 0.45,
                ];
                cell(p.cell_at(q))
            })
            .collect();
        assert_eq!(json!(under), cs["under"], "{tag} under");
        let presses: Vec<Value> = (0..60)
            .map(|k: i32| {
                let eye = [hf[0], 1.25 + (k % 3) as f64 * 0.1, hf[2]];
                let t = p.at(k % 15, (k * 5) % 13);
                let to = [
                    t[0] + ((k * 7) % 11 - 5) as f64 * 0.004,
                    t[1] + ((k * 3) % 5) as f64 * 0.012,
                    t[2] + ((k * 5) % 9 - 4) as f64 * 0.004,
                ];
                let dir = [to[0] - eye[0], to[1] - eye[1], to[2] - eye[2]];
                cell(gambit_press_cell(&p, &tiles, &pieces, eye, dir, if k % 4 == 0 { Some(2) } else { None }))
            })
            .collect();
        assert_eq!(json!(presses), cs["presses"], "{tag} presses");
        let mut leans = Vec::new();
        for c in clears {
            let l = gambit_lean(&p, 16.0 / 9.0, 1.1, c, GAMBIT_LEAN_PITCH);
            leans.extend(l.eye.iter().chain(&l.fwd).chain(&l.bx));
        }
        assert_eq!(json!(fnv(&leans)), cs["lean"], "{tag} lean");
        assert_eq!(json!(fnv(&[gambit_card_yaw(&p, 0), gambit_card_yaw(&p, 1)])), cs["yaws"], "{tag} yaws");
    }
}
