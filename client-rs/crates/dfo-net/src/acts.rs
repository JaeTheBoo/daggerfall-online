//! The game's acts ([`crate::intent::NetWorld::take_acts`]) that put a request on the wire, as the JS sends one for
//! the same press: the Vendor page's region read (`marketBook.vendors(region)`, src/ui/vendor/vendorPage.js's search) and its
//! other buttons, and the shop popup's. A pickup is not an act's send: it changes the standing place's memory, which
//! the room's host says in its next publish ([`crate::world_publish::WorldPublish`]).

use crate::account_routes as ar;
use crate::ui::UiRoute;
use dfo_intent::{Intent, ShopAsk, VendorAsk};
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
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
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
}
