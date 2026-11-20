//! The Elite Breach's display side against the JS (conformance/assets/scb_elite.mjs): the span pieces' models and
//! colliders, the plank's look, a Drift's hang and its reach, the occluders' ray and dither, the pieces' batch, the
//! wreck's lay, an Athenaeum's stones, the circle's key and the fight's colours, words, stamps, palette, acts and
//! looks. Values through sin, cos or hypot are compared to 1e-12; hashes of float arrays bit for bit. Skips when the
//! fixture is missing.

use dfo_hosts::elite::batch::{PieceBatch, Slot};
use dfo_hosts::elite::fight as ft;
use dfo_hosts::elite::occlude::{self as oc, Occluder, Occluders};
use dfo_hosts::elite::orrery as orr;
use dfo_hosts::elite::swap::eg_circle_key;
use dfo_hosts::elite::wreck::{eg_wreck_batch, eg_wreck_lay, Wing};
use dfo_scene::elite::span as sp;
use dfo_scene::mesh::{ModelMesh, SubMeshDraw};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/assets/scb_elite.json");
    match std::fs::read_to_string(p) {
        Ok(s) => Some(serde_json::from_str(&s).unwrap()),
        Err(_) => {
            eprintln!("skip: no {p} (node conformance/run-part.mjs scb_elite)");
            None
        }
    }
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f32hash(a: &[f32]) -> String {
    fnv(&a.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>())
}
fn u32hash(a: &[u32]) -> String {
    fnv(&a.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>())
}
#[track_caller]
fn close(a: f64, b: &Value) {
    let b = f(b);
    assert!(a == b || (a - b).abs() <= 1e-12 * b.abs().max(1.0), "{a} vs {b}");
}
/// The JS model's arrays and sub-meshes (primitive counts) against a Rust model's.
#[track_caller]
fn same_model(m: &ModelMesh, j: &Value, what: &str) {
    assert_eq!(f32hash(&m.positions), j["p"], "{what} positions");
    assert_eq!(f32hash(&m.normals), j["n"], "{what} normals");
    assert_eq!(f32hash(&m.uvs), j["uv"], "{what} uvs");
    assert_eq!(u32hash(&m.indices), j["i"], "{what} indices");
    let subs: Vec<Value> =
        m.draws.iter().map(|s| serde_json::json!([s.archive, s.record, s.start_index, s.index_count / 3])).collect();
    assert_eq!(Value::from(subs), j["subs"], "{what} sub-meshes");
}

