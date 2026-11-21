//! Replays `conformance/fixtures/arena-arena/*.json` (written by `conformance/arena-arena.fixture.mjs` from the JS) and
//! compares every answer, numbers bit for bit.

use dfo_arena::arena::board::{self as bd, BoardIn};
use dfo_arena::arena::book as bk;
use dfo_arena::arena::bout::{self as bo, Blow, NewBout};
use dfo_arena::arena::crowd::{self as cr, CrowdFighter, Cue, Seat, SideOf};
use dfo_arena::arena::fighters as fi;
use dfo_arena::arena::herald::{self as he, HeraldIn};
use dfo_arena::arena::ladder::{self as la, HallChampion, Opp, SeededRng};
use dfo_arena::arena::league::{self as lg, AfterBout, Points};
use dfo_arena::arena::moves as mv;
use dfo_arena::arena::replay::{self as rp, NextIn, RecFighter};
use dfo_arena::arena::scenes::{self as sc, HudIn};
use dfo_arena::arena::small::{self as sm, QuiverItem, QuiverMark, Sound};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::collections::HashMap;

// ---- the fixture's numbers ------------------------------------------------------------------------------------------
fn hex(x: f64) -> Value {
    json!({ "$f": format!("{:016x}", x.to_bits()) })
}
/// A Rust answer as the fixture writes numbers: an integer plain, anything else its bits.
fn norm(v: Value) -> Value {
    match v {
        Value::Number(n) => {
            if n.is_i64() || n.is_u64() {
                Value::Number(n)
            } else {
                let x = n.as_f64().unwrap_or(f64::NAN);
                if x.fract() == 0.0 && !(x == 0.0 && x.is_sign_negative()) && x.abs() <= 9_007_199_254_740_992.0 {
                    json!(x as i64)
                } else {
                    hex(x)
                }
            }
        }
        Value::Array(a) => Value::Array(a.into_iter().map(norm).collect()),
        Value::Object(o) => Value::Object(o.into_iter().map(|(k, v)| (k, norm(v))).collect()),
        v => v,
    }
}
fn bits_of(v: &Value) -> Option<f64> {
    let h = v.get("$f")?.as_str()?;
    u64::from_str_radix(h, 16).ok().map(f64::from_bits)
}
/// A fixture argument as a number.
fn f(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::Null => f64::NAN,
        v => bits_of(v).unwrap_or(f64::NAN),
    }
}
fn i(v: &Value) -> i64 {
    f(v) as i64
}
fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}
fn opt_i(v: &Value) -> Option<i64> {
    if v.is_null() {
        None
    } else {
        Some(i(v))
    }
}
fn opt_s(v: &Value) -> Option<&str> {
    v.as_str()
}
/// A fixture value as JSON a struct reads: each `{"$f"}` its number (a non-finite one null).
fn unhex(v: &Value) -> Value {
    match v {
        Value::Object(o) if o.contains_key("$f") => {
            let x = bits_of(v).unwrap_or(f64::NAN);
            serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number)
        }
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), unhex(v))).collect()),
        Value::Array(a) => Value::Array(a.iter().map(unhex).collect()),
        v => v.clone(),
    }
}
fn de<T: DeserializeOwned>(v: &Value) -> T {
    serde_json::from_value(unhex(v)).unwrap_or_else(|e| panic!("fixture input does not read: {e}: {v}"))
}
fn to<T: Serialize>(x: T) -> Value {
    serde_json::to_value(x).expect("serialize")
}

/// Where the two first differ, or None. A Rust null stands for a JS NaN or infinity (serde_json writes no
/// non-finite number); a missing key and a null are the same answer.
fn diff(path: &str, rs: &Value, js: &Value) -> Option<String> {
    match (rs, js) {
        (Value::Null, j) if bits_of(j).is_some_and(|x| !x.is_finite()) => None,
        (Value::Object(a), Value::Object(b)) => {
            for (k, bv) in b {
                let av = a.get(k).unwrap_or(&Value::Null);
                if let Some(d) = diff(&format!("{path}.{k}"), av, bv) {
                    return Some(d);
                }
            }
            for (k, av) in a {
                if !b.contains_key(k) && !av.is_null() {
                    return Some(format!("{path}.{k}: rust has {av}, js has none"));
                }
            }
            None
        }
        (Value::Array(a), Value::Array(b)) => {
            if a.len() != b.len() {
                return Some(format!("{path}: rust len {} js len {}\n rust {rs}\n js {js}", a.len(), b.len()));
            }
            a.iter().zip(b).enumerate().find_map(|(n, (x, y))| diff(&format!("{path}[{n}]"), x, y))
        }
        (a, b) if a == b => None,
        (a, b) => Some(format!("{path}: rust {a} js {b}")),
    }
}

