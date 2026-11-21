//! src/systems/map/mapWaypoints.js: the player's flags on the maps - personal ones, and the party's and the guild's said on their
//! chat channels as `[WP1]` lines - kept on the device, with the kinds' show switches, the followed ones, and the
//! groups a shared flag belongs to (it goes when its party or guild is left).
//!
//! Module state becomes [`Waypoints`]. The host hands what the JS reads from the page: a fresh id and the clock
//! (`newId`, `Date.now`), and the channel sender (`setWaypointSender`) as the `say` argument; the struct marks
//! `changed` with the JS's save reason, and the host stores [`Waypoints::state_word`] and tells its listeners.
//! A waypoint's pixel is the world's (TAMRIEL-WIDE: src/net/wire.js worldPixelOk), the Bay's and past it.
//!
//! Full paths of the JS this module ports: `src/systems/map/mapWaypoints.js`.

use serde_json::{json, Value};

use crate::js::{is_js_space, number, number_to_string, slice_units, string_to_number, stringify, to_number, truthy};

/// The kinds, in the switches' order.
pub const WAYPOINT_KINDS: [&str; 3] = ["personal", "party", "guild"];
/// The device's keys.
pub const WAYPOINT_STORE_KEY: &str = "dfjs.waypoints";
pub const WAYPOINT_SHOW_KEY: &str = "dfjs.waypoints.show";
/// The flags' colours: id, CSS, name.
pub const WAYPOINT_COLORS: [(&str, &str, &str); 8] = [
    ("red", "#e0473a", "Red"),
    ("orange", "#f08a2c", "Orange"),
    ("gold", "#f2cf4a", "Gold"),
    ("green", "#5cc464", "Green"),
    ("teal", "#3fc1b4", "Teal"),
    ("blue", "#4f8ff0", "Blue"),
    ("purple", "#b072e8", "Purple"),
    ("white", "#f1ece0", "White"),
];
/// The most a name may hold (UTF-16 units).
pub const WAYPOINT_NAME_MAX: usize = 32;
/// The most waypoints of each kind kept.
pub const WAYPOINT_MAX_PER_KIND: usize = 64;
/// The wire's word: a chat line that starts with it (and a space) is a waypoint.
pub const WP_WIRE_PREFIX: &str = "[WP1]";

/// `WAYPOINT_KIND_COLOR`: a kind's own default colour.
pub fn waypoint_kind_color(kind: &str) -> Option<&'static str> {
    match kind {
        "personal" => Some("red"),
        "party" => Some("green"),
        "guild" => Some("purple"),
        _ => None,
    }
}

/// `WAYPOINT_TEXT`'s fixed words.
pub fn waypoint_text(key: &str) -> Option<&'static str> {
    Some(match key {
        "title" => "Waypoints",
        "personal" => "Personal",
        "party" => "Party",
        "guild" => "Guild",
        "follow" => "Follow waypoint…",
        "following" => "Following",
        "none" => "No waypoints yet. Right-click the map to add one",
        _ => return None,
    })
}

/// `WAYPOINT_TEXT.defaultName(n)`.
pub fn default_name(n: f64) -> String {
    format!("Waypoint {}", number_to_string(n))
}

/// `WAYPOINT_TEXT.tip(label, on)`.
pub fn waypoint_tip(label: &str, on: bool) -> String {
    format!("{} {} waypoints on the maps", if on { "Hide" } else { "Show" }, label.to_lowercase())
}

/// `WAYPOINT_TEXT.kindWord[kind]`.
pub fn kind_word(kind: &str) -> Option<&'static str> {
    match kind {
        "personal" => Some("Personal waypoint"),
        "party" => Some("Party waypoint"),
        "guild" => Some("Guild waypoint"),
        _ => None,
    }
}

/// `waypointCss(id)`: the colour's CSS (an unknown id: the first's).
pub fn waypoint_css(id: &str) -> &'static str {
    WAYPOINT_COLORS.iter().find(|c| c.0 == id).unwrap_or(&WAYPOINT_COLORS[0]).1
}

/// `colorId(id, kind)`: a colour id, checked - else the kind's own (red for none).
fn color_id(id: Option<&Value>, kind: &str) -> String {
    match id.and_then(Value::as_str) {
        Some(s) if WAYPOINT_COLORS.iter().any(|c| c.0 == s) => s.into(),
        _ => waypoint_kind_color(kind).unwrap_or("red").into(),
    }
}

