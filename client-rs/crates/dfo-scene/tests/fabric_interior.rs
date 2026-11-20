//! A fabric building's interior (`dfo_scene::fabric_interior`) and the interior's glass (`dfo_scene::interior_glass`)
//! against conformance/assets/fabric_interior.mjs: grids, plans (rooms, roles, doorways, ways up, sides) and records
//! (objects, flats, spawns, people, doors) of every case, bare and with a synthetic cast; piece boxes, turns, the
//! window table and the glass masks.

mod sdcommon;

use dfo_assets::baseimage::DfBitmap;
use dfo_assets::blocks::{RmbBlockData, RmbBlockFlatObjectRecord, RmbBlockHeader};
use dfo_scene::fabric_interior::kit::furniture;
use dfo_scene::fabric_interior::{
    fabric_interior_grid, fabric_interior_plan, fabric_interior_record, fabric_piece_box, fabric_side_of,
    fabric_turned, FabricRecord, Plan, PlanSpec, SideKind, Way, WayKind,
};
use dfo_scene::interior_glass::{
    glass_mask_from_alpha, glass_texel_count, interior_glass_mask, interior_window_of, window_glass_texels,
};
use sdcommon::{f64s, fixture, fnv, same};
use serde_json::{json, Value};

/// fabric_interior.mjs CASES: pool, width, depth, storeys, party bits, normal, key.
#[allow(clippy::type_complexity)]
const CASES: [(&str, f64, f64, f64, u32, [f64; 2], u32); 25] = [
    ("house1", 3.2, 3.2, 1.0, 0, [0.0, -1.0], 11),
    ("house2", 3.2, 3.2, 3.0, 0, [0.0, -1.0], 12),
    ("house3", 3.2, 16.0, 4.0, 0, [0.0, -1.0], 13),
    ("tavern", 16.0, 13.0, 3.0, 0, [1.0, 0.0], 14),
    ("alchemist", 9.6, 12.8, 2.0, 0, [0.0, 1.0], 15),
    ("bank", 12.0, 9.0, 2.0, 2, [-1.0, 0.0], 16),
    ("mages", 16.0, 16.0, 5.0, 0, [0.0, -1.0], 17),
    ("library", 19.0, 12.0, 3.0, 8, [0.0, -1.0], 18),
    ("temple", 13.0, 19.0, 1.0, 0, [0.0, -1.0], 19),
    ("fighters", 6.4, 22.0, 8.0, 0, [0.0, -1.0], 20),
    ("general", 32.0, 40.0, 2.0, 0, [0.0, -1.0], 21),
    ("thieves", 7.0, 7.0, 2.0, 10, [0.0, -1.0], 22),
    ("house4", 10.0, 9.0, 3.0, 5, [0.6, -0.8], 23),
    ("weaponsmith", 6.4, 6.4, 6.0, 0, [0.0, -1.0], 24),
    ("pawn", 8.0, 11.0, 2.0, 1, [0.0, -1.0], 0x9e3779b9),
    ("clothing", 4.5, 9.0, 3.0, 4, [-0.28, 0.96], 26),
    ("gems", 6.5, 6.5, 1.0, 0, [0.0, -1.0], 27),
    ("armorer", 3.4, 7.0, 2.0, 0, [0.0, -1.0], 28),
    ("bookseller", 13.0, 6.4, 4.0, 3, [0.0, -1.0], 29),
    ("furniture", 9.0, 9.0, 2.0, 0, [0.8, 0.6], 30),
    ("house1", 9.6, 9.6, 3.0, 0, [0.0, -1.0], 31),
    ("house2", 6.4, 3.2, 2.0, 0, [0.0, -1.0], 32),
    ("tavern", 6.4, 6.4, 2.0, 0, [0.0, -1.0], 33),
    ("house3", 12.8, 6.4, 7.0, 15, [0.0, -1.0], 34),
    ("mages", 3.2, 6.4, 3.0, 0, [0.0, -1.0], 35),
];

/// -0 to 0, then the hash of the 64-bit floats.
fn nums(v: &[f64]) -> Value {
    json!(f64s(&v.iter().map(|x| x + 0.0).collect::<Vec<_>>()))
}

