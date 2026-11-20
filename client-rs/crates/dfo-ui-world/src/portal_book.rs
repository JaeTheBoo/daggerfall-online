//! The Portal Book's window (`src/scenes/portalBookHost.js`, its words from src/systems/portalBook.js): the kept spots,
//! each opened with one Portal Stone outdoors; inside a house, "keep this house"; and a spot forgotten. It is a
//! dfo-ui [`ChoiceWindow`]. Every press is a request to the server ([`UiAsk`] on screen `portalBook`); whether the
//! book is full, the house may be kept or a stone is spent is the server's answer, worded by [`refused_line`] and the
//! other lines here.

use dfo_intent::UiAsk;
use dfo_ui::talk::{ChoiceOption, ChoiceWindow};

/// `PORTAL_BOOK_MAX`: the most spots a book keeps.
pub const PORTAL_BOOK_MAX: usize = 10;
/// The screen name on every request.
pub const SCREEN: &str = "portalBook";

/// The kind of house a spot is kept at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpotKind {
    Home,
    Hall,
    Friend,
}

/// A kept spot as the book lists it: its kind, the owner's or guild's name (`n`) and the town (`t`).
#[derive(Debug, Clone, PartialEq)]
pub struct PortalSpot {
    pub k: SpotKind,
    pub n: String,
    pub t: String,
}

/// `portalSpotLabel`.
pub fn portal_spot_label(s: &PortalSpot) -> String {
    match s.k {
        SpotKind::Home => format!("Your home in {}", s.t),
        SpotKind::Friend => format!("{}'s home in {}", s.n, s.t),
        SpotKind::Hall if !s.n.is_empty() => format!("{}'s hall in {}", s.n, s.t),
        SpotKind::Hall => format!("Your guild's hall in {}", s.t),
    }
}

/// A spot's key on the list: 1..9, then 0 for the tenth.
fn key_of(i: usize) -> String {
    format!("Digit{}", (i + 1) % 10)
}

fn option(code: impl Into<String>, label: impl Into<String>) -> ChoiceOption {
    ChoiceOption { code: code.into(), label: label.into() }
}

/// `open()`: the book's window. `stones`: the Portal Stones the pack holds (every stack). `interior`: the player is
/// inside a building. `here`: that building is a house the book may keep (`bookHouseOf` answered).
pub fn book_window(spots: &[PortalSpot], stones: u32, interior: bool, here: bool) -> ChoiceWindow {
    let mut lines = vec![
        "Portal Book".to_string(),
        format!("You carry {stones} Portal Stone{}.", if stones == 1 { "" } else { "s" }),
    ];
    if spots.is_empty() {
        lines.push("No spots kept. Open the book inside a house to keep its door.".into());
    }
    if interior && !here {
        lines.push(NO_HOUSE.into());
    }
    let mut options = Vec::new();
    if here {
        options.push(option("KeyK", "K - keep this house"));
    }
    for (i, s) in spots.iter().take(PORTAL_BOOK_MAX).enumerate() {
        options.push(option(key_of(i), format!("{} - {}", (i + 1) % 10, portal_spot_label(s))));
    }
    if !spots.is_empty() {
        options.push(option("KeyF", "F - forget a spot"));
    }
    options.push(option("Escape", "Esc - close"));
    ChoiceWindow::new(lines, options)
}

/// The forget menu.
pub fn forget_window(spots: &[PortalSpot]) -> ChoiceWindow {
    let mut options: Vec<ChoiceOption> = spots
        .iter()
        .enumerate()
        .map(|(i, s)| option(key_of(i), format!("{} - {}", (i + 1) % 10, portal_spot_label(s))))
        .collect();
    options.push(option("Escape", "Esc - close"));
    ChoiceWindow::new(vec!["Forget which spot?".into()], options)
}

const NO_HOUSE: &str = "Keep a spot from inside your home, your guild hall or a friend's home.";

/// What a pick on the book does.
#[derive(Debug, Clone, PartialEq)]
pub enum BookAnswer {
    /// Send this request.
    Ask(UiAsk),
    /// Say this line in chat and close.
    Say(String),
    /// Open [`forget_window`].
    ForgetMenu,
    Close,
}

fn ask(verb: &str, args: Vec<String>) -> BookAnswer {
    BookAnswer::Ask(UiAsk { screen: SCREEN.into(), verb: verb.into(), args })
}

/// The book's pick (a [`ChoiceWindow`] code). `exterior`: the player stands outdoors, where a portal may open.
pub fn book_pick(code: &str, spots: usize, here: bool, exterior: bool) -> BookAnswer {
    match code {
        "KeyK" if here => ask("keep", Vec::new()),
        "KeyF" if spots > 0 => BookAnswer::ForgetMenu,
        "Escape" => BookAnswer::Close,
        _ => match spot_index(code, spots.min(PORTAL_BOOK_MAX)) {
            Some(_) if !exterior => BookAnswer::Say("Go outside to open a portal. Keep this house with K.".into()),
            Some(i) => ask("open", vec![i.to_string()]),
            None => BookAnswer::Close,
        },
    }
}

/// The forget menu's pick.
pub fn forget_pick(code: &str, spots: usize) -> BookAnswer {
    match spot_index(code, spots) {
        Some(i) => ask("forget", vec![i.to_string()]),
        None => BookAnswer::Close,
    }
}

