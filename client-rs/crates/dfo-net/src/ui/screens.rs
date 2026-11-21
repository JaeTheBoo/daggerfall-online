//! The classic screens' presses on the wire (see [`super`]): the windows the world opens at a door (the tavern, the
//! leveling question, the virtue level-up, the chapter's roll, the Daedra's bargain, a shown page, the decision and input
//! boxes, the classic load window) and the classic pack, sheet, journal and spellbook's own presses.
//!
//! None of these windows talks to the wire itself in the JS: each hands its press to its host's hooks, which change the
//! character on this client (the realm's checkpoint carries the save, src/systems/realmSaves.js) or ask the realm home
//! an act (src/systems/realmActs.js doAct, src/systems/serviceAsk.js askService, src/systems/spell/bookActs.js
//! bookAct: a `{ t: 'do', k, a }` frame on the home's link, src/systems/realmHome.js act). The acts are asked by the
//! online driver through the home's session (realm_session.rs); the server's rule (actKinds.js) stays the judge.

use super::args::Args;
use super::UiRoute;

/// The route for `screen`'s `verb`, or None when `screen` is not one of these.
pub fn route(screen: &str, verb: &str, a: &Args) -> Option<UiRoute> {
    use UiRoute::{Local, Window};
    let num = |i: usize| a.at(i).is_some_and(|v| v.parse::<i64>().is_ok());
    let r = match (screen, verb) {
        // src/ui/tavernWindow.js: online the room is the realm's act (serviceAsk.js rentThroughHome: `rentRoom`)
        ("tavern", "room") => {
            Local("tavernWindow.js room: the realm act rentRoom through the home (online/driver.rs screen_act)")
        }
        // a meal is the menu's pick, its gold placed on the character (tavern.js eatOrDrink, the checkpoint carries it)
        ("tavern", "food") => Local("tavernWindow.js food: tavern.js eatOrDrink on this client"),
        ("tavern", "talk") => Local("worldModes.js openTavern onTalk: the innkeeper's talk"),
        ("tavern", "exit") => Window,

        // src/ui/levelingChoice.js: the pick is chargenSession.js's (the new character's leveling system)
        ("leveling", "Answer") if a.at(0).is_some() => Local("levelingChoice.js: chargenSession.js's leveling pick"),
        // src/ui/virtueLevelUp.js commit: oblivionLeveling.js commitVirtueLevelUp on the entity
        ("virtue", "Commit") if (0..8).all(num) => {
            Local("virtueLevelUp.js commit: oblivionLeveling.js commitVirtueLevelUp")
        }
        ("leveling" | "virtue", "Close" | "Cancel") => Window,

        // the roll and a shown page are read only (chapterRoll.js, pageWindow.js); a page's Keep is the journal's
        ("chapterroll", _) => Window,
        ("page", "Keep") => Local("world.js: pageWindow's keep, the journal page (journalPage.js)"),
        ("page", "Close") => Window,

        // src/ui/daedraSummonedWindow.js: the bargain's answer is daedraSummoning.js's, on this client
        ("daedra", "Answer") if matches!(a.at(0), Some("true" | "false")) => {
            Local("daedraSummonedWindow.js: daedraSummoning.js's answer to the bargain")
        }
        ("daedra", "Close") => Window,

        // the boxes answer their host's hooks (decisionBox.js onYes/onNo, inputMessageBox.js onSubmit)
        ("decision", "Yes" | "No") => Local("decisionBox.js: the host's onYes / onNo"),
        ("input", "Text") if a.at(0).is_some() => Local("inputMessageBox.js: the host's onSubmit"),
        ("decision" | "input", "Cancel" | "Close") => Window,

        // src/ui/loadClassicWindow.js: the picked save is read by classicSave.js on this client
        ("loadclassic", "Select") if num(0) => Window,
        ("loadclassic", "Load") if num(0) => Local("loadClassicWindow.js: classicSave.js's load of the pick"),
        ("loadclassic", "Exit") => Window,

        // src/ui/quest/questJournal.js: the notes are the character's own (the save carries them)
        ("journal", "move") if num(0) && num(1) => Local("questJournal.js: the note moved on this client"),
        ("journal", "remove") if num(0) => Local("questJournal.js: the note removed on this client"),
        ("journal", "note") if num(0) => Local("questJournal.js: the note written on this client"),

        // src/ui/spellbookWindow.js: a sale and a new name are realm acts (bookActs.js bookAct); the order and a
        // deletion are the book's own on this client
        ("spellbook", "buy") if num(0) => {
            Local("spellbookWindow.js buy: the realm act spellBuy through the home (online/driver.rs screen_act)")
        }
        ("spellbook", "rename") if num(0) => {
            Local("spellbookWindow.js rename: the realm act spellEdit through the home (online/driver.rs screen_act)")
        }
        ("spellbook", "delete") if num(0) => Local("spellbookWindow.js: the spell deleted from the book"),
        ("spellbook", "swap") if num(0) && num(1) => Local("spellbookWindow.js: the spells' order swapped"),
        ("spellbook", "sort") => Local("spellbookWindow.js: the book sorted"),

        // src/ui/native/nativeInventory.js: the remote pile, the wagon and the gold drop are the pack's own steps
        ("inventory", "remote") if num(0) => Local("nativeInventory.js: the remote pile's take or give"),
        ("inventory", "remoteIcon") if num(0) => Window,
        ("inventory", "wagon") => Local("nativeInventory.js: the wagon's pile"),
        ("inventory", "dropGold") => Local("nativeInventory.js _dropGold: the gold box"),

        // src/ui/charsheet.js: the info boxes and the skills' footer are the sheet's own pages; the name is kept on
        // the character (the checkpoint carries it)
        ("sheet", "info" | "skillFooter") => Window,
        ("sheet", "rename") if a.at(0).is_some() => Local("charsheet.js: the character's name on this client"),
        _ => return None,
    };
    Some(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn go(screen: &str, verb: &str, args: &[&str]) -> Option<UiRoute> {
        let v: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        route(screen, verb, &Args::new(&v))
    }

    #[test]
    fn the_realm_acts_are_named_unported_and_the_rest_stay_here() {
        assert!(matches!(go("tavern", "room", &[]), Some(UiRoute::Local(_))));
        assert!(matches!(go("spellbook", "buy", &["3"]), Some(UiRoute::Local(_))));
        assert!(matches!(go("journal", "move", &["1", "2"]), Some(UiRoute::Local(_))));
        assert_eq!(go("tavern", "exit", &[]), Some(UiRoute::Window));
        assert_eq!(go("journal", "move", &["x"]), None, "arguments that do not read are not this window's");
        assert_eq!(go("nowhere", "Close", &[]), None);
    }
}
