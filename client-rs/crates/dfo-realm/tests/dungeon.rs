//! The dungeon's client rules held to the JS (`conformance/realm/dungeon.mjs`).
mod common;

use common::{f, n};
use dfo_realm::dungeon::{echo, made_ids as ids, marks, respawn, room, sense, tier, vec3, Aabb, Raycast};
use serde_json::{json, Value};

fn opt_f(v: Option<&Value>) -> Option<f64> {
    v.filter(|x| !x.is_null() && !common::is_undef(x)).map(f)
}

fn v3(a: [f64; 3]) -> Value {
    json!([n(a[0]), n(a[1]), n(a[2])])
}

fn bx(v: &Value) -> Option<Aabb> {
    Some(Aabb { min: vec3(v.get("min"))?, max: vec3(v.get("max"))? })
}

fn find_json(fd: &sense::SenseFind) -> Value {
    json!({ "key": fd.key, "kind": fd.kind, "d": n(fd.d), "at": v3(fd.card.at), "w": n(fd.card.w), "h": n(fd.card.h) })
}

struct Fake {
    wall: Option<f64>,
}
impl Raycast for Fake {
    fn raycast_hit(&self, _o: [f64; 3], d: [f64; 3], len: f64, skip: Option<&str>) -> Option<f64> {
        if skip == Some("k") {
            return None;
        }
        let at = self.wall.map_or(f64::INFINITY, |w| w * (1.0 + 0.1 * d[1]));
        Some(if at < len { at } else { f64::INFINITY })
    }
}

struct FakeRoom {
    wall: Option<f64>,
    floor: f64,
    occupied_x: f64,
    ward_x: f64,
}
impl Raycast for FakeRoom {
    fn raycast_hit(&self, _o: [f64; 3], d: [f64; 3], len: f64, _skip: Option<&str>) -> Option<f64> {
        if d[1] == -1.0 {
            return Some(self.floor);
        }
        Some(match self.wall {
            Some(w) if w < len => w,
            _ => f64::INFINITY,
        })
    }
}
impl room::Room for FakeRoom {
    fn sphere_overlaps(&self, at: [f64; 3], r: f64) -> bool {
        at[0] > 12.0 + r
    }
    fn occupied(&self, at: [f64; 3], r: f64) -> bool {
        at[0] > self.occupied_x + 20.0 + r
    }
    fn warded(&self, at: [f64; 3]) -> bool {
        at[2] > self.ward_x + 25.0
    }
}

struct Ent(marks::FoeStats);
impl marks::FoeMarker for Ent {
    fn entity(&mut self) -> &mut marks::FoeStats {
        &mut self.0
    }
    fn promote_elite_foe(&mut self, _: bool, _: bool) -> bool {
        false
    }
    fn elite_traits(&mut self, _: f64) {}
    fn scale_super_foe(&mut self) {}
    fn apply_champion(&mut self, _: Option<f64>) {}
}

fn finds_of(v: &Value) -> Vec<sense::SenseFind> {
    v.as_array()
        .into_iter()
        .flatten()
        .map(|m| sense::SenseFind {
            key: m["key"].as_str().unwrap_or("").into(),
            kind: "use",
            d: f(&m["d"]),
            card: sense::Card { at: [0.0; 3], w: 1.0, h: 1.0 },
        })
        .collect()
}

fn mark_json(m: &sense::SenseMark) -> Value {
    json!({ "key": m.key, "at": v3(m.at), "w": n(m.w), "h": n(m.h), "rgb": v3(m.rgb), "gain": n(m.gain), "form": v3(m.form) })
}