#[test]
fn span_models_match_js() {
    let Some(fx) = fixture() else { return };
    let s = &fx["span"];
    for c in s["slab"].as_array().unwrap() {
        let (w, d) = (f(&c["w"]), f(&c["d"]));
        same_model(&sp::eg_slab_model(w, d), &c["m"], "slab");
        assert_eq!(f32hash(&sp::eg_slab_tris(w, d)), c["t"]);
    }
    for c in s["drop"].as_array().unwrap() {
        let (w, d) = (f(&c["w"]), f(&c["d"]));
        same_model(&sp::eg_drop_model(w, d, sp::EG_DROP_WALL_H), &c["m"], "drop");
        assert_eq!(f32hash(&sp::eg_drop_tris(w, d, sp::EG_DROP_WALL_H)), c["t"]);
        same_model(&sp::eg_drop_model(w, d, 4.0), &c["m2"], "drop 4");
        assert_eq!(f32hash(&sp::eg_drop_tris(w, d, 4.0)), c["t2"]);
    }
    same_model(&sp::eg_pend_model(), &s["pend"], "pend");
    let sizes = [[3.0, 2.4], [1.5, 6.0], [4.2, 4.2]];
    for (i, [w, d]) in sizes.iter().enumerate() {
        same_model(&sp::eg_slag_crust_model(*w, *d), &s["crust"][i], "crust");
        same_model(&sp::eg_slag_molten_model(*w, *d), &s["molten"][i], "molten");
        same_model(&sp::tube_vault_model(*w, *d, 3.5), &s["lid"][i], "lid");
    }
    for c in s["seal"].as_array().unwrap() {
        let along = c["along"].as_array().map(|a| [f(&a[0]), f(&a[1])]);
        let (m, t) = sp::seal_parts(v3(&c["door"]), f(&c["side"]), f(&c["y"]), along);
        same_model(&m, &c["m"], "seal");
        assert_eq!(f32hash(&t), c["t"]);
    }
    for c in s["bridge"].as_array().unwrap() {
        let (l, w, dy) = (f(&c["len"]), f(&c["w"]), f(&c["dy"]));
        same_model(&sp::eg_bridge_model(l, w, dy), &c["m"], "bridge");
        assert_eq!(f32hash(&sp::eg_bridge_tris(l, w, dy)), c["t"]);
    }
    for c in s["look"].as_array().unwrap() {
        let l = sp::eg_bridge_look(1000.0, 9000.0, f(&c["ms"]), c["still"].as_bool().unwrap());
        assert_eq!(Value::from(l.stand), c["stand"], "{c}");
        assert_eq!(Value::from(l.seen), c["seen"], "{c}");
        close(l.grow, &c["grow"]);
    }
    for c in s["reach"].as_array().unwrap() {
        let (len, over) = sp::eg_hang_reach(&s["spec"], &c["s"], c["band"].as_i64().unwrap());
        assert_eq!(len, f(&c["len"]), "{c}");
        assert_eq!(over, f(&c["over"]), "{c}");
    }
    for c in s["hang"].as_array().unwrap() {
        let band = c["band"].as_i64().unwrap();
        let m = sp::eg_hang_model(band, f(&c["len"]), f(&c["over"]), dfo_scene::elite::band_archive(band as i32));
        assert_eq!(c["arch"].as_u64().unwrap() as u32, dfo_scene::elite::band_archive(band as i32));
        same_model(&m, &c["m"], &format!("hang {band}"));
    }
}

fn model_of(j: &Value) -> (ModelMesh, Vec<Occluder>) {
    let fl = |k: &str| j[k].as_array().unwrap().iter().map(|v| f(v) as f32).collect::<Vec<_>>();
    let m = ModelMesh {
        positions: fl("positions"),
        normals: fl("normals"),
        uvs: fl("uvs"),
        indices: j["indices"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect(),
        draws: j["subMeshes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| SubMeshDraw {
                archive: s[0].as_u64().unwrap() as u32,
                record: s[1].as_u64().unwrap() as u32,
                start_index: s[2].as_u64().unwrap() as u32,
                index_count: s[3].as_u64().unwrap() as u32 * 3,
            })
            .collect(),
    };
    let occ = j["occluders"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| {
            let b = o["b"].as_array().unwrap();
            Occluder {
                b: std::array::from_fn(|i| f(&b[i])),
                r: o["r"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|r| std::array::from_fn(|i| r[i].as_u64().unwrap() as u32))
                    .collect(),
            }
        })
        .collect();
    (m, occ)
}

fn ranges(r: &[oc::Range]) -> Value {
    Value::from(
        r.iter()
            .map(|s| serde_json::json!([s.archive, s.record, s.start_index, s.primitive_count]))
            .collect::<Vec<_>>(),
    )
}

