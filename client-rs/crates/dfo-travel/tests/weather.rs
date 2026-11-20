//! Holds the weather's laws to the JS: each case in conformance/fixtures/travel/weather.json is `[name, args, answer]`,
//! written by conformance/travel_weather.fixture.mjs from the real modules. Numbers must match exactly.

mod common;

use std::cell::RefCell;
use std::collections::HashMap;

use common::{cases, check, f};
use serde_json::{json, Value};

use dfo_travel::air::{self, Air, AirGround, Fall};
use dfo_travel::clock::SkyLaw;
use dfo_travel::ow_forecast as ow;
use dfo_travel::snowpack as sp;
use dfo_travel::v8math;
use dfo_travel::weather::SeededRng;
use dfo_travel::weather_field::{self as wf, Land, NATIVE_TO_METRES};
use dfo_travel::weather_front as fr;
use dfo_travel::weather_map::{self as wm, word_name, word_of, Standing, WeatherMap, Worn, PRIORITY};
use dfo_travel::weather_sim::{SimCells, SimGround, SimWorld, WeatherSim};

const CL: [i64; 10] = [223, 224, 225, 226, 227, 228, 229, 230, 231, 232];
const ASH: (i64, i64, i64, i64) = (3720, 4000, -340, 60);

fn mix(a: i64, b: i64) -> u32 {
    let mut h = (a as i32).wrapping_mul(374_761_393) ^ (b as i32).wrapping_mul(668_265_263);
    h = (h ^ ((h as u32) >> 13) as i32).wrapping_mul(1_274_126_177);
    (h ^ ((h as u32) >> 16) as i32) as u32
}
fn climate_at(px: i64, py: i64) -> i64 {
    if px >= ASH.0 && px < ASH.1 && py >= ASH.2 && py < ASH.3 {
        return 226;
    }
    let bay = px >= 0 && py >= 0 && px < 1000 && py < 500;
    if !bay && (1400..1800).contains(&px) && (-900..-500).contains(&py) {
        return -1;
    }
    let c = CL[(mix(px.div_euclid(40), py.div_euclid(40)) % 10) as usize];
    if !bay && c == 226 {
        230
    } else {
        c
    }
}
struct TestLand {
    ash: HashMap<(i64, i64), f64>,
}
impl Land for TestLand {
    fn climate_at(&self, px: i64, py: i64) -> Option<i64> {
        Some(climate_at(px, py))
    }
    fn zone_at(&self, px: i64, py: i64) -> Option<(i64, f64)> {
        self.ash.get(&(px, py)).map(|&a| (226, a))
    }
}
fn ts() -> f64 {
    NATIVE_TO_METRES * 32768.0
}
struct TestGround;
impl AirGround for TestGround {
    fn climate_at(&self, px: i64, py: i64) -> Option<i64> {
        Some(climate_at(px, py))
    }
    fn ground_at(&self, x: f64, z: f64) -> Option<f64> {
        Some((((x / 4000.0).floor() * 7.0 + (z / 3000.0).floor() * 13.0) % 40.0) * 45.0 - 200.0)
    }
    fn heat_at(&self, x: f64, _z: f64) -> Option<f64> {
        Some(if x > 3800.0 * ts() && x < 3900.0 * ts() { 2.5 } else { 0.0 })
    }
    fn top_at(&self, px: i64, py: i64) -> Option<f64> {
        Some(200.0 + ((px * 31 + py * 17).abs() % 50) as f64 * 40.0)
    }
}

