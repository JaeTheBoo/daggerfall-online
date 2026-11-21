//! The music box (`src/systems/musicBox.js`): every tune the player has heard, kept in the save; the box a player
//! picks a tune for plays it in its room; and the sheet music a kill may drop, which teaches the box a tune.
//!
//! The sheet's drop is rolled on the page: the page decides loot here.

use serde_json::{json, Map, Value};

use crate::js::{is_safe_integer, js_keys, t, Arg};
use crate::music_sheet_row::{MUSIC_SHEET_GROUP, MUSIC_SHEET_TEMPLATE};

pub const MUSIC_BOX_VENDOR: &str = "musicBox";
pub const MUSIC_STATION: &str = "music";
/// One kill in forty drops a sheet.
pub const MUSIC_SHEET_CHANCE: f64 = 1.0 / 40.0;
/// A drop is a tune not yet heard this share of the time, while there is one.
pub const MUSIC_SHEET_NEW_SHARE: f64 = 0.75;
/// The most boxes the save remembers a pick for.
pub const MUSIC_BOX_PICKS_MAX: usize = 32;

/// One tune: its song stem, its group, and its place in the group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tune {
    pub key: &'static str,
    pub group: &'static str,
    pub n: u32,
    pub of: u32,
}

/// `MUSIC_TUNES`: every tune, by group, each song stem once.
pub const MUSIC_TUNES: [Tune; 62] = [
    Tune { key: "GDAY___D", group: "day", n: 1, of: 9 },
    Tune { key: "SWIMMING", group: "day", n: 2, of: 9 },
    Tune { key: "GSUNNY2", group: "day", n: 3, of: 9 },
    Tune { key: "SUNNYDAY", group: "day", n: 4, of: 9 },
    Tune { key: "02", group: "day", n: 5, of: 9 },
    Tune { key: "03", group: "day", n: 6, of: 9 },
    Tune { key: "22", group: "day", n: 7, of: 9 },
    Tune { key: "29", group: "day", n: 8, of: 9 },
    Tune { key: "12", group: "day", n: 9, of: 9 },
    Tune { key: "13", group: "overcast", n: 1, of: 3 },
    Tune { key: "GPALAC", group: "overcast", n: 2, of: 3 },
    Tune { key: "OVERCAST", group: "overcast", n: 3, of: 3 },
    Tune { key: "OVERLONG", group: "rain", n: 1, of: 3 },
    Tune { key: "RAINING", group: "rain", n: 2, of: 3 },
    Tune { key: "08", group: "rain", n: 3, of: 3 },
    Tune { key: "20", group: "snow", n: 1, of: 4 },
    Tune { key: "GSNOW__B", group: "snow", n: 2, of: 4 },
    Tune { key: "OVERSNOW", group: "snow", n: 3, of: 4 },
    Tune { key: "SNOWING", group: "snow", n: 4, of: 4 },
    Tune { key: "10", group: "night", n: 1, of: 7 },
    Tune { key: "11", group: "night", n: 2, of: 7 },
    Tune { key: "GCURSE", group: "night", n: 3, of: 7 },
    Tune { key: "GEERIE", group: "night", n: 4, of: 7 },
    Tune { key: "GRUINS", group: "night", n: 5, of: 7 },
    Tune { key: "18", group: "night", n: 6, of: 7 },
    Tune { key: "21", group: "night", n: 7, of: 7 },
    Tune { key: "SQUARE_2", group: "tavern", n: 1, of: 5 },
    Tune { key: "TAVERN", group: "tavern", n: 2, of: 5 },
    Tune { key: "FOLK1", group: "tavern", n: 3, of: 5 },
    Tune { key: "FOLK2", group: "tavern", n: 4, of: 5 },
    Tune { key: "FOLK3", group: "tavern", n: 5, of: 5 },
    Tune { key: "GGOOD", group: "temple", n: 1, of: 3 },
    Tune { key: "GNEUT", group: "temple", n: 2, of: 3 },
    Tune { key: "GBAD", group: "temple", n: 3, of: 3 },
    Tune { key: "GSHOP", group: "shop", n: 1, of: 1 },
    Tune { key: "GMAGE_3", group: "mages", n: 1, of: 2 },
    Tune { key: "MAGIC_2", group: "mages", n: 2, of: 2 },
    Tune { key: "06", group: "palace", n: 1, of: 2 },
    Tune { key: "17", group: "palace", n: 2, of: 2 },
    Tune { key: "23", group: "home", n: 1, of: 1 },
    Tune { key: "GSNEAK2", group: "sneaking", n: 1, of: 7 },
    Tune { key: "SNEAKING", group: "sneaking", n: 2, of: 7 },
    Tune { key: "SNEAKNG2", group: "sneaking", n: 3, of: 7 },
    Tune { key: "16", group: "sneaking", n: 4, of: 7 },
    Tune { key: "09", group: "sneaking", n: 5, of: 7 },
    Tune { key: "25", group: "sneaking", n: 6, of: 7 },
    Tune { key: "30", group: "sneaking", n: 7, of: 7 },
    Tune { key: "DUNGEON", group: "dungeon", n: 1, of: 15 },
    Tune { key: "DUNGEON5", group: "dungeon", n: 2, of: 15 },
    Tune { key: "DUNGEON6", group: "dungeon", n: 3, of: 15 },
    Tune { key: "DUNGEON7", group: "dungeon", n: 4, of: 15 },
    Tune { key: "DUNGEON8", group: "dungeon", n: 5, of: 15 },
    Tune { key: "DUNGEON9", group: "dungeon", n: 6, of: 15 },
    Tune { key: "GDNGN10", group: "dungeon", n: 7, of: 15 },
    Tune { key: "GDNGN11", group: "dungeon", n: 8, of: 15 },
    Tune { key: "GDUNGN4", group: "dungeon", n: 9, of: 15 },
    Tune { key: "GDUNGN9", group: "dungeon", n: 10, of: 15 },
    Tune { key: "04", group: "dungeon", n: 11, of: 15 },
    Tune { key: "05", group: "dungeon", n: 12, of: 15 },
    Tune { key: "07", group: "dungeon", n: 13, of: 15 },
    Tune { key: "15", group: "dungeon", n: 14, of: 15 },
    Tune { key: "28", group: "dungeon", n: 15, of: 15 },
];

