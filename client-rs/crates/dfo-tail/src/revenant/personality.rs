//! Who a revenant is and how it talks (`src/systems/revenant/revenantPersonality.js`): its ten personalities, the
//! lean each kind of foe has, its voice lines with their `{p}`/`{how}`/`{item}`/`{move}`/`{ally}` blanks, and a mute
//! kind's body lines.

use super::data::{BEAST, LINES};
use super::js::hash_str;

/// A personality: its id, label, blurb and the manner a mute kind shows it in (`PERSONALITIES`).
pub struct Personality {
    pub id: &'static str,
    pub label: &'static str,
    pub blurb: &'static str,
    pub manner: &'static str,
}

/// `PERSONALITIES`, in the JS's key order (`PERSONALITY_IDS`).
pub const PERSONALITIES: [Personality; 10] = [
    Personality { id: "brutal", label: "Brutal", blurb: "Savage and hungry for blood.", manner: "with a savage snarl" },
    Personality {
        id: "witty",
        label: "Witty",
        blurb: "Sharp-tongued and never short of a barb.",
        manner: "with an almost knowing glint",
    },
    Personality {
        id: "humorous",
        label: "Humorous",
        blurb: "Laughs at everything, your death included.",
        manner: "with a playful yip",
    },
    Personality {
        id: "arrogant",
        label: "Arrogant",
        blurb: "Proud and certain it is your better.",
        manner: "with its head held high",
    },
    Personality { id: "cold", label: "Cold", blurb: "Quiet, patient and without mercy.", manner: "in eerie silence" },
    Personality {
        id: "zealous",
        label: "Zealous",
        blurb: "Sees the hand of the gods in every blow.",
        manner: "with wild, burning eyes",
    },
    Personality {
        id: "unhinged",
        label: "Unhinged",
        blurb: "Manic and impossible to predict.",
        manner: "with a frenzied howl",
    },
    Personality {
        id: "honourable",
        label: "Honorable",
        blurb: "A duelist who fights fair and expects the same.",
        manner: "with a steady, measured gaze",
    },
    Personality {
        id: "craven",
        label: "Craven",
        blurb: "All bluster, and brave only from behind.",
        manner: "with a nervous whine",
    },
    Personality {
        id: "weary",
        label: "Weary",
        blurb: "Tired of the killing, and of you most of all.",
        manner: "with a tired, rumbling sigh",
    },
];

/// `PERSONALITY_IDS`.
pub fn personality_ids() -> impl Iterator<Item = &'static str> {
    PERSONALITIES.iter().map(|p| p.id)
}

/// The personality named `id`.
pub fn personality(id: &str) -> Option<&'static Personality> {
    PERSONALITIES.iter().find(|p| p.id == id)
}

/// `isPersonality(id)`.
pub fn is_personality(id: &str) -> bool {
    personality(id).is_some()
}

/// `personalityLabel(id)`.
pub fn personality_label(id: &str) -> Option<&'static str> {
    personality(id).map(|p| p.label)
}

/// `VOICE_EVENTS`: every moment a revenant speaks at.
pub const VOICE_EVENTS: [&str; 28] = [
    "taunt_slew",
    "taunt_fled",
    "taunt_risen",
    "flee",
    "cornered",
    "escape",
    "slain",
    "rise",
    "yield",
    "executed",
    "spared",
    "slip",
    "arrive",
    "dismiss",
    "downed",
    "kill",
    "battle",
    "release",
    "learned",
    "signature",
    "laststand",
    "stole",
    "festered",
    "felled_return",
    "routed_return",
    "deserted",
    "betrayed",
    "devoted_warn",
];

const BEASTS: [i64; 10] = [0, 3, 4, 5, 6, 11, 20, 34, 40, 41];
const UNDEAD: [i64; 9] = [15, 17, 18, 19, 23, 28, 30, 32, 33];
const DAEDRA: [i64; 10] = [1, 25, 26, 27, 29, 31, 35, 36, 37, 38];
const ORCISH: [i64; 5] = [7, 12, 16, 21, 24];
/// `MUTE_KINDS`: the kinds that do not speak.
pub const MUTE_KINDS: [i64; 16] = [0, 3, 4, 5, 6, 11, 15, 17, 20, 34, 35, 36, 37, 38, 40, 41];

/// Whether kind `t` is mute (`MUTE_KINDS.has(t)`).
pub fn is_mute(t: i64) -> bool {
    MUTE_KINDS.contains(&t)
}

const LEAN_BEAST: [&str; 8] = ["brutal", "brutal", "craven", "humorous", "cold", "unhinged", "weary", "honourable"];
const LEAN_UNDEAD: [&str; 8] = ["cold", "cold", "zealous", "weary", "weary", "arrogant", "unhinged", "witty"];
const LEAN_DAEDRA: [&str; 7] = ["arrogant", "arrogant", "witty", "unhinged", "zealous", "cold", "humorous"];
const LEAN_ORCISH: [&str; 7] = ["brutal", "brutal", "humorous", "arrogant", "craven", "honourable", "witty"];
const LEAN_OTHER: [&str; 9] =
    ["brutal", "witty", "humorous", "arrogant", "unhinged", "craven", "honourable", "weary", "zealous"];
