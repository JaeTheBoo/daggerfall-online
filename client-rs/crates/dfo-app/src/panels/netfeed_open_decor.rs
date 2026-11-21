//! The decorator's Catalogue, Your things, Built in and Exterior views online (decorTool.js stateFor: `entries`,
//! ownEntries, baseRows, `paint`), over whatever DecorState the account rows gave (the placed pieces, the rent).

use std::sync::{Arc, Mutex};

use dfo_tail::decor::catalogue::{decor_kind_word, decor_room_entries, decor_what_kind};
use dfo_tail::decor::furnish::{decor_descriptor_of, DECOR_OWN_NEVER_GROUPS};
use dfo_ui_systems::decor::{
    decor_base_sub, decor_why_not, DecorMode, DecorRow, DecorSide, DecorState, DecorTabs, DECOR_MOUNT_LINE,
    DECOR_OWN_LINE,
};
use serde_json::{json, Value};

use dfo_net::intent::NetWorld;

use super::netfeed::PaneRows;
use super::Feed;

/// One own item that can stand (or hang) in a room.
struct OwnRow {
    name: String,
    count: i64,
    mount: bool,
}

/// One of the room's own pieces (decorBase.js), by its base key.
#[derive(Clone)]
struct BaseRow {
    key: String,
    shape: Value,
}

struct Views {
    inner: Option<Box<dyn DecorState>>,
    cat: Arc<Vec<Value>>,
    ready: bool,
    gold: i64,
    placed: i64,
    own: Vec<OwnRow>,
    base: Vec<BaseRow>,
    hidden: Vec<String>,
    look: Option<Value>,
}

/// decorItems.js decorOwnEntry over the pack: what stands (decorStandOf) or hangs (decorMountOf).
// shortcut: decorItemFlat's picture, the Materials Bag, pack-only pieces, summoned items and maps are not tested; a
// piece with a descriptor counts. Upgrade when dfo-items carries the pack picture and the bag flags.
fn own_rows(entity: Option<&Value>) -> Vec<OwnRow> {
    let items = entity.and_then(|e| e.get("items")).and_then(Value::as_array);
    let on = |i: &Value, k: &str| i.get(k).is_some_and(|v| !v.is_null() && v != &Value::Bool(false));
    items
        .into_iter()
        .flatten()
        .filter(|i| !on(i, "questItem") && !on(i, "equipSlot"))
        .filter_map(|i| {
            let group = i.get("group").and_then(Value::as_str).unwrap_or("");
            let mount = matches!(group, "Weapons" | "Armor");
            if (DECOR_OWN_NEVER_GROUPS.contains(&group) && !mount) || decor_descriptor_of(Some(i)).is_none() {
                return None;
            }
            let name = i.get("name").and_then(Value::as_str).unwrap_or("Item").to_string();
            Some(OwnRow { name, count: i.get("stackCount").and_then(Value::as_i64).unwrap_or(1), mount })
        })
        .collect()
}

/// interiorContext.js's base keys for a room: each prop model (`m<placement>:<model>`) and flat (`f<flat>:<a>.<r>`).
// shortcut: the placement and flat indices are the block's record indices (the JS counts the placements it stood,
// after the bad-model skips); the eye's distance and the room's swing doors are not read. Upgrade when the interior
// host keeps its layout's keys.
fn base_rows(room: Option<&(String, u32)>) -> Vec<BaseRow> {
    type Held = Option<((String, u32), Vec<BaseRow>)>;
    static HELD: Mutex<Held> = Mutex::new(None);
    let Some(room) = room else { return Vec::new() };
    let mut held = HELD.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((r, rows)) = held.as_ref() {
        if r == room {
            return rows.clone();
        }
    }
    let read = || -> Option<Vec<BaseRow>> {
        let a = dfo_assets::arena2_path()?;
        let bytes = dfo_scene::build::read_arena2(&a, "BLOCKS.BSA").ok()?;
        let file = dfo_assets::blocks::BlocksFile::new(&bytes).ok()?;
        let b = file.block_by_name(&room.0).ok()?;
        let i = &b.rmb_block?.sub_records.into_iter().nth(room.1 as usize)?.interior;
        let mut out = Vec::new();
        for (n, m) in i.block3d_object_records.iter().enumerate() {
            if m.object_type == 3 && m.model_id_num > 0 && m.model_id_num != 41409 {
                let key = format!("m{n}:{}", m.model_id_num);
                out.push(BaseRow { key, shape: json!({ "model": m.model_id_num }) });
            }
        }
        for (n, f) in i.block_flat_object_records.iter().enumerate().filter(|(_, f)| f.texture_archive != 199) {
            let key = format!("f{n}:{}.{}", f.texture_archive, f.texture_record);
            out.push(BaseRow { key, shape: json!({ "flat": [f.texture_archive, f.texture_record] }) });
        }
        Some(out)
    };
    let rows = read().unwrap_or_default();
    *held = Some((room.clone(), rows.clone()));
    rows
}

