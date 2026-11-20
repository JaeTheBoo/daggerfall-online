//! His host on the court (src/scenes/gate/gateHost.js), the part drawn and said apart from his own look: the lines a
//! wave says as it rises, its fights' words, and the numbers the shapes and lights are drawn with. The shapes on the
//! floor (hostShapes) and the bodies' acts read src/world/gate/gateBoss.js's place, looks and colours, which no crate
//! holds yet; the blows' verdicts are dfo-events::gate's.

/// A word heard later than this is neither said nor sounded (ms).
pub const HOST_LATE_MS: f64 = 2000.0;
/// The most shapes drawn a frame; a Sapper's path's and a tether's width and strength.
pub const HOST_SHAPES_MAX: usize = 8;
pub const HOST_PATH_HALF_W: f64 = 0.35;
pub const HOST_PATH_ALPHA: f64 = 0.22;
pub const HOST_TETHER_ALPHA: f64 = 0.4;
/// A Ward-Bearer's glow: its reach and height.
pub const HOST_LIGHT_RANGE: f64 = 6.0;
pub const HOST_LIGHT_Y: f64 = 1.5;
/// A hurt is heard no closer together than this, a body (ms).
pub const HOST_HURT_GAP_MS: f64 = 500.0;
/// The clock a path and a tether seethe by (ms; a whole number of throbs).
pub const HOST_LANE_CLOCK_MS: f64 = 60_000.0;

/// The host's kinds (src/net/gate/gateBrain.js HOST).
pub mod kind {
    pub const HARRIER: i64 = 0;
    pub const SAPPER: i64 = 1;
    pub const BEARER: i64 = 2;
    pub const BRUTE: i64 = 3;
    pub const CASTER: i64 = 4;
    pub const MARKYNAZ: i64 = 5;
    pub const TITHE: i64 = 6;
    pub const GAOLER: i64 = 7;
}

fn an(name: &str) -> String {
    let vowel = name.chars().next().is_some_and(|c| "AEIOUaeiou".contains(c));
    format!("{} {name}", if vowel { "An" } else { "A" })
}

/// COURT_HOST_TEXT.
pub mod text {
    pub fn harriers(plural: &str) -> String {
        format!("{plural} rise from the fire!")
    }
    pub fn sappers(plural: &str) -> String {
        format!("Stop the {plural} before they reach him!")
    }
    pub const BEARERS: &str = "Ward-Bearers hold his ward. Break them!";
    pub fn drunk(boss: &str, name: &str) -> String {
        format!("{} reaches {boss} and heals him.", super::an(name))
    }
    pub fn felled(who: &str, left: i64) -> String {
        if left > 0 {
            let who = if who.is_empty() { "A challenger" } else { who };
            format!("{who} cuts down a Ward-Bearer. {left} {}.", if left == 1 { "stands" } else { "stand" })
        } else {
            "The last Ward-Bearer falls. His ward is failing!".into()
        }
    }
    pub const CRUMBLED: &str = "The Ward-Bearers crumble. His ward is failing!";
    pub const TITHE: &str = "A Tithe-Imp bolts from the fire with its tithe. Catch it!";
    pub fn tithe_caught(who: &str) -> String {
        let who = if who.is_empty() { "A challenger" } else { who };
        format!("{who} catches the Tithe-Imp! Its tithe goes to all who struck it.")
    }
    pub const TITHE_ESCAPED: &str = "The Tithe-Imp escapes into the fire.";
}

/// waveLine: the line a wave of kind `k` says as it rises; none for the Vanguard's own stages (`vanguard_stage` the
/// court's `vg[0]`, under 2 while its stages speak) and none for kinds that rise unannounced.
pub fn wave_line(vanguard_stage: Option<f64>, k: i64, plural: &str) -> Option<String> {
    if vanguard_stage.is_some_and(|v| v < 2.0) {
        return None;
    }
    match k {
        kind::HARRIER => Some(text::harriers(plural)),
        kind::SAPPER => Some(text::sappers(plural)),
        kind::BEARER => Some(text::BEARERS.into()),
        kind::TITHE => Some(text::TITHE.into()),
        _ => None,
    }
}

