//! The Arena window (src/ui/arena/arenaWindow.js, dfo-ui-panes' `ArenaWindow`): its door and its rows. The rows are
//! systems/arena/arenaBoard.js `arenaBoard`'s model (dfo-arena `arena_board`), built from the save's ladder, league
//! and replays as scenes/arena/arenaGate.js builds them, and read into the pane's model here. A press goes out as an
//! `arena` ask (`deps.act(kind, data)`); the answer's word comes back on the status line.

use dfo_arena::arena::board::{arena_board, BoardIn};
use dfo_arena::arena::ladder::arena_ladder_restore;
use dfo_arena::arena::league::{arena_league_restore, roll_league};
use dfo_arena::arena::text::teams as t;
use dfo_arena::arena::text::window as w;
use dfo_intent::Player;
use dfo_ui::image::UiImage;
use dfo_ui::{Quads, TexId};
use dfo_ui_enhanced::sheet::{Sheet, View};
use dfo_ui_panes::arena::{
    Act, ArenaModel, ArenaRequest, ArenaWindow, ArenaWords, Banner, BannerCard, Board, BoutCard, Fighter, Hall, Header,
    JoinField, Ladder, LiveBout, LiveSide, Member, RecordBout, Records, Row, Team, Tier, TierBout, BOARDS, PAGES,
};
use serde_json::Value;

use super::{Feed, Out, PCtx, PEv, Panel, PanelId};

/// The Arena's door: the board's model and the page it opens on.
#[derive(Debug, Clone, PartialEq)]
pub struct ArenaDoor {
    pub model: ArenaModel,
    /// The page the door names (`makeArenaWindow(page)`): `team` from the pause and season doors.
    pub page: usize,
    /// A banner is worn (`arenaJoined`): the pause and season doors stand only then.
    pub joined: bool,
    /// What arenaGate.js windowAct reads when a press comes.
    pub gate: super::arena_gate::GateIn,
    /// The arena online's answer to the window's last press: its number, whether it went, its words.
    pub answer: (u64, bool, String),
}

pub fn make(id: PanelId, f: &Feed, _p: &Player) -> Option<Box<dyn Panel>> {
    match id {
        PanelId::Arena => {
            let d = f.arena.as_ref()?;
            let win = ArenaWindow { page: d.page, ..ArenaWindow::default() };
            Some(Box::new(Arena { win, sheet: Sheet::new(), words: ArenaWords::default(), seen: d.answer.0 }))
        }
        _ => None,
    }
}

/// The page named `p` (`ARENA_PAGES`), Bouts for another.
pub fn page_of(p: &str) -> usize {
    PAGES.iter().position(|x| *x == p).unwrap_or(0)
}

/// scenes/arena/arenaGate.js `board()` from the save: the ladder, the league rolled to the season, the name, the
/// health's share, the purse and the replays, away from the gate.
// shortcut: the gate's own state (at the gate, a bout on the sand, the live hour) and the realm's online model
// (arenaOnline.js) are not on this client: the window reads the save's offline board.
pub fn door_of(save: &Value, game_minutes: f64, wall_now_s: f64, page: &str, online: Option<Value>) -> ArenaDoor {
    let ladder = arena_ladder_restore(save.get("arenaLadder").unwrap_or(&Value::Null));
    let league = roll_league(&arena_league_restore(save.get("arenaLeague").unwrap_or(&Value::Null)), game_minutes);
    let joined = league.team.is_some();
    let n = |k: &str| save.get(k).and_then(Value::as_f64);
    let health_share = n("health").unwrap_or(0.0) / n("maxHealth").unwrap_or(1.0).max(1.0);
    let mut draw = draw_name;
    let board = arena_board(BoardIn {
        ladder,
        league,
        game_minutes,
        name: save.get("name").and_then(Value::as_str).unwrap_or("").to_string(),
        at_gate: false,
        on_sand: false,
        health_share,
        gold: n("goldPieces").unwrap_or(0.0),
        live_hour: None,
        begun: false,
        replays: save.get("arenaReplays").cloned().unwrap_or(Value::Array(Vec::new())),
        online,
        wall_now_s,
        draw: &mut draw,
    });
    // shortcut: away from the gate and with the account's climb unread (no accountArena.board answer is kept), so
    // Wager, Watch and Fight are refused in the gate's words until the gate's own host stands on this client.
    let gate = super::arena_gate::GateIn { at_gate: false, health_share, climb: None };
    ArenaDoor { model: model_of(&board), page: page_of(page), joined, gate, answer: (0, false, String::new()) }
}