fn footprint(w: f64, d: f64, n: [f64; 2]) -> ([[f64; 2]; 4], [f64; 2]) {
    let door = [40.0, 60.0];
    let t = [n[1], -n[0]];
    let p = |a: f64, b: f64| [door[0] + t[0] * a - n[0] * b, door[1] + t[1] * a - n[1] * b];
    ([p(-w / 2.0, 0.0), p(w / 2.0, 0.0), p(w / 2.0, d), p(-w / 2.0, d)], door)
}

#[allow(clippy::too_many_arguments)]
fn rec(seed: usize, x: i32, y: i32, z: i32, a: u16, r: u16, faction: i16, flags: u8) -> RmbBlockFlatObjectRecord {
    RmbBlockFlatObjectRecord {
        position: seed * 10 + r as usize,
        x_pos: x,
        y_pos: y,
        z_pos: z,
        texture_bitfield: (a << 7) | r,
        texture_archive: a,
        texture_record: r,
        faction_id: faction,
        flags,
    }
}

/// fabric_interior.mjs castOf.
fn cast_of(seed: usize) -> RmbBlockData {
    let f = |x, y, z, a, r| rec(seed, x, y, z, a, r, 0, 0);
    let mut flats = vec![
        f(10, -40, 300, 210, 3),
        f(-20, -40, 100, 210, 13),
        f(5, 0, 5, 199, 4),
        f(15, 0, 25, 199, 19),
        f(1, 0, 2, 199, 8),
        f(7, -129, 70, 199, 11),
        f(8, 0, 90, 199, 18),
        f(30, 0, 40, 199, 4),
        f(0, 0, 0, 210, 3),
    ];
    flats.truncate(4 + seed % 6);
    let mut people = vec![
        rec(seed, 100, 0, 200, 182, 1, 77, 2),
        rec(seed, 110, 0, 210, 184, 4, 0, 0),
        rec(seed, -50, -129, 220, 182, 3, 12, 1),
        rec(seed, 0, 0, 0, 175, 0, 0, 0),
    ];
    people.truncate(seed % 5);
    RmbBlockData {
        header: RmbBlockHeader {
            position: 0,
            num3d_object_records: 0,
            num_flat_object_records: 0,
            num_section3_records: 0,
            num_people_records: 0,
            num_door_records: 0,
            unknown1: 0,
            unknown2: 0,
            unknown3: 0,
            unknown4: 0,
            unknown5: 0,
            unknown6: 0,
        },
        block3d_object_records: Vec::new(),
        block_flat_object_records: flats,
        block_section3_records: Vec::new(),
        block_people_records: people,
        block_door_records: Vec::new(),
    }
}

fn way(w: &Option<Way>) -> Value {
    match w {
        None => Value::Null,
        Some(w) => {
            let kind = match w.kind {
                WayKind::Stair => "stair",
                WayKind::Ladder => "ladder",
                WayKind::Hatch => "hatch",
            };
            json!([kind, w.i, w.j, w.e, w.s, w.t, w.q[0], w.q[1], w.top[0], w.top[1], w.room])
        }
    }
}

fn plan_out(plan: &Plan) -> Value {
    let storeys: Vec<Value> = plan
        .storeys
        .iter()
        .map(|st| {
            let rooms: Vec<Value> = st
                .rooms
                .iter()
                .map(|r| {
                    let cells: Vec<f64> = r.cells.iter().flat_map(|c| [c[0] as f64, c[1] as f64]).collect();
                    json!([r.role, nums(&cells)])
                })
                .collect();
            let mut keys: Vec<String> = st.room_of.iter().map(|(c, v)| format!("{},{},{}", c[0], c[1], v)).collect();
            keys.sort();
            let room_of: Vec<f64> =
                keys.iter().flat_map(|k| k.split(',').map(|n| n.parse::<f64>().unwrap()).collect::<Vec<_>>()).collect();
            let doorways: Vec<f64> = st
                .doorways
                .iter()
                .flat_map(|(_, w)| [w.a[0], w.a[1], w.b[0], w.b[1], w.from, w.to].map(|v| v as f64))
                .collect();
            let sides: String = plan
                .cells
                .iter()
                .flat_map(|&[i, j]| (0..4).map(move |s| (i, j, s)))
                .map(|(i, j, s)| match fabric_side_of(plan, st, i, j, s) {
                    Some(SideKind::Exit) => 'E',
                    Some(SideKind::Doorway) => 'D',
                    Some(SideKind::Window) => 'O',
                    Some(SideKind::Wall) => 'W',
                    None => '-',
                })
                .collect();
            json!({
                "k": st.k,
                "rooms": rooms,
                "roomOf": nums(&room_of),
                "doorways": nums(&doorways),
                "up": way(&st.up),
                "down": way(&st.down),
                "exit": st.exit,
                "sides": sides,
            })
        })
        .collect();
    json!({ "set": plan.set, "kind": plan.kind, "want": plan.want, "storeys": storeys })
}

