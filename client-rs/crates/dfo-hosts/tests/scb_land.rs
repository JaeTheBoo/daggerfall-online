//! The land hosts' display side (dfo_hosts::land) against the JS (conformance/assets/scb_land.mjs) where the JS
//! exports it, and by hand (values worked from the JS) where it lives inside a host's closure. Angles and lengths that
//! pass through atan2, acos or hypot compare to 1e-12; the rest exactly. The JS parts skip when the fixture is missing.

use dfo_hosts::land::{aurora, camps, flora, gather_host, ghostfence, instanced, nature, physical, poi, town, travel};
use serde_json::{json, Value};

fn fixture() -> Option<Value> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/assets/scb_land.json");
    match std::fs::read_to_string(p) {
        Ok(s) => Some(serde_json::from_str(&s).unwrap()),
        Err(_) => {
            eprintln!("skip: no {p} (node conformance/run-part.mjs scb_land)");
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
fn fl32(v: &Value) -> Vec<f32> {
    v.as_array().unwrap().iter().map(|x| f(x) as f32).collect()
}
fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() <= 1e-12 * b.abs().max(1.0), "{what}: {a} vs {b}");
}
fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

#[test]
fn gather_matches_js() {
    let Some(fx) = fixture() else { return };
    let g = &fx["gather"];
    close(gather_host::NODE_REACH, f(&g["reach"]), "reach");
    for c in g["wrap"].as_array().unwrap() {
        assert_eq!(gather_host::wrap_deg(f(&c[0])), f(&c[1]), "wrap {}", c[0]);
    }
    for c in g["aims"].as_array().unwrap() {
        let (yaw, pitch) =
            gather_host::aim_at(v3(&c["eye"]), v3(&c["at"]), (f(&c["view"]["yaw"]), f(&c["view"]["pitch"])));
        close(yaw, f(&c["out"]["yaw"]), "aim yaw");
        close(pitch, f(&c["out"]["pitch"]), "aim pitch");
    }
    for c in g["labels"].as_array().unwrap() {
        assert_eq!(gather_host::group_label(c["name"].as_str().unwrap(), 7), c["label"].as_str().unwrap());
    }
    for c in g["pointers"].as_array().unwrap() {
        let out =
            gather_host::act_pointer(c["kind"].as_str().unwrap(), c["gentle"].as_bool().unwrap()).map(|p| match p {
                gather_host::Pointer::Cursor => "cursor",
                gather_host::Pointer::Look => "look",
            });
        assert_eq!(out, c["out"].as_str(), "pointer {}", c["kind"]);
    }
    for c in g["needs"].as_array().unwrap() {
        let p = &c["plan"];
        let plan = (!p.is_null()).then(|| gather_host::PlanWords {
            ready: p["ready"].as_bool().unwrap(),
            rest: p["rest"].as_str(),
            verb: p["verb"].as_str().unwrap(),
            needs_rank: p["needsRank"].as_i64(),
            profession_name: c["name"].as_str().unwrap(),
        });
        assert_eq!(gather_host::need_line(plan.as_ref(), || 3), c["out"].as_str().unwrap());
    }
    for c in g["where"].as_array().unwrap() {
        let out = gather_host::stores_where_line(c["key"].as_str(), c["carrying"].as_bool().unwrap(), "BAG");
        if c["carrying"].as_bool().unwrap() {
            assert_eq!(out, "BAG");
        } else {
            assert_eq!(out, c["out"].as_str().unwrap());
        }
    }
    let lines = [
        gather_host::ACT_STOPPED_LINE,
        gather_host::KEPT_LINE,
        gather_host::KEPT_SIGNED_OUT_LINE,
        gather_host::LAPSED_LINE,
    ];
    for (i, l) in lines.iter().enumerate() {
        assert_eq!(*l, g["lines"][i].as_str().unwrap());
    }
}

