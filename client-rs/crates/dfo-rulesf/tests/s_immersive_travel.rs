//! src/systems/immersiveTravel.js against the JS: conformance/fixtures/rulesf/s_immersive_travel.json.

mod common;

use dfo_rulesf::systems::immersive_travel::{self as it, Dest, Here, ItPopUp, ItSettings, PopUp, Press, World};
use serde_json::{json, Map, Value};

/// The stub region both sides share: 128 + (7x + 13y) mod 40.
fn politic_at(x: f64, y: f64) -> f64 {
    128.0 + ((7.0 * x + 13.0 * y) % 40.0 + 40.0) % 40.0
}

fn opt(v: &Value) -> Option<f64> {
    v.as_f64()
}

fn settings_json(s: &ItSettings) -> Value {
    let a = &s.allowed;
    json!({
        "enabled": s.enabled, "disableNormalTravel": s.disable_normal_travel, "dailyCarriageFee": s.daily_carriage_fee,
        "clearerMapDots": s.clearer_map_dots, "drawRoads": s.draw_roads, "drawTracks": s.draw_tracks,
        "regionLockedCarriages": s.region_locked_carriages,
        "disableShipTravelOutsideDocks": s.disable_ship_travel_outside_docks, "dailyShipCost": s.daily_ship_cost,
        "dailyCaptainFee": s.daily_captain_fee, "limitedRangeInSmallDocks": s.limited_range_in_small_docks,
        "showLargerDocks": s.show_larger_docks, "showOnlyDocks": s.show_only_docks, "basicRoads": s.basic_roads,
        "allowed": { "cities": a.cities, "covens": a.covens, "dungeons": a.dungeons, "graveyards": a.graveyards,
            "farms": a.farms, "hamlets": a.hamlets, "homes": a.homes, "temples": a.temples, "taverns": a.taverns,
            "villages": a.villages },
    })
}

fn popup_json(p: &PopUp) -> Value {
    json!({ "speedCautious": p.speed_cautious, "travelShip": p.travel_ship, "sleepModeInn": p.sleep_mode_inn })
}

fn cost_json(c: it::TripCost) -> Value {
    json!({ "piecesCost": c.pieces_cost, "totalCost": c.total_cost })
}

fn kind_of(k: &str) -> ItPopUp {
    match k {
        "seafarer" => ItPopUp::Seafarer,
        "player" => ItPopUp::Player,
        _ => ItPopUp::Carriage,
    }
}

fn press_of(p: &str, o: &Value) -> Press {
    let b = |k: &str| o[k] == json!(true);
    match p {
        "transportClick" => Press::TransportClick { ship: b("ship") },
        "transportToggle" => Press::TransportToggle,
        "sleepClick" => Press::SleepClick { inn: b("inn") },
        "sleepToggle" => Press::SleepToggle { camp_out_button: b("campOutButton") },
        _ => Press::Speed,
    }
}