/// `cleanWaypointName(name, fallback)`: one line, no control characters, spaces folded, at most 32 units.
pub fn clean_waypoint_name(name: &str, fallback: &str) -> String {
    let no_ctl: String = name.chars().map(|c| if (c as u32) < 0x20 || c as u32 == 0x7f { ' ' } else { c }).collect();
    let mut folded = String::new();
    let mut in_space = false;
    for c in no_ctl.chars() {
        if is_js_space(c) {
            if !in_space {
                folded.push(' ');
            }
            in_space = true;
        } else {
            folded.push(c);
            in_space = false;
        }
    }
    let s = slice_units(crate::js::trim(&folded), WAYPOINT_NAME_MAX);
    if s.is_empty() {
        fallback.into()
    } else {
        s
    }
}

/// `String(name ?? '')`.
fn string_of(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(v) => crate::js::value_to_string(v),
    }
}

/// `onMap(mx, my)`: finite map pixels whose pixel the wire carries.
pub fn on_map(mx: f64, my: f64) -> bool {
    let ok = |v: f64| {
        let p = v.floor();
        p.abs() < f64::from(dfo_intent::WORLD_PIXEL_SPAN) && dfo_intent::world_pixel_ok(p as i32)
    };
    mx.is_finite() && my.is_finite() && ok(mx) && ok(my)
}

/// `nativeToMapPoint(x, z)`: native world units to map pixels, as floats (BAY-OWN: MapsFile's 500 - z rows).
pub fn native_to_map_point(x: f64, z: f64) -> (f64, f64) {
    (x / 32768.0, 500.0 - z / 32768.0)
}

/// `mapPointToNative(mx, my)`.
pub fn map_point_to_native(mx: f64, my: f64) -> (f64, f64) {
    (mx * 32768.0, (500.0 - my) * 32768.0)
}

/// A waypoint.
#[derive(Clone, Debug, PartialEq)]
pub struct Waypoint {
    pub id: String,
    pub kind: &'static str,
    pub name: String,
    pub color: String,
    pub mx: f64,
    pub my: f64,
    pub mine: bool,
    pub by: String,
    pub src: Option<String>,
    pub at: f64,
    pub grp: Option<String>,
}

impl Waypoint {
    /// As the device keeps it.
    pub fn to_json(&self) -> Value {
        json!({ "id": self.id, "kind": self.kind, "name": self.name, "color": self.color, "mx": number(self.mx),
            "my": number(self.my), "mine": self.mine, "by": self.by, "src": self.src, "at": number(self.at),
            "grp": self.grp })
    }
}

fn kind_of(v: Option<&Value>) -> Option<&'static str> {
    let s = v?.as_str()?;
    WAYPOINT_KINDS.into_iter().find(|k| *k == s)
}

/// A wire line's meaning.
#[derive(Clone, Debug, PartialEq)]
pub enum WireWord {
    Add { id: String, mx: f64, my: f64, color: String, name: String },
    Ren { id: String, name: String },
    Col { id: String, color: String },
    Del { id: String },
}

impl WireWord {
    fn id(&self) -> &str {
        match self {
            WireWord::Add { id, .. } | WireWord::Ren { id, .. } | WireWord::Col { id, .. } | WireWord::Del { id } => id,
        }
    }
}

/// `num(v)`: three decimals at most, as the wire writes a point.
fn wire_num(v: f64) -> String {
    number_to_string(super::super::travel::js_round(v * 1000.0) / 1000.0)
}

/// `encodeWaypointLine(words)`.
pub fn encode_waypoint_line(words: &[&str]) -> String {
    format!("{WP_WIRE_PREFIX} {}", words.join(" "))
}

/// `isWaypointLine(text)`.
pub fn is_waypoint_line(text: &str) -> bool {
    text.starts_with("[WP1] ")
}

/// `decodeWaypointLine(text)`: a wire line's meaning, or `None` (not a waypoint's, or broken).
pub fn decode_waypoint_line(text: &str) -> Option<WireWord> {
    let rest = text.strip_prefix("[WP1] ")?;
    let w: Vec<&str> = rest.split(' ').collect();
    let (op, id) = (w[0], *w.get(1)?);
    if id.is_empty() || id.len() > 24 || !id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()) {
        return None;
    }
    let id = id.to_string();
    let tail = |from: usize| w.get(from..).map_or(String::new(), |t| t.join(" "));
    match op {
        "add" => {
            let n = |i: usize| w.get(i).map_or(f64::NAN, |s| string_to_number(s));
            let (mx, my) = (n(2), n(3));
            if !on_map(mx, my) {
                return None;
            }
            let color = color_id(w.get(4).map(|s| Value::String((*s).into())).as_ref(), "personal");
            Some(WireWord::Add { id, mx, my, color, name: clean_waypoint_name(&tail(5), "Waypoint") })
        }
        "ren" => Some(WireWord::Ren { id, name: clean_waypoint_name(&tail(2), "Waypoint") }),
        "col" => Some(WireWord::Col {
            id,
            color: color_id(w.get(2).map(|s| Value::String((*s).into())).as_ref(), "personal"),
        }),
        "del" => Some(WireWord::Del { id }),
        _ => None,
    }
}