/// The groups' names.
fn group_name(id: &str) -> Option<String> {
    let en = match id {
        "day" => "Day",
        "overcast" => "Overcast",
        "rain" => "Rain",
        "snow" => "Snow",
        "night" => "Night",
        "tavern" => "Tavern",
        "temple" => "Temple",
        "shop" => "Shop",
        "mages" => "Mages Guild",
        "palace" => "Palace",
        "home" => "House",
        "sneaking" => "Sneaking",
        "dungeon" => "Dungeon",
        _ => return None,
    };
    Some(t(en, &[]))
}

fn has_tune(k: &str) -> bool {
    MUSIC_TUNES.iter().any(|x| x.key == k)
}

/// The FM-synth songs' twins among the tunes.
const FM_TWINS: [(&str, &str); 13] = [
    ("FM_SWIM2", "SWIMMING"),
    ("FM_SUNNY", "SUNNYDAY"),
    ("FM_RAIN", "RAINING"),
    ("FMOVER_C", "OVERCAST"),
    ("FMOVER_S", "OVERSNOW"),
    ("FMSNEAK2", "SNEAKNG2"),
    ("FM_SQR_2", "SQUARE_2"),
    ("FM_NITE3", "GMAGE_3"),
    ("FM_DNGN1", "DUNGEON"),
    ("FM_DNGN2", "DUNGEON6"),
    ("FM_DNGN3", "DUNGEON7"),
    ("FM_DNGN4", "DUNGEON8"),
    ("FM_DNGN5", "DUNGEON9"),
];

/// `tuneOfSong(name)`: the tune a song file is (its FM twin's), or None.
pub fn tune_of_song(name: Option<&str>) -> Option<&'static str> {
    let up = name?.to_uppercase();
    let k = up.strip_suffix(".HMI").unwrap_or(&up);
    if let Some(t) = MUSIC_TUNES.iter().find(|x| x.key == k) {
        return Some(t.key);
    }
    let twin: Option<String> = match FM_TWINS.iter().find(|(f, _)| *f == k) {
        Some((_, t)) => Some((*t).to_string()),
        None if k.len() == 4 && k.as_bytes()[..2].iter().all(u8::is_ascii_digit) && &k[2..] == "FM" => {
            Some(k[..2].to_string())
        }
        None if k.starts_with('F') => Some(format!("G{}", &k[1..])),
        None => None,
    };
    let twin = twin?;
    MUSIC_TUNES.iter().find(|x| x.key == twin).map(|x| x.key)
}

