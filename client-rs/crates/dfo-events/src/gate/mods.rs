//! The Warden's marks and a night's portents: `src/net/gate/gateMods.js`. English text: the JS reads each portent and
//! captive name through `src/systems/textManager.js t(key, fallback)`, and the fallback is what this holds.

/// The most challengers a Soul-Hungry Warden feeds on in one fight.
pub const GATE_FEEDS_MAX: f64 = 5.0;

/// One aspect: the element his elemental blows carry, his epithet, what those blows are called under it, and the
/// court's words of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GateAspect {
    pub id: &'static str,
    pub name: &'static str,
    pub epithet: &'static str,
    pub el: &'static str,
    pub ground: &'static str,
    /// `[hellfire, nova, meteor, spokes]` as this aspect names them.
    pub names: [(&'static str, &'static str); 4],
    pub omen: &'static str,
    pub stuff: &'static str,
}

impl GateAspect {
    /// The aspect's own name for an attack key, if it renames that one.
    pub fn name_of(&self, key: &str) -> Option<&'static str> {
        self.names.iter().find(|(k, _)| *k == key).map(|(_, n)| *n)
    }
}

/// `GATE_ASPECTS`.
pub const GATE_ASPECTS: [GateAspect; 4] = [
    GateAspect {
        id: "burning",
        name: "Burning",
        epithet: "the Burning",
        el: "fire",
        ground: "Burning ground",
        names: [
            ("hellfire", "Hellfire"),
            ("nova", "Flame Nova"),
            ("meteor", "Meteor of Oblivion"),
            ("spokes", "Spokes of Dagon"),
        ],
        omen: "Dagon's fire burns in him.",
        stuff: "fire",
    },
    GateAspect {
        id: "rime",
        name: "Rime-Wrought",
        epithet: "the Rime-Wrought",
        el: "frost",
        ground: "Rime",
        names: [
            ("hellfire", "Rimefall"),
            ("nova", "Frost Nova"),
            ("meteor", "Hailstone of Oblivion"),
            ("spokes", "Spokes of Rime"),
        ],
        omen: "His fire burns cold.",
        stuff: "rime",
    },
    GateAspect {
        id: "storm",
        name: "Storm-Crowned",
        epithet: "the Storm-Crowned",
        el: "shock",
        ground: "Storm-scorched ground",
        names: [
            ("hellfire", "Stormfall"),
            ("nova", "Thunder Nova"),
            ("meteor", "Thunderbolt of Oblivion"),
            ("spokes", "Spokes of Storm"),
        ],
        omen: "Lightning crowns him.",
        stuff: "lightning",
    },
    GateAspect {
        id: "venom",
        name: "Venom-Blooded",
        epithet: "the Venom-Blooded",
        el: "poison",
        ground: "Venom",
        names: [
            ("hellfire", "Venomfall"),
            ("nova", "Venom Nova"),
            ("meteor", "Plague Star of Oblivion"),
            ("spokes", "Spokes of Venom"),
        ],
        omen: "Venom runs in his veins.",
        stuff: "venom",
    },
];

/// One trial: its name, its line, and the numbers its law reads (`None` where the JS row has no such field).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GateTrial {
    pub id: &'static str,
    pub name: &'static str,
    pub text: &'static str,
    pub size: Option<f64>,
    pub hp: Option<f64>,
    pub slam_r: Option<f64>,
    pub shield_ms: Option<f64>,
    pub hit: Option<f64>,
    pub dmg: Option<f64>,
    pub ground_ms: Option<f64>,
    pub threat_pick: Option<f64>,
    pub threat_decay: Option<f64>,
    pub heal: Option<f64>,
    pub feeds: Option<f64>,
    pub legion: bool,
}

const T0: GateTrial = GateTrial {
    id: "",
    name: "",
    text: "",
    size: None,
    hp: None,
    slam_r: None,
    shield_ms: None,
    hit: None,
    dmg: None,
    ground_ms: None,
    threat_pick: None,
    threat_decay: None,
    heal: None,
    feeds: None,
    legion: false,
};