#[test]
fn gather_by_hand() {
    // stores_line: the goods, a gem with its article, the extra beside or into the Stores.
    let label = |k: &str, n: f64| if n == 1.0 { k.to_string() } else { format!("{k}s") };
    let d = gather_host::Goods {
        qty: 1.0,
        material: "Bear Hide",
        gem: Some("Amber"),
        extra: Some("Raw Meat"),
        extra_qty: 2.0,
    };
    assert_eq!(
        gather_host::stores_line(&d, label, "to your Stores", false),
        "+1 Bear Hide, an Amber and 2 Raw Meats to your Stores"
    );
    assert_eq!(
        gather_host::stores_line(&d, label, "into your bag", true),
        "+1 Bear Hide and an Amber into your bag, and 2 Raw Meats to your Stores"
    );
    assert_eq!(gather_host::left_words(&[("Ruby", 1.0), ("Oak Log", 2.0)], label), "1 Ruby and 2 Oak Logs");
    // aim_cone: in reach, in the cone, a yielding node last.
    let n = |at: [f64; 3], yields: bool| gather_host::Aimable {
        at,
        lift: 0.3,
        mark_h: 1.3,
        reach: 3.2,
        loose: false,
        yields,
    };
    let nodes =
        [n([0.0, 1.6, 2.0], true), n([0.1, 1.6, 2.5], false), n([0.0, 1.6, 9.0], false), n([2.0, 1.6, 0.5], false)];
    let seen = gather_host::aim_cone([0.0, 1.6, 0.0], [0.0, 0.0, 1.0], &nodes);
    assert_eq!(seen.iter().map(|s| s.index).collect::<Vec<_>>(), vec![1, 0]);
    // node_marks: nearest first, reach kept, capped.
    let m = |x: f64, mark: Option<gather_host::MarkSize>| gather_host::MarkCandidate { at: [x, 0.0, 0.0], mark };
    let marks = gather_host::node_marks(
        [0.0; 3],
        &[
            m(50.0, Some(gather_host::NODE_MARK_SIZE)),
            m(10.0, Some(gather_host::NODE_MARK_SIZE)),
            m(5.0, None),
            m(200.0, Some(gather_host::NODE_MARK_SIZE)),
        ],
        16,
    );
    assert_eq!(marks.iter().map(|k| k.index).collect::<Vec<_>>(), vec![1, 0]);
    // overworld_groups: a pixel's herbs grouped at the node nearest their middle; a vein alone after the groups.
    let node = |px: i32, x: f64, p: &str, one: Option<&str>| gather_host::GroupNode {
        pixel: (px, 0),
        translation: [px as f64 * 819.2, 0.0, 0.0],
        local: [x, 1.0, 0.0],
        profession: p.into(),
        key: format!("{px}:{x}"),
        one: one.map(Into::into),
    };
    let nodes = [
        node(0, 10.0, "herbalism", None),
        node(0, 30.0, "herbalism", None),
        node(0, 21.0, "herbalism", None),
        node(1, 5.0, "mining", Some("Silver Vein")),
    ];
    let out = gather_host::overworld_groups([0.0; 3], &nodes, |p| p.to_uppercase());
    assert_eq!(out.len(), 2);
    assert_eq!(out[0].label, "HERBALISM \u{d7}3");
    assert_eq!(out[0].key, "gather:0,0:herbalism");
    assert_eq!(out[0].at, [21.0, 3.0, 0.0]);
    assert_eq!(out[1].key, "gather:one:1:5");
    assert_eq!(out[1].label, "Silver Vein");
}

#[test]
fn camps_by_hand() {
    let fire = |x: f64, lit: bool| camps::Fire { pos: [x, 0.0, 0.0], lit };
    let fires = [
        fire(50.0, true),
        fire(10.0, true),
        fire(5.0, false),
        fire(70.0, true),
        fire(1.0, true),
        fire(2.0, true),
        fire(3.0, true),
    ];
    let l = camps::camp_lights(&fires, Some([0.0; 3]));
    assert_eq!(l.iter().map(|x| x.index).collect::<Vec<_>>(), vec![4, 5, 6, 1]);
    assert_eq!(l[0].at, [1.0, camps::FIRE_LIGHT_UP, 0.0]);
    assert_eq!(camps::camp_lights(&fires, None).len(), camps::CAMP_LIGHTS_MAX);
    let t = camps::tent_pos([0.0; 3], 0.0);
    assert_eq!(t, [0.0, 0.0, -camps::TENT_BEHIND]);
    let m = camps::tent_matrix([0.0; 3], 0.0);
    assert_eq!(m[14], -2.2f32);
    assert_eq!(camps::camp_title(camps::CampKind::Fire, true, false), "Ember Jar fire");
    assert_eq!(camps::fire_box([1.0, 2.0, 3.0]), [0.5, 2.0, 2.5, 1.5, 3.0, 3.5]);
}

