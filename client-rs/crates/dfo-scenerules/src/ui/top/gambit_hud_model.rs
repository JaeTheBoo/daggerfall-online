//! The King's Gambit panel's model (`src/ui/gambitTableHud.js` gambitHudModel and infoBox with its words): what the
//! panel shows for the session's state, pure. It reads the session's bag (`p`, a JS object: the phase, the regulars,
//! the purse, the army, the game, the online board) and answers the JS's own model object, key for key, so the panel
//! (dfo-ui-panes' gambit) and its tests read one shape. The words are [`super::gambit_table_words`]'; a unit's name is
//! the host's lookup ([`Names`]).
//!
//! The model decides nothing: the stake's gold, the game's state and every result are the session's (online, the
//! relay's), and the model only says them.

use serde_json::{json, Map, Value};

use dfo_arena::gambit::law::{
    army_cost, can_recruit, foes_in_range, hazard_at, kg_roster, piece_at, piece_by_id, reachable, roster_unit,
    tile_at, warnings_arm_at, GambitPiece, GambitState, KG_ACTIONS_PER_TURN, KG_MAX_UNITS, KG_POINT_BUDGET,
    KG_POTION_HEAL,
};
use dfo_arena::gambit::session::{crown_index, GAMBIT_CROWNS, GAMBIT_STAKE_MULTS};

use super::gambit_table_hud::{grid_order, range_cells, tier_step, unit_card_id};
use super::gambit_table_words::{self as w, Names};
use crate::js::{str_or_empty, to_number, truthy};

/// A field that is present and not null (`v != null`).
fn some(v: Option<&Value>) -> Option<&Value> {
    v.filter(|v| !v.is_null())
}

/// `x ?? d`.
fn or(v: Option<&Value>, d: Value) -> Value {
    some(v).cloned().unwrap_or(d)
}

/// An action row: its id, label and whether it is enabled, then any of `kind`, `why`, `strip`, `phone`, `armed`.
fn act(id: &str, label: String, enabled: bool, more: Value) -> Value {
    let mut m = Map::new();
    m.insert("id".into(), json!(id));
    m.insert("label".into(), json!(label));
    m.insert("enabled".into(), json!(enabled));
    if let Value::Object(o) = more {
        m.extend(o);
    }
    Value::Object(m)
}

/// A piece of the game by a JS number (`pieceById(st, id)`, strict: a number that is no piece's id finds none).
fn piece_of<'a>(st: &'a GambitState, id: Option<&Value>) -> Option<&'a GambitPiece> {
    let id = id?.as_f64()?;
    st.pieces.iter().find(|p| p.id as f64 == id)
}

/// `(c, r)` of a JS cell `[c, r]`, as `pieceAt`/`tileAt` read it: a whole number each, else no cell.
fn cell_of(v: &Value) -> Option<(i64, i64)> {
    let a = v.as_array()?;
    let n = |i: usize| a.get(i).and_then(Value::as_f64).filter(|x| x.fract() == 0.0).map(|x| x as i64);
    Some((n(0)?, n(1)?))
}

/// `stakePicks(r, purse, chosen)`: each multiplier's gold, lawful or the reason it is not, as the panel's tiles.
pub fn stake_picks_model(r: &Value, purse: f64, chosen: Option<&Value>) -> Vec<Value> {
    let stake = to_number(r.get("tier").and_then(|t| t.get("stake")));
    let night = to_number(r.get("nightLeft"));
    GAMBIT_STAKE_MULTS
        .iter()
        .map(|&m| {
            let gold = stake * m;
            let why = if gold > purse {
                Some(w::stake_purse(purse, gold))
            } else if gold > night {
                Some(w::stake_night(&or(r.get("name"), Value::Null), &or(r.get("nightLeft"), Value::Null)))
            } else {
                None
            };
            json!({
                "m": m,
                "gold": gold,
                "label": w::stake_label(m, gold),
                "enabled": why.is_none(),
                "chosen": chosen.and_then(Value::as_f64) == Some(m) && why.is_none(),
                "why": why,
            })
        })
        .collect()
}

