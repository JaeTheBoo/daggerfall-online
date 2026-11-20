//! The weapon techniques held to the JS: reads conformance/fixtures/combat/technique/technique.json (written by
//! conformance/combat_technique.fixture.mjs) and compares every number bit for bit.

use dfo_combat::technique::aim::{
    aim_for, backs_at, flight_apex, floor_under, foe_under_look, ground_aim, is_back_facing, launch_to, look_of,
    swing_blow, Cam, DASH_APEX, TECH_DROP_MAX, TECH_RISE_MAX,
};
use dfo_combat::technique::blow::{
    blow_mult, blow_reaches, scale_blow_damage, Blow, BlowArc, Foe, Lane, Sight, TECH_BODY_RADIUS, TECH_POINT_BLANK,
    TECH_REACH_UP,
};
use dfo_combat::technique::roster::*;
use dfo_combat::technique::runner::*;
use dfo_combat::technique::volley::{volley_points, volley_shafts};
use dfo_combat::technique::world::{ground_hit, World};
use serde_json::Value;
use std::path::PathBuf;

fn fixture() -> Value {
    let p =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/combat/technique/technique.json");
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs)", p.display()));
    serde_json::from_str(&text).expect("technique.json")
}

/// A number as the fixture writes it: a JSON number, or "NaN", "Infinity", "-Infinity", "-0".
fn num(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().expect("f64"),
        Value::String(s) => match s.as_str() {
            "NaN" => f64::NAN,
            "Infinity" => f64::INFINITY,
            "-Infinity" => f64::NEG_INFINITY,
            "-0" => -0.0,
            _ => panic!("not a number: {s}"),
        },
        _ => panic!("not a number: {v}"),
    }
}
fn opt(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| num(v))
}
fn v3(v: &Value) -> [f64; 3] {
    [num(&v[0]), num(&v[1]), num(&v[2])]
}
fn opt3(v: &Value) -> Option<[f64; 3]> {
    (!v.is_null()).then(|| v3(v))
}
#[track_caller]
fn same(a: f64, b: f64, what: &str) {
    assert!(a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()), "{what}: rust {a:?} js {b:?}");
}
#[track_caller]
fn same3(a: [f64; 3], b: &Value, what: &str) {
    for i in 0..3 {
        same(a[i], num(&b[i]), what);
    }
}
#[track_caller]
fn same_opt(a: Option<f64>, b: &Value, what: &str) {
    match a {
        None => assert!(b.is_null(), "{what}: rust None js {b}"),
        Some(a) => same(a, num(b), what),
    }
}

// ---- the made-up worlds, as the fixture builds them ---------------------------------------------------------------

struct Fake {
    planes: Vec<[f64; 6]>,
    ground: Option<fn(f64, f64) -> f64>,
}

fn world(name: &str) -> Fake {
    match name {
        "outdoor" => Fake {
            planes: vec![[0.0, 12.0, -5.0, 6.0, -50.0, 50.0]],
            ground: Some(|x, z| 0.05 * x - 0.03 * z + if x > 5.0 { 1.0 } else { 0.0 }),
        },
        "indoor" => Fake {
            planes: vec![
                [1.0, 0.0, -50.0, 50.0, -50.0, 50.0],
                [1.0, 2.8, -50.0, 50.0, -50.0, 50.0],
                [0.0, 8.0, -1.0, 4.0, -50.0, 50.0],
                [2.0, 15.0, -50.0, 50.0, -1.0, 4.0],
            ],
            ground: None,
        },
        "beam" => Fake { planes: vec![[1.0, 3.0, 2.0, 6.0, -50.0, 50.0]], ground: Some(|_, _| 0.0) },
        _ => panic!("world {name}"),
    }
}

