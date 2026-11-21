//! The Arena window's model as the JS window reads it (src/ui/arena/arenaWindow.js render*): dfo-arena's
//! `arena_board` answer (src/systems/arena/arenaBoard.js arenaBoard, its JSON) into dfo-ui-panes' [`ArenaModel`].

use dfo_ui_panes::arena::{
    Act, ArenaModel, Banner, BannerCard, Board, BoutCard, Fighter, Hall, Header, JoinField, Ladder, LiveBout, LiveSide,
    Member, RecordBout, Records, Row, Team, Tier, TierBout, BOARDS,
};
use serde_json::Value;

fn s(v: &Value) -> String {
    match v {
        Value::String(t) => t.clone(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

fn opt(v: &Value) -> Option<String> {
    Some(s(v)).filter(|t| !t.is_empty())
}

fn i(v: &Value) -> i64 {
    v.as_f64().map_or(0, |n| n as i64)
}

fn b(v: &Value) -> bool {
    match v {
        Value::Bool(x) => *x,
        Value::Null => false,
        Value::Number(n) => n.as_f64().is_some_and(|n| n != 0.0),
        Value::String(t) => !t.is_empty(),
        _ => true,
    }
}

fn list<T>(v: &Value, f: impl Fn(&Value) -> T) -> Vec<T> {
    v.as_array().map(|a| a.iter().map(f).collect()).unwrap_or_default()
}

fn strings(v: &Value) -> Vec<String> {
    list(v, s)
}

fn banner(v: &Value) -> Banner {
    match v.as_str() {
        Some("red") => Banner::Red,
        Some("blue") => Banner::Blue,
        _ => Banner::None,
    }
}

/// A press's own data (`a.data`, an object): its values in key order.
// shortcut: the keys are dropped, as the window's Act carries arguments only; name them when a host reads them.
fn data(v: &Value) -> Vec<String> {
    v.as_object().map(|o| o.values().map(s).collect()).unwrap_or_default()
}

fn act(v: &Value) -> Act {
    Act { act: s(&v["act"]), label: s(&v["label"]), why: opt(&v["why"]), data: data(&v["data"]) }
}

fn header(h: &Value) -> Header {
    Header {
        season: s(&h["season"]),
        name: s(&h["name"]),
        title: opt(&h["title"]),
        banner: banner(&h["banner"]),
        laurel: b(&h["laurel"]),
        rating: opt(&h["rating"]),
        rank: opt(&h["rank"]),
        champion: b(&h["champion"]),
        purses: i(&h["purses"]),
        record: s(&h["record"]),
    }
}

fn fighter(f: &Value) -> Fighter {
    Fighter {
        name: s(&f["name"]),
        banner: banner(&f["banner"]),
        billing: s(&f["billing"]),
        kind: s(&f["kind"]),
        record: s(&f["record"]),
        odds: s(&f["odds"]),
        favourite: b(&f["favourite"]),
    }
}

fn side(f: &Value) -> LiveSide {
    LiveSide { name: s(&f["name"]), banner: banner(&f["banner"]), rating: f["rating"].as_f64().map(|r| r as i64) }
}

fn bout_card(c: &Value) -> BoutCard {
    BoutCard {
        kind: s(&c["kind"]),
        title: s(&c["title"]),
        state: s(&c["state"]),
        hour: i(&c["hour"]),
        tier: opt(&c["tier"]),
        fighters: list(&c["fighters"], fighter),
        wager: opt(&c["wager"]),
        stakes: list(&c["stakes"], i),
        opponents: opt(&c["opponents"]),
        live: list(&c["live"], |l| LiveBout {
            o: s(&l["o"]),
            a: side(&l["a"]),
            b: l["b"].is_object().then(|| side(&l["b"])),
            title: s(&l["title"]),
            watching: s(&l["watching"]),
            acts: list(&l["acts"], act),
        }),
        offer: c["offer"].is_object().then(|| side(&c["offer"])),
        code: opt(&c["code"]),
        lines: strings(&c["lines"]),
        acts: list(&c["acts"], act),
        members: list(&c["members"], |x| Member {
            name: s(&x["name"]),
            banner: banner(&x["banner"]),
            roles: strings(&x["roles"]),
            acts: list(&x["acts"], act),
        }),
        results: strings(&c["results"]),
        join: c["join"].is_object().then(|| JoinField {
            field: s(&c["join"]["field"]),
            hint: s(&c["join"]["hint"]),
            label: s(&c["join"]["label"]),
            why: opt(&c["join"]["why"]),
        }),
    }
}

/// `W().tierState`'s keys, in the window's order.
fn tier_state(v: &Value) -> usize {
    match v.as_str() {
        Some("cleared") => 0,
        Some("current") => 1,
        Some("locked") => 2,
        _ => 3,
    }
}

fn tier(t: &Value) -> Tier {
    let tb = |x: &Value, won: &str| TierBout {
        label: s(&x["label"]),
        opponents: s(&x["opponents"]),
        won: b(&x[won]),
        next: b(&x["next"]),
    };
    Tier {
        n: i(&t["n"]) as u32,
        name: s(&t["name"]),
        state: tier_state(&t["state"]),
        won: i(&t["won"]) as u32,
        bouts: list(&t["bouts"], |x| tb(x, "won")),
        champion: tb(&t["champion"], "beaten"),
        purse: i(&t["purse"]),
        champ_purse: i(&t["champPurse"]),
        title: s(&t["title"]),
        beasts: b(&t["beasts"]),
        free: b(&t["free"]),
    }
}

/// A table row; `points` rows (a banner's roster) make their cells as the window does (`[title, W-L, points]`).
fn row(r: &Value, points: bool) -> Row {
    let cells = if points {
        let title = opt(&r["title"]).unwrap_or_else(|| "No title".into());
        vec![title, format!("{}-{}", i(&r["wins"]), i(&r["losses"])), i(&r["points"]).to_string()]
    } else {
        strings(&r["cells"])
    };
    Row {
        rank: i(&r["rank"]) as u32,
        name: s(&r["name"]),
        banner: banner(&r["banner"]),
        home: opt(&r["home"]),
        cells,
        you: b(&r["you"]),
    }
}

fn pinned(v: &Value, points: bool) -> Option<Row> {
    v.is_object().then(|| row(v, points))
}

fn team(m: &Value) -> Team {
    let banners: Vec<BannerCard> = list(&m["banners"], |x| BannerCard {
        banner: banner(&x["banner"]),
        name: s(&x["name"]),
        motto: s(&x["motto"]),
        lore: s(&x["lore"]),
        laurel: b(&x["laurel"]),
        best: list(&x["rows"], |r| (s(&r["name"]), i(&r["points"]))).into_iter().take(3).collect(),
        cols: vec!["Title".into(), "Record".into(), "Points".into()],
        rows: list(&x["rows"], |r| row(r, true)),
        pinned: pinned(&x["pinned"], true),
    });
    let joined = banner(&m["joined"]);
    Team {
        season: opt(&m["seasonName"]).unwrap_or_else(|| format!("3E {}", s(&m["season"]))),
        red: i(&m["standings"]["red"]),
        blue: i(&m["standings"]["blue"]),
        red_share: m["standings"]["redShare"].as_f64().unwrap_or(0.5),
        laurel: banner(&m["laurel"]),
        lines: strings(&m["lines"]),
        laurel_you: opt(&m["laurelYou"]),
        joined: (joined != Banner::None).then(|| banners.iter().position(|x| x.banner == joined)).flatten(),
        banners,
        given: i(&m["given"]),
        bouts_for: i(&m["boutsFor"]),
    }
}

fn board(bd: &Value) -> Board {
    Board {
        title: s(&bd["title"]),
        sub: s(&bd["sub"]),
        champion: opt(&bd["champion"]),
        heads: bd["heads"].is_array().then(|| strings(&bd["heads"])),
        cols: strings(&bd["cols"]),
        rows: list(&bd["rows"], |r| row(r, false)),
        pinned: pinned(&bd["pinned"], false),
        empty: opt(&bd["empty"]),
    }
}

fn records(m: &Value) -> Records {
    Records {
        online: opt(&m["online"]),
        stats: list(&m["stats"], |x| (s(&x["k"]), s(&x["v"]))),
        titles: strings(&m["titles"]),
        bouts: list(&m["bouts"], |x| {
            let label = opt(&x["label"]).map(|l| format!(" - {l}")).unwrap_or_default();
            let how = opt(&x["how"]).map(|h| format!(", {h}")).unwrap_or_default();
            RecordBout {
                result: s(&x["result"]),
                outcome: if b(&x["won"]) {
                    1
                } else if b(&x["draw"]) {
                    0
                } else {
                    -1
                },
                opp: s(&x["opp"]),
                what: format!("{}{label}{how}", s(&x["tier"])),
                when: opt(&x["when"]),
                purse: i(&x["purse"]),
                points: i(&x["points"]),
                // the window's replay press sends `{ i: b.replay.i }`
                replay: x["replay"].is_object().then(|| Act { data: vec![s(&x["replay"]["i"])], ..act(&x["replay"]) }),
            }
        }),
        empty: s(&m["empty"]),
        wagers: list(&m["wagers"], |w| s(&w["text"])),
    }
}

/// arenaWindow.js render: every page of `arenaBoard`'s model.
// shortcut: no panel opens the Arena window yet (arenaDoor.js openArenaDoor at the arena gate); mount it with the gate.
#[allow(dead_code)]
pub fn arena_model(m: &Value) -> ArenaModel {
    let l = &m["ladder"];
    ArenaModel {
        header: header(&m["header"]),
        bouts: list(&m["bouts"]["cards"], bout_card),
        owed: i(&m["owed"]),
        ladder: Ladder {
            tiers: list(&l["tiers"], tier),
            current: i(&l["current"]).max(0) as usize,
            titles: strings(&l["titles"]),
            waiting: b(&l["waiting"]),
            online: opt(&l["online"]),
        },
        team: team(&m["team"]),
        boards: BOARDS.iter().map(|k| board(&m["boards"][k])).collect(),
        hall: m["hall"].is_object().then(|| Hall {
            title: s(&m["hall"]["title"]),
            sub: s(&m["hall"]["sub"]),
            rows: list(&m["hall"]["rows"], |r| (s(&r["name"]), s(&r["season"]), b(&r["you"]))),
            empty: opt(&m["hall"]["empty"]),
        }),
        records: records(&m["records"]),
        rules: list(&m["rules"], |x| (s(&x["head"]), strings(&x["lines"]))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_window_reads_every_page_of_the_board() {
        let v = json!({
            "header": { "season": "3E 405", "name": "Hero", "banner": "red", "purses": 50, "record": "3-1" },
            "bouts": { "cards": [{ "kind": "exhibition", "title": "Bout", "state": "Open", "hour": 14,
                "fighters": [{ "name": "A", "banner": "blue", "odds": "2:1" }],
                "acts": [{ "act": "wager", "label": "Bet", "data": { "hour": 14 } }] }] },
            "ladder": { "tiers": [{ "n": 1, "name": "Novice", "state": "current", "champion": { "beaten": true } }],
                "current": 0, "titles": ["Bloodied"] },
            "team": { "season": 405, "standings": { "red": 3, "blue": 1, "redShare": 0.75 }, "joined": "blue",
                "banners": [{ "banner": "red", "rows": [] }, { "banner": "blue", "rows": [{ "name": "B", "points": 9, "wins": 2, "losses": 1 }] }] },
            "boards": { "pve": { "title": "Highest rank", "rows": [{ "rank": 1, "name": "C", "cells": ["x"] }] }, "fast": {}, "pvp": {}, "team": {} },
            "records": { "stats": [{ "k": "Bouts", "v": "4" }], "bouts": [{ "draw": true, "tier": "Novice", "how": "by time", "replay": { "act": "replay", "i": 2 } }],
                "wagers": [{ "status": "won", "text": "Won 10" }] },
            "rules": [{ "head": "How", "lines": ["One"] }],
        });
        let m = arena_model(&v);
        assert_eq!(m.header.banner, Banner::Red);
        assert_eq!(m.bouts[0].acts[0].data, vec!["14".to_string()]);
        assert_eq!(m.ladder.tiers[0].state, 1);
        assert!(m.ladder.tiers[0].champion.won);
        assert_eq!(m.team.joined, Some(1));
        assert_eq!(m.team.banners[1].rows[0].cells, vec!["No title", "2-1", "9"]);
        assert_eq!(m.team.season, "3E 405");
        assert_eq!(m.boards.len(), 4);
        assert_eq!(m.boards[0].rows[0].name, "C");
        assert_eq!(m.records.bouts[0].outcome, 0);
        assert_eq!(m.records.bouts[0].what, "Novice, by time");
        assert_eq!(m.records.bouts[0].replay.as_ref().map(|a| a.data.clone()), Some(vec!["2".into()]));
        assert_eq!(m.records.wagers, vec!["Won 10"]);
        assert_eq!(m.rules[0].1, vec!["One"]);
    }
}