#[test]
fn instanced_matches_js() {
    let Some(fx) = fixture() else { return };
    let x = &fx["instanced"];
    for c in x["fog"].as_array().unwrap() {
        let out = instanced::fog_reach(c["mode"].as_u64().unwrap() as u32, f(&c["density"]), f(&c["end"]));
        let want = if c["out"].is_null() { f64::INFINITY } else { f(&c["out"]) };
        assert_eq!(out, want, "fog {c}");
    }
    let made: Vec<_> = [(0usize, 0u32, 0usize), (2, 1, 1), (5, 2, 2)]
        .iter()
        .map(|(k, v, l)| dfo_scene::lands::mesh::land_prop_mesh(*k, *v, *l).unwrap())
        .collect();
    let ins: Vec<instanced::MeshIn> = made
        .iter()
        .map(|m| instanced::MeshIn { positions: &m.positions, normals: &m.normals, uvs: &m.uvs, subs: &m.subs })
        .collect();
    let (vf, idx, meshes) = instanced::pack_meshes(&ins).unwrap();
    let p = &x["pack"];
    let vb: Vec<u8> = vf.iter().flat_map(|v| v.to_le_bytes()).collect();
    let ib: Vec<u8> = idx.iter().flat_map(|v| v.to_le_bytes()).collect();
    assert_eq!(fnv(&vb), p["vf"].as_str().unwrap());
    assert_eq!(fnv(&ib), p["idx"].as_str().unwrap());
    for (m, w) in meshes.iter().zip(p["meshes"].as_array().unwrap()) {
        assert_eq!(m.vertex as u64, w["vertex"].as_u64().unwrap());
        assert_eq!(m.vertices as u64, w["vertices"].as_u64().unwrap());
        assert_eq!(json!(m.subs), w["subs"]);
    }
    for c in x["index"].as_array().unwrap() {
        let k = |i: usize| c[i].as_u64().unwrap() as usize;
        assert_eq!(instanced::land_mesh_index(k(0), k(1), k(2)), k(3));
    }
    for c in x["tints"].as_array().unwrap() {
        let out = instanced::look_tint(c["hex"].as_str(), c["grey"].as_bool().unwrap(), v3(&c["mean"]));
        assert_eq!(out, v3(&c["out"]), "tint {c}");
    }
}

#[test]
fn instanced_frames_by_hand() {
    // Two graht-oaks: one near (drawn at LOD 0, casting), one past the fog's reach (neither drawn nor, past 360 m, cast).
    let trees = [10.0f32, 0.0, 10.0, 0.5, 1.0, 1.0, 900.0, 0.0, 900.0, 0.0, 1.0, 2.0];
    let sets = [instanced::PixelSet { items: &trees, lift: None, t: [0.0; 3] }];
    let fr = instanced::graht_frame(&sets, [0.0, 2.0, 0.0], None, 500.0, None, None);
    assert_eq!(fr.instances.len(), instanced::LPT_INSTANCE_FLOATS);
    assert_eq!(fr.counts[instanced::GRAHT_LODS], 1); // variant 1, LOD 0
    assert_eq!(fr.casters.kept.len(), 1);
    assert_eq!(fr.total, 2);
    // Casters keep the nearest K, the older first on a tie.
    let mut c = instanced::Casters::new(2);
    for (d, m) in [(5.0, 0.0), (3.0, 1.0), (5.0, 2.0), (1.0, 3.0)] {
        c.offer([d, m, 0.0, 0.0, 0.0, 0.0, 1.0]);
    }
    assert_eq!(c.kept.iter().map(|r| r[1]).collect::<Vec<_>>(), vec![3.0, 1.0]);
    // Land props: runs cut by kind; a reed past its 260 m is skipped whole.
    let props = [0f32, 0.0, 0.0, 0.0, 1.0, 3.0, 0.0, 21.0, 5.0, 0.0, 5.0, 0.0, 1.0, 1.0, 0.0, 7.0];
    let runs = instanced::land_runs(&props);
    assert_eq!(runs.len(), 2);
    let set = [instanced::PixelSet { items: &props, lift: None, t: [2000.0, 0.0, 0.0] }];
    let fr = instanced::land_frame(&set, [0.0; 3], None, f64::INFINITY, |_| true);
    assert_eq!(fr.skipped, 1); // the reeds' run
    assert!(instanced::land_buckets().len() > 30);
}