fn cases(name: &str) -> Vec<Value> {
    let p = format!("{}/../../conformance/fixtures/arena-arena/{name}.json", env!("CARGO_MANIFEST_DIR"));
    let t = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{p}: {e} (run node conformance/arena-arena.fixture.mjs)"));
    serde_json::from_str::<Vec<Value>>(&t).expect("fixture json")
}
/// The calls whose fixture holds a case the JS throws on (a board with no rows) where the port answers instead,
/// and the most such cases one file may hold.
const JS_THROWS: [&str; 1] = ["boardsPageOnline"];
const JS_THROWS_MAX: usize = 1;
fn run(name: &str, mut call: impl FnMut(&str, &[Value]) -> Option<Value>) {
    let list = cases(name);
    let mut bad = Vec::new();
    let mut n = 0;
    let mut thrown = 0;
    for c in &list {
        let fname = c["f"].as_str().unwrap_or("");
        let args = c["a"].as_array().cloned().unwrap_or_default();
        let Some(rs) = call(fname, &args) else { panic!("{name}: no Rust call for {fname}") };
        n += 1;
        // the JS throws on this input; the port answers without panicking, which is all there is to compare
        if c["out"].get("$throw").is_some() && rs.get("$throw").is_none() {
            assert!(JS_THROWS.contains(&fname), "{name}: the JS throws on a {fname} case no one has looked at");
            thrown += 1;
            continue;
        }
        if let Some(d) = diff(fname, &norm(rs), &c["out"]) {
            bad.push(format!("{fname}({}): {d}", Value::Array(args.clone())));
        }
    }
    assert!(
        bad.is_empty(),
        "{name}: {} of {n} cases differ; first:\n{}",
        bad.len(),
        bad.iter().take(6).cloned().collect::<Vec<_>>().join("\n")
    );
    assert!(n > 0, "{name}: no cases");
    assert!(thrown <= JS_THROWS_MAX, "{name}: {thrown} of {n} cases are JS throws");
}

/// The fixture's stub of Daggerfall's name generator: its seed, bank and gender.
fn names() -> impl FnMut(u32, i64, i64) -> String {
    |seed, bank, gender| format!("{}{seed}:{bank}:{gender}", if bank == fi::BANK_MONSTER1 { "M" } else { "P" })
}
fn die(seed: &Value) -> impl FnMut() -> f64 {
    let mut r = SeededRng::new(la::to_u32(f(seed)));
    move || r.next()
}
fn ladder(v: &Value) -> la::ArenaLadder {
    la::arena_ladder_restore(&unhex(v))
}
fn league(v: &Value) -> lg::ArenaLeague {
    lg::arena_league_restore(&unhex(v))
}
fn book(v: &Value) -> bk::ArenaBook {
    bk::book_restore(&unhex(v))
}
fn ex_at(hour: &Value) -> Option<la::Exhibition> {
    if hour.is_null() {
        None
    } else {
        la::exhibition_for(f(hour))
    }
}

