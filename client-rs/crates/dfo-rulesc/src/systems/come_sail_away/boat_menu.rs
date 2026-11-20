//! `src/systems/comeSailAway/csaBoatMenu.js`: one menu for a boat. The rows a boat's parts offer (the helm, boarding, the
//! hold, the cabin and its door, packing her up, her style, status and position, and a naval ship's crew and orders),
//! the row the pressed part starts on, the refusals, and which of her trigger parts a press acts through.
//!
//! The scene graph's nodes are the host's: [`boat_triggers`] walks them through closures, and a press hands the chosen
//! node to the host's `activate`.

/// The menu's verbs (`BOAT_VERB`).
pub mod verb {
    pub const HELM: &str = "helm";
    pub const BOARD: &str = "board";
    pub const CARGO: &str = "cargo";
    pub const PACK: &str = "pack";
    pub const VARIANT: &str = "variant";
    pub const STATUS: &str = "status";
    pub const POSITION: &str = "position";
    pub const CREW: &str = "crew";
    pub const ORDERS: &str = "orders";
    pub const COMPANIONS: &str = "companions";
    pub const CABIN: &str = "cabin";
    pub const DOOR: &str = "door";
}

/// A row's label (`BOAT_MENU_TEXT`); `leave` is the helm's while sailing her.
pub fn menu_text(key: &str) -> &'static str {
    match key {
        "helm" => "Take the helm",
        "leave" => "Leave the helm",
        "board" => "Board",
        "cargo" => "Open storage",
        "pack" => "Pick up",
        "variant" => "Change style",
        "status" => "Status",
        "position" => "Position",
        "crew" => "Crew",
        "orders" => "Give orders",
        "companions" => "Companions",
        "cabin" => "Enter cabin",
        "door" => "Open / close door",
        _ => "",
    }
}

/// Why a row is shut (`BOAT_MENU_WHY`).
pub mod why {
    pub const DRIVING: &str = "driving";
    pub const PASSENGERS: &str = "passengers aboard";
    pub const MOORED: &str = "a deed ship stays afloat";
    pub const SAILING: &str = "not at the helm";
    pub const NO_DEED: &str = "the deed is not in your pack";
    pub const TOO_HEAVY: &str = "too heavy to carry";
}

/// The trigger box a verb acts through, and the mode it presses in (`BOAT_VERB_BOX`).
pub fn verb_box(verb: &str) -> Option<(&'static str, Option<&'static str>)> {
    Some(match verb {
        "helm" => ("drive", Some("grab")),
        "pack" => ("drive", Some("steal")),
        "board" => ("board", None),
        "cargo" => ("cargo", None),
        "variant" => ("variant", None),
        "status" => ("status", None),
        "position" => ("position", None),
        "door" => ("door", None),
        _ => return None,
    })
}

/// A boat's trigger nodes by box: each node whose name's model is one of `models` (box, model id), walked depth first
/// as the JS's stack walks it (`boatTriggers`). A later box with the same model id wins.
pub fn boat_triggers<N: Clone, M: PartialEq>(
    root: Option<N>,
    name_model: &dyn Fn(&N) -> Option<M>,
    children: &dyn Fn(&N) -> Vec<N>,
    models: &[(String, M)],
) -> Vec<(String, Vec<N>)> {
    let mut out: Vec<(String, Vec<N>)> = Vec::new();
    let mut stack: Vec<N> = root.into_iter().collect();
    while let Some(n) = stack.pop() {
        let bx = name_model(&n).and_then(|id| models.iter().rev().find(|(_, m)| *m == id).map(|(k, _)| k.clone()));
        if let Some(bx) = bx.filter(|b| !b.is_empty()) {
            match out.iter_mut().find(|o| o.0 == bx) {
                Some(o) => o.1.push(n.clone()),
                None => out.push((bx, vec![n.clone()])),
            }
        }
        stack.extend(children(&n));
    }
    out
}

/// What the menu reads of the boat and the player.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MenuState {
    /// The trigger boxes the boat has.
    pub boxes: Vec<String>,
    pub sailing_this: bool,
    pub aboard: bool,
    pub cabin: bool,
    /// Why the cabin is shut, if it is.
    pub cabin_why: Option<String>,
    pub packable: bool,
    pub passengers: f64,
    pub no_deed: bool,
    pub too_heavy: bool,
    pub variants: bool,
    pub sailing: bool,
    pub naval: bool,
    pub crewed: bool,
    /// None: unset (shown); Some(false) hides the companions' row.
    pub companions: Option<bool>,
}

/// A menu row.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub id: &'static str,
    pub label: &'static str,
    pub disabled: bool,
    pub why: Option<String>,
}

fn row(id: &'static str) -> Row {
    Row { id, label: menu_text(id), disabled: false, why: None }
}

fn shut(id: &'static str, why: &str) -> Row {
    Row { disabled: true, why: Some(why.to_string()), ..row(id) }
}

