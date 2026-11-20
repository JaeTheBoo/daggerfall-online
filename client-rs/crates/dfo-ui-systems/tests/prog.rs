//! The progress screens' words and bars match the JS (conformance/assets/sysui_prog.mjs): the bounty board and the
//! hunter's rank, the questline journal, the revenant page, the star master's, the Tonal Warden's and the Remnant's bar
//! words, the Growth guide and the founding question. Skips when the git-ignored fixture is missing.
use dfo_ui_systems::bounty::{
    bounty_time_text, item_hint, next_open_notice, rank_share, rank_words, read_bounty_marks, state_word, Held,
    ItemRule, MapMark, NoticeRow, NoticeState, Posting, Rank, BOUNTY_MARKS_MAX,
};
use dfo_ui_systems::growth::{family_line, path_steps, skill_stand_text, state_line, state_tag, Family, FamilyModel};
use dfo_ui_systems::growth::{PathState, SkillStand, SkillState, SpecPath};
use dfo_ui_systems::ketch::{warden_bar_model, KtBlow, WardenFight};
use dfo_ui_systems::superdungeon::{countdown_text, css, sd_text, BossBar};
use dfo_ui_systems::{legacy, questlines as ql, revenant as rv, starfall};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/sysui_prog.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}
fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn opt_s(v: &Value) -> Option<String> {
    v.as_str().map(String::from)
}
fn arr(v: &Value) -> &Vec<Value> {
    v.as_array().unwrap()
}

fn notice_state(v: &Value) -> NoticeState {
    match v.as_str().unwrap() {
        "held" => NoticeState::Held,
        "paid" => NoticeState::Paid,
        "full" => NoticeState::Full,
        _ => NoticeState::Open,
    }
}

#[test]
fn bounty_words_match_the_js() {
    let Some(fx) = fixture() else { return };
    let b = &fx["bounty"];
    for c in arr(&b["itemHint"]) {
        let r = ItemRule { condition: f(&c["condition"]), magic: c["magic"].as_bool().unwrap() };
        assert_eq!(item_hint(r), s(&c["out"]));
    }
    for c in arr(&b["stateWord"]) {
        let state = notice_state(&c["state"]);
        let row = NoticeRow {
            posting: Posting { count: c["count"].as_u64().unwrap() as u32, ..Default::default() },
            state,
            held: Some(Held { killed: c["killed"].as_u64().unwrap() as u32, ..Default::default() }),
            mates: arr(&c["mates"]).iter().map(s).collect(),
        };
        assert_eq!(state_word(&row), s(&c["out"]));
    }
    for c in arr(&b["nextOpen"]) {
        let states: Vec<NoticeState> = arr(&c["states"]).iter().map(notice_state).collect();
        assert_eq!(
            next_open_notice(&states, c["from"].as_u64().unwrap() as usize),
            c["out"].as_u64().unwrap() as usize
        );
    }
    for c in arr(&b["timeText"]) {
        assert_eq!(bounty_time_text(f(&c[0])), s(&c[1]));
    }
    for c in arr(&b["rank"]) {
        let r = &c["rank"];
        let rank = Rank {
            closed: r["closed"].as_bool().unwrap_or(false),
            reading: r["reading"].as_bool().unwrap_or(false),
            rung: s(&r["rung"]),
            clears: r["clears"].as_u64().unwrap_or(0) as u32,
            region: r["region"].as_u64().map(|n| n as u32),
            next: r["next"].as_object().map(|n| (s(&n["id"]), n["at"].as_u64().unwrap() as u32)),
            from: r["from"].as_u64().unwrap_or(0) as u32,
            waiting: 0,
        };
        let (head, region, next) = rank_words(Some(&rank));
        assert_eq!((head, region, next), (s(&c["words"]["head"]), s(&c["words"]["region"]), s(&c["words"]["next"])));
        if let Some(share) = c["share"].as_f64() {
            assert!((rank_share(&rank) - share).abs() < 1e-12);
        }
    }
    let list: Vec<MapMark> = arr(&b["marks"]["list"])
        .iter()
        .map(|m| MapMark { cx: f(&m["cx"]), cy: f(&m["cy"]), r: f(&m["r"]), label: s(&m["label"]) })
        .collect();
    let got = read_bounty_marks(&list, 100.0, 100.0, BOUNTY_MARKS_MAX);
    let want = arr(&b["marks"]["out"]);
    assert_eq!(got.len(), want.len());
    for (g, w) in got.iter().zip(want) {
        assert_eq!((g.cx, g.cy, g.r, g.label.clone()), (f(&w["cx"]), f(&w["cy"]), f(&w["r"]), s(&w["label"])));
    }
}