#[test]
fn arena_ladder() {
    run("ladder", |name, a| {
        Some(match name {
            "newArenaLadder" => to(la::new_arena_ladder()),
            "arenaLadderRestore" => to(ladder(&a[0])),
            "arenaLadderSnapshot" => to(la::arena_ladder_snapshot(&unhex(&a[0]))),
            "nextLadderBout" => to(la::next_ladder_bout(&ladder(&a[0]))),
            "ladderTitle" => to(la::ladder_title(&ladder(&a[0]))),
            "ladderTitles" => to(la::ladder_titles(&ladder(&a[0]))),
            "practiceBout" => to(la::practice_bout(&ladder(&a[0]))),
            "ladderAfter" => to(la::ladder_after(&ladder(&a[0]), b(&a[1]), s(&a[2]), f(&a[3]))),
            "hallOfChampions" => to(la::hall_of_champions(&ladder(&a[0]), s(&a[1]), &de::<Vec<HallChampion>>(&a[2]))),
            "exhibitionFor" => to(la::exhibition_for(f(&a[0]))),
            "nextExhibitionHour" => to(la::next_exhibition_hour(f(&a[0]))),
            "arenaHash" => to(la::arena_hash(f(&a[0]), f(&a[1]))),
            "seededRng" => {
                let mut r = la::seeded_rng(f(&a[0]));
                to((0..8).map(|_| r.next()).collect::<Vec<_>>())
            }
            "enemyDisplayName" => to(la::enemy_display_name(i(&a[0]))),
            "playerMobileOf" => to(rp::player_mobile_of(opt_s(&a[0]))),
            _ => return None,
        })
    });
}

#[test]
fn arena_fighters() {
    let mut draw = names();
    run("fighters", |name, a| {
        Some(match name {
            "fighterIdentity" => to(fi::fighter_identity(f(&a[0]), i(&a[1]), i(&a[2]), &mut draw)),
            "boutMarks" => {
                let per: Vec<usize> =
                    a[1].as_array().map(|x| x.iter().map(|v| i(v) as usize).collect()).unwrap_or_default();
                to(fi::bout_marks(i(&a[0]) as usize, &per))
            }
            "boutGateOf" => to(fi::bout_gate_of([f(&a[0][0]), f(&a[0][1])])),
            _ => return None,
        })
    });
}

fn bout_sim(spec: &Value) -> Value {
    let init: NewBout = de(&spec["init"]);
    let beasts = b(&spec["beasts"]);
    let title = b(&spec["title"]);
    let mut b = match bo::new_bout(&init) {
        Ok(x) => x,
        Err(e) => return json!({ "$throw": e }),
    };
    let fighters: Vec<CrowdFighter> = de(&spec["init"]["fighters"]);
    let mut c = cr::new_crowd(&fighters, beasts, f(&spec["base"]));
    let mut rng = die(&spec["seed"]);
    let teams: Map<String, Value> =
        [(init.fighters[0].id.clone(), json!("red")), (init.fighters[1].id.clone(), json!("green"))]
            .into_iter()
            .collect();
    let mut last = init.now;
    let mut out = Vec::new();
    for op in spec["ops"].as_array().into_iter().flatten() {
        let k = s(&op[0]);
        let ret = match k {
            "tick" => {
                last = f(&op[1]);
                bo::bout_tick(&mut b, last, &mut rng);
                Value::Null
            }
            "hit" => to(bo::bout_hit(&mut b, &de::<Blow>(&op[1]))),
            "miss" => to(bo::bout_miss(&mut b, s(&op[1]), f(&op[2]))),
            "fell" => to(bo::bout_fell(&mut b, s(&op[1]), f(&op[2]))),
            "yield" => to(bo::bout_yield(&mut b, s(&op[1]), f(&op[2]))),
            "pos" => to(bo::bout_pos(&mut b, s(&op[1]), op[2].as_array().map(|p| [f(&p[0]), f(&p[1])]))),
            "health" => to(bo::bout_health(&mut b, s(&op[1]), f(&op[2]))),
            "marks" => to(bo::bout_at_marks(&mut b, s(&op[1]), f(&op[2]))),
            "shout" => to(cr::crowd_shout(&mut c, i(&op[1]), f(&op[2]), f(&op[3]))),
            _ => panic!("op {k}"),
        };
        let evs = bo::take_bout_events(&mut b);
        let mut heard = Vec::new();
        for e in &evs {
            let share = |id: &str| bo::bout_fighter(&b, id).map_or(0.0, bo::fighter_share);
            heard.push(to(cr::crowd_hear(&mut c, e, &share, title, last)));
            heard.push(to(cr::crowd_bark(&mut c, e, last, &mut rng)));
        }
        cr::crowd_tick(&mut c, 0.25);
        let mut bv = to(&b);
        if let Some(o) = bv.as_object_mut() {
            o.remove("events");
        }
        let n = out.len();
        let hud_in = if spec["hud"]["quiet"].as_bool() == Some(true) {
            HudIn { quiet: true, ..Default::default() }
        } else {
            HudIn { stands: spec["hud"]["stands"]["ready"].as_bool(), ..Default::default() }
        };
        let you = HudIn {
            you: Some(&init.fighters[0].id),
            stamina: Some(0.4567),
            bark: "Hah!",
            teams: Some(&teams),
            ..Default::default()
        };
        let (winners, losers) = b.result.as_ref().map_or((vec![], vec![]), |r| (r.winners.clone(), r.losers.clone()));
        out.push(json!({
            "ret": ret,
            "evs": to(&evs),
            "heard": heard,
            "b": bv,
            "c": to(&c),
            "tl": bo::bout_time_left(&b, last),
            "call": bo::call_ms(&b),
            "live": bo::bout_live(&b),
            "before": bo::bout_before(&b),
            "over": bo::bout_over(&b),
            "standing": bo::standing_sides(&b),
            "tallies": to(bo::bout_tallies(&b)),
            "darling": cr::darling_of(&c),
            "villain": cr::villain_of(&c),
            "hop": cr::crowd_hop(&c, last),
            "sides": [bo::side_names(&b, Some(0)), bo::other_names(&b, Some(0)), bo::side_names(&b, Some(1))],
            "hud": if n % 4 == 0 { to(sc::arena_hud_model(Some(&b), Some(&c), last, &hud_in)) } else { Value::Null },
            "hudYou": if n % 4 == 1 { to(sc::arena_hud_model(Some(&b), Some(&c), last, &you)) } else { Value::Null },
            "throws": to(cr::verdict_throws(&c, &winners, &losers)),
            "score": sm::arena_score_for(Some(b.phase), b.phase_at, last),
        }));
    }
    Value::Array(out)
}