/// arenaFighters.js drawName: a name on DFRandom seeded `seed` - Monster1's for bank 8, else `personName(bank, gender)`.
fn draw_name(seed: u32, bank: i64, gender: i64) -> String {
    let mut rng = dfo_items::dfrandom::DfRandom::new(if seed == 0 { 1 } else { seed });
    if bank == 8 {
        return dfo_tail::revenant::record::monster_name(&mut rng, 8, gender == 1);
    }
    dfo_netrest::names::region::person_name(&mut rng, bank as f64, gender as f64, None, -1.0, None).unwrap_or_default()
}

fn s(v: &Value, k: &str) -> String {
    match v.get(k) {
        Some(Value::String(x)) => x.clone(),
        Some(Value::Number(x)) => x.to_string(),
        _ => String::new(),
    }
}
fn os(v: &Value, k: &str) -> Option<String> {
    Some(s(v, k)).filter(|x| !x.is_empty())
}
fn i(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_f64).map_or(0, |x| x as i64)
}
fn b(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(false)
}
fn list<'a>(v: &'a Value, k: &str) -> impl Iterator<Item = &'a Value> {
    v.get(k).and_then(Value::as_array).into_iter().flatten()
}
fn strings(v: &Value, k: &str) -> Vec<String> {
    list(v, k).filter_map(|x| x.as_str().map(String::from)).collect()
}
fn banner(v: Option<&Value>) -> Banner {
    match v.and_then(Value::as_str) {
        Some("red") => Banner::Red,
        Some("blue") => Banner::Blue,
        _ => Banner::None,
    }
}
fn act(a: &Value) -> Act {
    let data = match a.get("data") {
        // a keyed datum keeps its key (arenaOnline.js reads data.r, data.b, data.m, data.code)
        Some(Value::Object(m)) => {
            m.iter().map(|(k, x)| format!("{k}={}", s(&serde_json::json!({ "x": x }), "x"))).collect()
        }
        Some(Value::Array(l)) => l.iter().map(|x| s(&serde_json::json!({ "x": x }), "x")).collect(),
        _ => a.get("i").map(|x| vec![s(&serde_json::json!({ "x": x }), "x")]).unwrap_or_default(),
    };
    Act { act: s(a, "act"), label: s(a, "label"), why: os(a, "why"), data }
}
fn side(v: &Value) -> LiveSide {
    LiveSide { name: s(v, "name"), banner: banner(v.get("banner")), rating: v.get("rating").and_then(Value::as_i64) }
}
fn row(r: &Value) -> Row {
    Row {
        rank: i(r, "rank").max(0) as u32,
        name: s(r, "name"),
        banner: banner(r.get("banner")),
        home: os(r, "home"),
        cells: strings(r, "cells"),
        you: b(r, "you"),
    }
}
/// A roster row's cells (arenaWindow.js `table(.., { points: true })`): its title, its record and its points.
fn points_row(r: &Value) -> Row {
    let title = os(r, "title").unwrap_or_else(|| w::NO_TITLE.into());
    Row { cells: vec![title, w::wl(i(r, "wins"), i(r, "losses")), i(r, "points").to_string()], ..row(r) }
}

