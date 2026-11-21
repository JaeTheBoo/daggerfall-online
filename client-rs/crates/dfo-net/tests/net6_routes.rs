//! The dfo-ui-social windows' presses held to the JS: `conformance/net6/routes.mjs` drove each press's request
//! through the real JS books (noticeBook, marketBook, townSeatBook, profBook) and the account client over a fake fetch
//! (fixtures/net6/routes/cases.json); the same press routes here to the same requests, in order, with a request id of
//! the same book (its letter), kept or minted anew as the JS's book kept it after each answer. The board and the
//! region are past the Iliac Bay (region 61, pixel 1650,-220). Every other press is in the table below.

use dfo_intent::UiAsk;
use dfo_net::ui::enh::PostHead;
use dfo_net::ui::social::{ChapterAct, InsigniaRow, MarketLine, MarketRow, OrderRow, SeatLine, SocialBooks};
use dfo_net::ui::{route, UiBooks, UiRoute};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;

fn fixture() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net6/routes/cases.json");
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs net6)", p.display()));
    serde_json::from_str(&text).expect("fixture is JSON")
}

fn s(v: &Value) -> String {
    v.as_str().expect("a string").to_string()
}

fn i(v: &Value) -> i64 {
    v.as_i64().expect("an integer")
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().map(s).collect()
}

fn opt_i(v: &Value) -> Option<i64> {
    v.as_i64()
}

fn order(v: &Value) -> OrderRow {
    OrderRow {
        id: s(&v["id"]),
        price: i(&v["price"]),
        units: i(&v["units"]),
        left: i(&v["left"]),
        region: i(&v["region"]),
        road: v["road"].as_f64(),
        have: i(&v["have"]),
    }
}

fn seat_line(v: &Value) -> SeatLine {
    if let Some(w) = v.as_str() {
        return match w {
            "Sign" => SeatLine::Sign,
            "Unsign" => SeatLine::Unsign,
            "Hire" => SeatLine::Hire,
            "Enter" => SeatLine::Enter,
            "Tithe" => SeatLine::Tithe,
            "Edict" => SeatLine::Edict,
            "EdictBack" => SeatLine::EdictBack,
            "Window" => SeatLine::Window,
            "Gift" => SeatLine::Gift,
            o => panic!("seat line {o}"),
        };
    }
    let (k, x) = v.as_object().and_then(|m| m.iter().next()).expect("a seat line");
    match k.as_str() {
        "WithdrawHire" => SeatLine::WithdrawHire { handle: s(x) },
        "Politics" => SeatLine::Politics { act: s(&x[0]), tag: s(&x[1]) },
        "Offer" => SeatLine::Offer(x.as_str().map(str::to_string)),
        "Works" => SeatLine::Works { work: s(&x[0]), port: x[1].as_bool().unwrap() },
        o => panic!("seat line {o}"),
    }
}

