//! A mobile townsperson's talk (`src/systems/talk/talkSession.js`, DFU's TalkManager.TalkToNpc and
//! GetNPCGreetingRecord): the greeting record a reaction picks, the oath a race swears, and the value walk the
//! greeting and Where-is answer records go through.
//!
//! Mobile townsfolk talk as their region's People faction, so the greeting is only the reaction's band. The walk
//! here is `expandMacroValues`: the caller's values first, then the world's global rows, else the token stays as it
//! was (these windows never print DFU's error shapes).

use crate::jstext::is_js_space;
use crate::talk_macros::{macro_row, macro_value, MacroContext, MacroGlobals, Row, SourceAnswer};

/// TEXT.RSC 7205: "no response", a box, for a reaction below [`REFUSE_TALK_REACTION`].
pub const NO_RESPONSE_TEXT_ID: i64 = 7205;
pub const MIN_NEUTRAL_REACTION: f64 = 0.0;
pub const MIN_LIKE_REACTION: f64 = 10.0;
pub const MIN_VERY_LIKE_REACTION: f64 = 30.0;
/// A reaction below this refuses to talk.
pub const REFUSE_TALK_REACTION: f64 = -20.0;
pub use crate::talk_macros::OATH_BASE_TEXT_ID;

/// `OATH_RACE_INDEX`: FACTION.TXT's race column for the eight races a player can be.
pub const OATH_RACE_INDEX: [(&str, i64); 8] = [
    ("Nord", 0),
    ("Khajiit", 1),
    ("Redguard", 2),
    ("Breton", 3),
    ("Argonian", 4),
    ("WoodElf", 5),
    ("HighElf", 6),
    ("DarkElf", 7),
];

/// `RACE_DISPLAY_NAME`: a race key's shown name (English).
pub const RACE_DISPLAY_NAME: [(&str, &str); 8] = [
    ("Breton", "Breton"),
    ("Redguard", "Redguard"),
    ("Nord", "Nord"),
    ("DarkElf", "Dark Elf"),
    ("HighElf", "High Elf"),
    ("WoodElf", "Wood Elf"),
    ("Khajiit", "Khajiit"),
    ("Argonian", "Argonian"),
];

/// `greetingTextId(reaction)`: the greeting record by the reaction's band.
pub fn greeting_text_id(reaction: f64) -> i64 {
    if reaction >= MIN_VERY_LIKE_REACTION {
        7209
    } else if reaction >= MIN_LIKE_REACTION {
        7208
    } else if reaction >= MIN_NEUTRAL_REACTION {
        7207
    } else {
        7206
    }
}

/// `firstName(name)`: the first space-separated word.
pub fn first_name(name: &str) -> &str {
    name.split(' ').next().unwrap_or("")
}

/// `honorificOf(gender)`: "Sir" for "male", else "Ma'am".
pub fn honorific_of(gender: &str) -> &'static str {
    if gender == "male" {
        "Sir"
    } else {
        "Ma'am"
    }
}

/// `raceDisplayName(race)`: a race key's shown name (white space ignored), else the race as given.
pub fn race_display_name(race: Option<&str>) -> String {
    let key: String = race.unwrap_or("").chars().filter(|c| !is_js_space(*c)).collect();
    match RACE_DISPLAY_NAME.iter().find(|(k, _)| *k == key) {
        Some((_, shown)) => shown.to_string(),
        None => race.unwrap_or("").to_string(),
    }
}

/// `oathTextId(race)`: the oath record of a race key (a Breton's for any other).
pub fn oath_text_id(race: &str) -> i64 {
    let i = OATH_RACE_INDEX.iter().find(|(k, _)| *k == race).map_or(3, |(_, i)| *i);
    OATH_BASE_TEXT_ID + i
}

struct WorldOnly<'a>(&'a mut dyn MacroGlobals);
impl MacroContext for WorldOnly<'_> {
    fn source(&mut self, _method: &str) -> SourceAnswer {
        SourceAnswer::NoSource
    }
    fn global(&mut self, symbol: &str) -> Option<String> {
        self.0.global(symbol)
    }
}

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// `expandMacroValues(text, values)`: each `%word` replaced. `values(symbol)` (no `%`) is the caller's answer:
/// `None` when it does not list the symbol, `Some(None)` when it lists it and cannot fill it, and it is asked once
/// per occurrence. A symbol it cannot fill asks `world`'s global rows; an answer that is an error shape, or no
/// answer, leaves the token as it was.
pub fn expand_macro_values(
    text: &str,
    mut values: impl FnMut(&str) -> Option<Option<String>>,
    mut world: Option<&mut dyn MacroGlobals>,
) -> String {
    let b = text.as_bytes();
    let mut out = String::new();
    let (mut from, mut i) = (0, 0);
    while i < b.len() {
        if b[i] != b'%' || !b.get(i + 1).copied().is_some_and(is_word) {
            i += 1;
            continue;
        }
        let mut end = i + 1;
        while end < b.len() && is_word(b[end]) {
            end += 1;
        }
        let token = &text[i..end];
        out.push_str(&text[from..i]);
        let value = match values(&token[1..]) {
            Some(Some(v)) => v,
            _ => match (&mut world, macro_row(token)) {
                (Some(w), Some(row)) if row != Row::Null => {
                    let v = macro_value(token, &mut WorldOnly(&mut **w));
                    if v.starts_with(&format!("{token}[")) {
                        token.to_string()
                    } else {
                        v
                    }
                }
                _ => token.to_string(),
            },
        };
        out.push_str(&value);
        from = end;
        i = end;
    }
    out.push_str(&text[from..]);
    out
}

