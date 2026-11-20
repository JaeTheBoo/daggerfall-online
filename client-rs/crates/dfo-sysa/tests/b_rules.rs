//! Part b's rule files against the real JS (conformance/sysa/b_rules.mjs): every case bit for bit. Draws the JS made
//! come in the case and are replayed in order.

mod common;

use std::cell::RefCell;

use common::{check, f, num};
use dfo_sysa::crew_hall::{self as crew, Enlist, RecruitNames};
use dfo_sysa::crown_hall::{self as crown, Faction, Piece};
use dfo_sysa::curse_repair::{infer_vampire_clan, lost_curse, LostCurse};
use dfo_sysa::daedra_summoning::{self as dae, CovenRoll, Daedra, Row, SummonAsk, Summoning};
use dfo_sysa::death_penalty::{self as dp, DeathPenalty};
use dfo_sysa::death_respawn::{self as dr, MapRow, Place, ReviveDeps, SafeHit};
use dfo_sysa::diseases::{self as dis, DiseaseSinks, HitDeps, HitRider};
use dfo_sysa::encounters::{self as enc, EncounterCtx, EnemyAlert, QuietNights, SpawnerArm};
use dfo_sysa::enemy_spells as es;
use dfo_sysa::heal_curse::{self as hc, Curse, CurseRite};
use dfo_sysa::health_status::{health_status_rows, UNWELL_LINE_TEXT};
use serde_json::{json, Map, Value};

fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}
fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn opt(v: &Value) -> Option<f64> {
    if v.is_null() {
        None
    } else {
        Some(f(v))
    }
}
fn arr(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}
fn nums(v: &Value) -> Vec<f64> {
    arr(v).iter().map(f).collect()
}
fn int_opt(v: &Value) -> Option<f64> {
    let x = f(v);
    (v.is_number() && x.is_finite() && x.trunc() == x).then_some(x)
}
/// The JS's draws, replayed; past their end a NaN, which no answer survives.
fn replay(v: &Value) -> impl FnMut() -> f64 {
    let d = nums(v);
    let mut i = 0;
    move || {
        i += 1;
        d.get(i - 1).copied().unwrap_or(f64::NAN)
    }
}

struct Names {
    bank: i64,
    names: RefCell<Vec<String>>,
}
impl RecruitNames for Names {
    fn name_bank_of_region(&self, _region: i64) -> i64 {
        self.bank
    }
    fn person_name(&self, _seed: u32, bank: i64, _gender: i64, _region: i64) -> String {
        assert_eq!(bank, self.bank);
        let mut n = self.names.borrow_mut();
        if n.is_empty() {
            String::new()
        } else {
            n.remove(0)
        }
    }
}

fn piece(p: &Option<Piece>) -> Value {
    p.as_ref()
        .map_or(Value::Null, |p| json!({ "pos": p.pos.map(num), "yawDeg": num(p.yaw_deg), "model": num(p.model) }))
}
/// The box room the JS casts against: walls at lo..hi, the floor gone where `open`.
fn box_ray(lo: [f64; 3], hi: [f64; 3], open: bool) -> impl Fn([f64; 3], [f64; 3], f64) -> f64 {
    move |o, d, max| {
        let mut best = f64::INFINITY;
        for k in 0..3 {
            if d[k] == 0.0 {
                continue;
            }
            for (plane, is_floor) in [(lo[k], k == 1), (hi[k], false)] {
                if is_floor && open {
                    continue;
                }
                let t = (plane - o[k]) / d[k];
                if t > 1e-9 && t <= max && t < best {
                    best = t;
                }
            }
        }
        best
    }
}
fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

fn daedra_named(n: &str) -> Option<&'static Daedra> {
    dae::DAEDRA.iter().find(|d| d.name == n)
}
fn daedra_row(d: Option<&Daedra>) -> Value {
    d.map_or(
        Value::Null,
        |d| json!({ "factionId": d.faction_id, "quest": d.quest, "dayOfYear": d.day_of_year, "name": d.name }),
    )
}
fn row_in(v: &Value) -> Row {
    match v {
        Value::String(t) => Row { text: t.clone(), center: false, plain: true },
        _ => Row { text: s(&v["text"]).to_string(), center: b(&v["center"]), plain: false },
    }
}
fn row_out(r: &Row) -> Value {
    if r.plain {
        json!(r.text)
    } else {
        json!({ "text": r.text, "center": r.center })
    }
}

