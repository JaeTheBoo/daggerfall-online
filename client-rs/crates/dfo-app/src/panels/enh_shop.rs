//! The Enhanced shop's data from the account read (src/ui/enhanced/enhancedShop.js over src/ui/accountFlow.js's
//! `readAccount` answer): the sections (`shopSections`), each ware's panel (`panelOf`: its name, kind, look line,
//! state and press), the carousel (`shopCarouselOf`) and the day's deals head with the week's deeds
//! (`dailySection`, src/net/aurumLaw.js AURUM_DEEDS). Every price and holding is the service's card's.

use dfo_intent::UiAsk;
use dfo_netrest::laws::shop::{
    shop_card_of, shop_ware_by_id, CardWare, ShopCard, SHOP_CATEGORIES, SHOP_WARES, SHOP_WARE_NAME,
};
use dfo_netrest::side::aurum::{aurum_card_of, AURUM_DEEDS};
use dfo_rulese::scenes::pass_text;
use dfo_trades::pass::{
    pass_card_of, pass_item_of, pass_open, pass_panel_open, pass_panels_of, pass_season_by_id, pass_season_shown,
    pass_spent_on, pass_tracks_open, Season, PASS_CHALLENGES, PASS_PREMIUM_AURUM, PASS_TRACKS,
};
use dfo_ui_enhanced::goods::shop::day_text;
use dfo_ui_enhanced::goods::shop::{
    aurum_turns_text, category_text, kind_text, num, shop_until_text, shop_who_text, ware_state, DealsHead, Flow,
    Press, ShopData, Stage, Ware, WarePanel, WareRow, WareStateKind,
};
use dfo_ui_enhanced::menu::enhanced_pass::{
    pass_cannot, pass_landing_page, Cannot, Challenge, FlowFacts, FolioCover, ItemState, PassData, PassItem, PassPage,
    PassRequest, PassStage, Spread, StageWhen, Track, UNLOCK_ID,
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
            // shortcut: no ware pictures (src/ui/wareArt.js draws them on a canvas); upgrade with a texture per ware.
            art: None,
            state: st,
            in_aurum,
            money: (!in_aurum).then(|| format!("${}.{:02}", st.cents / 100, st.cents % 100)),
            press,
            armed: false,
        }
    };
    // shopSections: each category with a listed ware (sold alone, on the card), the day's deals first while open;
    // the Folios always, after them.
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
    let folios = folios_data(read, now, &Keep::default());
    let mut tabs: Vec<(String, usize)> = sections.iter().map(|(s, l)| (s.clone(), l.len())).collect();
    if let Some(n) = folios.as_ref().and(pass_season_shown_of(read, now)).map(|s| season_items(s.id).len()) {
        tabs.push((category_text("pass").unwrap_or("Folios").to_string(), n));
    }
    ShopData {
        balance: aurum.as_ref().filter(|a| a["open"] == true).and_then(|a| a["balance"].as_f64()).map(|b| b as i64),
        sections: tabs,
        section: 0,
        carousel,
        slide: 0,
        paused: false,
        panels: sections.into_iter().flat_map(|(_, l)| l).collect(),
        deals,
        say: None,
        who: shop_who_text(flow.as_ref()),
        scroll: 0.0,
        folios,
    }
}

/// What the Folios keep between frames (enhancedPass.js `keep` and the spend in flight): the folio open on its page,
/// the spend armed by a first press, and the one whose answer is out.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Keep {
    pub open: Option<(Track, usize)>,
    pub armed: Option<String>,
    pub going: Option<String>,
    pub scroll: f64,
}

fn track_id(t: Track) -> &'static str {
    match t {
        Track::Free => "free",
        Track::Premium => "premium",
    }
}

/// `passShownSeason(flow, nowMs)`: the card's season, else the one the calendar shows.
fn pass_season_shown_of(read: Option<&Value>, now: f64) -> Option<&'static Season> {
    read.and_then(|d| d["pass"]["season"].as_str()).and_then(pass_season_by_id).or_else(|| pass_season_shown(now))
}

/// `passItemsIn(season)`: every grant its folios sell, with its track.
fn season_items(season: &str) -> Vec<(&'static str, &'static str)> {
    PASS_TRACKS
        .iter()
        .flat_map(|t| pass_panels_of(season, t).iter().flat_map(move |p| p.items.iter().map(move |x| (*t, x.grant))))
        .collect()
}

