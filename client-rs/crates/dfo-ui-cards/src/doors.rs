//! The doors to the shop, talk and service windows (src/ui/talkDoor.js, src/ui/tradeDoor.js, src/ui/merchant/merchantRepairDoor.js,
//! src/ui/merchant/merchantServiceDoor.js, src/ui/tavernDoor.js, src/ui/playerTradeDoor.js, src/ui/arena/arenaDoor.js, src/ui/brokerDoor.js,
//! src/ui/reforgeDoor.js, src/ui/bounty/bountyDoor.js), the box click catcher (src/ui/boxClickCatcher.js) and the painting cache
//! (src/ui/paintingImage.js).
//!
//! A door picks the face a window opens in (the classic art window, or the enhanced skin's panel), the tutorial page
//! its first open pops, and keeps one overlay of its kind open at a time. The windows themselves live in dfo-ui
//! (talk, trade, shops), dfo-ui-enhanced and dfo-ui-social.

use std::collections::HashMap;

use dfo_assets::cifrci::CifRciFile;
use dfo_assets::palette::DfPalette;
use dfo_ui::image::{bitmap_rgba, UiImage};

/// The UI skin worn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skin {
    Classic,
    Enhanced,
}

/// Which window a door opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Door {
    Talk,
    Trade,
    MerchantRepair,
    MerchantService,
    Tavern,
    PlayerTrade,
    Arena,
    Broker,
    Reforge,
    BountyBoard,
    BountyNotice,
}

/// The face a window opens in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    /// The classic art window (dfo-ui).
    Classic,
    /// The enhanced skin's DOM panel (dfo-ui-enhanced), or an online window's own face.
    Panel,
}

impl Door {
    /// `noteFirstUse`'s tutorial page, none for a door that pops none (a finished bounty's notice).
    pub fn tutorial(self) -> Option<&'static str> {
        Some(match self {
            Door::Talk => "talk",
            Door::Trade | Door::MerchantRepair | Door::MerchantService => "shops",
            Door::Tavern => "tavern",
            Door::PlayerTrade => "player-trade",
            Door::Arena => "arena",
            Door::Broker => "sigil-sets",
            Door::Reforge => "reforge",
            Door::BountyBoard => "bounties",
            Door::BountyNotice => return None,
        })
    }

    /// `*DoorReady`: whether the window can open now. A classic window needs its art loaded; the panel-only windows
    /// (player trade, arena, broker, reforge, bounties) always have their face.
    pub fn ready(self, skin: Skin, art_loaded: bool) -> bool {
        self.face(skin) == Face::Panel || art_loaded
    }

    /// The face the window opens in under `skin`.
    pub fn face(self, skin: Skin) -> Face {
        match self {
            Door::Talk | Door::Trade | Door::MerchantRepair | Door::MerchantService | Door::Tavern => match skin {
                Skin::Classic => Face::Classic,
                Skin::Enhanced => Face::Panel,
            },
            _ => Face::Panel,
        }
    }
}

/// `createTradeWindow`: a lycanthrope's racial refusal (the rules' words) says its box and opens nothing.
pub fn trade_refused(racial_refusal: Option<&str>) -> Option<String> {
    racial_refusal.map(String::from)
}

/// A button on the enhanced merchant panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MerchantAct {
    Repair,
    Talk,
    Sell,
    /// The shop's own service (Sell, Banking ...).
    Service,
    Wardrobe,
    Portal,
    Exit,
}

/// `MERCHANT_SERVICE_LABEL`: any service but Banking reads Sell.
pub fn merchant_service_label(service: &str) -> &'static str {
    if service == "Banking" {
        "Banking"
    } else {
        "Sell"
    }
}