fn flat_nums(f: &RmbBlockFlatObjectRecord, cast: Option<[i32; 3]>) -> Vec<f64> {
    let c = cast.unwrap_or([-1, -1, -1]);
    [
        f.x_pos,
        f.y_pos,
        f.z_pos,
        f.texture_archive as i32,
        f.texture_record as i32,
        f.texture_bitfield as i32,
        f.faction_id as i32,
        f.flags as i32,
        f.position as i32,
        c[0],
        c[1],
        c[2],
    ]
    .map(|v| v as f64)
    .to_vec()
}

fn record_out(r: &FabricRecord) -> Value {
    let o = &r.objects;
    let objects: Vec<f64> = o
        .iter()
        .flat_map(|m| {
            let s = m.scale.map(|v| v.unwrap_or(0.0));
            [m.model_id_num as f64, m.object_type as f64, m.x, m.y, m.z, m.y_rotation as f64, s[0], s[1], s[2]]
        })
        .collect();
    let ids: Vec<String> = o.iter().map(|m| m.model_id_num.to_string()).collect();
    let flats: Vec<f64> = r.flats.iter().zip(&r.flat_cast_pos).flat_map(|(f, c)| flat_nums(f, *c)).collect();
    let people: Vec<f64> = r.people.iter().zip(&r.people_cast_pos).flat_map(|(f, c)| flat_nums(f, Some(*c))).collect();
    let spawns: Vec<f64> = r
        .spawns
        .iter()
        .flat_map(|s| {
            [s.x_pos, s.y_pos, s.z_pos, s.unknown1 as i32, s.unknown2 as i32, s.unknown3 as i32].map(|v| v as f64)
        })
        .collect();
    let doors: Vec<f64> = r
        .doors
        .iter()
        .flat_map(|d| {
            [
                d.x_pos,
                d.y_pos,
                d.z_pos,
                d.y_rotation as i32,
                d.open_rotation as i32,
                d.door_model_index as i32,
                d.unknown as i32,
                d.null_value1 as i32,
            ]
            .map(|v| v as f64)
        })
        .collect();
    json!({
        "counts": [o.len(), r.flats.len(), r.spawns.len(), r.people.len(), r.doors.len()],
        "objects": nums(&objects),
        "ids": fnv(ids.join(",").as_bytes()),
        "flats": nums(&flats),
        "spawns": nums(&spawns),
        "people": nums(&people),
        "doors": nums(&doors),
    })
}

