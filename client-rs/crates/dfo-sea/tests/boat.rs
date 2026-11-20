//! Holds `dfo_sea::boat` to Come Sail Away's runtime, its leaves and Unity's float32 arithmetic, bit for bit
//! (`fixtures/sea-boat/`, written by `conformance/sea-boat.fixture.mjs`).
mod common;

use std::collections::VecDeque;

use common::{assert_same, b, bits, dec, nums, same_bits};
use dfo_sea::boat::*;
use serde_json::{json, Value};

fn load(file: &str) -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/sea-boat/").to_string() + file;
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{path}: {e} (run `node conformance/sea-boat.fixture.mjs` in client-rs first)"));
    serde_json::from_str(&text).expect("fixture JSON")
}
fn arr<const N: usize>(v: &Value) -> [f64; N] {
    let n = nums(v);
    assert_eq!(n.len(), N, "{v}");
    std::array::from_fn(|i| n[i])
}
#[track_caller]
fn bits_n(rust: &[f64], js: &Value, what: &str) {
    let a = js.as_array().unwrap_or_else(|| panic!("{what}: not an array: {js}"));
    assert_eq!(a.len(), rust.len(), "{what}");
    for (i, (r, j)) in rust.iter().zip(a).enumerate() {
        bits(*r, j, &format!("{what}[{i}]"));
    }
}
fn opt<T>(v: &Value, f: impl Fn(&Value) -> T) -> Option<T> {
    (!v.is_null()).then(|| f(v))
}

#[test]
fn acos_is_v8s() {
    let m = load("math.json");
    for c in m["acos"].as_array().unwrap() {
        bits(acos(dec(&c[0])), &c[1], &format!("acos({})", c[0]));
    }
}

#[test]
fn the_quaternions_match_the_js() {
    let m = load("math.json");
    for (i, c) in m["quat"].as_array().unwrap().iter().enumerate() {
        let (a, bq, v) = (arr::<4>(&c["a"]), arr::<4>(&c["b"]), arr::<3>(&c["v"]));
        let e = arr::<3>(&c["e"]);
        bits_n(&quat_multiply(a, bq), &c["mul"], &format!("{i} mul"));
        bits_n(&quat_angle_axis(dec(&c["deg"]), arr(&c["axis"])), &c["aa"], &format!("{i} angleAxis"));
        bits_n(&quat_rotate(a, v), &c["rot"], &format!("{i} rotate"));
        bits_n(&quat_slerp(a, bq, dec(&c["t"])), &c["slerp"], &format!("{i} slerp"));
        bits_n(&quat_euler(e[0], e[1], e[2]), &c["euler"], &format!("{i} euler"));
        bits(quat_angle_unity(a, bq), &c["ang"], &format!("{i} angle"));
        bits_n(&quat_rotate_towards(a, bq, dec(&c["md"])), &c["toward"], &format!("{i} rotateTowards"));
    }
}

#[test]
fn the_vectors_match_the_js() {
    let m = load("math.json");
    for (i, c) in m["vec"].as_array().unwrap().iter().enumerate() {
        let (a, bv, n) = (arr::<3>(&c["a"]), arr::<3>(&c["b"]), arr::<3>(&c["n"]));
        let (mag, s) = (dec(&c["mag"]), dec(&c["s"]));
        bits_n(&v_normalized(a), &c["norm"], &format!("{i} normalized"));
        bits_n(&v_project_on_plane(a, n), &c["proj"], &format!("{i} project"));
        bits_n(&v_move_towards(a, bv, mag), &c["mt"], &format!("{i} moveTowards"));
        bits_n(&v_move_towards(arr::<2>(&c["d2"]), arr::<2>(&c["t2"]), mag), &c["mt2"], &format!("{i} moveTowards2"));
        bits(mathf_move_towards(a[0], bv[0], mag), &c["mft"], &format!("{i} mathf moveTowards"));
        bits(mathf_lerp(a[0], bv[0], s), &c["lerp"], &format!("{i} lerp"));
        bits(mathf_lerp_unclamped(a[0], bv[0], s), &c["lerpU"], &format!("{i} lerpUnclamped"));
        bits(v_angle(a, bv), &c["ang"], &format!("{i} angle"));
        bits(v_signed_angle(a, bv, n), &c["sang"], &format!("{i} signedAngle"));
        bits_n(&v_rotate_towards(a, bv, dec(&c["rad"]), mag), &c["rt"], &format!("{i} rotateTowards"));
        assert_eq!(v_equals(a, bv), b(c, "eq"), "{i} equals");
    }
}