/// A host body's look: its mobile, names, hover height, whether drawn winged, its scale.
#[derive(Clone, Debug, PartialEq)]
pub struct HostLook {
    pub mobile: u16,
    pub name: &'static str,
    pub plural: &'static str,
    pub hover: f64,
    pub winged: bool,
    pub scale: f64,
}
/// The Tithe-Imp's scale over an Imp's and its gold; how high an Imp hovers.
pub const TITHE_SCALE: f64 = 1.3;
pub const TITHE_GOLD: [f64; 3] = [1.0, 0.8, 0.3];
pub const HOST_HOVER_M: f64 = 0.9;

/// HOST_LOOKS: the mobile of kind `k` under aspect `aspect` (the Burning's for one not known).
fn host_mobile(k: i64, aspect: &str) -> u16 {
    let row: [u16; 4] = match k {
        kind::SAPPER => [35, 38, 36, 37],
        kind::BEARER | kind::GAOLER => [26, 25, 29, 27],
        kind::BRUTE => [27, 27, 27, 27],
        kind::CASTER => [26, 25, 29, 32],
        kind::MARKYNAZ => [31, 31, 31, 31],
        _ => [1, 1, 1, 1],
    };
    match aspect {
        "rime" => row[1],
        "storm" => row[2],
        "venom" => row[3],
        _ => row[0],
    }
}
/// HOST_NAMES: a mobile's name and plural.
fn host_names(mobile: u16) -> (&'static str, &'static str) {
    match mobile {
        1 => ("Imp", "Imps"),
        35 => ("Fire Atronach", "Fire Atronachs"),
        38 => ("Ice Atronach", "Ice Atronachs"),
        36 => ("Iron Atronach", "Iron Atronachs"),
        37 => ("Flesh Atronach", "Flesh Atronachs"),
        26 => ("Fire Daedra", "Fire Daedra"),
        25 => ("Frost Daedra", "Frost Daedra"),
        29 => ("Daedra Seducer", "Daedra Seducers"),
        27 => ("Daedroth", "Daedroths"),
        32 => ("Lich", "Liches"),
        31 => ("Markynaz", "Markynazes"),
        _ => ("Daedra", "Daedra"),
    }
}
/// hostLookOf: a host body's look for kind `k` (an unknown kind a Harrier's) under `aspect`.
pub fn host_look_of(k: i64, aspect: &str) -> HostLook {
    let k = if (kind::HARRIER..=kind::GAOLER).contains(&k) { k } else { kind::HARRIER };
    let mobile = host_mobile(k, aspect);
    let winged = mobile == 29;
    if k == kind::GAOLER {
        return HostLook { mobile, name: "Gaoler", plural: "Gaolers", hover: 0.0, winged, scale: 1.0 };
    }
    let (name, plural) = host_names(mobile);
    let tithe = k == kind::TITHE;
    let flying =
        dfo_mobiles::basics::basics(mobile).is_some_and(|b| b.behaviour == dfo_mobiles::basics::Behaviour::Flying);
    HostLook {
        mobile,
        name: if tithe { "Tithe-Imp" } else { name },
        plural: if tithe { "Tithe-Imps" } else { plural },
        hover: if flying { HOST_HOVER_M } else { 0.0 },
        winged,
        scale: if tithe { TITHE_SCALE } else { 1.0 },
    }
}
/// BOSS_LOOKS: his mobile and scale (every boss wears Ruhn's look today).
pub const BOSS_MOBILE: u16 = 31;
pub const BOSS_SCALE: f64 = 3.0;
/// flameLookOf: his Flame's mobile under `aspect` (his own scale).
pub fn flame_mobile(aspect: &str) -> u16 {
    match aspect {
        "rime" => 38,
        "storm" => 36,
        "venom" => 37,
        _ => 35,
    }
}