/// `infoBox(st, info, crowns, regular, names)` with its words: a piece (its picture, name, side, numbers, reach, foes
/// in range, a king's warning) or a cell (its ground or its hazard); null when nothing is chosen or it is gone.
/// `players` is a watcher's two players' names (each side its player's), else null.
pub fn info_box_model(
    st: &GambitState,
    info: Option<&Value>,
    crowns: &Value,
    regular: &Value,
    players: Option<&Value>,
    names: Names,
) -> Value {
    let Some(info) = info.filter(|v| truthy(Some(v))) else { return Value::Null };
    let title = |pc: &GambitPiece| {
        if pc.king {
            w::king_name(w::crown_of(crowns, pc.side))
        } else {
            w::piece_name(pc, crowns, names)
        }
    };
    if some(info.get("piece")).is_some() {
        let Some(pc) = piece_of(st, info.get("piece")) else { return Value::Null };
        let name = title(pc);
        let hazard = hazard_at(&st.hazards, pc.col, pc.row)
            .map(|h| w::cell_words(tile_at(&st.tiles, pc.col, pc.row), Some(h), warnings_arm_at(st.round)));
        let foes: Vec<String> = foes_in_range(st, pc).into_iter().map(title).collect();
        let regular = match players {
            Some(n) => str_or_empty(usize::try_from(pc.side).ok().and_then(|s| n.get(s))),
            None => str_or_empty(Some(regular)),
        };
        let crown = if pc.king {
            usize::try_from(pc.side).ok().and_then(|s| crowns.get(s)).cloned().unwrap_or(Value::Null)
        } else {
            Value::Null
        };
        return json!({
            "kind": "piece",
            "id": pc.id,
            "card": if pc.king { None } else { unit_card_id(pc.unit) },
            "crown": crown,
            "name": name,
            "lines": w::piece_info_lines(&name, players.is_none() && pc.side == 0, &regular, pc, &foes, hazard.as_deref()),
        });
    }
    if let Some(cell) = info.get("cell").filter(|v| v.is_array()) {
        // tileAt answers -1 off the board (and for a cell that is no pair of whole numbers)
        let Some((c, r)) = cell_of(cell).filter(|&(c, r)| tile_at(&st.tiles, c, r) >= 0) else { return Value::Null };
        if let Some(pc) = piece_at(&st.pieces, c, r) {
            return info_box_model(st, Some(&json!({ "piece": pc.id })), crowns, regular, players, names);
        }
        let hz = hazard_at(&st.hazards, c, r);
        return json!({
            "kind": "cell",
            "col": c,
            "row": r,
            "lines": [w::cell_words(tile_at(&st.tiles, c, r), hz, warnings_arm_at(st.round))],
        });
    }
    Value::Null
}

/// The crowns' picks under the setup.
fn crowns_model(p: &Value) -> Value {
    let chosen = crown_index(p.get("crown").and_then(Value::as_str));
    GAMBIT_CROWNS
        .iter()
        .enumerate()
        .map(|(i, key)| json!({ "key": key, "i": i, "name": w::king_name(Some(key)), "chosen": chosen == i }))
        .collect()
}

