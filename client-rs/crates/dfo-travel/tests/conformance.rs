//! Holds every rule to the JS: each case in conformance/fixtures/travel/cases.json is `[name, args, answer]`, written by
//! conformance/travel.fixture.mjs from the real modules. Numbers must match exactly.

use std::path::PathBuf;

use serde_json::{json, Value};

use dfo_travel::clock::{self, GameDate, SkyLaw};
use dfo_travel::foraging;
use dfo_travel::held::{self, Held};
use dfo_travel::rest::{self, RapidHealing};
use dfo_travel::survival::{self as sv, CarriedItem, Survival, SurvivalRules};
use dfo_travel::travel::{self, FareOptions, Immersive, JourneyPick, PaceDial, Pixel, TravelPace, TripOptions};
use dfo_travel::wagon::{self as wg, WagonUpkeepRules};
use dfo_travel::weather;
use dfo_travel::world::{self, WorldPlaces};

fn cases() -> Vec<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/travel/cases.json");
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs)", p.display()));
    serde_json::from_str::<Value>(&text).unwrap().as_array().unwrap().clone()
}

/// A number as the fixture wrote it: `"nan"` stands for NaN, anything else as `Number()` reads it.
fn f(v: &Value) -> f64 {
    if v.as_str() == Some("nan") {
        f64::NAN
    } else {
        sv::number_of(v)
    }
}
fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}
fn opt_bool(o: &Value, k: &str) -> bool {
    o.get(k).is_some_and(b)
}
fn date(v: &Value) -> GameDate {
    GameDate {
        year: f(&v["year"]),
        month: f(&v["month"]),
        day: f(&v["day"]),
        hour: f(&v["hour"]),
        minute: f(&v["minute"]),
        second: f(&v["second"]),
    }
}
fn date_json(d: &GameDate) -> Value {
    json!({"year": d.year, "month": d.month, "day": d.day, "hour": d.hour, "minute": d.minute, "second": d.second})
}
fn opt(v: Option<f64>) -> Value {
    v.map_or(Value::Null, Value::from)
}
fn heldv(v: &Value) -> Held {
    serde_json::from_value(v.clone()).unwrap()
}
fn to(v: impl serde::Serialize) -> Value {
    serde_json::to_value(v).unwrap()
}
fn item(v: &Value) -> CarriedItem {
    serde_json::from_value(v.clone()).unwrap()
}
fn items(v: &Value) -> Vec<CarriedItem> {
    serde_json::from_value(v.clone()).unwrap()
}
fn rules(name: &Value) -> SurvivalRules {
    sv::rules_for_tier(name.as_str().unwrap()).unwrap()
}
fn wagon_rules(name: &Value) -> WagonUpkeepRules {
    if name.as_str() == Some("boons") {
        wg::WAGON_UPKEEP_BOONS
    } else {
        wg::WAGON_UPKEEP_HARD
    }
}
fn px(v: &Value) -> Pixel {
    Pixel { x: v["x"].as_i64().unwrap(), y: v["y"].as_i64().unwrap() }
}
fn place_list(v: Vec<world::Place>) -> Value {
    to(v)
}
fn rest_kind(v: &Value) -> rest::RestKind {
    match v.as_str() {
        Some("bed") => rest::RestKind::Bed,
        Some("camp") => rest::RestKind::Camp,
        _ => rest::RestKind::Rough,
    }
}
fn rest_kind_name(k: rest::RestKind) -> &'static str {
    match k {
        rest::RestKind::Bed => "bed",
        rest::RestKind::Camp => "camp",
        rest::RestKind::Rough => "rough",
    }
}
fn rules_opt(name: &Value) -> Option<SurvivalRules> {
    name.as_str().and_then(sv::rules_for_tier)
}
/// `restCost`'s rules: none reads Hard's.
fn rules_or_hard(name: &Value) -> SurvivalRules {
    rules_opt(name).unwrap_or(sv::HARD_RULES)
}
fn vitals(v: &Value) -> rest::Vitals {
    rest::Vitals {
        health: v.get("health").and_then(Value::as_f64),
        fatigue: v.get("fatigue").and_then(Value::as_f64),
        magicka: v.get("magicka").and_then(Value::as_f64),
        max_health: v.get("maxHealth").and_then(Value::as_f64).unwrap_or(0.0),
        max_fatigue: v.get("maxFatigue").and_then(Value::as_f64).unwrap_or(0.0),
        max_magicka: v.get("maxMagicka").and_then(Value::as_f64),
    }
}
/// The entity the JS wrote back: the input with the vitals the rule set.
fn vitals_json(input: &Value, v: &rest::Vitals) -> Value {
    let mut o = input.clone();
    for (k, x) in [("health", v.health), ("fatigue", v.fatigue), ("magicka", v.magicka)] {
        if let Some(x) = x {
            o[k] = json!(x);
        }
    }
    o
}
/// The made-up ground the fixture's journeys cross.
fn climate_at(x: i64, y: i64) -> i64 {
    223 + (x * 7 + y * 13).abs() % 10
}