/// `arenaBoard`'s model as the pane reads it.
pub fn model_of(m: &Value) -> ArenaModel {
    let h = &m["header"];
    let header = Header {
        season: s(h, "season"),
        name: s(h, "name"),
        title: os(h, "title"),
        banner: banner(h.get("banner")),
        laurel: b(h, "laurel"),
        rating: os(h, "rating"),
        rank: os(h, "rank"),
        champion: b(h, "champion"),
        purses: i(h, "purses"),
        record: s(h, "record"),
    };
    let bouts = list(&m["bouts"], "cards").map(card).collect();
    let l = &m["ladder"];
    let ladder = Ladder {
        tiers: list(l, "tiers").map(tier).collect(),
        current: i(l, "current").max(0) as usize,
        titles: strings(l, "titles"),
        waiting: b(l, "waiting"),
        online: os(l, "online"),
    };
    let tm = &m["team"];
    let joined = tm.get("joined").and_then(Value::as_str);
    let banners: Vec<BannerCard> = list(tm, "banners")
        .map(|c| {
            let rows: Vec<Row> = list(c, "rows").map(points_row).collect();
            BannerCard {
                banner: banner(c.get("banner")),
                name: s(c, "name"),
                motto: s(c, "motto"),
                lore: s(c, "lore"),
                laurel: b(c, "laurel"),
                best: list(c, "rows").take(3).map(|r| (s(r, "name"), i(r, "points"))).collect(),
                cols: [w::cols::PVE[0], w::cols::PVE[2], w::POINTS_COL].map(String::from).to_vec(),
                rows,
                pinned: c.get("pinned").filter(|p| p.is_object()).map(points_row),
            }
        })
        .collect();
    let st = &tm["standings"];
    let team = Team {
        season: os(tm, "seasonName").unwrap_or_else(|| w::season_short(i(tm, "season"))),
        red: i(st, "red"),
        blue: i(st, "blue"),
        red_share: st.get("redShare").and_then(Value::as_f64).unwrap_or(0.5),
        laurel: banner(tm.get("laurel")),
        lines: strings(tm, "lines"),
        laurel_you: b(tm, "laurelYou").then(|| t::LAUREL_YOU.into()),
        joined: joined
            .and_then(|j| list(tm, "banners").position(|c| c.get("banner").and_then(Value::as_str) == Some(j))),
        banners,
        given: i(tm, "given"),
        bouts_for: i(tm, "boutsFor"),
    };
    let bd = &m["boards"];
    let boards = BOARDS
        .iter()
        .map(|k| {
            let x = &bd[*k];
            Board {
                title: s(x, "title"),
                sub: s(x, "sub"),
                champion: os(x, "champion"),
                heads: x.get("heads").filter(|h| h.is_array()).map(|_| strings(x, "heads")),
                cols: strings(x, "cols"),
                rows: list(x, "rows").map(row).collect(),
                pinned: x.get("pinned").filter(|p| p.is_object()).map(row),
                empty: os(x, "empty"),
            }
        })
        .collect();
    let hall = bd.get("hall").or_else(|| m.get("hall")).filter(|x| x.is_object()).map(|x| Hall {
        title: s(x, "title"),
        sub: s(x, "sub"),
        rows: list(x, "rows").map(|r| (s(r, "name"), s(r, "season"), b(r, "you"))).collect(),
        empty: os(x, "empty"),
    });
    let r = &m["records"];
    let records = Records {
        online: os(r, "online"),
        stats: list(r, "stats").map(|x| (s(x, "k"), s(x, "v"))).collect(),
        titles: strings(r, "titles"),
        bouts: list(r, "bouts").map(record_bout).collect(),
        empty: s(r, "empty"),
        wagers: list(r, "wagers").map(|x| s(x, "text")).collect(),
    };
    let rules = m["rules"].as_array().into_iter().flatten().map(|x| (s(x, "head"), strings(x, "lines"))).collect();
    ArenaModel { header, bouts, owed: i(&m["bouts"], "owed"), ladder, team, boards, hall, records, rules }
}