/// `gambitHudModel(p)`: the panel's model. `p` is the session's bag as the JS documents it (phase, regulars, regular,
/// friendly, purse, stakeMult, crown, army, pressed, said, game, selected, staged, info, why, armed, the folds, log,
/// touch, more, online, canOnline, board, boardOpen).
pub fn gambit_hud_model(p: &Value, names: Names) -> Value {
    let phase = p.get("phase").and_then(Value::as_str).unwrap_or("");
    let regs: Vec<&Value> = p.get("regulars").and_then(Value::as_array).map(|a| a.iter().collect()).unwrap_or_default();
    let chosen_i = some(p.get("regular"))
        .and_then(Value::as_f64)
        .filter(|x| x.fract() == 0.0 && *x >= 0.0 && (*x as usize) < regs.len())
        .map(|x| x as usize);
    let chosen = chosen_i.map(|i| regs[i]);
    let friendly = truthy(p.get("friendly"));
    let for_fun = friendly || chosen.is_some_and(|c| truthy(c.get("forFun")));
    let purse = to_number(p.get("purse"));
    let tier_stake = |c: &Value| to_number(c.get("tier").and_then(|t| t.get("stake")));
    let short = chosen.is_some_and(|c| !for_fun && purse < tier_stake(c));
    let picks = chosen.filter(|_| !for_fun).map(|c| stake_picks_model(c, purse, p.get("stakeMult")));
    let stake = if for_fun || chosen.is_none() {
        0.0
    } else {
        picks
            .as_ref()
            .and_then(|l| l.iter().find(|x| x["chosen"] == json!(true)))
            .and_then(|x| x["gold"].as_f64())
            .unwrap_or(0.0)
    };
    let game = some(p.get("game"));
    let st: Option<GambitState> =
        game.and_then(|g| some(g.get("state"))).and_then(|s| serde_json::from_value(s.clone()).ok());
    let online = some(p.get("online")).filter(|v| truthy(Some(v)));
    let mut out = json!({
        "phase": or(p.get("phase"), Value::Null),
        "what": w::gambit_what(),
        "title": "",
        "next": "",
        "message": "",
        "tone": "",
        "guide": {
            "open": truthy(p.get("guideOpen")),
            "head": w::head("guide"),
            "paras": w::gambit_guide(online.map(|o| truthy(o.get("gold")))),
        },
        "words": { "open": truthy(p.get("wordsOpen")), "head": w::head("words"), "items": w::gambit_words(online.is_some()) },
        "setup": null,
        "army": null,
        "battle": null,
        "result": null,
        "actions": [],
        "log": p.get("log").and_then(Value::as_array).cloned().unwrap_or_default(),
        "touch": truthy(p.get("touch")),
        "more": truthy(p.get("more")),
    });
    let mut actions: Vec<Value> = Vec::new();
    let mut next = "chooseRegular";
    let mut next_args = json!({});
    let mut line: Option<String> = None;
    let step_args = |o: &Value| or(o.get("stepArgs"), json!({}));
    let online_step = |o: &Value| w::online_step(o.get("step").and_then(Value::as_str).unwrap_or(""), &step_args(o));
    let heads = || json!({ "regulars": w::head("regulars"), "stake": w::head("stake"), "crown": w::head("crown") });
    let tail_presses = |actions: &mut Vec<Value>| {
        actions.push(act("holdem", w::press("holdem"), true, json!({})));
        actions.push(act("iliac", w::press("iliac"), true, json!({})));
        actions.push(act("stand", w::press("stand"), true, json!({ "kind": "quiet" })));
    };
    let board_press = |actions: &mut Vec<Value>| {
        let label = if truthy(p.get("boardOpen")) { w::board_hide() } else { w::online_press("board") };
        actions.push(act("board", label, true, json!({})));
    };

    if phase == "setup" && online.is_some() {
        let o = online.unwrap_or(&Value::Null);
        out["title"] = json!(w::gambit_title(phase, 0, false, &Value::Null));
        let seats: Vec<Value> = o
            .get("seats")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(|x| json!({ "line": w::online_seat(Some(x)), "mine": truthy(x.get("mine")) }))
            .collect();
        out["setup"] = json!({
            "heads": heads(),
            "online": { "head": w::online_head(), "seats": seats },
            "regulars": [],
            "stakes": null,
            "stakeLine": null,
            "crowns": crowns_model(p),
            "kingLine": w::king_line(),
        });
        line = Some(online_step(o));
        let can_sit = truthy(o.get("canSit"));
        actions.push(act(
            "sit",
            w::online_press("sit"),
            can_sit,
            json!({ "kind": "primary", "why": if can_sit { None } else { Some(w::online_step("full", &json!({}))) } }),
        ));
        if truthy(o.get("canBoard")) {
            board_press(&mut actions);
        }
        actions.push(act("regulars", w::online_press("regulars"), true, json!({})));
        tail_presses(&mut actions);
    } else if phase == "setup" {
        out["title"] = json!(w::gambit_title(phase, 0, false, &Value::Null));
        let regulars: Vec<Value> = regs
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let tier = r.get("tier").unwrap_or(&Value::Null);
                let key = tier.get("key").and_then(Value::as_str).unwrap_or("");
                let l = w::regular_lines(tier, &or(r.get("nightLeft"), Value::Null), truthy(r.get("forFun")), friendly);
                let mut m = json!({
                    "i": i,
                    "tierKey": or(tier.get("key"), Value::Null),
                    "step": tier_step(key),
                    "chosen": chosen_i == Some(i),
                    "tier": l.tier,
                    "fields": l.fields,
                    "least": l.least,
                    "blurb": l.blurb,
                    "night": l.night,
                });
                if let Some(n) = r.get("name") {
                    m["name"] = n.clone();
                }
                m
            })
            .collect();
        let stake_line =
            chosen.filter(|_| !for_fun && stake != 0.0).map(|c| w::stake_what(stake, &or(c.get("name"), Value::Null)));
        out["setup"] = json!({
            "heads": heads(),
            "regulars": regulars,
            "stakes": picks,
            "stakeLine": stake_line,
            "crowns": crowns_model(p),
            "kingLine": w::king_line(),
        });
        if let Some(c) = chosen {
            let name = or(c.get("name"), Value::Null);
            if friendly {
                next = "online";
            } else if truthy(c.get("forFun")) {
                next = "forFun";
                next_args = json!({ "name": name });
            } else if short {
                next = "short";
                next_args =
                    json!({ "name": name, "stake": or(c.get("tier").and_then(|t| t.get("stake")), Value::Null) });
            } else if stake == 0.0 {
                next = "chooseStake";
            } else {
                next = "chooseKing";
            }
        } else {
            next = if regs.is_empty() { "noRegular" } else { "chooseRegular" };
        }
        let ready = chosen.is_some() && (for_fun || (!short && stake > 0.0));
        actions.push(act(
            "next",
            w::press("next"),
            ready,
            json!({ "kind": "primary", "why": if ready { None } else { Some(w::next_step(next, &next_args)) } }),
        ));
        if truthy(p.get("canOnline")) {
            actions.push(act("online", w::online_press("online"), true, json!({})));
        }
        tail_presses(&mut actions);
    } else if phase == "army" {
        let army: Vec<i64> = p
            .get("army")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_f64)
            .map(|x| x as i64)
            .collect();
        let left = KG_POINT_BUDGET - army_cost(&army);
        out["title"] = json!(w::gambit_title(phase, 0, false, &Value::Null));
        let pressed_id = some(p.get("pressed")).and_then(Value::as_f64);
        let pressed = pressed_id.and_then(|id| roster_unit(id as i64).filter(|u| u.id as f64 == id));
        let unit = pressed.map(|u| {
            json!({
                "id": u.id,
                "card": unit_card_id(u.id),
                "name": names(u.id),
                "line": w::unit_line(u),
                "cost": w::unit_cost(u.cost),
                "said": or(p.get("said"), Value::Null),
            })
        });
        let grid: Vec<Value> = grid_order(&|id| names(id))
            .into_iter()
            .filter_map(roster_unit)
            .map(|u| {
                let ok = can_recruit(&army, u.id, KG_POINT_BUDGET);
                json!({
                    "id": u.id,
                    "card": unit_card_id(u.id),
                    "name": names(u.id),
                    "chips": w::unit_chips(u),
                    "ok": ok,
                    "dim": !ok,
                    "chosen": pressed_id == Some(u.id as f64),
                })
            })
            .collect();
        let cost_of = |id: i64| roster_unit(id).map_or(0, |u| u.cost);
        let mut rows: Vec<(usize, i64)> = army.iter().copied().enumerate().collect();
        rows.sort_by(|a, b| cost_of(b.1).cmp(&cost_of(a.1)).then(a.0.cmp(&b.0)));
        let rows: Vec<Value> = rows
            .into_iter()
            .map(|(at, id)| json!({ "at": at, "id": id, "name": names(id), "cost": w::unit_cost(cost_of(id)) }))
            .collect();
        out["army"] = json!({
            "heads": { "unit": w::head("unit"), "grid": w::head("grid"), "army": w::head("army") },
            "chips": [w::army_points_left(left), w::units_held(army.len())],
            "unit": unit,
            "grid": grid,
            "rows": rows,
            "kingLine": w::army_king_line(p.get("crown").and_then(Value::as_str)),
            "remove": w::press("remove"),
        });
        next = if army.is_empty() { "addUnit" } else { "start" };
        let least = kg_roster().iter().map(|u| u.cost).min().unwrap_or(0);
        let fill_why = if army.len() >= KG_MAX_UNITS {
            Some(w::army_full())
        } else if left < least {
            Some(w::army_spent())
        } else {
            None
        };
        actions.push(act("autofill", w::press("autofill"), fill_why.is_none(), json!({ "why": fill_why })));
        actions.push(act(
            "clear",
            w::press("clear"),
            !army.is_empty(),
            json!({ "why": if army.is_empty() { Some(w::army_empty()) } else { None } }),
        ));
        if let Some(o) = online {
            let step = o.get("step").and_then(Value::as_str);
            if !army.is_empty() || step == Some("theirReady") {
                line = Some(online_step(o));
            }
            let gold = truthy(o.get("gold"));
            let stakes: Vec<&Value> =
                o.get("stakes").and_then(Value::as_array).map(|a| a.iter().collect()).unwrap_or_default();
            let ready = truthy(o.get("ready"));
            let pick = if gold { stakes.iter().copied().find(|x| truthy(x.get("chosen"))) } else { None };
            if gold {
                let picks: Vec<Value> = stakes
                    .iter()
                    .map(|x| {
                        let why = some(x.get("why")).cloned().unwrap_or_else(|| {
                            if ready {
                                json!(w::stake_while_ready())
                            } else {
                                Value::Null
                            }
                        });
                        json!({
                            "n": x.get("n"),
                            "label": w::stake_pick(&or(x.get("n"), Value::Null)),
                            "enabled": truthy(x.get("enabled")),
                            "chosen": truthy(x.get("chosen")),
                            "why": why,
                        })
                    })
                    .collect();
                out["army"]["stakes"] = json!({
                    "head": w::stake_head(),
                    "picks": picks,
                    "line": pick.map(|x| w::stake_online(&or(x.get("n"), Value::Null))),
                });
                if !army.is_empty() && pick.is_none() && !ready {
                    line = Some(w::stake_choose());
                }
            }
            actions.push(act("leave", w::online_press("leave"), true, json!({})));
            let ready_why = if army.is_empty() {
                json!(w::refusal_words("empty", "", ""))
            } else if gold && pick.is_none() {
                json!(w::stake_choose())
            } else if let Some(x) = pick.filter(|x| gold && !truthy(x.get("enabled"))) {
                or(x.get("why"), Value::Null)
            } else {
                Value::Null
            };
            actions.push(if ready {
                act("unready", w::online_press("unready"), true, json!({ "kind": "primary" }))
            } else if truthy(o.get("staking")) {
                act("ready", w::online_press("staking"), false, json!({ "kind": "primary", "why": w::staking_wait() }))
            } else {
                let label = pick
                    .map_or_else(|| w::online_press("ready"), |x| w::press_ready_stake(&or(x.get("n"), Value::Null)));
                act("ready", label, !truthy(Some(&ready_why)), json!({ "kind": "primary", "why": ready_why }))
            });
        } else {
            actions.push(act("back", w::press("back"), true, json!({})));
            actions.push(act(
                "start",
                if stake != 0.0 { w::press_start(stake) } else { w::press("startFun") },
                !army.is_empty(),
                json!({
                    "kind": "primary",
                    "why": if army.is_empty() { Some(w::refusal_words("empty", "", "")) } else { None },
                }),
            ));
        }
        actions.push(act("stand", w::press("stand"), true, json!({ "kind": "quiet" })));
    } else if let (Some(st), Some(game)) = (st.as_ref(), game) {
        let watching = online.is_some_and(|o| truthy(o.get("watching")));
        let decided = truthy(game.get("decided")) || truthy(game.get("over"));
        let crowns = game.get("crowns").cloned().unwrap_or(Value::Null);
        let name = or(game.get("name"), Value::Null);
        let players = online.and_then(|o| some(o.get("names")));
        let player = |s: i64| or(players.and_then(|n| n.get(s as usize)), json!(""));
        let mine = !watching && st.turn == 0 && st.over.is_none() && !decided;
        let names_of = |id: i64| {
            piece_by_id(&st.pieces, id).map_or_else(|| "?".to_string(), |pc| w::piece_name(pc, &crowns, names))
        };
        let sel = if mine { piece_of(st, some(p.get("selected"))) } else { None };
        let lit: Vec<[i64; 2]> = sel.filter(|s| s.side == 0).map(|s| reachable(st, s)).unwrap_or_default();
        let targets: Vec<i64> = sel
            .filter(|s| s.side == 0)
            .map(|s| foes_in_range(st, s).iter().map(|x| x.id).collect())
            .unwrap_or_default();
        let info = p.get("info");
        let shown = match info.filter(|v| truthy(Some(v))) {
            Some(i) if some(i.get("piece")).is_some() => piece_of(st, i.get("piece")),
            Some(i) if i.get("cell").is_some_and(Value::is_array) => {
                i.get("cell").and_then(cell_of).and_then(|(c, r)| piece_at(&st.pieces, c, r))
            }
            _ => None,
        };
        if phase == "battle" {
            out["title"] = json!(w::gambit_title(
                if decided { "over" } else { phase },
                st.round,
                !watching && st.turn == 0,
                &if watching { player(st.turn) } else { name.clone() },
            ));
            let dealt = |s: usize| {
                to_number(game.get("dealt").and_then(|d| d.get(s)).filter(|v| !v.is_null()).or(Some(&json!(0))))
            };
            let fallen: Vec<f64> = [0usize, 1]
                .iter()
                .map(|&s| dealt(s) - st.pieces.iter().filter(|x| x.side == s as i64).count() as f64)
                .collect();
            let mut chips = Vec::new();
            if let Some(clock) = online.and_then(|o| some(o.get("clock"))) {
                chips.push(json!({ "key": "clock", "text": w::clock_chip(clock) }));
            }
            chips.push(if watching {
                json!({
                    "key": "actions",
                    "pips": st.actions,
                    "of": KG_ACTIONS_PER_TURN,
                    "text": w::actions_left_of(&player(st.turn), st.actions),
                })
            } else {
                let n = if st.turn == 0 { st.actions } else { 0 };
                json!({ "key": "actions", "pips": n, "of": KG_ACTIONS_PER_TURN, "text": w::actions_left(n) })
            });
            let theirs = if watching { player(1) } else { name.clone() };
            chips.push(json!({
                "key": "potionsMine",
                "more": true,
                "text": if watching { w::potions_chip(false, st.potions[0], &player(0)) } else { w::potions_chip(true, st.potions[0], &name) },
            }));
            chips.push(
                json!({ "key": "potionsTheirs", "more": true, "text": w::potions_chip(false, st.potions[1], &theirs) }),
            );
            chips.push(json!({
                "key": "fallenMine",
                "more": true,
                "text": if watching { w::fallen_chip(false, fallen[0].max(0.0), &player(0)) } else { w::fallen_chip(true, fallen[0].max(0.0), &name) },
            }));
            chips.push(json!({ "key": "fallenTheirs", "more": true, "text": w::fallen_chip(false, fallen[1].max(0.0), &theirs) }));
            let selected = some(p.get("selected"));
            let sides: Vec<Vec<Value>> = [0i64, 1]
                .iter()
                .map(|&s| {
                    st.pieces
                        .iter()
                        .filter(|x| x.side == s)
                        .map(|x| {
                            json!({
                                "id": x.id,
                                "name": names_of(x.id),
                                "hp": x.hp,
                                "max": x.max_hp,
                                "health": w::health_of(x.hp, x.max_hp),
                                "king": x.king,
                                "selected": selected.and_then(Value::as_f64) == Some(x.id as f64),
                                "mine": s == 0,
                            })
                        })
                        .collect()
                })
                .collect();
            let watch_names = if watching { Some(players.cloned().unwrap_or(Value::Null)) } else { None };
            let info_box =
                info_box_model(st, info, &crowns, &name, watch_names.as_ref().filter(|v| !v.is_null()), names);
            out["battle"] = json!({
                "chips": chips,
                "layout": w::layout_name(&st.layout),
                "info": info_box,
                "armies": { "open": truthy(p.get("armiesOpen")), "head": w::head("armies"), "sides": sides },
                "lit": lit,
                "targets": targets,
                "range": shown.or(sel).map(|x| range_cells(st, x)).unwrap_or_default(),
                "selected": sel.map(|s| s.id),
                "staged": or(p.get("staged"), Value::Null),
            });
            next = if !mine {
                if st.ending && st.turn == 0 {
                    "ending"
                } else {
                    "theirTurn"
                }
            } else if sel.is_some() {
                "piece"
            } else if warnings_arm_at(st.round) == st.round && st.hazards.iter().any(|h| !h.active) {
                "warnings"
            } else {
                "yourTurn"
            };
            if st.turn == 0 && st.ending {
                next = "ending";
            }
            if decided {
                next = "decided";
            }
            next_args = json!({ "name": name, "n": st.actions });
            if watching {
                line = Some(w::online_step("watch", &json!({ "a": player(0), "b": player(1) })));
                actions.push(act("regulars", w::online_press("regulars"), true, json!({ "strip": true })));
                actions.push(act("stand", w::press("stand"), true, json!({ "kind": "quiet", "strip": true })));
                actions.push(act(
                    "more",
                    w::press("more"),
                    true,
                    json!({ "kind": "quiet", "strip": true, "phone": true }),
                ));
            }
            let staked = to_number(game.get("stake")) > 0.0;
            let staged = some(p.get("staged")).filter(|v| truthy(Some(v)));
            if watching {
                // the watcher's two presses, above
            } else if let Some(s) = staged.filter(|_| mine) {
                if s.get("kind").and_then(Value::as_str) == Some("attack") {
                    let target = piece_of(st, s.get("target"));
                    let label = w::press_strike(&target.map_or_else(|| "?".to_string(), |t| names_of(t.id)));
                    actions.push(act("strike", label, target.is_some(), json!({ "kind": "primary", "strip": true })));
                } else {
                    actions.push(act("move", w::press("moveHere"), true, json!({ "kind": "primary", "strip": true })));
                }
                actions.push(act("cancel", w::press("cancel"), true, json!({ "strip": true })));
            } else {
                if let Some(s) = sel {
                    let healed = KG_POTION_HEAL.min(s.max_hp - s.hp);
                    let why = if s.hp >= s.max_hp {
                        Some(w::refusal_words("full", &names_of(s.id), ""))
                    } else if st.potions[0] <= 0 {
                        Some(w::refusal_words("potions", "", ""))
                    } else {
                        None
                    };
                    let label = w::press_drink(&names_of(s.id), healed);
                    actions.push(act("drink", label, why.is_none(), json!({ "why": why, "strip": true })));
                    if truthy(p.get("touch")) {
                        actions.push(act("cancel", w::press("cancel"), true, json!({ "strip": true })));
                    }
                }
                let why = if mine {
                    None
                } else if st.turn == 0 && st.ending {
                    Some(w::refusal_words("ending", "", ""))
                } else {
                    Some(w::refusal_words("turn", "", ""))
                };
                actions.push(act(
                    "end",
                    w::press("endTurn"),
                    mine && !st.ending,
                    json!({ "kind": "primary", "why": why, "strip": true }),
                ));
            }
            if !watching {
                let armed = p.get("armed").and_then(Value::as_str);
                let stake_v = or(game.get("stake"), Value::Null);
                let forfeit = if armed == Some("forfeit") {
                    w::press("armed")
                } else if staked {
                    w::press_forfeit(&stake_v)
                } else {
                    w::press("forfeitFun")
                };
                actions.push(act(
                    "forfeit",
                    forfeit,
                    !decided,
                    json!({ "kind": "warn", "armed": armed == Some("forfeit") }),
                ));
                let stand = if armed == Some("stand") {
                    w::press("armed")
                } else if staked {
                    w::press_stand_cost(&stake_v)
                } else {
                    w::press("stand")
                };
                actions.push(act("stand", stand, true, json!({ "kind": "warn", "armed": armed == Some("stand") })));
                actions.push(act(
                    "more",
                    w::press("more"),
                    true,
                    json!({ "kind": "quiet", "strip": true, "phone": true }),
                ));
            }
        } else {
            out["title"] = json!(w::gambit_title("over", 0, false, &Value::Null));
            let over = or(game.get("over"), json!({ "winner": null, "by": "void" }));
            let winner = over.get("winner").and_then(Value::as_f64);
            let by = over.get("by").and_then(Value::as_str).unwrap_or("");
            let fallen_crown = match winner {
                Some(0.0) => crowns.get(1).cloned().filter(|v| truthy(Some(v))),
                Some(1.0) => crowns.get(0).cloned().filter(|v| truthy(Some(v))),
                _ => None,
            };
            let won_by = some(over.get("winner")).is_some() && by != "void";
            let head = if watching && won_by {
                w::watch_win(&player(winner.map_or(-1, |x| x as i64)))
            } else {
                w::result_head(winner, by)
            };
            let names_v = or(players, json!([]));
            out["result"] = json!({
                "head": head,
                "tone": if watching { "" } else if winner == Some(0.0) { "won" } else if winner == Some(1.0) { "lost" } else { "" },
                "king": fallen_crown.filter(|_| by == "king").map(|c| w::king_falls(c.as_str())),
                "why": if online.is_some() && !watching { w::online_end(winner, over.get("how").and_then(Value::as_str), &name) } else { None },
                "gold": if watching {
                    w::watch_gold(winner, by, &or(game.get("pot"), json!(0)), &names_v)
                } else {
                    w::result_gold(winner, by, &or(game.get("stake"), Value::Null), &name)
                },
                "night": if truthy(game.get("nightSpent")) { Some(w::night_spent(&name)) } else { None },
            });
            next = "over";
            if let Some(o) = online {
                if !watching {
                    line = Some(w::online_step("over", &json!({})));
                    actions.push(act("again", w::press("again"), true, json!({ "kind": "primary" })));
                } else {
                    line = Some(online_step(o));
                    if truthy(o.get("canSit")) {
                        actions.push(act("sit", w::online_press("sit"), true, json!({ "kind": "primary" })));
                    }
                }
                if truthy(o.get("canBoard")) {
                    board_press(&mut actions);
                }
                actions.push(act("regulars", w::online_press("regulars"), true, json!({})));
            } else {
                actions.push(act("again", w::press("again"), true, json!({ "kind": "primary" })));
                actions.push(act("army", w::press("changeArmy"), true, json!({})));
                actions.push(act("regulars", w::press("otherRegular"), true, json!({})));
            }
            actions.push(act("stand", w::press("leave"), true, json!({ "kind": "quiet" })));
        }
    }
    // the season board, as read: a top ten, the reader's own, its Grandmaster, what the title needs
    if let (Some(_), true, Some(b)) =
        (online, truthy(p.get("boardOpen")), some(p.get("board")).filter(|v| truthy(Some(v))))
    {
        out["board"] = match b.as_str() {
            Some(s @ ("reading" | "failed")) => json!({
                "head": w::online_press("board"),
                "rows": [],
                "lines": [if s == "reading" { w::board_reading() } else { w::board_failed() }],
            }),
            _ => {
                let rows: Vec<&Value> =
                    b.get("rows").and_then(Value::as_array).map(|a| a.iter().collect()).unwrap_or_default();
                let me = some(b.get("me")).filter(|m| truthy(Some(m)) && truthy(m.get("games")));
                let you = me.map(|m| {
                    let rank = rows
                        .iter()
                        .copied()
                        .chain(some(b.get("pinned")).filter(|v| truthy(Some(v))))
                        .find(|r| truthy(r.get("you")))
                        .and_then(|r| some(r.get("rank")))
                        .cloned()
                        .unwrap_or(json!(0));
                    let mut m = m.clone();
                    if let Some(o) = m.as_object_mut() {
                        o.insert("rank".into(), rank);
                    }
                    m
                });
                json!({
                    "head": w::board_head(&or(b.get("season").and_then(|s| s.get("n")), json!(0))),
                    "rows": rows.iter().map(|r| json!({ "line": w::board_row(r), "you": truthy(r.get("you")) })).collect::<Vec<_>>(),
                    "lines": [
                        w::board_you(you.as_ref()),
                        w::board_champion(&or(b.get("champion").and_then(|c| c.get("name")), Value::Null)),
                        w::board_needs(
                            &or(b.get("titleNeeds").and_then(|c| c.get("games")), json!(0)),
                            &or(b.get("titleNeeds").and_then(|c| c.get("foes")), json!(0)),
                        ),
                    ],
                })
            }
        };
    }
    let next_line = line.unwrap_or_else(|| w::next_step(next, &next_args));
    out["message"] = some(p.get("why")).cloned().unwrap_or_else(|| json!(next_line));
    out["next"] = json!(next_line);
    out["actions"] = Value::Array(actions);
    let turn_mine = st.as_ref().is_some_and(|s| s.turn == 0 && !s.ending);
    out["tone"] = json!(if truthy(p.get("why")) {
        "warn"
    } else if phase == "battle" && !online.is_some_and(|o| truthy(o.get("watching"))) && turn_mine {
        "turn"
    } else if phase == "battle" {
        "wait"
    } else {
        ""
    });
    out
}
