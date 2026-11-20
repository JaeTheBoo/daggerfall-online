//! The Holdings tab's Stable page (`src/ui/holdingsPages.js`): the horse and the wagon, each its card with where it is
//! (a state word and the line under it, `stableWords`), the wagon's load against its limit, the care lines with their
//! presses, then Summon, Send away and Rename horse, the last act's word, and the foot that says how the pair stand in
//! the world. Drawn with the classic [`page`](dfo_ui::page) kit in place of the pause window's DOM pane.
//!
//! The runtime's view comes through [`HoldingsState`]; a press answers a [`HoldingsIntent`]. The horse's new name is a
//! field the caller keeps. Departures: the pictures, the meters' bars (their numbers are drawn), the look and paint
//! swatches and the tamed dragon's card are not drawn; the care lines (hunger, bond, breath, repair, feed and kit
//! presses) are the state's words. The Fleet page is `src/ui/fleetPage.js`'s, not ported here.

use crate::market::Lines;
use dfo_ui::page::{Cell, Page, PageHit, PageView, Row, Tone};
use dfo_ui::settingsmap::CATEGORIES;
use dfo_ui::text::Font;
use dfo_ui::Quads;

/// `optionPath` (src/ui/settings/settingsMap.js): where a switch lives, "Settings › World › Travel"; the last place an item stands.
pub fn option_path(item: &str) -> String {
    let mut found = None;
    for t in CATEGORIES {
        for s in t.sections {
            if s.items.contains(&item) {
                found = Some((t, s));
            }
        }
    }
    match found {
        None => "Settings".into(),
        Some((t, s)) if t.sections.len() > 1 => format!("Settings \u{203a} {} \u{203a} {}", t.title, s.title),
        Some((t, _)) => format!("Settings \u{203a} {}", t.title),
    }
}

/// `farWords`: how far a thing stands (metres).
pub fn far_words(m: Option<f64>) -> String {
    match m {
        None => "away from here".into(),
        Some(m) if m < 1000.0 => format!("{m} m away"),
        // `toFixed(1)` rounds a half up, where `{:.1}` rounds it to even
        Some(m) => format!("{:.1} km away", (m / 100.0).round() / 10.0),
    }
}

/// `TRANSPORT`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Transport {
    #[default]
    Foot,
    Horse,
    Cart,
    Ship,
}

/// `HORSE_MODE` (src/systems/horse/horseCartLaw.js).
pub mod horse_mode {
    pub const HITCHED_TO_WAGON: u8 = 0;
    pub const LOOSE_STATIONARY: u8 = 1;
    pub const WITH_PLAYER: u8 = 2;
    pub const NONE: u8 = 3;
    pub const FOLLOWING_PLAYER: u8 = 4;
}

/// `WAGON_MODE` (src/systems/horse/horseCartLaw.js).
pub mod wagon_mode {
    pub const NONE: u8 = 0;
    pub const WITH_PLAYER: u8 = 1;
    pub const DEPLOYED: u8 = 2;
    pub const FOLLOWING_PLAYER: u8 = 3;
}

/// The runtime's view (`src/systems/horse/horseCart.js stableView`) while Horse Cart and Cargo is on.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StableView {
    pub persistence: bool,
    pub has_horse: bool,
    pub has_cart: bool,
    pub transport: Transport,
    pub horse_mode: u8,
    pub wagon_mode: u8,
    pub horse_at: Option<f64>,
    pub wagon_at: Option<f64>,
    pub horse_stabled: bool,
    pub wagon_stabled: bool,
    pub horse_name: String,
    /// Either stands out of the stable (Send away is offered).
    pub out: bool,
    pub kg: f64,
    pub limit: f64,
}

/// What the Stable page reads (`StableModel`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StableModel {
    /// Horse Cart and Cargo is on.
    pub hcc: bool,
    pub has_horse: bool,
    pub has_cart: bool,
    pub view: Option<StableView>,
    /// `stableWagonName`: the wagon driven, and its kind under it where it is no plain cart.
    pub wagon_name: String,
    pub wagon_kind: Option<String>,
}