#[test]
fn arena_bout() {
    run("bout", |name, a| {
        Some(match name {
            "boutSim" => bout_sim(&a[0]),
            "aiYields" => {
                let mut r = die(&a[2]);
                to((0..6).map(|_| bo::ai_yields(f(&a[0]), f(&a[1]), &mut r)).collect::<Vec<_>>())
            }
            "judgeBout" => to(bo::judge_bout(&de::<Vec<bo::Tally>>(&a[0]))),
            "boutPurse" => to(bo::bout_purse(f(&a[0]), f(&a[1]))),
            _ => return None,
        })
    });
}

#[test]
fn arena_crowd() {
    let mut flip = false;
    let mut dice: HashMap<i64, Box<dyn FnMut() -> f64>> = HashMap::new();
    run("crowd", |name, a| {
        Some(match name {
            "moodBand" => to(cr::mood_band(f(&a[0]))),
            "crowdFlipFps" => to(cr::crowd_flip_fps(f(&a[0]))),
            "crowdCount" => to(cr::crowd_count(s(&a[0]), f(&a[1]), b(&a[2]), b(&a[3]))),
            "crowdWash" => to(cr::crowd_wash(s(&a[0]))),
            "crowdHalfOf" => to(cr::crowd_half_of(f(&a[0]))),
            "crowdHalves" => {
                let fs: Vec<SideOf> = de(&a[0]);
                let teams = a[1].clone();
                to(cr::crowd_halves(&fs, &|id| teams.get(id).and_then(Value::as_str).map(String::from)))
            }
            "seatPeople" => to(cr::seat_people(&de::<Vec<Seat>>(&a[0]), &mut die(&a[1]))),
            "cuePlays" => {
                let list: Vec<Cue> = de(&a[0]);
                let r = dice.entry(i(&a[2])).or_insert_with(|| Box::new(die(&a[2])));
                let plays = sm::cue_plays(&list, f(&a[1]), &mut flip, &mut **r);
                to(plays
                    .iter()
                    .map(|p| match p.sound {
                        Sound::Made(k) => json!([k, p.vol, p.pitch]),
                        Sound::Clip(n) => json!([n, p.vol]),
                    })
                    .collect::<Vec<_>>())
            }
            "bedGain" => to(sm::bed_gain(f(&a[0]), f(&a[1]))),
            _ => return None,
        })
    });
}

