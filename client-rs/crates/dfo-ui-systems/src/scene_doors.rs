//! The words and keyed choices of two scene doors (src/scenes/instanceDoor.js, src/scenes/holdDoor.js) and the
//! questline offers' lines (src/scenes/quest/questlineOffers.js). The instance window offers the rows the instance
//! law hands it (systems/instancePlaces.js instanceOffer) and answers a pick; which rows exist, whether an instance
//! opens and whose ship's hold opens are rules the caller decides.

use dfo_ui::talk::{ChoiceOption, ChoiceWindow};

/// One row the instance law offers at a door.
#[derive(Clone, Debug, PartialEq)]
pub enum InstanceRow {
    Public,
    Mine,
    Castle,
    /// A party partner's instance, by the partner's name.
    Join(String),
}

/// INSTANCE_TEXT, in English.
pub mod instance_text {
    pub const LINE: &str = "Enter the shared world, or an instance of your own for you and your party?";
    pub const HOLD_LINE: &str =
        "Privateer's Hold is closed to the public. You may enter an instance of your own, for you and your party.";
    pub const PUBLIC: &str = "Public";
    pub const MINE: &str = "Your instance";
    pub const CASTLE: &str = "Your guild's castle";
    pub const CASTLE_LINE: &str =
        "Enter the shared castle, or your guild's own? Only your guild's members can enter it.";
    pub const LEAVE: &str = "Leave";
    pub const QUEST_HERE: &str = "Your quest's business here waits in your instance.";
    pub const QUEST_PUBLIC: &str =
        "Your quest's business here is only in your instance. The shared dungeon is smaller and has none of it.";
    pub const UNAVAILABLE: &str = "Your instance could not be opened. Try again in a moment.";
    pub const REFUSED: &str = "That instance is closed to you. Only its owner and their party can enter.";
    /// A partner's instance.
    pub fn join(name: &str) -> String {
        format!("{name}'s instance")
    }
}

/// The instance door's choice (instanceDoor.js `choose`): the place's name, the line for a Hold, a castle-only door or
/// any other, the quest warning when the public room is laid smaller, then Digit1.. per row and Escape to leave.
/// `quest_public` is the caller's `!isHold && !startLair && relaid && questHere`.
pub fn instance_choice(name: &str, is_hold: bool, quest_public: bool, rows: &[InstanceRow]) -> ChoiceWindow {
    use instance_text as tx;
    let castle_only = !quest_public && rows.iter().all(|r| matches!(r, InstanceRow::Public | InstanceRow::Castle));
    let line = if is_hold {
        tx::HOLD_LINE
    } else if castle_only {
        tx::CASTLE_LINE
    } else {
        tx::LINE
    };
    let lines = [name, line, if quest_public { tx::QUEST_PUBLIC } else { "" }]
        .into_iter()
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect();
    let mut options: Vec<ChoiceOption> = rows
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let word = match r {
                InstanceRow::Public => tx::PUBLIC.to_string(),
                InstanceRow::Mine => tx::MINE.to_string(),
                InstanceRow::Castle => tx::CASTLE.to_string(),
                InstanceRow::Join(n) => tx::join(n),
            };
            ChoiceOption { code: format!("Digit{}", i + 1), label: format!("{} - {word}", i + 1) }
        })
        .collect();
    options.push(ChoiceOption { code: "Escape".into(), label: format!("Esc - {}", tx::LEAVE) });
    ChoiceWindow::new(lines, options)
}

/// The row a picked code answers on the instance window (None: Leave, or a code no row has).
pub fn instance_pick<'a>(rows: &'a [InstanceRow], code: &str) -> Option<&'a InstanceRow> {
    let n: usize = code.strip_prefix("Digit")?.parse().ok()?;
    rows.get(n.checked_sub(1)?)
}

/// holdDoor.js: the hulls that carry a hold (every one but the Rowboat, comeSailAwayBoat.js HULL_NAMES' order).
pub const HULL_HOLDS: [bool; 5] = [false, true, true, true, true];
/// holdsCargo: whether hull `hull` carries a hold.
pub fn holds_cargo(hull: usize) -> bool {
    HULL_HOLDS.get(hull).copied().unwrap_or(false)
}

/// The hold window's title: the ship's name's, or the plain one.
pub fn hold_title(name: &str) -> String {
    if name.is_empty() {
        "Ship's hold".into()
    } else {
        format!("{name}'s hold")
    }
}

/// The hold door's refusals, in English.
pub mod hold_text {
    pub const NONE: &str = "There's no hold here.";
    pub const ROWBOAT: &str = "Rowboats have no hold.";
    pub const NOT_YOURS: &str = "You don't own that ship.";
    pub const NO_SEA: &str = "Come Sail Away is not running.";
    pub const NO_SHIP: &str = "You have no ship with a hold.";
}

/// questlineOffers.js takeWords: the line a Take up says, by its outcome (`ok`, else the refusal's reason).
pub fn take_words(ok: bool, reason: Option<&str>, title: &str) -> String {
    if ok {
        return format!("You took up {title}. It is on the Quests tab of the pause menu.");
    }
    match reason {
        Some("noplace") => "It cannot be taken up here. Try again in a town, or in another region.".into(),
        _ => "That questline is not on offer now.".into(),
    }
}

/// questlineOffers.js letterText: a letter's rows as the board reads them: each paragraph's hard-wrapped lines joined
/// by a space, the paragraphs a blank line apart.
pub fn letter_text(rows: &[&str]) -> String {
    let joined = rows.iter().map(|r| js_trim(r)).collect::<Vec<_>>().join("\n");
    let mut paras = Vec::new();
    let mut rest = joined.as_str();
    // split(/\n{2,}/): a run of two or more newlines ends a paragraph.
    while let Some(i) = rest.find("\n\n") {
        paras.push(&rest[..i]);
        rest = rest[i..].trim_start_matches('\n');
    }
    paras.push(rest);
    paras
        .into_iter()
        .map(|p| p.split('\n').filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" "))
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// String.prototype.trim: JS whitespace and line terminators (Rust's `trim` adds only a few the rows never hold).
fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
}