impl World for Fake {
    fn raycast(&self, o: [f64; 3], d: [f64; 3], max: f64) -> f64 {
        let mut best = f64::INFINITY;
        for p in &self.planes {
            let a = p[0] as usize;
            if d[a] == 0.0 {
                continue;
            }
            let t = (p[1] - o[a]) / d[a];
            if t.is_nan() || t < 0.0 || t > max {
                continue;
            }
            let (b, c) = match a {
                0 => (1, 2),
                1 => (0, 2),
                _ => (0, 1),
            };
            let (pb, pc) = (o[b] + d[b] * t, o[c] + d[c] * t);
            if pb >= p[2] && pb <= p[3] && pc >= p[4] && pc <= p[5] && t < best {
                best = t;
            }
        }
        best
    }
    fn surface_hit(&self, o: [f64; 3], d: [f64; 3], max: f64) -> Option<f64> {
        self.ground?;
        let m = self.raycast(o, d, max);
        let best = m.min(ground_hit(o, d, max.min(m), self));
        best.is_finite().then_some(best)
    }
    fn ground_at(&self, x: f64, z: f64) -> f64 {
        self.ground.map_or(f64::NAN, |g| g(x, z))
    }
}

fn foe_of(r: &Value) -> Foe {
    Foe {
        id: r["id"].as_u64().unwrap(),
        dead: r["dead"].as_bool().unwrap(),
        feet: opt3(&r["feet"]),
        yaw: opt(&r["yaw"]),
        height: opt(&r["height"]),
        radius: None,
        ai_radius: opt(&r["aiRadius"]),
        player_body: r["playerBody"].as_bool().unwrap(),
        ..Default::default()
    }
}