/// `passGrantName`: the vocabularies' names (badge, profile icons, the account card's glyphs, effectText.js).
fn grant_name(grant: &str) -> String {
    pass_text::pass_grant_name(grant, &|kind, key| match kind {
        "title" => dfo_ui_social::badge::title_badge(key, None).map(|b| b.text),
        "aura" => dfo_ui_social::badge::aura(key).map(|a| a.0.to_string()),
        "icon" => dfo_ui_social::profile_icons::icon_text(key).map(str::to_string),
        "glyph" => dfo_ui_enhanced::menu::enhanced_account::GLYPH_LABEL
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, l)| l.to_string()),
        _ => Some(dfo_scenerules::ui::top::effect_text::effect_name(kind, key)),
    })
}

/// The Folios' section from the account read (`passSection`'s draw over the flow), or none while no season is shown.
pub fn folios_data(read: Option<&Value>, now: f64, keep: &Keep) -> Option<PassData> {
    let season = pass_season_shown_of(read, now)?;
    let sid = season.id;
    let card = read.and_then(|d| pass_card_of(&d["pass"])).filter(|c| c["season"] == sid);
    let aurum = read.and_then(|d| aurum_card_of(Some(&d["aurum"])));
    let balance = aurum.as_ref().and_then(|a| a["balance"].as_f64()).unwrap_or(0.0) as i64;
    let facts = read.map(|d| FlowFacts {
        loading: false,
        signed_in: true,
        handle: d["account"]["handle"].as_str().is_some_and(|h| !h.is_empty()),
        pass_open: card.as_ref().is_some_and(|c| c["open"] == true),
        aurum_open: aurum.as_ref().is_some_and(|a| a["open"] == true),
    });
    let cannot = pass_cannot(facts);
    let bought: Vec<String> = card
        .as_ref()
        .and_then(|c| c["bought"].as_array())
        .map(|l| l.iter().filter_map(|g| g.as_str().map(str::to_string)).collect())
        .unwrap_or_default();
    let premium = card.as_ref().is_some_and(|c| c["tracks"]["premium"] == true);
    let pay = |price: i64| {
        if balance >= price {
            ItemState::Afford { price }
        } else {
            ItemState::Short { price, need: price - balance }
        }
    };
    // a refusal for nobody-can-buy, or the card missing ('closed')
    let no = cannot.or(card.is_none().then_some(Cannot::Closed));
    let tracks_open = pass_tracks_open(Some(season), now);
    let soon_day = day_text(season.tracks_from_ms);
    // passItemState
    let item_state = |grant: &str| -> ItemState {
        let at = pass_item_of(sid, grant);
        let price = at.as_ref().map_or(0.0, |a| a.aurum) as i64;
        if bought.iter().any(|b| b == grant) {
            return ItemState::Held;
        }
        if let Some(n) = no {
            return ItemState::Cannot(n);
        }
        let Some(at) = at else { return ItemState::Cannot(Cannot::Closed) };
        if !tracks_open {
            return ItemState::Soon { day: soon_day.clone() };
        }
        if at.track == "premium" && !premium {
            return ItemState::Track;
        }
        if !pass_panel_open(sid, at.track, at.panel as f64, &bought) {
            let need = (at.open - pass_spent_on(sid, at.track, &bought)).max(0.0) as i64;
            return ItemState::Panel { need };
        }
        pay(price)
    };
    // passUnlockState
    let unlock_state = || -> ItemState {
        let price = PASS_PREMIUM_AURUM.iter().find(|(s, _)| *s == sid).map_or(0.0, |p| p.1) as i64;
        if premium {
            return ItemState::Held;
        }
        if let Some(n) = no {
            return ItemState::Cannot(n);
        }
        if tracks_open {
            pay(price)
        } else {
            ItemState::Soon { day: soon_day.clone() }
        }
    };
    let stages = season
        .stages
        .iter()
        .enumerate()
        .map(|(i, st)| PassStage {
            numeral: pass_text::pass_panel_numeral(i as f64, false),
            name: pass_text::pass_stage_text(st.key).unwrap_or(st.key).to_string(),
            when: if now >= st.to_ms {
                StageWhen::Done(day_text(st.to_ms - 1.0))
            } else if now >= st.from_ms {
                StageWhen::Open(day_text(st.to_ms - 1.0))
            } else {
                StageWhen::Soon(day_text(st.from_ms))
            },
        })
        .collect();
    let items = season_items(sid);
    let owned_in = |t: &str| items.iter().filter(|(tt, g)| *tt == t && bought.iter().any(|b| b == g)).count() as i64;
    let covers = [Track::Free, Track::Premium]
        .into_iter()
        .map(|t| FolioCover {
            track: t,
            name: pass_text::pass_folio_name(sid, track_id(t)).to_string(),
            items: items.iter().filter(|(tt, _)| *tt == track_id(t)).count() as i64,
            owned: owned_in(track_id(t)),
            unlock: (t == Track::Premium).then(unlock_state).filter(|s| *s != ItemState::Held),
        })
        .collect();
    let wardrobe = read.map_or(Value::Null, |d| d["wardrobe"].clone());
    let spread = keep.open.map(|(t, page)| {
        let tid = track_id(t);
        let panels = pass_panels_of(sid, tid);
        let page = page.min(panels.len().saturating_sub(1));
        let pages = panels
            .iter()
            .enumerate()
            .map(|(p, panel)| PassPage {
                numeral: pass_text::pass_panel_numeral(p as f64, false),
                lock: if t == Track::Premium && !premium {
                    Some(None)
                } else if !pass_panel_open(sid, tid, p as f64, &bought) {
                    Some(Some((panel.open - pass_spent_on(sid, tid, &bought)).max(0.0) as i64))
                } else {
                    None
                },
                owned: Some((
                    panel.items.iter().filter(|x| bought.iter().any(|b| b == x.grant)).count() as i64,
                    panel.items.len() as i64,
                )),
            })
            .collect();
        let spent =
            card.as_ref().map(|c| c["spent"][tid].as_f64().unwrap_or_else(|| pass_spent_on(sid, tid, &bought)) as i64);
        Spread {
            track: t,
            name: pass_text::pass_folio_name(sid, tid).to_string(),
            premium,
            spent,
            pages,
            page,
            items: panels
                .get(page)
                .map_or(&[][..], |p| p.items)
                .iter()
                .map(|x| pass_item(x.grant, &item_state, &wardrobe))
                .collect(),
        }
    });
    let running = pass_open(Some(season), now);
    let stage = match (&card, running) {
        (Some(c), true) => c["stage"].as_f64().unwrap_or(-1.0) as i64,
        _ => season.stages.iter().position(|s| now >= s.from_ms && now < s.to_ms).map_or(-1, |i| i as i64),
    };
    let challenges = PASS_CHALLENGES
        .iter()
        .filter(|c| running && c.stage == stage)
        .map(|c| {
            let got = card
                .as_ref()
                .and_then(|k| k["challenges"].as_array().and_then(|l| l.iter().find(|x| x["key"] == c.key)).cloned());
            Challenge {
                what: pass_text::pass_challenge_text(c.key),
                n: got.as_ref().and_then(|g| g["n"].as_f64()).unwrap_or(0.0).min(c.n) as i64,
                of: c.n as i64,
                aurum: c.aurum as i64,
                done: got.is_some_and(|g| g["paid"] == true),
            }
        })
        .collect();
    Some(PassData {
        season_name: pass_text::pass_season_text(sid).unwrap_or(sid).to_string(),
        season_look: pass_text::pass_season_look(sid).unwrap_or_default().to_string(),
        stages,
        found: card
            .as_ref()
            .map(|c| (c["today"].as_f64().unwrap_or(0.0) as i64, c["dayMax"].as_f64().unwrap_or(0.0) as i64)),
        cannot,
        soon: (cannot.is_none() && !tracks_open).then_some(soon_day.clone()),
        note: None,
        covers,
        spread,
        challenges,
        over: now >= season.to_ms,
        can_get_aurum: aurum.as_ref().is_some_and(|a| a["open"] == true),
        armed: keep.armed.clone(),
        going: keep.going.clone(),
        scroll: keep.scroll,
    })
}