/// A channel sender: `(ch, text)`, true when it went.
pub type Say<'a> = Option<&'a mut dyn FnMut(&str, &str) -> bool>;

fn say(kind: &str, words: &[&str], sender: Say) -> bool {
    match sender {
        Some(s) if kind == "party" || kind == "guild" => s(kind, &encode_waypoint_line(words)),
        _ => false,
    }
}

/// The waypoints, the follows, the switches and the groups I stand in.
#[derive(Clone, Debug, PartialEq)]
pub struct Waypoints {
    pub list: Vec<Waypoint>,
    pub follow: Vec<String>,
    /// personal, party, guild.
    pub show: [bool; 3],
    /// The party and the guild I stand in now: `None` not known yet.
    pub groups: [Option<Option<String>>; 2],
    /// The last save's reason, set by each change (the host stores and clears it).
    pub changed: Option<&'static str>,
}

impl Waypoints {
    /// `readState` and `readShow`: the device's two words (a bad word: none, and every kind shown).
    pub fn read(stored: Option<&str>, shown: Option<&str>) -> Self {
        let mut list = Vec::new();
        let mut follow = Vec::new();
        if let Some(v) = stored.filter(|s| !s.is_empty()).and_then(|s| serde_json::from_str::<Value>(s).ok()) {
            for w in v.get("list").and_then(Value::as_array).map_or(&[][..], Vec::as_slice) {
                let Some(kind) = kind_of(w.get("kind")) else { continue };
                let Some(id) = w.get("id").and_then(Value::as_str) else { continue };
                let (Some(mx), Some(my)) = (w.get("mx").and_then(Value::as_f64), w.get("my").and_then(Value::as_f64))
                else {
                    continue;
                };
                if !on_map(mx, my) {
                    continue;
                }
                let s64 = |k: &str| w.get(k).and_then(Value::as_str).map(|s| slice_units(s, 64));
                let at = to_number(w.get("at"));
                list.push(Waypoint {
                    id: slice_units(id, 24),
                    kind,
                    name: clean_waypoint_name(&string_of(w.get("name")), "Waypoint"),
                    color: color_id(w.get("color"), kind),
                    mx,
                    my,
                    mine: w.get("mine") != Some(&Value::Bool(false)),
                    by: slice_units(&string_of(w.get("by")), 40),
                    src: s64("src"),
                    at: if at.is_nan() || at == 0.0 { 0.0 } else { at },
                    grp: s64("grp"),
                });
            }
            for id in v.get("follow").and_then(Value::as_array).map_or(&[][..], Vec::as_slice) {
                if let Some(id) = id.as_str() {
                    if list.iter().any(|w| w.id == id) {
                        follow.push(id.to_string());
                    }
                }
            }
        }
        let mut show = [true; 3];
        if let Some(v) = shown.filter(|s| !s.is_empty()).and_then(|s| serde_json::from_str::<Value>(s).ok()) {
            for (i, k) in WAYPOINT_KINDS.iter().enumerate() {
                if let Some(Value::Bool(b)) = v.get(k) {
                    show[i] = *b;
                }
            }
        }
        Waypoints { list, follow, show, groups: [None, None], changed: None }
    }

    /// The word the device keeps for the waypoints.
    pub fn state_word(&self) -> String {
        let list: Vec<Value> = self.list.iter().map(Waypoint::to_json).collect();
        stringify(&json!({ "list": list, "follow": self.follow }))
    }

    /// The word the device keeps for the switches.
    pub fn show_word(&self) -> String {
        stringify(&json!({ "personal": self.show[0], "party": self.show[1], "guild": self.show[2] }))
    }

    /// `waypointById(id)`.
    pub fn by_id(&self, id: &str) -> Option<&Waypoint> {
        self.list.iter().find(|w| w.id == id)
    }

    /// `isWaypointFollowed(id)`.
    pub fn is_followed(&self, id: &str) -> bool {
        self.follow.iter().any(|f| f == id)
    }