fn spot_index(code: &str, n: usize) -> Option<usize> {
    let d: usize = code.strip_prefix("Digit")?.parse().ok()?;
    let i = if d == 0 { 9 } else { d - 1 };
    (i < n).then_some(i)
}

/// Why the server refused a keep.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    Full,
    NoHouse,
    NoStone,
}

/// The line a refusal says.
pub fn refused_line(r: Refused) -> String {
    match r {
        Refused::Full => format!("The book is full. Forget a spot first ({PORTAL_BOOK_MAX} at most)."),
        Refused::NoHouse => NO_HOUSE.into(),
        Refused::NoStone => "You have no Portal Stone. Buy them at any shop.".into(),
    }
}

/// The line a keep says: kept, or moved when the same house was kept again.
pub fn kept_line(spot: &PortalSpot, again: bool) -> String {
    format!("{}: {}.", if again { "Spot moved" } else { "Kept" }, portal_spot_label(spot))
}

/// The line a forget says.
pub fn forgot_line(spot: &PortalSpot) -> String {
    format!("Forgot: {}.", portal_spot_label(spot))
}

/// `bookHouseOf`'s landing: outside the front door nearest the feet, facing out. `door`: that door's world centre
/// and normal (dfo-actors `closest_door_to` over the building's doors, asked from the feet plus 1.17 m). None for no
/// house to keep: `closed` (a ship's cabin, a caravan, a rented room), no building, neither a home nor a deed.
pub fn book_house_landing(keepable: bool, closed: bool, door: Option<([f64; 3], [f64; 3])>) -> Option<([f64; 3], f64)> {
    const EXIT_DOOR_OFFSET: f64 = 0.35 * 3.0;
    let (pos, n) = door.filter(|_| keepable && !closed)?;
    let landing =
        [pos[0] + n[0] * EXIT_DOOR_OFFSET, pos[1] + n[1] * EXIT_DOOR_OFFSET, pos[2] + n[2] * EXIT_DOOR_OFFSET];
    Some((landing, n[0].atan2(n[2])))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spot(k: SpotKind, n: &str, t: &str) -> PortalSpot {
        PortalSpot { k, n: n.into(), t: t.into() }
    }

    #[test]
    fn the_book_lists_its_spots_and_keys() {
        let spots = vec![spot(SpotKind::Home, "", "Daggerfall"), spot(SpotKind::Hall, "", "Wayrest")];
        let w = book_window(&spots, 1, true, true);
        assert_eq!(w.lines, vec!["Portal Book", "You carry 1 Portal Stone."]);
        let labels: Vec<&str> = w.options.iter().map(|o| o.label.as_str()).collect();
        assert_eq!(
            labels,
            vec![
                "K - keep this house",
                "1 - Your home in Daggerfall",
                "2 - Your guild's hall in Wayrest",
                "F - forget a spot",
                "Esc - close"
            ]
        );
        let e = book_window(&[], 3, true, false);
        assert_eq!(e.lines.len(), 4);
        assert_eq!(e.options.len(), 1);
        let ten: Vec<PortalSpot> = (0..12).map(|i| spot(SpotKind::Friend, &format!("P{i}"), "Sentinel")).collect();
        let w = book_window(&ten, 0, false, false);
        assert_eq!(w.options[9].code, "Digit0");
        assert_eq!(w.options[9].label, "0 - P9's home in Sentinel");
        assert_eq!(w.options.len(), 12);
    }

    #[test]
    fn picks_are_requests() {
        assert_eq!(
            book_pick("Digit2", 2, false, true),
            BookAnswer::Ask(UiAsk { screen: "portalBook".into(), verb: "open".into(), args: vec!["1".into()] })
        );
        assert!(matches!(book_pick("Digit1", 2, true, false), BookAnswer::Say(_)));
        assert_eq!(book_pick("Digit3", 2, false, true), BookAnswer::Close);
        assert!(matches!(book_pick("KeyK", 0, true, false), BookAnswer::Ask(UiAsk { ref verb, .. }) if verb == "keep"));
        assert_eq!(book_pick("KeyF", 1, false, true), BookAnswer::ForgetMenu);
        assert_eq!(forget_pick("Digit0", 10), ask("forget", vec!["9".into()]));
        assert_eq!(forget_window(&[spot(SpotKind::Home, "", "X")]).options.len(), 2);
        assert_eq!(kept_line(&spot(SpotKind::Friend, "Ana", "Tulune"), true), "Spot moved: Ana's home in Tulune.");
        assert!(refused_line(Refused::Full).contains("(10 at most)"));
    }

    #[test]
    fn the_landing_stands_outside_the_door_facing_out() {
        let (at, yaw) = book_house_landing(true, false, Some(([1.0, 0.0, 2.0], [0.0, 0.0, -1.0]))).expect("house");
        assert!((at[2] - (2.0 - 1.05)).abs() < 1e-12 && at[0] == 1.0);
        assert!((yaw - std::f64::consts::PI).abs() < 1e-12);
        assert_eq!(book_house_landing(true, true, Some(([0.0; 3], [0.0, 0.0, 1.0]))), None);
        assert_eq!(book_house_landing(false, false, Some(([0.0; 3], [0.0, 0.0, 1.0]))), None);
    }
}