fn n(x: f64) -> Value {
    common::num(x)
}
fn nums(xs: &[f64]) -> Value {
    Value::Array(xs.iter().map(|&x| n(x)).collect())
}
fn opt(v: Option<f64>) -> Value {
    v.map_or(Value::Null, n)
}
fn ty(v: &Value) -> usize {
    word_of(v.as_str().unwrap()).unwrap()
}
fn fvec(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(f).collect()
}
fn at_of(v: &Value) -> Option<(f64, f64, Option<f64>)> {
    let a = v.as_array()?;
    Some((f(&a[0]), f(&a[1]), a.get(2).map(f)))
}
fn bands(s: &Standing) -> Value {
    Value::Array(s.bands.iter().flat_map(|&(r, w)| [n(r), json!(word_name(w))]).collect())
}
fn sum(s: &Standing) -> Value {
    json!([
        s.born.id,
        n(s.x),
        n(s.z),
        n(s.r),
        n(s.reach),
        n(s.env),
        n(s.d),
        bands(s),
        s.clip.map(|c| nums(&[c.0, c.1, c.2]))
    ])
}
fn worn(w: &Worn) -> Value {
    json!([
        word_name(w.word),
        n(w.intensity),
        word_name(w.raw),
        w.system.as_ref().map(|s| s.born.id.clone()),
        n(w.fall.intensity),
        n(w.fall.rain),
        n(w.fall.thunder),
        n(w.fall.snow),
        n(w.fall.cover),
        opt(w.share)
    ])
}
fn born(b: &wm::Born) -> Value {
    let rings: Vec<Value> = b.rings.iter().flat_map(|&(w, s)| [json!(word_name(w)), n(s)]).collect();
    let front = b.front.is_some();
    json!([
        b.id,
        n(b.born_x),
        n(b.born_z),
        n(b.born_at),
        n(b.core),
        n(b.life),
        nums(&b.shape),
        rings,
        opt(b.strength),
        if front { n(b.ox) } else { Value::Null },
        if front { n(b.oz) } else { Value::Null }
    ])
}
fn fall_arg(v: &Value) -> Option<Fall> {
    if v.is_null() {
        return None;
    }
    Some(Fall {
        intensity: f(&v["intensity"]),
        snow: if v["snow"] == json!(true) { 0.0 } else { f(&v["snow"]) },
        snow_whole: v["snow"] == json!(true),
        cover: v.get("cover").filter(|c| !c.is_null()).map(f),
    })
}
fn fog_arg(v: &Value) -> Option<fr::FogRow> {
    (!v.is_null()).then(|| fr::FogRow {
        mode: v["mode"].as_str().unwrap().into(),
        density: f(&v["density"]),
        start: f(&v["start"]),
        end: f(&v["end"]),
        exclude_sky: v["excludeSky"] == json!(true),
    })
}
fn fog_json(o: &Option<fr::FogRow>) -> Value {
    o.as_ref().map_or(Value::Null, |f| {
        json!({"mode": f.mode, "density": n(f.density), "start": n(f.start), "end": n(f.end), "excludeSky": f.exclude_sky})
    })
}
fn terms_arg(v: &Value) -> Option<fr::Terms> {
    (!v.is_null()).then(|| fr::Terms { sun: f(&v["sun"]), dim: v.get("dim").map(f), fog: fog_arg(&v["fog"]) })
}
fn terms_json(t: &fr::Terms) -> Value {
    let mut o = json!({"sun": n(t.sun), "fog": fog_json(&t.fog)});
    if let Some(d) = t.dim {
        o["dim"] = n(d);
    }
    o
}
fn s(v: &Value) -> Option<&str> {
    v.as_str()
}
fn forecast_json(fc: &wm::Forecast) -> [Value; 3] {
    [
        worn(&fc.now),
        Value::Array(fc.steps.iter().map(|s| json!([n(s.at), word_name(s.word), n(s.intensity)])).collect()),
        fc.next.map_or(Value::Null, |(at, w)| json!({"at": n(at), "word": word_name(w)})),
    ]
}

fn sim_snap(sim: &WeatherSim) -> Value {
    let (len, first, inside) = match &sim.cells {
        SimCells::None => (0, vec![], Value::Null),
        SimCells::Field(c, i) => (
            c.len(),
            c.iter().take(4).map(|c| json!([c.word, n(c.d), n(c.r), null, null, null])).collect(),
            i.map_or(Value::Null, |i| json!([i.word, n(i.d)])),
        ),
        SimCells::Map(c, i) => (
            c.len(),
            c.iter().take(4).map(|c| json!([word_name(c.word), n(c.d), n(c.r), n(c.imp), opt(c.snow), c.id])).collect(),
            i.as_ref().map_or(Value::Null, |i| json!([word_name(i.word), n(i.d)])),
        ),
    };
    let (fw, fl, fs) = sim.falling_weather(sim.current_weather());
    json!([
        sim.current_weather(),
        sim.current_weather_raw(),
        sim.jumps,
        sim.crossings,
        sim.arrivals,
        sim.systems,
        sim.phase_flip,
        n(sim.current_snow_share()),
        opt(sim.current_weather_intensity()),
        n(sim.current_wind_approach()),
        len,
        first,
        inside,
        sim.heard_weather(),
        n(sim.heard_rain_gain()),
        {"word": fw, "level": n(fl), "snow": opt(fs)}
    ])
}