/// The routes' books as the fixture sets them, each field by its Rust name.
fn set_books(b: &mut SocialBooks, f: &Value) {
    for (k, v) in f.as_object().expect("books") {
        match k.as_str() {
            "character" => b.character = v.as_str().map(str::to_string),
            "realm" => b.realm = v.as_str().map(str::to_string),
            "now_ms" => b.now_ms = v.as_f64().unwrap(),
            "in_party" => b.in_party = v.as_bool().unwrap(),
            "in_guild" => b.in_guild = v.as_bool().unwrap(),
            "peer_why" => {
                b.peer_why = v
                    .as_object()
                    .unwrap()
                    .iter()
                    .map(|(k, w)| (k.clone(), [w[0].as_str().map(str::to_string), w[1].as_str().map(str::to_string)]))
                    .collect()
            }
            "seat_tribute_room" => b.seat_tribute_room = opt_i(v),
            "region" => b.region = opt_i(v),
            "board_map" => b.board_map = opt_i(v),
            "notice_tab" => b.notice_tab = s(v),
            "notes" => b.notes = v.as_object().unwrap().iter().map(|(k, x)| (k.clone(), s(x))).collect(),
            "writs" => b.writs = strings(v),
            "chapters" => {
                b.chapters = v
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|c| dfo_net::ui::social::ChapterCard {
                        faction: c["faction"].clone(),
                        acts: c["acts"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|a| match a.as_object().and_then(|m| m.iter().next()) {
                                Some((k, x)) if k == "Focus" => ChapterAct::Focus(x.clone()),
                                Some((k, x)) if k == "Back" => ChapterAct::Back(x.clone()),
                                Some((k, x)) if k == "Patron" => ChapterAct::Patron(i(x)),
                                o => panic!("chapter act {o:?}"),
                            })
                            .collect(),
                    })
                    .collect()
            }
            "market_hubs" => b.market_hubs = v.clone(),
            "market_board" => b.market_board = v.as_array().map(|a| [i(&a[0]), i(&a[1])]),
            "market_families" => b.market_families = strings(v),
            "market_held" => b.market_held = strings(v),
            "market_rows" => {
                b.market_rows = v
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|r| MarketRow {
                        id: s(&r["id"]),
                        gold: r["gold"].as_bool().unwrap(),
                        next: opt_i(&r["next"]),
                        price: i(&r["price"]),
                        region: i(&r["region"]),
                        road: r["road"].as_f64(),
                        mine: r["mine"].as_bool().unwrap(),
                    })
                    .collect()
            }
            "market_lines" => {
                b.market_lines = v
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|sec| {
                        sec.as_array()
                            .unwrap()
                            .iter()
                            .map(|l| match l.as_object().and_then(|m| m.iter().next()) {
                                Some((k, x)) if k == "Cancel" => MarketLine::Cancel(s(x)),
                                Some((k, x)) if k == "Withdraw" => MarketLine::Withdraw(s(x)),
                                Some((k, x)) if k == "Fill" => MarketLine::Fill(order(x)),
                                _ => MarketLine::CollectGold,
                            })
                            .collect()
                    })
                    .collect()
            }
            "seat_key" => b.seat_key = opt_i(v),
            "seat_region" => b.seat_region = opt_i(v),
            "chapters_held" => b.chapters_held = v.as_bool().unwrap(),
            "seat_tithe_cap" => b.seat_tithe_cap = opt_i(v),
            "seat_battle" => b.seat_battle = v.as_array().unwrap().iter().map(seat_line).collect(),
            "seat_mine" => b.seat_mine = v.as_array().unwrap().iter().map(seat_line).collect(),
            "seat_orders" => b.seat_orders = v.as_array().unwrap().iter().map(seat_line).collect(),
            "insignia" => {
                b.insignia = v
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|r| InsigniaRow {
                        id: s(&r["id"]),
                        key: s(&r["key"]),
                        kind: s(&r["kind"]),
                        slot: r["slot"].as_str().map(str::to_string),
                        worn: r["worn"].as_bool().unwrap(),
                    })
                    .collect()
            }
            "panoply" => b.panoply = strings(v),
            "draft" => b.draft = v.as_object().unwrap().clone(),
            o => panic!("unknown book {o}"),
        }
    }
}

/// The account requests a route sends, in order, each id as its book's letter and `*`, and the ids themselves.
fn requests(r: &UiRoute, out: &mut Vec<Value>, rids: &mut Vec<String>) {
    match r {
        UiRoute::Account(a) => {
            let mut body = a.body.clone();
            if let Some(rid) = body.as_mut().and_then(|b| b.get_mut("rid")).filter(|r| r.is_string()) {
                let id = rid.as_str().unwrap().to_string();
                assert_eq!(id.len(), 16, "{id}");
                assert!(id[1..].bytes().all(|c| c.is_ascii_digit() || c.is_ascii_lowercase()), "{id}");
                *rid = json!(format!("{}*", &id[..1]));
                rids.push(id);
            }
            out.push(json!({"kind": "Account", "method": a.method, "path": a.path, "body": body}));
        }
        UiRoute::Many(all) => all.iter().for_each(|x| requests(x, out, rids)),
        _ => {}
    }
}

#[test]
fn the_social_windows_presses_are_the_js_requests() {
    let f = fixture();
    let cases = f["cases"].as_array().expect("cases");
    assert!(cases.len() >= 80, "{}", cases.len());
    let mut books = UiBooks::default();
    // the post box and opened piece routes.mjs gave its PostBox
    books.enh.post = vec![
        PostHead { id: "p-gift".into(), item: true, claimed: false },
        PostHead { id: "p-letter".into(), item: false, claimed: false },
    ];
    books.enh.post_opened = vec!["p-read".into()];
    let mut groups: HashMap<String, String> = HashMap::new();
    for c in cases {
        // each press over the base books, then this case's own
        let rids = std::mem::take(&mut books.social.rids);
        books.social = SocialBooks { rids, ..SocialBooks::default() };
        set_books(&mut books.social, &f["books"]);
        if c["b"].is_object() {
            set_books(&mut books.social, &c["b"]);
        }
        let a = UiAsk { screen: s(&c["screen"]), verb: s(&c["verb"]), args: strings(&c["args"]) };
        let r = route(&a, &mut books);
        let (mut got, mut ids) = (Vec::new(), Vec::new());
        requests(&r, &mut got, &mut ids);
        assert_eq!(Value::Array(got), c["routes"], "{a:?} -> {r:?}");
        if let Some(g) = c["group"].as_str() {
            let id = ids.first().cloned().unwrap_or_default();
            if let Some(same) = c["keep"].as_bool() {
                assert_eq!(groups.get(g) == Some(&id), same, "{a:?}: the id kept or minted as the JS's book");
            }
            groups.insert(g.to_string(), id);
        }
        for id in &ids {
            books.social.rids.answered(id, c["answer"].is_null(), c["answer"].as_str());
        }
    }
}