#[test]
fn the_leaves_match_the_js() {
    let m = load("math.json");
    for (i, c) in m["leaves"].as_array().unwrap().iter().enumerate() {
        let (rest, toward) = swing_step(dec(&c["sw"]), dec(&c["cur"]), dec(&c["mod"]));
        assert_eq!(rest, c["swing"][0].as_bool().unwrap(), "{i} swing rest");
        bits(toward, &c["swing"][1], &format!("{i} swing toward"));
        assert_eq!(way_rests(dec(&c["wanted"]), dec(&c["was"]), dec(&c["dot"])), b(c, "rests"), "{i} wayRests");
        let k = if c["k"].is_null() { f64::NAN } else { dec(&c["k"]) };
        bits(peace_share(k), &c["peace"], &format!("{i} peaceShare"));
        let (hull, variant) = (dec(&c["hull"]) as i64, dec(&c["variant"]) as i64);
        bits(sail_free_gain(hull, variant), &c["gain"], &format!("{i} sailFreeGain"));
        let packed = packed_hull_weight(hull);
        if c["packed"].is_null() {
            assert!(packed.is_nan(), "{i} packed");
        } else {
            bits(packed, &c["packed"], &format!("{i} packedHullWeight"));
        }
        bits(hull_from_message(dec(&c["msg"])), &c["fromMsg"], &format!("{i} hullFromMessage"));
        bits(variant_from_message(dec(&c["msg"])), &c["variantOf"], &format!("{i} variantFromMessage"));
        assert_eq!(cargo_mod_words(dec(&c["mod"])).map(str::to_string), c["words"].as_str().map(str::to_string));
    }
    let t = &m["tables"];
    bits_n(&HULL_PRICES, &t["prices"], "HULL_PRICES");
    bits_n(&HULL_WEIGHTS, &t["weights"], "HULL_WEIGHTS");
    bits(PACKED_WEIGHT_MAX, &t["packedMax"], "PACKED_WEIGHT_MAX");
}

// ── the helm ──────────────────────────────────────────────────────────────────────────────────────────────────────

fn settings(v: &Value) -> Settings {
    let mut s = Settings::default();
    let bo = |k: &str, d: bool| v.get(k).and_then(Value::as_bool).unwrap_or(d);
    let nu = |k: &str| v.get(k).map_or(1.0, dec);
    s.waves = bo("Waves.Enable", true);
    s.auto_trimming = bo("SailingAssist.AutoTrimming", true);
    s.auto_stow_square = bo("SailingAssist.AutoStowSquareSails", true);
    s.oar_move_speed = nu("Handling.OarMoveSpeed");
    s.sail_move_speed = nu("Handling.SailMoveSpeed");
    s.oar_move_accel = nu("Handling.OarMoveAcceleration");
    s.sail_move_accel = nu("Handling.SailMoveAcceleration");
    s.oar_turn_speed = nu("Handling.OarTurnSpeed");
    s.sail_turn_speed = nu("Handling.SailTurnSpeed");
    s.oar_turn_accel = nu("Handling.OarTurnAcceleration");
    s.sail_turn_accel = nu("Handling.SailTurnAcceleration");
    s.cargo_threshold = v.get("Cargo.CargoThreshold").map_or(500.0, dec);
    s.player_weight = bo("Cargo.PlayerWeight", true);
    s.horse_item = bo("Cargo.HorseItem", false);
    s.cart_item = bo("Cargo.CartItem", false);
    s
}

