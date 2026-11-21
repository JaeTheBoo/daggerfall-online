//! What the crosshair is on, as a record: src/systems/worldHover.js.
//!
//! The activation race decides who won the pick; this decides what the winner is called. The frame (`HoverFrame`)
//! is what the plaque paints, the selection fold (`next_selection`) is quick loot's highlight, and the window
//! (`plaque_window`) is the rows the plaque draws of a long pile. A pile row's name, tier and owner are the item
//! rules' (src/systems/item/itemInfo.js itemNameParts, src/systems/loot/lootRarity.js rarityAttr, src/systems/roomLoot.js isPersonalLoot): the host hands them
//! in as a `RowOf`.

use serde_json::Value;

use crate::js::{number_to_string, strict_eq, template_string, to_number, truthy};

/// `HOVER_MAX`: how many rows the plaque shows at once.
pub const HOVER_MAX: usize = 6;
/// `ITEMISED_KEYS`: the activation keys whose plaque lists a pile.
pub const ITEMISED_KEYS: [&str; 8] =
    ["loot:", "corpse:", "droppedLoot:", "foeCorpse:", "guardCorpse:", "dwFish:", "spoil:", "delve:"];
/// `PREVIEW_KEYS`: the keys that list what they hold when the reader has it.
pub const PREVIEW_KEYS: [&str; 2] = ["container:", "decor:"];

/// `keyItemises`.
pub fn key_itemises(key: &Value) -> bool {
    key.as_str().is_some_and(|k| ITEMISED_KEYS.iter().any(|p| k.starts_with(p)))
}

/// `keyPreviews`.
pub fn key_previews(key: &Value) -> bool {
    key.as_str().is_some_and(|k| PREVIEW_KEYS.iter().any(|p| k.starts_with(p)))
}

/// The pick (`pickActivatableHit`'s answer): its key, how far, and how far it may reach.
#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub key: Value,
    pub distance: f64,
    pub reach: f64,
}

/// A verb a namer offers (ACT-MENU).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HoverAction {
    /// `Value::Null` is no id: the verb is not listed.
    pub id: Value,
    pub label: String,
    pub disabled: bool,
    /// Why a disabled verb is refused; `Some("")` when its label already says it.
    pub why: Option<String>,
}

/// A namer's answer for a key.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Named {
    pub title: String,
    pub subs: Vec<String>,
    pub tone: Option<String>,
    pub unlisted: bool,
    /// None when the namer answered no `actions` array.
    pub actions: Option<Vec<HoverAction>>,
    pub actions_unlit: bool,
    pub actions_start: Option<f64>,
    pub renown: Option<f64>,
}

/// What a pile row shows of an item: the long name's name part, the tier attribute, and whether it is this
/// player's own.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ItemRow {
    pub name: String,
    pub rarity: Option<String>,
    pub mine: bool,
}

/// The item rules a pile's rows read.
pub type RowOf<'a> = &'a dyn Fn(&Value) -> ItemRow;

/// A row of a frame: a pile's item, or a verb (`action` holds its id and whether it is refused).
#[derive(Debug, Clone, PartialEq)]
pub struct HoverRow {
    pub name: String,
    pub stack: f64,
    pub rarity: Option<String>,
    pub mine: bool,
    pub item: Option<Value>,
    pub action: Option<(Value, bool)>,
}

impl HoverRow {
    fn id(&self) -> Option<&Value> {
        self.action.as_ref().map(|a| &a.0).filter(|v| !v.is_null())
    }
}

/// The frame's kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameKind {
    Name,
    Items,
    Actions,
}

impl FrameKind {
    pub fn word(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Items => "items",
            Self::Actions => "actions",
        }
    }
}