/// Every other press of the dfo-ui-social windows, with the route kind it takes.
#[test]
fn the_other_social_presses_route_as_the_js_hands_them() {
    let mut books = UiBooks::default();
    let window = [
        ("chat", "Open", vec![]),
        ("chat", "Tab", vec!["party"]),
        ("social", "Close", vec![]),
        ("notice", "View", vec![]),
        ("market", "EditQuery", vec![]),
        ("market", "BidStep", vec!["row=0", "dir=1"]),
        ("account", "Go", vec!["Login"]),
        ("stable", "Rename", vec![]),
    ];
    for (screen, verb, args) in window {
        let a = UiAsk { screen: screen.into(), verb: verb.into(), args: args.iter().map(|s| s.to_string()).collect() };
        assert_eq!(route(&a, &mut books), UiRoute::Window, "{a:?}");
    }
    let local = [
        ("chat", "Social", vec![]),
        ("chat", "Send", vec!["tab=local", "text=/roll 2d6"]),
        ("social", "KeepLetter", vec!["m-1"]),
        ("social", "Journey", vec!["OpenMap"]),
        ("notice", "Answer", vec!["n:1"]),
        ("notice", "TakeLine", vec!["l-1"]),
        ("companions", "Errand", vec!["id=r1", "place=3", "venture=1"]),
        ("stable", "Summon", vec![]),
        ("family", "PlayAs", vec!["c-2"]),
        ("save", "Save", vec!["one"]),
        ("broker", "BuyOffer", vec!["0"]),
        ("credits", "OpenLink", vec!["https://example.org"]),
        ("chargen", "Next", vec![]),
    ];
    for (screen, verb, args) in local {
        let a = UiAsk { screen: screen.into(), verb: verb.into(), args: args.iter().map(|s| s.to_string()).collect() };
        assert!(matches!(route(&a, &mut books), UiRoute::Local(_)), "{a:?}");
    }
    // the relay's social acts: src/ui/socialPanel.js's buttons and the chat roster's two (`socialRowActions`)
    let relay = [
        ("social", "FriendAccept", "aBob1", json!({"k": "friend.accept", "acct": "aBob1"})),
        ("social", "FriendRemove", "aBob1", json!({"k": "friend.remove", "acct": "aBob1"})),
        ("social", "Invite", "aBob1", json!({"k": "party.invite", "acct": "aBob1"})),
        ("social", "PartyAccept", "P1", json!({"k": "party.accept", "party": "P1"})),
        ("social", "PartyKick", "aBob1", json!({"k": "party.kick", "acct": "aBob1"})),
        ("social", "PartyLeave", "", json!({"k": "party.leave"})),
    ];
    for (screen, verb, arg, act) in relay {
        let args = if arg.is_empty() { vec![] } else { vec![arg.to_string()] };
        let a = UiAsk { screen: screen.into(), verb: verb.into(), args };
        assert_eq!(route(&a, &mut books), UiRoute::RelaySend { send: "send_social", arg: act }, "{a:?}");
    }
    let row = |i: &str| UiAsk {
        screen: "chat".into(),
        verb: "RowAction".into(),
        args: vec!["peer=p9".into(), format!("index={i}")],
    };
    assert_eq!(
        route(&row("0"), &mut books),
        UiRoute::RelaySend { send: "send_social", arg: json!({"k": "friend.request", "peer": "p9"}) }
    );
    assert_eq!(
        route(&row("1"), &mut books),
        UiRoute::RelaySend { send: "send_social", arg: json!({"k": "party.invite", "peer": "p9"}) }
    );
    // a spoken line: Local through the presence session, Party and Guild down the social link with their `ch`
    let said = |tab: &str, text: &str| UiAsk {
        screen: "chat".into(),
        verb: "Send".into(),
        args: vec![format!("tab={tab}"), format!("text={text}")],
    };
    assert_eq!(
        route(&said("local", "hail :smile:"), &mut books),
        UiRoute::Chat { text: "hail \u{1f604}".into(), ch: None, me: false }
    );
    // src/scenes/world.js chatSend: no party, no guild - the tab says so and nothing is sent
    use dfo_net::ui::social::{NO_GUILD_TEXT, NO_PARTY_TEXT};
    assert_eq!(route(&said("party", "/me waves"), &mut books), UiRoute::Local(NO_PARTY_TEXT));
    assert_eq!(route(&said("guild", "muster"), &mut books), UiRoute::Local(NO_GUILD_TEXT));
    books.social.in_party = true;
    books.social.in_guild = true;
    assert_eq!(
        route(&said("party", "/me waves"), &mut books),
        UiRoute::Chat { text: "waves".into(), ch: Some("party".into()), me: true }
    );
    assert_eq!(
        route(&said("guild", "muster"), &mut books),
        UiRoute::Chat { text: "muster".into(), ch: Some("guild".into()), me: false }
    );
    // a roster act src/net/social.js actionsFor refuses is off, its reason said; the other act of the row stays open
    books.social.peer_why.insert("p9".into(), [None, Some("the party is full".into())]);
    assert_eq!(route(&row("1"), &mut books), UiRoute::Local("the party is full"));
    assert_eq!(
        route(&row("0"), &mut books),
        UiRoute::RelaySend { send: "send_social", arg: json!({"k": "friend.request", "peer": "p9"}) }
    );
    // no character, no seat: the JS asks nothing
    let a = UiAsk { screen: "seat".into(), verb: "Pledge".into(), args: vec![] };
    assert_eq!(route(&a, &mut books), UiRoute::Refused);
}