/// An empty name is an unknown one.
fn known(v: &str) -> Option<String> {
    (!v.is_empty()).then(|| v.to_string())
}

/// `expandMacros(text, { playerName, oath, cityName })`: the greeting records' macros.
pub fn expand_macros(
    text: &str,
    player_name: &str,
    oath: &str,
    city_name: &str,
    world: Option<&mut dyn MacroGlobals>,
) -> String {
    expand_macro_values(
        text,
        |sym| match sym {
            "pcf" => Some(known(player_name).map(|n| first_name(&n).to_string())),
            "pcn" => Some(known(player_name)),
            "cn" => Some(known(city_name)),
            "oth" => Some(Some(oath.to_string())),
            _ => None,
        },
        world,
    )
}

/// `expandAnswerRecord`'s plain values. `Default` is the JS's defaults: a man's honorific and a Breton.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnswerValues {
    pub player_name: String,
    pub oath: String,
    pub city_name: String,
    /// `%hnt` and `%hnt2`.
    pub hint: String,
    pub key: String,
    /// `%hnr`.
    pub honorific: String,
    /// `%ra`.
    pub race: String,
}

impl Default for AnswerValues {
    fn default() -> Self {
        AnswerValues {
            player_name: String::new(),
            oath: String::new(),
            city_name: String::new(),
            hint: String::new(),
            key: String::new(),
            honorific: honorific_of("male").to_string(),
            race: race_display_name(Some("Breton")),
        }
    }
}

/// A name a record asks for, drawn per occurrence (`None`: the record's caller has none).
pub type NameDraw<'a> = Option<&'a mut dyn FnMut() -> Option<String>>;

/// `expandAnswerRecord(raw, ...)`: a Where-is answer record's macros. `%fn`/`%fn2` and `%mn`/`%mn2` draw a name per
/// occurrence.
pub fn expand_answer_record(
    raw: &str,
    v: &AnswerValues,
    mut female_name: NameDraw,
    mut male_name: NameDraw,
    world: Option<&mut dyn MacroGlobals>,
) -> String {
    expand_macro_values(
        raw,
        |sym| match sym {
            "pcf" => Some(known(&v.player_name).map(|n| first_name(&n).to_string())),
            "pcn" => Some(known(&v.player_name)),
            "cn" => Some(known(&v.city_name)),
            "oth" => Some(Some(v.oath.clone())),
            "hnt" | "hnt2" => Some(Some(v.hint.clone())),
            "key" => Some(Some(v.key.clone())),
            "hnr" => Some(Some(v.honorific.clone())),
            "ra" => Some(Some(v.race.clone())),
            "fn" | "fn2" => Some(female_name.as_mut().and_then(|f| f())),
            "mn" | "mn2" => Some(male_name.as_mut().and_then(|f| f())),
            _ => None,
        },
        world,
    )
}

/// A mobile townsperson's first words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MobileTalk {
    /// They will not talk: the text is [`NO_RESPONSE_TEXT_ID`]'s, in a box.
    pub refused: bool,
    pub text_id: i64,
    pub text: String,
}

/// `startMobileTalk(...)`: the greeting a reaction earns. `text_variants(id)` is a record's variants; `rolls` picks
/// one (uniform in [0, 1)), the greeting first and then, when it swears, the oath of `npc_race`.
pub fn start_mobile_talk(
    reaction: f64,
    mut text_variants: impl FnMut(i64) -> Option<Vec<String>>,
    player_name: &str,
    npc_race: &str,
    city_name: &str,
    mut rolls: impl FnMut() -> f64,
    world: Option<&mut dyn MacroGlobals>,
) -> MobileTalk {
    let mut pick = |id: i64| {
        let variants = text_variants(id).unwrap_or_else(|| vec![String::new()]);
        let i = (rolls() * variants.len() as f64).floor();
        if i >= 0.0 {
            variants.get(i as usize).cloned().unwrap_or_default()
        } else {
            String::new()
        }
    };
    if reaction < REFUSE_TALK_REACTION {
        return MobileTalk { refused: true, text_id: NO_RESPONSE_TEXT_ID, text: pick(NO_RESPONSE_TEXT_ID) };
    }
    let text_id = greeting_text_id(reaction);
    let raw = pick(text_id);
    let oath = if raw.contains("%oth") { pick(oath_text_id(npc_race)) } else { String::new() };
    MobileTalk { refused: false, text_id, text: expand_macros(&raw, player_name, &oath, city_name, world) }
}