/// `tuneName(key)`: the group's name, numbered where the group has several.
pub fn tune_name(key: &str) -> String {
    let Some(tune) = MUSIC_TUNES.iter().find(|x| x.key == key) else { return key.into() };
    let group = group_name(tune.group).unwrap_or_else(|| tune.group.into());
    if tune.of == 1 {
        group
    } else {
        t("{group} {n}", &[("group", Arg::Str(group)), ("n", Arg::Num(f64::from(tune.n)))])
    }
}

/// A box piece's id (src/net/decorLaw.js DECOR_ID_RE).
fn piece_ok(id: &str) -> bool {
    (1..=24).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// The save's record: the tunes heard (key to the day) and each box's pick, as JS objects.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MusicBox {
    pub tunes: Map<String, Value>,
    pub picks: Map<String, Value>,
}

/// `readMusicBox(rec)`: a save's record with every bad row dropped, and only the newest 32 picks.
pub fn read_music_box(rec: Option<&Value>) -> MusicBox {
    let mut out = MusicBox::default();
    if let Some(Value::Object(tunes)) = rec.and_then(|r| r.get("tunes")) {
        for k in js_keys(tunes) {
            let day = tunes.get(&k).and_then(Value::as_f64);
            if has_tune(&k) && day.is_some_and(|d| is_safe_integer(d) && d >= 0.0) {
                out.tunes.insert(k.clone(), tunes[&k].clone());
            }
        }
    }
    if let Some(Value::Object(picks)) = rec.and_then(|r| r.get("picks")) {
        let keys = js_keys(picks);
        for id in &keys[keys.len().saturating_sub(MUSIC_BOX_PICKS_MAX)..] {
            if let Some(k) = picks.get(id).and_then(Value::as_str) {
                if piece_ok(id) && has_tune(k) {
                    out.picks.insert(id.clone(), Value::from(k));
                }
            }
        }
    }
    out
}

impl MusicBox {
    /// The save's copy (`getSaveData`).
    pub fn save(&self) -> Value {
        json!({ "tunes": self.tunes, "picks": self.picks })
    }

    /// `noteTuneHeard(name, day)`: a tune heard for the first time is kept, with the day (0 for a bad one).
    pub fn note_tune_heard(&mut self, name: Option<&str>, day: f64) -> bool {
        let Some(k) = tune_of_song(name) else { return false };
        if self.tunes.contains_key(k) {
            return false;
        }
        self.tunes.insert(k.into(), Value::from(if is_safe_integer(day) && day >= 0.0 { day } else { 0.0 }));
        true
    }

    /// `tuneCount()`: `(held, total)`.
    pub fn tune_count(&self) -> (usize, usize) {
        (self.tunes.len(), MUSIC_TUNES.len())
    }

    /// `tunesHeld()`: in the tunes' order.
    pub fn tunes_held(&self) -> Vec<&'static str> {
        MUSIC_TUNES.iter().filter(|x| self.tunes.contains_key(x.key)).map(|x| x.key).collect()
    }

    /// `boxPick(pieceId)`.
    pub fn box_pick(&self, id: &str) -> Option<&str> {
        self.picks.get(id).and_then(Value::as_str)
    }

    /// `pickedBoxes()`.
    pub fn picked_boxes(&self) -> Vec<String> {
        js_keys(&self.picks)
    }

    /// `setBoxPick(pieceId, key)`: None clears it; a tune not heard is refused. The newest pick is kept last.
    pub fn set_box_pick(&mut self, id: &str, key: Option<&str>) -> bool {
        if !piece_ok(id) {
            return false;
        }
        self.picks.shift_remove(id);
        let Some(key) = key else { return true };
        if !self.tunes.contains_key(key) {
            return false;
        }
        self.picks.insert(id.into(), Value::from(key));
        let ids = js_keys(&self.picks);
        for id in &ids[..ids.len().saturating_sub(MUSIC_BOX_PICKS_MAX)] {
            self.picks.shift_remove(id);
        }
        true
    }

    /// A score frame (`createMusicBoxScore().frame()`): the tune the first picked box `here` stands in plays.
    pub fn score_tune(&self, here: impl Fn(&str) -> bool) -> Option<String> {
        let id = self.picked_boxes().into_iter().find(|p| here(p))?;
        self.box_pick(&id).map(|k| format!("{k}.HMI"))
    }

    /// `sheetFind(rolls)`.
    pub fn sheet_find(&self, rolls: &mut dyn FnMut() -> f64) -> &'static str {
        sheet_find_of(&self.tunes, rolls)
    }

    /// `readSheet(item)` on `day`: the words, and whether the sheet is used up (taken from its list).
    pub fn read_sheet(&mut self, item: &Value, day: f64) -> Option<(String, bool)> {
        let key = sheet_tune_of(item)?;
        if !self.note_tune_heard(Some(key), day) {
            return Some((sheet_text_known(&tune_name(key)), false));
        }
        Some((sheet_text_learned(&tune_name(key)), true))
    }
}

