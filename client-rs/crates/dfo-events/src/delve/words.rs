//! A delve's words, ported from `src/systems/delve/delveWords.js`: the near line of each kind, each kind's running
//! lines, the carried piece, the pieces' plaques, the vault's and the room's words, and how long a line stands. With
//! the vault's gold a level (`src/systems/delve/delveVault.js`); the vault's piece is the loot ladder's.

use crate::js::num_str;

/// Gold a level of the opener's in a vault, before the roll's variation.
pub const DELVE_VAULT_GOLD_PER_LEVEL: f64 = 40.0;

/// How long a mid-screen line stands (s), and the slower near line and end.
pub const DELVE_SAY_S: f64 = 3.0;
pub const DELVE_SAY_LONG_S: f64 = 5.0;

/// The line said as the player first comes near a site of `kind` (`k` plates or sources, `look` the sources').
pub fn delve_near(kind: &str, k: f64, look: &str) -> String {
    let n = num_str(k);
    match kind {
        "hold" => "An old ward is cut into this floor. Step inside it to wake it.".into(),
        "litany" => format!("{n} plates are set in a ring in this floor. Step inside the ring to wake them."),
        "springs" => match look {
            "tomb" => format!("{n} cracked tombs stand round this floor. Step inside the circle to wake them."),
            "pool" => format!("{n} dark pools ring this floor. Step inside the circle to wake them."),
            _ => format!("{n} broken altars stand round this floor. Step inside the circle to wake them."),
        },
        "vigil" => "A relic stands at the heart of this floor. Step inside the circle to wake it.".into(),
        "brazier" => {
            "A flame burns at the heart of this floor, with cold braziers round it. Step inside to wake the rite."
                .into()
        }
        "weighing" => {
            "Three plates are set in this floor, and stone weights lie by them. Step inside the circle to wake them."
                .into()
        }
        "seals" => "Old seals are cut into this floor. Step inside the circle to raise them.".into(),
        _ => String::new(),
    }
}

/// A running line: its table (`hold`, `litany`, `springs`, `vigil`, `brazier`, `weighing`, `seals`, `carry`,
/// `piece`, `vault`, `room`) and key, with `n` (and `w` for the Hold's wave) where the line counts.
pub fn delve_line(table: &str, key: &str, n: f64, w: f64) -> String {
    let n_ = num_str(n);
    let s: &str = match (table, key) {
        ("hold", "gather") => "The ward wakes. Hold the circle.",
        ("hold", "wave") => return format!("Wave {} of {n_}", num_str(w)),
        ("hold", "breath") => "The ward is quiet. Make ready.",
        ("hold", "captain") => "Their captain comes.",
        ("hold", "away") => "Go back into the circle. The ward fails when nobody holds it.",
        ("hold", "failed") => "Nobody held the ward. It goes dark and its foes crumble.",
        ("hold", "outlasted") => "The captain outlasted the ward. It goes dark and its foes crumble.",
        ("hold", "won") => "The ward holds. The vault is open.",
        ("litany", "show") => "Watch the plates.",
        ("litany", "work") => "Step on the plates in the same order.",
        ("litany", "wrong") => "Wrong plate. Watch again.",
        ("litany", "wake") => "The wrong plate wakes the guardians.",
        ("litany", "won") => "All the plates are lit. The vault is open.",
        ("springs", "spring") => "Foes pour from the sources. Break every source.",
        ("springs", "broke") => return format!("A source breaks. {n_} left."),
        ("springs", "outlasted") => "The sources outlasted the ward. It goes dark and its foes crumble.",
        ("springs", "won") => "The sources are broken. The vault is open.",
        ("vigil", "gather") => "The relic wakes. Keep its light.",
        ("vigil", "breath") => "The relic's light steadies. Make ready.",
        ("vigil", "low") => "The relic's light is failing.",
        ("vigil", "dark") => "The relic's light goes out. It wakes again in a minute.",
        ("vigil", "failed") => "Nobody kept the relic. It goes dark and its foes crumble.",
        ("vigil", "won") => "The relic's light holds. The vault is open.",
        ("brazier", "gather") => "The rite wakes.",
        ("brazier", "work") => return format!("Carry the flame from the heart to the {n_} braziers."),
        ("brazier", "take") => "You carry the flame. Your hands are full.",
        ("brazier", "light") => return format!("A brazier is lit. {n_} left."),
        ("brazier", "drop") => "The flame falls. Take it up again.",
        ("brazier", "gutter") => "The flame goes out. Take another from the heart.",
        ("brazier", "won") => "Every brazier is lit. The vault is open.",
        ("weighing", "work") => "Hold all three plates at once. Stand on a plate, or set a weight on it.",
        ("weighing", "take") => "You carry a stone weight. Your hands are full.",
        ("weighing", "held") => "All three plates are held. Keep them held.",
        ("weighing", "unheld") => "A plate is let go.",
        ("weighing", "won") => "The plates are held. The vault is open.",
        ("seals", "gather") => "The seals rise.",
        ("seals", "seals") => return format!("Break the {n_} seals before they sink."),
        ("seals", "broke") => return format!("A seal breaks. {n_} left."),
        ("seals", "sink") => "The seals sink. They rise again soon.",
        ("seals", "won") => "Every seal is broken. The vault is open.",
        ("carry", "letGo") => "You let it go.",
        ("piece", "source") => "Wellspring",
        ("piece", "seal") => "Seal",
        ("piece", "weight") => "Stone Weight",
        ("vault", "sealed") => "Sealed Vault",
        ("vault", "sealedHold") => "Hold the ward to open it",
        ("vault", "sealedLitany") => "Light the plates to open it",
        ("vault", "sealedSprings") => "Break the sources to open it",
        ("vault", "sealedVigil") => "Keep the relic lit to open it",
        ("vault", "sealedBrazier") => "Light the braziers to open it",
        ("vault", "sealedWeighing") => "Hold the plates to open it",
        ("vault", "sealedSeals") => "Break the seals to open it",
        ("vault", "open") => "Vault",
        ("vault", "locked") => "The vault is sealed.",
        ("vault", "notYours") => "Only those who won this vault may open it.",
        ("room", "others") => "Another party holds this encounter.",
        ("room", "held") => "You hold another encounter here. Finish it or leave it first.",
        _ => "",
    };
    s.into()
}