impl Views {
    fn offered(&self) -> Vec<&Value> {
        // CLIENT-DECIDES: Show Nudity is read as off; the yard, hall and mod pieces are a house room's offer
        let room = dfo_tail::decor::catalogue::RoomOffer::default();
        // filterDecor with no filter chosen and the common sort keeps the catalogue's order
        decor_room_entries(&self.cat, Some(&room), false, None)
    }
    fn base_name(&self, r: &BaseRow) -> String {
        let shape = dfo_tail::decor::catalogue::decor_key(&r.shape);
        let named = self.cat.iter().find(|e| e.get("key").and_then(Value::as_str) == Some(shape.as_str()));
        if let Some(n) = named.and_then(|e| e.get("name")).and_then(Value::as_str) {
            return n.into();
        }
        let kind = decor_what_kind(Some(&r.shape)).unwrap_or(if r.shape.get("model").is_some() {
            "furniture"
        } else {
            "decor"
        });
        decor_kind_word(kind).unwrap_or("Piece").into()
    }
    fn look_part(&self, i: usize) -> Option<(String, String)> {
        let (part, word) = dfo_seats::home::HOME_LOOK_PART_NAMES.get(i)?;
        Some((word.to_string(), decor_look_text(part, self.look.as_ref().and_then(|l| l.get(*part)))))
    }
}