fn card(c: &Value) -> BoutCard {
    BoutCard {
        kind: s(c, "kind"),
        title: s(c, "title"),
        state: s(c, "state"),
        hour: i(c, "hour"),
        tier: os(c, "tier"),
        fighters: list(c, "fighters")
            .map(|f| Fighter {
                name: s(f, "name"),
                banner: banner(f.get("banner")),
                billing: s(f, "billing"),
                kind: s(f, "kind"),
                record: s(f, "record"),
                odds: s(f, "odds"),
                favourite: b(f, "favourite"),
            })
            .collect(),
        wager: os(c, "wager"),
        stakes: list(c, "stakes").filter_map(Value::as_i64).collect(),
        opponents: os(c, "opponents"),
        live: list(c, "live")
            .map(|l| LiveBout {
                o: s(l, "o"),
                a: side(&l["a"]),
                b: l.get("b").filter(|x| x.is_object()).map(side),
                title: s(l, "title"),
                watching: s(l, "watching"),
                acts: list(l, "acts").map(act).collect(),
            })
            .collect(),
        offer: c.get("offer").filter(|x| x.is_object()).map(side),
        code: os(c, "code"),
        lines: strings(c, "lines"),
        acts: list(c, "acts").map(act).collect(),
        members: list(c, "members")
            .map(|x| Member {
                name: s(x, "name"),
                banner: banner(x.get("banner")),
                roles: strings(x, "roles"),
                acts: list(x, "acts").map(act).collect(),
            })
            .collect(),
        results: strings(c, "results"),
        join: c.get("join").filter(|x| x.is_object()).map(|j| JoinField {
            field: s(j, "field"),
            hint: s(j, "hint"),
            label: s(j, "label"),
            why: os(j, "why"),
        }),
    }
}

/// `tierState`'s order (cleared, current, locked, waiting).
const TIER_STATES: [&str; 4] = ["cleared", "current", "locked", "waiting"];

fn tier(t: &Value) -> Tier {
    let bout = |x: &Value| TierBout {
        label: s(x, "label"),
        opponents: s(x, "opponents"),
        won: b(x, "won") || b(x, "beaten"),
        next: b(x, "next"),
    };
    let state = t.get("state").and_then(Value::as_str).unwrap_or("");
    Tier {
        n: i(t, "n").max(0) as u32,
        name: s(t, "name"),
        state: TIER_STATES.iter().position(|x| *x == state).unwrap_or(2),
        won: i(t, "won").max(0) as u32,
        bouts: list(t, "bouts").map(bout).collect(),
        champion: bout(&t["champion"]),
        purse: i(t, "purse"),
        champ_purse: i(t, "champPurse"),
        title: s(t, "title"),
        beasts: b(t, "beasts"),
        free: b(t, "free"),
    }
}

fn record_bout(x: &Value) -> RecordBout {
    let label = s(x, "label");
    let how = s(x, "how");
    RecordBout {
        result: s(x, "result"),
        outcome: if b(x, "won") {
            1
        } else if b(x, "draw") {
            0
        } else {
            -1
        },
        opp: s(x, "opp"),
        what: format!(
            "{}{}{}",
            s(x, "tier"),
            if label.is_empty() { String::new() } else { format!(" - {label}") },
            if how.is_empty() { String::new() } else { format!(", {how}") }
        ),
        when: os(x, "when"),
        purse: i(x, "purse"),
        points: i(x, "points"),
        replay: x.get("replay").filter(|r| r.is_object()).map(act),
    }
}

/// The window: its own state, the sheet last drawn, its words.
struct Arena {
    win: ArenaWindow,
    sheet: Sheet<dfo_ui_panes::arena::Hit>,
    words: ArenaWords,
    /// The online answer last shown.
    seen: u64,
}

