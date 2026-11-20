//! My tamed dragon's keep (`src/systems/dragon/dragonKeep.js`): where it is (ridden, waiting, away), its name, its
//! saddlebags, a call's and a sending's flight drawn from its age, and the keep's, care's and card's words.

use serde_json::{json, Value};

use crate::raid::util::{fill, js_trim, utf16_cut, utf16_len, Arg};

pub const DRAGON_RIDDEN: &str = "ridden";
pub const DRAGON_WAITING: &str = "waiting";
pub const DRAGON_AWAY: &str = "away";
pub const DRAGON_NAME_MAX: usize = 31;
pub const DRAGON_WAIT_BACK_M: f64 = 7.0;
pub const DRAGON_NEAR_M: f64 = 9.0;
pub const DRAGON_COME_FROM_M: f64 = 320.0;
pub const DRAGON_COME_UP_M: f64 = 120.0;
pub const DRAGON_COME_MS: f64 = 7000.0;
pub const DRAGON_LEAVE_MS: f64 = 6000.0;
pub const DRAGON_BAGS_KG: f64 = 1000.0;

/// `normalizeDragonName`: trimmed, no control characters, at most DRAGON_NAME_MAX.
pub fn normalize_dragon_name(s: Option<&str>) -> String {
    let Some(s) = s else { return String::new() };
    let kept: String = s.chars().filter(|&c| !(c <= '\u{1f}' || c == '\u{7f}')).collect();
    let v = js_trim(&kept);
    if utf16_len(v) > DRAGON_NAME_MAX {
        js_trim(&utf16_cut(v, DRAGON_NAME_MAX)).to_string()
    } else {
        v.to_string()
    }
}

/// A flight in or out, from `at` (ms).
#[derive(Clone, Debug, PartialEq)]
pub struct KeepFlight {
    pub kind: String,
    pub at: f64,
}

/// The keep: where it is, its spot (native) and facing, its name, its bags, whether it was the last mount ridden, and
/// its flight (never saved).
#[derive(Clone, Debug, PartialEq)]
pub struct DragonKeep {
    pub where_: String,
    pub nx: f64,
    pub nz: f64,
    pub yaw: f64,
    pub name: String,
    pub bags: Vec<Value>,
    pub last: bool,
    pub flight: Option<KeepFlight>,
}

impl DragonKeep {
    /// `freshDragonKeep`: away, nameless, its bags empty.
    pub fn fresh() -> Self {
        DragonKeep {
            where_: DRAGON_AWAY.into(),
            nx: 0.0,
            nz: 0.0,
            yaw: 0.0,
            name: String::new(),
            bags: Vec::new(),
            last: false,
            flight: None,
        }
    }
    /// `dragonKeepRestored`: a keep read off a save, made whole; each piece through `item_in`.
    pub fn restored(raw: &Value, item_in: &dyn Fn(&Value) -> Value) -> Self {
        let mut k = Self::fresh();
        if !raw.is_object() {
            return k;
        }
        let finite = |key: &str| raw.get(key).and_then(Value::as_f64).filter(|x| x.is_finite());
        let w = raw
            .get("where")
            .and_then(Value::as_str)
            .filter(|w| [DRAGON_RIDDEN, DRAGON_WAITING, DRAGON_AWAY].contains(w));
        let w = w.unwrap_or(DRAGON_AWAY);
        let placed = finite("nx").is_some() && finite("nz").is_some();
        k.where_ = if w == DRAGON_WAITING && !placed { DRAGON_AWAY } else { w }.into();
        if placed {
            k.nx = finite("nx").unwrap_or(0.0);
            k.nz = finite("nz").unwrap_or(0.0);
        }
        if let Some(y) = finite("yaw") {
            k.yaw = y;
        }
        k.name = normalize_dragon_name(raw.get("name").and_then(Value::as_str));
        k.bags = raw
            .get("bags")
            .and_then(Value::as_array)
            .map(|b| b.iter().filter(|it| it.is_object()).map(item_in).collect())
            .unwrap_or_default();
        k.last = raw.get("last") == Some(&Value::Bool(true));
        k
    }
    /// `dragonKeepSaved`: the keep as a save writes it, never its flight.
    pub fn saved(&self) -> Value {
        json!({ "where": self.where_, "nx": self.nx, "nz": self.nz, "yaw": self.yaw, "name": self.name, "bags": self.bags, "last": self.last })
    }
    /// The keep with its flight (`null` for none).
    pub fn to_json(&self) -> Value {
        let mut v = self.saved();
        v["flight"] = self.flight.as_ref().map_or(Value::Null, |f| json!({ "kind": f.kind, "at": f.at }));
        v
    }

