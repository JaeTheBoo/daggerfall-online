//! Holds `dfo_sea::captain` to `src/systems/naval/navalAI.js` stepCaptain, bit for bit (`fixtures/sea-captain/`, written by
//! `conformance/sea-captain.fixture.mjs`): the same scenarios sailed frame by frame to the same answers and states.
mod common;

use common::*;
use dfo_sea::captain::*;
use dfo_sea::gunnery::Solution;
use dfo_sea::js::Mulberry32;
use serde_json::{json, Value};

fn load_captain(file: &str) -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/sea-captain/").to_string() + file;
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{path}: {e} (run `node conformance/sea-captain.fixture.mjs` in client-rs first)"));
    serde_json::from_str(&text).expect("fixture JSON")
}

/// A number as `enc` writes it.
fn enc(x: f64) -> Value {
    if x.is_nan() {
        json!("NaN")
    } else if x == f64::INFINITY {
        json!("Inf")
    } else if x == f64::NEG_INFINITY {
        json!("-Inf")
    } else if x == 0.0 && x.is_sign_negative() {
        json!("-0")
    } else {
        dfo_sea::js::num(x)
    }
}
fn encs(v: &[f64]) -> Value {
    Value::Array(v.iter().map(|x| enc(*x)).collect())
}
fn opt(v: Option<f64>) -> Value {
    v.map_or(Value::Null, enc)
}

fn measure_word(m: &FighterMeasure) -> Value {
    json!({
        "hull": m.hull, "hullHp": enc(m.hull_hp), "hullShare": enc(m.hull_share), "crewShare": enc(m.crew_share),
        "crew": enc(m.crew), "strikes": m.strikes, "skill": enc(m.skill), "range": enc(m.range), "turn": enc(m.turn),
        "crewed": m.crewed, "tactic": m.tactic, "player": m.player,
    })
}

#[test]
fn tables() {
    let t = load_captain("tables.json");
    let classes = t["classes"].as_array().expect("classes");
    assert_eq!(classes.len(), SHIP_CLASSES.len());
    for (c, j) in SHIP_CLASSES.iter().zip(classes) {
        let rust = json!({
            "id": c.id, "faction": c.faction, "hull": c.hull, "hullHp": enc(c.hull_hp), "crew": enc(c.crew),
            "speed": enc(c.speed), "turn": enc(c.turn), "skill": enc(c.skill), "range": enc(c.range),
            "flagship": c.flagship, "tactic": c.tactic, "reloadK": enc(c.reload_k), "power": measure_word(&class_power(c)),
        });
        assert_same(&rust, j, c.id);
    }
    for (h, j) in t["hulls"].as_array().expect("hulls").iter().enumerate() {
        let m = hull_more(h as i64);
        let rust = json!({
            "hullHp": enc(m.hull_hp), "top": enc(m.top), "rig": m.rig.map(|r| encs(&r)),
            "rangeOfHull": enc(range_of_hull(h as i64)), "turnOfHull": enc(turn_of_hull(h as i64)),
        });
        assert_same(&rust, j, &format!("hull {h}"));
    }
    for row in t["layMin"].as_array().expect("layMin") {
        let side: &'static str = match row[1].as_str() {
            Some("starboard") => "starboard",
            Some("port") => "port",
            Some("bow") => "bow",
            _ => "stern",
        };
        let (h, th) = (row[0].as_i64().unwrap(), row[2].as_i64().unwrap());
        bits(lay_min(h, side, th), &row[3], &format!("layMin {row}"));
    }
    let powers: Vec<FighterMeasure> = SHIP_CLASSES.iter().map(class_power).collect();
    for row in t["strike"].as_array().expect("strike") {
        let (i, j) = (row[0].as_u64().unwrap() as usize, row[1].as_u64().unwrap() as usize);
        bits(strike_time(&powers[i], &powers[j]), &row[2], &format!("strikeTime {i} {j}"));
        bits(odds(&powers[i], &powers[j]), &row[3], &format!("odds {i} {j}"));
    }
    for row in t["tempers"].as_array().expect("tempers") {
        let cls = class_by_id(row[0].as_str().unwrap()).unwrap();
        let seed = dec(&row[1]) as u64 as u32;
        assert_eq!(temper_of(cls, seed, BOLD_SHARE), row[2].as_str().unwrap(), "temper {row}");
    }
}

fn solution_word(s: &Solution) -> Value {
    let land = s.landings.get(s.landings.len() >> 1).cloned().flatten().map(|l| encs(&l.1));
    json!({
        "side": s.side, "gun": s.gun, "shot": s.shot, "elevation": enc(s.elevation), "range": enc(s.range),
        "maxRange": enc(s.max_range), "dir": encs(&s.dir), "land": land,
    })
}