/// A card's chip and line (`stableWords`' `{ state, tone, line }`); `away` is the `is-away` tone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    pub state: &'static str,
    pub away: bool,
    pub line: String,
}

const WITH_YOU: &str = "With you";

fn w(state: &'static str, away: bool, line: impl Into<String>) -> Words {
    Words { state, away, line: line.into() }
}

/// `stableWords`: where the horse and the wagon each are; `None` for one not owned.
pub fn stable_words(m: &StableModel) -> (Option<Words>, Option<Words>) {
    let v = match (&m.view, m.hcc) {
        (Some(v), true) => v,
        _ => {
            let horse = m.has_horse.then(|| w(WITH_YOU, false, "Ride from the Transport window."));
            let wagon = m.has_cart.then(|| w(WITH_YOU, false, "Its load rides with you."));
            return (horse, wagon);
        }
    };
    if !v.persistence {
        let classic = || w(WITH_YOU, false, "Physical persistence is off: it travels with you.");
        return (v.has_horse.then(classic), v.has_cart.then(classic));
    }
    let riding = v.transport == Transport::Horse;
    let driving = v.transport == Transport::Cart;
    let team = v.wagon_mode == wagon_mode::FOLLOWING_PLAYER && v.horse_mode == horse_mode::HITCHED_TO_WAGON;
    let beside = || w(WITH_YOU, false, "At your side. It waits outside the next door you go through.");
    let horse = v.has_horse.then(|| {
        if riding {
            w("Riding", false, "You are in the saddle.")
        } else if driving {
            w("In harness", false, "Pulling your wagon.")
        } else if team || v.horse_mode == horse_mode::FOLLOWING_PLAYER {
            w("Following", false, if team { "Following you with the wagon." } else { "Following you." })
        } else if v.horse_mode == horse_mode::LOOSE_STATIONARY {
            w("Waiting", true, format!("Waiting where you left it, {}.", far_words(v.horse_at)))
        } else if v.horse_mode == horse_mode::HITCHED_TO_WAGON && v.wagon_mode == wagon_mode::DEPLOYED {
            w("Hitched", true, format!("Hitched to your parked wagon, {}.", far_words(v.wagon_at)))
        } else if !v.horse_stabled {
            beside()
        } else {
            w("Stabled", true, "Stabled. Mount it from the Transport window, or summon it to your side.")
        }
    });
    let wagon = v.has_cart.then(|| {
        if driving {
            w("Driving", false, "You are on the box.")
        } else if team {
            w("Following", false, "Following you behind your horse.")
        } else if v.wagon_mode == wagon_mode::DEPLOYED {
            w("Parked", true, format!("Parked {}.", far_words(v.wagon_at)))
        } else if !v.wagon_stabled {
            beside()
        } else if v.has_horse {
            w("Stabled", true, "Stored. Drive it from the Transport window, or summon it.")
        } else {
            w("Stabled", true, "Stored. You need a horse to pull it.")
        }
    });
    (horse, wagon)
}

/// The page's last words (`drawStablePage`'s foot).
pub fn stable_foot(m: &StableModel) -> String {
    let path = option_path("feat:mod-horse-cart-and-cargo");
    match (m.hcc, m.view.as_ref().is_some_and(|v| v.persistence)) {
        (true, true) => {
            "Your horse and wagon stand in the world: summoned to your side, or sent back to the stable.".into()
        }
        (true, false) => format!(
            "Turn on physical persistence (Horse Cart and Cargo\u{2019}s options, {path}) to have them stand in the world."
        ),
        _ => format!("Turn on Horse Cart and Cargo ({path}) to have your horse and wagon stand in the world."),
    }
}

pub const NO_STABLE: &str = "You own no horse and no wagon. A city's or town's Stable sells horses to ride, and its \
Wagon Yard carts and wagons to carry more than you can.";

/// A care line under a card, and its press ("Feed oats (3)", "Use a repair kit (1)").
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CareLine {
    pub text: String,
    pub button: Option<(String, bool)>,
}