/// `GATE_TRIALS`, in the table's order.
pub const GATE_TRIALS: [GateTrial; 9] = [
    GateTrial {
        id: "colossal",
        name: "Colossal",
        text: "Larger and tougher, with a wider Ground Slam",
        size: Some(1.25),
        hp: Some(1.25),
        slam_r: Some(8.5),
        ..T0
    },
    GateTrial {
        id: "unyielding",
        name: "Unyielding",
        text: "His ward lasts twice as long, and blows on him deal 15% less",
        shield_ms: Some(6000.0),
        hit: Some(0.85),
        ..T0
    },
    GateTrial {
        id: "vengeful",
        name: "Vengeful",
        text: "His blows and his ground deal 25% more",
        dmg: Some(1.25),
        ..T0
    },
    GateTrial {
        id: "scarring",
        name: "Scarring",
        text: "Ground Slam and Crushing Leap scar the floor, and his ground lasts 50% longer",
        ground_ms: Some(1.5),
        ..T0
    },
    GateTrial {
        id: "grudge",
        name: "Grudge-Bearer",
        text: "He hunts whoever hurts him most",
        threat_pick: Some(0.85),
        threat_decay: Some(0.0),
        ..T0
    },
    GateTrial {
        id: "soulhungry",
        name: "Soul-Hungry",
        text: "Each challenger who falls heals him 3%",
        heal: Some(0.03),
        feeds: Some(GATE_FEEDS_MAX),
        ..T0
    },
    GateTrial {
        id: "favoured",
        name: "Dagon's Favoured",
        text: "Hellfire and meteors from the first phase, the Spokes from the second",
        ..T0
    },
    GateTrial { id: "echoing", name: "Echoing", text: "Every meteor falls twice", ..T0 },
    GateTrial {
        id: "legion",
        name: "Legion-Lord",
        text: "His Imps, Atronachs and Ward-Bearers fight beside him",
        legion: true,
        ..T0
    },
];
/// How many trials a gate's Warden bears.
pub const GATE_TRIALS_A_DAY: usize = 2;

/// `gateAspectOf`.
pub fn gate_aspect_of(id: &str) -> Option<&'static GateAspect> {
    GATE_ASPECTS.iter().find(|a| a.id == id)
}
/// `gateTrialOf`.
pub fn gate_trial_of(id: &str) -> Option<&'static GateTrial> {
    GATE_TRIALS.iter().find(|t| t.id == id)
}
fn trial_index(id: &str) -> Option<usize> {
    GATE_TRIALS.iter().position(|t| t.id == id)
}

/// A fight's marks, read: the aspect and the trials.
#[derive(Debug, Clone, PartialEq)]
pub struct ReadMods {
    pub aspect: &'static GateAspect,
    pub trials: Vec<&'static GateTrial>,
}

/// `readGateMods`: unknown words dropped, no aspect reads as Burning, a trial named twice counts once. `md` is the
/// marks' strings (`None` for anything that is not an array; non-strings in it are dropped by the caller).
pub fn read_gate_mods(md: Option<&[&str]>) -> ReadMods {
    let ids = md.unwrap_or(&[]);
    let aspect = ids.iter().find_map(|id| gate_aspect_of(id)).unwrap_or(&GATE_ASPECTS[0]);
    let mut trials: Vec<&'static GateTrial> = Vec::new();
    for id in ids {
        if let Some(t) = gate_trial_of(id) {
            if !trials.iter().any(|x| x.id == t.id) {
                trials.push(t);
            }
        }
    }
    ReadMods { aspect, trials }
}

/// The answer of a wire validator: null (none said), a refusal (`undefined` in the JS), or the value.
#[derive(Debug, Clone, PartialEq)]
pub enum Valid<T> {
    Null,
    Refused,
    Ok(T),
}

/// One mark as the wire may carry it: a string, or something else (refused).
pub enum Word<'a> {
    Str(&'a str),
    Other,
}

/// `validGateMods`: at most one aspect and GATE_TRIALS_A_DAY + 1 words, each a known one. `md` `None` is null; `Some`
/// with `None` inside is a value that is not an array.
pub fn valid_gate_mods(md: Option<Option<&[Word]>>) -> Valid<Vec<String>> {
    let Some(md) = md else { return Valid::Null };
    let Some(md) = md else { return Valid::Refused };
    if md.len() > GATE_TRIALS_A_DAY + 1 {
        return Valid::Refused;
    }
    let mut out = Vec::new();
    for w in md {
        match w {
            Word::Str(s) if gate_aspect_of(s).is_some() || gate_trial_of(s).is_some() => out.push((*s).to_string()),
            _ => return Valid::Refused,
        }
    }
    if out.iter().filter(|s| gate_aspect_of(s).is_some()).count() > 1 {
        return Valid::Refused;
    }
    Valid::Ok(out)
}

/// `gateModsWords`: "the Rime-Wrought - Colossal, Echoing".
pub fn gate_mods_words(md: Option<&[&str]>) -> String {
    let r = read_gate_mods(md);
    if r.trials.is_empty() {
        r.aspect.epithet.to_string()
    } else {
        format!("{} - {}", r.aspect.epithet, r.trials.iter().map(|t| t.name).collect::<Vec<_>>().join(", "))
    }
}

