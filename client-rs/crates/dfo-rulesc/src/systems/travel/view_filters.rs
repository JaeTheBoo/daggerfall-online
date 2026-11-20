//! src/systems/travel/travelViewFilters.js: the Overworld's show/hide switches (towns, distant places, dungeons, enemies,
//! travellers, gathering) and the players' "who" (kin switches, a Renown floor, the gathering nodes' reach), kept on
//! the device, and which marks they let be drawn.
//!
//! The JS keeps both on module state with its listeners; here they are [`ViewFilters`], read from the device's two
//! stored words and handing back the word to store after each change. The host keeps the store and tells its
//! listeners (`onTravelViewFilters`).
//!
//! Full paths of the JS this module ports: `src/systems/travel/travelViewFilters.js`.

use serde_json::{Map, Value};

use crate::js::{number_to_string, to_number, truthy, value_to_string};

/// The switch groups, in the panel's order.
pub const TV_FILTER_GROUPS: [&str; 6] = ["towns", "distant", "dungeons", "enemies", "travellers", "gathering"];
/// The device's key for the switches.
pub const TV_FILTER_STORE_KEY: &str = "dfjs.overworld.filters";
/// The device's key for the who.
pub const TV_WHO_STORE_KEY: &str = "dfjs.overworld.who";
/// The players' kin switches, in the panels' order.
pub const TV_WHO_GROUPS: [&str; 3] = ["friends", "guild", "others"];
/// The Renown floor's steps.
pub const TV_RENOWN_STEPS: [f64; 5] = [0.0, 5.0, 10.0, 20.0, 40.0];
/// The node reach's steps (km; `None` no limit).
pub const TV_NODE_KM_STEPS: [Option<f64>; 4] = [None, Some(0.5), Some(1.0), Some(2.0)];
/// A friend's colour (the chat's own).
pub const TV_KIN_FRIEND: &str = "#8fd0ff";
/// A guild-mate's colour.
pub const TV_KIN_GUILD: &str = "#c9a6ff";
/// The legend's words for the two colours.
pub const TV_KIN_LEGEND: [(&str, &str); 2] = [("friend", "Friend"), ("guild", "Guild-mate")];

/// `TV_FILTER_TEXT`'s words: the title and each group's label.
pub fn filter_text(key: &str) -> Option<&'static str> {
    Some(match key {
        "title" => "Show",
        "towns" => "Towns",
        "distant" => "Distant",
        "dungeons" => "Dungeons",
        "enemies" => "Enemies",
        "travellers" => "Travellers",
        "gathering" => "Gathering",
        _ => return None,
    })
}

/// `TV_FILTER_TEXT.tip(label, on)`.
pub fn filter_tip(label: &str, on: bool) -> String {
    format!("{} {} on the overworld", if on { "Hide" } else { "Show" }, label.to_lowercase())
}

/// `TV_WHO_TEXT`'s fixed words.
pub fn who_text(key: &str) -> Option<&'static str> {
    Some(match key {
        "title" => "Players",
        "friends" => "Friends",
        "guild" => "Guild",
        "others" => "Others",
        "renownTip" => "Shows players with at least this Renown. Click for the next",
        "nodeTip" => "Shows gathering groups up to this distance. Click for the next",
        _ => return None,
    })
}

/// `TV_WHO_TEXT.renown(n)`.
pub fn who_renown_text(n: f64) -> String {
    if n > 0.0 {
        format!("Renown {}+", number_to_string(n))
    } else {
        "Any renown".into()
    }
}

/// `TV_WHO_TEXT.nodeKm(km)`.
pub fn who_node_km_text(km: Option<f64>) -> String {
    km.map_or("Nodes: any km".into(), |k| format!("Nodes: {} km", number_to_string(k)))
}

/// `TV_WHO_TEXT.tip(label, on)`.
pub fn who_tip(label: &str, on: bool) -> String {
    format!("{} {} on the maps", if on { "Hide" } else { "Show" }, label.to_lowercase())
}

/// `TV_WHO_TEXT.all(on)`.
pub fn who_all_text(on: bool) -> &'static str {
    if on {
        "Shown"
    } else {
        "Hidden"
    }
}

/// `TV_WHO_TEXT.allTip(on)`.
pub fn who_all_tip(on: bool) -> String {
    format!("{} other players on the maps", if on { "Hide" } else { "Show" })
}