/// The enhanced merchant panel's title and buttons, in the JS's order. `wardrobe` and `portal` are their labels when
/// the shop has them (a tailor's or smith's Wardrobe, the Portal Stone).
pub fn merchant_panel(
    repair: bool,
    service: &str,
    wardrobe: Option<&str>,
    portal: Option<&str>,
) -> (&'static str, Vec<(String, MerchantAct)>) {
    let mut b: Vec<(String, MerchantAct)> = if repair {
        vec![
            ("Repair item".into(), MerchantAct::Repair),
            ("Talk".into(), MerchantAct::Talk),
            ("Sell".into(), MerchantAct::Sell),
        ]
    } else {
        vec![("Talk".into(), MerchantAct::Talk), (merchant_service_label(service).into(), MerchantAct::Service)]
    };
    if let Some(w) = wardrobe {
        b.push((w.into(), MerchantAct::Wardrobe));
    }
    if let Some(p) = portal {
        b.push((p.into(), MerchantAct::Portal));
    }
    b.push(("Exit".into(), MerchantAct::Exit));
    (if repair { "Repair Shop" } else { "Merchant" }, b)
}

/// `ARENA_DOOR_REFRESH_S`: the arena window asks again each second.
pub const ARENA_DOOR_REFRESH_S: f64 = 1.0;

/// A singleton overlay door (arena, broker, reforge, bounty): opening one closes the last; `close` answers whether
/// one was open.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct OverlayDoor {
    pub open: bool,
    since: f64,
}

impl OverlayDoor {
    pub fn open(&mut self) {
        *self = OverlayDoor { open: true, since: 0.0 };
    }

    pub fn close(&mut self) -> bool {
        std::mem::replace(&mut self.open, false)
    }

    /// The arena's refresh: true once a second while open.
    pub fn tick(&mut self, dt: f64) -> bool {
        if !self.open {
            return false;
        }
        self.since += dt.max(0.0);
        if self.since < ARENA_DOOR_REFRESH_S {
            return false;
        }
        self.since = 0.0;
        true
    }
}

/// `BOX_CLICK_CATCHER_Z`: the layer over the enhanced overlays that sends their clicks to a classic box.
pub const BOX_CLICK_CATCHER_Z: i32 = 29;

/// `boxWantsTheClicks`: a box still up, that pauses play, over an open enhanced overlay, and not covered by
/// another window, takes every click on the screen.
pub fn box_wants_the_clicks(done: bool, pauses: bool, overlay_open: bool, covered: bool) -> bool {
    !done && pauses && overlay_open && !covered
}

/// `paintingImage`: a painting's CIF record, read once and kept (a failed read is kept as none, never retried).
#[derive(Debug, Default)]
pub struct PaintingCache {
    cache: HashMap<String, Option<UiImage>>,
}

impl PaintingCache {
    /// The picture for `filename` record `idx`; `read` fetches the file the first time.
    pub fn get(
        &mut self,
        filename: &str,
        idx: i32,
        palette: &DfPalette,
        read: &dyn Fn(&str) -> Option<Vec<u8>>,
    ) -> Option<&UiImage> {
        if filename.is_empty() {
            return None;
        }
        let key = format!("{filename}:{idx}");
        self.cache
            .entry(key)
            .or_insert_with(|| {
                let bytes = read(filename)?;
                let cif = CifRciFile::load(&bytes, filename, Some(palette.clone())).ok()?;
                let bmp = cif.bitmap(idx, 0).ok()??;
                Some(bitmap_rgba(&bmp, palette, Some(0)))
            })
            .as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faces_and_panels() {
        assert_eq!(Door::Talk.face(Skin::Classic), Face::Classic);
        assert!(!Door::Trade.ready(Skin::Classic, false));
        assert!(Door::Arena.ready(Skin::Classic, false));
        assert_eq!(Door::BountyNotice.tutorial(), None);
        let (title, b) = merchant_panel(true, "", Some("Wardrobe"), None);
        assert_eq!(title, "Repair Shop");
        assert_eq!(
            b.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(),
            ["Repair item", "Talk", "Sell", "Wardrobe", "Exit"]
        );
        assert_eq!(merchant_panel(false, "Identify", None, None).1[1].0, "Sell");
        let mut d = OverlayDoor::default();
        d.open();
        assert!(!d.tick(0.6));
        assert!(d.tick(0.6));
        assert!(d.close());
        assert!(!d.close());
        let mut c = PaintingCache::default();
        assert!(c.get("PAINT.CIF", 0, &DfPalette::default(), &|_| None).is_none());
    }
}
