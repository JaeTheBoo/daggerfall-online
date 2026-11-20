//! The goods screens' words and tables against the JS (conformance/assets/enh_goods.mjs): the pack's slot map, titles,
//! salvage and batch words; the sheet's skill groups; the counter's words; the shop's states, clocks and words; the
//! merchant's icons; the art's name and icon sheet. Skips without the fixture.
use dfo_ui_enhanced::goods::art;
use dfo_ui_enhanced::goods::char_sheet::SKILL_GROUPS;
use dfo_ui_enhanced::goods::common::{plural, WEAR_WORN_PCT};
use dfo_ui_enhanced::goods::inventory::{self as inv, RemoteKind};
use dfo_ui_enhanced::goods::merchant_panel::MERCHANT_ICONS;
use dfo_ui_enhanced::goods::shop::{self, Carousel, Flow, Stage, Ware, WareRow, WareStateKind};
use dfo_ui_enhanced::goods::trade::{self, Mode};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/enh_goods.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("no {}, skipped", p.display());
        return None;
    };
    Some(serde_json::from_str(&text).unwrap())
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap()
}

fn opt(v: &Value) -> Option<&str> {
    v.as_str()
}

const KINDS: [RemoteKind; 7] = [
    RemoteKind::Wagon,
    RemoteKind::Reward,
    RemoteKind::Container,
    RemoteKind::Storage,
    RemoteKind::Ground,
    RemoteKind::Fate,
    RemoteKind::Bag,
];

#[test]
fn the_pack_tables_match() {
    let Some(f) = fixture() else { return };
    assert_eq!(f["lightSlot"], inv::LIGHT_SLOT);
    let js: Vec<(i64, i64, i64, String, bool, bool)> = f["slotMap"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r[0].as_i64().unwrap(),
                r[1].as_i64().unwrap(),
                r[2].as_i64().unwrap(),
                s(&r[3]).into(),
                r[4] == true,
                r[5] == true,
            )
        })
        .collect();
    let mut rs: Vec<_> = inv::SLOT_MAP
        .iter()
        .map(|&(k, x, y, l, off, hid)| (k as i64, x as i64, y as i64, l.to_string(), off, hid))
        .collect();
    rs.sort_by_key(|r| r.0);
    assert_eq!(js, rs);
    for k in KINDS {
        assert_eq!(s(&f["remoteTitle"][k.id()]), k.title(), "{k:?}");
        assert_eq!(opt(&f["stowLabel"][k.id()]), k.stow(), "{k:?}");
    }
    assert_eq!(s(&f["shiftStowHint"]["wagon"]), RemoteKind::Wagon.shift_hint());
    assert_eq!(s(&f["shiftStowHint"]["storage"]), RemoteKind::Storage.shift_hint());
    assert_eq!(s(&f["shiftStowHint"]["bag"]), RemoteKind::Bag.shift_hint());
    assert_eq!(f["lootOneColumn"], inv::LOOT_ONE_COLUMN);
    assert_eq!(f["wearWornPct"].as_f64().unwrap(), WEAR_WORN_PCT);
    assert_eq!((s(&f["linked"][0]), s(&f["linked"][1])), (inv::LINKED_TEXT, inv::NOT_LINKED_TEXT));
    for c in f["plural"].as_array().unwrap() {
        assert_eq!(plural(c[0].as_u64().unwrap() as usize, "item"), s(&c[1]));
    }
    for c in f["statSuffix"].as_array().unwrap() {
        assert_eq!(inv::item_stat_suffix(opt(&c[0]), opt(&c[1]), opt(&c[2])), s(&c[3]));
    }
}

#[test]
fn the_salvage_words_match() {
    let Some(f) = fixture() else { return };
    for c in f["salvage"].as_array().unwrap() {
        let (name, n) = (s(&c["name"]), c["n"].as_u64().unwrap() as u32);
        let ask = inv::salvage_ask(name, n);
        assert_eq!((s(&c["ask"][0]), s(&c["ask"][1])), (ask[0].as_str(), ask[1].as_str()));
        assert_eq!(s(&c["line"]), inv::salvaged_line(name, n));
        assert_eq!(s(&c["gems"]), inv::salvage_gems(name));
        assert_eq!(s(&c["classic"]), inv::salvage_classic(name));
    }
    let b = &f["batch"];
    assert_eq!((s(&b["label"]), s(&b["hint"])), (inv::BATCH_LABEL, inv::BATCH_HINT));
    assert_eq!(b["shown"], inv::BATCH_NAMES_SHOWN);
    let sweeps: Vec<&str> = b["sweeps"].as_array().unwrap().iter().map(s).collect();
    assert_eq!(sweeps, inv::BATCH_SWEEPS);
    for c in b["cases"].as_array().unwrap() {
        let (n, sh, kept) =
            (c["n"].as_u64().unwrap() as usize, c["s"].as_u64().unwrap() as u32, c["kept"].as_u64().unwrap() as usize);
        assert_eq!(s(&c["count"]), inv::batch_count(n, sh));
        let ask = inv::batch_ask(n, sh);
        assert_eq!((s(&c["ask"][0]), s(&c["ask"][1])), (ask[0].as_str(), ask[1].as_str()));
        assert_eq!(s(&c["done"]), inv::batch_done(n, sh, kept));
    }
    for c in b["refusals"].as_array().unwrap() {
        assert_eq!(s(&c[1]), inv::batch_refusal("Ruby Ring", s(&c[0]), false), "{}", c[0]);
    }
}