#[test]
fn questline_words_match_the_js() {
    let Some(fx) = fixture() else { return };
    let q = &fx["questlines"];
    for c in arr(&q["floor"]) {
        assert_eq!(ql::floor_words(c[0].as_i64().unwrap() as i32), s(&c[1]));
    }
    for c in arr(&q["reward"]) {
        assert_eq!(ql::reward_words(c[0].as_i64().unwrap() as i32), s(&c[1]));
    }
    for c in arr(&q["lineState"]) {
        assert_eq!(ql::line_state_words(&s(&c[0])), s(&c[1]));
    }
    for c in arr(&q["linePost"]) {
        assert_eq!(ql::line_post_words(&s(&c[0])).map(String::from), opt_s(&c[1]));
    }
    assert_eq!(ql::offer_row_words("The Rusty Relic"), s(&q["offerRow"]));
}

#[test]
fn revenant_words_match_the_js() {
    let Some(fx) = fixture() else { return };
    let r = &fx["revenant"];
    let now = 1440.0 * 40.0;
    for c in arr(&r["ago"]) {
        assert_eq!(rv::ago_words(f(&c[0]), now), s(&c[1]));
    }
    for c in arr(&r["deeds"]) {
        let n = |k: &str| c[k].as_u64().unwrap() as u32;
        let rec =
            rv::Revenant { kills: n("kills"), escapes: n("escapes"), returns: n("returns"), ..Default::default() };
        assert_eq!(rv::deed_words(&rec), s(&c["out"]));
    }
    for c in arr(&r["history"]) {
        let ally = opt_s(&c["ally"]);
        assert_eq!(rv::history_words(&s(&c["deed"]), ally.as_deref(), c["unbroken"].as_bool().unwrap()), s(&c["out"]));
    }
    for c in arr(&r["scars"]) {
        let keys: Vec<String> = arr(&c["keys"]).iter().map(s).collect();
        assert_eq!(rv::scar_words(&keys), s(&c["out"]));
    }
    for c in arr(&r["learned"]) {
        let ids: Vec<String> = arr(&c["ids"]).iter().map(s).collect();
        assert_eq!(rv::learned_words(&ids), s(&c["out"]));
    }
    for c in arr(&r["plural"]) {
        assert_eq!(rv::plural_kind(&s(&c["name"]), c["n"].as_u64().unwrap() as u32), s(&c["out"]));
    }
    for c in arr(&r["fester"]) {
        let (filled, of, words) = rv::fester_pips(c["wrath"].as_i64().unwrap() as i32);
        let o = &c["out"];
        assert_eq!(
            (filled as i64, of as i64, words),
            (o["filled"].as_i64().unwrap(), o["of"].as_i64().unwrap(), s(&o["words"]))
        );
    }
    for c in arr(&r["lair"]) {
        let rec =
            rv::Revenant { lair: opt_s(&c["name"]), lair_known: c["known"].as_bool().unwrap(), ..Default::default() };
        assert_eq!(rv::lair_words(&rec, c["held"].as_bool().unwrap()), s(&c["out"]));
    }
}