fn map_row(v: &Value) -> Option<MapRow> {
    (!v.is_null()).then(|| MapRow {
        location_type: opt(&v["locationType"]),
        dungeon_type: opt(&v["dungeonType"]),
        longitude: f(&v["longitude"]),
        latitude: f(&v["latitude"]),
    })
}
fn table(v: &Value) -> Vec<Option<MapRow>> {
    arr(v).iter().map(map_row).collect()
}
fn px(p: [f64; 2]) -> Value {
    json!({ "x": num(p[0]), "y": num(p[1]) })
}
fn hit(h: &Option<SafeHit>) -> Value {
    h.as_ref().map_or(
        Value::Null,
        |h| json!({ "kind": h.kind, "locationIndex": h.location_index, "mapPixel": px(h.map_pixel) }),
    )
}
fn at2(v: &Value) -> [f64; 2] {
    [f(&v[0]), f(&v[1])]
}

#[derive(Default)]
struct Log(Vec<Value>);
impl DiseaseSinks for Log {
    fn hurt(&mut self, n: f64) {
        self.0.push(json!(["hurt", num(n)]));
    }
    fn drain_fatigue(&mut self, n: f64) {
        self.0.push(json!(["fat", num(n)]));
    }
    fn drain_magicka(&mut self, n: f64) {
        self.0.push(json!(["spl", num(n)]));
    }
}
/// src/systems/spellcast.js savingThrow for a target with no elemental resistance: `[immune, chance]` from savingChance.
fn saving(save: &Value) -> impl FnMut(&Value, &mut dyn FnMut() -> f64) -> f64 {
    let (immune, saving) = (b(&save[0]), f(&save[1]));
    move |_t, rolls| {
        if immune {
            return 0.0;
        }
        let roll = 1.0 + (rolls() * 100.0).floor();
        let mut percent = 100.0;
        if roll <= saving {
            percent = if saving - 20.0 <= roll { 100.0 - 5.0 * (saving - roll) } else { 0.0 };
        }
        percent.clamp(0.0, 100.0)
    }
}

fn ctx(c: &Value) -> EncounterCtx {
    let fauna = c["fauna"].as_array().map(|a| [f(&a[0]) as i64, f(&a[1]) as i64, f(&a[2]) as i64]);
    EncounterCtx {
        underwater: b(&c["underwater"]),
        dungeon_type: opt(&c["dungeonType"]),
        building_type: opt(&c["buildingType"]),
        climate_index: opt(&c["climateIndex"]),
        fauna,
        in_location_rect: b(&c["inLocationRect"]),
        is_day: b(&c["isDay"]),
        player_level: opt(&c["playerLevel"]),
        table: c["table"].as_array().map(|t| t.iter().map(|x| f(x) as i64).collect()),
        inside: b(&c["inside"]),
        in_dungeon: b(&c["inDungeon"]),
        is_resting: b(&c["isResting"]),
        enemy_alert_active: b(&c["enemyAlertActive"]),
        game_minutes: f(&c["gameMinutes"]),
        sky_minutes: opt(&c["skyMinutes"]),
        prevent_enemy_spawns: b(&c["preventEnemySpawns"]),
        rest_asks: opt(&c["restAsks"]),
    }
}
fn arm(a: &SpawnerArm) -> (f64, f64, bool) {
    (a.min_distance, a.max_distance, a.line_of_sight_check)
}