#[test]
fn arena_small() {
    let xyz = |v: &Value| v.as_array().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]);
    run("small", |name, a| {
        Some(match name {
            "keptOffArenaGround" => to(sm::kept_off_arena_ground(opt_s(&a[0]), xyz(&a[1]), xyz(&a[2]), b(&a[3]))),
            "markQuiver" => to(sm::mark_quiver(&de::<Vec<QuiverItem>>(&a[0]))),
            "refundQuiver" => {
                let items: Vec<QuiverItem> = de(&a[0]);
                let mark: Vec<QuiverMark> = a[1]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|m| QuiverMark {
                        template: i(&m["template"]),
                        count: f(&m["count"]),
                        proto: i(&m["proto"]) as usize,
                    })
                    .collect();
                let loosed = a[2].clone();
                let owed = sm::quiver_owed(&items, &mark, &|t| loosed.get(t.to_string()).map_or(0.0, f));
                to(owed.iter().map(|x| x.1).fold(0.0, |s, x| s + x))
            }
            "arenaScoreFor" => to(sm::arena_score_for(opt_s(&a[0]), f(&a[1]), f(&a[2]))),
            "pick" => to(mv::pick(i(&a[0]) as usize, f(&a[1]), f(&a[2]))),
            "arenaHouseFor" => {
                let sums: Vec<mv::BuildingSummary> = de(&a[3]);
                let held: Vec<i64> = a[4].as_array().into_iter().flatten().map(i).collect();
                to(mv::arena_house_for(f(&a[0]), f(&a[1]), i(&a[2]), &sums, &held, None))
            }
            "droppedLightItem" => to(mv::dropped_light_item(f(&a[0]), f(&a[1]))),
            _ => return None,
        })
    });
}

#[test]
fn arena_league() {
    let mut draw = names();
    run("league", |name, a| {
        Some(match name {
            "arenaLeagueRestore" => to(league(&a[0])),
            "rollLeague" => to(lg::roll_league(&league(&a[0]), f(&a[1]))),
            "laurelWorn" => to(lg::laurel_worn(&league(&a[0]), f(&a[1]))),
            "laurelBanner" => to(lg::laurel_banner(&league(&a[0]), f(&a[1]))),
            "joinRefusal" => to(lg::join_refusal(&league(&a[0]), s(&a[1]), f(&a[2]))),
            "joinBanner" => to(lg::join_banner(&league(&a[0]), s(&a[1]), f(&a[2]))),
            "quitBanner" => to(lg::quit_banner(&league(&a[0]), f(&a[1]))),
            "leagueStandings" => to(lg::league_standings(&league(&a[0]), f(&a[1]))),
            "leagueAfterBout" => {
                let o = &a[1];
                let num = |k: &str| match &o[k] {
                    Value::String(t) => dfo_arena::arena::js::number_of_str(t),
                    Value::Null => f64::NAN,
                    v => f(v),
                };
                let st = |k: &str| o[k].as_str().map(String::from);
                let ab = AfterBout {
                    game_minutes: num("gameMinutes"),
                    tier: num("tier"),
                    label: st("label"),
                    opp: st("opp"),
                    won: b(&o["won"]),
                    how: st("how"),
                    purse: num("purse"),
                    champion: b(&o["champion"]),
                    grand: b(&o["grand"]),
                    repeat: b(&o["repeat"]),
                };
                to(lg::league_after_bout(&league(&a[0]), &ab))
            }
            "rosterGrandChampions" => to(lg::roster_grand_champions(&league(&a[0]), f(&a[1]), &mut draw)),
            "dateFromClassicMinutes" => {
                let d = lg::date_from_classic_minutes(f(&a[0]));
                json!({ "year": d.year, "month": d.month, "day": d.day })
            }
            "seasonOf" => to(lg::season_of(f(&a[0]))),
            "seasonDayOf" => to(lg::season_day_of(f(&a[0]))),
            "leagueRoster" => to(lg::league_roster(i(&a[0]), f(&a[1]), &mut draw)),
            "rosterTotals" => to(lg::roster_totals(i(&a[0]), i(&a[1]))),
            "seasonFinal" => to(lg::season_final(i(&a[0]), Points::default())),
            "rosterWinChance" => to(lg::roster_win_chance(f(&a[0]), i(&a[1]), b(&a[2]))),
            "boutPoints" => to(lg::bout_points(b(&a[0]), b(&a[1]), b(&a[2]), b(&a[3]))),
            _ => return None,
        })
    });
}