#[test]
fn ghostfence_matches_js() {
    let Some(fx) = fixture() else { return };
    let s = fl32(&fx["grounds"]["3"]);
    let g = &fx["ghostfence"];
    for c in g["along"].as_array().unwrap() {
        let a = &c["seg"];
        let (lo, hi) = ghostfence::ground_along(&s, f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]));
        close(lo, f(&c["out"][0]), "along lo");
        close(hi, f(&c["out"][1]), "along hi");
    }
    let m = ghostfence::foot_matrix(1.0, 2.0, 3.0, 0.6, 0.8);
    assert_eq!(m.to_vec(), fl32(&g["foot"]));
    let raw = fl32(&g["raw"]);
    let kept = ghostfence::cleared_land_props(
        |x, z, reach| dfo_motor::jsmath::hypot2(x - 300.0, z - 200.0) < 80.0 + reach,
        &raw,
    );
    assert_eq!(kept, fl32(&g["cleared"]));
    assert_eq!(ghostfence::CURTAIN_SOLID_TOP, f(&g["solidTop"]));
    assert_eq!(ghostfence::FENCE_CLEAR, f(&g["fenceClear"]));
    let (q, i) = ghostfence::curtain_quads(&s, &[[0.0, 0.0, 10.0, 10.0], [100.0, 0.0, 100.0, 50.0]]);
    assert_eq!((q.len(), i.len()), (24, 12));
    assert_eq!(&i[6..12], &[4, 5, 6, 4, 6, 7]);
}

#[test]
fn flora_matches_js() {
    let Some(fx) = fixture() else { return };
    let fl = &fx["flora"];
    let s = fl32(&fx["grounds"]["5"]);
    let centers: Vec<([f64; 3], bool)> = fl["centers"]
        .as_array()
        .unwrap()
        .iter()
        .zip(fl["on"].as_array().unwrap())
        .map(|(c, on)| (v3(c), on.as_bool().unwrap()))
        .collect();
    for c in fl["cases"].as_array().unwrap() {
        let carve = (!c["carve"].is_null()).then(|| fl32(&c["carve"]));
        let lift = flora::ring_lifts(&s, &centers, c["stride"].as_u64().unwrap() as usize, carve.as_deref());
        let want = (!c["lift"].is_null()).then(|| fl32(&c["lift"]));
        assert_eq!(lift, want, "stride {}", c["stride"]);
    }
    for c in fl["drawn"].as_array().unwrap() {
        let lift = Some(f(&c["lift"]) as f32).filter(|l| *l != 0.0);
        let out = flora::drawn_centre(v3(&c["c"]), lift, c["felled"].as_bool().unwrap(), f(&c["h"]));
        assert_eq!(out, v3(&c["out"]));
    }
}

