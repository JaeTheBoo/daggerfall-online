//! The wild zone's player text in English: `WILD_TEXT` (`src/systems/wild/wildZone.js`), `ETHER_WILD_TEXT` and the
//! sea's ring words (`src/systems/wild/etherWild.js`), `ZONE_SAFE_TEXT` (`src/systems/wild/zoneSafe.js`) and the zone
//! words a kind of zone registers (`src/systems/wild/wildZone.js` `zoneWord`, `zoneName`, `zoneRingName`).
//!
//! The JS reads each line through the text manager, so a translation may replace it; this port holds the English.

use super::js::{en_us, num_str, plural, round};
use super::zone::{wild_ring_bonus, wild_ring_loot, wild_ring_name, WILD_KIND, WILD_NAME, WILD_RINGS};

/// The sea's word (`src/world/ethericSea.js` `ETHER_WORD`).
pub const ETHER_WORD: &str = "Eltheric";
/// The sea's name in a sentence (`src/world/ethericSea.js` `ETHER_SEA_NAME`).
pub const ETHER_SEA_NAME: &str = "the Eltheric Ocean";
/// The sea's kind of zone (`src/systems/wild/etherWild.js` `ETHER_KIND`).
pub const ETHER_KIND: &str = "ether";

const GEAR: &str = "gear";
fn or_gear(item: Option<&str>) -> &str {
    item.filter(|s| !s.is_empty()).unwrap_or(GEAR)
}
fn named(name: Option<&str>) -> Option<&str> {
    name.filter(|s| !s.is_empty())
}