#[test]
fn occluders_match_js() {
    let Some(fx) = fixture() else { return };
    let o = &fx["occlude"];
    let mut r = 7u32;
    let mut rnd = move || {
        r = r.wrapping_add(0x6d2b79f5);
        let mut t = r;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        ((t ^ (t >> 14)) as f64) / 4294967296.0
    };
    let tris: Vec<f32> = (0..9 * 40).map(|_| ((rnd() - 0.5) * 20.0) as f32).collect();
    for c in o["tri"].as_array().unwrap() {
        let hit = oc::eg_seg_tri(v3(&c["o"]), v3(&c["d"]), f(&c["len"]), &tris, c["t"].as_u64().unwrap() as usize);
        assert_eq!(Value::from(hit), c["hit"], "{c}");
    }
    for c in o["box"].as_array().unwrap() {
        let b = c["b"].as_array().unwrap();
        let bb: [f64; 6] = std::array::from_fn(|i| f(&b[i]));
        assert_eq!(Value::from(oc::eg_seg_box(v3(&c["o"]), v3(&c["d"]), f(&c["len"]), &bb)), c["hit"], "{c}");
    }
    for c in o["ease"].as_array().unwrap() {
        close(oc::eg_occlude_ease(f(&c["k"]), c["h"].as_bool().unwrap(), f(&c["dt"])), &c["out"]);
    }
    let (model, occ) = model_of(&o["model"]);
    let mut pieces_holder = Occluders::new(true);
    assert_eq!(pieces_holder.set(model.clone(), &occ) as u64, o["n"].as_u64().unwrap());
    // the ranges read the pieces' runs alone
    let pieces: Vec<oc::Piece> = occ.iter().map(|q| oc::Piece { b: q.b, at: 0, n: 0, r: q.r.clone() }).collect();
    for c in o["ranges"].as_array().unwrap() {
        let ids: Vec<usize> = c["ids"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect();
        assert_eq!(ranges(&oc::eg_occlude_ranges(&model, &pieces, &ids, c["cut"].as_bool().unwrap())), c["out"]);
    }
    let mut occs = Occluders::new(true);
    occs.set(model, &occ);
    occs.stand();
    for fr in o["frames"].as_array().unwrap() {
        let eye = fr["eye"].as_array().map(|_| v3(&fr["eye"]));
        let pts: Vec<[f64; 3]> = fr["points"].as_array().map_or(Vec::new(), |a| a.iter().map(v3).collect());
        let n = occs.frame(eye, &pts, f(&fr["dt"]));
        assert_eq!(n as u64, fr["n"].as_u64().unwrap(), "{fr}");
        let shares = occs.shares();
        let js = fr["shares"].as_array().unwrap();
        assert_eq!(shares.len(), js.len());
        for ((i, k), j) in shares.iter().zip(js) {
            assert_eq!(*i as u64, j[0].as_u64().unwrap());
            close(*k, &j[1]);
        }
        // the JS's draw calls: shadow, the rest, then each share's dissolve and draw, then dissolve 1
        let views = fr["views"].as_array().unwrap();
        match occs.draw_plan() {
            None => assert!(views.is_empty()),
            Some(p) => {
                assert_eq!(views[0][0], "shadow");
                assert_eq!(ranges(&p.rest), views[1][1]);
                for (g, (k, r)) in p.shares.iter().enumerate() {
                    close(*k, &views[2 + g * 2][1]);
                    assert_eq!(ranges(r), views[3 + g * 2][1]);
                }
                assert_eq!(views.len(), 3 + p.shares.len() * 2);
            }
        }
    }
}

#[test]
fn batch_matches_js() {
    let Some(fx) = fixture() else { return };
    let b = &fx["batch"];
    let a = sp::eg_slab_model(2.0, 3.0);
    let pm = sp::eg_pend_model();
    let c = sp::eg_slag_crust_model(1.5, 1.5);
    let mut pb = PieceBatch::new();
    pb.add("a", "A", &a, false);
    pb.add("a", "A", &a, false);
    pb.add("a", "B", &pm, false);
    pb.add("a", "A", &a, false);
    pb.add("t", "C", &c, true);
    pb.add("t", "B", &pm, false);
    pb.build();
    for (k, j) in pb.kinds().iter().zip(b["built"].as_array().unwrap()) {
        same_model(k.mesh.as_ref().unwrap(), j, "batch");
    }
    let pl = b["planes"].as_array().unwrap();
    let planes: [f32; 24] = std::array::from_fn(|i| f(&pl[i]) as f32);
    for (i, fr) in b["frames"].as_array().unwrap().iter().enumerate() {
        for key in ["a", "t"] {
            for (n, s) in fr["slots"][key].as_array().unwrap().iter().enumerate() {
                let s = s.as_array().unwrap();
                *pb.slot_mut(key, n).unwrap() =
                    Slot { matrix: std::array::from_fn(|m| f(&s[m]) as f32), hidden: s[16].as_bool().unwrap() };
            }
        }
        let drawn = pb.cull(if i == 3 { None } else { Some(&planes) });
        assert_eq!(drawn as u64, fr["drawn"].as_u64().unwrap());
        let st = pb.stats();
        let js = &fr["stats"];
        for (v, k) in [
            (st.culled, "culled"),
            (st.hidden, "hidden"),
            (st.gl_draws, "glDraws"),
            (st.tris, "tris"),
            (st.models, "models"),
        ] {
            assert_eq!(v as u64, js[k].as_u64().unwrap(), "frame {i} {k}");
        }
        let mut verts = fr["verts"].as_array().unwrap().iter();
        for key in ["a", "t"] {
            let copies = pb.kinds().iter().find(|k| k.key == key).unwrap().slots.len();
            for cpy in 0..copies {
                let want = verts.next().unwrap();
                for (q, p) in [0, 5, 11].iter().enumerate() {
                    let got = pb.copy_vertex(key, cpy, *p);
                    match got {
                        None => assert!(want[q].is_null()),
                        Some(v) => {
                            for (x, w) in v.iter().zip(want[q].as_array().unwrap()) {
                                assert_eq!(*x, f(w) as f32, "frame {i} {key} copy {cpy} vertex {p}");
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn wreck_matches_js() {
    let Some(fx) = fixture() else { return };
    let w = &fx["wreck"];
    let wings = vec![
        Wing {
            model: sp::eg_slab_model(3.0, 2.0),
            at: [10.0, 4.0, -30.0],
            court: Some([12.0, 5.0, -40.0]),
            spin: 0.3,
            tilt: 0.2,
        },
        Wing { model: sp::eg_pend_model(), at: [-20.0, 8.0, 15.0], court: None, spin: 0.0, tilt: -0.4 },
        Wing {
            model: sp::eg_slag_crust_model(2.0, 5.0),
            at: [0.0, -6.0, 50.0],
            court: Some([1.0, 1.0, 1.0]),
            spin: -0.12,
            tilt: 0.0,
        },
    ];
    let mut b = eg_wreck_batch(&wings);
    same_model(&b.model, &w["at0"], "wreck");
    assert_eq!(Value::from(b.turns), w["turns"]);
    for l in w["lays"].as_array().unwrap() {
        eg_wreck_lay(&mut b, f(&l["t"]), l["court"].as_bool().unwrap());
        assert_eq!(f32hash(&b.model.positions), l["p"], "{l}");
        assert_eq!(f32hash(&b.model.normals), l["n"], "{l}");
    }
}

#[test]
fn orrery_and_key_match_js() {
    let Some(fx) = fixture() else { return };
    for c in fx["orrery"].as_array().unwrap() {
        let q = &c["q"];
        let j = c["j"].as_u64().unwrap() as usize;
        let d = orr::eg_stone_shift(120.0, [f(&q[0]), f(&q[1]), f(&q[2])], j);
        for k in 0..3 {
            close(d[k], &c["d"][k]);
        }
        for (side, key) in [(1.0, "f"), (-1.0, "b")] {
            let b = orr::eg_stone_handle_box(d, j, side);
            for k in 0..3 {
                close(b.min[k], &c[key]["min"][k]);
                close(b.max[k], &c[key]["max"][k]);
            }
        }
        let mut t = Vec::new();
        orr::eg_stone_solid_tris(d, j, &mut t);
        assert_eq!(f32hash(&t), c["solids"]);
    }
    for c in fx["key"].as_array().unwrap() {
        let k = eg_circle_key(c["s"].as_u64().unwrap() as u32, c["c"].as_i64().unwrap(), c["g"].as_i64().unwrap());
        assert_eq!(k, c["out"].as_str().unwrap());
    }
    assert_eq!(orr::sd_hand_way(11.0, 1.0), 2.0);
    assert_eq!(orr::sd_hand_way(1.0, 11.0), -2.0);
    assert_eq!(orr::sd_hand_way(0.0, 6.0), -6.0);
}

fn stamp(v: &Value) -> ft::Stamp {
    let a = v.as_array().unwrap();
    ft::Stamp { kind: a[0].as_str().unwrap().chars().next().unwrap(), n: a[1..].iter().map(f).collect() }
}

#[test]
fn fight_matches_js() {
    let Some(fx) = fixture() else { return };
    let x = &fx["fight"];
    for c in x["told"].as_array().unwrap() {
        let s: Vec<ft::Stamp> = c["s"].as_array().unwrap().iter().map(stamp).collect();
        let feet = c["feet"].as_array().map(|a| [f(&a[0]), f(&a[1])]);
        match ft::eg_told_at(&s, feet) {
            None => assert!(c["out"].is_null(), "{c}"),
            Some(o) => (0..2).for_each(|i| close(o[i], &c["out"][i])),
        }
    }
    let co: Vec<(String, i64)> =
        x["co"].as_array().unwrap().iter().map(|c| (c[0].as_str().unwrap().into(), c[1].as_i64().unwrap())).collect();
    for c in x["given"].as_array().unwrap() {
        let ns: Vec<i64> = c["ns"].as_array().unwrap().iter().map(|v| v.as_i64().unwrap()).collect();
        assert_eq!(ft::eg_given_words(&ns, &co), c["out"].as_str().unwrap());
    }
    for c in x["say"].as_array().unwrap() {
        let out = ft::eg_say(c["k"].as_str().unwrap(), c["n"].as_str().unwrap(), c["t"].as_str().unwrap());
        assert_eq!(out.as_deref(), c["out"].as_str(), "{c}");
    }
    let spec = &x["plate"]["spec"];
    let pillars: Vec<[f64; 4]> = spec["discs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| d["role"] == "pillar")
        .map(|d| [f(&d["x"]), f(&d["z"]), f(&d["r"]), d["y"].as_f64().unwrap_or(f64::NAN)])
        .collect();
    let ramps: Vec<[f64; 7]> = spec["ramps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| ["ax", "az", "bx", "bz", "hw", "y0", "y1"].map(|k| f(&r[k])))
        .collect();
    let g = ft::PlateGround { pillars: &pillars, ramps: &ramps };
    for c in x["plate"]["cases"].as_array().unwrap() {
        close(ft::eg_plate_y(&g, [f(&c["p"][0]), f(&c["p"][1])]), &c["y"]);
    }
    for c in x["stamps"].as_array().unwrap() {
        let mut sh = ft::Shape::default();
        let ok = ft::fill_stamp(&mut sh, &stamp(&c["s"]));
        assert_eq!(Value::from(ok), c["ok"]);
        if !ok {
            continue;
        }
        assert_eq!(sh.kind as u64, c["kind"].as_u64().unwrap());
        for (a, k) in [
            (sh.yaw, "yaw"),
            (sh.r, "r"),
            (sh.half_arc, "halfArc"),
            (sh.body, "body"),
            (sh.half_w, "halfW"),
            (sh.r0, "r0"),
            (sh.r1, "r1"),
        ] {
            close(a, &c[k]);
        }
        for i in 0..2 {
            close(sh.origin[i], &c["origin"][i]);
            close(sh.end[i], &c["end"][i]);
        }
    }
    let p = &x["lookShapes"]["pal"];
    let pal = ft::Palette {
        key: "test",
        danger: v3(&p["danger"]),
        safety: v3(&p["safety"]),
        hazard: v3(&p["hazard"]),
        keyline: p["keyline"].as_u64().unwrap() as u8,
        hatch: p["hatch"].as_bool().unwrap(),
    };
    for c in x["lookShapes"]["cases"].as_array().unwrap() {
        let mut shapes: Vec<ft::Shape> = c["input"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| ft::Shape {
                edge: v3(&s["edge"]),
                color: v3(&s["color"]),
                pool: s["pool"].as_u64().unwrap() as u8,
                mine: s["mine"].as_bool().unwrap(),
                cut: s["cut"].as_bool().unwrap(),
                ..Default::default()
            })
            .collect();
        ft::eg_look_shapes(&mut shapes, &pal, f(&c["fill"]), c["stage"].as_str().unwrap());
        for (s, j) in shapes.iter().zip(c["out"].as_array().unwrap()) {
            for k in 0..3 {
                close(s.edge[k], &j["edge"][k]);
                close(s.color[k], &j["color"][k]);
                close(s.fog_floor[k], &j["fogFloor"][k]);
            }
            assert_eq!(s.pool as u64, j["pool"].as_u64().unwrap());
            assert_eq!(s.look as u64, j["look"].as_u64().unwrap());
            close(s.fill_k, &j["fillK"]);
        }
    }
    for c in x["acts"].as_array().unwrap() {
        let b = &c["b"];
        let t = |k: &str| b[k].as_f64().unwrap_or(f64::NAN);
        let body = ft::ActBody {
            gone_at: t("goneAt"),
            fell_at: t("fellAt"),
            born: t("born"),
            hurt_at: t("hurtAt"),
            role: t("role"),
            w: t("w"),
            walking: false,
        };
        let blow = c["blow"].as_object().map(|o| (f(&o["at"]), f(&o["wu"])));
        let fps = c["fps"].as_f64();
        let a =
            ft::eg_body_act(&body, f(&c["now"]), c["mobile"].as_u64().unwrap() as u32, blow, f(&c["hover"]), |_| fps);
        let ft::BodyAct::Act { act, frame, looped, sink, .. } = a else { panic!("{c}") };
        assert_eq!(act, c["act"].as_str().unwrap(), "{c}");
        assert_eq!(frame, c["frame"].as_i64().unwrap(), "{c}");
        assert_eq!(Value::from(looped), c["loop"], "{c}");
        close(sink, &c["sink"]);
    }
    for c in x["presence"].as_array().unwrap() {
        close(ft::eg_presence_of(c["k"].as_str().unwrap()), &c["out"]);
    }
    for c in x["looks"].as_array().unwrap() {
        let b = &c["b"];
        let l = ft::eg_look_of(
            f(&b["role"]),
            f(&b["k"]),
            b["pt"].as_f64().unwrap_or(f64::NAN),
            b["fl"].as_u64().unwrap() as u32,
            b["sz"].as_f64(),
            f(&c["band"]),
        );
        let o = &c["out"];
        match l {
            None => assert!(o.is_null(), "{c}"),
            Some(l) => {
                assert_eq!(l.mobile as u64, o["mobile"].as_u64().unwrap(), "{c}");
                close(l.scale, &o["scale"]);
                close(l.presence, &o["presence"]);
                close(l.drawn, &o["drawn"]);
                close(l.hover, &o["hover"]);
                assert_eq!(l.name, o["name"].as_str().unwrap(), "{c}");
                if l.lord {
                    assert_eq!(l.epithet, o["epithet"].as_str().unwrap(), "{c}");
                }
            }
        }
    }
    for c in x["phase"].as_array().unwrap() {
        let p = ft::eg_phase_card(c["k"].as_str().unwrap(), f(&c["ph"]), f(&c["c"]));
        match p {
            None => assert!(c["out"].is_null(), "{c}"),
            Some(p) => {
                assert_eq!(p.kicker, c["out"]["kicker"].as_str().unwrap());
                assert_eq!(p.main, c["out"]["main"].as_str().unwrap());
                assert_eq!(p.sub, c["out"]["sub"].as_str().unwrap());
            }
        }
    }
    for c in x["dark"].as_array().unwrap() {
        let from = c["from"].as_f64().unwrap_or(f64::NEG_INFINITY);
        close(ft::eg_dark_at(f(&c["u"]), f(&c["t"]), from), &c["out"]);
    }
    for c in x["rails"].as_array().unwrap() {
        let r = ft::eg_rails_at(f(&c["x"]), f(&c["z"]));
        for (i, l) in r.iter().enumerate() {
            for k in 0..4 {
                close(l[k], &c["out"][i][k]);
            }
        }
    }
    for c in x["wind"].as_array().unwrap() {
        close(ft::eg_wind_grace_ms(c["fl"].as_u64().unwrap() as u32), &c["out"]);
    }
    for (k, v) in x["colors"]["obj"].as_object().unwrap() {
        let c = ft::eg_obj_color(k).unwrap();
        for i in 0..3 {
            close(c[i], &v[i]);
        }
    }
}

/// The swap's job (src/scenes/eliteGates/egSwap.js's law, worked by hand: the JS's Worker cannot run in node).
#[test]
fn swap_build_one_at_a_time() {
    use dfo_hosts::elite::swap::{BuildAsk, BuildState, CircleBuilder, Swap};
    #[derive(Default)]
    struct B(Vec<u64>, bool);
    impl CircleBuilder for B {
        fn post(&mut self, ask: &BuildAsk) -> bool {
            self.0.push(ask.id);
            !self.1
        }
    }
    let mut s: Swap<B, &str> = Swap::new(Some(B::default()));
    assert_eq!(s.want(9, 2, 0, 1, false, false), Some(BuildState::Building));
    assert_eq!(s.want(9, 2, 0, 1, false, false), Some(BuildState::Building));
    s.answer(1, "9:2:0", Some("parts"));
    assert_eq!(s.state(9, 2, 0), Some(BuildState::Ready));
    assert_eq!(s.peek(9, 2, 0), Some(&"parts"));
    assert_eq!(s.take(9, 2, 0), Some("parts"));
    assert_eq!(s.take(9, 2, 0), None);
    // another circle drops the one held; an answer for a dropped build is nothing
    s.want(9, 3, 0, -1, false, false);
    s.want(9, 4, 0, -1, true, false);
    s.answer(2, "9:3:0", Some("old"));
    assert_eq!(s.state(9, 3, 0), None);
    assert_eq!(s.state(9, 4, 0), Some(BuildState::Building));
    // a failed answer ends the offer
    s.answer(3, "9:4:0", None);
    assert!(!s.offered());
    assert_eq!(s.want(9, 5, 0, -1, false, false), None);
    let mut none: Swap<B, &str> = Swap::new(None);
    assert_eq!(none.want(1, 1, 0, -1, false, false), None);
}

/// An Athenaeum's hands go the short way at the Hour's pace, to the room's word, then the truth.
#[test]
fn orrery_hands_step_the_short_way() {
    let mut o =
        orr::Orrery::new(&[(4, 0.0, vec![[0.0, f64::NAN, 0.0]; 2], Some(vec![11.0, 2.0]), Some(vec![3.0, 3.0]))]);
    let (targets, buckets) = o.stand();
    assert_eq!(targets.len(), 4);
    assert_eq!(targets[0].key, "egstone:4:0:f");
    assert_eq!(buckets[0].0, "eg:orrery:4");
    o.frame(0.5, 4, Some(&[1.0, 2.0]));
    assert_eq!(o.halls[0].shown, vec![0.5, 2.0]);
    o.frame(1.0, 4, None);
    assert_eq!(o.halls[0].shown, vec![1.0, 2.0]);
    o.frame(0.1, 5, None);
    // sdHour((2 + 0.3) % 12 + 12) % 12, as the JS rounds it
    assert_eq!(o.halls[0].shown[1], 2.3000000000000007);
    assert_eq!(o.stones().len(), 2);
}

/// The circle's gates sink as their doors open; the band's dress is whole once every record is up.
#[test]
fn circle_gates_and_dress() {
    use dfo_hosts::elite::circle::{eg_circle_name, CircleHost, EG_BAND_RECORDS};
    let mut c = CircleHost::default();
    assert!(c.stand("1:2:0"));
    assert!(!c.stand("1:2:0"));
    c.gate_stand(3);
    c.gate_stand(4);
    c.gates_frame(|h| h == 4);
    assert_eq!((c.gates[0].t[1], c.gates[1].t[1], c.gates[1].hidden), (0.0, -400.0, true));
    for r in EG_BAND_RECORDS {
        assert!(c.band_rec(2, r));
    }
    assert!(!c.band_rec(2, 0));
    assert!(c.band_whole(2) && !c.band_whole(1));
    assert!(c.bands_down(true).is_empty());
    assert_eq!(c.bands_down(false).len(), EG_BAND_RECORDS.len());
    assert_eq!(eg_circle_name("exit:3"), Some("The way home"));
    assert_eq!(eg_circle_name("spoil:1"), None);
}