/// One portent: its name, its line, its tip and its bit on the receipt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GatePortent {
    pub id: &'static str,
    pub bit: u32,
    pub name: &'static str,
    pub line: &'static str,
    pub tip: &'static str,
}

/// `GATE_PORTENTS`.
pub const GATE_PORTENTS: [GatePortent; 3] = [
    GatePortent {
        id: "vanguard",
        bit: 1,
        name: "The Vanguard",
        line: "His vanguard holds the approach.",
        tip: "Clear both platforms to open the way to him.",
    },
    GatePortent {
        id: "sunder",
        bit: 2,
        name: "The Sundering",
        line: "He tears in two at the second phase.",
        tip: "Bring both halves down within 20 seconds of each other.",
    },
    GatePortent {
        id: "captive",
        bit: 4,
        name: "The Captive",
        line: "A knight of the Covenant lies chained in the Pen.",
        tip: "Free the knight to ward off one Reckoning.",
    },
];
/// The Dire Breach: the Vanguard and the Sundering on one night.
pub const GATE_DIRE: [&str; 2] = ["vanguard", "sunder"];
/// `gateDireLine`.
pub fn gate_dire_line() -> &'static str {
    "Dagon's Breach runs deep."
}
/// The portents a night may hold together.
pub const GATE_PORTENTS_MAX: usize = 2;
/// `portentOf`.
pub fn portent_of(id: &str) -> Option<&'static GatePortent> {
    GATE_PORTENTS.iter().find(|p| p.id == id)
}
/// `portentBits`: the receipt's bits for a set of portents (`None` not an array; unknown ids none).
pub fn portent_bits(pt: Option<&[Word]>) -> u32 {
    pt.map_or(0, |pt| {
        pt.iter().fold(0, |m, w| m | if let Word::Str(s) = w { portent_of(s).map_or(0, |p| p.bit) } else { 0 })
    })
}

/// `validGatePortents`: null for none, else the ids in GATE_PORTENTS' order (one, or the Dire Breach's pair); anything
/// else refused.
pub fn valid_gate_portents(pt: Option<Option<&[Word]>>) -> Valid<Vec<&'static str>> {
    let Some(pt) = pt else { return Valid::Null };
    let Some(pt) = pt else { return Valid::Refused };
    if pt.is_empty() || pt.len() > GATE_PORTENTS_MAX {
        return Valid::Refused;
    }
    let mut ids: Vec<&str> = Vec::new();
    for w in pt {
        match w {
            Word::Str(s) if portent_of(s).is_some() => ids.push(s),
            _ => return Valid::Refused,
        }
    }
    let mut seen = ids.clone();
    seen.sort_unstable();
    seen.dedup();
    if seen.len() != ids.len() {
        return Valid::Refused;
    }
    let ordered: Vec<&'static str> = GATE_PORTENTS.iter().map(|p| p.id).filter(|id| ids.contains(id)).collect();
    if ordered.len() == 2 && !(ordered[0] == GATE_DIRE[0] && ordered[1] == GATE_DIRE[1]) {
        return Valid::Refused;
    }
    Valid::Ok(ordered)
}
/// `hasPortent`.
pub fn has_portent(pt: Option<&[&str]>, id: &str) -> bool {
    pt.is_some_and(|p| p.contains(&id))
}
/// `gatePortentsWords`: "The Vanguard · The Sundering", '' for none.
pub fn gate_portents_words(pt: Option<Option<&[Word]>>) -> String {
    match valid_gate_portents(pt) {
        Valid::Ok(ids) => ids.iter().filter_map(|id| portent_of(id)).map(|p| p.name).collect::<Vec<_>>().join(" · "),
        _ => String::new(),
    }
}
/// `CAPTIVE_NAMES`: the captive knights by the day's draw.
pub const CAPTIVE_NAMES: [&str; 8] = [
    "Sir Evrard",
    "Dame Lysandre",
    "Sir Gaelan",
    "Dame Tavia",
    "Sir Aldric",
    "Dame Ysolde",
    "Sir Corvin",
    "Dame Marisse",
];
/// `CAPTIVE_DAMES`: which of CAPTIVE_NAMES is a Dame's.
pub const CAPTIVE_DAMES: [bool; 8] = [false, true, false, true, false, true, false, true];

/// The trials of a set in GATE_TRIALS' order (the profile's key order).
pub(crate) fn trials_in_order(trials: &[&'static GateTrial]) -> Vec<&'static GateTrial> {
    let mut v: Vec<&'static GateTrial> = trials.to_vec();
    v.sort_by_key(|t| trial_index(t.id));
    v
}