/// decorPanel.js decorLookText: a part's choice said, or the town's own.
fn decor_look_text(part: &str, choice: Option<&Value>) -> String {
    use dfo_seats::home::{HOME_LOOK_CLIMATE_NAMES, HOME_LOOK_SET_NAMES};
    let Some(c) = choice.filter(|c| c.is_object()) else { return "The town's own".into() };
    let name = |t: &[(&str, &'static str)], k: &str| {
        let v = c.get(k).and_then(Value::as_str).unwrap_or("");
        t.iter().find(|(id, _)| *id == v).map_or("undefined", |(_, n)| *n)
    };
    let climate = name(&HOME_LOOK_CLIMATE_NAMES, "climate");
    if part == "walls" || part == "windows" {
        format!("{}, {climate}", name(&HOME_LOOK_SET_NAMES, "set"))
    } else {
        format!("{climate}, style {}", c.get("record").and_then(Value::as_i64).unwrap_or(0) + 1)
    }
}

/// decorScan.js radiusOf: the piece's measured radius, metres.
fn radius_of(e: &Value) -> Option<f64> {
    e.get("radius").and_then(Value::as_f64).filter(|r| *r > 0.0)
}

/// decorPanel.js priceOf: the law's price for the measured size (None while unmeasured).
fn price_of(e: &Value) -> Option<i64> {
    radius_of(e).map(|r| dfo_tail::decor::law::decor_price(r, 1.0) as i64).filter(|p| *p > 0)
}

/// decorPanel.js decorRowSub.
fn row_sub(e: &Value) -> String {
    let kind = e.get("kind").and_then(Value::as_str).and_then(decor_kind_word);
    let on = |k: &str| e.get(k).is_some_and(|v| !v.is_null() && v != &Value::Bool(false));
    let size =
        dfo_tail::decor::catalogue::decor_size(radius_of(e)).and_then(dfo_tail::decor::catalogue::decor_size_word);
    [
        kind.map(str::to_string),
        size.map(str::to_string),
        on("storage").then(|| "holds things".into()),
        on("light").then(|| "gives light".into()),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" - ")
}

impl DecorState for Views {
    fn tabs(&self) -> DecorTabs {
        let mut t = self.inner.as_ref().map(|s| s.tabs()).unwrap_or_default();
        t.own = self.own.len();
        t.base = self.base.len();
        // HOME-LOOK: a house's outside to paint (the account's home row)
        t.paint = t.paint.or(Some(false));
        t
    }
    fn rows(&self, mode: DecorMode) -> Vec<DecorRow> {
        match mode {
            DecorMode::Catalogue => self
                .offered()
                .into_iter()
                .map(|e| DecorRow {
                    name: e.get("name").and_then(Value::as_str).unwrap_or("").into(),
                    sub: row_sub(e),
                    price: Some(dfo_ui_systems::decor::decor_price_text(price_of(e))),
                    ..DecorRow::default()
                })
                .collect(),
            DecorMode::Own => self
                .own
                .iter()
                .map(|o| DecorRow {
                    name: if o.count > 1 { format!("{} ({})", o.name, o.count) } else { o.name.clone() },
                    sub: if o.mount { DECOR_MOUNT_LINE } else { DECOR_OWN_LINE }.into(),
                    price: Some("free".into()),
                    ..DecorRow::default()
                })
                .collect(),
            DecorMode::Base => self
                .base
                .iter()
                .map(|r| DecorRow {
                    name: self.base_name(r),
                    sub: decor_base_sub(self.hidden.contains(&r.key), None),
                    ..DecorRow::default()
                })
                .collect(),
            DecorMode::Paint => (0..4)
                .filter_map(|i| self.look_part(i))
                .map(|(name, sub)| DecorRow { name, sub, ..DecorRow::default() })
                .collect(),
            m => self.inner.as_ref().map(|s| s.rows(m)).unwrap_or_default(),
        }
    }
    fn side(&self, mode: DecorMode, row: usize) -> Option<DecorSide> {
        match mode {
            DecorMode::Catalogue => {
                let e = *self.offered().get(row)?;
                let why = decor_why_not(
                    price_of(e),
                    self.ready,
                    self.gold,
                    self.placed,
                    dfo_tail::decor::law::DECOR_CAP as i64,
                    false,
                    false,
                );
                Some(DecorSide::Place { why, looks: false })
            }
            DecorMode::Own => self.own.get(row).map(|_| DecorSide::Place { why: None, looks: false }),
            DecorMode::Base => self.base.get(row).map(|r| DecorSide::Base { hidden: self.hidden.contains(&r.key) }),
            DecorMode::Paint => self.look_part(row).map(|(_, look)| DecorSide::Paint { look, changed: false }),
            m => self.inner.as_ref()?.side(m, row),
        }
    }
    fn empty_line(&self, mode: DecorMode) -> String {
        match mode {
            DecorMode::Catalogue if !self.ready => "Reading the catalogue...".into(),
            m => self.inner.as_ref().map_or_else(String::new, |s| s.empty_line(m)),
        }
    }
}

/// Wraps `feed.decor` (the account's placed pieces and rent) with the catalogue, own, built-in and paint views, while
/// the decorator stands in the player's house. `room` is the room's block and record; `home` the account's home row.
pub fn fill_decor_views(feed: &mut Feed, world: &NetWorld, rows: &PaneRows) {
    let Some(room) = world.open.decor_room.as_ref() else { return };
    let (entity, acct_decor, home) = (rows.entity, world.acct.decor.as_ref(), rows.home.map(|(_, _, h)| h));
    let cat: Option<Arc<Vec<Value>>> = super::decor_catalogue::catalogue();
    let hidden = acct_decor
        .and_then(|d| d.get("hidden"))
        .and_then(Value::as_array)
        .map(|l| l.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    let placed = acct_decor.and_then(|d| d.get("pieces")).and_then(Value::as_array).map_or(0, Vec::len) as i64;
    let gold = entity.and_then(|e| e.get("gold")).and_then(Value::as_f64).unwrap_or(0.0) as i64;
    let look = home.and_then(|h| h.get("look")).and_then(dfo_seats::home::home_look_of);
    let views = Views {
        inner: feed.decor.take(),
        ready: cat.is_some(),
        cat: cat.unwrap_or_default(),
        gold,
        placed,
        own: own_rows(entity),
        base: base_rows(Some(room)),
        hidden,
        look,
    };
    feed.decor = Some(Box::new(views));
}