#[test]
fn b_rules() {
    check("b_rules.json", 1600, |name, a| match name {
        // ---- crewHall
        "hireCharge" => num(crew::hire_charge(f(&a[0]), f(&a[1]))),
        "recruitDay" => num(crew::recruit_day(s(&a[0]))),
        "recruitFee" => num(crew::recruit_fee(crew::grade_of(s(&a[0])), s(&a[1]))),
        "recruitsOf" => {
            let serving: Vec<String> = arr(&a[3]).iter().map(|v| s(v).to_string()).collect();
            let names = Names {
                bank: f(&a[4]) as i64,
                names: RefCell::new(arr(&a[5]).iter().map(|v| s(v).to_string()).collect()),
            };
            let region = int_opt(&a[2]).map(|r| r as i64);
            let got = crew::recruits_of(f(&a[0]), f(&a[1]), region, &serving, &names);
            json!(got
                .iter()
                .map(|r| json!({
                    "id": r.id, "name": r.name, "gender": r.gender, "sex": r.sex, "mobile": r.mobile,
                    "className": r.class_name, "grade": r.grade, "gradeLabel": r.grade_label, "trade": r.trade,
                    "fights": r.fights, "boardings": r.boardings, "fee": r.fee, "lift": r.lift, "line": r.line
                }))
                .collect::<Vec<_>>())
        }
        "enlistPlan" => match crew::enlist_plan(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3])) {
            Enlist::Ok { crew, raise } => json!({ "ok": true, "full": false, "crew": num(crew), "raise": num(raise) }),
            Enlist::No { full, why } => json!({ "ok": false, "full": full, "why": why }),
        },
        "releasePlan" => match crew::release_plan(f(&a[0])) {
            Ok(c) => json!({ "ok": true, "crew": num(c) }),
            Err((c, why)) => json!({ "ok": false, "crew": num(c), "why": why }),
        },
        "isRecruitTrade" => json!(crew::is_recruit_trade(s(&a[0]))),
        "crewText" => json!([
            crew::crew_signed("Ann", "Cook", "the Gull"),
            crew::crew_swapped("Ann", "Cook", "the Gull", "Bo"),
            crew::crew_short(1234567.0),
            crew::crew_short(180.0),
            crew::crew_paid_off("Ann", "the Gull"),
            crew::crew_stepped_up("Ann", "the Gull", "Bo"),
            crew::crew_same_name("Ann"),
            crew::crew_ashore("Ann"),
            crew::CREW_HALL_TEXT_GONE,
            crew::CREW_HALL_TEXT_NEW_DAY,
            crew::CREW_HALL_TEXT_LAST_MAN,
            crew::CREW_HALL_TEXT_FULL,
            crew::CREW_HALL_TEXT_NO_PLACE,
            crew::CREW_HALL_TEXT_NO_CREW,
            crew::CREW_HALL_TEXT_FIGHTING,
            crew::CREW_HALL_TEXT_NO_SHIP,
            crew::CREW_HALL_TEXT_NO_SEA,
        ]),
        // ---- crownHall
        "crownRulerFactionId" => {
            let dict: Vec<Faction> = arr(&a[0])
                .iter()
                .map(|x| Faction {
                    id: f(&x["id"]),
                    kind: f(&x["type"]),
                    region: f(&x["region"]),
                    children: nums(&x["children"]),
                })
                .collect();
            crown::crown_ruler_faction_id(&dict, int_opt(&a[1])).map_or(Value::Null, num)
        }
        "crownHallPlan" => {
            let ray = box_ray(v3(&a[0]), v3(&a[1]), b(&a[2]));
            crown::crown_hall_plan(v3(&a[3]), &ray).map_or(Value::Null, |p| {
                json!({
                    "floor": num(p.floor),
                    "banners": p.banners.iter().map(|x| json!({ "top": x.top.map(num), "right": x.right.map(num), "out": x.out.map(num) })).collect::<Vec<_>>(),
                    "board": piece(&p.board),
                    "chest": piece(&p.chest),
                })
            })
        }
        "crownRulerHere" => {
            let ids: Vec<Option<f64>> = arr(&a[0]).iter().map(opt).collect();
            let prov = b(&a[2]);
            json!(crown::crown_ruler_here(&ids, opt(&a[1]), &|_| prov))
        }
        "crownText" => json!([
            crown::CROWN_HALL_TEXT_BOARD,
            crown::CROWN_HALL_TEXT_CHEST,
            crown::crown_chest_shut("Mages"),
            crown::crown_chest_shut("")
        ]),
        // ---- daedraSummoning
        "summonsByName" => json!(dae::summons_by_name(f(&a[0]), opt(&a[1]), b(&a[2]))),
        "PRINCES_BY_NAME" => json!(dae::princes_by_name().iter().map(|d| d.name).collect::<Vec<_>>()),
        "summonQuestionRows" => {
            let rows: Vec<Row> = arr(&a[0]).iter().map(row_in).collect();
            json!(dae::summon_question_rows(&rows).iter().map(row_out).collect::<Vec<_>>())
        }
        "summoningCost" => num(dae::summoning_cost(f(&a[0]))),
        "summoningChance" => num(dae::summoning_chance(f(&a[0]), f(&a[1]))),
        "daedraForSummoner" => {
            let before = &a[4];
            let mut st = CovenRoll { index: opt(&before["daedraSummonIndex"]), day: opt(&before["daedraSummonDay"]) };
            let mut r = replay(&a[5]);
            let got = dae::daedra_for_summoner(f(&a[0]), opt(&a[1]), f(&a[2]), f(&a[3]), &mut st, &mut r);
            let state = if before.is_null() {
                Value::Null
            } else {
                let mut o = Map::new();
                if let Some(i) = st.index {
                    o.insert("daedraSummonIndex".into(), num(i));
                }
                if let Some(d) = st.day {
                    o.insert("daedraSummonDay".into(), num(d));
                }
                Value::Object(o)
            };
            json!([daedra_row(got), state])
        }
        "weatherBonus" => num(dae::weather_bonus(a[0].as_str().and_then(daedra_named), b(&a[1]), b(&a[2]))),
        "attemptSummoning" => {
            let Some(d) = daedra_named(s(&a[0])) else { return Value::Null };
            let (rep, summoned, offers) = (f(&a[6]), b(&a[7]), b(&a[8]));
            let ask = SummonAsk {
                daedra: d,
                summoner_rep: f(&a[1]),
                summoner_guild_group: opt(&a[2]),
                gold: f(&a[3]),
                daedra_rep: &|_| rep,
                has_summoned: &|_| summoned,
                offer_quest: &|_| offers,
                raining: b(&a[4]),
                storming: b(&a[5]),
            };
            match dae::attempt_summoning(&ask, &mut replay(&a[9])) {
                Summoning::Poor { cost } => json!({ "kind": "poor", "cost": cost }),
                Summoning::Failed { cost, daedra, chance, roll, spawn_foes } => json!({
                    "kind": "failed", "cost": cost, "daedra": daedra.name, "chance": chance, "roll": roll, "spawnFoes": spawn_foes
                }),
                Summoning::Greeting { daedra, cost, text_id } => {
                    json!({ "kind": "greeting", "daedra": daedra.name, "cost": cost, "textId": text_id })
                }
                Summoning::NoQuest { daedra, cost, quest } => {
                    json!({ "kind": "noQuest", "daedra": daedra.name, "cost": cost, "quest": quest })
                }
                Summoning::Quest { daedra, cost, quest, flag } => {
                    json!({ "kind": "quest", "daedra": daedra.name, "cost": cost, "quest": quest, "flag": flag })
                }
            }
        }
        "noQuestText" => json!(dae::no_quest_text(s(&a[0]))),
        // ---- deathPenalty
        "deathGoldLoss" => num(dp::death_gold_loss(f(&a[0]))),
        "deathPenaltyText" => json!(dp::death_penalty_text(f(&a[0]))),
        "deathPenaltyLine" => json!(dp::death_penalty_line(f(&a[0]), f(&a[1]))),
        "deathPenaltyRun" => {
            let mut st = DeathPenalty::default();
            json!(arr(&a[0])
                .iter()
                .map(|op| {
                    let arg = &op[1];
                    match s(&op[0]) {
                        "state" => {
                            st.state_loss(opt(arg));
                            Value::Null
                        }
                        "stated" => st.stated().map_or(Value::Null, num),
                        "home" => {
                            st.set_home(arg.as_u64());
                            Value::Null
                        }
                        "left" => {
                            st.home_left(arg.as_u64().unwrap_or(u64::MAX));
                            Value::Null
                        }
                        "held" => json!(st.home_held()),
                        "told" => json!(st.change_told(arg, 0.0)),
                        "shown" => num(st.loss_shown(f(arg))),
                        _ => {
                            let (lost, purse) = st.apply(f(&arg[0]), b(&arg[1]), 0.0);
                            json!([num(lost), num(purse)])
                        }
                    }
                })
                .collect::<Vec<_>>())
        }
        // ---- deathRespawn
        "nearestSafeLocation" => {
            let reject = |h: &SafeHit| h.kind != "temple";
            let accept: Option<&dyn Fn(&SafeHit) -> bool> = if b(&a[2]) { Some(&reject) } else { None };
            hit(&dr::nearest_safe_location(&table(&a[0]), at2(&a[1]), accept))
        }
        "undergroundWakeSpot" => {
            let (kind, p) = dr::underground_wake_spot(&table(&a[0]), at2(&a[1]));
            json!({ "kind": kind, "mapPixel": px(p) })
        }
        "nearestSafeLocationAnywhere" => {
            let regions: Vec<Vec<Option<MapRow>>> = arr(&a[0]).iter().map(table).collect();
            hit(&dr::nearest_safe_location_anywhere(&regions, at2(&a[1]), None))
        }
        "nearestSafePlace" => {
            let lists: Vec<Vec<Place>> = arr(&a[0])
                .iter()
                .map(|l| {
                    arr(l)
                        .iter()
                        .map(|p| Place {
                            location_type: opt(&p["type"]).or_else(|| opt(&p["locationType"])),
                            dungeon_type: opt(&p["dungeonType"]),
                            px: f(&p["px"]),
                            py: f(&p["py"]),
                        })
                        .collect()
                })
                .collect();
            let reject = |h: &SafeHit| h.kind != "city";
            let accept: Option<&dyn Fn(&SafeHit) -> bool> = if b(&a[2]) { Some(&reject) } else { None };
            dr::nearest_safe_place(&lists, at2(&a[1]), accept)
                .map_or(Value::Null, |(h, l, k)| json!([hit(&Some(h)), [l, k]]))
        }
        "respawnFlavorText" => json!(dr::respawn_flavor_text(s(&a[0]), f(&a[1]))),
        "respawnHealth" => num(dr::respawn_health(f(&a[0]))),
        "undergroundWakeText" => json!(dr::underground_wake_text(s(&a[0]))),
        "endLethalDrains" | "endDeathHolds" | "endLethalExposure" => {
            let mut e = a[0].clone();
            let got = match name {
                "endLethalDrains" => dr::end_lethal_drains(&mut e),
                "endDeathHolds" => dr::end_death_holds(&mut e),
                _ => dr::end_lethal_exposure(&mut e),
            };
            json!([got, e])
        }
        "reviveForPlay" => {
            let mut e = a[0].clone();
            let mf = f(&a[2]);
            let res = dr::revive_for_play(
                &mut e,
                b(&a[1]),
                ReviveDeps {
                    lift_zeroed_stats: &mut |_| Vec::new(),
                    max_fatigue: &|_| mf,
                    skip_dead_minutes: &mut |_| false,
                },
            );
            json!([{
                "revived": res.revived, "cleared": res.cleared, "exposure": res.exposure, "lifted": res.lifted,
                "skipped": res.skipped, "released": res.released
            }, e])
        }
        // ---- curseRepair
        "inferVampireClan" => num(infer_vampire_clan(&arr(&a[0]).iter().map(opt).collect::<Vec<_>>())),
        "repairLostCurses" => match lost_curse(&a[0], f(&a[1])) {
            Some(LostCurse::Vampirism { clan }) => json!(["vampirism", clan]),
            Some(LostCurse::Lycanthropy { strain }) => json!(["lycanthropy", strain]),
            None => Value::Null,
        },
        // ---- healCurse
        "healCursePrice" => num(hc::heal_curse_price(f(&a[0]), f(&a[1]))),
        "curseOf" => curse(&hc::curse_of(&a[0])),
        "bearsCurse" => json!(hc::bears_curse(&a[0])),
        "healCurseOffer" => match hc::heal_curse_offer(&a[0], f(&a[1]), f(&a[2])) {
            CurseRite::Offer { cost, curse: c } => json!({ "kind": "offer", "cost": cost, "curse": curse(&c) }),
            _ => json!({ "kind": "none" }),
        },
        "healCursePaid" => match hc::heal_curse_paid(&a[0], f(&a[1]), f(&a[2]), f(&a[3])) {
            CurseRite::NotEnoughGold { cost } => json!({ "kind": "notEnoughGold", "cost": cost }),
            CurseRite::Lifted { cost } => json!({ "kind": "lifted", "cost": cost }),
            _ => json!({ "kind": "none" }),
        },
        "healCurseText" => {
            let c = Curse { vampire: b(&a[0]["vampire"]), were: b(&a[0]["were"]), blood: f(&a[0]["blood"]) as usize };
            let cost = f(&a[1]);
            json!([
                hc::heal_curse_offer_text(cost, &c),
                hc::heal_curse_poor_text(cost),
                hc::HEAL_CURSE_TEXT_NONE,
                hc::HEAL_CURSE_TEXT_LIFTED
            ])
        }
        // ---- diseases
        "DISEASE_DATA" => json!(dis::DISEASE_DATA
            .iter()
            .map(|d| {
                let mut o = Map::new();
                for (k, v) in ["STR", "INT", "WIL", "AGI", "END", "PER", "SPD", "LUC"].iter().zip(d.stats) {
                    o.insert(k.to_string(), json!(v));
                }
                for (k, v) in [
                    ("HEA", d.hea),
                    ("FAT", d.fat),
                    ("SPL", d.spl),
                    ("minDamage", d.min_damage),
                    ("maxDamage", d.max_damage),
                    ("daysOfSymptomsMin", d.days_min),
                    ("daysOfSymptomsMax", d.days_max),
                ] {
                    o.insert(k.into(), json!(v));
                }
                Value::Object(o)
            })
            .collect::<Vec<_>>()),
        "DISEASE_NAMES" => json!(dis::DISEASE_NAMES),
        "diseaseLists" => {
            json!([dis::DISEASE_LIST_A.to_vec(), dis::DISEASE_LIST_B.to_vec(), dis::DISEASE_LIST_C.to_vec()])
        }
        "CLASSIC_HIT_ARM" => {
            let mut o = Map::new();
            for c in 0..200 {
                let arm = dis::classic_hit_arm(f64::from(c));
                if arm != 0 {
                    o.insert(c.to_string(), json!(arm));
                }
            }
            Value::Object(o)
        }
        "startDisease" => {
            let mut t = a[0].clone();
            let got = dis::start_disease(&mut t, f(&a[1]) as i64, f(&a[2]), &mut replay(&a[5]), b(&a[3]), b(&a[4]));
            json!([got, t])
        }
        "updateDiseases" => {
            let mut t = a[0].clone();
            let mut log = Log::default();
            let alerts = dis::update_diseases(&mut t, f(&a[1]), &mut log, &mut replay(&a[2]));
            json!([alerts, log.0, t])
        }
        "diseaseCounts" => json!([
            dis::disease_count(&a[0]),
            dis::curable_disease_count(&a[0]),
            arr(&a[0]["activeEffects"]).iter().map(dis::disease_incubating).collect::<Vec<_>>()
        ]),
        "inflictDisease" => {
            let mut t = a[0].clone();
            let list: Vec<i64> = nums(&a[1]).iter().map(|x| *x as i64).collect();
            let got = dis::inflict_disease(&mut t, &list, 77.0, &mut replay(&a[4]), &mut saving(&a[2]), b(&a[3]));
            json!([got.map(|(d, _)| d), t])
        }
        "runMonsterHitArm" => {
            let mut t = a[1].clone();
            let mut log = Log::default();
            let rider = dis::run_monster_hit_arm(
                f(&a[0]) as u8,
                &mut t,
                9.0,
                HitDeps {
                    current_day: 50.0,
                    rolls: &mut replay(&a[4]),
                    sinks: &mut log,
                    saving_throw: &mut saving(&a[2]),
                    immune: b(&a[3]),
                },
            );
            let rider = match rider {
                HitRider::ReadySpell(n) => json!([["spell", n]]),
                HitRider::Infection(k) => json!([["infection", k]]),
                _ => json!([]),
            };
            json!([rider, log.0, t])
        }
        // ---- healthStatus
        "healthStatusRows" => {
            let shape = s(&a[1]).to_string();
            let rows = move |id: f64| -> Vec<Value> {
                let t = format!("row {}", dfo_sysa::js::num_str(id));
                match shape.as_str() {
                    "plain" => vec![json!(t)],
                    "none" => Vec::new(),
                    _ => vec![json!({ "text": t, "center": true })],
                }
            };
            json!(health_status_rows(&a[0], &rows, UNWELL_LINE_TEXT))
        }
        // ---- encounters
        "ENCOUNTER_TABLES" => json!(enc::ENCOUNTER_TABLES.iter().map(|t| t.to_vec()).collect::<Vec<_>>()),
        "timeForSpawn" => json!(enc::time_for_spawn(f(&a[0]))),
        "rolls" => {
            let r = f(&a[0]);
            json!([
                num(enc::roll_location_night(r)),
                num(enc::roll_wilderness_day(r)),
                num(enc::roll_wilderness_night(r)),
                num(enc::roll_dungeon(true, r)),
                num(enc::roll_dungeon(false, r))
            ])
        }
        "resolveEncounterTableIndex" => json!(enc::resolve_encounter_table_index(&ctx(&a[0]))),
        "chooseRandomEnemy" => json!(enc::choose_random_enemy(&ctx(&a[0]), &mut replay(&a[1]))),
        "intermittentEnemySpawn" => {
            let c = ctx(&a[0]);
            let mut r = replay(&a[2]);
            let mut q = QuietNights::default();
            let got = if b(&a[1]) {
                q.quiet(|q| enc::intermittent_enemy_spawn(&c, q, &mut r))
            } else {
                enc::intermittent_enemy_spawn(&c, &q, &mut r)
            };
            got.map_or(Value::Null, |sp| {
                let (lo, hi, los) = arm(&sp.arm);
                json!({ "mobileType": sp.mobile_type, "minDistance": lo, "maxDistance": hi, "lineOfSightCheck": los })
            })
        }
        "passiveGuardSpawns" => json!(enc::passive_guard_spawns(f(&a[0]), f(&a[1]), &mut replay(&a[2]))),
        "enemyAlert" => {
            let mut al = EnemyAlert::default();
            json!(arr(&a[0])
                .iter()
                .map(|op| {
                    if s(&op[0]) == "set" {
                        al.set(b(&op[1]), f(&op[2]));
                    } else {
                        al.decay(f(&op[2]));
                    }
                    json!([al.active, al.last_time.map_or(Value::Null, num)])
                })
                .collect::<Vec<_>>())
        }
        "foes" => {
            let foes = arr(&a[0]);
            let feet = a[3].as_array().map(|_| v3(&a[3]));
            json!([
                enc::are_enemies_nearby(&foes, b(&a[1]), b(&a[2])),
                enc::fight_near(&foes, feet),
                foes.iter().map(enc::foe_hostile).collect::<Vec<_>>(),
                foes.iter().map(enc::foe_alerted).collect::<Vec<_>>()
            ])
        }
        // ---- enemySpells
        "MONSTER_SPELL_LISTS" => {
            Value::Object(es::MONSTER_SPELL_LISTS.iter().map(|(id, l)| (id.to_string(), json!(l))).collect())
        }
        "ENEMY_CLASS_SPELLS" => json!(es::ENEMY_CLASS_SPELLS),
        "SPELL_CAST_SOUND" => json!(es::SPELL_CAST_SOUND),
        "enemySpellIndices" => {
            let lvl = (!a[1].is_null()).then_some(&a[1]);
            json!(es::enemy_spell_indices(Some(&a[0]), lvl, &[]))
        }
        "setEnemySpells" => {
            let mut e = a[0].clone();
            let list: Vec<u32> = nums(&a[1]).iter().map(|x| *x as u32).collect();
            es::set_enemy_spells(&mut e, &list, &|n| {
                (n != 0x99).then(|| json!({ "index": n, "name": format!("spell {n}") }))
            });
            e
        }
        "enemySpellIndicesBook" => {
            let book = |e: &Value, level: &Value| (f(&e["careerIndex"]) == 2.0).then(|| vec![f(level) as u32, 7]);
            json!(es::enemy_spell_indices(Some(&a[0]), None, &[&book]))
        }
        other => panic!("unknown case {other}"),
    });
}

fn curse(c: &Curse) -> Value {
    json!({ "vampire": c.vampire, "were": c.were, "blood": c.blood })
}