/// THE FRAME: one record, and the draw paints exactly what is in it.
#[derive(Debug, Clone, PartialEq)]
pub struct HoverFrame {
    pub key: Value,
    pub kind: FrameKind,
    pub title: String,
    pub subs: Vec<String>,
    pub rows: Vec<HoverRow>,
    /// The rows left out below; a window lit past the pile's end counts it negative, as the JS does.
    pub rest: i64,
    pub empty: bool,
    pub tone: Option<String>,
    /// A house container's glance: quick loot lights no row on it.
    pub preview: bool,
    pub renown: Option<f64>,
    pub start_unlit: bool,
    pub start_row: Option<usize>,
    /// The window's rows above the drawn ones (`plaque_window`).
    pub above: Option<usize>,
}

impl HoverFrame {
    fn new(key: &Value, kind: FrameKind, n: &Named) -> Self {
        HoverFrame {
            key: key.clone(),
            kind,
            title: n.title.clone(),
            subs: n.subs.clone(),
            rows: Vec::new(),
            rest: 0,
            empty: false,
            tone: n.tone.clone().filter(|t| !t.is_empty()),
            preview: false,
            renown: None,
            start_unlit: false,
            start_row: None,
            above: None,
        }
    }
}

/// `hoverItems`: the pile's items with the holes left out.
pub fn hover_items(items: Option<&[Value]>) -> Vec<&Value> {
    items.unwrap_or_default().iter().filter(|v| truthy(Some(v))).collect()
}

/// `hoverItemAt`: which item row `row` is (bounded by `max` and the pile), or None.
pub fn hover_item_at(items: Option<&[Value]>, row: f64, max: f64) -> Option<&Value> {
    if row.fract() != 0.0 || !row.is_finite() || row < 0.0 || row >= max {
        return None;
    }
    hover_items(items).get(row as usize).copied()
}

/// `hoverLines`: a pile's rows, the first `max` shown and the rest counted.
pub fn hover_lines(items: Option<&[Value]>, max: usize, row_of: RowOf<'_>) -> (Vec<HoverRow>, usize, bool) {
    let rows: Vec<HoverRow> = hover_items(items)
        .into_iter()
        .map(|it| {
            let r = row_of(it);
            let count = it.get("stackCount");
            let stack = if count.is_none_or(Value::is_null) { 1.0 } else { to_number(count) };
            HoverRow {
                name: if r.name.is_empty() { "Something".into() } else { r.name },
                stack: if stack > 1.0 { stack } else { 0.0 },
                rarity: r.rarity,
                mine: r.mine,
                item: Some(it.clone()),
                action: None,
            }
        })
        .collect();
    let total = rows.len();
    let shown: Vec<HoverRow> = rows.into_iter().take(max).collect();
    let rest = total - shown.len();
    (shown, rest, total == 0)
}

/// `composeActivationTargets`: the scene's own targets, then each registered family's.
pub fn compose_activation_targets<T>(own: Vec<T>, producers: &mut [&mut dyn FnMut() -> Option<Vec<T>>]) -> Vec<T> {
    let mut out = own;
    for p in producers.iter_mut() {
        out.extend(p().unwrap_or_default());
    }
    out
}

// `composeNamer` / `composeContents` (first reader with an answer wins) are `iter().find_map` over the host's readers.

/// The host's namer for a key (`name(key, hit)`).
pub type NameFn<'a> = &'a mut dyn FnMut(&Value, &Hit) -> Option<Named>;
/// The host's contents reader for a key (`contents(key)`): None when it has no list.
pub type ContentsFn<'a> = &'a mut dyn FnMut(&Value) -> Option<Vec<Value>>;

fn has_verbs(n: &Named) -> bool {
    n.actions.as_ref().is_some_and(|a| a.iter().any(|a| !a.id.is_null() && !a.label.is_empty()))
}