    /// `toggleWaypointKind(kind)`: its new state (false for no such kind).
    pub fn toggle_kind(&mut self, kind: &str) -> bool {
        let Some(i) = WAYPOINT_KINDS.iter().position(|k| *k == kind) else { return false };
        self.show[i] = !self.show[i];
        self.changed = Some("show");
        self.show[i]
    }

    /// `shownWaypoints()`: those the switches let the maps draw (a followed one always).
    pub fn shown(&self) -> Vec<&Waypoint> {
        self.list
            .iter()
            .filter(|w| {
                let i = WAYPOINT_KINDS.iter().position(|k| *k == w.kind).unwrap_or(0);
                self.show[i] || self.is_followed(&w.id)
            })
            .collect()
    }

    /// `nextWaypointName()`: the first "Waypoint n" no waypoint wears.
    pub fn next_name(&self) -> String {
        for n in 1..1000 {
            let s = default_name(f64::from(n));
            if !self.list.iter().any(|w| w.name == s) {
                return s;
            }
        }
        "Waypoint".into()
    }

    fn group_of(&self, kind: &str) -> Option<String> {
        match kind {
            "party" => self.groups[0].clone().flatten(),
            "guild" => self.groups[1].clone().flatten(),
            _ => None,
        }
    }

    /// `addWaypoint({ kind, mx, my, name, color, by })`: a waypoint of mine (`id` and `now` the host's), a party's
    /// or guild's said at once; `None` for a point off the world. Answers it and whether it was said (`None` personal).
    #[allow(clippy::too_many_arguments)]
    pub fn add(
        &mut self,
        kind: Option<&str>,
        mx: f64,
        my: f64,
        name: Option<&Value>,
        color: Option<&Value>,
        by: &str,
        id: String,
        now: f64,
        sender: Say,
    ) -> Option<(Waypoint, Option<bool>)> {
        if !on_map(mx, my) {
            return None;
        }
        let k = WAYPOINT_KINDS.into_iter().find(|x| Some(*x) == kind).unwrap_or("personal");
        let own: Vec<String> = self.list.iter().filter(|w| w.kind == k && w.mine).map(|w| w.id.clone()).collect();
        if own.len() >= WAYPOINT_MAX_PER_KIND {
            self.remove(&own[0], true, None);
        }
        let wp = Waypoint {
            id,
            kind: k,
            name: clean_waypoint_name(&string_of(name), &self.next_name()),
            color: color_id(color, k),
            mx,
            my,
            mine: true,
            by: slice_units(by, 40),
            src: None,
            at: now,
            grp: self.group_of(k),
        };
        self.list.push(wp.clone());
        self.changed = Some("add");
        let shared = (k != "personal").then(|| self.share(&wp.id, sender));
        Some((wp, shared))
    }

    /// `renameWaypoint(id, name)`: mine and shared, the channel hears it.
    pub fn rename(&mut self, id: &str, name: &Value, sender: Say) -> bool {
        let Some(w) = self.list.iter_mut().find(|w| w.id == id) else { return false };
        let n = clean_waypoint_name(&string_of(Some(name)), &w.name.clone());
        if n == w.name {
            return true;
        }
        w.name = n.clone();
        self.changed = Some("rename");
        if w.mine && w.kind != "personal" {
            say(w.kind, &["ren", id, &n], sender);
        }
        true
    }

    /// `recolorWaypoint(id, color)`: the same law as a rename.
    pub fn recolor(&mut self, id: &str, color: &Value, sender: Say) -> bool {
        let Some(w) = self.list.iter_mut().find(|w| w.id == id) else { return false };
        let c = color_id(Some(color), w.kind);
        if c == w.color {
            return true;
        }
        w.color = c.clone();
        self.changed = Some("color");
        if w.mine && w.kind != "personal" {
            say(w.kind, &["col", id, &c], sender);
        }
        true
    }

    /// `removeWaypoint(id, { quiet })`: mine and shared, the channel hears it gone unless quiet.
    pub fn remove(&mut self, id: &str, quiet: bool, sender: Say) -> bool {
        let Some(i) = self.list.iter().position(|w| w.id == id) else { return false };
        let w = self.list.remove(i);
        self.follow.retain(|f| f != id);
        self.changed = Some("remove");
        if !quiet && w.mine && w.kind != "personal" {
            say(w.kind, &["del", &w.id], sender);
        }
        true
    }

    /// `setWaypointFollowed(id, on)`.
    pub fn set_followed(&mut self, id: &str, on: bool) -> bool {
        if !self.list.iter().any(|w| w.id == id) {
            return false;
        }
        let has = self.is_followed(id);
        if on && !has {
            self.follow.push(id.into());
        } else if !on && has {
            self.follow.retain(|f| f != id);
        } else {
            return true;
        }
        self.changed = Some("follow");
        true
    }