/// `markGroup(kind)`: the group a mark's kind belongs to, or `None` for a mark never filtered.
pub fn mark_group(kind: &str) -> Option<&'static str> {
    let words: Vec<&str> = kind.split(' ').collect();
    let k = words[0];
    let has = |w: &str| words.contains(&w);
    if has("chase") {
        return None;
    }
    if k == "place" && has("dungeon") {
        return Some("dungeons");
    }
    match k {
        "place" | "yard" => Some("towns"),
        "far" => Some(if has("dungeon") { "dungeons" } else { "distant" }),
        "lair" => Some("dungeons"),
        "band" | "camp" | "raider" => Some("enemies"),
        "traveller" | "wayfarer" => Some("travellers"),
        "gather" => Some("gathering"),
        _ => None,
    }
}

/// A mark's kind as the JS reads it (`m?.kind`, `String(kind)`, '' when missing).
fn kind_of(m: &Value) -> String {
    match m.get("kind") {
        None | Some(Value::Null) => String::new(),
        Some(v) => value_to_string(v),
    }
}

/// The players' who.
#[derive(Clone, Debug, PartialEq)]
pub struct Who {
    pub friends: bool,
    pub guild: bool,
    pub others: bool,
    pub renown: f64,
    pub node_km: Option<f64>,
}

impl Default for Who {
    fn default() -> Self {
        Who { friends: true, guild: true, others: true, renown: 0.0, node_km: None }
    }
}

impl Who {
    fn group(&self, g: &str) -> bool {
        match g {
            "friends" => self.friends,
            "guild" => self.guild,
            _ => self.others,
        }
    }

    /// The word the device keeps.
    pub fn to_json(&self) -> Value {
        serde_json::json!({ "friends": self.friends, "guild": self.guild, "others": self.others,
            "renown": crate::js::number(self.renown + 0.0), "nodeKm": self.node_km.map_or(Value::Null, crate::js::number) })
    }
}

/// The switches and the who, and the device's words for them.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewFilters {
    /// Each of TV_FILTER_GROUPS on or off, in order.
    pub shown: [bool; 6],
    pub who: Who,
}

fn parse(raw: Option<&str>) -> Option<Value> {
    raw.filter(|r| !r.is_empty()).and_then(|r| serde_json::from_str(r).ok())
}

impl ViewFilters {
    /// The switches and the who read from the device's stored words (`read`, `readWho`): a missing or bad word is all
    /// on; a word's booleans and its listed steps are kept.
    pub fn read(filters: Option<&str>, who: Option<&str>) -> Self {
        let mut shown = [true; 6];
        if let Some(v) = parse(filters) {
            for (i, g) in TV_FILTER_GROUPS.iter().enumerate() {
                if let Some(Value::Bool(b)) = v.get(g) {
                    shown[i] = *b;
                }
            }
        }
        let mut w = Who::default();
        if let Some(v) = parse(who) {
            if let Some(Value::Bool(b)) = v.get("friends") {
                w.friends = *b;
            }
            if let Some(Value::Bool(b)) = v.get("guild") {
                w.guild = *b;
            }
            if let Some(Value::Bool(b)) = v.get("others") {
                w.others = *b;
            }
            if let Some(r) = v.get("renown").and_then(Value::as_f64).filter(|r| TV_RENOWN_STEPS.contains(r)) {
                w.renown = r;
            }
            match v.get("nodeKm") {
                None | Some(Value::Null) => w.node_km = None,
                Some(k) => {
                    if let Some(k) = k.as_f64().filter(|k| TV_NODE_KM_STEPS.contains(&Some(*k))) {
                        w.node_km = Some(k);
                    }
                }
            }
        }
        ViewFilters { shown, who: w }
    }

    /// Whether a group is shown (`travelViewFilters()[group]`).
    pub fn on(&self, group: &str) -> Option<bool> {
        TV_FILTER_GROUPS.iter().position(|g| *g == group).map(|i| self.shown[i])
    }

    /// The switches' word the device keeps.
    pub fn filters_json(&self) -> Value {
        Value::Object(TV_FILTER_GROUPS.iter().zip(self.shown).map(|(g, b)| (g.to_string(), Value::Bool(b))).collect())
    }