/// The bar fields both sides draw.
fn same_bar(got: &BossBar, w: &Value) {
    assert_eq!(got.name, s(&w["name"]));
    assert_eq!(got.title, s(&w["title"]));
    assert!((got.frac - f(&w["frac"])).abs() < 1e-12);
    assert_eq!(got.spent, arr(&w["spent"]).iter().map(|v| v.as_bool().unwrap()).collect::<Vec<_>>());
    assert_eq!((got.warded, got.fallen), (w["warded"].as_bool().unwrap(), w["fallen"].as_bool().unwrap()));
    assert_eq!(got.fallen_text, s(&w["fallenText"]));
    assert_eq!(got.wrath, opt_s(&w["wrath"]));
    assert_eq!(got.wrath_near, w["wrathNear"].as_bool().unwrap());
    assert_eq!(got.fighters_line, s(&w["fightersLine"]));
    assert_eq!(got.host, opt_s(&w["host"]));
    assert_eq!(got.alpha, f(&w["alpha"]));
    assert_eq!(got.low, w["low"].as_bool().unwrap());
    assert_eq!(got.ring, css(&s(&w["ringCss"])));
    match (&got.callout, w["callout"].as_object()) {
        (None, None) => {}
        (Some(c), Some(o)) => {
            assert_eq!(c.text, s(&o["text"]));
            assert_eq!(c.color, css(&s(&o["color"])));
            assert_eq!(c.t, o["t"].as_f64());
            assert_eq!(c.dagon, o["dagon"].as_bool().unwrap());
        }
        (g, w) => panic!("callout {g:?} vs {w:?}"),
    }
}

#[test]
fn bars_match_the_js() {
    let Some(fx) = fixture() else { return };
    let bars = &fx["bars"];
    for c in arr(&bars["star"]) {
        let b = &c["b"];
        let m = starfall::StarMaster {
            name: s(&b["name"]),
            heart: b["heart"].as_bool().unwrap(),
            hp: f(&b["hp"]),
            max: f(&b["max"]),
            circle: b["circle"].as_u64().unwrap() as u32,
            her: b["her"].as_bool().unwrap(),
            defenders: b["defenders"].as_u64().unwrap() as u32,
            fell_at: b["fellAt"].as_f64(),
        };
        let got = starfall::star_bar_model(&m, f(&b["now"]));
        same_bar(&got, &c["out"]);
        assert_eq!(got.warded_text.as_deref(), c["out"]["wardedText"].as_str());
    }
    let w = &bars["warden"];
    let now = f(&w["now"]);
    for c in arr(&w["cases"]) {
        let ws = &c["ws"];
        let blows = arr(&ws["bl"])
            .iter()
            .zip(arr(&c["blows"]))
            .map(|(b, info)| KtBlow {
                key: s(&info["key"]),
                name: s(&info["name"]),
                at: f(&b["at"]),
                windup: f(&b["wu"]),
                done: info["done"].as_bool().unwrap(),
                all: info["all"].as_bool().unwrap(),
            })
            .collect();
        let forks = ws["fk"].as_object().map(|fk| {
            let c = arr(&fk["c"]);
            (c.iter().filter(|q| f(&q[2]) > 0.0).count() as u32, c.len() as u32, f(&fk["at"]))
        });
        let fight = WardenFight {
            fi: ws["fi"].as_u64().unwrap() as u32,
            h: f(&ws["h"]),
            m: f(&ws["m"]),
            op: f(&ws["op"]),
            su: ws["su"].as_f64().unwrap_or(0.0),
            ph: ws["ph"].as_u64().unwrap() as u32,
            ward: ws["ward"].as_bool().unwrap_or(false),
            resonators_true: ws["rs"]
                .as_array()
                .map_or(0, |r| r.iter().filter(|v| v.as_i64() == Some(1)).count() as u32),
            forks,
            forks_close_ms: f(&w["forksCloseMs"]),
            blows,
            ends: f(&ws["ends"]),
            n: ws["n"].as_u64().unwrap() as u32,
            phase_name: s(&c["phase"]),
            name: s(&c["name"]),
            ..Default::default()
        };
        let end_at = ws["endAt"].as_f64().unwrap_or(f64::INFINITY);
        same_bar(&warden_bar_model(&fight, now, end_at).unwrap(), &c["out"]);
    }
    let t = &bars["sdText"];
    assert_eq!(sd_text::stirs(5), s(&t["stirs"]));
    assert_eq!([sd_text::rises(0, 7), sd_text::rises(1, 3)], [s(&t["rises"][0]), s(&t["rises"][1])]);
    assert_eq!([sd_text::reset(2, 3, 9), sd_text::reset(1, 1, 2)], [s(&t["reset"][0]), s(&t["reset"][1])]);
    let left = [sd_text::echo_left(40.0, 100.0), sd_text::echo_left(0.1, 100.0), sd_text::echo_left(0.0, 100.0)];
    assert_eq!(left.to_vec(), arr(&t["echoLeft"]).iter().map(s).collect::<Vec<_>>());
    assert_eq!([sd_text::fighters(1), sd_text::fighters(3)], [s(&t["fighters"][0]), s(&t["fighters"][1])]);
    for c in arr(&t["countdown"]) {
        assert_eq!(countdown_text(f(&c[0])), s(&c[1]));
    }
}