/// An item on a page: its name, kind, what it offers, and whether it is worn now (the wardrobe's word).
fn pass_item(grant: &str, state: &dyn Fn(&str) -> ItemState, wardrobe: &Value) -> PassItem {
    let (kind, key) = grant.split_once(':').unwrap_or(("", grant));
    let worn = match kind {
        "title" => wardrobe["title"] == key,
        "aura" => wardrobe["aura"] == key,
        "icon" => wardrobe["icon"] == key,
        "glyph" => {
            let has = |l: &Value| l.as_array().is_some_and(|l| l.iter().any(|g| g == key));
            has(&wardrobe["glyphs"]) && !has(&wardrobe["glyphsOff"])
        }
        "kill" | "portal" | "mount" => wardrobe["effects"][kind] == key,
        _ => false,
    };
    PassItem {
        grant: grant.to_string(),
        name: grant_name(grant),
        kind: pass_text::pass_grant_kind(grant).to_string(),
        state: state(grant),
        worn,
        look: kind == "glyph",
    }
}

/// A press in the Folios, kept in `d` (the open folio, its page, the armed spend) and redrawn off the latest read. A
/// spend's second press answers the ask the JS's `flow.passBuy(season, grant)` / `flow.passUnlock(season)` makes.
pub fn folio_press(d: &mut ShopData, read: Option<&Value>, now: f64, r: PassRequest) -> Option<UiAsk> {
    let f = d.folios.as_ref()?;
    let mut keep = Keep {
        open: f.spread.as_ref().map(|sp| (sp.track, sp.page)),
        armed: f.armed.clone(),
        going: f.going.clone(),
        scroll: f.scroll,
    };
    let sid = pass_season_shown_of(read, now)?.id;
    let mut ask = None;
    match r {
        PassRequest::OpenFolio(t) => keep.open = Some((t, landing(read, now, t))),
        PassRequest::Back => keep.open = None,
        PassRequest::Page(p) => keep.open = keep.open.map(|(t, _)| (t, p)),
        // a spend's answer still out: no other spends (enhancedPass.js spend's `pending`)
        PassRequest::Spend(_) if f.going.is_some() => {}
        PassRequest::Spend(id) if keep.armed.as_deref() == Some(id.as_str()) => {
            keep.armed = None;
            keep.going = Some(id.clone());
            let args = if id == UNLOCK_ID { vec![sid.to_string()] } else { vec![sid.to_string(), id.clone()] };
            let verb = if id == UNLOCK_ID { "unlock" } else { "buy" };
            ask = Some(UiAsk { screen: FOLIOS_SCREEN.into(), verb: verb.into(), args });
        }
        PassRequest::Spend(id) => keep.armed = Some(id),
        // toAurum: the shop's Aurum section, from its top
        PassRequest::GetAurum => {
            if let Some(i) = d.sections.iter().position(|(n, _)| n == category_text("aurum").unwrap_or("Aurum")) {
                (d.section, d.scroll) = (i, 0.0);
            }
        }
        PassRequest::Wear(grant) => {
            // the wardrobe's wear press (dfo-net's `wear`): its kind as the wardrobe names it
            let (kind, key) = grant.split_once(':').unwrap_or(("", &grant));
            let kind: String = kind.chars().take(1).flat_map(char::to_uppercase).chain(kind.chars().skip(1)).collect();
            let args = vec![format!("kind={kind}"), format!("key={key}")];
            ask = Some(UiAsk { screen: FOLIOS_SCREEN.into(), verb: "wear".into(), args });
        }
    }
    d.folios = folios_data(read, now, &keep);
    ask
}

