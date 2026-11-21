//! The game's acts ([`crate::intent::NetWorld::take_acts`]) that put a request on the wire, as the JS sends one for
//! the same press: the Vendor page's region read (`marketBook.vendors(region)`, src/ui/vendor/vendorPage.js's search) and its
//! other buttons, and the shop popup's. A pickup is not an act's send: it changes the standing place's memory, which
//! the room's host says in its next publish ([`crate::world_publish::WorldPublish`]).

use crate::account_routes as ar;
use crate::ui::UiRoute;
use dfo_intent::{Intent, LevelAsk, ShopAsk, VendorAsk};
use serde_json::{json, Value};

/// How many regions the Vendor page's picker steps over: all of Tamriel's, 0..70.
pub const VENDOR_REGIONS: i64 = 71;

/// What the acts read beyond the intent: who plays, where the player stands, and the Vendor page's region.
#[derive(Debug, Default, Clone)]
pub struct ActBooks {
    /// The character playing (`characterIdOf(playerEntity)`): the traders' doors are read for it.
    pub character: Option<String>,
    /// The region the player stands in (`vendorRegionHere()`), any of Tamriel's 0..70; None where there is no bank.
    pub region_here: Option<i64>,
    /// The Vendor page's region (`_st.region`): the region here when the page first draws, else the one picked.
    pub vendor_region: Option<i64>,
    /// The region whose traders the page read last (`_st.foundFor`).
    pub vendor_read: Option<i64>,
    /// The character's level now (`entity.level`): a level-up asks for the next one. None before the world said it.
    pub level: Option<i64>,
    /// The rollout is the Oghma Infinium's read (charsheet.js `oghma`), not a level.
    pub oghma: bool,
    /// The rollout's points as placed, in STAT_KEYS_ORDER (charsheet.js `spreadOf(base, working)`).
    pub spread: [i64; 8],
}

impl ActBooks {
    /// src/ui/vendor/vendorPage.js's reads as the page draws: the region here first (0 with none), its traders read once a
    /// region (`marketBook.vendors(region)`: `/v1/market/vendors` with the character). Window when read already.
    pub fn vendor_draw(&mut self) -> UiRoute {
        let region = *self.vendor_region.get_or_insert(self.region_here.unwrap_or(0));
        if self.vendor_read == Some(region) {
            return UiRoute::Window;
        }
        self.vendor_read = Some(region);
        let character = self.character.as_deref().map_or(Value::Null, |c| json!(c));
        ar::account_market_vendors(&json!(region), &character).map_or(UiRoute::Refused, UiRoute::Account)
    }
}

/// marketBook.myVendors' path: the Vendor page's own traders, their stock, what sold and the takings.
pub const MY_VENDORS_PATH: &str = "/v1/market/myvendors";

/// The Vendor page's `mine` read as the page lays it (vendorPage.js drawVendorPage's YOUR TRADERS, FOR SALE and SOLD):
/// each trader with the stock it holds (the listing id kept for Take back), the sales newest first, the takings.
/// A refusal keeps what the page held, with the service's words. `prior`'s search and region stay.
pub fn vendor_of_mine(
    answer: &Value,
    prior: Option<&dfo_intent::Vendor>,
    now: f64,
    town_of: &dyn Fn(f64) -> Option<String>,
) -> dfo_intent::Vendor {
    use dfo_intent::{Trader, VendorPiece};
    let mut v = prior.cloned().unwrap_or_default();
    v.now = now;
    if answer["ok"] != Value::Bool(true) {
        let why = answer["error"].as_str().unwrap_or("server");
        v.error = Some(crate::account::account_refusal_text(why).to_string());
        return v;
    }
    let d = &answer["data"];
    let name = |it: &Value| -> String {
        ["name", "shortName"].iter().find_map(|k| it[*k].as_str()).unwrap_or("a piece").to_string()
    };
    let num = |x: &Value| x.as_f64().unwrap_or(0.0);
    let list = |k: &str| d[k].as_array().cloned().unwrap_or_default();
    let stock = list("stock");
    v.traders = list("traders")
        .iter()
        .map(|t| Trader {
            // vendorPage.js townOf: the town's name off its map id, 'a town' where the world names none
            town: t["map"].as_f64().and_then(town_of).unwrap_or_else(|| "a town".into()),
            pieces: stock
                .iter()
                .filter(|l| l["vendor"]["map"] == t["map"] && l["vendor"]["id"] == t["id"])
                .map(|l| VendorPiece {
                    name: name(&l["item"]),
                    price: num(&l["price"]) as i64,
                    at: num(&l["expiresAt"]),
                    id: l["id"].as_str().map(str::to_string).unwrap_or_else(|| l["id"].to_string()),
                })
                .collect(),
        })
        .collect();
    let mut sold: Vec<Value> = list("sold");
    sold.extend(list("patronSold"));
    sold.sort_by(|a, b| num(&b["at"]).total_cmp(&num(&a["at"])));
    v.sold = sold
        .iter()
        .map(|s| VendorPiece {
            name: name(&s["item"]),
            price: num(&s["gets"]) as i64,
            at: num(&s["at"]),
            id: String::new(),
        })
        .collect();
    v.takings = num(&d["gold"]) as i64;
    v.error = None;
    v
}