/// `sheetFindOf(tunes, rolls)`: a tune not yet heard three times in four, else any.
pub fn sheet_find_of(tunes: &Map<String, Value>, rolls: &mut dyn FnMut() -> f64) -> &'static str {
    let fresh: Vec<&Tune> = MUSIC_TUNES.iter().filter(|x| !tunes.contains_key(x.key)).collect();
    let all: Vec<&Tune> = MUSIC_TUNES.iter().collect();
    let pool = if !fresh.is_empty() && rolls() < MUSIC_SHEET_NEW_SHARE { fresh } else { all };
    let i = crate::js::jsmath::min((pool.len() - 1) as f64, (rolls() * pool.len() as f64).floor());
    // a NaN draw is index NaN in the JS (undefined): the first tune stands in, as no draw reaches it
    pool[if i.is_nan() || i < 0.0 { 0 } else { i as usize }].key
}

/// `sheetTuneOf(item)`: the tune a sheet teaches.
pub fn sheet_tune_of(item: &Value) -> Option<&'static str> {
    if item.get("templateIndex").and_then(Value::as_f64) != Some(MUSIC_SHEET_TEMPLATE) {
        return None;
    }
    let m = item.get("message").and_then(Value::as_f64).filter(|m| is_safe_integer(*m))?;
    (m >= 0.0).then(|| MUSIC_TUNES.get(m as usize).map(|x| x.key)).flatten()
}

/// `mintSheet(key)`'s fields before the item rules fill its condition and worth (`setItemFields`, `mintCondition`).
pub fn mint_sheet_fields(key: &str) -> Option<Value> {
    let i = MUSIC_TUNES.iter().position(|x| x.key == key)?;
    Some(json!({
        "group": MUSIC_SHEET_GROUP, "templateIndex": MUSIC_SHEET_TEMPLATE, "material": 0, "flags": 0, "variant": 0,
        "message": i, "stackCount": 1,
        "name": t("Sheet music: {tune}", &[("tune", Arg::Str(tune_name(key)))]),
    }))
}

/// `MUSIC_SHEET_TEXT.found`.
pub fn sheet_text_found(tune: &str) -> String {
    t("You found sheet music: {tune}.", &[("tune", Arg::Str(tune.into()))])
}
/// `MUSIC_SHEET_TEXT.learned`.
pub fn sheet_text_learned(tune: &str) -> String {
    t("Your music box can now play {tune}.", &[("tune", Arg::Str(tune.into()))])
}
/// `MUSIC_SHEET_TEXT.known`.
pub fn sheet_text_known(tune: &str) -> String {
    t("Your music box can already play {tune}. You can sell this sheet.", &[("tune", Arg::Str(tune.into()))])
}

/// `sheetForKill(entity, door, rolls)`'s roll: the tune a kill drops, or None. `first` is whether this body was not
/// rolled before; `served` whether the server drops sheets (`sheetsServed()`); `me` whether the door has a player.
pub fn sheet_for_kill(
    b: &MusicBox,
    first: bool,
    served: bool,
    me: bool,
    rolls: &mut dyn FnMut() -> f64,
) -> Option<&'static str> {
    if !first || served || !me || rolls() >= MUSIC_SHEET_CHANCE {
        return None;
    }
    Some(b.sheet_find(rolls))
}

/// `sheetTold(f, entity)`: whether the frame was a sheet's word, and the line said for the sheet it names.
pub fn sheet_told(f: &Value, items: &[Value]) -> (bool, Option<String>) {
    if f.get("w").and_then(Value::as_str) != Some("sheet") {
        return (false, None);
    }
    let Some(u) = f.get("u").and_then(Value::as_str) else { return (false, None) };
    let key = items.iter().find(|it| it.get("uid").and_then(Value::as_str) == Some(u)).and_then(sheet_tune_of);
    (true, key.map(|k| sheet_text_found(&tune_name(k))))
}
