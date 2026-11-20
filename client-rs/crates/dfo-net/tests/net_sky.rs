//! The world's sky held to the JS: `conformance/net.sky.mjs` ran the shared clock, the shared weather sim and the
//! sky's pick over a year of frames, a corrected clock and a walk past the Bay (fixtures/net/sky.json). NetWorld is fed
//! the same relay clocks, climates and wall instants and must show the same minute, season, weather and style.

use dfo_intent::WorldSource;
use dfo_net::intent::NetWorld;
use dfo_net::relay::Event;
use serde_json::Value;
use std::path::PathBuf;

#[test]
fn the_sky_reads_as_the_js_reads_it() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net/sky.json");
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs)", p.display()));
    let f: Value = serde_json::from_str(&text).expect("fixture is JSON");
    let scenarios = f["scenarios"].as_array().unwrap();
    assert_eq!(scenarios.len(), 4);
    for s in scenarios {
        let name = s["name"].as_str().unwrap();
        let mut w = NetWorld::new();
        // past the Bay: the place is keyed by its pixel alone, and nothing in the sky reads it
        w.set_world_place(-120, 1500, None, None);
        let want = s["out"].as_array().unwrap();
        let mut i = 0;
        for step in s["steps"].as_array().unwrap() {
            if let Some(o) = step.get("offset").and_then(Value::as_f64) {
                w.heard_relay(&Event::Clock(o));
                continue;
            }
            w.set_climate(step["climate"].as_u64().map(|c| c as u16));
            w.tick_sky(step["wall"].as_f64().unwrap());
            let v = w.view();
            let o = &want[i];
            let got = (u64::from(v.minute), u64::from(v.season), v.weather.as_str(), v.weather_style.map(u64::from));
            let exp = (
                o["minute"].as_u64().unwrap(),
                o["season"].as_u64().unwrap(),
                o["weather"].as_str().unwrap(),
                o["style"].as_u64(),
            );
            assert_eq!(got, exp, "{name} step {i}");
            assert_eq!(v.winter, Some(v.season == 3));
            i += 1;
        }
        assert_eq!(i, want.len(), "{name}: every record fed");
    }
}

#[test]
fn the_light_overworld_and_climate_are_what_the_client_holds() {
    let book = dfo_items::TemplateBook::embedded(false);
    let mut w = NetWorld::new();
    w.set_light(&book, Some(247.0));
    let torch = book.by_index(247.0).and_then(|t| t.capacity_or_target).unwrap();
    assert_eq!(w.view().torch, torch as f32);
    assert!(w.view().torch > 0.0, "a torch lights");
    w.set_light(&book, None);
    assert_eq!(w.view().torch, 0.0);
    w.set_light(&book, Some(1.5));
    assert_eq!(w.view().torch, 0.0, "a template that is not one is no light");
    w.set_overworld(true);
    w.set_climate(Some(226));
    assert!(w.view().overworld);
    assert_eq!(w.view().climate, Some(226));
}