/// The JS's answer for one case, from the Rust port.
fn run(name: &str, a: &[Value], recs: &[Survival]) -> Value {
    match name {
        // ---- the clock ----
        "dateFromClassicMinutes" => date_json(&clock::date_from_classic_minutes(f(&a[0]))),
        "dateToClassicMinutes" => json!(clock::date_to_classic_minutes(&date(&a[0]))),
        "dayOfYearFromMinutes" => json!(clock::day_of_year_from_minutes(f(&a[0]))),
        "lunarPhasesFromMinutes" => {
            let (m, s) = clock::lunar_phases_from_minutes(f(&a[0]));
            json!({"masser": m as i32, "secunda": s as i32})
        }
        "lunarPhaseFractionsFromMinutes" => {
            let (m, s) = clock::lunar_phase_fractions_from_minutes(f(&a[0]));
            json!({"masser": m, "secunda": s})
        }
        "isDayFromMinutes" => json!(clock::is_day_from_minutes(f(&a[0]))),
        "isFullMoonFromMinutes" => json!(clock::is_full_moon_from_minutes(f(&a[0]))),
        "nightDateMinutes" => opt(clock::night_date_minutes(f(&a[0]))),
        "isFullMoonNightFromMinutes" => json!(clock::is_full_moon_night_from_minutes(f(&a[0]))),
        "dateString" => json!(clock::date_string(&date(&a[0]))),
        "dateTimeString" => json!(clock::date_time_string(&date(&a[0]))),
        "midDateTimeString" => json!(clock::mid_date_time_string(&date(&a[0]))),
        "seasonValue" => json!(clock::season_value(&date(&a[0])) as i32),
        "seasonName" => json!(clock::season_name(&date(&a[0]))),
        "birthSignName" => json!(clock::birth_sign_name(&date(&a[0]))),
        "minuteOfDay" => json!(clock::minute_of_day(&date(&a[0]))),
        "classicGameStartDate" => date_json(&clock::classic_game_start_date()),
        "dateFromSeconds" => date_json(&clock::date_from_seconds(f(&a[0]))),
        "turnedDayOf" => json!(clock::turned_day_of(f(&a[0]), f(&a[1]))),
        "dayTurnMs" => json!(clock::day_turn_ms(f(&a[0]))),
        "setTimeScale" => json!(clock::clamp_time_scale(f(&a[0]))),
        "sharedClassicMinutes" => json!(clock::shared_classic_minutes(f(&a[0]))),
        "skyClassicMinutes" => json!(SkyLaw::default().minutes_at(f(&a[0]))),
        "skyMinutesPerMsAt" => json!(SkyLaw::default().rate_at(f(&a[0]))),
        "wallMsForClassicMinutes" => json!(clock::wall_ms_for_classic_minutes(f(&a[0]))),
        "wallMsForSkyMinutes" => json!(SkyLaw::default().wall_ms_at(f(&a[0]))),
        "skyOfEventLaw" => json!(clock::sky_of_event(&SkyLaw::default(), f(&a[0]))),
        "eventOfSkyLaw" => json!(clock::event_of_sky(&SkyLaw::default(), f(&a[0]))),

        // ---- the held clock ----
        "heldOf" => held::held_of(&a[0]).map_or(Value::Null, to),
        "heldTicked" => to(held::held_ticked(&heldv(&a[0]), f(&a[1]))),
        "nightHeldOpen" => json!(held::night_held_open(&heldv(&a[0]))),
        "heldNight" => to(held::held_night(&heldv(&a[0]))),
        "heldTrained" => to(held::held_trained(&heldv(&a[0]))),
        "loiterHeldOpen" => json!(held::loiter_held_open(&heldv(&a[0]), f(&a[1]))),
        "heldLoitered" => to(held::held_loitered(&heldv(&a[0]), f(&a[1]))),
        "heldJourneyed" => to(held::held_journeyed(&heldv(&a[0]), f(&a[1]))),
        "heldJourneyKept" => {
            let g = &a[2];
            let (c, p) = (g.get("c").map_or(0.0, f), g.get("p").map_or(0.0, f));
            to(held::held_journey_kept(
                &heldv(&a[0]),
                a[1].as_str().unwrap(),
                c,
                p,
                f(&a[3]),
                a[4].as_str().unwrap(),
                f(&a[5]),
            ))
        }
        "heldJourneyBack" => to(held::held_journey_back(&heldv(&a[0]))),
        "heldGateOpen" => json!(held::held_gate_open(&heldv(&a[0]), a[1].as_str().unwrap())),
        "heldActed" => to(held::held_acted(&heldv(&a[0]), a[1].as_str().unwrap())),
        "heldWaits" => {
            let w = held::held_waits(&heldv(&a[0]));
            json!({"night": w.night, "raise": w.raise, "train": w.train})
        }
        "loiterFrameOk" => json!(held::loiter_frame_ok(&a[0])),

        // ---- the world ----
        "inWorldGrid" => json!(world::in_world_grid(f(&a[0]), f(&a[1]))),
        "worldPixelOk" => json!(world::world_pixel_ok(f(&a[0]))),
        "inBay" => json!(world::in_bay(f(&a[0]), f(&a[1]))),
        "worldPixelKey" => json!(world::world_pixel_key(a[0].as_i64().unwrap(), a[1].as_i64().unwrap())),
        "worldPixelOfKey" => {
            let (x, y) = world::world_pixel_of_key(a[0].as_i64().unwrap());
            json!([x, y])
        }
        "districtOf" => {
            let (x, y) = world::district_of(a[0].as_i64().unwrap(), a[1].as_i64().unwrap());
            json!([x, y])
        }
        "worldRoom" => json!(world::world_room(f(&a[0]), f(&a[1]))),
        "areaOfDistrict" => {
            json!(world::area_of_district(a[0].as_i64().unwrap(), a[1].as_i64().unwrap(), a[2].as_i64().unwrap()))
        }
        "theatreOfArea" => json!(world::theatre_of_area(f(&a[0]))),
        "districtOfArea" => world::district_of_area(f(&a[0])).map_or(Value::Null, |(x, y)| json!([x, y])),
        "isBayArea" => json!(world::is_bay_area(f(&a[0]))),
        "regionOfTheatre" => json!(world::region_of_theatre(a[0].as_i64().unwrap())),
        "places" => {
            // No row past the Bay lacks its area here, so the theatre lookup is never read.
            let mut w = WorldPlaces::new(|_, _| -1);
            w.register("bay", a[0]["bay"].as_array().unwrap());
            w.register("far", a[0]["far"].as_array().unwrap());
            let ats: Vec<Value> = [(10, 20), (11, 20), (2500, -1200), (2501, -1200), (0, 0)]
                .iter()
                .map(|&(x, y)| w.at(x, y).map_or(Value::Null, to))
                .collect();
            let ids: Vec<Value> = [101.0, 102.0, 103.0, 4000000001.0, 9.0]
                .iter()
                .map(|&id| w.by_map_id(id).map_or(Value::Null, to))
                .collect();
            let ids_of = |v: Vec<world::Place>| v.iter().map(|p| p.map_id).collect::<Vec<_>>();
            json!({
                "all": place_list(w.all()),
                "at": ats,
                "byMapId": ids,
                "areas": w.areas(),
                "theatres": w.theatres(),
                "inTheatre0": ids_of(w.in_theatre(0)),
                "inTheatre3": ids_of(w.in_theatre(3)),
                "near": ids_of(w.near(10, 20, 1)),
                "shadowed": w.shadowed(),
            })
        }
        "pixelPlaces" => {
            let mut w = WorldPlaces::new(|_, _| -1);
            w.register("listed", a[0]["listed"].as_array().unwrap());
            w.register_pixels(
                "made",
                Box::new(|x, y| {
                    if (x + y).rem_euclid(40) != 0 {
                        return None;
                    }
                    let mut row = json!({"px": x, "py": y, "mapId": 7_000_000 + (x + 8192) * 16384 + (y + 8192), "name": format!("Hamlet {x},{y}"), "type": 4});
                    if !world::in_bay(x as f64, y as f64) {
                        let (cx, cy) = world::district_of(x, y);
                        row["area"] = json!(world::area_of_district(3, cx, cy));
                    }
                    Some(row)
                }),
                Some(Box::new(|id| {
                    let n = i64::from(id) - 7_000_000;
                    (n >= 0).then(|| (n / 16384 - 8192, n % 16384 - 8192))
                })),
            );
            let area = a[1].as_i64().unwrap();
            let ats: Vec<Value> = a[2]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| w.at(p[0].as_i64().unwrap(), p[1].as_i64().unwrap()).map_or(Value::Null, to))
                .collect();
            let ids: Vec<Value> =
                a[3].as_array().unwrap().iter().map(|id| w.by_map_id(f(id)).map_or(Value::Null, to)).collect();
            let in_area: Vec<u32> = w.in_area(area).iter().map(|p| p.map_id).collect();
            json!({"at": ats, "byMapId": ids, "inArea": in_area})
        }

        // ---- travel ----
        "walkTravelPath" => to(travel::walk_travel_path(px(&a[0]), px(&a[1]))),
        "travelPixelMinutes" => {
            let o = &a[2];
            json!(travel::travel_pixel_minutes(
                a[0].as_i64().unwrap(),
                a[1].as_i64().unwrap(),
                opt_bool(o, "travelShip"),
                opt_bool(o, "sleepModeInn"),
                opt_bool(o, "flying")
            ))
        }
        "calculateTravelTime" => {
            let o = &a[2];
            let opts = TripOptions {
                speed_cautious: opt_bool(o, "speedCautious"),
                sleep_mode_inn: opt_bool(o, "sleepModeInn"),
                travel_ship: opt_bool(o, "travelShip"),
                has_horse: opt_bool(o, "hasHorse"),
                has_cart: opt_bool(o, "hasCart"),
                has_dragon: opt_bool(o, "hasDragon"),
            };
            let t = travel::calculate_travel_time(px(&a[0]), px(&a[1]), &opts, f(&o["seaMult"]), climate_at);
            json!({"minutes": t.minutes, "oceanPixels": t.ocean_pixels})
        }
        "calculateTripCost" => {
            let o = &a[2];
            let opts = FareOptions {
                sleep_mode_inn: opt_bool(o, "sleepModeInn"),
                has_ship: opt_bool(o, "hasShip"),
                travel_ship: opt_bool(o, "travelShip"),
                free_tavern_rooms: opt_bool(o, "freeTavernRooms"),
                has_dragon: opt_bool(o, "hasDragon"),
            };
            let c = travel::calculate_trip_cost(f(&a[0]), f(&a[1]), &opts);
            json!({"piecesCost": c.pieces_cost, "totalCost": c.total_cost})
        }
        "arrivalClampMinutes" => {
            json!(travel::arrival_clamp_minutes(
                f(&a[0]),
                opt_bool(&a[1], "speedCautious"),
                opt_bool(&a[1], "sunAverse")
            ))
        }
        "travelDays" => json!(travel::travel_days(f(&a[0]))),
        "clampPace" => json!(travel::clamp_pace(f(&a[0]), b(&a[1]))),
        "paceScript" => {
            let mut p = TravelPace::default();
            let mut steps = Vec::new();
            for s in a[0].as_array().unwrap() {
                let s = s.as_array().unwrap();
                let dial = |v: &Value| PaceDial::of(v.as_str().unwrap_or(""));
                let r: Value = match s[0].as_str().unwrap() {
                    "ground" => {
                        p.set_ground(b(&s[1]));
                        Value::Null
                    }
                    "set" => dial(&s[1]).map_or(Value::Null, |d| json!(p.set(d, f(&s[2])))),
                    "step" => dial(&s[1]).map_or(Value::Null, |d| json!(p.step(d, f(&s[2])))),
                    "now" => json!(p.now(dial(&s[1]).unwrap())),
                    "rate" => json!(p.rate_on(b(&s[1]))),
                    "rise" => json!(p.can_rise(dial(&s[1]).unwrap())),
                    "zone" => {
                        p.set_zone_cap(
                            s[1].as_object().map(|c| (sv::number_of(&c["road"]), sv::number_of(&c["open"]))),
                        );
                        Value::Null
                    }
                    other => panic!("pace step {other}"),
                };
                steps.push(json!([r, {"speed": p.speed, "foe": p.foe}]));
            }
            Value::Array(steps)
        }
        "journeyArgs" => {
            let o = &a[3];
            let pick = JourneyPick {
                to: px(&a[1]),
                beside: b(&a[2]),
                speed_cautious: opt_bool(o, "speedCautious"),
                sleep_mode_inn: opt_bool(o, "sleepModeInn"),
                travel_ship: opt_bool(o, "travelShip"),
                immersive: match o.get("immersive").and_then(Value::as_str) {
                    Some("seafarer") => Some(Immersive::Seafarer),
                    Some("carriage") => Some(Immersive::Carriage),
                    _ => None,
                },
            };
            travel::journey_args(&pick, Pixel { x: 100, y: 100 }, b(&a[4]), a[5].as_u64().unwrap() as usize).to_json()
        }
        "journeyAskOk" => json!(travel::journey_ask_ok(&a[0])),
        "journeyPaidText" => json!(travel::journey_paid_text(f(&a[0]))),
        "journeyBackText" => json!(travel::JOURNEY_BACK_TEXT),

        // ---- survival ----
        "hungerStage" => json!(sv::hunger_stage(f(&a[0]))),
        "starvingDays" => json!(sv::starving_days(f(&a[0]))),
        "thirstStage" => json!(sv::thirst_stage(f(&a[0]))),
        "sleepStage" => json!(sv::sleep_stage(f(&a[0]))),
        "wetStage" => json!(sv::wet_stage(f(&a[0]))),
        "temperatureWord" => json!(sv::temperature_word(f(&a[0]))),
        "tempStage" => json!(sv::temp_stage(f(&a[0]))),
        "rotWeight" => json!(sv::rot_weight(f(&a[0]))),
        "survivalRecords" => to(recs),
        "dishFoodRows" => a.first().cloned().unwrap_or(Value::Null),
        "survivalOf" => to(sv::survival_of(&a[0], f(&a[1]))),
        "hungerMinutes" | "awakeHours" | "heartyMealLeft" | "wakingHeld" | "heartyMeal" | "landWakingDebt"
        | "survivalBoons" | "survivalStatMods" | "paySleep" | "pauseSurvival" | "alignSurvival" | "savedNotes" => {
            let mut s = recs[a[0].as_u64().unwrap() as usize].clone();
            match name {
                "savedNotes" => to(sv::saved_notes(&s)),
                _ => {
                    let now = f(&a[1]);
                    match name {
                        "hungerMinutes" => json!(sv::hunger_minutes(&s, now)),
                        "awakeHours" => json!(sv::awake_hours(&s, now)),
                        "heartyMealLeft" => json!(sv::hearty_meal_left(&s, now)),
                        "wakingHeld" => json!(sv::waking_held(&s, now)),
                        "heartyMeal" => {
                            sv::hearty_meal(&mut s, now);
                            to(&s)
                        }
                        "landWakingDebt" => {
                            let r = sv::land_waking_debt(&mut s, now);
                            json!([r, to(&s)])
                        }
                        "survivalBoons" => {
                            json!(sv::survival_boons(&s, now, opt_bool(&a[2], "vampire"), opt_bool(&a[2], "hearth")))
                        }
                        "survivalStatMods" => {
                            let (t, now, fl) = (&a[1], f(&a[2]), &a[4]);
                            let c = sv::StatModContext {
                                temp_abs: t.get("abs").map(f),
                                endurance: fl.get("endurance").map_or(50.0, f),
                                vampire: opt_bool(fl, "vampire"),
                                beast: opt_bool(fl, "beast"),
                            };
                            to(sv::survival_stat_mods(&s, now, &c, &rules(&a[3])))
                        }
                        "paySleep" => {
                            let sl =
                                if a[1].as_str() == Some("rough") { sv::Sleeping::Rough } else { sv::Sleeping::Bed };
                            sv::pay_sleep(&mut s, sl, f(&a[2]), f(&a[3]), &rules(&a[4]));
                            to(&s)
                        }
                        "pauseSurvival" => {
                            let r = sv::pause_survival(&mut s, f(&a[1]), f(&a[2]));
                            json!([r, to(&s)])
                        }
                        "alignSurvival" => {
                            let last = a[2].as_f64();
                            let r = sv::align_survival(&mut s, now, last);
                            json!([r, to(&s)])
                        }
                        _ => unreachable!(),
                    }
                }
            }
        }
        "isFood" => json!(sv::is_food(&item(&a[0]))),
        "foodStage" => json!(sv::food_stage(&item(&a[0]))),
        "foodName" => json!(sv::food_name(&item(&a[0]))),
        "foodSatiety" => json!(sv::food_satiety(&item(&a[0]))),
        "dressFood" => {
            let mut it = item(&a[0]);
            sv::dress_food(&mut it);
            to(it)
        }
        "rotOnce" => {
            let mut it = item(&a[0]);
            let r = sv::rot_once(&mut it);
            json!([r, to(it)])
        }
        "rotRoll" => {
            let mut it = item(&a[0]);
            let r = sv::rot_roll(&mut it, f(&a[1]), f(&a[2]));
            json!([r, to(it)])
        }
        "eatLaw" => {
            let it = item(&a[0]);
            match sv::eat_law(&it, a[1].as_f64(), f(&a[2]), f(&a[3]), f(&a[4]), &rules(&a[5])) {
                sv::Eat::Refused(reason) => json!({"ok": false, "reason": reason}),
                sv::Eat::Ate { last_ate, satiety, thirst_relief, sick } => {
                    let (sick, feel) = match sick {
                        None => (Value::Null, "invigorated"),
                        Some(sv::Sick::Mild) => (json!("mild"), "nauseated"),
                        Some(sv::Sick::Foul) => (json!("foul"), "disgusted"),
                    };
                    json!({"ok": true, "lastAte": last_ate, "satiety": satiety, "thirstRelief": thirst_relief, "sick": sick, "feel": feel})
                }
            }
        }
        "waterIn" => json!(sv::water_in(&item(&a[0]))),
        "waterskinName" => json!(sv::waterskin_name(&item(&a[0]))),
        "drinkFrom" => {
            let mut it = item(&a[0]);
            let r = match sv::drink_from(&mut it) {
                sv::Drink::Empty => json!({"ok": false, "reason": "empty"}),
                sv::Drink::Drank { left, empty, low } => json!({"ok": true, "left": left, "empty": empty, "low": low}),
            };
            json!([r, to(it)])
        }
        "refillSkins" => {
            let mut its = items(&a[0]);
            let kg = a[1].as_f64().unwrap_or(f64::INFINITY);
            let r = sv::refill_skins(&mut its, kg);
            json!([{"poured": r.poured, "filled": r.filled, "skins": r.skins}, to(its)])
        }
        "findDrink" => {
            let its = items(&a[0]);
            sv::find_drink(&its).map_or(Value::Null, |i| to(&its[i]))
        }
        "naturalTemperature" | "naturalParts" => {
            let e = &a[0];
            let at = sv::WarmthAt {
                climate: e["climateIndex"].as_i64().unwrap(),
                month: f(&e["month"]),
                hour: e["hour"].as_f64(),
                weather: e["weather"].as_str().unwrap().into(),
                inside_building: opt_bool(e, "insideBuilding"),
                inside_dungeon: opt_bool(e, "insideDungeon"),
            };
            if name == "naturalTemperature" {
                json!(sv::natural_temperature(&at))
            } else {
                let p = sv::natural_parts(&at);
                json!({"climate": p.climate, "season": p.season, "hour": p.hour, "weather": p.weather, "roof": p.roof, "natural": p.natural})
            }
        }

        // ---- rest, foraging, weather ----
        "healthRecoveryRate" => {
            let o = &a[4];
            json!(rest::health_recovery_rate(
                f(&a[0]),
                f(&a[1]),
                f(&a[2]),
                RapidHealing::of(a[3].as_i64().unwrap()),
                opt_bool(o, "day"),
                o.get("inside").is_none_or(b)
            ))
        }
        "fatigueRecoveryRate" => json!(rest::fatigue_recovery_rate(f(&a[0]))),
        "spellPointRecoveryRate" => {
            json!(rest::spell_point_recovery_rate(a[0].as_u64().unwrap() as u32, f(&a[1]), b(&a[2])))
        }
        "restKind" => {
            let k = &a[0];
            json!(rest_kind_name(rest::rest_kind(
                opt_bool(k, "bed"),
                opt_bool(k, "houseOwned"),
                opt_bool(k, "ship"),
                opt_bool(k, "byFire")
            )))
        }
        "restCost" => {
            let c = rest::rest_cost(rest_kind(&a[0]), &rules_or_hard(&a[1]));
            json!({"recovery": c.recovery, "encounters": c.encounters, "stiffHours": c.stiff_hours})
        }
        "restPricedWhole" => json!(rest::rest_priced_whole(rest_kind(&a[0]), rules_opt(&a[1]).as_ref())),
        "topUpRest" => {
            let mut v = vitals(&a[0]);
            rest::top_up_rest(&mut v, rest_kind(&a[1]), rules_opt(&a[2]).as_ref(), b(&a[3]));
            vitals_json(&a[0], &v)
        }
        "openChannelHeal" => {
            let p = rest::open_channel_heal(&vitals(&a[0]), rest_kind(&a[1]), rules_opt(&a[2]).as_ref());
            let span = |h: &rest::HealSpan| json!({"from": h.from, "to": h.to});
            json!({"health": span(&p.health), "fatigue": span(&p.fatigue), "magicka": p.magicka.as_ref().map(span)})
        }
        "stepChannelHeal" => {
            let mut v = vitals(&a[0]);
            let plan = rest::open_channel_heal(&v, rest_kind(&a[1]), rules_opt(&a[2]).as_ref());
            rest::step_channel_heal(&mut v, &plan, f(&a[3]));
            vitals_json(&a[0], &v)
        }
        "stiffen" => {
            let mut s = recs[a[0].as_u64().unwrap() as usize].clone();
            let r = rest::stiffen(&mut s, f(&a[1]), rest_kind(&a[2]), &rules(&a[3]));
            json!([r, to(&s)])
        }
        "isStiff" => json!(rest::is_stiff(&recs[a[0].as_u64().unwrap() as usize], f(&a[1]))),
        "restBlock" => json!(rest::rest_block(a[0].as_str().unwrap(), b(&a[1]), b(&a[2]))),
        "nightDue" => json!(rest::night_due(a[0].as_f64(), f(&a[1]))),
        "nightRealMinutesLeft" => json!(rest::night_real_minutes_left(a[0].as_f64(), f(&a[1]), 0.0)),
        "stampNight" => opt(rest::night_stamp(f(&a[0]))),
        "nextNightText" => json!(rest::next_night_text(f(&a[0]))),
        "isForagingDaylight" => json!(foraging::is_foraging_daylight(f(&a[0]))),
        "attributeAverage" => json!(foraging::attribute_average(f(&a[0]), f(&a[1]))),
        "attributeBand" => json!(foraging::attribute_band(f(&a[0]))),
        "basketBlock" => json!(foraging::basket_block(a[0].as_i64().unwrap(), f(&a[1])).to_string()),
        "basketBlocks" => {
            let mut o = serde_json::Map::new();
            for k in ['A', 'B', 'C', 'D', 'E'] {
                let bb = foraging::basket(k).unwrap();
                o.insert(k.to_string(), json!({"counts": bb.counts, "foods": bb.foods, "fruit": bb.fruit}));
            }
            Value::Object(o)
        }
        "pickOneOf" => json!(foraging::pick_one_of(a[0].as_u64().unwrap() as usize, f(&a[1]))),
        "rollWeather" => {
            json!(weather::roll_weather(a[0].as_i64().unwrap(), weather::season_of(a[1].as_i64().unwrap()), f(&a[2])))
        }

        "seededRng" => {
            let mut r = weather::SeededRng::new(a[0].as_u64().unwrap() as u32);
            json!((0..6).map(|_| r.next_f64()).collect::<Vec<_>>())
        }
        "sharedZoneWeathers" => {
            let (m, season) = (f(&a[0]), weather::season_of(a[1].as_i64().unwrap()));
            let day = weather::day_zone_weathers(m, season);
            let mut evolved = day;
            let changes = weather::evolve_zone_weathers(&mut evolved, weather::shared_evolve_anchor(m), m, season);
            json!({"day": day, "changed": !changes.is_empty(), "evolved": evolved})
        }

        // ---- wagons and horses ----
        "validWagonKind" => json!(a[0].as_str().and_then(wg::valid_wagon_kind).map(|k| k.key)),
        "wagonKindCode" => json!(wg::wagon_kind_code(a[0].as_str())),
        "wagonKgLimitOf" => json!(wg::wagon_kg_limit_of(a[0].as_str())),
        "wagonHitchOf" => json!(wg::wagon_hitch_of(a[0].as_str())),
        "wagonHorsesOf" => json!(wg::wagon_horses_of(a[0].as_str())),
        "newWagonItem" => to(wg::new_wagon_item(a[0].as_str())),
        "stableWagonName" => json!(wg::stable_wagon_name(a[0].as_str())),
        "wagonKindOfCode" => json!(wg::wagon_kind_of_code(f(&a[0]))),
        "activeWagonKind" => json!(wg::active_wagon_kind(&items(&a[0])).map(|k| k.key)),
        "wagonTeamShort" => json!(wg::wagon_team_short(&items(&a[0]))),
        "horseCountOf" => json!(wg::horse_count_of(&items(&a[0]))),
        "wagonItemName" => json!(if a[0].is_null() { None } else { wg::wagon_item_name(&item(&a[0])) }),
        "wagonCondition" => json!(wg::wagon_condition(&item(&a[0]))),
        "wagonSoundness" => json!(wg::wagon_soundness(&item(&a[0]))),
        "wagonState" => json!(wg::wagon_state(&item(&a[0])).key),
        "mendPrice" => json!(wg::mend_price(&item(&a[0]), b(&a[1]))),
        "wearWagon" => {
            let mut it = item(&a[0]);
            let r = wg::wear_wagon(&mut it, f(&a[1])).map(|w| json!({"before": w.before.key, "after": w.after.key}));
            json!([r, to(it)])
        }
        "mendWagon" => {
            let mut it = item(&a[0]);
            let r = wg::mend_wagon(&mut it);
            json!([r, to(it)])
        }
        "kitMendWagon" => {
            let mut it = item(&a[0]);
            let (ok, text) = wg::kit_mend_wagon(&mut it);
            json!([{"ok": ok, "text": text}, to(it)])
        }
        "wagonPace" => json!(wg::wagon_pace(&item(&a[0]), &wagon_rules(&a[1]))),
        "wagonSoldWhole" => json!(wg::wagon_sold_whole(&item(&a[0]), &wagon_rules(&a[1]))),
        "wearAccount" => {
            let mut acct = wg::WearAccount::default();
            let mut it = CarriedItem {
                template_index: wg::TRANSPORT_SMALL_CART,
                current_condition: Some(1000.0),
                ..Default::default()
            };
            let mut steps = Vec::new();
            for share in [0.0003, 0.0004, 0.0005, 0.002, 0.0, 0.01, 0.3] {
                let r = acct.add(&mut it, share).map(|w| json!({"before": w.before.key, "after": w.after.key}));
                steps.push(json!([r, it.current_condition, acct.owed()]));
            }
            Value::Array(steps)
        }
        "rollWear" => {
            let o = &a[1];
            json!(wg::roll_wear(
                f(&a[0]),
                o.get("kind").and_then(Value::as_str).unwrap_or("cart"),
                o.get("road").is_none_or(b),
                o.get("load").map_or(0.0, f)
            ))
        }
        "journeyWear" => json!(wg::journey_wear(f(&a[0]))),
        "cargoTier" => json!(wg::cargo_tier(f(&a[0]), f(&a[1]))),
        "clampHorseFollowDistance" => json!(wg::clamp_horse_follow_distance(f(&a[0]))),
        "normalizeHorseName" => json!(a[0].as_str().map_or(String::new(), wg::normalize_horse_name)),
        "horseTravelsWithFastTravel" => {
            json!(wg::horse_travels_with_fast_travel(a[0].as_i64().unwrap(), a[1].as_i64().unwrap(), b(&a[2])))
        }
        "resolveFastTravelDepartureModes" => {
            let (w, h) =
                wg::resolve_fast_travel_departure_modes(a[0].as_i64().unwrap(), a[1].as_i64().unwrap(), b(&a[2]));
            json!({"wagonMode": w, "horseMode": h})
        }
        "isHorseTransportAvailable" => json!(wg::is_horse_transport_available(b(&a[0]), b(&a[1]), b(&a[2]))),
        "isCartTransportAvailable" => json!(wg::is_cart_transport_available(b(&a[0]), b(&a[1]), b(&a[2]), b(&a[3]))),
        other => panic!("no Rust case for {other}"),
    }
}

