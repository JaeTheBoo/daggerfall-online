//! The live events' shows against the JS's (conformance/assets/events.mjs): every function of the New Era and the
//! Rocket swept over stage moments, seconds and ages, its numbers hashed to the bit. Skips without the fixture.

use dfo_scene::events::{newera as n, rocket as r, Weight};
use serde_json::{json, Value};
use std::path::PathBuf;

fn hashed(xs: &[f64]) -> Value {
    let mut h: u32 = 0x811c9dc5;
    for x in xs {
        for b in x.to_le_bytes() {
            h = (h ^ b as u32).wrapping_mul(0x01000193);
        }
    }
    json!({ "n": xs.len(), "h": format!("{h:08x}") })
}
fn b(x: bool) -> f64 {
    x as u8 as f64
}

const ATS: [f64; 5] = [0.0, 1700000000123.0, 1762345678901.0, -5000.0, 123456789.0];
const SECS: [f64; 28] = [
    f64::NAN,
    -3.0,
    0.0,
    2.5,
    6.0,
    7.9,
    12.0,
    17.99,
    18.0,
    19.5,
    21.0,
    27.0,
    30.0,
    44.0,
    48.0,
    52.0,
    55.0,
    59.0,
    61.5,
    62.0,
    70.0,
    78.0,
    80.3,
    85.0,
    96.0,
    101.0,
    106.0,
    130.0,
];
const AGES: [f64; 11] = [f64::NAN, -1.0, 0.0, 0.1, 0.25, 1.2, 2.0, 2.6, 4.0, 7.5, 15.0];

/// The fixture's scripted run of set / frame / tick: each frame's cue key (or null) and the weight after a tick.
fn weight_run(mut w: Weight, cue_of: impl Fn(f64) -> (usize, bool), keys: &[&str]) -> Value {
    let a = 1762345678901.0;
    let mut out = Vec::new();
    let mut step = |w: &mut Weight, shared_ms: f64| {
        let (index, done) = cue_of((shared_ms - w.at) / 1000.0);
        let cue = w.frame(index, done).map(|i| keys[i]);
        out.push(json!([cue, w.tick(0.5).to_string()]));
    };
    w.set(Some(a), true);
    for s in [0.0, 0.5, 1.0, 7.0, 7.2, 21.0, 30.0, 50.0, 80.0, 96.0, 110.0] {
        step(&mut w, a + s * 1000.0);
    }
    w.set(None, true);
    step(&mut w, a + 120000.0);
    step(&mut w, a + 121000.0);
    w.set(Some(a), false);
    step(&mut w, a + 5000.0);
    step(&mut w, a + 15000.0);
    json!(out)
}