/// `WILD_TEXT.enter`.
pub fn enter() -> String {
    format!("You enter {WILD_NAME}, an open PvP zone. Foes here are four times as strong. If another player kills you, they may take one uninsured worn piece, or gold.")
}
/// `WILD_TEXT.leave`.
pub fn leave() -> String {
    format!("You leave {WILD_NAME}.")
}
/// `WILD_TEXT.chip`.
pub const CHIP: &str = "Open PvP";
/// `WILD_TEXT.chipTip`.
pub fn chip_tip() -> String {
    format!("{WILD_NAME}: other players may attack you. Foes are four times as strong and drop up to twice the loot (25% more at the edge, twice in the heart). A player's kill may cost uninsured gear or gold.")
}
/// `WILD_TEXT.mapKey`.
pub const MAP_KEY: &str = "Open PvP zone";
/// `WILD_TEXT.deathAway`.
pub fn death_away(name: Option<&str>) -> String {
    match named(name) {
        Some(n) => format!("Slain by {n} while you were away."),
        None => "You were slain while you were away.".into(),
    }
}
/// `WILD_TEXT.deathSlain`.
pub fn death_slain(name: Option<&str>) -> String {
    match named(name) {
        Some(n) => format!("Slain by {n}."),
        None => "Slain by another player.".into(),
    }
}
/// `WILD_TEXT.deathPvp`.
pub fn death_pvp(name: Option<&str>) -> String {
    format!("{} may take one uninsured worn piece of yours, or gold.", named(name).unwrap_or("Another player"))
}
/// `WILD_TEXT.deathDrop`.
pub fn death_drop(n: f64) -> String {
    if n > 0.0 {
        let s = if n == 1.0 { "thing you carried lies" } else { "things you carried lie" };
        format!("{} {s} where you fell, for ten minutes.", num_str(n))
    } else {
        String::new()
    }
}
/// `WILD_TEXT.deathKept`.
pub fn death_kept() -> String {
    "Nothing dropped. You pay the usual death penalty.".into()
}
/// `WILD_TEXT.deathBurnt`.
pub fn death_burnt(n: f64) -> String {
    if n > 0.0 {
        format!(
            "{} lost where you fell. This character's trading is frozen, so nothing is left for anyone to take.",
            plural(n, "# thing you carried was", "# things you carried were")
        )
    } else {
        String::new()
    }
}
/// `WILD_TEXT.deathLettersTenth`.
pub fn death_letters_tenth(gold: f64) -> String {
    if gold > 0.0 {
        format!("A tenth of your letters of credit, {} gold, lies where you fell.", en_us(gold))
    } else {
        String::new()
    }
}
/// `WILD_TEXT.deathLetters`.
pub fn death_letters(n: f64, gold: f64) -> String {
    if n > 0.0 {
        format!("{} of credit worth {} gold left your wallet.", plural(n, "A letter", "# letters"), en_us(gold))
    } else {
        String::new()
    }
}
/// `WILD_TEXT.deathClaim`.
pub fn death_claim(name: Option<&str>, item: Option<&str>) -> String {
    format!(
        "{} took your {}.",
        named(name).unwrap_or("Another player"),
        item.filter(|s| !s.is_empty()).unwrap_or("gear")
    )
}
/// `WILD_TEXT.deathHeld`.
pub fn death_held(name: Option<&str>, item: Option<&str>) -> String {
    let item = or_gear(item);
    match named(name) {
        Some(n) => format!("{n} claimed your {item}. It is held until they collect it, and comes back to you if they do not."),
        None => format!(
            "Another player claimed your {item}. It is held until they collect it, and comes back to you if they do not."
        ),
    }
}
/// `WILD_TEXT.heldNote`.
pub fn held_note(name: Option<&str>, item: Option<&str>, min: f64) -> String {
    let item = or_gear(item);
    let mins = plural(min, "# minute", "# minutes");
    match named(name) {
        Some(n) => {
            format!("Your {item} is held for {n}. If they do not collect it within {mins}, it comes back to you.")
        }
        None => format!(
            "Your {item} is held for your killer. If they do not collect it within {mins}, it comes back to you."
        ),
    }
}
/// `WILD_TEXT.heldBack`.
pub fn held_back(item: Option<&str>) -> String {
    format!("Your {} has come back to you. It was never collected.", or_gear(item))
}
/// `WILD_TEXT.heldTaken`.
pub fn held_taken(name: Option<&str>, item: Option<&str>) -> String {
    match named(name) {
        Some(n) => format!("{n} collected your {}.", or_gear(item)),
        None => format!("Your killer collected your {}.", or_gear(item)),
    }
}
/// `WILD_TEXT.collected`.
pub fn collected(item: &str) -> String {
    format!("You take {item}.")
}
/// `WILD_TEXT.collectLate`.
pub fn collect_late() -> String {
    "That piece was no longer held for you.".into()
}
/// `WILD_TEXT.policyGold`.
pub fn policy_gold(n: f64) -> String {
    format!("All their gear was insured. You take {} gold from one policy.", en_us(n))
}
/// `WILD_TEXT.policyLetter`.
pub fn policy_letter(n: f64) -> String {
    format!("All their gear was insured. The coin was too heavy, so you take a letter of credit for {} gold.", en_us(n))
}
/// `WILD_TEXT.lastGold`.
pub fn last_gold(n: f64) -> String {
    format!("They had no gear to take and no insurance. You take {} gold, a tenth of their wealth.", en_us(n))
}
/// `WILD_TEXT.lastLetter`.
pub fn last_letter(n: f64) -> String {
    format!(
        "They had no gear to take and no insurance. The coin was too heavy, so you take a letter of credit for {} gold.",
        en_us(n)
    )
}
/// `WILD_TEXT.deathLast`.
pub fn death_last(name: Option<&str>, gold: f64) -> String {
    if !(gold > 0.0) {
        return String::new();
    }
    let g = en_us(gold);
    match named(name) {
        Some(n) => format!(
            "{n} took {g} gold, a tenth of your coin and letters of credit. You had no gear to take and no insurance."
        ),
        None => format!(
            "Your killer took {g} gold, a tenth of your coin and letters of credit. You had no gear to take and no insurance."
        ),
    }
}
/// `WILD_TEXT.deathHold`.
pub fn death_hold() -> String {
    format!("In {WILD_NAME} the dead rise after 10 seconds.")
}
/// `WILD_TEXT.remainsName`.
pub fn remains_name(name: Option<&str>) -> String {
    match named(name) {
        Some(n) => format!("{n}'s remains"),
        None => "Remains".into(),
    }
}
/// `WILD_TEXT.mine`.
pub const MINE: &str = "Your remains";
/// `WILD_TEXT.taken`.
pub const TAKEN: &str = "Someone took that first.";
/// `WILD_TEXT.gone`.
pub const GONE: &str = "The body gives nothing up.";
/// `WILD_TEXT.picked`.
pub fn picked(name: Option<&str>, item: &str) -> String {
    format!("You take {item} from {}.", named(name).unwrap_or("the body"))
}
/// `WILD_TEXT.chosen`.
pub fn chosen(name: Option<&str>, item: &str) -> String {
    format!("You choose {item} from {}. It comes to you from their remains.", named(name).unwrap_or("the body"))
}
/// `WILD_TEXT.lostPiece`.
pub fn lost_piece(name: Option<&str>, item: &str) -> String {
    format!("{} took your {item}.", named(name).unwrap_or("Your killer"))
}
/// `WILD_TEXT.dropLate`.
pub fn drop_late() -> String {
    format!("What your killer took when you died in {WILD_NAME} has left your pack.")
}
/// `WILD_TEXT.burntLate`.
pub fn burnt_late() -> String {
    "What you dropped when you died in Cyrodiil has left your pack. This character's trading is frozen, so it was lost."
        .into()
}
/// `WILD_TEXT.noFight`.
pub const NO_FIGHT: &str = "You cannot attack a member of your party.";
/// `WILD_TEXT.truce`.
pub fn truce() -> String {
    format!(
        "No longer in your party. In {WILD_NAME} you and they cannot fight for ten minutes. Then you are strangers."
    )
}
/// `WILD_TEXT.walkInto`.
pub fn walk_into() -> String {
    format!(
        "It leads into {WILD_NAME}, an open PvP zone. Other players may kill you there and take a worn piece or gold."
    )
}
/// `WILD_TEXT.unstuckOut`.
pub fn unstuck_out() -> String {
    "/unstuck does not work outdoors in Cyrodiil.".into()
}
/// `WILD_TEXT.revenantOne`.
pub fn revenant_one() -> String {
    "Only one revenant may walk at your side in Cyrodiil.".into()
}
/// `WILD_TEXT.stranger`.
pub const STRANGER: &str = "Stranger";
/// `WILD_TEXT.strangerNear`.
pub fn stranger_near(m: f64) -> String {
    format!("A stranger is near - {} m.", num_str(dfo_motor::jsmath::max(10.0, round(m / 10.0) * 10.0)))
}
/// `WILD_TEXT.travelIn`.
pub fn travel_in() -> String {
    format!("No fast travel into {WILD_NAME}. Cross its edge on foot or on horseback (the Overworld map).")
}
/// `WILD_TEXT.travelOut`.
pub fn travel_out() -> String {
    format!("No fast travel out of {WILD_NAME}. Walk or ride out (the Overworld map).")
}
/// `WILD_TEXT.travelWait`.
pub fn travel_wait(min: f64) -> String {
    format!(
        "The carriages of {WILD_NAME} run every ten minutes. The next leaves in {} minute{}.",
        num_str(min),
        if min == 1.0 { "" } else { "s" }
    )
}
/// `WILD_TEXT.travelPoor`.
pub fn travel_poor(fee: f64) -> String {
    format!("A journey inside {WILD_NAME} costs {} gold here.", en_us(fee))
}
/// `WILD_TEXT.travelPaid`.
pub fn travel_paid(fee: f64) -> String {
    format!("You pay {} gold for the Imperial road.", en_us(fee))
}
/// `WILD_TEXT.insureAct`.
pub fn insure_act(gold: f64) -> String {
    format!("Insure ({} gold)", en_us(gold))
}
/// `WILD_TEXT.insuredLine`.
pub fn insured_line() -> String {
    "Insured. A player's kill in an open PvP zone will not take it, unless you are a villain. The policy is spent when it saves this piece.".into()
}
/// `WILD_TEXT.insuredSoon`.
pub fn insured_soon(min: f64) -> String {
    format!("Insured. The policy takes effect in {}.", plural(min, "# minute", "# minutes"))
}
/// `WILD_TEXT.insureDone`.
pub fn insure_done(gold: f64) -> String {
    format!("Insured for {} gold. The policy takes effect in two minutes.", en_us(gold))
}
/// `WILD_TEXT.insureInZone`.
pub fn insure_in_zone() -> String {
    "No one writes insurance inside an open PvP zone. Insure your gear before you go in.".into()
}
/// `WILD_TEXT.insureOffline`.
pub fn insure_offline() -> String {
    "Insurance is written online, for a realm character.".into()
}
/// `WILD_TEXT.deathInsured`.
pub fn death_insured(n: f64) -> String {
    if n > 0.0 {
        format!(
            "Insurance kept {} of your gear. Each policy that saved a piece is spent.",
            plural(n, "# piece", "# pieces")
        )
    } else {
        String::new()
    }
}
/// `WILD_TEXT.deathShield`.
pub fn death_shield() -> String {
    "The same player killed you less than half an hour ago, so nothing was taken.".into()
}
/// `WILD_TEXT.graceOn`.
pub fn grace_on(s: f64) -> String {
    format!("Safe passage: no player can harm you for {}, or until you attack one.", plural(s, "# second", "# seconds"))
}
/// `WILD_TEXT.graceOff`.
pub fn grace_off() -> String {
    "Your safe passage has ended. Other players can attack you.".into()
}
/// `WILD_TEXT.storeLocked` (`src/systems/wild/wildStoreLock.js` `storeLockedText`).
pub fn store_locked(s: f64) -> String {
    format!(
        "You cannot store anything for {} after fighting another player.",
        plural(s, "# more second", "# more seconds")
    )
}
/// `WILD_TEXT.graceKept`.
pub fn grace_kept(s: f64) -> String {
    format!("That player is under safe passage for {}.", plural(s, "# more second", "# more seconds"))
}
/// `WILD_TEXT.ring`.
pub fn ring(r: f64) -> String {
    format!("{}: {}.", wild_ring_name(r), wild_ring_bonus(r))
}
/// `WILD_TEXT.ringCross`.
pub fn ring_cross(r: f64, deeper: bool) -> String {
    format!("{} - {}: {}.", if deeper { "Deeper" } else { "Back out" }, wild_ring_name(r), wild_ring_bonus(r))
}

