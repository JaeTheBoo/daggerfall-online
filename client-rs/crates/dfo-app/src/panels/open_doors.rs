//! The open package's doors that ride on requests: a press on one window (or a world act) that opens another. Each
//! frame [`Doors::step`] reads the frame's intents and answers the windows to open and the intents to send on.
//!
//! - wardrobe: the shop popup's Wardrobe row (scenes/wardrobeCounter.js, ui/wardrobe/wardrobeDoor.js createWardrobeOverlay)
//! - bank purchase: the bank window's Buy Ship / Buy House (ui/bankWindow.js, scenes/worldModes.js BankPurchaseWindow)
//! - icon picker: the spellbook's icon press (ui/spell/spellbookWindow.js _openIconPicker)
//! - PvP menu: the hot bar's PvP door (ui/pvpSpellMenu.js openMenu, ui/enhanced/enhancedHotbar.js openHotbarSecondSet)
//! - wait: the quest's `raise time by` online (scenes/foragingWait.js add, waitRealSeconds, waitLine)

use std::path::PathBuf;

use dfo_arena::pvp::kit::KitSlot;
use dfo_arena::pvp::set::{make_kit, pvp_store_of, unmake_kit};
use dfo_intent::{Intent, ShopAsk, UiAsk};
use dfo_ui_desk::pvpmenu::PvpMenuView;
use serde_json::{json, Value};

use super::{ask_named, Feed, PanelId};

/// scenes/foragingWait.js WAIT_PER_HOUR: real seconds a game hour.
const WAIT_PER_HOUR: f64 = 8.0;

/// scenes/foragingWait.js waitRealSeconds: a wait of `minutes` game minutes, in real seconds (to the hundredth).
pub fn wait_real_seconds(minutes: f64) -> f64 {
    (minutes / 60.0 * WAIT_PER_HOUR * 100.0).round() / 100.0
}

/// The PvP set's store (ui/pvpSpellMenu.js PVP_SET_STORE `dfo.pvpBar.v2`), kept as a file in the app's config folder.
/// CLIENT-DECIDES: a client-local pref, as the JS keeps it in the page's storage.
#[derive(Default)]
pub struct PvpPrefs {
    raw: Value,
    made: Vec<KitSlot>,
    path: Option<PathBuf>,
}

impl PvpPrefs {
    /// ui/pvpSpellMenu.js loadPvpStore: the v2 record, else an empty one.
    // shortcut: the v1 bar (dfo.pvpKitBar.v1) and the normal set's carry-over are not read; upgrade when the hot bar's
    // sets are ported.
    pub fn load(path: Option<PathBuf>) -> PvpPrefs {
        let raw = path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .unwrap_or(Value::Null);
        let made = pvp_store_of(&raw).map(|s| s.made).unwrap_or_default();
        PvpPrefs { raw, made, path }
    }

    /// ui/pvpSpellMenu.js savePvpStore: `{ v: 2, set, made }`; a failed write keeps it for the session.
    fn save(&mut self) {
        let set = self.raw.get("set").cloned().unwrap_or_else(|| json!([]));
        self.raw = json!({ "v": 2, "set": set, "made": self.made });
        if let Some(p) = &self.path {
            if let Some(d) = p.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let _ = std::fs::write(p, self.raw.to_string());
        }
    }

    pub fn view(&self) -> PvpMenuView {
        // shortcut: the combat lock (pvpSpellMenu.js lockLeft) is 0; upgrade when the flag host's lock reaches the feed.
        PvpMenuView { made: self.made.clone(), lock_ms: 0.0, armed: None }
    }

    /// The menu's Make and Remove (pvpSpellMenu.js makeKit / unmakeKit on the store, then savePvpStore).
    fn answer(&mut self, a: &UiAsk) {
        match a.verb.as_str() {
            "Make" => {
                let Some(s) = a.args.first().and_then(|t| kit_slot_debug(t)) else { return };
                if let Some(next) = make_kit(&self.made, &json!(s)) {
                    self.made = next;
                    self.save();
                }
            }
            "Remove" => {
                let Some(i) = a.args.first().and_then(|t| t.parse::<f64>().ok()) else { return };
                self.made = unmake_kit(&self.made, i);
                self.save();
            }
            _ => {}
        }
    }
}

/// A KitSlot as the panels' request text writes it (`KitSlot { id: "damage", pick: Some(0), icon: 2 }`).
// shortcut: the panel's request reaches the host as its Debug text; upgrade when panel requests carry values.
fn kit_slot_debug(t: &str) -> Option<KitSlot> {
    let field = |k: &str| t.split(&format!("{k}: ")).nth(1).map(|r| r.split([',', '}']).next().unwrap_or("").trim());
    let id = field("id")?.trim_matches('"').to_string();
    let pick = field("pick")?.strip_prefix("Some(").and_then(|p| p.trim_end_matches(')').parse().ok());
    let icon = field("icon")?.parse().ok()?;
    Some(KitSlot { id, pick, icon })
}

