//! The Enhanced shop's data from the account read (src/ui/enhanced/enhancedShop.js over src/ui/accountFlow.js's
//! `readAccount` answer): the sections (`shopSections`), each ware's panel (`panelOf`: its name, kind, look line,
//! state and press), the carousel (`shopCarouselOf`) and the day's deals head with the week's deeds
//! (`dailySection`, src/net/aurumLaw.js AURUM_DEEDS). Every price and holding is the service's card's.

use dfo_netrest::laws::shop::{
    shop_card_of, shop_ware_by_id, CardWare, ShopCard, SHOP_CATEGORIES, SHOP_WARES, SHOP_WARE_NAME,
};
use dfo_netrest::side::aurum::{aurum_card_of, AURUM_DEEDS};
use dfo_ui_enhanced::goods::shop::{
    aurum_turns_text, category_text, kind_text, num, shop_until_text, shop_who_text, ware_state, DealsHead, Flow,
    Press, ShopData, Stage, Ware, WarePanel, WareRow, WareStateKind,
};
use serde_json::Value;

/// `SHOP_LOOK`'s own sentences (the effects' come from effectText.js, the armory's from armoryText.js).
const LOOK: [(&str, &str); 20] = [
    ("title:genesis", "A title set on a plate of blue-violet fire that burns behind its letters, over your name."),
    ("glyph:origin", "A dragon coiled round on itself, biting its tail, a spark burning at its heart. Light runs round its scales."),
    ("aura:eternal", "A cape of blue-violet fire on your back. It flows as you move, and wisps of flame trail behind you."),
    ("title:dawnbringer", "A title on a plate of gold, rays of dawn rising behind its letters, over your name."),
    ("title:voidwalker", "A title on a plate of violet void, stars drawn slowly into its dark, over your name."),
    ("title:eternalchampion", "A title on a plate of crimson fire under a gold edge, over your name."),
    ("glyph:oblivion", "A Daedric sigil, its spokes burning crimson round a dark eye. It comes in the Daedric Champion bundle."),
    ("glyph:gatesigil", "A gate of runes, a spark burning between its pillars. It comes in the Portal Master bundle."),
    ("aura:dominion", "A ring of Daedric script burns black and crimson at your feet, embers rising off it. It comes in three bundles."),
    ("bundle:daedricchampion", "Daedric Dominion, the Daedric Pyre, Eternal Champion and the Oblivion Sigil, together."),
    ("bundle:portalmaster", "The Daedric Stone, Daedric Dominion and the Gate Sigil, together."),
    ("bundle:lordofoblivion", "The Daedric Warhorse, the Daedric Stone, Daedric Dominion and the Daedric Pyre, together."),
    ("icon:gatefire", "Dagon's Breach between black spires, its fire turning, embers rising. It moves."),
    ("icon:aurbis", "The wheel of the heavens about Aetherius, its spheres turning in their orbits. It moves."),
    ("icon:elderscroll", "An Elder Scroll open between gilded rollers, its script lit line by line. It moves."),
    ("icon:azurastar", "Azura's Star turning slowly in the dusk, its heart of light pulsing. It moves."),
    ("icon:redmountain", "Red Mountain under its ash, lava running down its flanks, smoke rising. It moves."),
    ("icon:hourglass", "A gilded hourglass that turns over when its last grain falls. It moves."),
    ("icon:sanguinerose", "A black-red rose in full bloom, dew on its petals, thorns along its stem."),
    ("icon:whitegold", "The White-Gold Tower over the Imperial City and Lake Rumare at dusk."),
];
const AURUM_LOOK: &str =
    "Aurum for every item in the shop and in the Folios. It has no cash value and cannot be traded.";

/// `DEED_TEXT`: a week's deed as its chip says it.
fn deed_text(k: &str) -> &'static str {
    match k {
        "gate" => "Close a Dagon's Breach",
        "eg" => "Take an Elite Breach Redoubt",
        "serpent" => "Kill a sea serpent",
        "star" => "Hold a fallen star",
        _ => "Defend a town",
    }
}

/// `SHOP_LOOK[w.id]`: what a ware looks like, or ''.
fn look_of(w: &dfo_netrest::laws::shop::Ware) -> String {
    match w.kind {
        "kill" | "portal" | "mount" => dfo_scenerules::ui::top::effect_text::effect_look(w.kind, w.key),
        "armory" => dfo_ui_cards::armory_text::armory_look(w.key).unwrap_or_default().to_string(),
        "aurum" => AURUM_LOOK.to_string(),
        _ => LOOK.iter().find(|(id, _)| *id == w.id).map_or("", |(_, l)| l).to_string(),
    }
}

