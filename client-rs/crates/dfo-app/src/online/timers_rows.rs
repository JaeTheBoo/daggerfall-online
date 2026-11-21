//! The event board's and the Timers window's answers the online client holds (src/scenes/world.js `timersSource`'s
//! parts): the Elite Breach's row (src/scenes/eliteGates/egClient.js `timers`), the star theatre the player stands in
//! (src/scenes/starfall/starfallHost.js `myLane`), and the gate's kill said on the board (world.js gateLink `onFell`).
//! The rows themselves are dfo-events' (`board::timers::event_timer_rows`); the source's shape is dfo-rulesx's.

use dfo_events::board::notices::Notice;
use dfo_events::board::timers::gate_event_id;
use dfo_events::gate::law::gate_boss_of;
use dfo_events::gate::omen::fell_line;
use dfo_events::starfall::law::site_event_lane_open;
use dfo_society::town_tables::theatre_of_region;
use serde_json::{json, Value};

fn num(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(f64::NAN)
}

/// egClient.js `timers()`: the call the company holds - its opening (`op`), a Rehearsal's (`rh`), the hall the company
/// stands in (`h`), the count's end (`until`: held, now plus what is left) and the breach's end - or None where no
/// call stands or `me` is not in its company. `eg` is egLink.js `state()`, `now` the relay's ms.
#[allow(clippy::neg_cmp_op_on_partial_ord)]
pub fn elite_timers(eg: &Value, me: Option<&str>, now: f64) -> Option<Value> {
    let c = eg.get("call").filter(|c| c.is_object())?;
    let me = me?;
    let mine = c.get("co").and_then(Value::as_array)?.iter().any(|r| r.get(0).and_then(Value::as_str) == Some(me));
    if !mine {
        return None;
    }
    let same = eg.get("b") == c.get("b");
    let h = num(eg.get("h"));
    let deep = same && h > 0.0;
    let (ca, cl) = (num(eg.get("ca")), num(eg.get("cl")));
    let until = deep.then_some(if ca > 0.0 { ca + cl } else { now + cl });
    let end = if same { eg.get("end").cloned().unwrap_or(Value::Null) } else { Value::Null };
    Some(json!({
        "op": c.get("op").cloned().unwrap_or(Value::Null),
        "rh": c.get("rh").cloned().unwrap_or(Value::Null),
        "h": if deep { h } else { 0.0 },
        "until": until,
        "end": end,
    }))
}

/// starfallHost.js `myLane()`: the star theatre of `region` (0..70), the Bay's (0) at sea, in Cyrodiil and anywhere
/// a theatre stands no coven night.
pub fn star_lane(region: Option<f64>) -> f64 {
    let t = region.map_or(-1.0, theatre_of_region);
    if t > 0.0 && site_event_lane_open(t) {
        t
    } else {
        0.0
    }
}

/// world.js gateLink `onFell(day, f)`: the kill said on the board's gate card, near the omen's site where it is of
/// that day (`site`: `{ day, near }`), else "in the wilds".
pub fn gate_fell_notice(day: i64, f: &Value, site: Option<&Value>, at: f64) -> Notice {
    let d = day as f64;
    let near = site
        .filter(|s| s.get("day").and_then(Value::as_f64) == Some(d))
        .and_then(|s| s.get("near"))
        .and_then(Value::as_str);
    let top: Vec<&str> =
        f.get("top").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
    let top = (!top.is_empty()).then_some(top.as_slice());
    Notice { kind: "gate".into(), text: fell_line(near, gate_boss_of(d).name, top), at, id: gate_event_id(d) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_elite_row_is_my_company_s_call_alone() {
        let eg = json!({ "b": 7, "h": 3, "ca": 1000.0, "cl": 500.0, "end": null,
            "call": { "b": 7, "op": 900.0, "rh": 0, "co": [["me", 1], ["them", 1]] } });
        let row = elite_timers(&eg, Some("me"), 5000.0).expect("my call");
        assert_eq!(row["h"], json!(3.0));
        assert_eq!(row["until"], json!(1500.0));
        assert_eq!(row["op"], json!(900.0));
        assert!(elite_timers(&eg, Some("stranger"), 5000.0).is_none());
        assert!(elite_timers(&eg, None, 5000.0).is_none());
        // the count not begun: now plus what is left; another breach's hall is no depth
        let eg2 = json!({ "b": 7, "h": 2, "cl": 500.0, "call": { "b": 7, "co": [["me"]] } });
        assert_eq!(elite_timers(&eg2, Some("me"), 5000.0).unwrap()["until"], json!(5500.0));
        let eg3 = json!({ "b": 8, "h": 2, "call": { "b": 7, "co": [["me"]] } });
        let r3 = elite_timers(&eg3, Some("me"), 5000.0).unwrap();
        assert_eq!((r3["h"].clone(), r3["until"].clone(), r3["end"].clone()), (json!(0.0), Value::Null, Value::Null));
    }

    #[test]
    fn the_star_lane_is_the_theatre_stood_in() {
        assert_eq!(star_lane(Some(17.0)), 0.0, "a Bay region");
        assert_eq!(star_lane(None), 0.0, "at sea");
        // TAMRIEL-WIDE: a region past the Bay stands its own theatre
        let past = (0..71).map(f64::from).find(|&r| star_lane(Some(r)) > 0.0).expect("a province's theatre");
        assert!(past >= 62.0, "past the Bay's regions");
    }

    #[test]
    fn a_gate_s_fall_is_said_on_its_card() {
        let f = json!({ "at": 10.0, "top": ["Hero", "Ally"], "n": 2 });
        let site = json!({ "day": 40.0, "near": "Daggerfall" });
        let n = gate_fell_notice(40, &f, Some(&site), 5.0);
        assert_eq!(n.kind, "gate");
        assert_eq!(n.id.as_deref(), Some("gate:40"));
        assert!(n.text.contains("near Daggerfall") && n.text.contains("Hero and Ally"), "{}", n.text);
        assert!(gate_fell_notice(41, &f, Some(&site), 5.0).text.contains("in the wilds"));
    }
}