fn state_word(c: &Captain) -> Value {
    let s = &c.ship;
    let g = &c.guns;
    let mut run_out: Vec<&str> = c.run_out.keys().copied().collect();
    run_out.sort();
    json!([
        enc(s.pos[0]),
        enc(s.pos[1]),
        enc(s.pos[2]),
        enc(s.yaw),
        enc(s.speed),
        enc(s.sails),
        enc(s.heel),
        enc(s.yaw_rate),
        enc(s.heel_vel),
        enc(s.sweeps),
        enc(s.aground),
        enc(c.clock),
        c.mode,
        c.target,
        enc(c.berth_side),
        c.waypoint.map(|w| encs(&w)),
        enc(c.want_rate),
        enc(c.avoid_swing),
        opt(s.avoid_heading),
        enc(s.avoid_dir),
        c.present.as_ref().map(|p| p.side),
        opt(c.tack.map(|t| t.0)),
        encs(&g.clocks),
        g.loads,
        run_out,
    ])
}

fn v3o(v: &Value) -> Option<[f64; 3]> {
    (!v.is_null()).then(|| v3(v))
}

fn sail(file: &str) {
    let sc = load_captain(file);
    let name = s(&sc, "name").unwrap();
    let dt = f(&sc, "dt");
    let sea_y = f(&sc, "seaY");
    let wind = v3o(&sc["wind"]);
    let night = b(&sc, "night");
    let land = sc["land"].clone();
    let island = land.get("island").map(nums);
    let coast = of(&land, "coast");
    let is_water = move |x: f64, z: f64, _hull: i64| {
        if let Some(i) = &island {
            let (cx, cz, r) = (i[0], i[1], i[2]);
            if (x - cx) * (x - cx) + (z - cz) * (z - cz) <= r * r {
                return false;
            }
        }
        !coast.is_some_and(|c| z > c)
    };
    let notoriety = |crown: Option<&str>| match crown {
        Some("Wayrest") => 60.0,
        Some("Daggerfall") => 20.0,
        _ => 0.0,
    };
    let defs = sc["ships"].as_array().unwrap();
    let mut fleet: Vec<Captain> = vec![];
    for (d, init) in defs.iter().zip(sc["init"].as_array().unwrap()) {
        let mut c = Captain::new(
            &s(d, "id").unwrap(),
            dec(&d["seed"]) as u32,
            &s(d, "cls").unwrap(),
            v3(&d["pos"]),
            f(d, "yaw"),
            s(d, "temper").as_deref(),
        )
        .unwrap();
        assert_eq!(c.temper, init["temper"].as_str().unwrap(), "{name} temper");
        let dm = &init["damage"];
        c.set_damage(Damage {
            state: s(dm, "state").unwrap(),
            hull: f(dm, "hull"),
            max_hull: f(dm, "maxHull"),
            crew: f(dm, "crew"),
            max_crew: f(dm, "maxCrew"),
            way_share: f(dm, "wayShare"),
        });
        c.crown = s(d, "crown");
        for p in d.get("provoked").and_then(Value::as_array).into_iter().flatten() {
            c.provoke(p[0].as_str().unwrap(), dec(&p[1]));
        }
        c.course = d.get("course").map(|v| {
            let n = nums(v);
            [n[0], n[1]]
        });
        c.sight = of(d, "sight");
        c.lashed = s(d, "lashed");
        c.boarded = b(d, "boarded");
        c.adrift = b(d, "adrift");
        fleet.push(c);
    }
    struct Player {
        id: String,
        pos: [f64; 3],
        vel: [f64; 3],
        yaw: Option<f64>,
        hull: i64,
        hull_share: Option<f64>,
        crippled: bool,
        peer: bool,
        boarders: Option<bool>,
        lit: bool,
        notoriety: Option<f64>,
        power: Option<PowerWord>,
    }
    let mut players: Vec<Player> = sc
        .get("players")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|p| {
            let hull = p["hull"].as_i64().unwrap();
            let hull_share = of(p, "hullShare");
            let power = match s(p, "power").as_deref() {
                Some("n") => Some(PowerWord::Number),
                Some("m") => Some(PowerWord::Measure(fighting_power(FighterSpec {
                    hull_share: hull_share.unwrap_or(1.0),
                    player: true,
                    ..FighterSpec::new(hull, hull_more(hull).hull_hp)
                }))),
                _ => None,
            };
            Player {
                id: s(p, "id").unwrap(),
                pos: v3(&p["pos"]),
                vel: v3(&p["vel"]),
                yaw: of(p, "yaw"),
                hull,
                hull_share,
                crippled: b(p, "crippled"),
                peer: b(p, "peer"),
                boarders: p.get("boarders").and_then(Value::as_bool),
                lit: b(p, "lit"),
                notoriety: of(p, "notoriety"),
                power,
            }
        })
        .collect();
    let mut gunfire: Vec<Gunfire> = sc
        .get("gunfire")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|g| Gunfire { pos: v3(&g["pos"]), at: f(g, "at"), by: s(g, "by").unwrap() })
        .collect();
    let mut rng = Mulberry32::new(dec(&sc["seed"]) as u32);
    let mut random = move || rng.next_f64();
    let outs = sc["outs"].as_array().unwrap();
    let grapples = sc["grapples"].as_array().unwrap();
    let snaps = sc["snaps"].as_array().unwrap();
    let (mut oi, mut gi, mut si) = (0, 0, 0);
    let every = sc["stateEvery"].as_u64().unwrap();
    let frames = sc["frames"].as_u64().unwrap();
    for frame in 0..frames {
        let now = frame as f64 * dt;
        for i in 0..fleet.len() {
            let mut contacts: Vec<Contact> = fleet
                .iter()
                .zip(defs)
                .map(|(c, d)| Contact {
                    id: c.id.clone(),
                    faction: Some(c.cls.faction.to_string()),
                    pos: c.ship.pos,
                    vel: Some(dfo_sea::helm::velocity_of(&c.ship)),
                    speed: Some(c.ship.speed),
                    yaw: Some(c.ship.yaw),
                    hull: Some(c.ship.hull),
                    struck: c.damage.state == "struck",
                    struck_to: s(d, "struckTo"),
                    ship: Some(c.view()),
                    ..Contact::default()
                })
                .collect();
            contacts.extend(players.iter().map(|p| Contact {
                id: p.id.clone(),
                player: true,
                pos: p.pos,
                vel: Some(p.vel),
                speed: Some(dfo_motor::jsmath::hypot(&[p.vel[0], p.vel[2]])),
                yaw: p.yaw,
                hull: Some(p.hull),
                hull_share: p.hull_share,
                crippled: p.crippled,
                peer: p.peer,
                boarders: p.boarders,
                lit: p.lit,
                notoriety: p.notoriety,
                power: p.power,
                ..Contact::default()
            }));
            let fired = gunfire.clone();
            let mut world = World {
                now,
                dt,
                sea_y,
                wind,
                night,
                contacts: &contacts,
                gunfire: &fired,
                boarders: None,
                is_water: &is_water,
                notoriety: &notoriety,
                random: &mut random,
            };
            let o = fleet[i].step(&mut world);
            for _ in &o.volleys {
                gunfire.push(Gunfire { pos: fleet[i].ship.pos, at: now, by: fleet[i].id.clone() });
            }
            let what = format!("{name} frame {frame} ship {i}");
            if o.volleys.is_empty() && o.barrels.is_empty() && o.run_outs.is_empty() && o.grapple.is_some() {
                assert_same(&json!([frame, i, o.grapple]), &grapples[gi], &what);
                gi += 1;
            } else if !o.volleys.is_empty() || !o.barrels.is_empty() || o.grapple.is_some() || !o.run_outs.is_empty() {
                let rust = json!({
                    "frame": frame, "ship": i,
                    "volleys": o.volleys.iter().map(|v| json!({"side": v.side, "solution": solution_word(&v.solution)})).collect::<Vec<_>>(),
                    "barrels": o.barrels.iter().map(solution_word).collect::<Vec<_>>(),
                    "grapple": o.grapple, "runOuts": o.run_outs,
                });
                assert!(oi < outs.len(), "{what}: rust answered {rust}, js nothing more");
                assert_same(&rust, &outs[oi], &what);
                oi += 1;
            }
        }
        for p in &mut players {
            p.pos[0] += p.vel[0] * dt;
            p.pos[2] += p.vel[2] * dt;
        }
        if frame % every == every - 1 {
            let snap = &snaps[si]["ships"];
            for (i, c) in fleet.iter().enumerate() {
                assert_same(&state_word(c), &snap[i], &format!("{name} state frame {frame} ship {i}"));
            }
            si += 1;
        }
    }
    assert_eq!((oi, gi, si), (outs.len(), grapples.len(), snaps.len()), "{name}: every answer and state met");
}

#[test]
fn duel() {
    sail("duel.json");
}
#[test]
fn galley() {
    sail("galley.json");
}
#[test]
fn board() {
    sail("board.json");
}
#[test]
fn still() {
    sail("still.json");
}
#[test]
fn flee() {
    sail("flee.json");
}
#[test]
fn prize() {
    sail("prize.json");
}
#[test]
fn cruise() {
    sail("cruise.json");
}
#[test]
fn aid() {
    sail("aid.json");
}