#[test]
fn the_sheet_counter_and_merchant_words_match() {
    let Some(f) = fixture() else { return };
    let groups: Vec<&str> = f["skillGroups"].as_array().unwrap().iter().map(s).collect();
    assert_eq!(groups, SKILL_GROUPS);
    let t = &f["trade"];
    assert_eq!((s(&t["ownHead"]), s(&t["goldWord"])), (trade::TRADE_OWN_HEAD, trade::TRADE_GOLD_WORD));
    assert_eq!(
        (s(&t["viewWords"][0]), s(&t["viewWords"][1])),
        (trade::TRADE_VIEW_WORDS[0], trade::TRADE_VIEW_WORDS[1])
    );
    for c in t["gold"].as_array().unwrap() {
        assert_eq!(trade::trade_gold_text(c[0].as_f64().unwrap()), s(&c[1]));
    }
    for c in t["count"].as_array().unwrap() {
        assert_eq!(trade::trade_count_text(c[0].as_u64().unwrap() as usize), s(&c[1]));
    }
    let modes = [Mode::Buy, Mode::Sell, Mode::SellMagic, Mode::Repair, Mode::Identify];
    for (c, m) in t["titles"].as_array().unwrap().iter().zip(modes) {
        assert_eq!(s(&c[1]), m.title(), "{m:?}");
    }
    let icons: Vec<(&str, &str)> =
        f["merchantIcons"].as_array().unwrap().iter().map(|c| (s(&c[0]), s(&c[1]))).collect();
    assert_eq!(icons, MERCHANT_ICONS);
}

/// The fixture's flows, as the shop's state reads them: the flow and the ware's row on the card.
fn flow(key: &str) -> (Option<Flow>, Option<WareRow>) {
    let f = |aurum| Flow { stage: Stage::In, handle: Some("aldric".into()), shop: Some(true), aurum };
    let row = WareRow { sale: true, price: Some(750), deal: true, ..Default::default() };
    match key {
        "afford" => (Some(f(Some((true, 900)))), Some(row)),
        "short" => (Some(f(Some((true, 600)))), Some(row)),
        "held" => (Some(f(None)), Some(WareRow { held: true, ..row })),
        "gone" => (Some(f(Some((true, 0)))), Some(WareRow { sale: false, ..row })),
        "shut" => (Some(f(Some((false, 0)))), Some(row)),
        "noCard" => (Some(Flow { shop: None, ..f(None) }), None),
        "guest" => (Some(Flow { handle: None, ..f(None) }), None),
        "out" => (Some(Flow { stage: Stage::Out, ..f(None) }), None),
        "loading" => (Some(Flow { stage: Stage::Loading, ..f(None) }), None),
        _ => (None, None),
    }
}

#[test]
fn the_shop_matches() {
    let Some(f) = fixture() else { return };
    let sh = &f["shop"];
    for c in sh["categories"].as_array().unwrap() {
        assert_eq!(shop::category_text(s(&c[0])), Some(s(&c[1])));
    }
    for c in sh["tiers"].as_array().unwrap() {
        assert_eq!(shop::tier_text(s(&c[0])), Some(s(&c[1])));
    }
    assert_eq!(sh["carouselTurnMs"].as_f64().unwrap(), shop::CAROUSEL_TURN_MS);
    for c in sh["turns"].as_array().unwrap() {
        assert_eq!(shop::aurum_turns_text(c[0].as_f64().unwrap(), 0.0), s(&c[1]));
    }
    for c in sh["until"].as_array().unwrap() {
        assert_eq!(shop::shop_until_text(c[0].as_f64().unwrap(), c[1] == true, c[2].as_f64().unwrap()), s(&c[3]));
    }
    for c in sh["who"].as_array().unwrap() {
        assert_eq!(shop::shop_who_text(flow(s(&c[0])).0.as_ref()), s(&c[1]), "{}", c[0]);
    }
    let ware = Ware { aurum: true, price: 1000, cents: 0 };
    for c in sh["states"].as_array().unwrap() {
        let (fl, row) = flow(s(&c[0]));
        let st = shop::ware_state(fl.as_ref(), ware, row, false, false);
        let kind = match s(&c[1]) {
            "afford" => WareStateKind::Afford,
            "short" => WareStateKind::Short,
            "held" => WareStateKind::Held,
            "gone" => WareStateKind::Gone,
            "closed" => WareStateKind::Closed,
            "guest" => WareStateKind::Guest,
            "out" => WareStateKind::Out,
            "reading" => WareStateKind::Reading,
            other => panic!("{other}"),
        };
        let js = (kind, c[2].as_i64().unwrap(), c[3].as_i64().unwrap(), c[4] == true, c[5].as_i64().unwrap());
        assert_eq!((st.state, st.price, st.list, st.deal, st.need), js, "{}", c[0]);
    }
    for c in sh["carousel"].as_array().unwrap() {
        let j = &c[0];
        let car = Carousel {
            n: j["n"].as_u64().unwrap() as usize,
            paused: j["paused"] == true,
            reduced: j["reduced"] == true,
            hovered: j["hovered"] == true,
            focused_in: j["focusedIn"] == true,
            since: j["since"].as_f64().unwrap(),
            hidden: j["hidden"] == true,
        };
        assert_eq!(shop::carousel_turns(car, c[1].as_f64().unwrap()), c[2] == true);
    }
}

#[test]
fn the_art_matches() {
    let Some(f) = fixture() else { return };
    let a = &f["art"];
    assert_eq!(a["iconCount"], art::SPELL_ICON_COUNT);
    assert_eq!(a["rowCount"], art::SPELL_ICON_ROW_COUNT);
    for n in a["names"].as_array().unwrap() {
        assert_eq!(s(n), art::item_name(None));
    }
}