    /// `toggleTravelViewFilter(group)`: its new state (false for no such group, nothing changed).
    pub fn toggle(&mut self, group: &str) -> bool {
        match TV_FILTER_GROUPS.iter().position(|g| *g == group) {
            Some(i) => {
                self.shown[i] = !self.shown[i];
                self.shown[i]
            }
            None => false,
        }
    }

    /// `playersOnMaps`: whether other players are drawn at all.
    pub fn players_on_maps(&self) -> bool {
        self.shown[4]
    }

    /// `toggleTravelViewWho(group)`: its new state.
    pub fn toggle_who(&mut self, group: &str) -> bool {
        let w = &mut self.who;
        let b = match group {
            "friends" => &mut w.friends,
            "guild" => &mut w.guild,
            "others" => &mut w.others,
            _ => return false,
        };
        *b = !*b;
        *b
    }

    /// `cycleTravelViewRenown()`: the next Renown floor.
    pub fn cycle_renown(&mut self) -> f64 {
        let at = TV_RENOWN_STEPS.iter().position(|r| *r == self.who.renown).map_or(-1, |i| i as i64);
        self.who.renown = TV_RENOWN_STEPS[((at + 1) as usize) % TV_RENOWN_STEPS.len()];
        self.who.renown
    }

    /// `cycleTravelViewNodeKm()`: the next node reach.
    pub fn cycle_node_km(&mut self) -> Option<f64> {
        let at = TV_NODE_KM_STEPS.iter().position(|k| *k == self.who.node_km).map_or(-1, |i| i as i64);
        self.who.node_km = TV_NODE_KM_STEPS[((at + 1) as usize) % TV_NODE_KM_STEPS.len()];
        self.who.node_km
    }

    /// `markShown(m)`: whether a mark is drawn under these switches.
    pub fn mark_shown(&self, m: &Value) -> bool {
        let g = mark_group(&kind_of(m));
        if let Some(g) = g {
            if self.on(g) == Some(false) {
                return false;
            }
        }
        if g == Some("travellers") && !player_shown(m, &self.who) {
            return false;
        }
        if g == Some("gathering") {
            if let (Some(km), Some(d)) = (self.who.node_km, m.get("dist").and_then(Value::as_f64)) {
                if d > km {
                    return false;
                }
            }
        }
        true
    }
}

/// `travellerKin(p, myTag)`: 'friend', 'guild' (their tag is my guild's), or `None`.
pub fn traveller_kin(p: &Value, my_tag: Option<&str>) -> Option<&'static str> {
    if truthy(p.get("friend")) {
        return Some("friend");
    }
    let gt = p.get("gt").filter(|g| truthy(Some(g)));
    match (my_tag.filter(|t| !t.is_empty()), gt) {
        (Some(t), Some(g)) if value_to_string(g).to_uppercase() == t.to_uppercase() => Some("guild"),
        _ => None,
    }
}

/// `playerShown(p, who)`: whether a player of this kin and Renown is shown under the who.
pub fn player_shown(p: &Value, w: &Who) -> bool {
    let g = match p.get("kin").and_then(Value::as_str) {
        Some("friend") => "friends",
        Some("guild") => "guild",
        _ => "others",
    };
    if !w.group(g) {
        return false;
    }
    let lv = to_number(p.get("lv"));
    w.renown.is_nan() || w.renown <= 0.0 || (if lv.is_nan() { 0.0 } else { lv }) >= w.renown
}

/// `isYardMark(m)`: a town's Stable or Wagon Yard.
pub fn is_yard_mark(m: &Value) -> bool {
    kind_of(m).split(' ').next() == Some("yard")
}

/// `countGroups(marks)`: how many marks of each group there are (a yard not counted).
pub fn count_groups(marks: &[Value]) -> Map<String, Value> {
    let mut n = [0u32; 6];
    for m in marks {
        if let Some(g) = mark_group(&kind_of(m)) {
            if !is_yard_mark(m) {
                if let Some(i) = TV_FILTER_GROUPS.iter().position(|x| *x == g) {
                    n[i] += 1;
                }
            }
        }
    }
    TV_FILTER_GROUPS.iter().zip(n).map(|(g, c)| (g.to_string(), Value::from(c))).collect()
}