fn str_of(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

#[test]
fn roster_matches() {
    let f = fixture();
    let rows = f["roster"].as_array().unwrap();
    assert_eq!(rows.len(), TECHNIQUES.len());
    for (t, r) in TECHNIQUES.iter().zip(rows) {
        let w = t.id;
        assert_eq!(t.id, r["id"]);
        assert_eq!(t.name, r["name"], "{w}");
        let fams: Vec<&str> = t.families.iter().map(|f| f.name()).collect();
        assert_eq!(serde_json::to_value(fams).unwrap(), r["families"], "{w}");
        assert_eq!(t.mech.name(), r["mech"], "{w}");
        assert_eq!(t.aim.map(|a| a.name()), r["aim"].as_str(), "{w}");
        same(t.base, num(&r["base"]), w);
        same(t.fatigue, num(&r["fatigue"]), w);
        same(t.cooldown, num(&r["cooldown"]), w);
        for (k, v) in [
            ("arrows", t.arrows),
            ("radius", t.radius),
            ("height", t.height),
            ("delay", t.delay),
            ("spread", t.spread),
            ("through", t.through),
            ("length", t.length),
            ("speed", t.speed),
            ("apex", t.apex),
            ("reach", t.reach),
            ("behind", t.behind),
            ("halfW", t.half_w),
            ("wounded", t.wounded),
            ("toHit", t.to_hit),
        ] {
            same_opt(v, &r[k], &format!("{w}.{k}"));
        }
        match t.range {
            Some(g) => {
                same(g[0], num(&r["range"][0]), w);
                same(g[1], num(&r["range"][1]), w);
            }
            None => assert!(r["range"].is_null(), "{w}"),
        }
        match t.arc {
            None => assert!(r["arc"].is_null(), "{w}"),
            Some(Arc::All) => assert_eq!(r["arc"], "all", "{w}"),
            Some(Arc::View) => assert_eq!(r["arc"], "view", "{w}"),
            Some(Arc::Half(h)) => same(h, num(&r["arc"]), w),
        }
        assert_eq!(t.strike, r["strike"].as_str(), "{w}");
        assert_eq!(t.single, r["single"].as_bool().unwrap_or(false), "{w}");
        assert_eq!(t.airborne, r["airborne"].as_bool().unwrap_or(false), "{w}");
    }
    let c = &f["consts"];
    same(TECHNIQUE_MAX_SPEED, num(&c["max"]), "max");
    for (name, b) in TECHNIQUE_BANDS {
        same(b[0], num(&c["bands"][name][0]), name);
        same(b[1], num(&c["bands"][name][1]), name);
    }
    for (name, p) in TECHNIQUE_PER_MILLE {
        same(p, num(&c["perMille"][name]), name);
    }
    assert_eq!(TECH_CHIP_COLOUR, c["chip"]);
    same(TECH_BODY_RADIUS, num(&c["bodyRadius"]), "bodyRadius");
    same(TECH_REACH_UP, num(&c["reachUp"]), "reachUp");
    same(TECH_POINT_BLANK, num(&c["pointBlank"]), "pointBlank");
    same(DASH_APEX, num(&c["dashApex"]), "dashApex");
    same(TECH_DROP_MAX, num(&c["drop"]), "drop");
    same(TECH_RISE_MAX, num(&c["rise"]), "rise");
    same3(TECH_COLOR, &c["color"], "color");
    same3(TECH_BAD_COLOR, &c["bad"], "bad");
    use dfo_combat::technique::aim as a;
    let texts = [
        NO_TECHNIQUE_TEXT,
        LADDER_OFF_TEXT,
        DUEL_TEXT,
        TIRED_TEXT,
        SHEATHED_TEXT,
        NO_AMMO_TEXT,
        a::OUT_OF_REACH_TEXT,
        a::NO_FOE_TEXT,
        a::CANNOT_LEAP_TEXT,
        a::NOT_HERE_TEXT,
        BEAST_TEXT,
        NO_SIGNATURE_TEXT,
        GAUNTLETS_TEXT,
        a::NO_ROOM_TEXT,
        UNKNOWN_TECHNIQUE,
        CHIP_UNBOUND,
    ];
    assert_eq!(serde_json::to_value(texts).unwrap(), c["texts"]);
}

#[test]
fn families_parts_and_mult_match() {
    let f = fixture();
    for r in f["families"].as_array().unwrap() {
        let t = r["t"].as_f64().filter(|t| t.fract() == 0.0).map(|t| t as i64);
        let piece = PieceRef { group: str_of(&r["group"]), template_index: t, skill_used: r["skill"].as_i64() };
        let fam = technique_family(Some(&piece));
        assert_eq!(fam.map(|f| f.name()), r["fam"].as_str(), "{r}");
        assert_eq!(serde_json::to_value(techniques_for(fam)).unwrap(), r["fits"], "{r}");
        for id in TECHNIQUES.iter().map(|t| t.id) {
            let fits = r["fits"].as_array().unwrap().iter().any(|x| x == id);
            assert_eq!(technique_fits(id, fam), fits);
        }
    }
    assert_eq!(technique_family(None), None);
    for r in f["parts"].as_array().unwrap() {
        let (id, v) = (str_of(&r["id"]), num(&r["v"]));
        let p = technique_parts(id, v);
        assert_eq!(technique_brief(id, v), r["brief"], "{r}");
        match p {
            None => assert!(r["parts"].is_null()),
            Some(p) => {
                let q = &r["parts"];
                assert_eq!(p.what, q["what"], "{r}");
                same(p.mult, num(&q["mult"]), id);
                same(p.fatigue, num(&q["fatigue"]), id);
                same(p.cooldown, num(&q["cooldown"]), id);
                assert_eq!(p.aims, q["aims"]);
            }
        }
    }
    for r in f["mult"].as_array().unwrap() {
        same(technique_mult(num(&r[0]), num(&r[1])), num(&r[2]), &r.to_string());
    }
}

#[test]
fn blows_match() {
    let f = fixture();
    for r in f["reaches"].as_array().unwrap() {
        let (fo, b, s) = (&r["foe"], &r["blow"], &r["sight"]);
        let foe = Foe {
            id: fo["id"].as_u64().unwrap(),
            feet: opt3(&fo["ai"]["feet"]),
            radius: opt(&fo["radius"]),
            ai_radius: opt(&fo["ai"]["radius"]),
            ..Default::default()
        };
        let blow = Blow {
            id: String::new(),
            mult: 1.0,
            wounded: 0.0,
            to_hit: 0.0,
            reach: num(&b["reach"]),
            arc: match &b["arc"] {
                Value::String(s) if s == "all" => BlowArc::All,
                Value::String(s) if s == "view" => BlowArc::View,
                v => BlowArc::Half(num(v)),
            },
            single: false,
            lane: (!b["lane"].is_null()).then(|| {
                let l = &b["lane"];
                Lane {
                    from: [num(&l["from"][0]), num(&l["from"][1])],
                    dir: [num(&l["dir"][0]), num(&l["dir"][1])],
                    len: num(&l["len"]),
                    half_w: num(&l["halfW"]),
                }
            }),
            target: b["target"].as_u64(),
            feet: opt3(&b["feet"]),
            yaw: num(&b["yaw"]),
        };
        let sight = Sight {
            dist: num(&s["dist"]),
            in_view: s["inView"].as_bool().unwrap(),
            los_clear: s["losClear"].as_bool().unwrap(),
        };
        assert_eq!(blow_reaches(&blow, &foe, &sight), r["reaches"].as_bool().unwrap(), "{r}");
    }
    for r in f["mults"].as_array().unwrap() {
        let m = blow_mult(num(&r["mult"]), num(&r["wounded"]), opt(&r["share"]));
        same(m, num(&r["m"]), &r.to_string());
        same(scale_blow_damage(num(&r["damage"]), m), num(&r["scaled"]), &r.to_string());
    }
    for r in f["blows"].as_array().unwrap() {
        let t = technique_by_id(str_of(&r["id"])).unwrap();
        let cam = Cam { feet: Some([1.0, 2.0, 3.0]), yaw: Some(0.5), ..Default::default() };
        check_blow(&swing_blow(t, 25.0, &cam), &r["blow"]);
    }
}

fn check_blow(b: &Blow, j: &Value) {
    assert_eq!(b.id, j["id"]);
    same(b.mult, num(&j["mult"]), "mult");
    same(b.wounded, num(&j["wounded"]), "wounded");
    same(b.to_hit, num(&j["toHit"]), "toHit");
    same(b.reach, num(&j["reach"]), "reach");
    match b.arc {
        BlowArc::All => assert_eq!(j["arc"], "all"),
        BlowArc::View => assert_eq!(j["arc"], "view"),
        BlowArc::Half(h) => same(h, num(&j["arc"]), "arc"),
    }
    assert_eq!(b.single, j["single"]);
    assert!(j["lane"].is_null() && j["target"].is_null());
    match b.feet {
        None => assert!(j["feet"].is_null()),
        Some(p) => same3(p, &j["feet"], "feet"),
    }
    same(b.yaw, num(&j["yaw"]), "yaw");
}

#[test]
fn volleys_match() {
    let f = fixture();
    for r in f["points"].as_array().unwrap() {
        let pts =
            volley_points(v3(&r["centre"]), num(&r["radius"]), r["n"].as_u64().unwrap() as usize, num(&r["turn"]));
        let js = r["pts"].as_array().unwrap();
        assert_eq!(pts.len(), js.len());
        for (p, q) in pts.iter().zip(js) {
            same3(*p, q, "point");
        }
    }
    let volley = technique_by_id("volley").unwrap();
    for r in f["shafts"].as_array().unwrap() {
        let w = world(str_of(&r["world"]));
        let fall = volley_shafts(
            volley,
            v3(&r["centre"]),
            v3(&r["feet"]),
            r["count"].as_u64().unwrap() as usize,
            num(&r["turn"]),
            &w,
        );
        same(fall.height, num(&r["fall"]["height"]), "height");
        let js = r["fall"]["shafts"].as_array().unwrap();
        assert_eq!(fall.shafts.len(), js.len());
        for (s, q) in fall.shafts.iter().zip(js) {
            let what = r.to_string();
            same(s.at, num(&q["at"]), &what);
            same3(s.from, &q["from"], &what);
            same3(s.dir, &q["dir"], &what);
            same3(s.to, &q["to"], &what);
        }
    }
}

#[test]
fn flights_and_aims_match() {
    let f = fixture();
    for r in f["launches"].as_array().unwrap() {
        let fl = launch_to(v3(&r["from"]), v3(&r["to"]), num(&r["apex"]), num(&r["max"]), 20.0);
        let j = &r["fl"];
        same3(fl.dir, &j["dir"], "dir");
        same(fl.along, num(&j["along"]), "along");
        same(fl.up, num(&j["up"]), "up");
        same(fl.time, num(&j["time"]), "time");
    }
    for r in f["aims"].as_array().unwrap() {
        let what = r.to_string();
        let w = world(str_of(&r["world"]));
        let c = &r["cam"];
        let cam = Cam { pos: opt3(&c["pos"]), feet: opt3(&c["feet"]), yaw: opt(&c["yaw"]), pitch: opt(&c["pitch"]) };
        let foes: Vec<Foe> = r["foes"].as_array().unwrap().iter().map(foe_of).collect();
        let tech = technique_by_id(str_of(&r["id"])).unwrap();
        let t = aim_for(tech, &cam, &w, &foes);
        let j = &r["target"];
        assert_eq!(t.ok, j["ok"].as_bool().unwrap(), "{what}");
        match t.point {
            None => assert!(j["point"].is_null(), "{what}"),
            Some(p) => same3(p, &j["point"], &what),
        }
        assert_eq!(t.foe.map(|i| i as u64), j["foe"].as_u64(), "{what}");
        assert_eq!(t.why, j["why"].as_str(), "{what}");
        same_opt(t.apex, &j["apex"], &what);
        match t.lane {
            None => assert!(j["lane"].is_null(), "{what}"),
            Some(l) => {
                let k = &j["lane"];
                for (a, b) in [
                    (l.from[0], &k["from"][0]),
                    (l.from[1], &k["from"][1]),
                    (l.dir[0], &k["dir"][0]),
                    (l.dir[1], &k["dir"][1]),
                    (l.len, &k["len"]),
                    (l.half_w, &k["halfW"]),
                    (l.yaw, &k["yaw"]),
                    (l.y, &k["y"]),
                ] {
                    same(a, num(b), &what);
                }
            }
        }
        let look = look_of(cam.yaw.unwrap_or(0.0), cam.pitch.unwrap_or(0.0));
        let eye = cam.pos.unwrap_or([0.0, 1.6, 0.0]);
        assert_eq!(foe_under_look(eye, look, 9.0, &w, &foes).map(|i| i as u64), r["under"].as_u64(), "{what}");
        let p = v3(&r["p"]);
        same_opt(floor_under(p, &w), &r["floor"], &what);
        let feet = v3(&r["feet"]);
        match ground_aim(eye, look, feet, &w, 9.0) {
            None => assert!(r["ground"].is_null(), "{what}"),
            Some((pt, d)) => {
                same3(pt, &r["ground"]["point"], &what);
                same(d, num(&r["ground"]["dist"]), &what);
            }
        }
        same_opt(flight_apex(feet, p, 1.6, 1.75, &w), &r["apex"], &what);
        check_blow(&swing_blow(tech, 20.0, &cam), &r["blow"]);
        let backs = backs_at(cam.feet, &foes).map(|v| v.into_iter().map(|i| i as u64).collect::<Vec<_>>());
        let js: Option<Vec<u64>> = (!r["backs"].is_null())
            .then(|| r["backs"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap()).collect());
        assert_eq!(backs, js, "{what}");
    }
    for r in f["backFacing"].as_array().unwrap() {
        assert_eq!(is_back_facing(num(&r[0]), v3(&r[1]), v3(&r[2])), r[3].as_bool().unwrap(), "{r}");
    }
}

#[test]
fn prices_and_refusals_match() {
    let f = fixture();
    for r in f["fatigue"].as_array().unwrap() {
        same(technique_fatigue(num(&r[0])), num(&r[1]), &r.to_string());
    }
    assert_eq!(not_ready_text("Volley", 3.0), f["texts"][0][0]);
    assert_eq!(ready_again_text("Volley"), f["texts"][0][1]);
    assert_eq!(not_ready_text("Cleave", 11.0), f["texts"][1][0]);
    for r in f["refusals"].as_array().unwrap() {
        let b = |k: &str| r[k].as_bool().unwrap();
        let tech = technique_by_id(str_of(&r["id"])).unwrap();
        let m = &r["motor"];
        let mb = |k: &str| m[k].as_bool().unwrap();
        let input = RefusalInput {
            key: r["key"].as_u64().unwrap() as u8,
            hand: b("hasHand").then(|| Hand {
                tech,
                value: 10.0,
                known: b("known"),
                signature: r["signature"].as_str().map(String::from),
                en: None,
            }),
            claws: b("claws"),
            weapon_in_hand: b("weaponIn"),
            gloves_have_line: b("glovesLine"),
            loot_rarity_on: b("ladder"),
            dueling: false,
            sheathed: b("sheathed"),
            acting: false,
            ready: b("ready"),
            gun_busy: b("gunBusy"),
            wait_left: 0.0,
            fatigue: num(&r["fatigue"]),
            can_fire: b("canFire"),
            ammo: num(&r["ammo"]),
            motor: (!m.is_null()).then(|| MotorFlags {
                climbing: mb("climbing"),
                on_wall: mb("onWall"),
                parkour_move: mb("parkour"),
                swimming: mb("swimming"),
                on_exterior_water: mb("onExteriorWater"),
                player_swimming: mb("playerSwimming"),
                levitating: mb("levitating"),
                slow_falling: mb("slowFalling"),
                grounded: mb("grounded"),
                riding: mb("riding"),
                down: mb("down"),
            }),
            made_refuses_flight: None,
        };
        let want = match &r["why"] {
            Value::Null => None,
            Value::Bool(true) => Some(Refusal::Silent),
            Value::String(s) => Some(Refusal::Say(s.clone())),
            v => panic!("why {v}"),
        };
        assert_eq!(refusal(&input), want, "{r}");
    }
}

#[test]
fn cooldowns_chips_and_waits() {
    let mut c = Cooldowns::default();
    c.start("volley");
    c.start("cleave");
    assert_eq!(c.left("volley"), 16.0);
    assert_eq!(c.left("nope"), 0.0);
    assert!(c.tick(f64::NAN).is_empty());
    assert_eq!(c.tick(5.0), Vec::<&str>::new()); // held to 0.25 a frame
    assert_eq!(c.left("volley"), 15.75);
    for _ in 0..35 {
        c.tick(0.25);
    }
    assert_eq!(c.left("cleave"), 0.0);
    assert!(c.left("volley") > 0.0);
    let tech = technique_by_id("cleave").unwrap();
    let hand = Hand { tech, value: 0.0, known: true, signature: None, en: None };
    let chip = technique_chip(&hand, 2.1, TECHNIQUE_ACTION, "Q");
    assert_eq!((chip.name.as_str(), chip.text.as_str(), chip.state), ("Cleave", "3s", "recovering"));
    let chip = technique_chip(&hand, 0.0, TECHNIQUE_ACTION, "Q");
    assert_eq!((chip.text.as_str(), chip.state), ("Q", "active"));
    let chip = technique_chip(&hand, 0.0, SIGNATURE_ACTION, "Q");
    assert_eq!(chip.text, CHIP_UNBOUND);
    let unknown = Hand { known: false, ..hand.clone() };
    assert_eq!(technique_name(Some(&unknown)), UNKNOWN_TECHNIQUE);
    let input = RefusalInput {
        key: 1,
        hand: Some(hand),
        loot_rarity_on: true,
        ready: true,
        wait_left: 2.3,
        fatigue: 1e6,
        ..Default::default()
    };
    assert_eq!(refusal(&input), Some(Refusal::Say("Cleave is not ready (3s).".into())));
}