#[test]
fn aurora_matches_js() {
    let Some(fx) = fixture() else { return };
    let a = &fx["aurora"];
    for c in a["doors"].as_array().unwrap() {
        let out = aurora::aurora_door(c["v"].as_str());
        let want = match &c["out"] {
            Value::Null => None,
            Value::String(_) => Some(aurora::Door::Off),
            n => Some(aurora::Door::Fixed(f(n))),
        };
        assert_eq!(out, want, "door {}", c["v"]);
    }
    let moon = |v: &Value| {
        (!v.is_null()).then(|| aurora::MoonLight {
            dir: v3(&v["dir"]),
            scale: f(&v["scale"]),
            color: v3(&v["color"]),
            ambient: v3(&v["ambient"]),
        })
    };
    for c in a["lights"].as_array().unwrap() {
        let light = (!c["light"].is_null()).then(|| v3(&c["light"]));
        assert_eq!(aurora::with_aurora_light(moon(&c["moon"]), light), moon(&c["out"]));
    }
}

#[test]
fn aurora_view_by_hand() {
    assert!(aurora::AuroraView::new(Some(aurora::Door::Off), aurora::HANG_NORTH).is_none());
    let mut v = aurora::AuroraView::new(None, aurora::HANG_NORTH).unwrap();
    let want = aurora::Want { weight: 1.0, hang: 0.7 };
    v.step(0.0, want, 1.0, 1000.0, 0.0, aurora::HANG_NORTH); // the first frame snaps (dt infinite)
    assert_eq!(v.sky, 1.0);
    assert_eq!(v.hang, 0.7);
    let d = v.draw(1.0, true).unwrap();
    assert!(d.fresh);
    v.step(0.0, aurora::Want { weight: 0.0, hang: 0.2 }, 1.0, 1100.0, 1.0, aurora::HANG_NORTH);
    assert!((v.sky - (-0.1f64 / 6.0).exp()).abs() < 1e-12);
    assert_eq!(v.hang, 0.7); // a fading aurora keeps where it hung
    assert_eq!(v.seconds, 5.0);
    assert!(!v.draw(1.0, true).unwrap().fresh);
    assert!(v.light(1.0).is_some());
    assert!(v.draw(0.0, true).is_none());
    assert!(v.light(1.0).is_none());
}

#[test]
fn poi_matches_js() {
    let Some(fx) = fixture() else { return };
    let p = &fx["poi"];
    for c in p["boxes"].as_array().unwrap() {
        let b = &c["b"];
        let bx = [f(&b[0]), f(&b[1]), f(&b[2]), f(&b[3]), f(&b[4]), f(&b[5])];
        assert_eq!(poi::ray_box(v3(&c["o"]), v3(&c["d"]), bx, f(&c["max"])), c["out"].as_bool().unwrap());
    }
    let pos = fl32(&p["pos"]);
    let idx: Vec<u32> = p["idx"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u32).collect();
    for c in p["tris"].as_array().unwrap() {
        let out = poi::ray_triangles(v3(&c["o"]), v3(&c["d"]), &pos, &idx, f(&c["max"]));
        match c["out"].as_f64() {
            Some(t) => close(out.unwrap(), t, "tri"),
            None => assert!(out.is_none()),
        }
    }
    let docs = p["docs"].as_array().unwrap();
    for c in p["same"].as_array().unwrap() {
        let (i, j) = (c["i"].as_u64().unwrap() as usize, c["j"].as_u64().unwrap() as usize);
        assert_eq!(poi::same_build(&docs[i], &docs[j]), c["build"].as_bool().unwrap(), "build {i} {j}");
        assert_eq!(poi::same_stand(&docs[i], &docs[j]), c["stand"].as_bool().unwrap(), "stand {i} {j}");
    }
}

#[test]
fn poi_by_hand() {
    assert!(poi::mirrors([-1.0, 1.0, 1.0]));
    assert!(!poi::mirrors([-1.0, -1.0, 1.0]));
    assert!(poi::feet_inside([0.0, 0.0, 0.0, 2.0, 3.0, 2.0], [1.0, 0.5, 1.0], [0.0; 3]));
    assert!(!poi::feet_inside([0.0, 0.0, 0.0, 2.0, 3.0, 2.0], [3.0, 0.5, 1.0], [0.0; 3]));
    assert_eq!(poi::poi_height(&json!({"ground": "absolute", "y": 4}), f64::NAN, [0.0; 3]), 4.0);
    assert_eq!(poi::poi_height(&json!({"y": 1}), 10.0, [0.0, 3.0, 0.0]), 8.0);
    assert!(poi::poi_height(&json!({"y": 1}), f64::NAN, [0.0; 3]).is_nan());
    let mut m = [0f32; 16];
    m[0] = 2.0;
    m[5] = 2.0;
    m[10] = 2.0;
    let (d, wound) = poi::drawn_of(&m, [2.0, 2.0, 2.0], [1.0, 1.0, 1.0]);
    assert_eq!((d[0], d[5], wound), (1.0, 1.0, true));
}