#[test]
fn arena_book() {
    let mut draw = names();
    run("book", |name, a| {
        let pr = |v: &Value| v.as_array().map(|p| [i(&p[0]), i(&p[1])]);
        Some(match name {
            "newArenaBook" => to(bk::new_arena_book()),
            "bookRestore" => to(book(&a[0])),
            "priceFor" => to(bk::price_for(f(&a[0]))),
            "oddsText" => to(bk::odds_text(pr(&a[0]))),
            "payoutFor" => to(bk::payout_for(f(&a[0]), pr(&a[1]).unwrap_or([1, 1]))),
            "exhibitionOdds" => to(bk::exhibition_odds(&ex_at(&a[0])?)),
            "exhibitionRecord" => to(bk::exhibition_record(&ex_at(&a[0])?, i(&a[1]) as usize)),
            "houseOutcome" => to(bk::house_outcome(&ex_at(&a[0])?)),
            "wagerRefusal" => {
                to(bk::wager_refusal(&book(&a[0]), ex_at(&a[1]).as_ref(), f(&a[2]), f(&a[3]), b(&a[4]), opt_i(&a[5])))
            }
            "placeWager" => to(bk::place_wager(
                &book(&a[0]),
                ex_at(&a[1]).as_ref(),
                i(&a[2]),
                f(&a[3]),
                f(&a[4]),
                b(&a[5]),
                f(&a[6]),
                &mut draw,
            )),
            "exhibitionCard" => {
                to(bk::exhibition_card(&book(&a[0]), &ex_at(&a[1])?, f(&a[2]), b(&a[3]), b(&a[4]), &mut draw))
            }
            "wagerOn" => to(bk::wager_on(&book(&a[0]), i(&a[1]))),
            "bookSaw" => to(bk::book_saw(&book(&a[0]), i(&a[1]))),
            "bookVerdict" => to(bk::book_verdict(&book(&a[0]), i(&a[1]), &a[2])),
            "settleBook" => to(bk::settle_book(&book(&a[0]), f(&a[1]), opt_i(&a[2]))),
            "collectWinnings" => {
                let (bk2, gold) = bk::collect_winnings(&book(&a[0]));
                json!({ "book": to(bk2), "gold": gold })
            }
            "bookLines" => to(bk::book_lines(&book(&a[0]))),
            "bookmakerChoice" => {
                to(bk::bookmaker_choice(&book(&a[0]), f(&a[1]), f(&a[2]), b(&a[3]), b(&a[4]), &mut draw))
            }
            "wagerLine" => to(bk::wager_line(&de::<bk::Wager>(&a[0]))),
            "stakeChoice" => to(bk::stake_choice(s(&a[0]), s(&a[1]), f(&a[2]))),
            _ => return None,
        })
    });
}

#[test]
fn arena_herald() {
    run("herald", |name, a| {
        Some(match name {
            "recruiterChoice" => to(he::recruiter_choice(s(&a[0]), &league(&a[1]), f(&a[2]), b(&a[3]))),
            "quitAsk" => to(he::quit_ask(s(&a[0]))),
            "heraldChoice" => {
                let l = (!a[2].is_null()).then(|| ladder(&a[2]));
                let g = (!a[5].is_null()).then(|| league(&a[5]));
                let cb = a[1].as_array().map(|x| (s(&x[0]), s(&x[1])));
                to(he::herald_choice(&HeraldIn {
                    game_minutes: f(&a[0]),
                    city_bout: cb,
                    ladder: l.as_ref(),
                    health_share: f(&a[3]),
                    window: b(&a[4]),
                    league: g.as_ref(),
                    replays: i(&a[6]),
                    fought: b(&a[7]),
                }))
            }
            _ => return None,
        })
    });
}

