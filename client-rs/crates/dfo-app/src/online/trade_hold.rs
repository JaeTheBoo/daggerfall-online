//! The trade panels' pieces in the device's save while their realm acts run (pkg-panels-trade): the piece an act moves
//! held out of the pack while the home's lease is out (src/net/marketBook.js realmPieceAct take/putBack, through
//! src/systems/realmSaves.js realmGoldAct's `reserve`), and the market's pieces minted into it
//! (src/scenes/marketPiecesHost.js marketMint, src/systems/tradePack.js createMarketGoods receive).

use dfo_intent::UiAsk;
use serde_json::Value;

/// A piece held out of the pack: where it stood and its record.
pub type Held = (usize, Value);

fn items(entity: &mut Value) -> Option<&mut Vec<Value>> {
    if !entity.is_object() {
        return None;
    }
    if !entity["items"].is_array() {
        entity["items"] = Value::Array(Vec::new());
    }
    entity["items"].as_array_mut()
}

/// realmPieceAct's take (realmGoldAct `reserve`): the piece a press moves taken out of the pack. A trader's Put names it
/// by its pick (vendorPut `g.pick`), the Work tab's Fill by its provenance (writBook.js fulfil's piece).
pub fn take(entity: &mut Value, ask: &UiAsk) -> Option<Held> {
    let list = items(entity)?;
    let at = match (ask.screen.as_str(), ask.verb.as_str()) {
        ("vendors", "Put") => ask.args.first()?.parse::<usize>().ok()?,
        // marketTab.js listForm: a pack piece by its pick (postGood's good.take), a crafted one by its record (postPiece)
        ("market", "ListGood") => dfo_net::ui::args::Args::new(&ask.args).usize("pick", 0)?,
        ("market", "ListPiece") => {
            let pv = dfo_net::ui::args::Args::new(&ask.args).field("provenance", 0)?;
            list.iter().position(|i| i["provenance"].as_str() == Some(pv))?
        }
        ("guildwork", "Fill") => {
            let pv = ask.args.get(1)?;
            list.iter().position(|i| i["provenance"].as_str() == Some(pv.as_str()))?
        }
        _ => return None,
    };
    (at < list.len()).then(|| (at, list.remove(at)))
}

/// realmGoldAct's undo: a refused act's piece back where it stood.
pub fn put_back(entity: &mut Value, held: Held) {
    if let Some(list) = items(entity) {
        let at = held.0.min(list.len());
        list.insert(at, held.1);
    }
}

/// marketPiecesHost.js marketMint: a crafted piece come back (or bought) minted from its record into the pack, once
/// by its provenance id; the line it says, or None for no piece minted.
// shortcut: crafted furniture goes to the pack, not the home's things (isCraftedFurniture), and the piece is pushed,
// not stacked (addItem); upgrade when the client keeps the home's furnishings.
pub fn mint(entity: &mut Value, piece: &Value) -> Option<String> {
    let pv = piece["provenance"].as_str().filter(|p| !p.is_empty())?.to_string();
    let list = items(entity)?;
    if list.iter().any(|i| i["provenance"].as_str() == Some(pv.as_str())) {
        return None;
    }
    let it = crate::panels::trade_rules::names::mint_market_piece(piece)?;
    let name = crate::itemart::rules().item_long_name(&it, Default::default());
    list.push(it.to_value());
    Some(format!("{name} is in your pack."))
}

/// tradePack.js createMarketGoods receive: a collected record into the pack through the wire's clamp (unwire:
/// wholeLot over loot.js validLootList, a bound one refused); the line it says, or None when this game will not hold it.
pub fn receive(entity: &mut Value, rec: &Value, why: Option<&str>) -> Option<String> {
    let rules = crate::itemart::rules();
    let lot = Value::Array(vec![rec.clone()]);
    let it = dfo_economy::trade_modes::unwire_lot(rules, &lot, &dfo_items::law::NoArena, &[])?.into_iter().next()?;
    let name = rules.item_long_name(&it, Default::default());
    items(entity)?.push(it.to_value());
    Some(match why {
        Some("bought") => format!("{name} has arrived in your pack."),
        Some("returned") => format!("{name} is back in your pack."),
        _ => format!("{name} is in your pack."),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ask(screen: &str, verb: &str, args: &[&str]) -> UiAsk {
        UiAsk { screen: screen.into(), verb: verb.into(), args: args.iter().map(|s| s.to_string()).collect() }
    }

    #[test]
    fn a_held_piece_leaves_the_pack_and_comes_back_where_it_stood() {
        let mut e = json!({ "items": [{ "provenance": "a" }, { "provenance": "b" }, { "provenance": "c" }] });
        let h = take(&mut e, &ask("guildwork", "Fill", &["w1", "b", "0"])).unwrap();
        assert_eq!(h.0, 1);
        assert_eq!(e["items"].as_array().unwrap().len(), 2);
        put_back(&mut e, h);
        assert_eq!(e["items"][1]["provenance"], "b");
        assert!(take(&mut e, &ask("vendors", "Put", &["9", "10", "{}"])).is_none());
        assert_eq!(take(&mut e, &ask("vendors", "Put", &["0", "10", "{}"])).unwrap().1["provenance"], "a");
        // the market's List form: a pack piece by its pick, a crafted one by its record
        assert_eq!(take(&mut e, &ask("market", "ListPiece", &["provenance=c", "wear=1"])).unwrap().0, 1);
        assert_eq!(
            take(&mut e, &ask("market", "ListGood", &["pick=0", "price=3", "item={}"])).unwrap().1["provenance"],
            "b"
        );
    }
}