/// `shopHeldAny`: the card's word for a ware sold alone, else the wardrobe's.
fn held_any(card: Option<&ShopCard>, wardrobe: &Value, w: &dfo_netrest::laws::shop::Ware) -> bool {
    if card.and_then(|c| c.wares.iter().find(|r| r.id == w.id)).is_some_and(|r| r.held) {
        return true;
    }
    let has = |list: &Value| list.as_array().is_some_and(|l| l.iter().any(|k| k == w.key));
    match w.kind {
        "title" => has(&wardrobe["titles"]),
        "glyph" => has(&wardrobe["glyphs"]),
        "aura" => has(&wardrobe["auras"]),
        "armory" => has(&wardrobe["armoryHeld"]),
        "kill" | "portal" | "mount" => has(&wardrobe["effectsHeld"][w.kind]),
        "icon" => has(&wardrobe["icons"]),
        _ => false,
    }
}

/// The shop at wall `now` from the account read `read` (None: not read yet).
/// wareArt.js wareArtNode: a ware's picture by its `kind:key` id - a portrait its drawing, a kill, portal or mount
/// effect its emblem (dfo-ui-systems icons); None for a bundle.
// shortcut: a glyph's medallion, a title's ribbon, an aura's ring and Aurum's coins are not drawn (their painters,
// playerBadge.js, wardrobePart.js and aurumArt.js, have no port); upgrade with them.
pub fn ware_art(id: &str, size: u32) -> Option<dfo_ui::image::UiImage> {
    let (kind, key) = id.split_once(':').filter(|(k, _)| !k.is_empty())?;
    match kind {
        "icon" => dfo_ui_systems::icons::profile_icon(key, size),
        "kill" | "portal" | "mount" => dfo_ui_systems::icons::effect_emblem(kind, key, size),
        _ => None,
    }
}