/// The Stable's reads.
pub trait HoldingsState {
    fn stable(&self) -> StableModel;
    /// The ridden horse's care lines, and the wagon's.
    fn horse_care(&self) -> Vec<CareLine> {
        vec![]
    }
    fn wagon_care(&self) -> Vec<CareLine> {
        vec![]
    }
    /// The last act's word, and whether it went (`_said`).
    fn said(&self) -> Option<(String, bool)> {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoldingsIntent {
    None,
    Close,
    Summon,
    SendAway,
    /// Open the horse's name field.
    Rename,
    /// The field's Name.
    SaveName,
    /// The field's Keep.
    KeepName,
    /// A care line's press, the horse's or the wagon's.
    HorseCare(usize),
    WagonCare(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Act {
    None,
    Act(HoldingsIntent),
}

#[derive(Debug, Default)]
pub struct StablePage {
    /// The horse's name field is open.
    pub renaming: bool,
    kit: Page,
}

impl StablePage {
    fn view(&self, s: &dyn HoldingsState) -> (PageView, Vec<Act>) {
        let mut l = Lines::new();
        let m = s.stable();
        let (horse, wagon) = stable_words(&m);
        let page = |l: Lines<Act>, foot: String| {
            let v = PageView { title: "Stable".into(), tabs: vec![], tab: 0, rows: l.rows, foot };
            (v, l.acts)
        };
        if horse.is_none() && wagon.is_none() {
            l.note(NO_STABLE, Act::None);
            return page(l, String::new());
        }
        let v = if m.hcc { m.view.clone() } else { None };
        let card = |l: &mut Lines<Act>, name: &str, words: &Words, sub: Option<&str>| {
            let mut r = Row::plain(name, vec![Cell::Text(words.state.into())]);
            r.tone = Tone::Title;
            l.push(r, Act::None);
            if let Some(sub) = sub {
                l.push(Row::note(sub), Act::None);
            }
            l.note(&words.line, Act::None);
        };
        let cares = |l: &mut Lines<Act>, lines: Vec<CareLine>, act: fn(usize) -> HoldingsIntent| {
            for (i, c) in lines.into_iter().enumerate() {
                match c.button {
                    Some((label, enabled)) => {
                        l.push(Row::plain(c.text, vec![Cell::Button { label, enabled }]), Act::Act(act(i)))
                    }
                    None => l.note(&c.text, Act::None),
                }
            }
        };
        if let Some(h) = &horse {
            let named = v.as_ref().map(|v| v.horse_name.clone()).filter(|n| !n.is_empty());
            card(&mut l, named.as_deref().unwrap_or("Your horse"), h, named.as_ref().map(|_| "Your horse"));
            if self.renaming {
                l.push(
                    Row::plain(
                        "Your horse's name",
                        vec![
                            Cell::Button { label: "Name".into(), enabled: true },
                            Cell::Button { label: "Keep".into(), enabled: true },
                        ],
                    ),
                    Act::None,
                );
            }
            cares(&mut l, s.horse_care(), HoldingsIntent::HorseCare);
        }
        if let Some(wg) = &wagon {
            card(&mut l, &m.wagon_name, wg, m.wagon_kind.as_deref());
            if let Some(v) = v.as_ref().filter(|v| v.limit > 0.0) {
                let load = format!("{} / {}", v.kg.max(0.0).round(), v.limit.round());
                l.push(Row::plain("Load", vec![Cell::Text(load)]), Act::None);
            }
            cares(&mut l, s.wagon_care(), HoldingsIntent::WagonCare);
        }
        if let Some((text, _)) = s.said() {
            l.note(&text, Act::None);
        }
        if let Some(v) = v.as_ref().filter(|v| v.persistence) {
            l.button("Your horse and wagon come to your side", "Summon", true, Act::Act(HoldingsIntent::Summon));
            if v.out {
                l.button("Back to the stable", "Send away", true, Act::Act(HoldingsIntent::SendAway));
            }
        }
        if m.hcc && horse.is_some() && !self.renaming {
            l.button("Rename horse", "Rename", true, Act::Act(HoldingsIntent::Rename));
        }
        l.note(&stable_foot(&m), Act::None);
        page(l, String::new())
    }

    pub fn click(&mut self, s: &dyn HoldingsState, vx: f64, vy: f64) -> HoldingsIntent {
        let (v, acts) = self.view(s);
        match self.kit.hit(&v, vx, vy) {
            Some(PageHit::Close) => HoldingsIntent::Close,
            Some(PageHit::Cell { row, cell, .. }) => match acts[row] {
                Act::Act(HoldingsIntent::Rename) => {
                    self.renaming = true;
                    HoldingsIntent::Rename
                }
                Act::Act(i) => i,
                // the name field's row: Name, then Keep
                Act::None if self.renaming => {
                    self.renaming = false;
                    if cell == 0 {
                        HoldingsIntent::SaveName
                    } else {
                        HoldingsIntent::KeepName
                    }
                }
                Act::None => HoldingsIntent::None,
            },
            _ => HoldingsIntent::None,
        }
    }

    pub fn key_down(&mut self, s: &dyn HoldingsState, code: &str) -> HoldingsIntent {
        match code {
            "Escape" => HoldingsIntent::Close,
            "Enter" if self.renaming => {
                self.renaming = false;
                HoldingsIntent::SaveName
            }
            _ => {
                let (v, _) = self.view(s);
                self.kit.key(&v, code);
                HoldingsIntent::None
            }
        }
    }

    pub fn wheel(&mut self, s: &dyn HoldingsState, dir: i32) {
        let (v, _) = self.view(s);
        self.kit.scroll_by(&v, dir);
    }

    pub fn draw(&mut self, out: &mut Quads, s: &dyn HoldingsState, width: f64, height: f64, font: &Font) {
        let (v, _) = self.view(s);
        self.kit.draw(out, &v, width, height, font);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_ui::page::{CONTENT, ROW_H};

    fn model() -> StableModel {
        let view = StableView {
            persistence: true,
            has_horse: true,
            has_cart: true,
            horse_mode: horse_mode::LOOSE_STATIONARY,
            wagon_mode: wagon_mode::DEPLOYED,
            horse_at: Some(1500.0),
            wagon_at: Some(40.0),
            out: true,
            kg: 120.0,
            limit: 750.0,
            ..StableView::default()
        };
        StableModel {
            hcc: true,
            has_horse: true,
            has_cart: true,
            view: Some(view),
            wagon_name: "Wagon".into(),
            wagon_kind: None,
        }
    }

    struct Yard;
    impl HoldingsState for Yard {
        fn stable(&self) -> StableModel {
            model()
        }
    }

    #[test]
    fn words_say_where_each_stands() {
        let (h, w) = stable_words(&model());
        assert_eq!(h.unwrap().line, "Waiting where you left it, 1.5 km away.");
        assert_eq!(w.unwrap().line, "Parked 40 m away.");
        let mut m = model();
        m.hcc = false;
        assert_eq!(stable_words(&m).1.unwrap().line, "Its load rides with you.");
        assert_eq!(far_words(None), "away from here");
    }

    #[test]
    fn option_path_names_the_switch() {
        assert!(option_path("feat:mod-horse-cart-and-cargo").starts_with("Settings \u{203a} "));
        assert_eq!(option_path("nothing"), "Settings");
    }

    #[test]
    fn presses() {
        let y = |r: usize| CONTENT[1] + r as f64 * ROW_H + 2.0;
        let right = CONTENT[0] + CONTENT[2] - 4.0;
        let mut p = StablePage::default();
        // horse card, its line; wagon card, its line, Load; Summon, Send away, Rename
        assert_eq!(p.click(&Yard, right, y(5)), HoldingsIntent::Summon);
        assert_eq!(p.click(&Yard, right, y(6)), HoldingsIntent::SendAway);
        assert_eq!(p.click(&Yard, right, y(7)), HoldingsIntent::Rename);
        // the field now stands under the horse's line: Name, Keep
        assert_eq!(p.click(&Yard, right, y(2)), HoldingsIntent::KeepName);
        assert!(!p.renaming);
    }
}
