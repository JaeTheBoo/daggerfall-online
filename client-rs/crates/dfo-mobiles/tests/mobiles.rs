//! Replays conformance/assets/mobiles.mjs: the JS sprite pick for every mobile x gender x animation x camera angle
//! over a run of updates, every archive's record sizes, the flyers' foot offsets and the townsfolk's wheel.
use dfo_assets::texture::{tex_name, TextureFile};
use dfo_mobiles::basics::table;
use dfo_mobiles::size::{sprite_origin_y, RecordSizes};
use dfo_mobiles::unit::{Intent, MobileUnit};
use dfo_mobiles::{basics, PersonSprite};
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;

fn fixture() -> Option<(PathBuf, Value)> {
    let arena2 = dfo_assets::arena2_path()?;
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures/assets/mobiles.json");
    let text = std::fs::read_to_string(p).ok()?;
    Some((
        arena2,
        serde_json::from_str(&text).expect("fixture is JSON"),
    ))
}

fn read_texture(arena2: &std::path::Path, archive: u16) -> RecordSizes {
    let name = tex_name(archive as u32);
    let hit = std::fs::read_dir(arena2)
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(&name))
        .unwrap_or_else(|| panic!("ARENA2 has no {name}"));
    let bytes = std::fs::read(hit.path()).unwrap();
    RecordSizes::from_texture(&TextureFile::load(&bytes, &name, None).unwrap())
}

fn f3(v: &Value) -> [f64; 3] {
    let a = v.as_array().unwrap();
    [
        a[0].as_f64().unwrap(),
        a[1].as_f64().unwrap(),
        a[2].as_f64().unwrap(),
    ]
}

/// mobiles.mjs's `cam`: five metres out, 7 degrees past each 45.
fn cam(feet: [f64; 3], k: usize) -> [f64; 3] {
    let a = ((k * 45 + 7) as f64 * std::f64::consts::PI) / 180.0;
    [feet[0] + 5.0 * a.sin(), 1.7, feet[2] + 5.0 * a.cos()]
}

#[test]
fn the_table_matches_the_js_rows() {
    let Some((_, fx)) = fixture() else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let rows = fx["basics"].as_object().unwrap();
    assert_eq!(rows.len(), table().len());
    for (id, row) in rows {
        let want: dfo_mobiles::Basics = serde_json::from_value(row.clone()).unwrap();
        assert_eq!(basics(id.parse().unwrap()), Some(&want), "row {id}");
    }
    for (race, by) in fx["personTextures"].as_object().unwrap() {
        for (gi, g) in ["male", "female"].iter().enumerate() {
            for (v, a) in by[g].as_array().unwrap().iter().enumerate() {
                assert_eq!(
                    dfo_mobiles::person_archive(race, gi == 1, v) as u64,
                    a.as_u64().unwrap(),
                    "{race} {g} {v}"
                );
            }
        }
    }
}