#[test]
fn town_matches_js() {
    let Some(fx) = fixture() else { return };
    let t = &fx["town"];
    for c in t["nature"].as_array().unwrap() {
        let p = &c["p"];
        let piece = nature::YardPiece {
            model: p["model"].as_u64().map(|m| m as u32),
            flat: p["flat"].as_array().map(|a| [a[0].as_u64().unwrap() as u32, a[1].as_u64().unwrap() as u32]),
            item: !p["item"].is_null(),
            ..Default::default()
        };
        assert_eq!(nature::is_nature_piece(&piece), c["out"].as_bool().unwrap(), "nature {p}");
    }
    for c in t["flats"].as_array().unwrap() {
        let out = nature::yard_nature_flat([c["a"].as_u64().unwrap() as u32, 9], c["s"].as_u64().unwrap() as u32);
        assert_eq!(out[0] as u64, c["out"][0].as_u64().unwrap(), "flat {c}");
    }
    for c in t["yaws"].as_array().unwrap() {
        let piece = nature::YardPiece { rot: [c["rot"].as_f64().unwrap_or(f64::NAN), 0.0, 0.0], ..Default::default() };
        assert_eq!(nature::yard_tree_yaw(&piece), f(&c["out"]));
    }
    let trees =
        [("h1", [1.0, 2.0, 3.0], 1.1, 0.5), ("h2", [4.0, 5.0, 6.0], 0.9, 1.0), ("h1", [7.0, 8.0, 9.0], 1.0, 2.0)]
            .map(|(handle, pos, scale, yaw)| nature::YardTree { handle, pos, scale, yaw });
    let (handles, rows, _) = nature::yard_tree_set(&trees);
    assert_eq!(handles, vec!["h1", "h2"]);
    assert_eq!(rows, fl32(&t["set"]["trees"]));
    for c in t["wanted"].as_array().unwrap() {
        let i = |k: &str| c[k].as_i64().unwrap() as i32;
        let h = c["h"].as_array().map(|a| (a[0].as_i64().unwrap() as i32, a[1].as_i64().unwrap() as i32));
        let out = town::prebuild_wanted(i("x"), i("y"), i("px"), i("py"), h);
        let want: Vec<town::Slice> = c["out"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| town::Slice { s: s["s"].as_i64().unwrap() as i32, near: s["near"].as_bool().unwrap() })
            .collect();
        assert_eq!(out, want, "wanted {}", c["x"]);
    }
    for c in t["keys"].as_array().unwrap() {
        if let (Some(r), Some(fr)) = (c["r"].as_i64(), c["f"].as_i64()) {
            assert_eq!(town::record_frame_key(r, fr), c["out"].as_str().unwrap());
        }
    }
    for c in t["meets"].as_array().unwrap() {
        let l = &c["l"];
        let facts = town::TownFacts {
            has_exterior: !l["exterior"]["exteriorData"].is_null(),
            location_type: l["mapTableData"]["locationType"].as_u64().map(|x| x as u8),
            spawned: l["spawned"].as_bool().unwrap_or(false),
            capital: l["capital"].as_bool().unwrap_or(false),
        };
        assert_eq!(town::meets_town(&facts), c["out"].as_bool().unwrap(), "meets {l}");
    }
    let pairs = vec![vec![(1.0, 1.0), (2.0, 2.0)], vec![(5.0, 5.0), (2.0, 2.0)], vec![(9.0, 9.0)]];
    let kept = nature::kept_pairs(pairs.clone(), |p| p.clone(), |x, z| x + z < 12.0);
    let want: Vec<usize> = t["kept"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect();
    assert_eq!(kept, want.iter().map(|i| pairs[*i].clone()).collect::<Vec<_>>());
    let names: Vec<String> = t["names"].as_array().unwrap().iter().map(|n| n.as_str().unwrap().to_string()).collect();
    let owed = town::owed_of(
        3,
        3,
        &names,
        |n| (!n.is_empty()).then(|| n.to_string()),
        |n| n.starts_with("WALL"),
        |n| (n == "B.RMB" || n == "D.RMB").then(|| ("v".to_string(), format!("{n}.bin"))),
    );
    let w = t["owed"].as_array().unwrap();
    assert_eq!(owed.len(), w.len());
    for (o, w) in owed.iter().zip(w) {
        assert_eq!(
            (o.bx as u64, o.by as u64, o.name.as_str()),
            (w["bx"].as_u64().unwrap(), w["by"].as_u64().unwrap(), w["name"].as_str().unwrap())
        );
    }
    let about = town::neighbour_towns(20, 10, |x, y| x < 21 || y < 11, |x, y| (x + y) % 2 != 0 && x != 21);
    let want: Vec<(i32, i32)> = t["about"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p[0].as_i64().unwrap() as i32, p[1].as_i64().unwrap() as i32))
        .collect();
    assert_eq!(about, want);
}