/// The enhanced screens' presses the panel hands on (dfo-app `panels/enh.rs`), the hotbar's crossbar and the Spire's
/// HUD (src/scenes/eliteGates/egClient.js touchAct): each its route kind, as the panel prints its arguments.
#[test]
fn the_enhanced_screens_presses_route_as_the_js_hands_them() {
    let mut books = UiBooks::default();
    let ask = |screen: &str, verb: &str, args: &[&str]| UiAsk {
        screen: screen.into(),
        verb: verb.into(),
        args: args.iter().map(|s| s.to_string()).collect(),
    };
    let window = [
        ask("spire", "ToggleDecrees", &[]),
        ask("spire", "Touch", &["prev"]),
        ask("spire", "Touch", &["next"]),
        ask("pause", "JournalPage", &["quests"]),
        ask("pause", "Season", &["Open"]),
        ask("pause", "Post", &["Back"]),
        ask("pause", "Account", &["Go(Login)"]),
        ask("inventory", "PileTab", &["1"]),
        ask("spellbook", "No", &[]),
        ask("trade", "View", &["true"]),
    ];
    for a in window {
        assert_eq!(route(&a, &mut books), UiRoute::Window, "{a:?}");
    }
    let Some(UiRoute::Account(look)) = Some(route(&ask("pause", "Post", &["OpenWindow"]), &mut books)) else {
        panic!("the envelope looks at the box")
    };
    assert_eq!(look.path, "/v1/post/box");
    let local = [
        ask("hotbar", "Crossbar", &["6"]),
        ask("spire", "Touch", &["ping"]),
        ask("spire", "Touch", &["forsake"]),
        ask("spire", "Touch", &["home"]),
        ask("spire", "Touch", &["bridge"]),
        ask("pause", "GetApp", &[]),
        ask("pause", "CardAct", &["resume"]),
        ask("pause", "ConfirmYes", &[]),
        ask("pause", "OpenTimers", &[]),
        ask("pause", "Season", &["Door(Spire)"]),
        ask("pause", "Post", &["Claim(\"p-gift\")"]),
        ask("pause", "Post", &["ClaimAll"]),
        ask("pause", "Post", &["Report(Send)"]),
        ask("pause", "Account", &["Submit"]),
        ask("inventory", "Act", &["id=7", "act=Junk"]),
        ask("inventory", "SalvageGo", &[]),
        ask("charsheet", "Door", &["Growth"]),
        ask("spellbook", "Delete", &[]),
        ask("talk", "Press", &["okay"]),
        ask("trade", "SellJunk", &[]),
    ];
    for a in local {
        assert!(matches!(route(&a, &mut books), UiRoute::Local(_)), "{a:?}");
    }
    let refused = [ask("hotbar", "Crossbar", &["x"]), ask("spire", "Touch", &["fly"]), ask("pause", "Post", &["Open"])];
    for a in refused {
        assert_eq!(route(&a, &mut books), UiRoute::Refused, "{a:?}");
    }
    // a look already out, a sign-out already under way: nothing more asked
    books.enh.post_looking = true;
    books.enh.account_busy = true;
    assert_eq!(route(&ask("pause", "Post", &["Retry"]), &mut books), UiRoute::Window);
    assert_eq!(route(&ask("pause", "Account", &["SignOut { everywhere: true }"]), &mut books), UiRoute::Window);
}