// ── the open sea ────────────────────────────────────────────────────────────────────────────────────────────────────

const BAND_NAMES: [&str; 4] = ["The Shallows", "The Reaches", "The Deep Aether", "The Abyss"];

/// `src/systems/wild/etherWild.js` `etherRingName`.
pub fn ether_ring_name(ring: f64) -> String {
    let r = super::js::to_int32(ring);
    let r = if r == 0 { WILD_RINGS as i32 } else { r };
    BAND_NAMES[(r.clamp(1, WILD_RINGS as i32) - 1) as usize].into()
}
/// `src/systems/wild/etherWild.js` `etherRingBonus`.
pub fn ether_ring_bonus(ring: f64) -> String {
    format!("+{}% loot", num_str(round((wild_ring_loot(ring) - 1.0) * 100.0)))
}

const WAYS: [&str; 16] = [
    "north",
    "north-north-east",
    "north-east",
    "east-north-east",
    "east",
    "east-south-east",
    "south-east",
    "south-south-east",
    "south",
    "south-south-west",
    "south-west",
    "west-south-west",
    "west",
    "west-north-west",
    "north-west",
    "north-north-west",
];
/// `src/systems/wild/etherWild.js` `etherWayWord`: a compass point's word, the point itself when unknown.
pub fn ether_way_word(point: Option<&str>) -> String {
    match point {
        None | Some("") => String::new(),
        Some(p) => WAYS.iter().find(|w| **w == p).map_or(p, |w| w).into(),
    }
}