#[test]
fn town_by_hand() {
    let mut meets: town::TownMeets<u32, &str> = town::TownMeets::default();
    let mut reads = 0;
    assert_eq!(
        meets.outline_at(1, 1, 7, |_| {
            reads += 1;
            Some("wall")
        }),
        Some("wall")
    );
    assert_eq!(
        meets.outline_at(1, 1, 7, |_| {
            reads += 1;
            Some("other")
        }),
        Some("wall")
    );
    assert_eq!(
        meets.outline_at(1, 1, 8, |_| {
            reads += 1;
            None
        }),
        None
    );
    assert_eq!(reads, 2);
    for i in 0..70 {
        meets.outline_at(i, 0, 1, |_| None);
    }
    assert_eq!(meets.len(), town::ABOUT_KEPT);
    assert!(!meets.outline_kept(1, 1, &8));
    let about = town::towns_about(5, 5, Some("own"), |_, _| true, |x, _| (x == 4).then_some("w"));
    assert_eq!(about.unwrap().iter().map(|a| (a.0, a.1)).collect::<Vec<_>>(), vec![(4, 4), (4, 5), (5, 5), (4, 6)]);
    // first_ready: the first ready pixel, the owing ones' pieces (unbuilt first).
    let owing = |i: usize| if i.is_multiple_of(2) { vec![format!("b:{i}")] } else { vec![] };
    let (first, need) = town::first_ready(5, owing, |i| i == 0);
    assert_eq!(first, Some(1));
    assert_eq!(need, vec!["b:2".to_string(), "b:4".into(), "b:0".into()]);
    assert_eq!(town::sweep_key(1, 2, &[(1, 1), (2, 2), (3, 3), (4, 4)]), "1/2;1,1;2,2;3,3");
    let mut keys = town::PersonTextureKeys::default();
    assert_eq!(keys.key(357, 2, 5), "357_2#5");
    assert_eq!(town::PREBUILD_REACH, 14);
}