/// The shop as drawn now: the Folios redrawn off the latest read, a spend's answer (`said`, counted past `since`)
/// ending its "Buying..." and said under the head - its note, or the refusal's sentence (accountFlow.js passAct).
pub fn heard(d: &ShopData, read: Option<&Value>, now: f64, since: u64, said: &(u64, bool, String)) -> ShopData {
    let mut d = d.clone();
    let Some(f) = d.folios.as_ref() else { return d };
    let answered = said.0 > since;
    let keep = Keep {
        open: f.spread.as_ref().map(|sp| (sp.track, sp.page)),
        armed: f.armed.clone(),
        going: f.going.clone().filter(|_| !answered),
        scroll: f.scroll,
    };
    d.folios = folios_data(read, now, &keep).map(|mut p| {
        p.note = answered.then(|| said_text(&p.season_name, said));
        p
    });
    d
}

/// A spend's answer in words: `passBought` / `passUnlocked`, or `accountRefusalText`.
fn said_text(season: &str, (_, ok, w): &(u64, bool, String)) -> String {
    match (ok, w.is_empty()) {
        (true, true) => format!("The Gilded Folio of {season} is unlocked."),
        (true, false) => format!("{} is yours. Wear it here or from your profile.", grant_name(w)),
        (false, _) => dfo_net::account::account_refusal_text(w).to_string(),
    }
}