/// `resolveHover`: pick + namer -> frame, or None for "the crosshair is on nothing".
pub fn resolve_hover(
    hit: Option<&Hit>,
    mut name: Option<NameFn<'_>>,
    mut contents: Option<ContentsFn<'_>>,
    row_of: RowOf<'_>,
) -> Option<HoverFrame> {
    let hit = hit?;
    if hit.distance.partial_cmp(&hit.reach).is_none_or(|o| o.is_gt()) {
        return None;
    }
    let key = &hit.key;
    if key.is_null() {
        return None;
    }
    let named = |name: &mut Option<NameFn<'_>>| name.as_mut().and_then(|f| f(key, hit));
    let held = |contents: &mut Option<ContentsFn<'_>>| contents.as_mut().and_then(|f| f(key));
    if key_previews(key) && !key_itemises(key) {
        if let Some(n) = named(&mut name).filter(|n| !n.title.is_empty() && !has_verbs(n)) {
            let mut f = HoverFrame::new(key, FrameKind::Name, &n);
            if let Some(h) = held(&mut contents) {
                let (rows, rest, empty) = hover_lines(Some(&h), usize::MAX, row_of);
                f.kind = FrameKind::Items;
                (f.rows, f.rest, f.empty, f.preview) = (rows, rest as i64, empty, true);
            }
            return Some(f);
        }
    }
    if key_itemises(key) {
        let n = named(&mut name).filter(|n| !n.title.is_empty())?;
        if n.unlisted {
            return Some(HoverFrame::new(key, FrameKind::Name, &n));
        }
        let h = held(&mut contents);
        let (rows, rest, empty) = hover_lines(h.as_deref(), usize::MAX, row_of);
        let mut f = HoverFrame::new(key, FrameKind::Items, &n);
        f.tone = None;
        (f.rows, f.rest, f.empty) = (rows, rest as i64, empty);
        return Some(f);
    }
    let n = named(&mut name).filter(|n| !n.title.is_empty())?;
    let acts: Vec<&HoverAction> =
        n.actions.iter().flatten().filter(|a| !a.id.is_null() && !a.label.is_empty()).collect();
    let renown = n.renown.filter(|r| r.fract() == 0.0 && r.abs() <= 9_007_199_254_740_991.0 && *r > 0.0);
    if !acts.is_empty() {
        let mut f = HoverFrame::new(key, FrameKind::Actions, &n);
        f.tone = None;
        if key.as_str().is_some_and(|k| k.starts_with("decor:") || k.starts_with("container:")) {
            if let Some(h) = held(&mut contents) {
                push_held(&mut f.subs, &h);
            }
        }
        f.rows = acts
            .iter()
            .map(|a| HoverRow {
                name: match (a.disabled, a.why.as_deref()) {
                    (false, _) => a.label.clone(),
                    (true, Some("")) => a.label.clone(),
                    (true, why) => format!("{} ({})", a.label, why.unwrap_or("not now")),
                },
                stack: 0.0,
                rarity: None,
                mine: false,
                item: None,
                action: Some((a.id.clone(), a.disabled)),
            })
            .collect();
        if n.actions_unlit {
            f.start_unlit = true;
        } else if let Some(s) = n.actions_start.filter(|s| s.fract() == 0.0 && *s > 0.0 && *s < acts.len() as f64) {
            f.start_row = Some(s as usize);
        }
        f.renown = renown;
        return Some(f);
    }
    let mut f = HoverFrame::new(key, FrameKind::Name, &n);
    f.renown = renown;
    Some(f)
}

/// A decorated hall's goods under its title: up to six, then "...".
fn push_held(subs: &mut Vec<String>, held: &[Value]) {
    if held.is_empty() {
        subs.push("Empty".into());
        return;
    }
    let mut n = 0;
    for it in held {
        if n == 6 {
            subs.push("...".into());
            break;
        }
        let label = match it {
            Value::String(s) => Some(s.clone()),
            _ => ["shortName", "name"]
                .iter()
                .map(|k| it.get(k))
                .find(|v| truthy(*v))
                .flatten()
                .map(|v| template_string(Some(v))),
        };
        let Some(label) = label.filter(|l| !l.is_empty()) else { continue };
        let count = it.get("stackCount");
        subs.push(if to_number(count) > 1.0 { format!("{label} x{}", template_string(count)) } else { label });
        n += 1;
    }
}