/// The route an act takes, or None for an act that is not a shop's or the Vendor page's (the motor's, the hotbar's
/// ...: the game layer's own).
pub fn act_route(intent: &Intent, b: &mut ActBooks) -> Option<UiRoute> {
    Some(match intent {
        Intent::Vendor(ask) => match ask {
            // the picker's next or previous region, its traders read
            VendorAsk::Region(d) => {
                let at = b.vendor_region.unwrap_or(b.region_here.unwrap_or(0));
                b.vendor_region = Some((at + i64::from(*d)).rem_euclid(VENDOR_REGIONS));
                b.vendor_draw()
            }
            // the words filter the region's rows read; the region is read first if it was not
            VendorAsk::Search(_) => match b.vendor_draw() {
                UiRoute::Window => UiRoute::Local("the search over the region's traders read (vendorPage.js)"),
                read => read,
            },
            // src/scenes/vendorHost.js vendorTake: the listing cancelled through the market book, its piece collected back
            VendorAsk::TakeBack { .. } => {
                UiRoute::Unported("a piece taken back off the trader (vendorHost vendorTake: marketBook.cancel)")
            }
            // src/scenes/vendorHost.js vendorCollectGold: only in a region with a bank, under the realm record's act
            VendorAsk::Collect => match b.region_here {
                None => UiRoute::Window,
                Some(_) => {
                    UiRoute::Unported("the takings collected, under the realm record's act (marketBook collectGold)")
                }
            },
            VendorAsk::Waypoint(_) | VendorAsk::ClearWaypoint => {
                UiRoute::Local("the trader's waypoint on the world map (vendorHost vendorWaypointOn)")
            }
            VendorAsk::Close => UiRoute::Window,
        },
        // the shop popup's buttons open the shop's own windows (the trade, the talk, the guild's services) on this
        // client; their own presses send
        Intent::Shop(ask) => match ask {
            ShopAsk::Exit => UiRoute::Window,
            _ => UiRoute::Local("the shop's own window (the trade, the talk or the guild service it opens)"),
        },
        Intent::LevelUp(ask) => level_up(*ask, b),
        // pkg-winrows-talk2: townTalk.js openTalkWindow's pick (talkWindow.js TalkWindow): the talk engine answers a
        // topic on the page and sends the realm nothing; a legacy row was turned into the legacy host's Topic press
        // before it got here (dfo-app talk_topics.rs).
        Intent::TalkPick(_) | Intent::Goodbye => UiRoute::Local("townTalk.js: the talk's topic, answered on the page"),
        // pkg-winrows-talk2
        _ => return None,
    })
}

/// src/ui/charsheet.js `_ask` over src/systems/levelUpAct.js: the rollout places its points on this client, and its
/// confirm is the realm's `levelUp` act `{ s, to }` (the next level), or the Oghma's `oghma` act `{ s }`. The act's
/// rule (`levelUpRefusal`, `spreadRefusal`) judges the spread; a confirm before the level is known asks nothing.
fn level_up(ask: LevelAsk, b: &mut ActBooks) -> UiRoute {
    match ask {
        LevelAsk::Raise(i) | LevelAsk::Lower(i) if i >= b.spread.len() => UiRoute::Refused,
        LevelAsk::Raise(i) => {
            b.spread[i] += 1;
            UiRoute::Window
        }
        LevelAsk::Lower(i) => {
            b.spread[i] = (b.spread[i] - 1).max(0);
            UiRoute::Window
        }
        LevelAsk::Ascend if b.oghma => UiRoute::Act { k: "oghma", a: json!({ "s": std::mem::take(&mut b.spread) }) },
        LevelAsk::Ascend => match b.level {
            Some(l) => UiRoute::Act { k: "levelUp", a: json!({ "s": std::mem::take(&mut b.spread), "to": l + 1 }) },
            None => UiRoute::Refused,
        },
    }
}