/// The Folios' asks' screen (dfo-net's `ui` routes it to the pass's account calls).
pub const FOLIOS_SCREEN: &str = "folios";

/// `openFolio`: a cover pressed opens its spread on the first page with an item still to buy.
pub fn landing(read: Option<&Value>, now: f64, t: Track) -> usize {
    let Some(season) = pass_season_shown_of(read, now) else { return 0 };
    let bought: Vec<String> = read
        .and_then(|d| pass_card_of(&d["pass"]))
        .and_then(|c| c["bought"].as_array().cloned())
        .map(|l| l.iter().filter_map(|g| g.as_str().map(str::to_string)).collect())
        .unwrap_or_default();
    let pages: Vec<Vec<String>> = pass_panels_of(season.id, track_id(t))
        .iter()
        .map(|p| p.items.iter().map(|x| x.grant.to_string()).collect())
        .collect();
    pass_landing_page(&pages, &bought)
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
    fn the_folios_follow_the_pass_card_and_spend_on_the_second_press() {
        let s1 = dfo_trades::pass::PASS_SEASONS[0];
        let now = s1.from_ms + 1000.0;
        let read = json!({
            "account": { "handle": "someone" },
            "aurum": { "open": true, "balance": 250 },
            "pass": { "season": "s1", "open": true, "stage": 0, "bought": ["glyph:cog"], "today": 12 },
        });
        let mut d = shop_data(Some(&read), now);
        assert_eq!(d.sections.last().map(|s| s.0.as_str()), Some("Folios"));
        let f = d.folios.clone().expect("the season's folios");
        assert_eq!(f.found, Some((12, 100)));
        assert_eq!(f.covers[0].owned, 1);
        assert!(matches!(f.covers[1].unlock, Some(ItemState::Short { need: 750, .. })));
        assert!(!f.challenges.is_empty(), "the tremor's challenges");
        assert_eq!(folio_press(&mut d, Some(&read), now, PassRequest::OpenFolio(Track::Free)), None);
        let sp = d.folios.as_ref().and_then(|f| f.spread.clone()).expect("the Brass Folio open");
        assert_eq!(sp.items[0].state, ItemState::Held);
        assert!(matches!(sp.items[1].state, ItemState::Afford { price: 200 } | ItemState::Short { .. }));
        let buy = || PassRequest::Spend("icon:aetherium".into());
        assert_eq!(folio_press(&mut d, Some(&read), now, buy()), None, "the first press arms it");
        let a = folio_press(&mut d, Some(&read), now, buy()).expect("the second sends it");
        assert_eq!((a.screen.as_str(), a.verb.as_str()), (FOLIOS_SCREEN, "buy"));
        assert_eq!(a.args, vec!["s1".to_string(), "icon:aetherium".into()]);
        assert_eq!(d.folios.as_ref().and_then(|f| f.going.as_deref()), Some("icon:aetherium"), "Buying...");
        assert_eq!(folio_press(&mut d, Some(&read), now, buy()), None, "no second spend while one is out");
        let waiting = heard(&d, Some(&read), now, 0, &(0, false, String::new()));
        assert!(waiting.folios.as_ref().is_some_and(|f| f.going.is_some() && f.note.is_none()));
        let no = heard(&d, Some(&read), now, 0, &(1, false, "pass-short".into()));
        let f = no.folios.expect("the folios");
        assert_eq!(f.going, None);
        assert_eq!(f.note.as_deref(), Some(dfo_net::account::account_refusal_text("pass-short")));
        let yes = heard(&d, Some(&read), now, 0, &(1, true, "icon:aetherium".into())).folios.expect("the folios");
        assert!(yes.note.is_some_and(|n| n.starts_with("Aetherium Shard is yours")));
        // past the Bay's days: no card, still the season shown, and nobody can buy
        let out = shop_data(None, now).folios.expect("shown signed out");
        assert_eq!(out.cannot, Some(Cannot::Reading));
    }
}