    /// `keepRidden`: mounted, and the last mount.
    pub fn ridden(&self) -> Self {
        DragonKeep { where_: DRAGON_RIDDEN.into(), flight: None, last: true, ..self.clone() }
    }
    /// `keepLeft`: off its back, waiting at `nx, nz` facing `yaw`.
    pub fn left(&self, nx: f64, nz: f64, yaw: f64) -> Self {
        DragonKeep { where_: DRAGON_WAITING.into(), nx, nz, yaw, flight: None, ..self.clone() }
    }
    /// `keepCalled`: it flies in to wait at `nx, nz` facing `yaw`, from `at` (ms).
    pub fn called(&self, nx: f64, nz: f64, yaw: f64, at: f64) -> Self {
        DragonKeep {
            where_: DRAGON_WAITING.into(),
            nx,
            nz,
            yaw,
            flight: Some(KeepFlight { kind: "in".into(), at }),
            ..self.clone()
        }
    }
    /// `keepSentAway`: it climbs off from `at`.
    pub fn sent_away(&self, at: f64) -> Self {
        DragonKeep { where_: DRAGON_AWAY.into(), flight: Some(KeepFlight { kind: "out".into(), at }), ..self.clone() }
    }
    /// `keepNotLast`: another mount ridden.
    pub fn not_last(&self) -> Self {
        DragonKeep { last: false, ..self.clone() }
    }
}

fn ease(x: f64) -> f64 {
    x * x * (3.0 - 2.0 * x)
}

/// A flight's shape from the spot: metres behind it along its facing, metres up, and whether it moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlightShape {
    pub back: f64,
    pub up: f64,
    pub moving: bool,
}

/// `keepFlightAt`: a flight's shape `age` ms into it, None when it is over.
pub fn keep_flight_at(kind: &str, age: f64) -> Option<FlightShape> {
    use crate::js::JsMath;
    // `** 2` is V8's pow, which can land a last bit apart from x * x
    use dfo_motor::camera::pow;
    if kind == "in" && age < DRAGON_COME_MS {
        let e = ease(0f64.js_max(age / DRAGON_COME_MS));
        return Some(FlightShape {
            back: DRAGON_COME_FROM_M * (1.0 - e),
            up: DRAGON_COME_UP_M * pow(1.0 - e, 2.0),
            moving: true,
        });
    }
    if kind == "out" && age < DRAGON_LEAVE_MS {
        let e = pow(0f64.js_max(age / DRAGON_LEAVE_MS), 2.0);
        return Some(FlightShape { back: -DRAGON_COME_FROM_M * e, up: DRAGON_COME_UP_M * e, moving: true });
    }
    None
}

/// Where it shows at `at`: its shape, the flight's kind and age.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub shape: FlightShape,
    pub kind: Option<String>,
    pub age: f64,
}

/// `keepShownAt`: where it shows at `at` (ms), None where nothing shows (ridden, or away and gone).
pub fn keep_shown_at(k: Option<&DragonKeep>, at: f64) -> Option<Shown> {
    let k = k.filter(|k| k.where_ == DRAGON_WAITING || k.where_ == DRAGON_AWAY)?;
    let age = k.flight.as_ref().map_or(f64::INFINITY, |f| at - f.at);
    let fl = k.flight.as_ref().and_then(|f| keep_flight_at(&f.kind, age));
    let kind = k.flight.as_ref().map(|f| f.kind.as_str());
    if k.where_ == DRAGON_WAITING {
        return Some(match (fl, kind) {
            (Some(shape), Some("in")) => Shown { shape, kind: Some("in".into()), age },
            _ => Shown { shape: FlightShape { back: 0.0, up: 0.0, moving: false }, kind: None, age: 0.0 },
        });
    }
    match (fl, kind) {
        (Some(shape), Some("out")) => Some(Shown { shape, kind: Some("out".into()), age }),
        _ => None,
    }
}
/// `keepComing`: still in the air on its way in at `at`.
pub fn keep_coming(k: Option<&DragonKeep>, at: f64) -> bool {
    k.is_some_and(|k| {
        k.where_ == DRAGON_WAITING && k.flight.as_ref().is_some_and(|f| f.kind == "in" && at - f.at < DRAGON_COME_MS)
    })
}

/// `dragonKeepName`: its name, or "Your dragon".
pub fn dragon_keep_name(name: Option<&str>) -> String {
    let n = normalize_dragon_name(name);
    if n.is_empty() {
        "Your dragon".into()
    } else {
        n
    }
}

/// `DRAGON_KEEP_TEXT`: the keep's words - a line with `{name}` takes the name.
pub fn dragon_keep_text(key: &str, name: &str) -> String {
    let p = match key {
        "coming" => "{name} is coming.",
        "here" => "{name} is already here.",
        "riding" => "You are riding {name}.",
        "outdoors" => "You can only call your dragon outdoors.",
        "aboard" => "Your dragon cannot land on a ship.",
        "none" => "You have no dragon.",
        "away" => "{name} flies off.",
        "alreadyAway" => "{name} is not here to send away.",
        "dismount" => "Get down from {name} first.",
        "named" => "Your dragon is called {name}.",
        "nameless" => "Your dragon has no name. Give it one.",
        "nameLabel" => "Name your dragon:",
        "tooFar" => "Go closer to {name}.",
        "bags" => "Saddlebags",
        "bagsOf" => "{name}'s saddlebags",
        _ => "",
    };
    fill(p, &[("name", name.into())])
}