/// `src/systems/wild/etherWild.js` `ETHER_WILD_TEXT`, by its key.
pub fn ether_text(key: &str) -> Option<String> {
    Some(match key {
        "enter" => format!("You sail out of Veilhaven's peace onto the open {ETHER_WORD} Ocean, an open PvP zone. Foes here are four times as strong. If another player kills you, they may take one uninsured worn piece, or gold."),
        "leave" => "You are in Veilhaven's peace. No player may attack you here.".into(),
        "chipTip" => format!("The {ETHER_WORD} Ocean past Veilhaven's peace: other players may attack you. Foes are four times as strong and drop up to twice the loot (25% more in the Shallows, twice in the Abyss). A player's kill may cost uninsured gear or gold."),
        "deathHold" => "Past the Veil the dead rise after 10 seconds.".into(),
        "teleport" => format!("You cannot teleport into, out of or about the open {ETHER_WORD} Ocean. Sail."),
        "walkInto" => format!("It leads onto the open {ETHER_WORD} Ocean past Veilhaven's peace, an open PvP zone. Other players may kill you there and take a worn piece or gold."),
        "quiet" => format!("You are out of the open {ETHER_WORD} Ocean's PvP zone. No player may attack you here."),
        "truce" => format!("No longer in your party. On the open {ETHER_WORD} Ocean you and they cannot fight for ten minutes. Then you are strangers."),
        "dropLate" => "What your killer took when you died at sea has left your pack.".into(),
        "burntLate" => "What you dropped when you died at sea has left your pack. This character's trading is frozen, so it was lost.".into(),
        "unstuckOut" => format!("/unstuck does not work outdoors on the open {ETHER_WORD} Ocean."),
        "revenantOne" => format!("Only one revenant may walk at your side on the open {ETHER_WORD} Ocean."),
        _ => return None,
    })
}
/// `ETHER_WILD_TEXT.ring`.
pub fn ether_ring(r: f64) -> String {
    format!("{}: {}.", ether_ring_name(r), ether_ring_bonus(r))
}
/// `ETHER_WILD_TEXT.ringCross`.
pub fn ether_ring_cross(r: f64, deeper: bool) -> String {
    if deeper {
        format!("Deeper - {}: {}.", ether_ring_name(r), ether_ring_bonus(r))
    } else {
        format!("Back toward the Veil - {}: {}.", ether_ring_name(r), ether_ring_bonus(r))
    }
}