#[test]
fn weather_matches_js() {
    let all = cases("weather.json");
    let runs = all.iter().find(|c| c[0] == "ashRuns").expect("ashRuns")[2].as_array().unwrap().clone();
    let mut ash = HashMap::new();
    for r in &runs {
        let r = fvec(r);
        for x in 0..r[2] as i64 {
            ash.insert((r[1] as i64 + x, r[0] as i64), r[3]);
        }
    }
    let land = TestLand { ash };
    let plain = WeatherMap::new(&land, None);
    let skied = WeatherMap::new(&land, Some(SkyLaw::default()));
    let mut the_air = Air::new(Some(Box::new(TestGround)));
    the_air.set_biome(
        "jungle",
        Some((
            Box::new(|x: f64, _z: f64| v8math::max(0.0, 1.0 - (x - 300000.0).abs() / 50000.0)),
            air::climate_air(227),
        )),
    );
    let bare_air = Air::new(None);
    let ts = ts();
    let place0 = (300.0 * ts + 400.0, (499.0 - 250.0) * ts + 300.0);
    // the sim's scenario, carried from case to case
    let sim_state: RefCell<Option<(String, WeatherSim, SeededRng)>> = RefCell::new(None);
    let ground_sim = |sky: bool| {
        let mut g = WeatherSim::default();
        g.snow_ground_on = true;
        g.sky = sky.then(SkyLaw::default);
        g
    };

    check("weather.json", 2500, |name, a| match name {
        "math" => {
            let x = f(&a[0]);
            nums(&[
                v8math::log(x),
                v8math::asin(x),
                v8math::acos(x),
                v8math::pow(x.abs(), 1.3),
                v8math::pow(x.abs(), 1.5),
                v8math::pow(x, 2.0),
            ])
        }
        "const" => json!([
            n(ts),
            n(air::SEA_LEVEL_M),
            wm::ASH_COUNTRY.iter().map(|&(c, a)| json!([c, n(a)])).collect::<Vec<_>>(),
            n(air::metres_of_units(1234.5))
        ]),
        "ashRuns" => Value::Array(runs.clone()),
        "envelope" => n(wm::envelope(&wm::SYSTEM_TYPES[ty(&a[0])], f(&a[1]))),
        "typeLaw" => {
            let t = ty(&a[0]);
            nums(&[
                wm::core_volume(t),
                wm::max_radius(t),
                wm::shape_max(t),
                wm::search_reach(t, 0.0),
                wm::search_reach(t, 40250.0),
                wm::mean_area_share(&wm::SYSTEM_TYPES[t]),
            ])
        }
        "exposure" => nums(&wm::exposure(ty(&a[0]), dfo_travel::weather::season_of(f(&a[1]) as i64).unwrap())),
        "diurnal" => n(wm::diurnal(ty(&a[0]), f(&a[1]), dfo_travel::weather::season_of(f(&a[2]) as i64).unwrap())),
        "birthLaw" => {
            let season = dfo_travel::weather::season_of(f(&a[1]) as i64).unwrap();
            plain.birth_law(Some(f(&a[0]) as i64), season, f(&a[2])).map_or(Value::Null, |l| {
                json!([
                    nums(&l.weight),
                    (0..8)
                        .map(|t| Value::Array(
                            l.rings[t].iter().flat_map(|&(w, s)| [json!(word_name(w)), n(s)]).collect()
                        ))
                        .collect::<Vec<_>>()
                ])
            })
        }
        "ceilings" => {
            let sc = plain.season_ceilings();
            json!([nums(&plain.type_ceilings()), (0..8).map(|t| nums(&sc[t])).collect::<Vec<_>>()])
        }
        "wind" => {
            let (x, z, m) = (f(&a[0]), f(&a[1]), f(&a[2]));
            let (w, p) = (wm::wind_at(x, z, m), wm::wind_path(x, z, m - 700.0, m));
            json!([nums(&[w.0, w.1]), nums(&[p.0, p.1])])
        }
        "strength" => n(wm::system_strength(ty(&a[0]), a[1].as_str().unwrap())),
        "births" => {
            let bs = plain.births_in(ty(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]));
            Value::Array(bs.iter().map(|b| born(b)).collect())
        }
        "cells" => {
            let bs = plain.births_in(ty(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]));
            let b = bs.iter().find(|b| b.id == a[4].as_str().unwrap()).unwrap();
            Value::Array(plain.cells_of(b).iter().map(|c| born(c)).collect())
        }
        "near" => {
            let sky = a[0] == json!(true);
            let map = if sky { &skied } else { &plain };
            let (x, z, m) = (f(&a[1]), f(&a[2]), f(&a[3]));
            let near = map.systems_near(x, z, m, 40250.0, &[0, 1, 2, 3, 4, 5, 6, 7]);
            let w = map.weather_at(x, z, m, None, None);
            let gs = ground_sim(sky);
            let g = SimGround { sim: &gs, world: SimWorld { map, air: &bare_air } };
            let gw = map.weather_at(x, z, m, Some(&g), None);
            let mut cells = wm::sky_cells(&near, x, z, None);
            cells.sort_by(|a, b| b.imp.total_cmp(&a.imp));
            let fa = wm::fall_among(&near, x, z);
            json!([
                near.len(),
                near.iter().take(8).map(sum).collect::<Vec<_>>(),
                worn(&w),
                worn(&gw),
                n(wm::approach_at(&near, x, z)),
                nums(&[fa.intensity, fa.rain, fa.thunder, fa.snow, fa.cover]),
                cells
                    .iter()
                    .take(6)
                    .map(|c| json!([
                        c.id,
                        word_name(c.word),
                        n(c.r),
                        n(c.imp),
                        n(c.d),
                        c.near.map(|p| nums(&[p.0, p.1])),
                        opt(c.fall)
                    ]))
                    .collect::<Vec<_>>()
            ])
        }
        "forecast" => {
            let sky = a[0] == json!(true);
            let map = if sky { &skied } else { &plain };
            let (x, z, m) = (f(&a[1]), f(&a[2]), f(&a[3]));
            let span = map.weather_span(x, z, m, m + 360.0);
            let fc = map.forecast_at(x, z, m, 6.0, 15.0, None, None, Some(&span));
            let gs = ground_sim(sky);
            let g = SimGround { sim: &gs, world: SimWorld { map, air: &bare_air } };
            let gc = map.forecast_at(x, z, m + 7.0, 3.0, 20.0, Some(&g), None, None);
            let [a1, a2, a3] = forecast_json(&fc);
            let [b1, b2, b3] = forecast_json(&gc);
            json!([
                a1,
                a2,
                a3,
                b1,
                b2,
                b3,
                worn(&map.weather_among(&span, m + 100.5, None, None)),
                ow::here_line(&fc, ow::HERE_HOURS),
                ow::here_line(&gc, 3.0)
            ])
        }
        "shape" => {
            let sh = [0.9, 0.1, -0.2, 0.05, 0.03, -0.04, 0.02];
            let (x, z, dx, dz) = (f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]));
            nums(&[wm::shape_factor(Some(&sh), x + dx, z + dz), wm::shape_bound(&sh), wm::shape_factor(None, dx, dz)])
        }
        "field" => {
            const ZW: [&str; 9] =
                ["sunny", "cloudy", "overcast", "fog", "rain", "thunder", "snow", "sandstorm", "ashfall"];
            let word = |c: Option<i64>| ZW[(c.unwrap_or(0).max(0) % 9) as usize].to_string();
            let fa = wf::field_at(f(&a[2]), f(&a[3]), (f(&a[0]), f(&a[1])), &land, &word);
            json!([
                fa.word,
                fa.zone_word,
                fa.inside.map(|i| json!([i.word, n(i.d)])),
                fa.cells.len(),
                fa.cells.iter().take(6).map(|c| json!([n(c.x), n(c.z), n(c.r), c.word, n(c.d)])).collect::<Vec<_>>()
            ])
        }
        "pixelOfField" => {
            let (x, z) = (f(&a[0]), f(&a[1]));
            let p = wf::pixel_of_field(x, z);
            let q = [
                wf::field_of_pixel_local(3.0, 4.0, x, z),
                wf::pixel_local_of_field(3.0, 4.0, x, z),
                wf::field_from_native(x, z),
                wf::native_from_field(x, z),
            ];
            let mut out = vec![json!({"x": n(p.0), "y": n(p.1)})];
            out.extend(q.iter().map(|p| nums(&[p.0, p.1])));
            Value::Array(out)
        }
        "drift" => {
            let d = wf::drift_of_day(f(&a[0]), f(&a[1]));
            nums(&[d.0, d.1])
        }
        "candidate" => wf::cell_candidate(a[0].as_str().unwrap(), f(&a[1]), f(&a[2]), f(&a[3]))
            .map_or(Value::Null, |c| json!({"x": n(c.x), "z": n(c.z), "r": n(c.r), "u": n(c.u)})),
        "seats" => {
            let (w, c, zw) = (a[0].as_str().unwrap(), Some(f(&a[1]) as i64), a[2].as_str().unwrap());
            json!([wf::cell_seats(w, c, zw, 0.3, 0.5), wf::cell_seats(w, c, zw, 0.1, 0.5)])
        }
        "snowShareOf" => n(air::snow_share_of(f(&a[0]))),
        "spell" => n(air::spell_at(f(&a[0]), f(&a[1]), f(&a[2]))),
        "airParams" => {
            let p = the_air.params_at(f(&a[0]), f(&a[1]));
            nums(&[p.mean, p.amp, p.day, p.spell, p.ground, p.row])
        }
        "airT" => {
            let (x, z, m) = (f(&a[0]), f(&a[1]), f(&a[3]));
            let alt = (!a[2].is_null()).then(|| f(&a[2]));
            let fall = fall_arg(&a[4]);
            let sim = WeatherSim::default();
            nums(&[
                the_air.temperature(x, z, alt, m, m + 37.0, fall.as_ref()),
                sim.snow_share_at(&the_air, x, z, m, alt, fall.as_ref()),
            ])
        }
        "pixelAir" => {
            let (px, py) = (f(&a[0]) as i64, f(&a[1]) as i64);
            let (share, l) = the_air.maritime_at(px, py);
            let p = the_air.pixel_air(px, py);
            nums(&[share, l as f64, p.mean, p.amp, p.day, p.spell, p.row])
        }
        "dayAndHour" => {
            let (d, h) = air::day_and_hour_of(f(&a[0]));
            nums(&[d, h])
        }
        "airFall" => {
            let r = air::air_fall(fall_arg(&a[0]).as_ref());
            json!({"wet": n(r.wet), "snow": n(r.snow), "cover": n(r.cover), "chill": n(r.chill)})
        }
        "seasonDayAir" => nums(&[
            air::season_air(&air::climate_air(231), f(&a[0])),
            air::day_air(&air::climate_air(226), f(&a[1]), f(&a[2])),
        ]),
        "coverOf" => n(sp::cover_of(f(&a[0]))),
        "sweOfCover" => n(sp::swe_of_cover(f(&a[0]))),
        "levels" => nums(&[sp::level_index_above(f(&a[0])), sp::level_above(f(&a[0])), sp::level_altitude(3.0)]),
        "snowline" => nums(&sp::snowline_of(&fvec(&a[0]), f(&a[1]) as usize)),
        "coverAtHeight" => {
            let l = fvec(&a[0]);
            n(sp::cover_at_height([l[0], l[1], l[2]], f(&a[1])))
        }
        "fallRate" => {
            let fall = (!a[0].is_null()).then(|| wm::WetFall {
                rain: f(&a[0]["rain"]),
                thunder: f(&a[0]["thunder"]),
                snow: f(&a[0]["snow"]),
                ..Default::default()
            });
            n(sp::fall_rate_of(fall.as_ref()))
        }
        "posCos" => {
            let v = fvec(&Value::Array(a.to_vec()));
            nums(&[sp::positive_cos_integral(v[0], v[1], v[2], v[3]), sp::cos_min_over(v[2], v[3])])
        }
        "yearOrigin" => {
            let map = if a[0] == json!(true) { &skied } else { &plain };
            let lat = sp::SnowpackLattice::new(map, &the_air, 2);
            let sky = |m: f64| map.sky_minute(m);
            let event = |m: f64| match &map.sky {
                Some(l) if m.is_finite() => dfo_travel::clock::event_of_sky(l, m),
                _ => m,
            };
            drop(lat);
            n(sp::year_origin_of(f(&a[1]), &sky, &event))
        }
        "stepAir" => {
            let map = if a[0] == json!(true) { &skied } else { &plain };
            let sky = |m: f64| map.sky_minute(m);
            let (t0, t1) = (f(&a[1]), f(&a[2]));
            let p = the_air.params_at(place0.0, place0.1);
            let fall = Fall { intensity: 0.6, snow: 0.2, snow_whole: false, cover: Some(0.8) };
            let st = sp::step_air(&p, place0.0, place0.1, t0, t1, Some(&fall), &sky);
            let floor = sp::step_air_floor(&p, place0.0, place0.1, t0, t1, &sky);
            let mut swe: Vec<f64> = (0..6).map(|k| f64::from(k) * 3.5).collect();
            let any = sp::step_pack(swe.as_mut_slice(), &sp::StepAir { base: st.base - 12.0, ..st }, 1.1, 3.0, 6);
            json!([nums(&[st.base, st.day, st.th0, st.th1]), n(floor), nums(&swe), any])
        }
        "corner" => {
            let (cx, cy) = (f(&a[0]), f(&a[1]));
            let c = sp::corner_field(cx, cy);
            json!([nums(&[c.0, c.1]), n(sp::lattice_key(cx, cy))])
        }
        "lattice" => {
            let t = f(&a[1]);
            let keys: Vec<(i64, i64)> =
                a[0].as_array().unwrap().iter().map(|k| (f(&k[0]) as i64, f(&k[1]) as i64)).collect();
            let mut lat = sp::SnowpackLattice::new(&plain, &the_air, 2);
            assert_eq!(lat.index_of(121.3, 80.9), (f(&a[2][0]) as i64, f(&a[2][1]) as i64));
            for &(i, j) in &keys {
                lat.point(i, j, t);
            }
            lat.advance(&keys, t);
            let pts: Vec<Value> = keys
                .iter()
                .map(|k| {
                    let p = &lat.points[k];
                    let f32s = |v: &[f32]| Value::Array(v.iter().map(|&x| n(f64::from(x))).collect());
                    json!([
                        p.i,
                        p.j,
                        n(p.x),
                        n(p.z),
                        n(p.ceil),
                        p.top,
                        p.n,
                        n(p.step),
                        n(p.origin),
                        p.empty,
                        f32s(&p.swe),
                        f32s(&p.prev),
                        f32s(&sp::SnowpackLattice::pack_now(p, t))
                    ])
                })
                .collect();
            json!([pts, lat.steps_run, lat.steps_skipped, lat.spins_run])
        }
        "rollPeak" => n(fr::roll_peak(a[0].as_str().unwrap(), f(&a[1]))),
        "wander" => n(fr::wander(f(&a[0]), f(&a[1]))),
        "blendFog" => fog_json(&fr::blend_fog(fog_arg(&a[0]).as_ref(), fog_arg(&a[1]).as_ref(), f(&a[2]))),
        "blendTerms" => terms_json(&fr::blend_terms(terms_arg(&a[0]).as_ref(), &terms_arg(&a[1]).unwrap(), f(&a[2]))),
        "fallTerms" => {
            terms_json(&fr::fall_terms(&terms_arg(&a[0]).unwrap(), f(&a[1]), a[2].as_str().unwrap(), (0.7, 0.8)))
        }
        "sound" => json!(fr::sound_weather((!a[0].is_null()).then(|| f(&a[0])), s(&a[1]), a[2].as_str().unwrap())),
        "phaseTerms" => {
            let (w, sys, law) = (a[0].as_str().unwrap(), a[1].as_str().unwrap(), a[3] == json!(true));
            let share = (!a[2].is_null()).then(|| f(&a[2]));
            let fog = |m: &str, d: f64, st: f64, e: f64, x: bool| {
                Some(fr::FogRow { mode: m.into(), density: d, start: st, end: e, exclude_sky: x })
            };
            let fog_a = fog("exp", 0.003, 0.0, 1000.0, false);
            let fog_b = fog("exp", 0.005, 10.0, 800.0, true);
            let fog_l = fog("linear", 0.0, 100.0, 3000.0, false);
            let row_a = fr::Terms { sun: 1.0, dim: Some(1.0), fog: fog_l };
            let row_of = |x: &str| match x {
                "rain" => fr::Terms { sun: 0.45, dim: Some(0.6), fog: fog_a.clone() },
                "thunder" => fr::Terms { sun: 0.3, dim: None, fog: fog_b.clone() },
                "snow" => fr::Terms { sun: 0.5, dim: Some(0.7), fog: fog_b.clone() },
                _ => row_a.clone(),
            };
            let sysw = if law && w == sys { sys } else { w };
            terms_json(&fr::phase_terms(&row_a, w, &row_of, share, law, sysw))
        }
        "front" => {
            thread_local!(static FRONT: RefCell<Option<fr::WeatherFront>> = const { RefCell::new(None) });
            let (law, seed, st) = (a[0] == json!(true), f(&a[1]), &a[2]);
            let tick = fr::FrontTick {
                dt: f(&st["dt"]),
                weather: st["weather"].as_str().unwrap(),
                system: a[3].as_str().unwrap(),
                arrival: f(&st["arrival"]),
                now_minutes: f(&st["nowMinutes"]),
                tsec: f(&st["tsec"]),
                jump: st["jump"] == json!(true),
                peak: st.get("peak").map(f),
                law,
                share: f(&a[4]),
            };
            FRONT.with(|fc| {
                let mut fc = fc.borrow_mut();
                if fc.as_ref().is_none_or(|x| x.seed != seed) || (st["weather"] == "sunny" && st["nowMinutes"] == 1000)
                {
                    *fc = Some(fr::WeatherFront::new(seed));
                }
                let s = fc.as_mut().unwrap().tick(&tick);
                json!([
                    s.changed,
                    s.from,
                    s.to,
                    n(s.t),
                    s.shown,
                    s.kind,
                    n(s.intensity),
                    n(s.peak),
                    opt(s.snow),
                    opt(s.rain),
                    opt(s.flakes)
                ])
            })
        }
        "rainOf" => n(fr::rain_of(s(&a[0]), f(&a[1]), f(&a[2]))),
        "wetStep" => {
            let st = (!a[0].is_null()).then(|| (f(&a[0]["wet"]), f(&a[0]["puddle"])));
            let (w, p) = fr::wet_step(st, f(&a[1]), f(&a[2]));
            json!({"wet": n(w), "puddle": n(p)})
        }
        "wetness" => {
            thread_local!(static WET: RefCell<fr::Wetness> = RefCell::new(fr::Wetness::default()));
            let o = &a[0];
            let snow = o.get("snow").filter(|v| !v.is_null()).map(f);
            WET.with(|w| {
                let u = w.borrow_mut().tick(
                    true,
                    f(&o["minutes"]),
                    s(&o["shown"]),
                    f(&o["intensity"]),
                    snow,
                    f(&o["tsec"]),
                );
                nums(&u.map(f64::from))
            })
        }
        "airColor" => {
            let l = fvec(&a[0]);
            nums(&fr::air_color([l[0], l[1], l[2]]).map(f64::from))
        }
        "litFog" => {
            let (g, c) = (fvec(&a[0]), fvec(&a[1]));
            fr::lit_fog([g[0], g[1], g[2]], [c[0], c[1], c[2]]).map_or(Value::Null, |o| nums(&o.map(f64::from)))
        }
        "eta" => json!(ow::eta_words(f(&a[0]))),
        "km" => json!(ow::km_words(f(&a[0]))),
        "samplesAlong" => {
            let pts: Vec<(f64, f64)> = a[0].as_array().unwrap().iter().map(|p| (f(&p[0]), f(&p[1]))).collect();
            let out = ow::samples_along(&pts, f(&a[1]), f(&a[2]), f(&a[3]) as usize, a[4] == json!(true));
            Value::Array(out.iter().map(|s| json!({"x": n(s.x), "z": n(s.z), "d": n(s.d), "end": s.end})).collect())
        }
        "wayMinute" => {
            let pts: Vec<(f64, f64)> = a[0].as_array().unwrap().iter().map(|p| (f(&p[0]), f(&p[1]))).collect();
            n(ow::way_minute_at(&pts, &fvec(&a[1]), f(&a[2])))
        }
        "route" => {
            let line = [(0.0, 0.0), (1000.0, 0.0), (1000.0, 2500.0), (1000.0, 2500.0), (-3000.0, 9000.0)];
            let (now_word, step, end) = (a[0].as_str().unwrap(), f(&a[1]), a[2] == json!(true));
            let words = ["sunny", "cloudy", "rain", "fog", "snow", "thunder"];
            let word_at = |x: f64, z: f64, at: f64| {
                words[(((x / 700.0).floor() + (z / 900.0).floor() + (at / 13.0).floor()).abs() % 6.0) as usize]
                    .to_string()
            };
            let minute_at = |d: f64| 100.0 + d * 0.01;
            let samples = ow::samples_along(&line, step, 40000.0, 101, end);
            let fj = |r: &ow::RouteForecast| json!({"kind": r.kind, "word": r.word, "d": n(r.d), "min": n(r.min), "all": r.all});
            let f1 = ow::route_forecast(&samples, now_word, 100.0, &minute_at, &word_at);
            let mut one: Vec<ow::RouteSample> = samples.iter().take(1).cloned().collect();
            for s in &mut one {
                s.w = Some(now_word.to_string());
            }
            let f2 = ow::route_forecast(&one, now_word, 100.0, &minute_at, &word_at);
            json!([
                fj(&f1),
                ow::route_line(&f1, Some("Daggerfall")),
                ow::route_line(&f1, None),
                fj(&f2),
                ow::route_line(&f2, Some("Wayrest")),
                ow::route_line(&f2, None)
            ])
        }
        "pace" => {
            thread_local!(static PACE: RefCell<ow::PaceMeter> = RefCell::new(ow::PaceMeter::new(ow::PACE_TAU_S)));
            let v = fvec(&a[0]);
            PACE.with(|p| {
                let mut p = p.borrow_mut();
                p.step(v[0], v[1], v[2], v[3]);
                json!([n(p.v), n(p.r), opt(p.minutes_for(1000.0))])
            })
        }
        "sim" => {
            let sc = &a[0];
            let op = a[1].as_array().unwrap();
            let mut state = sim_state.borrow_mut();
            let name = sc["name"].as_str().unwrap().to_string();
            if state.as_ref().is_none_or(|s| s.0 != name) {
                let b = |k: &str| sc[k] == json!(true);
                let mut sim = WeatherSim::default();
                sim.shared = b("shared");
                sim.snow_ground_on = b("snowGround");
                sim.field_on = b("field");
                sim.map_on = b("map");
                sim.precip_on = b("precip");
                sim.evolution_on = b("evolve");
                *state = Some((name, sim, SeededRng::new(4242)));
            }
            let (_, sim, rng) = state.as_mut().unwrap();
            let world = SimWorld { map: &plain, air: &the_air };
            let mut rolls = || rng.next_f64();
            let c = |v: &Value| Some(f(v) as i64);
            let r = match op[0].as_str().unwrap() {
                "tick" => json!(sim.tick_weather(f(&op[1]), c(&op[2]), &mut rolls)),
                "evolve" => json!(sim.evolve_climate_weathers(f(&op[1]))),
                "day" => {
                    sim.roll_climate_weathers_for_day(f(&op[1]), &mut rolls);
                    Value::Null
                }
                "field" => {
                    json!(sim.sample_weather_field(
                        f(&op[1]),
                        c(&op[2]),
                        at_of(&op[3]).unwrap(),
                        world,
                        op[4].as_str().unwrap()
                    ))
                }
                "indoors" => json!(sim.sample_weather_indoors(f(&op[1]), c(&op[2]), at_of(&op[3]).unwrap(), world)),
                "apply" => {
                    let at = at_of(&op[3]);
                    json!(sim.apply_climate_weather(c(&op[1]), f(&op[2]), at, at.map(|_| world)))
                }
                "respawn" => {
                    let at = at_of(&op[3]);
                    json!(sim.weather_respawn(f(&op[1]), c(&op[2]), &mut rolls, at, at.map(|_| world)))
                }
                "restore" => {
                    sim.restore_weather(op[1].as_str());
                    Value::Null
                }
                "import" => {
                    let v: Vec<usize> = fvec(&op[1]).into_iter().map(|x| x as usize).collect();
                    json!(sim.import_climate_weathers(&v))
                }
                "setWeather" => json!(sim.set_weather(op[1].as_str().unwrap())),
                "heard" => {
                    let fall = (!op[3].is_null())
                        .then(|| (f(&op[3]["intensity"]), op[3].get("snow").filter(|v| !v.is_null()).map(f)));
                    sim.set_heard_weather(op[1].as_str(), f(&op[2]), fall);
                    Value::Null
                }
                other => panic!("sim op {other}"),
            };
            json!([r, sim_snap(sim)])
        }
        _ => panic!("no case {name}"),
    });
    let _ = PRIORITY;
}