/// `DRAGON_CARE_TEXT`: its care's words - `n` the flasks or the food for the lines that count.
pub fn dragon_care_text(key: &str, n: f64) -> String {
    let p = match key {
        "winded" => "Your dragon is winded. It will not gallop or take off until it has its breath back.",
        "rested" => "Your dragon has its breath back.",
        "hungry" => "Your dragon is hungry.",
        "starving" => "Your dragon is too weak to gallop. Feed it Dwarven Oil.",
        "ateOnTheRoad" => {
            return if n.abs() == 1.0 {
                "Your dragon drank a flask of Dwarven Oil from your packs.".into()
            } else {
                format!("Your dragon drank {} flasks of Dwarven Oil from your packs.", crate::js::num_str(n))
            }
        }
        "none" => "You have no dragon.",
        "notHere" => "Your dragon is not here to feed.",
        "yourDragon" => "Your dragon",
        "feed" => "Feed Dwarven Oil ({n})",
        "feedTip" => "A flask of Dwarven Oil, a day's food",
        "full" => "It is not hungry",
        "breath" => "Breath",
        "windedLine" => "Winded. It will not gallop or take off until it has its breath back.",
        "stats" => "Stats",
        _ => "",
    };
    fill(p, &[("n", Arg::N(n))])
}

/// `DRAGON_KEEP_ROWS`: the plaque's verbs over my waiting dragon.
pub fn dragon_keep_row(key: &str) -> &'static str {
    match key {
        "ride" => "Ride",
        "bags" => "Open the saddlebags",
        "away" => "Send away",
        "name" => "Name",
        _ => "",
    }
}

/// `DRAGON_KEEP_CARD`: the Stable page's card - `far` the metres to it for the waiting line, `b` the look.
pub fn dragon_keep_card(key: &str, far: Option<f64>, b: bool) -> String {
    match key {
        "riding" => "Riding".into(),
        "ridingLine" => "You are on its back.".into(),
        "coming" => "Coming".into(),
        "comingLine" => "It is flying to your side.".into(),
        "waiting" => "Waiting".into(),
        "waitingLine" => match far {
            None => "Waiting where you left it.".into(),
            Some(f) => fill("Waiting where you left it, {far} m away.", &[("far", f.into())]),
        },
        "away" => "Away".into(),
        "awayLine" => "Away. Call it, and it flies to your side.".into(),
        "call" => "Call".into(),
        "sendAway" => dragon_keep_row("away").into(),
        "bags" => dragon_keep_row("bags").into(),
        "rename" => "Rename dragon".into(),
        "field" => "Your dragon's name".into(),
        "setName" => dragon_keep_row("name").into(),
        "keepName" => "Keep".into(),
        "load" => dragon_keep_text("bags", ""),
        "look" => {
            if b { "An Aetherbright, blue as aetherium." } else { "Brass and copper, made by the Dwemer." }.into()
        }
        "foot" => {
            "Your dragon waits where you leave it. Call it from anywhere outdoors, and it flies to your side.".into()
        }
        _ => String::new(),
    }
}

/// A keep's model as the card reads it.
#[derive(Clone, Debug, Default)]
pub struct CardModel {
    pub where_: String,
    pub coming: bool,
    pub far: Option<f64>,
}
/// `dragonCardWords`: the card's chip, its tone and its line.
pub fn dragon_card_words(m: Option<&CardModel>) -> Option<(String, &'static str, String)> {
    let m = m?;
    let card = |k: &str| dragon_keep_card(k, m.far, false);
    Some(if m.where_ == DRAGON_RIDDEN {
        (card("riding"), "", card("ridingLine"))
    } else if m.coming {
        (card("coming"), "", card("comingLine"))
    } else if m.where_ == DRAGON_WAITING {
        (card("waiting"), "is-away", card("waitingLine"))
    } else {
        (card("away"), "is-away", card("awayLine"))
    })
}

/// What the host says now about a call.
#[derive(Clone, Copy, Debug, Default)]
pub struct CallState {
    pub outdoors: bool,
    pub aboard: bool,
    pub riding: bool,
    pub near: bool,
}
/// `dragonCallRefusal`: why a call is refused, or None.
pub fn dragon_call_refusal(name: Option<&str>, s: CallState) -> Option<String> {
    let name = dragon_keep_name(name);
    if !s.outdoors {
        return Some(dragon_keep_text("outdoors", &name));
    }
    if s.aboard {
        return Some(dragon_keep_text("aboard", &name));
    }
    if s.riding {
        return Some(dragon_keep_text("riding", &name));
    }
    if s.near {
        return Some(dragon_keep_text("here", &name));
    }
    None
}