/// The menu's rows (`boatMenuRows`).
pub fn boat_menu_rows(s: &MenuState) -> Vec<Row> {
    let has = |b: &str| s.boxes.iter().any(|x| x == b);
    let mut rows = Vec::new();
    if has("drive") {
        rows.push(Row { label: menu_text(if s.sailing_this { "leave" } else { "helm" }), ..row(verb::HELM) });
    }
    if has("board") && !s.aboard && !s.sailing_this {
        rows.push(row(verb::BOARD));
    }
    if has("cargo") {
        rows.push(row(verb::CARGO));
    }
    if has("door") && s.cabin {
        rows.push(match s.cabin_why.as_deref().filter(|w| !w.is_empty()) {
            Some(w) => shut(verb::CABIN, w),
            None => row(verb::CABIN),
        });
        rows.push(row(verb::DOOR));
    }
    if has("drive") {
        let w = if !s.packable {
            Some(why::MOORED)
        } else if s.sailing_this {
            Some(why::DRIVING)
        } else if s.passengers > 0.0 {
            Some(why::PASSENGERS)
        } else if s.no_deed {
            Some(why::NO_DEED)
        } else if s.too_heavy {
            Some(why::TOO_HEAVY)
        } else {
            None
        };
        rows.push(match w {
            Some(w) => shut(verb::PACK, w),
            None => row(verb::PACK),
        });
    }
    if has("variant") && s.variants {
        rows.push(if s.sailing { shut(verb::VARIANT, why::SAILING) } else { row(verb::VARIANT) });
    }
    if has("status") {
        rows.push(row(verb::STATUS));
    }
    if has("position") {
        rows.push(row(verb::POSITION));
    }
    if s.naval {
        if s.crewed {
            rows.push(row(verb::CREW));
        }
        rows.push(row(verb::ORDERS));
        if s.crewed && s.companions != Some(false) {
            rows.push(row(verb::COMPANIONS));
        }
    }
    rows
}

/// The row a press on `box` (in `mode`) starts the menu on; -1 when the box's verb has no row (`boatMenuStart`).
pub fn boat_menu_start(bx: Option<&str>, rows: &[Row], mode: Option<&str>) -> i64 {
    let Some(bx) = bx else { return 0 };
    let idx = |v: &str| rows.iter().position(|r| r.id == v).map_or(-1, |i| i as i64);
    if bx == "door" && rows.iter().any(|r| r.id == verb::CABIN) {
        return idx(verb::CABIN);
    }
    let v = if bx == "drive" {
        if mode == Some("steal") {
            verb::PACK
        } else {
            verb::HELM
        }
    } else {
        bx
    };
    idx(v)
}

/// The line a shut row says (`boatMenuRefusal`).
pub fn boat_menu_refusal(w: Option<&str>) -> Option<&'static str> {
    Some(match w? {
        why::DRIVING => "You cannot pack a boat you are driving!",
        why::PASSENGERS => "You cannot pack a boat with passengers aboard!",
        why::MOORED => "A ship from a deed can't be packed. It stays afloat.",
        why::SAILING => "Not while at the helm.",
        why::NO_DEED => "You need the ship's deed in your pack to pick it up.",
        why::TOO_HEAVY => "The ship's parts are too heavy for you to carry.",
        _ => return None,
    })
}

/// The node a verb acts through: the aimed one when it is the verb's box's, else the box's nearest to `at`
/// (`boatVerbNode`).
pub fn boat_verb_node<N: Clone + PartialEq>(
    boxes: &[(String, Vec<N>)],
    verb: &str,
    at: [f64; 3],
    pos_of: &dyn Fn(&N) -> [f64; 3],
    aimed: Option<&N>,
) -> Option<N> {
    let key = verb_box(verb).map_or("", |b| b.0);
    let list = boxes.iter().find(|b| b.0 == key).map(|b| b.1.as_slice()).unwrap_or(&[]);
    if let Some(a) = aimed.filter(|a| list.contains(a)) {
        return Some(a.clone());
    }
    let mut best = None;
    let mut best_d = f64::INFINITY;
    for n in list {
        let p = pos_of(n);
        let d = (p[0] - at[0]) * (p[0] - at[0]) + (p[1] - at[1]) * (p[1] - at[1]) + (p[2] - at[2]) * (p[2] - at[2]);
        if d < best_d {
            best_d = d;
            best = Some(n.clone());
        }
    }
    best
}

/// What a press did (`pressBoatVerb`'s answer).
#[derive(Clone, Debug, PartialEq)]
pub enum Pressed<N> {
    /// Out of reach.
    Far,
    /// No such row, or no part to act through.
    None,
    /// A shut row: its line, if it has one.
    Refused(Option<&'static str>),
    /// The host activates this box's model through `node`, in `mode`.
    Pressed { bx: &'static str, node: N, mode: Option<String> },
}

impl<N> Pressed<N> {
    /// The JS's word.
    pub fn word(&self) -> &'static str {
        match self {
            Pressed::Far => "far",
            Pressed::None => "none",
            Pressed::Refused(_) => "refused",
            Pressed::Pressed { .. } => "pressed",
        }
    }
}

/// A row pressed (`pressBoatVerb`): out of reach, none, refused (with its line), or the part to activate. The host says
/// the line and activates `models[bx]` through the node, as the JS's `say` and `activate` do.
#[allow(clippy::too_many_arguments)]
pub fn press_boat_verb<N: Clone + PartialEq>(
    distance: f64,
    reach: f64,
    rows: &[Row],
    verb: &str,
    boxes: &[(String, Vec<N>)],
    at: [f64; 3],
    pos_of: &dyn Fn(&N) -> [f64; 3],
    aimed: Option<&N>,
    mode: Option<&str>,
) -> Pressed<N> {
    if !(distance <= reach) {
        return Pressed::Far;
    }
    let Some(r) = rows.iter().find(|r| r.id == verb) else { return Pressed::None };
    if r.disabled {
        return Pressed::Refused(boat_menu_refusal(r.why.as_deref()));
    }
    let how = verb_box(r.id);
    let node = boat_verb_node(boxes, r.id, at, pos_of, aimed);
    match (how, node) {
        (Some((bx, m)), Some(node)) => {
            Pressed::Pressed { bx, node, mode: m.map(str::to_string).or_else(|| mode.map(str::to_string)) }
        }
        _ => Pressed::None,
    }
}