fn path_state(v: &str) -> PathState {
    match v {
        "chosen" => PathState::Chosen,
        "open" => PathState::Open,
        "ready" => PathState::Ready,
        "reach" => PathState::Reach,
        "closed" => PathState::Closed,
        "slots" => PathState::Slots,
        _ => PathState::Never,
    }
}

fn skill_state(v: &str) -> SkillState {
    match v {
        "mastered" => SkillState::Mastered,
        "ready" => SkillState::Ready,
        "climb" => SkillState::Climb,
        "full" => SkillState::Full,
        _ => SkillState::Misc,
    }
}

fn stand(v: &Value) -> SkillStand {
    SkillStand {
        name: s(&v["name"]),
        value: v["value"].as_i64().unwrap() as i32,
        group: opt_s(&v["group"]),
        mastered: v["mastered"].as_bool().unwrap(),
        state: skill_state(v["state"].as_str().unwrap()),
    }
}

#[test]
fn growth_words_match_the_js() {
    let Some(fx) = fixture() else { return };
    let g = &fx["growth"];
    for c in arr(&g["tags"]) {
        assert_eq!(state_tag(path_state(c[0].as_str().unwrap())), s(&c[1]));
    }
    for c in arr(&g["skill"]) {
        assert_eq!(skill_stand_text(&stand(&c["s"])), s(&c["out"]));
    }
    for c in arr(&g["family"]) {
        let fam = &c["f"];
        let m = FamilyModel {
            id: if fam["id"] == "arcane" { Family::Arcane } else { Family::Martial },
            held: fam["held"].as_object().map(|h| (s(&h["id"]), s(&h["name"]))),
            open: fam["open"].as_u64().unwrap() as u32,
            possible: fam["possible"].as_bool().unwrap(),
            class_possible: fam["classPossible"].as_bool().unwrap(),
            ..Default::default()
        };
        assert_eq!(family_line(&m), s(&c["out"]));
    }
    let fam = FamilyModel { held: Some(("x".into(), "Pyromancer".into())), ..Default::default() };
    for c in arr(&g["lines"]) {
        let p = SpecPath {
            state: path_state(c["state"].as_str().unwrap()),
            pair: arr(&c["pair"]).iter().map(stand).collect(),
            ..Default::default()
        };
        assert_eq!(state_line(&fam, &p, c["on"].as_bool().unwrap()), s(&c["line"]));
        let steps: Vec<String> = path_steps(&p).into_iter().map(|(_, t)| t).collect();
        assert_eq!(steps, arr(&c["steps"]).iter().map(|st| s(&st[1])).collect::<Vec<_>>());
    }
}

#[test]
fn legacy_options_match_the_js() {
    let Some(fx) = fixture() else { return };
    for c in arr(&fx["legacy"]) {
        let got = legacy::legacy_model_options(c["online"].as_bool().unwrap(), f(&c["tollShare"]));
        let want = arr(&c["out"]);
        assert_eq!(got.len(), want.len());
        for (g, w) in got.iter().zip(want) {
            assert_eq!((g.id, g.title), (w["id"].as_str().unwrap(), w["title"].as_str().unwrap()));
            assert_eq!(g.lines, arr(&w["lines"]).iter().map(s).collect::<Vec<_>>());
        }
    }
}