    /// `shareWaypoint(id)`: say one of mine on its channel again.
    pub fn share(&self, id: &str, sender: Say) -> bool {
        let Some(w) = self.by_id(id).filter(|w| w.mine && w.kind != "personal") else { return false };
        say(w.kind, &["add", &w.id, &wire_num(w.mx), &wire_num(w.my), &w.color, &w.name], sender)
    }

    /// `receiveWaypointLine(line)`: a party or guild line in from the hub (`{ ch, text, id, name, mine }`); true when
    /// it was a waypoint's. `now` the clock for a new one.
    pub fn receive(&mut self, line: &Value, now: f64) -> bool {
        let Some(text) = line.get("text").and_then(Value::as_str).filter(|t| is_waypoint_line(t)) else {
            return false;
        };
        if truthy(line.get("mine")) {
            return true;
        }
        let kind = match line.get("ch").and_then(Value::as_str) {
            Some("party") => "party",
            Some("guild") => "guild",
            _ => return true,
        };
        let Some(d) = decode_waypoint_line(text) else { return true };
        let src = Some(slice_units(&string_of(line.get("id")), 64)).filter(|s| !s.is_empty());
        let have = self.list.iter().position(|w| w.kind == kind && !w.mine && w.id == d.id());
        let foreign = |w: &Waypoint| matches!((&w.src, &src), (Some(a), Some(b)) if a != b);
        if let WireWord::Add { id, mx, my, color, name } = &d {
            match have {
                Some(i) => {
                    if foreign(&self.list[i]) {
                        return true;
                    }
                    let w = &mut self.list[i];
                    w.mx = *mx;
                    w.my = *my;
                    w.color = color.clone();
                    w.name = name.clone();
                    let by = match line.get("name") {
                        None | Some(Value::Null) => w.by.clone(),
                        Some(v) => crate::js::value_to_string(v),
                    };
                    w.by = slice_units(&by, 40);
                }
                None => {
                    let theirs = self.list.iter().position(|w| w.kind == kind && !w.mine);
                    let count = self.list.iter().filter(|w| w.kind == kind && !w.mine).count();
                    if count >= WAYPOINT_MAX_PER_KIND * 2 {
                        if let Some(i) = theirs {
                            self.list.remove(i);
                        }
                    }
                    let grp = self.group_of(kind);
                    self.list.push(Waypoint {
                        id: id.clone(),
                        kind,
                        name: name.clone(),
                        color: color.clone(),
                        mx: *mx,
                        my: *my,
                        mine: false,
                        by: slice_units(&string_of(line.get("name")), 40),
                        src,
                        at: now,
                        grp,
                    });
                }
            }
            self.changed = Some("wire");
            return true;
        }
        let Some(i) = have else { return true };
        if foreign(&self.list[i]) {
            return true;
        }
        match d {
            WireWord::Ren { name, .. } => self.list[i].name = name,
            WireWord::Col { color, .. } => self.list[i].color = color,
            _ => {
                let w = self.list.remove(i);
                self.follow.retain(|f| *f != w.id);
            }
        }
        self.changed = Some("wire");
        true
    }

    /// `syncWaypointGroups(now)`: the host's word on the party (`party`) and guild (`guild`) I stand in now - `None`
    /// not said, `Some(None)` none. Every waypoint of another group goes; one kept from before adopts the group.
    /// Answers how many went.
    pub fn sync_groups(&mut self, party: Option<Option<&str>>, guild: Option<Option<&str>>) -> usize {
        let mut gone = 0;
        let mut moved = false;
        for (gi, kind, now) in [(0, "party", party), (1, "guild", guild)] {
            let Some(now) = now else { continue };
            let g = now.map(|s| slice_units(s, 64));
            if self.groups[gi].as_ref() == Some(&g) {
                continue;
            }
            self.groups[gi] = Some(g.clone());
            let mut i = self.list.len();
            while i > 0 {
                i -= 1;
                let w = &mut self.list[i];
                if w.kind != kind {
                    continue;
                }
                if w.grp.is_none() && g.is_some() {
                    w.grp = g.clone();
                    moved = true;
                    continue;
                }
                if w.grp != g {
                    let w = self.list.remove(i);
                    self.follow.retain(|f| *f != w.id);
                    gone += 1;
                }
            }
        }
        if gone > 0 || moved {
            self.changed = Some("groups");
        }
        gone
    }
}