impl Arena {
    /// A press through the gate (arenaGate.js windowAct): refused here in its words, else the server's `arena` ask.
    fn out(&mut self, r: Option<ArenaRequest>, gate: super::arena_gate::GateIn) -> Out {
        match r {
            Some(ArenaRequest::Exit) => Out::Close,
            Some(ArenaRequest::Act(kind, data)) => {
                if let Err(why) = super::arena_gate::press(&kind, &gate) {
                    self.win.answered(false, why);
                    return Out::None;
                }
                Out::Send(dfo_intent::Intent::Ui(dfo_intent::UiAsk { screen: "arena".into(), verb: kind, args: data }))
            }
            None => Out::None,
        }
    }
}

impl Panel for Arena {
    fn id(&self) -> PanelId {
        PanelId::Arena
    }
    fn input(&mut self, ev: PEv, c: &PCtx) -> Out {
        match ev {
            PEv::Key { code, .. } => {
                let r = self.win.key(code);
                self.out(r, c.feed.arena.as_ref().map(|d| d.gate).unwrap_or_default())
            }
            PEv::Wheel { dy, .. } => {
                self.win.scroll = (self.win.scroll + dy).max(0.0);
                Out::None
            }
            PEv::Down { x, y, right: false, .. } => {
                let Some(hit) = self.sheet.hit_at(x, y) else { return Out::None };
                let r = self.win.press(hit);
                self.out(r, c.feed.arena.as_ref().map(|d| d.gate).unwrap_or_default())
            }
            _ => Out::None,
        }
    }
    fn draw(&mut self, q: &mut Quads, c: &PCtx, _up: &mut dyn FnMut(&UiImage) -> TexId) {
        let (Some(d), Some(art)) = (c.feed.arena.as_ref(), c.enh) else { return };
        if d.answer.0 > self.seen {
            self.seen = d.answer.0;
            self.win.answered(d.answer.1, &d.answer.2);
        }
        let v = View::new(c.w, c.h, c.dress, art.fonts(c.dress));
        self.sheet = self.win.sheet(&v, &d.model, &self.words);
        art.paint(q, c.dress, &self.sheet);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_fresh_save_reads_into_every_page() {
        let save = json!({ "name": "Tester", "health": 50, "maxHealth": 100, "goldPieces": 40 });
        let d = door_of(&save, 0.0, 0.0, "team", None);
        assert_eq!(d.page, 2);
        assert!(!d.joined, "a fresh save wears no banner");
        let m = &d.model;
        assert_eq!(m.header.name, "Tester");
        assert!(m.bouts.iter().any(|c| c.kind == "ladder"), "the next ladder bout");
        assert_eq!(m.ladder.tiers.len(), 10);
        assert_eq!(m.ladder.tiers[0].state, 1, "the first tier is the climb's");
        assert_eq!(m.team.banners.len(), 2);
        assert_eq!(m.boards.len(), 4);
        assert!(!m.rules.is_empty());
    }

    #[test]
    fn a_press_goes_out_as_an_arena_ask() {
        let mut a = Arena { win: ArenaWindow::default(), sheet: Sheet::new(), words: ArenaWords::default(), seen: 0 };
        let here = super::super::arena_gate::GateIn { at_gate: true, health_share: 1.0, climb: Some(true) };
        let away = super::super::arena_gate::GateIn::default();
        assert!(matches!(a.out(Some(ArenaRequest::Act("fight".into(), vec![])), away), Out::None));
        let out = a.out(Some(ArenaRequest::Act("fight".into(), vec!["9".into()])), here);
        let Out::Send(dfo_intent::Intent::Ui(u)) = out else { panic!("{out:?}") };
        assert_eq!((u.screen.as_str(), u.verb.as_str(), u.args.as_slice()), ("arena", "fight", &["9".to_string()][..]));
        assert!(matches!(a.out(Some(ArenaRequest::Exit), away), Out::Close));
    }
}