fn case(a: &[Value]) -> Value {
    let store: Map<String, Value> = a[0].as_object().unwrap().clone();
    let get = |vendor: &str, k: &str| {
        if vendor == "roads-hazelnut" {
            store["roads"].clone()
        } else {
            store.get(k).cloned().unwrap_or(Value::Null)
        }
    };
    let st = it::read_settings(&get);
    let h = &a[1];
    let here = Here {
        x: common::f(&h["x"]),
        y: common::f(&h["y"]),
        map_id: opt(&h["mapId"]),
        location_type: opt(&h["locationType"]),
        region_index: opt(&h["regionIndex"]),
    };
    let s = &a[2];
    let dest = Dest {
        location_type: opt(&s["locationType"]),
        map_id: common::f(&s["mapID"]),
        region_index: opt(&s["regionIndex"]),
        capital: s["capital"].as_bool(),
    };
    let cap_here = a[3] == json!(true);
    let capital_on_pixel = |_: f64, _: f64| cap_here;
    let world = World { politic_at: &politic_at, capital_on_pixel: &capital_on_pixel };
    let kind = kind_of(a[4].as_str().unwrap());
    let popup = it::it_pop_up_defaults(kind, Some(&st));
    let mut ps = popup;
    let toggles: Vec<Value> = a[5]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            let r = it::it_toggle_press(kind, &mut ps, Some(&st), press_of(t[0].as_str().unwrap(), &t[1]));
            json!([t[0], t[1], r, popup_json(&ps)])
        })
        .collect();
    assert_eq!(toggles, a[5].as_array().unwrap().clone(), "toggles");
    let (minutes, ocean) = (common::f(&a[6]), common::f(&a[7]));
    let fare = &a[8];
    let b = |k: &str| fare[k] == json!(true);
    let f = it::Fare {
        sleep_mode_inn: b("sleepModeInn"),
        has_ship: b("hasShip"),
        travel_ship: b("travelShip"),
        free_tavern_rooms: b("freeTavernRooms"),
    };
    let start = (common::f(&a[9]["x"]), common::f(&a[9]["y"]));
    let end = (common::f(&a[10]["x"]), common::f(&a[10]["y"]));
    let sea = |c: bool| {
        let (m, o) = it::seafarer_travel_time(start, end, c);
        json!({ "minutes": m, "oceanPixels": o })
    };
    let trip =
        it::it_trip(kind, Some(&st), start, end, popup, f.has_ship, f.free_tavern_rooms, &|| (minutes, ocean), &|m| {
            dfo_js::round(m * 0.9)
        });
    let id = common::f(&s["mapID"]);
    json!({
        "settings": settings_json(&st),
        "valid": it::is_destination_valid(dest.location_type, &st.allowed),
        "border": it::bordering_region_index(here.x, here.y, &politic_at),
        "isCapital": [it::is_capital(dest.map_id), it::is_capital(here.map_id.unwrap_or(0.0))],
        "refusal": it::it_map_refusal(kind, &st, &here, &dest, &world),
        "large": [it::carriage_location_large(dest.location_type, Some(&st)),
            it::seafarer_location_large(id, dest.location_type, Some(&st))],
        "docks": [it::has_dock(id), it::near_dock(id), it::is_player_in_town_for_ships(&here)],
        "discovered": [it::seafarer_discovered(id, true, Some(&st)), it::seafarer_discovered(id, false, Some(&st))],
        "paths": it::it_map_paths(Some(&st)),
        "popup": popup_json(&popup),
        "player": it::player_pop_up_refusal(Some(&st), dest.location_type),
        "carriageCost": cost_json(it::carriage_trip_cost(minutes, ocean, f, Some(&st))),
        "seaTime": [sea(false), sea(true)],
        "seaCost": cost_json(it::seafarer_trip_cost(minutes, f.has_ship, Some(&st))),
        "trip": { "minutes": trip.minutes, "oceanPixels": trip.ocean_pixels, "piecesCost": trip.cost.pieces_cost,
            "totalCost": trip.cost.total_cost },
    })
}

#[test]
fn immersive_travel_matches_js() {
    common::check("s_immersive_travel.json", 400, |name, a| match name {
        "consts" => {
            let f = |x: &it::ItFaction| {
                json!({ "id": x.id, "parent": x.parent, "type": x.kind, "name": x.name, "summon": x.summon,
                    "region": x.region, "power": x.power, "face": x.face, "race": x.race, "sgroup": x.sgroup,
                    "ggroup": x.ggroup })
            };
            let text: Map<String, Value> = it::IT_TEXT.iter().map(|(k, v)| (k.to_string(), json!(v))).collect();
            json!([
                it::IT_FACTIONS.iter().map(f).collect::<Vec<_>>(),
                it::IT_SERVICE_LABEL,
                text,
                it::CARRIAGE_DRIVERS_FACTION_ID,
                it::SAILORS_FACTION_ID
            ])
        }
        "case" => case(a),
        "nulls" => json!([
            it::carriage_location_large(Some(1.0), None),
            it::carriage_location_large(Some(4.0), None),
            it::it_map_paths(None),
            it::player_pop_up_refusal(None, Some(1.0)),
            cost_json(it::carriage_trip_cost(100.0, 0.0, it::Fare::default(), None)),
            cost_json(it::seafarer_trip_cost(100.0, false, None)),
        ]),
        _ => panic!("unknown case {name}"),
    });
}

/// Past the Bay a capital is no row of the table: the host's reader says one stands on the pixel, and a capital-bound
/// trip from it goes; from a plain pixel past the Bay the lock refuses.
#[test]
fn a_capital_past_the_bay_drives_to_a_capital() {
    let st = ItSettings {
        region_locked_carriages: true,
        allowed: it::Allowed { cities: true, ..Default::default() },
        ..Default::default()
    };
    let here = Here { x: 1400.0, y: 300.0, map_id: Some(12345.0), ..Default::default() };
    let dest = Dest { location_type: Some(0.0), map_id: 0.0, region_index: Some(99.0), capital: Some(true) };
    let yes = |x: f64, y: f64| x == 1400.0 && y == 300.0;
    let no = |_: f64, _: f64| false;
    fn w(c: &dyn Fn(f64, f64) -> bool) -> World<'_> {
        World { politic_at: &politic_at, capital_on_pixel: c }
    }
    assert_eq!(it::carriage_refusal(&st, &here, &dest, &w(&yes)), None);
    assert_eq!(it::carriage_refusal(&st, &here, &dest, &w(&no)), Some("regionLocked"));
    let to_town = Dest { capital: Some(false), ..dest };
    assert_eq!(it::carriage_refusal(&st, &here, &to_town, &w(&yes)), Some("capitalOnly"));
}