/// JSON equality with numbers compared as numbers (an integer the JS wrote matches the Rust float of the same value).
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}

#[test]
fn travel_rules_match_the_js() {
    let all = cases();
    let recs: Vec<Survival> =
        all.iter().find(|c| c[0] == "survivalRecords").map(|c| serde_json::from_value(c[2].clone()).unwrap()).unwrap();
    // The profession dishes the JS registers as food on import.
    let dishes = all.iter().find(|c| c[0] == "dishFoodRows").map(|c| c[2].clone()).unwrap();
    sv::register_foods(dishes.as_object().unwrap().iter().map(|(t, r)| {
        let food = sv::Food {
            name: r["name"].as_str().unwrap().into(),
            satiety: f(&r["satiety"]),
            keeps: r["keeps"].as_f64(),
            raw: b(&r["raw"]),
            thirst: f(&r["thirst"]),
            stale: r.get("stale").and_then(Value::as_str).map(Into::into),
            cooks: r.get("cooks").and_then(Value::as_i64),
        };
        (t.parse().unwrap(), food)
    }));
    let mut failed = Vec::new();
    for c in &all {
        let (name, args, want) = (c[0].as_str().unwrap(), c[1].as_array().unwrap(), &c[2]);
        let got = run(name, args, &recs);
        if !same(&got, want) && failed.len() < 25 {
            failed.push(format!("{name}({args:?})\n  js:   {want}\n  rust: {got}"));
        }
    }
    assert!(failed.is_empty(), "{} cases differ:\n{}", failed.len(), failed.join("\n"));
    assert!(all.len() > 10_000, "the fixture shrank: {} cases", all.len());
}