/// `WILD_TEXT`'s plain lines, by key (the keys `zoneWord` may fall back to).
pub fn wild_text(key: &str) -> Option<String> {
    Some(match key {
        "enter" => enter(),
        "leave" => leave(),
        "chip" => CHIP.into(),
        "chipTip" => chip_tip(),
        "mapKey" => MAP_KEY.into(),
        "deathHold" => death_hold(),
        "mine" => MINE.into(),
        "taken" => TAKEN.into(),
        "gone" => GONE.into(),
        "dropLate" => drop_late(),
        "noFight" => NO_FIGHT.into(),
        "truce" => truce(),
        "walkInto" => walk_into(),
        "unstuckOut" => unstuck_out(),
        "revenantOne" => revenant_one(),
        "stranger" => STRANGER.into(),
        "travelIn" => travel_in(),
        "travelOut" => travel_out(),
        _ => return None,
    })
}

const ETHER_WORDS: [&str; 10] =
    ["enter", "leave", "chipTip", "deathHold", "walkInto", "quiet", "truce", "dropLate", "unstuckOut", "revenantOne"];

/// `src/systems/wild/wildZone.js` `zoneWord`: a kind of zone's own line for `key`, else `WILD_TEXT`'s.
pub fn zone_word(key: &str, kind: Option<&str>) -> Option<String> {
    if kind == Some(ETHER_KIND) && ETHER_WORDS.contains(&key) {
        if let Some(s) = ether_text(key) {
            return Some(s);
        }
    }
    wild_text(key)
}
/// `src/systems/wild/wildZone.js` `zoneName`.
pub fn zone_name(kind: Option<&str>) -> &'static str {
    if kind == Some(ETHER_KIND) {
        ETHER_SEA_NAME
    } else {
        WILD_NAME
    }
}
/// `src/systems/wild/wildZone.js` `zoneRingName`.
pub fn zone_ring_name(ring: f64, kind: Option<&str>) -> String {
    if kind == Some(ETHER_KIND) {
        ether_ring_name(ring)
    } else {
        wild_ring_name(ring).into()
    }
}
/// `zoneWord('burntLate', kind)()`: the held record's late drop, in the words of the ground it fell on.
pub fn zone_burnt_late(kind: Option<&str>) -> String {
    if kind == Some(ETHER_KIND) {
        ether_text("burntLate").unwrap_or_default()
    } else {
        burnt_late()
    }
}
/// The default kind's name (`WILD_KIND`), for a reader holding the two side by side.
pub const DEFAULT_KIND: &str = WILD_KIND;

// ── the safe streets ────────────────────────────────────────────────────────────────────────────────────────────────

/// `src/systems/wild/zoneSafe.js` `ZONE_SAFE_TEXT`, by key.
pub fn zone_safe_text(key: &str) -> Option<&'static str> {
    Some(match key {
        "chip" => "Safe zone",
        "enter" => "You are in the streets of a city, town or village: a safe zone. Other players cannot attack you here. You can attack a villain.",
        "leave" => "You leave the safe streets. Other players may attack you again.",
        "bank" => "In the open zone, banks serve only cities, towns and villages.",
        "rule" => "Cities, towns and villages are safe zones: no player can attack another in their streets. A villain is never safe, and you can attack one from the streets.",
        _ => return None,
    })
}