#[cfg(test)]
mod tests {
    // pkg-winrows-talk2
    #[test]
    fn a_talk_pick_is_the_pages_own_step() {
        let mut b = ActBooks::default();
        assert!(matches!(act_route(&Intent::TalkPick(2), &mut b), Some(UiRoute::Local(_))));
        assert!(matches!(act_route(&Intent::Goodbye, &mut b), Some(UiRoute::Local(_))));
    }
    // pkg-winrows-talk2

    use super::*;

    #[test]
    fn the_vendor_page_reads_each_region_once() {
        let mut b = ActBooks { character: Some("c1".into()), region_here: Some(70), ..ActBooks::default() };
        let UiRoute::Account(a) = b.vendor_draw() else { panic!("a read") };
        assert_eq!(
            (a.path.as_str(), a.body.clone()),
            ("/v1/market/vendors", Some(json!({"region": 70, "character": "c1"})))
        );
        assert_eq!(b.vendor_draw(), UiRoute::Window);
        assert!(matches!(act_route(&Intent::Vendor(VendorAsk::Search("x".into())), &mut b), Some(UiRoute::Local(_))));
        let Some(UiRoute::Account(a)) = act_route(&Intent::Vendor(VendorAsk::Region(1)), &mut b) else { panic!() };
        assert_eq!(a.body, Some(json!({"region": 0, "character": "c1"})), "past 70 the picker comes round to 0");
        b.region_here = None;
        assert_eq!(act_route(&Intent::Vendor(VendorAsk::Collect), &mut b), Some(UiRoute::Window));
        assert_eq!(act_route(&Intent::Jump, &mut b), None);
    }

    #[test]
    fn the_rollout_places_its_points_here_and_asks_the_next_level() {
        let mut b = ActBooks::default();
        let go = |a: LevelAsk, b: &mut ActBooks| act_route(&Intent::LevelUp(a), b).unwrap();
        assert_eq!(go(LevelAsk::Ascend, &mut b), UiRoute::Refused, "the level is not known yet");
        b.level = Some(7);
        for a in [LevelAsk::Raise(0), LevelAsk::Raise(0), LevelAsk::Raise(7), LevelAsk::Lower(3), LevelAsk::Lower(7)] {
            assert_eq!(go(a, &mut b), UiRoute::Window);
        }
        assert_eq!(go(LevelAsk::Raise(8), &mut b), UiRoute::Refused, "no ninth attribute");
        assert_eq!(
            go(LevelAsk::Ascend, &mut b),
            UiRoute::Act { k: "levelUp", a: json!({"s": [2, 0, 0, 0, 0, 0, 0, 0], "to": 8}) }
        );
        assert_eq!(b.spread, [0; 8], "a confirm starts the next rollout empty");
        b.oghma = true;
        go(LevelAsk::Raise(1), &mut b);
        assert_eq!(
            go(LevelAsk::Ascend, &mut b),
            UiRoute::Act { k: "oghma", a: json!({"s": [0, 1, 0, 0, 0, 0, 0, 0]}) }
        );
    }

    #[test]
    fn my_traders_are_laid_with_their_stock_and_the_listing_kept() {
        let ans = json!({"ok": true, "data": {
            "traders": [{"map": 7, "id": "v1"}],
            "stock": [{"id": "L9", "price": 40, "expiresAt": 99, "item": {"name": "Dagger"}, "vendor": {"map": 7, "id": "v1"}}],
            "sold": [{"item": {"name": "Ring"}, "gets": 12, "at": 5}],
            "gold": 12
        }});
        let v = vendor_of_mine(&ans, None, 1.0, &|m| (m == 7.0).then(|| "Wayrest".into()));
        assert_eq!(v.traders[0].town, "Wayrest");
        assert_eq!(v.traders.len(), 1);
        assert_eq!(v.traders[0].pieces[0].id, "L9");
        assert_eq!(v.sold[0].price, 12);
        assert_eq!(v.takings, 12);
        let err = vendor_of_mine(&json!({"ok": false, "error": "server"}), Some(&v), 2.0, &|_| None);
        assert!(err.error.is_some() && err.traders.len() == 1);
    }
}
