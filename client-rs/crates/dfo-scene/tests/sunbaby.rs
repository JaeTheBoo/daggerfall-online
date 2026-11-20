//! The sun baby's sky law (`dfo_scene::sunbaby`) against conformance/assets/sunbaby.mjs: phases, fireball slots,
//! falls, rain, the event's weight and lines, the sun's rise and the land's light.

mod sdcommon;

use dfo_scene::sunbaby::*;
use sdcommon::{f64s, fixture, same};
use serde_json::{json, Value};

const W: [f64; 9] = [-0.5, 0.0, 0.1, 0.25, 0.5, 0.77, 1.0, 1.5, f64::NAN];
const EVIL: [f64; 3] = [0.0, 0.3, 1.0];

fn ground(x: f64, z: f64) -> f64 {
    if x > 0.0 {
        3.0 + 0.01 * x - 0.02 * z
    } else {
        f64::NAN
    }
}

fn fall(b: &Fireball) -> Value {
    json!(f64s(&[b.from.as_slice(), b.to.as_slice()].concat()))
}

#[test]
fn sunbaby_matches_js() {
    let Some(want) = fixture("sunbaby") else { return };
    let mut phases: Vec<Value> = Vec::new();
    let mut t = -3.0;
    while t < 340.0 {
        let p = sunbaby_phase(t);
        phases.push(json!([p.index, p.face.key(), p.evil, p.todd, p.fire]));
        t += 0.37;
    }
    phases.push(json!(["nan", sunbaby_phase(f64::NAN).face.key()]));
    let fire = |a: f64, b: f64| -> Value {
        sunbaby_fireballs(a, b)
            .iter()
            .map(|s| json!([s.seed, f64s(&[s.at_ms, s.bearing, s.distance, s.az, s.elev])]))
            .collect()
    };
    let windows: Vec<Value> = [
        (0.0, 2000.0),
        (1763600000000.0, 1763600005000.0),
        (-3000.0, -1000.0),
        (5000.0, 5000.0),
        (12345.5, 12999.25),
        (1e15, 1e15 + 3000.0),
    ]
    .iter()
    .map(|&(a, b)| fire(a, b))
    .collect();
    let falls: Vec<Value> = sunbaby_fireballs(1763600000000.0, 1763600009000.0)
        .iter()
        .flat_map(|s| {
            [
                fall(&sunbaby_fireball(s, [10.0, 2.0, -4.0], None)),
                fall(&sunbaby_fireball(s, [10.0, 2.0, -4.0], Some(&ground))),
            ]
        })
        .collect();
    let mut rain = SunbabyRain::default();
    let drops: Vec<Value> = [
        (1000.0, true),
        (3000.0, true),
        (3000.0, true),
        (6000.0, false),
        (7500.0, true),
        (2000.0, true),
        (4500.0, true),
    ]
    .iter()
    .map(|&(ms, f)| {
        let n: Vec<f64> = rain
            .tick(ms, [0.0, 1.0, 0.0], f, None)
            .iter()
            .flat_map(|b| [b.from.as_slice(), b.to.as_slice(), &[b.seed as f64]].concat())
            .collect();
        json!(f64s(&n))
    })
    .collect();
    let mut sb = Sunbaby::new();
    let mut script: Vec<Value> = Vec::new();
    let mut step = |word: Option<Option<(&str, f64)>>, live: bool, ms: f64, dt: f64| {
        if let Some(w) = word {
            sb.set(w, live);
        }
        let (p, line) = sb.frame(ms);
        let wt = sb.tick(dt);
        script.push(json!([p.face.key(), line, wt, sb.on()]));
    };
    step(Some(None), false, 0.0, 1.0);
    step(Some(Some(("sunbaby", 1000.0))), true, 2000.0, 1.0);
    step(None, false, 30000.0, 2.5);
    step(None, false, 61500.0, 3.0);
    step(None, false, 62500.0, 3.0);
    step(None, false, 107000.0, 0.5);
    step(Some(Some(("dread", 5.0))), true, 108000.0, 2.0);
    step(None, false, 140000.0, 20.0);
    step(Some(Some(("sunbaby", 0.0))), false, 200000.0, -1.0);
    step(None, false, 200100.0, f64::NAN);
    let sun: Vec<f64> = W.iter().flat_map(|&w| sunbaby_sun_dir(w)).collect();
    let rgb = [0.3, 0.95, 0.5];
    let light: Vec<Value> = W
        .iter()
        .flat_map(|&w| {
            EVIL.iter().map(move |&e| {
                let ws = sunbaby_water_sky(Some(WaterSky { zenith: [0.1, 0.2, 0.3], horizon: [0.6, 0.5, 0.4] }), w, e)
                    .unwrap();
                json!([
                    f64s(&sunbaby_haze(rgb, w, e)),
                    f64s(&sunbaby_light(rgb, w, e).map(f64::from)),
                    f64s(&sunbaby_key(rgb, w, e).map(f64::from)),
                    f64s(&[ws.zenith, ws.horizon].concat()),
                ])
            })
        })
        .collect();
    let got = json!({
        "cycle": SUNBABY_CYCLE_S, "phases": phases, "windows": windows, "falls": falls, "drops": drops,
        "script": script, "sun": f64s(&sun), "light": light,
    });
    same("sunbaby", &got, &want);
}

#[test]
fn the_cycle_is_its_phases() {
    assert_eq!(SUNBABY_PHASES.iter().map(|p| p.1).sum::<f64>(), SUNBABY_CYCLE_S);
}