fn hull_of(d: &Value, h: &Value) -> Hull {
    let m = nums(&d["mods"]);
    let kind = |k: &str| match k {
        "square" => SailKind::Square,
        "lateen" => SailKind::Lateen,
        "gaff" => SailKind::Gaff,
        "stay" => SailKind::Stay,
        _ => SailKind::Other,
    };
    let stowed = h["stowed"].as_array().unwrap();
    let boom_locals = h["booms"].as_array().unwrap();
    Hull {
        hull: dec(&d["hull"]) as i64,
        variant: dec(&d["variant"]) as i64,
        crewed: b(d, "crewed"),
        mods: Modifiers {
            move_speed_oar: m[0],
            move_accel_oar: m[1],
            move_speed_sail: m[2],
            move_accel_sail: m[3],
            turn_speed_oar: m[4],
            turn_accel_oar: m[5],
            turn_speed_sail: m[6],
            turn_accel_sail: m[7],
            animation: m[8],
            rudder: m[9],
            cargo_threshold: m[10],
        },
        pos: arr(&h["pos"]),
        rot: arr(&h["rot"]),
        mesh_rot: arr(&h["mesh"]),
        nodes: arr(&h["nodes"]),
        sails: d["sails"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
            .map(|(i, s)| Sail {
                kind: kind(s["kind"].as_str().unwrap()),
                small: b(s, "small"),
                large: b(s, "large"),
                stowed: stowed[i].as_bool().unwrap(),
                has_animator: b(s, "animator"),
                chain: s["chain"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|l| if l.is_array() { Link::Fixed(arr(l)) } else { Link::Boom(l.as_u64().unwrap() as usize) })
                    .collect(),
            })
            .collect(),
        booms: d["booms"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
            .map(|(i, bm)| Boom {
                kind: match bm["kind"].as_str().unwrap() {
                    "square" => BoomKind::Square,
                    "lateen" => BoomKind::Lateen,
                    "gaff" => BoomKind::Gaff,
                    _ => BoomKind::Other,
                },
                above: bm["above"].as_array().unwrap().iter().map(arr).collect(),
                local: arr(&boom_locals[i]),
                stow_from: bm["from"].as_u64().map(|x| x as usize),
            })
            .collect(),
        way: dec(&h["way"]),
    }
}

fn state_of(s: &Value) -> BoatState {
    BoatState {
        sail_position: dec(&s["sp"]) as i32,
        oar_throttle: dec(&s["ot"]) as i32,
        sail_way: dec(&s["sw"]),
        move_vector_current: arr(&s["mvc"]),
        move_vector_target: arr(&s["mvt"]),
        wind_vector_target: arr(&s["wt"]),
        wind_vector_current: arr(&s["wc"]),
        wind_turns: 0,
        turn_target: dec(&s["tt"]),
        turn_current: dec(&s["tc"]),
        velocity_target: arr(&s["vt"]),
        velocity_current: arr(&s["vc"]),
        collision_vector: arr(&s["cv"]),
        collision_directions: s["cd"].as_array().unwrap().iter().map(arr).collect(),
        last_boat_position: arr(&s["lp"]),
        last_boat_direction: arr(&s["ld"]),
        input_current: arr(&s["ic"]),
        oar_mode_timer: dec(&s["omt"]),
        boat_cargo_mod: dec(&s["cm"]),
        cargo_threshold: dec(&s["ct"]),
        last_weight: dec(&s["lw"]),
        current_vector: arr(&s["cur"]),
        time_scale_index: dec(&s["tsi"]) as usize,
        gale: opt(&s["gale"], |g| Gale { wind: dec(&g[0]), turn: dec(&g[1]) }),
        trim_angle: dec(&s["ta"]),
        trim_angle_square: dec(&s["tas"]),
        irons_for: dec(&s["if"]),
        irons_told: b(s, "it"),
        responsive: b(s, "resp"),
    }
}

#[track_caller]
fn check(st: &BoatState, h: &Hull, js: &Value, jh: &Value, what: &str) {
    for (k, r) in [
        ("sw", st.sail_way),
        ("tt", st.turn_target),
        ("tc", st.turn_current),
        ("omt", st.oar_mode_timer),
        ("cm", st.boat_cargo_mod),
        ("ct", st.cargo_threshold),
        ("lw", st.last_weight),
        ("ta", st.trim_angle),
        ("tas", st.trim_angle_square),
        ("if", st.irons_for),
    ] {
        bits(r, &js[k], &format!("{what} {k}"));
    }
    for (k, r) in [
        ("mvc", st.move_vector_current),
        ("mvt", st.move_vector_target),
        ("wt", st.wind_vector_target),
        ("wc", st.wind_vector_current),
        ("vt", st.velocity_target),
        ("vc", st.velocity_current),
        ("cv", st.collision_vector),
        ("lp", st.last_boat_position),
        ("ld", st.last_boat_direction),
        ("cur", st.current_vector),
    ] {
        bits_n(&r, &js[k], &format!("{what} {k}"));
    }
    bits_n(&st.input_current, &js["ic"], &format!("{what} ic"));
    assert_eq!(st.sail_position, dec(&js["sp"]) as i32, "{what} sp");
    assert_eq!(st.oar_throttle, dec(&js["ot"]) as i32, "{what} ot");
    assert_eq!(st.irons_told, b(js, "it"), "{what} it");
    assert_eq!(st.time_scale_index, dec(&js["tsi"]) as usize, "{what} tsi");
    let cd: Vec<Value> = st.collision_directions.iter().map(|d| json!(d)).collect();
    assert_same(&json!(cd), &js["cd"], &format!("{what} cd"));
    let gale = st.gale.map(|g| json!([g.wind, g.turn])).unwrap_or(Value::Null);
    assert_same(&gale, &js["gale"], &format!("{what} gale"));
    bits_n(&h.pos, &jh["pos"], &format!("{what} pos"));
    bits_n(&h.rot, &jh["rot"], &format!("{what} rot"));
    bits_n(&h.mesh_rot, &jh["mesh"], &format!("{what} mesh"));
    bits_n(&h.nodes, &jh["nodes"], &format!("{what} nodes"));
    bits(h.way, &jh["way"], &format!("{what} way"));
    for (i, bm) in h.booms.iter().enumerate() {
        bits_n(&bm.local, &jh["booms"][i], &format!("{what} boom {i}"));
    }
    for (i, s) in h.sails.iter().enumerate() {
        assert_eq!(s.stowed, jh["stowed"][i].as_bool().unwrap(), "{what} sail {i} stowed");
    }
}

fn frame_of(v: &Value) -> Frame {
    let held: Vec<&str> = v["held"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
    let press: Vec<&str> = v["press"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
    let h = |k: &str| held.contains(&k);
    let p = |k: &str| press.contains(&k);
    // the press of a key newly held counts too (csaScene's latch), but no held key is a ladder or sail key
    Frame {
        dt: dec(&v["dt"]),
        time: dec(&v["t"]),
        move_right: h("MoveRight"),
        move_left: h("MoveLeft"),
        run: h("Run"),
        trim_right: h("BoatTrimRight"),
        trim_left: h("BoatTrimLeft"),
        trim_modifier: h("BoatTrimModifier"),
        up: p("MoveForwards") || p("BoatSailUp"),
        down: p("MoveBackwards") || p("BoatSailDown"),
        toggle_sail: p("BoatToggleSail"),
        horizontal: dec(&v["hz"]),
        autorun: b(v, "ar"),
        peace: if v["peace"].is_null() { f64::NAN } else { dec(&v["peace"]) },
        way_scale: arr(&v["ws"]),
        brake: dec(&v["brake"]),
        gale: opt(&v["gale"], |g| Gale { wind: dec(&g[0]), turn: dec(&g[1]) }),
        drift: opt(&v["drift"], arr),
        warp: opt(&v["warp"], |w| Warp { pos: arr(&w["pos"]), rot: arr(&w["rot"]) }),
        refit: opt(&v["refit"], |r| {
            let r = nums(r);
            Refit { speed: r[0], oars: r[1], turn: r[2], cargo: r[3] }
        })
        .unwrap_or_default(),
        sail_refused: v["refused"].as_str().map(str::to_string),
        firm_sail: 0.0,
        ground_built: true,
    }
}

#[test]
fn the_helm_matches_the_js() {
    let runs = load("helm.json");
    let runs = runs.as_array().unwrap();
    assert!(runs.len() >= 20);
    for (r, run) in runs.iter().enumerate() {
        let set = settings(&run["settings"]);
        let mut st = state_of(&run["start"]["state"]);
        let mut hull = hull_of(&run["hull"], &run["start"]["hull"]);
        check(&st, &hull, &run["start"]["state"], &run["start"]["hull"], &format!("run {r} start"));
        for (i, fr) in run["frames"].as_array().unwrap().iter().enumerate() {
            let what = format!("run {r} frame {i}");
            let input = &fr["in"];
            let frame = frame_of(input);
            for ev in fr["ev"].as_array().unwrap() {
                let e = &ev[1];
                match ev[0].as_str().unwrap() {
                    "wind" => update_wind(
                        &mut st,
                        false,
                        dec(&e["weather"]) as i64,
                        dec(&e["hour"]),
                        dec(&e["y"]),
                        dec(&e["rf"]),
                        dec(&e["ri"]),
                        frame.dt,
                    ),
                    "load" => {
                        let l = Load {
                            cargo: dec(&e["w"]),
                            female: b(e, "fem"),
                            carried: dec(&e["carried"]),
                            wagon: dec(&e["wagon"]),
                            horse: b(e, "horse"),
                            cart: b(e, "cart"),
                        };
                        let words = update_boat_cargo_mod(&mut st, &hull, &set, &l, frame.refit.cargo);
                        let said: Vec<Value> = words.into_iter().map(|w| json!(w)).collect();
                        assert_same(&json!(said), &ev[2], &format!("{what} load words"));
                    }
                    other => panic!("{other}"),
                }
            }
            // the frame as csaScene steps it: the frame's end (the wind), FixedUpdate, Update, LateUpdate
            end_of_frame(&mut st, frame.dt);
            let nb: Option<[[bool; 3]; 3]> =
                input.get("nb").map(|n| std::array::from_fn(|x| std::array::from_fn(|z| n[x][z].as_bool().unwrap())));
            let player = input.get("player").map_or([0.0; 3], arr);
            fixed_update_current(&mut st, &set, nb.as_ref(), player, b(input, "night"), b(input, "block"));
            let said = update_sailing(&mut st, &mut hull, &set, &frame);
            let mut probes: VecDeque<Value> = fr["probes"].as_array().unwrap().iter().cloned().collect();
            let probes = std::cell::RefCell::new(&mut probes);
            let take = |kind: &str| {
                let p = probes.borrow_mut().pop_front().unwrap_or_else(|| panic!("{what}: no {kind} read in the JS"));
                assert_eq!(p[0], kind, "{what}: the JS read {} here", p[0]);
                p[1].clone()
            };
            late_update_sailing(&mut st, &mut hull, &frame, &mut |_| arr(&take("n")), &mut |_| {
                take("c").as_array().unwrap().iter().map(arr).collect()
            });
            assert!(probes.borrow().is_empty(), "{what}: the JS read more: {:?}", probes.borrow());
            bob(&st, &mut hull, frame.time, 0);
            let hud: Vec<Value> = said.hud.iter().map(|s| json!(s)).collect();
            assert_same(&json!(hud), &fr["hud"], &format!("{what} hud"));
            assert!(same_bits(said.fatigue, dec(&fr["fatigue"])), "{what} fatigue");
            if let Some(pose) = fr.get("pose") {
                let p = nums(pose);
                for (k, (rv, jv)) in hull
                    .pos
                    .iter()
                    .chain(&hull.rot)
                    .chain(&st.move_vector_current)
                    .chain(std::iter::once(&st.turn_current))
                    .zip(&p)
                    .enumerate()
                {
                    assert!(same_bits(*rv, *jv), "{what} pose[{k}]: rust {rv:e}, js {jv:e}");
                }
            } else {
                check(&st, &hull, &fr["state"], &fr["hull"], &what);
                bits(sail_way_of(&st, &mut hull, &set, &frame), &fr["sailWay"], &format!("{what} sailWayOf"));
                bits(oar_way_of(&st, &mut hull, &set, &frame), &fr["oarWay"], &format!("{what} oarWayOf"));
            }
        }
    }
}