pub fn shop_data(read: Option<&Value>, now: f64) -> ShopData {
    let card = read.and_then(|d| shop_card_of(&d["shop"]));
    let aurum = read.and_then(|d| aurum_card_of(Some(&d["aurum"])));
    let wardrobe = read.map_or(Value::Null, |d| d["wardrobe"].clone());
    let flow = read.map(|d| Flow {
        stage: Stage::In,
        // shopWhoText reads `flow.account.handle` (accountFlow.js: `self.account = r.data.account`)
        handle: d["account"]["handle"].as_str().filter(|h| !h.is_empty()).map(str::to_string),
        shop: card.as_ref().map(|c| c.on),
        aurum: aurum.as_ref().map(|a| (a["open"] == true, a["balance"].as_f64().unwrap_or(0.0) as i64)),
    });
    let row_of = |id: &str| card.as_ref().and_then(|c| c.wares.iter().find(|r| r.id == id));
    let panel = |w: &dfo_netrest::laws::shop::Ware, r: Option<&CardWare>, daily: Option<&Value>| -> WarePanel {
        let in_aurum = !(w.kind == "aurum" && w.cash);
        let ware = Ware { aurum: in_aurum, price: w.price as i64, cents: w.cents as i64 };
        let row = match (r, daily) {
            (Some(r), _) => Some(WareRow {
                held: r.held,
                sale: r.sale,
                price: Some(r.price as i64),
                deal: r.deal,
                cents: Some(r.cents as i64),
                buy: r.buy.is_some(),
            }),
            // a day's ware the card does not list: the Aurum card's own row (its deal price, whether held)
            (None, Some(d)) => Some(WareRow {
                held: d["held"] == true,
                sale: true,
                price: d["aurum"].as_f64().map(|p| p as i64),
                deal: true,
                cents: None,
                buy: false,
            }),
            (None, None) => None,
        };
        let st = ware_state(flow.as_ref(), ware, row, held_any(card.as_ref(), &wardrobe, w), false);
        let press = match st.state {
            WareStateKind::Afford => Some((format!("Buy for {} Aurum", num(st.price)), Press::BuyAurum)),
            WareStateKind::Short => Some(("Get Aurum".to_string(), Press::GetAurum)),
            WareStateKind::Buy => Some(("Buy".to_string(), Press::Buy)),
            WareStateKind::Held if !matches!(w.kind, "aurum" | "bundle") => Some(("Wear".to_string(), Press::Wear)),
            _ => None,
        };
        let window = r.and_then(|r| r.until.map(|u| (r.limited, u))).map(|(limited, u)| {
            let tag = if limited { "Limited" } else { "Featured" };
            (tag.to_string(), shop_until_text(u, limited, now), limited)
        });
        let window = window.or_else(|| daily.map(|_| ("Today's deal".to_string(), String::new(), false)));
        WarePanel {
            id: w.id.to_string(),
            name: SHOP_WARE_NAME.iter().find(|(id, _)| *id == w.id).map_or(w.key, |(_, n)| *n).to_string(),
            kind: kind_text(w.kind).unwrap_or(w.kind).to_string(),
            look: look_of(w),
            tier: w.tier.map(str::to_string),
            pre_alpha: w.pre_alpha,
            window,
            // drawn by the panel once it can upload (ware_art)
            art: None,
            state: st,
            in_aurum,
            money: (!in_aurum).then(|| format!("${}.{:02}", st.cents / 100, st.cents % 100)),
            press,
            armed: false,
        }
    };
    // shopSections: each category with a listed ware (sold alone, on the card), the day's deals first while open.
    // shortcut: the Folios' section (enhancedPass.js) is left out; upgrade with the season's card.
    let mut sections: Vec<(String, Vec<WarePanel>)> = Vec::new();
    let daily: Vec<Value> = aurum
        .as_ref()
        .filter(|a| a["open"] == true)
        .and_then(|a| a["daily"]["wares"].as_array().cloned())
        .unwrap_or_default();
    if !daily.is_empty() {
        let l = daily
            .iter()
            .filter_map(|d| {
                d["id"].as_str().and_then(|id| shop_ware_by_id(Some(id))).map(|w| panel(w, row_of(w.id), Some(d)))
            })
            .collect();
        sections.push(("Daily Deals".into(), l));
    }
    for c in SHOP_CATEGORIES.iter().filter(|c| **c != "pass") {
        let l: Vec<WarePanel> = SHOP_WARES
            .iter()
            .filter(|w| w.category == *c && w.alone)
            .filter_map(|w| row_of(w.id).map(|r| panel(w, Some(r), None)))
            .collect();
        if !l.is_empty() {
            sections.push((category_text(c).unwrap_or(c).to_string(), l));
        }
    }
    let carousel = card
        .iter()
        .flat_map(|c| c.featured.iter())
        .filter_map(|id| shop_ware_by_id(Some(id)))
        .filter(|w| w.alone)
        .map(|w| panel(w, row_of(w.id), None))
        .collect();
    let deals = (!daily.is_empty()).then(|| DealsHead {
        turns: aurum
            .as_ref()
            .and_then(|a| a["daily"]["until"].as_f64())
            .map_or_else(String::new, |u| aurum_turns_text(u, now)),
        deeds: AURUM_DEEDS
            .iter()
            .map(|(k, n)| {
                let done = aurum.as_ref().and_then(|a| a["week"]["deeds"][*k].as_f64()).unwrap_or(0.0) > 0.0;
                let pay = if done { "Done this week".to_string() } else { format!("+{} Aurum", num(*n as i64)) };
                (deed_text(k).to_string(), pay, done)
            })
            .collect(),
    });
    ShopData {
        balance: aurum.as_ref().filter(|a| a["open"] == true).and_then(|a| a["balance"].as_f64()).map(|b| b as i64),
        sections: sections.iter().map(|(s, l)| (s.clone(), l.len())).collect(),
        section: 0,
        carousel,
        slide: 0,
        paused: false,
        panels: sections.into_iter().flat_map(|(_, l)| l).collect(),
        deals,
        say: None,
        who: shop_who_text(flow.as_ref()),
        scroll: 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_read_fills_the_balance_the_deals_and_the_buyer() {
        let read = json!({
            "account": { "handle": "someone" },
            "shop": { "on": true, "wares": [], "featured": [] },
            "aurum": { "open": true, "balance": 500, "daily": { "until": 9.0e12, "wares": [{ "id": "kill:ashen" }] },
                "week": { "deeds": { "gate": 30 } } },
        });
        let d = shop_data(Some(&read), 0.0);
        assert_eq!(d.balance, Some(500));
        assert_eq!(d.sections.first().map(|s| s.0.as_str()), Some("Daily Deals"));
        let deals = d.deals.expect("the deals head");
        assert_eq!(deals.deeds.len(), AURUM_DEEDS.len());
        assert!(deals.deeds[0].2, "the gate's deed is done this week");
        assert!(d.who.contains("someone"));
        assert_eq!(shop_data(None, 0.0).who, shop_who_text(None));
    }

    #[test]
    fn a_kill_ware_has_its_emblem_and_a_bundle_none() {
        assert!(ware_art("kill:ashen", 48).is_some_and(|i| i.width == 48));
        assert!(ware_art("bundle", 48).is_none());
    }
}