#[test]
fn dungeon_matches_js() {
    common::run("dungeon", |func, a| {
        let out = match func {
            "senseTier" => json!(sense::sense_tier(a.first().filter(|v| !common::is_undef(v)))),
            "senseKind" => json!(sense::sense_kind(a[0].as_str()?, a[1].as_str())),
            "boxDistance" => json!(n(sense::box_distance(&bx(&a[0])?, vec3(Some(&a[1]))?))),
            "senseCard" => {
                let c = sense::sense_card(&bx(&a[0])?);
                json!({ "at": v3(c.at), "w": n(c.w), "h": n(c.h) })
            }
            "senseFlat" => {
                json!(sense::sense_flat(Some(&a[0]).filter(|v| !v.is_null()), Some(&a[1]).filter(|v| !v.is_null())))
            }
            "inPlainSight" => {
                let c = Fake { wall: opt_f(a.first()) };
                json!(sense::in_plain_sight(&c, vec3(Some(&a[2]))?, &bx(&a[3])?, a[1].as_str(), a[4] == json!(true)))
            }
            "senseFinds" => {
                let titles = a[2].clone();
                let unseen = a[3].as_array()?.clone();
                let name_of =
                    |k: &str| titles.get(k.split('#').next().unwrap_or("")).and_then(Value::as_str).map(String::from);
                let sees = |t: &Value| !unseen.contains(&t["key"]);
                let r = sense::sense_finds(Some(&a[0]), Some(&a[1]), &name_of, &sees, f(&a[4]), f(&a[5]) as usize);
                Value::Array(r.iter().map(find_json).collect())
            }
            "playerTriggers" => json!(sense::player_triggers(Some(&a[0]).filter(|v| !v.is_null()))),
            "isSecretMover" => {
                let chain: Vec<String> = a[1].as_array()?.iter().filter_map(|x| x.as_str().map(String::from)).collect();
                json!(sense::is_secret_mover(Some(&a[0]).filter(|v| !v.is_null()), &chain))
            }
            "senseSecrets" => {
                let chain: Vec<String> = a[1].as_array()?.iter().filter_map(|x| x.as_str().map(String::from)).collect();
                let unseen = a[3].as_array()?.clone();
                let r = sense::sense_secrets(
                    a[0].as_array()?,
                    &chain,
                    Some(&a[2]),
                    &|o| bx(&o["box"]),
                    &|o, _| !unseen.contains(&o["key"]),
                    f(&a[4]),
                    f(&a[5]) as usize,
                );
                Value::Array(r.iter().map(find_json).collect())
            }
            "senseRound" => {
                let r = sense::sense_round(&finds_of(&a[0]), &finds_of(&a[1]), f(&a[2]) as usize);
                let all: Vec<Value> = a[0].as_array()?.iter().chain(a[1].as_array()?).cloned().collect();
                // the JS answers the finds themselves: the first of each key in distance order
                let mut sorted = all.clone();
                sorted.sort_by(|x, y| f(&x["d"]).total_cmp(&f(&y["d"])));
                Value::Array(
                    r.iter()
                        .map(|fd| sorted.iter().find(|m| m["key"] == json!(fd.key)).cloned().unwrap_or(Value::Null))
                        .collect(),
                )
            }
            "senseMarks" => {
                let (x, y) = (a[0].as_array()?.clone(), a[1].as_array()?.clone());
                Value::Array(sense::sense_marks(
                    &x,
                    &y,
                    &|m: &Value| m["key"].as_str().unwrap_or(""),
                    f(&a[2]) as usize,
                ))
            }
            "sensePulse" => {
                let finds = [
                    ("a", "door", 1.0, [1.0, 2.0, 3.0], 1.0, 2.0),
                    ("b", "secret", 2.0, [0.0; 3], 0.5, 0.5),
                    ("c", "odd", 3.0, [0.0, 1.0, 0.0], 2.0, 2.0),
                ]
                .map(|(k, kind, d, at, w, h)| sense::SenseFind {
                    key: k.into(),
                    kind,
                    d,
                    card: sense::Card { at, w, h },
                });
                let mut p = sense::SensePulse::default();
                let mut out = vec![json!(p.lit(0.0)), json!(p.marks(0.0).len())];
                out.push(json!(p.pulse(10.0, &finds)));
                for t in [9.9, 10.0, 12.0, 14.5, 15.0, 15.9, 16.0, 17.0] {
                    let lit = p.lit(t);
                    let m: Vec<Value> = p.marks(t).iter().map(mark_json).collect();
                    out.push(json!([n(t), lit, m]));
                }
                out.push(json!(p.pulse(20.0, &finds)));
                out.push(json!(p.lit(20.0)));
                p.clear();
                out.push(json!(p.lit(20.0)));
                out.push(json!(p.marks(20.0).len()));
                Value::Array(out)
            }
            "wayWord" => json!(echo::way_word(f(&a[0]), f(&a[1]), f(&a[2]), a[3].as_str()?)),
            "isEchoMover" | "echoState" | "echoMoved" | "echoVerb" | "echoLine" => {
                let o = Some(&a[0]).filter(|v| !v.is_null());
                match func {
                    "isEchoMover" => json!(echo::is_echo_mover(o)),
                    "echoState" => json!(echo::echo_state(o)),
                    "echoMoved" => json!(echo::echo_moved(o, a[1].as_str()?)),
                    "echoVerb" => json!(echo::echo_verb(o)),
                    _ => json!(echo::echo_line(o, vec3(Some(&a[1]))?, vec3(Some(&a[2]))?)),
                }
            }
            "chainMovers" | "examineLine" => {
                let g = a[0].as_array()?.clone();
                let next = |i: usize| g.get(i).and_then(|o| o["next"].as_u64()).map(|x| x as usize);
                let mover = |i: usize| echo::is_echo_mover(g.get(i));
                let start = f(&a[1]) as usize;
                if func == "chainMovers" {
                    json!(echo::chain_movers(&next, &mover, start, echo::ECHO_CHAIN_MAX))
                } else {
                    json!(echo::examine_line(start, &next, &mover, &|i| g.get(i).and_then(|o| bx(&o["box"]))))
                }
            }
            "echoBook" => {
                let mut r = common::Xs128::new(99);
                let mut book = echo::EchoBook::new(4);
                let mut out = Vec::new();
                for i in 0..30 {
                    let i = i as f64;
                    out.push(json!(book.add(&format!("m{}", (r.next() * 7.0).floor()), [i, i * 2.0, -i])));
                    if i % 5.0 == 4.0 {
                        let taken: Vec<String> =
                            book.take(&mut |_, at| at[0] % 3.0 == 0.0).into_iter().map(|(k, _)| k).collect();
                        out.push(json!(taken));
                    }
                    out.push(json!(book.has("m3")));
                    out.push(Value::Array(book.points().into_iter().map(v3).collect()));
                    out.push(json!(book.size()));
                }
                book.clear();
                out.push(json!(book.size()));
                Value::Array(out)
            }
            "namedFoeLevelOf" => json!(n(marks::named_foe_level_of(f(&a[0]), f(&a[1])))),
            "allyLevelOf" => {
                let named = a[0]
                    .as_f64()
                    .or_else(|| a[0].as_str().filter(|s| ["NaN", "Inf", "-Inf", "-0"].contains(s)).map(|_| f(&a[0])));
                json!(n(marks::ally_level_of(named, f(&a[1]))))
            }
            "wearEliteDungeon" => {
                let hp = f(&a[0]);
                let mult = opt_f(a.get(1));
                let mut e = Ent(marks::FoeStats {
                    max_health: hp,
                    health: hp,
                    health_mult: mult,
                    damage_scale: None,
                    elite: false,
                    team: None,
                    mobile_team: None,
                });
                marks::wear_dungeon_marks(&mut e, &marks::DungeonMarks { elite: true, ..Default::default() });
                let s = e.0;
                json!({ "maxHealth": n(s.max_health), "health": n(s.health), "healthMult": s.health_mult.map(n), "damageScale": s.damage_scale.map(n), "elite": s.elite })
            }
            "dungeonRespawnMs" => {
                let k = &a[0];
                json!(n(respawn::dungeon_respawn_ms(
                    k["elite"] == json!(true),
                    k["wild"] == json!(true),
                    k["superTier"] == json!(true)
                )))
            }
            "dungeonRespawnMsAt" => json!(n(respawn::dungeon_respawn_ms_at(
                Some(&a[0]).filter(|v| !v.is_null()),
                a[1]["wild"] == json!(true)
            ))),
            "dungeonRespawnDue" => json!(respawn::dungeon_respawn_due(opt_f(a.first()), opt_f(a.get(1)), f(&a[2]))),
            "sweepRespawns" => {
                let b = |v: &Value| -> Vec<bool> {
                    v.as_array().into_iter().flatten().map(|x| x == &json!(true)).collect()
                };
                let (dead, due, ok) = (b(&a[0]), b(&a[1]), b(&a[2]));
                let mut got = Vec::new();
                let c = respawn::sweep_respawns(&dead, f(&a[3]), &mut |i| due[i], &mut |i| {
                    got.push(i);
                    ok[i]
                });
                json!([c, got])
            }
            "restAskDue" => {
                let mut asked = Vec::new();
                let out: Vec<bool> = [
                    ("a", 0.0),
                    ("a", 100.0),
                    ("b", 100.0),
                    ("a", 20000.0),
                    ("a", 39999.0),
                    ("b", 20100.0),
                    ("a", 40000.0),
                ]
                .iter()
                .map(|(w, t)| room::rest_ask_due(&mut asked, &w.to_string(), *t))
                .collect();
                json!(out)
            }
            "askedSpotStands" => {
                let rm = FakeRoom { wall: opt_f(a.get(3)), floor: f(&a[4]), occupied_x: f(&a[5]), ward_x: f(&a[6]) };
                let band = &a[1];
                match room::asked_spot_stands(
                    vec3(Some(&a[0]))?,
                    f(&band["minDistance"]),
                    f(&band["maxDistance"]),
                    vec3(Some(&a[2]))?,
                    &rm,
                ) {
                    Some(p) => json!({ "x": n(p[0]), "y": n(p[1]), "z": n(p[2]) }),
                    None => Value::Null,
                }
            }
            "dungeonTierText" => json!(tier::dungeon_tier_text(Some(&a[0]).filter(|v| !v.is_null()))),
            "tierShown" => json!(tier::tier_shown(a.first())),
            "tierPhrase" => json!(tier::tier_phrase(Some(&a[0]).filter(|v| !v.is_null()))),
            "tierText" => {
                let o = |t: &[(&str, &str)]| Value::Object(t.iter().map(|(k, v)| ((*k).into(), json!(v))).collect());
                json!([o(tier::DUNGEON_TIER_TEXT), o(tier::DUNGEON_SIZE_TEXT)])
            }
            "worldKey" => json!(dfo_travel::world::world_pixel_key(f(&a[0]) as i64, f(&a[1]) as i64)),
            "made" => {
                let id = f(&a[0]);
                json!([
                    ids::is_spawn_bay_id(id),
                    ids::spawn_bay_pixel(id).map(|p| json!([n(p[0]), n(p[1])])),
                    ids::is_spawn_world_id(id),
                    ids::lair_cell_of_id(id).map(n),
                    ids::capital_of_castle_id(id).map(n),
                    ids::is_abyss_id(id),
                    ids::made_dungeon_id(id),
                    ids::made_dungeon_whole(id),
                    ids::made_dungeon_borrowed(id)
                ])
            }
            _ => return None,
        };
        Some(Ok(out))
    });
}