/// Quick loot's highlight: the frame's key, the lit row (-1 is none lit), and the lit verb's id.
#[derive(Debug, Clone, PartialEq)]
pub struct Selection {
    pub key: Value,
    pub row: i64,
    pub id: Option<Value>,
}

/// `nextSelection`: what is selected now, from last frame's selection, this frame and the wheel's nudge.
pub fn next_selection(prev: Option<&Selection>, frame: Option<&HoverFrame>, delta: f64) -> Option<Selection> {
    let frame = frame?;
    let rows = frame.rows.len() as i64;
    if rows == 0 {
        return None;
    }
    let d = if delta.is_finite() { delta.trunc() as i64 } else { 0 };
    let floor = if frame.start_unlit { -1 } else { 0 };
    let start = frame.start_row.map(|s| s as i64).filter(|s| *s < rows).unwrap_or(floor);
    let mut row = start;
    if let Some(p) = prev.filter(|p| strict_eq(Some(&p.key), Some(&frame.key))) {
        let at =
            p.id.as_ref()
                .and_then(|id| frame.rows.iter().position(|r| r.id().is_some_and(|rid| strict_eq(Some(rid), Some(id)))))
                .map_or(-1, |i| i as i64);
        row = if p.id.is_some() && at < 0 {
            start
        } else {
            floor.max((rows - 1).min(if at >= 0 { at } else { p.row }.saturating_add(d)))
        };
    }
    let id = usize::try_from(row).ok().and_then(|r| frame.rows.get(r)).and_then(HoverRow::id).cloned();
    Some(Selection { key: frame.key.clone(), row, id })
}

/// `selectedRow`: the selected row, or -1 when this frame is not the selection's.
pub fn selected_row(sel: Option<&Selection>, frame: Option<&HoverFrame>) -> i64 {
    match (sel, frame) {
        (Some(s), Some(f)) if strict_eq(Some(&s.key), Some(&f.key)) && s.row >= 0 && s.row < f.rows.len() as i64 => {
            s.row
        }
        _ => -1,
    }
}

/// `plaqueWindow`: the `max` rows of an itemised frame that keep row `lit` in view, from last window's top
/// `from`. Answers the drawn frame (None: the frame is drawn whole, as it is) and its top.
pub fn plaque_window(f: Option<&HoverFrame>, lit: i64, from: f64, max: usize) -> (Option<HoverFrame>, usize) {
    let Some(f) = f.filter(|f| f.kind == FrameKind::Items && f.rows.len() > max) else { return (None, 0) };
    let n = f.rows.len();
    let from = if from.fract() == 0.0 { from } else { 0.0 };
    let mut top = from.min((n - max) as f64).max(0.0) as usize;
    if lit >= 0 && (lit as usize) < top {
        top = lit as usize;
    } else if lit >= (top + max) as i64 {
        top = lit as usize - max + 1;
    }
    let mut w = f.clone();
    w.rows = f.rows.iter().skip(top).take(max).cloned().collect();
    w.above = Some(top);
    w.rest = n as i64 - top as i64 - max as i64 + f.rest;
    (Some(w), top)
}

/// `frameSignature`: what "changed" means to the plaque's repaint guard.
pub fn frame_signature(f: Option<&HoverFrame>) -> Option<String> {
    let f = f?;
    let rows: Vec<String> = f
        .rows
        .iter()
        .map(|r| {
            format!(
                "{}\u{2}{}\u{2}{}{}",
                r.name,
                number_to_string(r.stack),
                r.rarity.as_deref().unwrap_or(""),
                if r.mine { "\u{2}m" } else { "" }
            )
        })
        .collect();
    Some(format!(
        "{}|{}|{}|{}|{}|{}|{}|{}{}",
        template_string(Some(&f.key)),
        f.kind.word(),
        f.renown.map(number_to_string).unwrap_or_default(),
        f.title,
        f.subs.join("\u{1f}"),
        rows.join("\u{1f}"),
        f.rest,
        if f.empty { "e" } else { "" },
        f.tone.as_ref().map(|t| format!("|{t}")).unwrap_or_default()
    ))
}