fn replay_sim(spec: &Value, js: &Value) -> Value {
    let fighters: Vec<RecFighter> = de(&spec["fighters"]);
    let next: Option<NextIn> = (!spec["next"].is_null()).then(|| de(&spec["next"]));
    let sides = [opt_s(&spec["sides"][0]), opt_s(&spec["sides"][1])];
    let mut r = rp::new_recording(f(&spec["t0"]), &fighters, next.as_ref(), sides, f(&spec["at"]));
    let steps = js["steps"].as_array().cloned().unwrap_or_default();
    let mut fin = None;
    for st in &steps {
        match s(&st[0]) {
            "tick" => {
                let poses: Vec<Option<[f64; 3]>> = st[2]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|p| p.as_array().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]))
                    .collect();
                let health: Vec<Option<[f64; 2]>> = st[3]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|p| p.as_array().map(|p| [f(&p[0]), f(&p[1])]))
                    .collect();
                rp::record_tick(&mut r, f(&st[1]), &poses, &health);
            }
            "strike" => rp::record_strike(&mut r, f(&st[1]), s(&st[2])),
            "event" => rp::record_event(&mut r, &de::<bo::BoutEvent>(&st[1])),
            "finish" => {
                let res = st[1].as_array().map(|x| (opt_i(&x[0]), s(&x[1])));
                fin = rp::finish_recording(&mut r, res);
            }
            k => panic!("step {k}"),
        }
    }
    let fv = to(&fin);
    let mut out = json!({
        "fin": fv,
        "poses": fin.as_ref().map(|x| to(rp::decode_poses(x))),
        "ok": to(rp::replay_ok(&fv)),
        "bytes": if fin.is_some() { rp::replay_bytes(&fv) } else { 0 },
        "id": fin.as_ref().map(|x| {
            let (t, bt) = x.next.as_ref().map_or((0, 0), |n| (n.tier, n.bout));
            rp::replay_bout_id(x.at, t, bt, x.n)
        }),
    });
    if fin.is_some() {
        let mut feed = rp::replay_feed(&fv, 5000.0, [10.0, 0.0, -4.0], None, 120_000.0).expect("feed");
        let mut words = Vec::new();
        let mut tt = 5000.0;
        while tt <= 5000.0 + feed.end + 200.0 {
            words.push(Value::Array(feed.due(tt)));
            tt += 377.0;
        }
        let yaw: Vec<f64> = (0..3).map(|i| feed.yaw_at(i, 5000.0 + i as f64 * 999.0)).collect();
        out["feed"] = json!({ "first": feed.first, "st": feed.st, "end": feed.end, "words": words, "yaw": yaw });
    }
    json!({ "steps": steps, "out": out })
}

#[test]
fn arena_replay() {
    let all = cases("replay");
    let mut it = all.iter();
    run("replay", |name, a| {
        let c = it.next().expect("case");
        Some(match name {
            "replaySim" => replay_sim(&a[0], &c["out"]),
            "fromBase64" => to(rp::from_base64(s(&a[0]))),
            "toBase64" => {
                let bytes: Vec<u8> = a[0].as_array().into_iter().flatten().map(|v| i(v) as u8).collect();
                to(rp::to_base64(&bytes))
            }
            "replayId" => to(rp::replay_id(i(&a[0]) as usize)),
            "arenaReplaysRestore" => to(rp::arena_replays_restore(&unhex(&a[0]))),
            "replayOk" => to(rp::replay_ok(&unhex(&a[0]))),
            _ => return None,
        })
    });
}

