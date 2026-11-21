//! Which door makes the character at boot: src/scenes/testPresetHost.js `createTestPreset`'s four arms, the heir's
//! failed birth (its notice, src/systems/realmSaves.js `setRealmNotice` and `takeRealmNotice`, and
//! src/scenes/shared.js `exitToTitleMenu`'s once-only last word before the door), and the address a born member
//! reloads at (src/systems/legacy/store.js `newestSaveOf` over src/systems/legacy/places.js `loadSearch`, both
//! dfo-tail's).
//!
//! The arms' work is the host's: the test room (src/systems/testRoom.js), the heir's result (legacyHost.bornResult, in
//! dfo-rulesp's `legacy`), the wizard ([`crate::flow::ChargenFlow`]) and the headless skip
//! ([`crate::headless::apply_headless_chargen`]).

use dfo_tail::legacy::store::Storage;
use serde_json::Value;

/// src/systems/realmSaves.js `REALM_NOTICE_KEY`: the tab's one line for the Online page or the title menu.
pub const REALM_NOTICE_KEY: &str = "dagger.realm.notice";

/// What the boot reads to pick the door.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BootAsk {
    /// A test room preset was named (`?test=`).
    pub test_preset: bool,
    /// The character already exists (a load restored it, or creation ran).
    pub chargen_done: bool,
    pub legacyborn: bool,
    pub load: bool,
    /// `?class=`, raw.
    pub class: Option<String>,
    pub classicload: bool,
    /// peekPendingClassicSave(): a real classic import waits.
    pub pending_classic: bool,
}

/// The door the boot opens.
#[derive(Debug, Clone, PartialEq)]
pub enum BootWay {
    /// The test room's character.
    TestPreset,
    /// A member of the family born (the heir, or a sibling played first).
    LegacyBorn,
    /// The headless skip, its class index as `Number(params.get('class'))` reads it.
    Headless(f64),
    /// The wizard.
    Wizard,
    /// A save is about to load: no door.
    None,
}

/// `createTestPreset`'s choice: the test room first, then (with no character yet) the born member when the address
/// says so and is not a load, the `?class=` skip, and the wizard unless a save or a real classic import is about to
/// load.
pub fn boot_way(a: &BootAsk) -> BootWay {
    if a.test_preset {
        BootWay::TestPreset
    } else if !a.chargen_done && a.legacyborn && !a.load {
        BootWay::LegacyBorn
    } else if let (false, Some(c)) = (a.chargen_done, &a.class) {
        BootWay::Headless(dfo_items::js::string_to_number(c))
    } else if !a.chargen_done && !a.load && !(a.classicload && a.pending_classic) {
        BootWay::Wizard
    } else {
        BootWay::None
    }
}

/// `legacyBirthFailed(why)`'s notice: what the title menu (offline) or the Online page (`realm_new`) says when the
/// heir could not be born.
pub fn heir_failed_notice(why: &str, realm_new: bool) -> String {
    let next =
        if realm_new { "Choose who carries it on from the Online page" } else { "Load the fallen's save to try again" };
    format!("The heir could not be born: {why}. The house waits. {next}.")
}

/// The reason a birth with no waiting result gives.
pub const NO_BIRTH_WAITS: &str = "no birth waits for this address";

/// `setRealmNotice(storage, text)`: the line kept for the next page; false when the storage refuses.
pub fn set_realm_notice(storage: &mut dyn Storage, text: &str) -> bool {
    storage.set_item(REALM_NOTICE_KEY, text).is_ok()
}

/// `takeRealmNotice(storage)`: the kept line, read once (taken away when there was one); None when there is none or
/// the storage refuses.
pub fn take_realm_notice(storage: &mut dyn Storage) -> Option<String> {
    let t = storage.get_item(REALM_NOTICE_KEY).ok()??;
    storage.remove_item(REALM_NOTICE_KEY).ok()?;
    Some(t)
}

/// The address a born member's page takes after the birth's save: the newest save of `character_id` among the
/// slots' cards (`[key, card]`), as a load of it (`loadSearch`). None when no save carries the id.
pub fn born_address(info: &[(Value, Value)], character_id: &str, pathname: &str, search: &str) -> Option<String> {
    let id = Value::String(character_id.to_string());
    let key = dfo_tail::legacy::store::newest_save_of(info, Some(&id));
    if key.as_f64().is_some_and(|k| k < 0.0) {
        return None;
    }
    Some(format!("{pathname}{}", dfo_tail::legacy::places::load_search(search, &key)))
}

/// `exitToTitleMenu`'s door: a realm character's last checkpoint (`setBeforeTitleExit`) runs once, then the door
/// goes on to the page's own path.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TitleDoor {
    before: bool,
}

/// What one `exitToTitleMenu()` call does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TitleStep {
    /// Run the last word (the checkpoint and the leave), then call [`TitleDoor::exit`] again whatever it answers.
    LastWordFirst,
    /// Stand the unload guard down and go to this address (the page's path, its query dropped).
    Navigate(String),
}

impl TitleDoor {
    /// `setBeforeTitleExit(fn)`: a last word is set (or cleared).
    pub fn set_before(&mut self, on: bool) {
        self.before = on;
    }

    /// `exitToTitleMenu()`.
    pub fn exit(&mut self, pathname: &str) -> TitleStep {
        if std::mem::take(&mut self.before) {
            TitleStep::LastWordFirst
        } else {
            TitleStep::Navigate(pathname.to_string())
        }
    }
}