#[test]
fn travel_by_hand() {
    assert_eq!(travel::far_distance_text(3.25), "3.3 km");
    assert_eq!(travel::far_distance_text(12.5), "13 km");
    assert_eq!(travel::far_distance_text(-1.0), "");
    let (label, sub) = travel::quest_mark_words(
        &[("Find the lost amulet of the old king in the barrow", "2 days"), ("Two", "")],
        "",
        "4.0 km",
    );
    assert_eq!(label, "Find the lost amulet of the old king\u{2026} (+1)");
    assert_eq!(sub, "4.0 km \u{b7} 2 days");
    let (label, sub) = travel::quest_mark_words(&[], "Bounty", "1.0 km");
    assert_eq!((label.as_str(), sub.as_str()), ("Bounty", "1.0 km"));
    assert_eq!(travel::change_at(0.0, 64.0, "clear", |m| if m < 37.0 { "clear".into() } else { "rain".into() }), 37.0);
    let way = travel::way_ahead(&[[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]], &[0, 1], |l| Some((l, l == 1)), false).unwrap();
    assert_eq!((way.0.len(), way.1, way.2), (2, vec![0], false));
    let e = travel::TvDungeon {
        local: dfo_scene::mat::trs([0.0; 3], 0.0, 0.0, 0.0, [1.0; 3]),
        bx: [-1.0, 0.0, -1.0, 1.0, 4.0, 1.0],
        h: 4.0,
    };
    assert!(travel::tv_dungeon_matrix(&e, [0.0; 3], Some(0.0), 0.0, 0.0).is_none()); // over a built pixel, not grown
    let m = travel::tv_dungeon_matrix(&e, [10.0, 0.0, 0.0], None, 3.0, 1.0).unwrap();
    assert_eq!((m[0], m[12], m[13]), (6.0, 10.0, 3.0));
    assert_eq!(travel::tv_dungeon_height(&[0.0, -2.0, 0.0, 1.0, 0.2, 1.0]), 0.5);
}

#[test]
fn nature_and_holds_by_hand() {
    assert_eq!(nature::tree_set_pick(1.0, true), nature::SetPick::Frame);
    assert_eq!(nature::tree_set_pick(1.0, false), nature::SetPick::Keep);
    assert_eq!(nature::tree_set_pick(5.0, true), nature::SetPick::Keep);
    assert_eq!(nature::tree_set_pick(9.0, true), nature::SetPick::Drop);
    let p = nature::YardPiece { scale: 2.0, mirrored: true, pos: [1.0, 0.0, 0.0], ..Default::default() };
    let (d, size) = nature::yard_draw(&p, [3.0, 4.0], false, [10.0, 0.0, 0.0]);
    assert_eq!(d, nature::YardDraw::Flat { size: [-6.0, 8.0], at: [11.0, 0.0, 0.0] });
    assert_eq!(size, [6.0, 8.0]);
    let mut h = physical::TextureHolds::default();
    assert_eq!(h.hold("r", None), physical::TextureAct::Upload);
    assert_eq!(h.hold("r", Some(true)), physical::TextureAct::None);
    assert_eq!(h.hold("r", Some(false)), physical::TextureAct::Upload);
    assert_eq!(h.count("r"), 3);
    assert_eq!(h.let_go("r"), physical::TextureAct::None);
    h.let_go("r");
    assert_eq!(h.let_go("r"), physical::TextureAct::Release);
    assert_eq!(physical::retry_after(0), Some(5000.0));
    assert_eq!(physical::retry_after(2), Some(20000.0));
    assert_eq!(physical::retry_after(3), None);
}

#[test]
fn jungle_by_hand() {
    use dfo_hosts::land::jungle::{HazeIn, JungleView, Where};
    let at = Where { px: 100, py: 200, lx: 10.0, lz: 20.0 };
    let frame = |depth: Option<f64>| HazeIn {
        fog_color: [0.5, 0.6, 0.7],
        fog_factor: None,
        eye: [0.0, 50.0, 0.0],
        focus: [0.0, 50.0, 0.0],
        eye_at: at,
        focus_at: at,
        dt: 0.016,
        minute: 360.0,
        weather: "Clear",
        wind: None,
        depth,
        canopy_depth: None,
        over_ground: 2.0,
        ground_under: 40.0,
        cy: 0.0,
    };
    let mut j = JungleView::new(true, false);
    let out = j.frame(&frame(None));
    assert_eq!(out.fog_color, [0.5, 0.6, 0.7]);
    assert!(out.haze.is_none());
    let out = j.frame(&frame(Some(2000.0)));
    assert!(out.haze.is_some(), "deep in a jungle the haze is on");
    assert!(out.sky_haze.is_some());
    let mut off = JungleView::new(false, false);
    assert!(off.frame(&frame(Some(2000.0))).haze.is_none());
}