#[test]
fn arena_board() {
    let mut draw = names();
    run("board", |name, a| {
        Some(match name {
            "opponentLine" => to(bd::opponent_line(&de::<Vec<Opp>>(&a[0]))),
            "arenaDate" => to(bd::arena_date(f(&a[0]))),
            "ladderTitleOfReached" => to(bd::ladder_title_of_reached(f(&a[0]))),
            "arenaSeason" => json!([bd::arena_season_of(f(&a[0])), bd::arena_season_day(f(&a[0]))]),
            "teamPageOnline" => bd::team_page_online(&unhex(&a[0])),
            "hallBoardOnline" => bd::hall_board_online(&unhex(&a[0]), s(&a[1])),
            "hallLinesOnline" => to(bd::hall_lines_online(&unhex(&a[0]), s(&a[1]))),
            "boardsPageOnline" => bd::boards_page_online(&unhex(&a[0]), s(&a[1])),
            "arenaHeaderOnline" => bd::arena_header_online(&unhex(&a[0]), s(&a[1])),
            "recordsPageOnline" => bd::records_page_online(Some(&unhex(&a[0])), &league(&a[1]), f(&a[2])),
            "onlineCards" => {
                let (h, m) = (unhex(&a[0]), unhex(&a[1]));
                to(bd::online_cards(Some(&h), Some(&m), b(&a[2]), b(&a[3]), b(&a[4]), f(&a[5])))
            }
            "sessionCard" => bd::session_card(Some(&unhex(&a[0])), b(&a[1]), b(&a[2]), b(&a[3])),
            "rulesPage" => to(bd::rules_page()),
            "ladderPageWaiting" => bd::ladder_page_waiting(s(&a[0])),
            "ladderCardWaiting" => bd::ladder_card_waiting(s(&a[0])),
            "arenaHeader" => bd::arena_header(&ladder(&a[0]), &league(&a[1]), f(&a[2]), s(&a[3])),
            "ladderPage" => bd::ladder_page(&ladder(&a[0])),
            "teamPage" => bd::team_page(&ladder(&a[0]), &league(&a[1]), f(&a[2]), s(&a[3]), &mut draw),
            "boardsPage" => bd::boards_page(&ladder(&a[0]), &league(&a[1]), f(&a[2]), s(&a[3]), &mut draw),
            "recordsPage" => bd::records_page(&ladder(&a[0]), &league(&a[1]), f(&a[2]), &unhex(&a[3]), b(&a[4])),
            "boutsPage" => bd::bouts_page(
                &ladder(&a[0]),
                &league(&a[1]),
                f(&a[2]),
                b(&a[3]),
                b(&a[4]),
                f(&a[5]),
                f(&a[6]),
                opt_i(&a[7]),
                b(&a[8]),
                &mut draw,
            ),
            "hallPlaques" => {
                to(bd::hall_plaques(&ladder(&a[0]), &league(&a[1]), f(&a[2]), s(&a[3]), None, f(&a[5]), &mut draw))
            }
            "arenaBoard" => {
                let mut d = names();
                bd::arena_board(BoardIn {
                    ladder: ladder(&a[0]),
                    league: league(&a[1]),
                    game_minutes: f(&a[2]),
                    name: s(&a[3]).into(),
                    at_gate: b(&a[4]),
                    on_sand: b(&a[5]),
                    health_share: f(&a[6]),
                    gold: f(&a[7]),
                    live_hour: opt_i(&a[8]),
                    begun: b(&a[9]),
                    replays: unhex(&a[10]),
                    online: (!a[11].is_null()).then(|| unhex(&a[11])),
                    wall_now_s: 1_790_000_000.0,
                    draw: &mut d,
                })
            }
            _ => return None,
        })
    });
}

#[test]
fn arena_scenes() {
    let xyz = |v: &Value| v.as_array().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]);
    run("scenes", |name, a| {
        Some(match name {
            "recruiterChoiceOnline" => {
                let board = unhex(&a[1]);
                to(sc::recruiter_choice_online(s(&a[0]), Some(&board), b(&a[2]), b(&a[3]), opt_s(&a[4])))
            }
            "nearArenaGate" => to(sc::near_arena_gate(xyz(&a[0]), xyz(&a[1]))),
            "hitKindOf" => to(sc::hit_kind_of(s(&a[0]))),
            "newBoutId" => {
                let mut bytes = [0u8; 8];
                for (k, v) in a[0].as_array().into_iter().flatten().enumerate().take(8) {
                    bytes[k] = i(v) as u8;
                }
                to(sc::new_bout_id(bytes))
            }
            "arenaHudModel" => to(sc::arena_hud_model(None, None, 0.0, &HudIn::default())),
            _ => return None,
        })
    });
}