#[test]
fn the_shows_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/events.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("events: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    let (ne, ro) = (&fx["newera"], &fx["rocket"]);

    let ph: Vec<n::Phase> = SECS.iter().map(|&s| n::new_era_phase(s)).collect();
    assert_eq!(json!(ph.iter().map(|p| p.phase).collect::<Vec<_>>()), ne["phaseNames"]);
    let flat: Vec<f64> = ph
        .iter()
        .flat_map(|p| {
            [p.t, p.index as f64, p.into, b(p.done), b(p.world), p.crack, p.screen_crack, p.peel, p.white, p.burn]
                .into_iter()
                .chain(p.caption)
        })
        .collect();
    assert_eq!(hashed(&flat), ne["phase"], "newEraPhase");
    assert_eq!(json!(SECS.map(n::new_era_cue)), ne["cues"]);
    assert_eq!(hashed(&ATS.map(n::new_era_bearing)), ne["bearing"], "newEraBearing");
    let mut flat = Vec::new();
    for a in ATS {
        for &s in &SECS[1..] {
            let p = n::new_era_plane(s, a);
            flat.push(b(p.on));
            for v in [p.pos, p.forward, p.up, p.left] {
                flat.extend(v);
            }
            flat.push(p.bank);
        }
    }
    assert_eq!(hashed(&flat), ne["plane"], "newEraPlane");
    let mut flat = Vec::new();
    for a in ATS {
        for d in n::new_era_drops(a) {
            flat.extend([d.index as f64, d.drop_at, d.land_at, d.boom_at]);
            flat.extend(d.from);
            flat.extend(d.to);
            flat.extend([d.dist, d.seed as f64]);
        }
    }
    assert_eq!(hashed(&flat), ne["drops"], "newEraDrops");
    let mut flat = Vec::new();
    for (s, e) in [([0.0, 400.0, 0.0], [100.0, 0.0, -300.0]), ([-50.0, 420.0, 900.0], [-2000.0, -5.0, 1200.0])] {
        for k in [-0.5, 0.0, 0.03, 0.5, 1.0, 2.0] {
            let [pos, dir] = n::new_era_bomb_at(s, e, k);
            flat.extend(pos);
            flat.extend(dir);
        }
    }
    assert_eq!(hashed(&flat), ne["bomb"], "newEraBombAt");
    let drops = n::new_era_drops(ATS[2]);
    let flat: Vec<f64> =
        AGES.map(n::new_era_flash_of).into_iter().chain(SECS.map(|s| n::new_era_flash(&drops, s))).collect();
    assert_eq!(hashed(&flat), ne["flash"], "newEraFlash");
    assert_eq!(hashed(&SECS.map(|s| n::new_era_shake(s, &drops))), ne["shake"], "newEraShake");
    let mut flat = Vec::new();
    for a in AGES {
        for seed in [0, 12345, 4000000000] {
            let c = n::new_era_cloud(a, seed);
            flat.push(c.len() as f64);
            for p in c {
                flat.extend(p.at);
                flat.extend([p.size, p.heat, p.alpha]);
            }
        }
    }
    assert_eq!(hashed(&flat), ne["cloud"], "newEraCloud");
    let flat: Vec<f64> = AGES.iter().flat_map(|&a| [100.0, 2500.0].map(|d| n::new_era_dome(a, d))).flatten().collect();
    assert_eq!(hashed(&flat), ne["dome"], "newEraDome");
    let mut flat = Vec::new();
    for a in ATS {
        let (from, offset) = n::new_era_sky_cracks(a);
        flat.extend(from.into_iter().flatten());
        flat.extend(offset);
    }
    assert_eq!(hashed(&flat), ne["skyCracks"], "newEraSkyCracks");
    let shards: Vec<Vec<n::Shard>> = [0.0, 1762345.0, -7.0].map(n::new_era_shards).into();
    let mut flat = Vec::new();
    for s in shards.iter().flatten() {
        flat.push(s.poly.len() as f64);
        flat.extend(s.poly.iter().flatten());
        flat.extend(s.centre);
        flat.push(s.start);
        flat.extend(s.way);
        flat.push(s.delay);
    }
    assert_eq!(hashed(&flat), ne["shards"], "newEraShards");
    let flat: Vec<f64> =
        shards[1].iter().flat_map(|s| [-0.2, 0.0, 0.3, 0.55, 1.0].map(|p| n::new_era_peel_of(s, p))).collect();
    assert_eq!(hashed(&flat), ne["peel"], "newEraPeelOf");
    let keys: Vec<&str> = n::NEWERA_CUES.iter().map(|c| c.0).collect();
    let cue_of = |s: f64| {
        let p = n::new_era_phase(s);
        (n::new_era_cue(p.t), p.done)
    };
    assert_eq!(weight_run(n::create_new_era(), cue_of, &keys), ne["weight"], "createNewEra");

    let rsecs = [
        f64::NAN,
        -1.0,
        0.0,
        3.0,
        6.0,
        7.5,
        59.9,
        60.0,
        63.0,
        70.0,
        72.0,
        73.0,
        100.0,
        117.0,
        120.0,
        124.99,
        125.0,
        131.0,
        250.5,
        1000.0,
    ];
    let rp: Vec<r::Phase> = rsecs.iter().map(|&s| r::rocket_phase(s)).collect();
    assert_eq!(json!(rp.iter().map(|p| p.phase).collect::<Vec<_>>()), ro["phaseNames"]);
    let flat: Vec<f64> = rp.iter().flat_map(|p| [p.cycle, p.t, p.index as f64, p.rise, p.jet, p.frenzy]).collect();
    assert_eq!(hashed(&flat), ro["phase"], "rocketPhase");
    assert_eq!(json!(rsecs.map(r::rocket_cue)), ro["cues"]);
    let flat: Vec<f64> = [f64::NAN, -1.0, 0.0, 0.4, 1.0, 2.0]
        .iter()
        .flat_map(|&j| [f64::NAN, 0.0, 0.5, 1.0].map(|f| r::rocket_jet_scale(j, f)))
        .collect();
    assert_eq!(hashed(&flat), ro["jetScale"], "rocketJetScale");
    let mut flat = Vec::new();
    for (x, z) in [(0.0, 0.0), (1234.5, -987.25), (-40000.1, 52011.7), (f64::NAN, 0.0)] {
        let m = r::rocket_mounds(x, z);
        flat.push(m.len() as f64);
        for q in m {
            flat.extend([q.x, q.z, q.seed as f64, q.r, q.h, q.jet_h, q.flight, q.pulse]);
        }
    }
    assert_eq!(hashed(&flat), ro["mounds"], "rocketMounds");
    let kind = |k: r::Kind| match k {
        r::Kind::Great => 0.0,
        r::Kind::Foal => 1.0,
        r::Kind::Herd => 2.0,
    };
    let mut flat = Vec::new();
    for a in ATS {
        for c in [0.0, 1.0, 7.0] {
            for f in r::rocket_flights(a, c) {
                flat.extend([kind(f.kind), f.start, f.s, f.bearing, f.sweep, f.elev, f.len, f.coat as f64]);
                flat.extend([f.seed as f64, f.farts.len() as f64]);
                flat.extend(&f.farts);
            }
        }
    }
    assert_eq!(hashed(&flat), ro["flights"], "rocketFlights");
    let flights = r::rocket_flights(ATS[2], 3.0);
    let flat: Vec<f64> = flights
        .iter()
        .flat_map(|f| [0.0, 0.25, 0.5, 1.0].map(|k| r::rocket_horse_at(f, k)))
        .flatten()
        .flatten()
        .collect();
    assert_eq!(hashed(&flat), ro["horseAt"], "rocketHorseAt");
    let mut flat = Vec::new();
    for t in [0.0, 14.0, 16.2, 25.0, 31.0, 40.0, 80.0, 100.0, 117.0] {
        let (horses, puffs) = r::rocket_sky(&flights, t, [10.0, 20.0, -30.0]);
        flat.extend([horses.len() as f64, puffs.len() as f64]);
        for h in horses {
            flat.extend(h.at);
            flat.extend(h.forward);
            flat.extend([h.len, h.coat as f64, h.gallop]);
        }
        for p in puffs {
            flat.extend(p.at);
            flat.extend([p.size, p.fade]);
        }
    }
    assert_eq!(hashed(&flat), ro["sky"], "rocketSky");
    let keys: Vec<&str> = r::ROCKET_CUES.iter().map(|c| c.0).collect();
    let cue_of = |s: f64| (r::rocket_cue(r::rocket_phase(s).t), false);
    assert_eq!(weight_run(r::create_rocket(), cue_of, &keys), ro["weight"], "createRocket");
}