#[test]
fn fabric_interiors_match_js() {
    let Some(want) = fixture("fabric_interior") else { return };
    for (c, &(pool, w, d, storeys, party, n, key)) in CASES.iter().enumerate() {
        let (q, door) = footprint(w, d, n);
        let grid = fabric_interior_grid(&q, door, n, party);
        let cells: Vec<f64> = grid.cells.iter().flat_map(|c| [c[0] as f64, c[1] as f64]).collect();
        let quad: Vec<f64> = grid.quad.iter().flatten().copied().collect();
        let blind: Vec<String> = grid.blind.iter().map(|b| format!("{},{},{}", b[0], b[1], b[2])).collect();
        let w = &want["cases"][c];
        same(
            &format!("case {c} grid"),
            &json!({ "cells": nums(&cells), "blind": blind, "quad": nums(&quad), "n": grid.cells.len() }),
            &w["grid"],
        );
        let plan = fabric_interior_plan(&PlanSpec { key, pool, cells: &grid.cells, blind: &grid.blind, storeys });
        same(&format!("case {c} plan"), &plan_out(&plan), &w["plan"]);
        same(&format!("case {c} bare record"), &record_out(&fabric_interior_record(&plan, None)), &w["bare"]);
        let cast = cast_of(c);
        same(&format!("case {c} cast record"), &record_out(&fabric_interior_record(&plan, Some(&cast))), &w["cast"]);
        // the seam into layout_interior keeps every record
        let data = fabric_interior_record(&plan, Some(&cast)).to_block_data();
        assert_eq!(data.block3d_object_records.len(), w["cast"]["counts"][0].as_u64().unwrap() as usize);
    }

    let mut ids: Vec<i32> = (41000..41900).filter(|&id| furniture(id).is_some()).collect();
    // the JS's Object.keys order: integer keys ascending
    ids.sort();
    let mut boxes = Vec::new();
    for id in ids {
        for turn in [0.0, 512.0, 1024.0, 1536.0, -512.0, 300.0, 2560.0] {
            boxes.extend(fabric_piece_box(id, turn, 13.5, -7.0));
        }
    }
    same("boxes", &nums(&boxes), &want["boxes"]);
    let turned: Vec<f64> =
        [-2048.0, -1536.0, -1024.0, -512.0, -256.0, 0.0, 255.0, 256.0, 512.0, 768.0, 1024.0, 1536.0, 3072.0]
            .iter()
            .flat_map(|&t| fabric_turned(t, 3.0, -5.0))
            .collect();
    same("turned", &nums(&turned), &want["turned"]);
    let archives: Vec<i64> =
        (-1..520).map(|a| interior_window_of(a).map_or(-1, |w| (w.record * 10 + w.twin) as i64)).collect();
    same("archives", &json!(archives), &want["archives"]);

    for (g, (seed, ww, hh)) in [(1u32, 40usize, 30usize), (2, 64, 64), (3, 20, 16), (4, 48, 33)].into_iter().enumerate()
    {
        let (win, twin) = bitmaps(seed, ww, hh);
        let t1 = window_glass_texels(&win, Some(&twin));
        let t2 = window_glass_texels(&win, None);
        let odd = DfBitmap { width: ww as i32 + 1, height: hh as i32, data: twin.data.clone() };
        let t3 = window_glass_texels(&win, Some(&odd));
        let mask = interior_glass_mask(116, 2, &win, |r| if r == 1 { Some(twin.clone()) } else { None });
        let none = interior_glass_mask(116, 1, &win, |_| Some(twin.clone()));
        let alpha_src: Vec<u8> = (0..ww * hh * 4).map(|i| ((i * 37) & 255) as u8).collect();
        let alpha = glass_mask_from_alpha(ww, hh, &alpha_src);
        let got = json!({
            "paired": fnv(&t1),
            "alone": fnv(&t2),
            "mismatched": fnv(&t3),
            "mask": mask.map(|m| json!([fnv(&m.colors), glass_texel_count(&m.colors)])),
            "none": none.is_none(),
            "alpha": fnv(&alpha.colors),
        });
        same(&format!("glass {g}"), &got, &want["glass"][g]);
    }
}

/// fabric_interior.mjs bitmaps.
fn bitmaps(seed: u32, w: usize, h: usize) -> (DfBitmap, DfBitmap) {
    let mut a = seed;
    let mut r = move || {
        a = a.wrapping_mul(1103515245).wrapping_add(12345);
        a as f64 / 4294967296.0
    };
    let twin: Vec<u8> = (0..w * h).map(|_| (r() * 90.0).floor() as u8).collect();
    let mut win = twin.clone();
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if x > 4 && x < 14 && y > 3 && y < 12 {
                win[i] = 255;
            } else if x > 18 && x < 30 && y > 5 && y < 20 {
                win[i] = 96 + ((x + y) % 14) as u8;
            } else if x > 33 && y > 22 && r() < 0.6 {
                win[i] = 216;
            } else if r() < 0.03 {
                win[i] = 255;
            }
        }
    }
    (
        DfBitmap { width: w as i32, height: h as i32, data: win },
        DfBitmap { width: w as i32, height: h as i32, data: twin },
    )
}