/// The doors' memory between frames.
#[derive(Default)]
pub struct Doors {
    /// The spell whose icon the picker is choosing (spellbookWindow.js _openIconPicker's spell).
    icon_for: Option<String>,
    pub pvp: PvpPrefs,
    /// The window up last frame: a Notice or Seat newly up asks its reads.
    pub shown: Option<PanelId>,
    /// The Skins card's settings, kept on this device.
    pub skins: super::skin_store::SkinStore,
}

impl Doors {
    pub fn new() -> Doors {
        let path = crate::store::config_dir().map(|d| d.join("pvpbar.json"));
        let skins = super::skin_store::SkinStore::load(crate::store::config_dir().map(|d| d.join("mod-settings.json")));
        Doors { icon_for: None, pvp: PvpPrefs::load(path), shown: None, skins }
    }

    /// The Skins card's offer and what is worn (skinCard.js skinSets, wornSkin), the character's body female or not.
    pub fn skin_feed(&self, feed: &mut Feed, female: bool) {
        feed.skin_card = Some(self.skins.card(female));
    }

    /// The frame's intents: the windows they open, and the intents to send on.
    pub fn step(&mut self, intents: &[Intent], feed: &mut Feed) -> (Vec<PanelId>, Vec<Intent>) {
        let (mut open, mut send) = (Vec::new(), Vec::new());
        feed.pvp_kit = Some(self.pvp.view());
        for i in intents {
            match i {
                // wardrobeCounter.js: the shop popup's Wardrobe row opens the wardrobe overlay
                Intent::Shop(ShopAsk::Wardrobe) => open.push(PanelId::Wardrobe),
                Intent::Ui(a) => match (a.screen.as_str(), a.verb.as_str()) {
                    // skinCard.js: a pick is setModSetting, kept on this device
                    ("skin", "setModSetting") => {
                        self.skins.press(&a.args);
                    }
                    // bankWindow.js: BUY SHIP / BUY HOUSE push BankPurchasePopup, its ships flag the row's
                    ("bankledger", "Button")
                        if matches!(a.args.first().map(String::as_str), Some("BuyShip" | "BuyHouse")) =>
                    {
                        let ships = a.args[0] == "BuyShip";
                        if let Some(b) = feed.bank.as_mut() {
                            b.0 = ships;
                        }
                        open.push(PanelId::Bank);
                    }
                    ("spellbook", "Icon") => {
                        self.icon_for = a.args.first().cloned();
                        open.push(PanelId::IconPicker);
                    }
                    // the picker's pick names the spell it was opened for
                    ("iconpicker", "Pick") => {
                        if let (Some(spell), Some(icon)) = (self.icon_for.take(), a.args.first()) {
                            send.push(ask_named("spellbook", "SetIcon", vec![spell, icon.clone()]));
                        }
                    }
                    ("hotbar", "PvpSet") => open.push(PanelId::PvpMenu),
                    ("pvpmenu", _) => self.pvp.answer(a),
                    // foragingWait.js add: the quest's raised time online, a wait of real seconds
                    ("quest", "RaiseTime") => {
                        let Some(secs) = a.args.first().and_then(|s| s.parse::<f64>().ok()) else { continue };
                        if secs > 0.0 {
                            let label = dfo_ui_social::scene_words::wait_line("");
                            feed.wait = Some((label, wait_real_seconds(secs / 60.0)));
                            open.push(PanelId::Wait);
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        (open, send)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ui(screen: &str, verb: &str, args: &[&str]) -> Intent {
        ask_named(screen, verb, args.iter().map(|s| s.to_string()).collect())
    }

    #[test]
    fn the_presses_open_their_windows() {
        let mut d = Doors::default();
        let mut f = Feed::default();
        let (o, _) = d.step(&[Intent::Shop(ShopAsk::Wardrobe), ui("bankledger", "Button", &["BuyShip"])], &mut f);
        assert_eq!(o, [PanelId::Wardrobe, PanelId::Bank]);
        let (o, _) = d.step(&[ui("spellbook", "Icon", &["3"])], &mut f);
        assert_eq!(o, [PanelId::IconPicker]);
        let (_, s) = d.step(&[ui("iconpicker", "Pick", &["12"])], &mut f);
        assert_eq!(s, [ui("spellbook", "SetIcon", &["3", "12"])]);
        let (o, _) = d.step(&[ui("quest", "RaiseTime", &["10800"])], &mut f);
        assert_eq!(o, [PanelId::Wait]);
        assert_eq!(f.wait, Some(("Time passes...".to_string(), 24.0)));
    }

    #[test]
    fn the_pvp_store_makes_and_removes() {
        let mut d = Doors::default();
        let mut f = Feed::default();
        let slot = format!("{:?}", KitSlot { id: "heal".into(), pick: None, icon: 3 });
        d.step(&[ui("pvpmenu", "Make", &[&slot])], &mut f);
        assert_eq!(d.pvp.made.len(), 1);
        assert_eq!(d.pvp.raw["v"], 2);
        d.step(&[ui("pvpmenu", "Remove", &["0"])], &mut f);
        assert!(d.pvp.made.is_empty());
    }
}