#[test]
fn every_pick_matches_the_js() {
    let Some((arena2, fx)) = fixture() else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    // Record sizes, read through dfo-assets.
    let mut sizes = HashMap::new();
    for (archive, recs) in fx["archives"].as_object().unwrap() {
        let archive: u16 = archive.parse().unwrap();
        let got = read_texture(&arena2, archive);
        let recs = recs.as_array().unwrap();
        assert_eq!(got.0.len(), recs.len(), "archive {archive}");
        for (r, (g, w)) in got.0.iter().zip(recs).enumerate() {
            assert_eq!(
                g.frames as i64,
                w["frames"].as_i64().unwrap(),
                "{archive}#{r} frames"
            );
            assert_eq!(g.w, w["w"].as_f64().unwrap(), "{archive}#{r} w");
            assert_eq!(g.h, w["h"].as_f64().unwrap(), "{archive}#{r} h");
        }
        sizes.insert(archive, got);
    }

    // Foot offsets: spriteOriginY(10, idleH, recordH, behaviour) - 10.
    for o in fx["offsets"].as_array().unwrap() {
        let (id, r) = (o[0].as_u64().unwrap() as u16, o[1].as_u64().unwrap() as u16);
        let b = basics(id).unwrap();
        let s = &sizes[&b.male_texture];
        let got = sprite_origin_y(10.0, s.idle_height(), s.size(r).1, b.behaviour) - 10.0;
        assert_eq!(got, o[2].as_f64().unwrap(), "offset {id}#{r}");
    }

    let (dt, steps, feet, yaw) = (
        fx["dt"].as_f64().unwrap(),
        fx["steps"].as_u64().unwrap() as usize,
        f3(&fx["feet"]),
        fx["yaw"].as_f64().unwrap(),
    );
    let mut picks = 0;
    for m in fx["mobiles"].as_array().unwrap() {
        let id = m["id"].as_u64().unwrap() as u16;
        let female = m["gender"] == "female";
        let anim = m["anim"].as_str().unwrap();
        let k = m["k"].as_u64().unwrap() as usize;
        let row = basics(id).unwrap().clone();
        let s = sizes[&row.archive(female)].clone();
        let mut unit = MobileUnit::new(id, row, s, female);
        let div = m["div"].as_f64().unwrap();
        if div > 0.0 {
            unit.frame_speed_divisor = div;
        }
        let held = Intent {
            moving: anim == "move",
            ..Default::default()
        };
        let mut open = held;
        open.attack_roll = m["roll100"].as_i64().unwrap() as i32;
        match anim {
            "attack" => open.striking = true,
            "hurt" => open.hurting = true,
            "spell" => open.casting = true,
            "ranged" => open.ranged_striking = true,
            "transform" => unit.start_transformation(),
            _ => {}
        }
        let want = m["steps"].as_array().unwrap();
        assert_eq!(want.len(), steps + 1);
        for (i, w) in want.iter().enumerate() {
            let (d, intent, c) = match i {
                0 => (0.0, open, cam(feet, k)),
                _ => (
                    dt,
                    held,
                    cam(feet, if i - 1 < steps / 2 { k } else { k + 3 }),
                ),
            };
            let p = unit.update(d, intent, yaw, feet, c);
            let got = (
                p.record as i64,
                p.frame as i64,
                p.flip as i64,
                unit.state().name(),
            );
            let exp = (
                w[0].as_i64().unwrap(),
                w[1].as_i64().unwrap(),
                w[2].as_i64().unwrap(),
                w[3].as_str().unwrap(),
            );
            assert_eq!(got, exp, "mobile {id} {} {anim} k{k} step {i}", m["gender"]);
            picks += 1;
        }
    }

    let mix_dt = fx["mixDt"].as_f64().unwrap();
    let mix: HashMap<usize, Intent> = [
        (
            0,
            Intent {
                striking: true,
                ..Default::default()
            },
        ),
        (
            3,
            Intent {
                hurting: true,
                ..Default::default()
            },
        ),
        (
            12,
            Intent {
                hurting: true,
                ..Default::default()
            },
        ),
        (
            14,
            Intent {
                striking: true,
                ..Default::default()
            },
        ),
        (
            20,
            Intent {
                casting: true,
                ..Default::default()
            },
        ),
        (
            22,
            Intent {
                hurting: true,
                ..Default::default()
            },
        ),
        (
            45,
            Intent {
                ranged_striking: true,
                ..Default::default()
            },
        ),
    ]
    .into();
    for m in fx["mixes"].as_array().unwrap() {
        let id = m["id"].as_u64().unwrap() as u16;
        let female = m["gender"] == "female";
        let archive = m["archive"].as_u64().unwrap() as u16;
        let k = m["k"].as_u64().unwrap() as usize;
        let roll = m["roll100"].as_i64().unwrap() as i32;
        let s = sizes[&archive].clone();
        let mut unit = MobileUnit::new(id, basics(id).unwrap().clone(), s.clone(), female);
        unit.frame_speed_divisor = 2.0;
        for (i, w) in m["steps"].as_array().unwrap().iter().enumerate() {
            let mut intent = mix.get(&i).copied().unwrap_or_default();
            intent.moving = (30..40).contains(&i);
            intent.attack_roll = roll;
            let c = cam(feet, if i < steps / 2 { k } else { k + 5 });
            let p = unit.update(if i == 0 { 0.0 } else { mix_dt }, intent, yaw, feet, c);
            let f = dfo_mobiles::SpriteFrame::mobile(
                archive,
                p,
                &s,
                unit.basics.behaviour,
                [0.0, 10.0, 0.0],
            );
            let got = (
                p.record as i64,
                p.frame as i64,
                p.flip as i64,
                unit.state().name(),
            );
            let exp = (
                w[0].as_i64().unwrap(),
                w[1].as_i64().unwrap(),
                w[2].as_i64().unwrap(),
                w[3].as_str().unwrap(),
            );
            let ctx = format!("mix {id} {} k{k} step {i}", m["gender"]);
            assert_eq!(got, exp, "{ctx}");
            let size = [w[4].as_f64().unwrap(), w[5].as_f64().unwrap()];
            assert_eq!(
                (f.size, f.base[1]),
                (size, w[6].as_f64().unwrap()),
                "{ctx} size/base"
            );
            picks += 1;
        }
    }

    const DIR_YAW: [f64; 4] = [
        0.0,
        std::f64::consts::PI,
        std::f64::consts::FRAC_PI_2,
        -std::f64::consts::FRAC_PI_2,
    ];
    for p in fx["people"].as_array().unwrap() {
        let archive = p["archive"].as_u64().unwrap() as u16;
        let toggle = p["idle"] == "toggle";
        let idle = p["idle"].as_bool().unwrap_or(false);
        let k = p["k"].as_u64().unwrap() as usize;
        let face = DIR_YAW[p["dir"].as_u64().unwrap() as usize];
        let mut person = PersonSprite::new(archive, sizes[&archive].clone());
        for (i, w) in p["steps"].as_array().unwrap().iter().enumerate() {
            let c = cam(feet, if i < steps / 2 { k } else { k + 3 });
            let now_idle = if toggle { i % 10 < 4 } else { idle };
            let got = person.update(if i == 0 { 0.0 } else { dt * 3.0 }, now_idle, face, feet, c);
            let got = (got.record as i64, got.frame as i64, got.flip as i64);
            let exp = (
                w[0].as_i64().unwrap(),
                w[1].as_i64().unwrap(),
                w[2].as_i64().unwrap(),
            );
            assert_eq!(
                got, exp,
                "person {archive} idle {} k{k} step {i}",
                p["idle"]
            );
            picks += 1;
        }
    }
    assert!(picks > 400_000, "{picks} picks");
}