/// A spawn and an abyss past the Bay, keyed by the world grid (TAMRIEL-WIDE): the id the JS's worldLaneMapId makes.
#[test]
fn world_lane_ids_past_the_bay() {
    for (px, py) in [(1400, 300), (1600, 900), (1200, 1100), (900, -400), (-300, 700)] {
        let key = dfo_travel::world::world_pixel_key(px, py);
        for lane in [0x380_i64, 0x600] {
            let id = ((((lane + (key >> 19)) << 20) | 0x80000 | (key & 0x7ffff)) as u32) as f64;
            assert!(ids::made_dungeon_id(id), "{px},{py} lane {lane}");
            assert_eq!(ids::is_abyss_id(id), lane == 0x600);
            assert!(ids::spawn_bay_pixel(id).is_none());
        }
    }
}

/// The host's own search tries again past a warded spot and stops at its bound.
#[test]
fn encounter_spot_in_retries_warded() {
    let mut k = 0;
    let got = room::encounter_spot_in(
        &mut || {
            k += 1;
            Some([k as f64, 0.0, 0.0])
        },
        &|p| p[0] < 3.0,
        12,
    );
    assert_eq!(got, Some([3.0, 0.0, 0.0]));
    assert_eq!(room::encounter_spot_in(&mut || None, &|_| false, 12), None);
}