const LEAN_PERSON: [&str; 10] =
    ["brutal", "witty", "humorous", "arrogant", "cold", "zealous", "unhinged", "honourable", "craven", "weary"];

fn lean_of(t: i32) -> &'static [&'static str] {
    let t64 = i64::from(t);
    if t & 128 != 0 {
        &LEAN_PERSON
    } else if BEASTS.contains(&t64) || MUTE_KINDS.contains(&t64) {
        &LEAN_BEAST
    } else if UNDEAD.contains(&t64) {
        &LEAN_UNDEAD
    } else if DAEDRA.contains(&t64) {
        &LEAN_DAEDRA
    } else if ORCISH.contains(&t64) {
        &LEAN_ORCISH
    } else {
        &LEAN_OTHER
    }
}

/// `personalityFor(id, mobileType)`: its lean's pick by the hash of `voice:${id ?? ''}`. `mobile_type` is the
/// JS's `mobileType | 0`.
pub fn personality_for(id: Option<&str>, mobile_type: i32) -> &'static str {
    let pool = lean_of(mobile_type);
    pool[(hash_str(&format!("voice:{}", id.unwrap_or(""))) as usize) % pool.len()]
}

/// `possessive(name)`: `Name's`, or `Name'` after an s.
pub fn possessive(name: &str) -> String {
    if name.ends_with('s') || name.ends_with('S') {
        format!("{name}'")
    } else {
        format!("{name}'s")
    }
}

/// `voiceLines(personality, event)`: brutal's for an unknown personality.
pub fn voice_lines(personality: &str, event: &str) -> &'static [&'static str] {
    let p = if is_personality(personality) { personality } else { "brutal" };
    LINES
        .iter()
        .find(|(k, _)| *k == p)
        .and_then(|(_, evs)| evs.iter().find(|(e, _)| *e == event))
        .map_or(&[], |(_, ls)| *ls)
}

/// The blanks a line may hold (`VOICE_PLACEHOLDERS`), filled where given.
#[derive(Clone, Debug, Default)]
pub struct VoiceVars {
    pub p: String,
    pub how: Option<String>,
    pub item: Option<String>,
    pub mv: Option<String>,
    pub ally: Option<String>,
}

impl VoiceVars {
    /// The player's word only (`p`), the rest unset.
    pub fn of(p: &str) -> Self {
        VoiceVars { p: p.to_string(), ..Default::default() }
    }
    fn var(&self, k: &str) -> Option<&str> {
        match k {
            "p" => Some(self.p.as_str()),
            "how" => self.how.as_deref(),
            "item" => self.item.as_deref(),
            "move" => self.mv.as_deref(),
            "ally" => self.ally.as_deref(),
            _ => None,
        }
    }
}

const BLANKS: [&str; 5] = ["p", "how", "item", "move", "ally"];

fn blanks(s: &str) -> Vec<(usize, usize, &'static str)> {
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'{' {
            if let Some(k) = BLANKS.iter().find(|k| s[i + 1..].starts_with(*k) && s[i + 1 + k.len()..].starts_with('}'))
            {
                out.push((i, i + k.len() + 2, *k));
                i += k.len() + 2;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn fill(s: &str, vars: &VoiceVars) -> String {
    let mut out = String::new();
    let mut at = 0;
    for (a, b, k) in blanks(s) {
        out.push_str(&s[at..a]);
        out.push_str(vars.var(k).unwrap_or("null"));
        at = b;
    }
    out.push_str(&s[at..]);
    out
}

fn sayable(s: &str, vars: &VoiceVars) -> bool {
    blanks(s).iter().all(|(_, _, k)| vars.var(k).is_some_and(|v| !v.is_empty()))
}

/// `voiceLine(personality, event, vars)`: one of its lines whose blanks it can fill, picked by one draw; `None` where
/// none can be said.
pub fn voice_line(personality: &str, event: &str, vars: &VoiceVars, rolls: &mut dyn FnMut() -> f64) -> Option<String> {
    let pool: Vec<&str> = voice_lines(personality, event).iter().copied().filter(|l| sayable(l, vars)).collect();
    if pool.is_empty() {
        return None;
    }
    let i = super::js::pick_index(rolls(), pool.len());
    Some(fill(pool[i], vars))
}

/// `beastBody(personality, event)`: a mute kind's line, its manner filled.
pub fn beast_body(personality: &str, event: &str) -> String {
    let p = if is_personality(personality) { personality } else { "brutal" };
    let manner = self::personality(p).map_or("", |x| x.manner);
    let body = BEAST.iter().find(|(e, _)| *e == event).map_or("Watches you {manner}.", |(_, s)| *s);
    body.replacen("{manner}", manner, 1)
}
