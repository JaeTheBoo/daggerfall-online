//! Sites and questors chosen again (`place.js` `reseatMovedSite`, `repickHomedSite`, `_reseatStoryDungeon`,
//! `fitSiteToBuild`, `mendCuratedMarkers`, `keepOwnSite`, `nameSiteAgain`; `person.js` `reseatMovedQuestor`; the
//! machine's `reseatMovedSites`, `reseatHomedSites`, `_reseatArrived`, `movedQuestorName`).
//!
//! A site's record is worked on as its `siteDetails` JSON, as the JS works on the plain object, and read back: the
//! save then writes it as the JS would. A copy kept in step with the party chooses by one die per share and Place, so
//! two members' copies of one envelope over one town land in the same building, on the same marker.

use serde_json::{json, Value};

use crate::bind::{fill_building_markers, Binder, NpcData, Places, Reseek, SiteKey};
use crate::quest::Quest;
use crate::resource::{Resource, Scope, Site};
use crate::share::{seeded_first, string_hash};
use crate::text::{parse_int, Symbol};
use crate::{Dice, Machine, World};

const SITE_DUNGEON: i64 = 2;
const SITE_BUILDING: i64 = 3;
const MARKER_SPAWN: i64 = 11;
const MARKER_ITEM: i64 = 18;

/// The re-seat's die: a shared copy's, seeded by its share, Place and draw; else the quest's own.
struct ShareDie {
    tag: String,
    n: u32,
}

impl Dice for ShareDie {
    fn draw(&mut self, _: &str) -> f64 {
        let v = seeded_first(string_hash(&format!("{}|{}", self.tag, self.n)));
        self.n += 1;
        v
    }
}

struct Zero;
impl Dice for Zero {
    fn draw(&mut self, _: &str) -> f64 {
        0.0
    }
}

fn int(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_f64).map_or(0, |f| f as i64)
}

/// `{ ...a, ...b }`.
fn spread(a: &Value, b: &Value) -> Value {
    let mut o = a.as_object().cloned().unwrap_or_default();
    for (k, v) in b.as_object().into_iter().flatten() {
        o.insert(k.clone(), v.clone());
    }
    Value::Object(o)
}

fn without(v: &Value, key: &str) -> Value {
    let mut o = v.as_object().cloned().unwrap_or_default();
    o.remove(key);
    Value::Object(o)
}

/// `recordStands`: a record with no town, or one its town stands in the layout of.
fn record_stands(places: &dyn Places, rec: &Value) -> bool {
    let map = int(rec, "mapId");
    map == 0 || places.record_stands(map, rec.get("layout").and_then(Value::as_str))
}

fn record_held_back(places: &dyn Places, rec: &Value) -> bool {
    places.record_held_back(int(rec, "mapId"), rec.get("layout").and_then(Value::as_str))
}

/// `stampLayout`: the layout a building site was chosen in, where it is not the classic one.
fn stamp_layout(places: &dyn Places, sd: &mut Value) {
    if int(sd, "siteType") != SITE_BUILDING || int(sd, "buildingKey") <= 0 {
        return;
    }
    let stamp = places.layout_stamp(int(sd, "mapId"));
    if let Some(o) = sd.as_object_mut() {
        match stamp.filter(|s| !s.is_empty() && s != "classic") {
            Some(s) => {
                o.insert("layout".into(), json!(s));
            }
            None => {
                o.remove("layout");
            }
        }
    }
}

/// `assignResourceToMarker`.
fn assign(symbol: &Value, marker: &mut Value) {
    if !marker.get("targetResources").is_some_and(Value::is_array) {
        marker["targetResources"] = json!([]);
    }
    if let Some(a) = marker["targetResources"].as_array_mut() {
        a.push(symbol.clone());
    }
}

/// `_carryAssignments`: what stood on the old site's markers carried onto `next`'s - the assignments move, never the
/// markers. `None` for a building with no marker.
fn carry_assignments(
    sd: &Value,
    next: &Value,
    keep_selected: bool,
    die: &mut dyn Dice,
) -> Option<Value> {
    let mut range = |n: usize| -> usize {
        if n == 0 {
            0
        } else {
            ((die.draw("place._range") * n as f64).floor() as usize).min(n - 1)
        }
    };
    let fresh = |k: &str| -> Vec<Value> {
        next.get(k)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(|m| {
                let mut m = m.clone();
                if m.is_object() {
                    m["targetResources"] = Value::Null;
                }
                m
            })
            .collect()
    };
    let mut spawn = fresh("questSpawnMarkers");
    let mut item = fresh("questItemMarkers");
    if spawn.is_empty() && item.is_empty() {
        return None;
    }
    let next_sel = next.get("selectedMarker").cloned().unwrap_or(json!({}));
    let mut selected = spread(&next_sel, &json!({ "targetResources": null }));
    let standing = keep_selected && next_sel.get("flatPosition").is_some_and(|p| !p.is_null());
    let mut select = |kind: i64, selected: &mut Value, spawn: &[Value], item: &[Value]| {
        if standing {
            if selected.get("targetResources").is_none_or(Value::is_null) {
                selected["targetResources"] = json!([]);
            }
            return;
        }
        let own_is_item = kind == MARKER_ITEM;
        let own = if own_is_item { item } else { spawn };
        let pool = if !own.is_empty() {
            own
        } else if own_is_item {
            spawn
        } else {
            item
        };
        let i = range(pool.len());
        *selected = spread(
            &pool[i.min(pool.len().saturating_sub(1))],
            &json!({ "targetResources": [] }),
        );
    };
    let old_sel = sd.get("selectedMarker");
    if let Some(targets) = old_sel
        .and_then(|m| m.get("targetResources"))
        .and_then(Value::as_array)
    {
        let kind = old_sel.map_or(0, |m| int(m, "markerType"));
        select(kind, &mut selected, &spawn, &item);
        for s in targets {
            assign(s, &mut selected);
        }
    }
    for (key, kind) in [
        ("questSpawnMarkers", MARKER_SPAWN),
        ("questItemMarkers", MARKER_ITEM),
    ] {
        let from: Vec<Value> = sd
            .get(key)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for (i, m) in from.iter().enumerate() {
            for s in m
                .get("targetResources")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let to = if kind == MARKER_SPAWN {
                    &mut spawn
                } else {
                    &mut item
                };
                if let Some(t) = to.get_mut(i) {
                    assign(s, t);
                    continue;
                }
                if !selected.get("targetResources").is_some_and(Value::is_array) {
                    select(kind, &mut selected, &spawn, &item);
                }
                assign(s, &mut selected);
            }
        }
    }
    let list = |v: Vec<Value>| {
        if v.is_empty() {
            Value::Null
        } else {
            Value::Array(v)
        }
    };
    Some(spread(
        next,
        &json!({ "questSpawnMarkers": list(spawn), "questItemMarkers": list(item), "selectedMarker": selected }),
    ))
}

/// `_unseat`: the site names no building and keeps its record; `None` when it already did.
fn unseat(sd: &Value, held: &Value) -> Option<Value> {
    if sd.get("unseated").is_some_and(|u| !u.is_null()) {
        return None;
    }
    let mut record = without(held, "layout");
    let mut was = json!({ "buildingKey": held.get("buildingKey").cloned().unwrap_or(json!(0)) });
    if let Some(l) = held.get("layout").filter(|l| !l.is_null()) {
        was["layout"] = l.clone();
    }
    record["buildingKey"] = json!(0);
    record["unseated"] = was;
    Some(record)
}

/// What one Place's re-seat reads: the site's Place, its quest's other resources and the world.
struct PlaceCtx<'a> {
    place: crate::resource::Place,
    symbol: Symbol,
    others: Vec<Resource>,
    person_home: bool,
    uid: u64,
    tables: &'a crate::QuestTables,
    active: &'a [SiteKey],
    level: i32,
    last_npc: Option<&'a NpcData>,
    quest_name: &'a str,
}

impl PlaceCtx<'_> {
    /// `declaredSiteLaw`: the place's own row of Quests-Places, else what it holds.
    fn declared(&self) -> (i64, i64) {
        let Ok(table) = self.tables.places() else {
            return (self.place.p2, self.place.p3);
        };
        if self.place.name.is_empty() || !table.has_value(&self.place.name) {
            return (self.place.p2, self.place.p3);
        }
        let get = |c: &str| {
            table
                .value(c, &self.place.name)
                .ok()
                .and_then(|v| parse_int(Some(v)).ok())
                .map_or(0, i64::from)
        };
        (get("p2"), get("p3"))
    }

    fn seek<'s, 'b>(
        &'s mut self,
        binder: &'b mut Binder<'s>,
        share: Option<&'s str>,
        origin: Option<crate::bind::Pixel>,
    ) -> Reseek<'s, 'b, 's> {
        Reseek::new(
            binder,
            &mut self.place,
            &self.symbol,
            &self.others,
            share,
            origin,
        )
    }
}

/// A Place's site candidates, as `siteDetails` JSON with their markers.
fn site_json(site: &Site, uid: u64, symbol: &Symbol) -> Value {
    site.save_value(&[], uid, symbol)
}

/// `reseatMovedSite` / `_reseatMovedSite` over the site's JSON: the new record, or `None` where it stays.
fn reseat_moved(
    pc: &mut PlaceCtx,
    sd: &Value,
    places: &mut dyn Places,
    die: &mut dyn Dice,
    share: Option<&str>,
) -> Option<Value> {
    let kind = int(sd, "siteType");
    if kind == SITE_DUNGEON {
        return reseat_story_dungeon(pc, sd, places, die);
    }
    if kind != SITE_BUILDING {
        return None;
    }
    let unseated = sd.get("unseated").filter(|u| u.is_object());
    let held = unseated.map_or_else(|| sd.clone(), |u| spread(sd, u));
    if int(&held, "buildingKey") <= 0 {
        return None;
    }
    if record_stands(places, &held) {
        return unseated.map(|_| without(&held, "unseated"));
    }
    if record_held_back(places, &held) || pc.place.scope == Scope::None {
        return unseat(sd, &held);
    }
    let location = places.site_town(
        int(sd, "regionIndex") as i32,
        sd.get("locationName").and_then(Value::as_str)?,
    )?;
    let (mut p2, mut p3) = pc.declared();
    let (uid, symbol, person_home, local) = (
        pc.uid,
        pc.symbol.clone(),
        pc.person_home,
        pc.place.scope == Scope::Local,
    );
    let (tables, active, level, last_npc, quest_name) =
        (pc.tables, pc.active, pc.level, pc.last_npc, pc.quest_name);
    let mut binder = Binder {
        places,
        dice: die,
        tables,
        level,
        active_sites: active,
        last_npc,
        quest_name,
    };
    let mut seek = pc.seek(&mut binder, share, None);
    let mut found = seek.search_town(&location, p2, p3).ok()?;
    if found.is_empty() && local && person_home && !(p2 == -1 && p3 == 1) {
        (p2, p3) = (-1, 1);
        found = seek.search_town(&location, p2, p3).ok()?;
    }
    let mut near = false;
    if found.is_empty() && local && seek_mods_took(&mut seek, &location, p2, p3) {
        found = seek.near_town_sites(&location, p2, p3).ok()?;
        near = !found.is_empty();
    }
    let held_name = held
        .get("buildingName")
        .and_then(Value::as_str)
        .filter(|n| !n.is_empty());
    let chosen = if found.is_empty() {
        None
    } else {
        let named = held_name.and_then(|n| {
            found
                .iter()
                .position(|f| f.building_name.as_deref() == Some(n))
        });
        Some(named.unwrap_or_else(|| seek.range(found.len())))
    };
    let next = chosen.and_then(|i| {
        let mut site = found.swap_remove(i.min(found.len() - 1));
        fill_building_markers(binder.places, &mut site);
        carry_assignments(&held, &site_json(&site, uid, &symbol), false, binder.dice)
    });
    let places = binder.places;
    let Some(next) = next else {
        return unseat(sd, &held);
    };
    let mut out = spread(
        &next,
        &json!({
            "questUID": held.get("questUID").filter(|v| !v.is_null()).cloned().unwrap_or_else(|| next.get("questUID").cloned().unwrap_or(Value::Null)),
            "magicNumberIndex": held.get("magicNumberIndex").filter(|v| !v.is_null()).cloned().unwrap_or(json!(0)),
        }),
    );
    if near {
        out["nearSite"] = json!(true);
    }
    stamp_layout(places, &mut out);
    Some(out)
}

fn seek_mods_took(seek: &mut Reseek, location: &crate::bind::Location, p2: i64, p3: i64) -> bool {
    seek.mods_took_kind(location.map_id, p2, p3)
}

/// `_reseatStoryDungeon`: a remote dungeon the main story owns (or the open zone seals), drawn again in its region.
fn reseat_story_dungeon(
    pc: &mut PlaceCtx,
    sd: &Value,
    places: &mut dyn Places,
    die: &mut dyn Dice,
) -> Option<Value> {
    if !matches!(pc.place.scope, Scope::Remote | Scope::Local) || pc.place.p1 != 1 {
        return None;
    }
    let region = int(sd, "regionIndex") as i32;
    let map_id = int(sd, "mapId");
    if !places.dungeon_barred(map_id) {
        return None;
    }
    let origin = places
        .region(region)
        .and_then(|r| {
            r.rows
                .into_iter()
                .flatten()
                .find(|row| row.map_id == map_id)
        })
        .and_then(|row| row.pixel);
    let (p2, _) = pc.declared();
    let (uid, symbol) = (pc.uid, pc.symbol.clone());
    let (tables, active, level, last_npc, quest_name) =
        (pc.tables, pc.active, pc.level, pc.last_npc, pc.quest_name);
    let mut binder = Binder {
        places,
        dice: die,
        tables,
        level,
        active_sites: active,
        last_npc,
        quest_name,
    };
    let mut seek = pc.seek(&mut binder, None, origin);
    let site = match seek.remote_dungeon(region, p2).ok()? {
        Some(s) => Some(s),
        None => seek.remote_dungeon(region, -1).ok()?,
    }?;
    let next = carry_assignments(sd, &site_json(&site, uid, &symbol), false, binder.dice)?;
    Some(spread(
        &next,
        &json!({
            "questUID": sd.get("questUID").filter(|v| !v.is_null()).cloned().unwrap_or_else(|| next.get("questUID").cloned().unwrap_or(Value::Null)),
            "magicNumberIndex": sd.get("magicNumberIndex").filter(|v| !v.is_null()).cloned().unwrap_or(json!(0)),
        }),
    ))
}

/// `repickHomedSite`'s law: a building site that became a player's home, chosen again in its own town.
fn repick_homed(
    pc: &mut PlaceCtx,
    sd: &Value,
    places: &mut dyn Places,
    die: &mut dyn Dice,
    share: Option<&str>,
) -> Option<Value> {
    let location = places.site_town(
        int(sd, "regionIndex") as i32,
        sd.get("locationName").and_then(Value::as_str)?,
    )?;
    let (mut p2, mut p3) = pc.declared();
    let (uid, symbol, person_home) = (pc.uid, pc.symbol.clone(), pc.person_home);
    let (tables, active, level, last_npc, quest_name) =
        (pc.tables, pc.active, pc.level, pc.last_npc, pc.quest_name);
    let mut binder = Binder {
        places,
        dice: die,
        tables,
        level,
        active_sites: active,
        last_npc,
        quest_name,
    };
    let mut seek = pc.seek(&mut binder, share, None);
    let mut found = seek.search_town(&location, p2, p3).ok()?;
    if found.is_empty() && person_home && !(p2 == -1 && p3 == 1) {
        (p2, p3) = (-1, 1);
        found = seek.search_town(&location, p2, p3).ok()?;
    }
    if found.is_empty() {
        return None;
    }
    let i = seek.range(found.len());
    let mut site = found.swap_remove(i.min(found.len() - 1));
    fill_building_markers(binder.places, &mut site);
    let next = carry_assignments(sd, &site_json(&site, uid, &symbol), false, binder.dice)?;
    let places = binder.places;
    let mut out = spread(
        &next,
        &json!({
            "questUID": sd.get("questUID").filter(|v| !v.is_null()).cloned().unwrap_or_else(|| next.get("questUID").cloned().unwrap_or(Value::Null)),
            "magicNumberIndex": sd.get("magicNumberIndex").filter(|v| !v.is_null()).cloned().unwrap_or(json!(0)),
        }),
    );
    if sd.get("nearSite") == Some(&Value::Bool(true)) {
        out["nearSite"] = json!(true);
    }
    stamp_layout(places, &mut out);
    Some(out)
}

/// `fitSiteToBuild`: a dungeon site enumerated again on the dungeon its world builds now, what stood on its markers
/// carried.
fn fit_site_to_build(sd: &Value, places: &mut dyn Places, die: &mut dyn Dice) -> Option<Value> {
    if int(sd, "siteType") != SITE_DUNGEON {
        return None;
    }
    let region = int(sd, "regionIndex") as i32;
    let name = sd.get("locationName").and_then(Value::as_str)?;
    let rows = places.region(region)?.rows.len();
    let index = (0..rows)
        .rev()
        .find(|&i| places.map_name(region, i).as_deref() == Some(name))?;
    if !places.location(region, index)?.has_dungeon {
        return None;
    }
    let (spawn, item) = places.dungeon_markers(int(sd, "mapId"));
    let mut fresh = Site {
        spawn_markers: spawn,
        item_markers: item,
        ..Site::default()
    };
    fresh.site_type = SITE_DUNGEON as i32;
    let probe = fresh.save_value(&[], int(sd, "questUID").max(0) as u64, &Symbol::new(""));
    let at = |v: &Value, k: &str| -> String {
        v.get(k)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(|m| {
                format!(
                    "{},{},{}",
                    int(m, "dungeonX"),
                    int(m, "dungeonZ"),
                    int(m, "markerID")
                )
            })
            .collect::<Vec<_>>()
            .join(";")
    };
    if at(&probe, "questSpawnMarkers") == at(sd, "questSpawnMarkers")
        && at(&probe, "questItemMarkers") == at(sd, "questItemMarkers")
    {
        return None;
    }
    let mut with = sd.clone();
    with["questSpawnMarkers"] = probe
        .get("questSpawnMarkers")
        .cloned()
        .unwrap_or(Value::Null);
    with["questItemMarkers"] = probe
        .get("questItemMarkers")
        .cloned()
        .unwrap_or(Value::Null);
    let next = carry_assignments(sd, &with, false, die)?;
    Some(spread(
        &next,
        &json!({
            "questUID": sd.get("questUID").cloned().unwrap_or(Value::Null),
            "magicNumberIndex": sd.get("magicNumberIndex").filter(|v| !v.is_null()).cloned().unwrap_or(json!(0)),
        }),
    ))
}

/// The Place's site as JSON (`siteDetails`).
fn site_of(q: &Quest, ri: usize) -> Option<Value> {
    let r = q.resources.get(ri)?;
    let site = r.place()?.site.as_ref()?;
    Some(site.save_value(&q.marker_lists, q.uid, &r.symbol))
}

/// Writes a site's JSON back as the Place's site.
fn set_site(q: &mut Quest, ri: usize, sd: &Value) {
    let site = Site::from_save(sd, &mut q.marker_lists);
    if let Some(p) = q.resources.get_mut(ri).and_then(Resource::place_mut) {
        p.site = site;
    }
}

/// `keepOwnSite`: a partner's site that names no building in this copy's town, where this copy's own (`own`, before
/// the resync) does - the building stays this copy's and what the quest assigned comes from the partner. Answers
/// whether it was kept.
pub(crate) fn keep_own_site(
    q: &mut Quest,
    name: &str,
    own: &Site,
    own_lists: &[Vec<Symbol>],
    world: &mut dyn World,
) -> bool {
    let Some(ri) = q.resource_index(name) else {
        return false;
    };
    let Some(sd) = site_of(q, ri) else {
        return false;
    };
    let symbol = q.resources[ri].symbol.clone();
    let own = own.save_value(own_lists, q.uid, &symbol);
    if int(&sd, "siteType") != SITE_BUILDING || int(&own, "siteType") != SITE_BUILDING {
        return false;
    }
    let Some(places) = world.places() else {
        return false;
    };
    let held = sd
        .get("unseated")
        .filter(|u| u.is_object())
        .map_or_else(|| sd.clone(), |u| spread(&sd, u));
    if int(&held, "buildingKey") <= 0 || record_stands(places, &held) {
        return false;
    }
    if int(&own, "buildingKey") <= 0
        || own.get("unseated").is_some_and(|u| !u.is_null())
        || int(&own, "mapId") != int(&held, "mapId")
        || !record_stands(places, &own)
    {
        return false;
    }
    let mut dice = std::mem::replace(&mut q.dice, Box::new(Zero));
    let kept = carry_assignments(&sd, &own, true, dice.as_mut());
    q.dice = dice;
    let Some(kept) = kept else {
        return false;
    };
    let uid = sd
        .get("questUID")
        .filter(|v| !v.is_null())
        .cloned()
        .unwrap_or_else(|| own.get("questUID").cloned().unwrap_or(Value::Null));
    set_site(q, ri, &spread(&kept, &json!({ "questUID": uid })));
    true
}

/// Which of a re-seat's passes runs (`pass`): the questors and the sites of a kind first, the rest after.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pass {
    Typed,
    Wild,
    All,
}

/// One Place's re-seat move.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Move {
    Moved,
    Homed,
    Fit,
}

impl Machine {
    /// `hooks.sharedCopy`: the quest is the live copy of a name kept in step with the party.
    fn shared_copy_of(&self, qi: usize) -> Option<String> {
        let q = self.quests.get(qi)?;
        let id = q.share_id.clone()?;
        (self.shared_names.contains(&q.name) && self.shared_candidate_named(&q.name) == Some(q.uid))
            .then_some(id)
    }

    /// One Place's move; answers whether its record changed.
    fn reseat_place(&mut self, qi: usize, ri: usize, mv: Move, world: &mut dyn World) -> bool {
        let share = self.shared_copy_of(qi);
        let active = self.all_active_quest_sites();
        let level = world.player_level();
        let Machine {
            quests,
            tables,
            last_npc,
            ..
        } = self;
        let Some(q) = quests.get_mut(qi) else {
            return false;
        };
        let Some(sd) = site_of(q, ri) else {
            return false;
        };
        let symbol = q.resources[ri].symbol.clone();
        let Some(place) = q.resources[ri].place().cloned() else {
            return false;
        };
        let person_home = q.resources.iter().any(|r| {
            r.person()
                .is_some_and(|p| p.home_place.as_ref().is_some_and(|h| h.name == symbol.name))
        });
        let others: Vec<Resource> = q
            .resources
            .iter()
            .enumerate()
            .filter(|(j, r)| *j != ri && r.place().is_some())
            .map(|(_, r)| r.clone())
            .collect();
        let quest_name = q.name.clone();
        let mut pc = PlaceCtx {
            place,
            symbol: symbol.clone(),
            others,
            person_home,
            uid: q.uid,
            tables,
            active: &active,
            level,
            last_npc: last_npc.as_ref(),
            quest_name: &quest_name,
        };
        let tag = match mv {
            Move::Moved => share
                .as_ref()
                .map(|id| format!("{id}|reseat|{}", symbol.name)),
            Move::Homed => share
                .as_ref()
                .map(|id| format!("{id}|homed|{}|{}", symbol.name, int(&sd, "buildingKey"))),
            Move::Fit => None,
        };
        let mut own_dice = None;
        let mut die: Box<dyn Dice> = match tag {
            Some(tag) => Box::new(ShareDie { tag, n: 0 }),
            None => {
                own_dice = Some(());
                std::mem::replace(&mut q.dice, Box::new(Zero))
            }
        };
        let next = match world.places() {
            None => None,
            Some(places) => match mv {
                Move::Moved => reseat_moved(&mut pc, &sd, places, die.as_mut(), share.as_deref()),
                Move::Homed => repick_homed(&mut pc, &sd, places, die.as_mut(), share.as_deref()),
                Move::Fit => fit_site_to_build(&sd, places, die.as_mut()),
            },
        };
        if own_dice.is_some() {
            q.dice = die;
        }
        let Some(next) = next else {
            return false;
        };
        set_site(q, ri, &next);
        // a dungeon drawn again: a reveal the quest made of it is made again
        if mv == Move::Moved && int(&next, "siteType") == SITE_DUNGEON {
            let revealed = q.tasks.iter().flat_map(|t| &t.actions).any(|a| {
                a.is_complete
                    && matches!(&a.kind, crate::action::Kind::RevealLocation(r) if r.place_symbol.name == symbol.name)
            });
            if revealed {
                let region = next.get("regionName").and_then(Value::as_str).unwrap_or("");
                let location = next
                    .get("locationName")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                world.discover_named_location(region, location);
            }
        }
        true
    }

    /// `_followSite`: the Place's site links moved to where it stands now.
    fn follow_site(q: &mut Quest, ri: usize) {
        let name = q.resources[ri].symbol.name.clone();
        let site = q.site_key(ri);
        for l in &mut q.site_links {
            if l.place.name == name {
                l.site = site;
            }
        }
    }

    /// `mendCuratedMarkers`: a building site's markers moved as the curation moves them; answers how many.
    fn mend_curated_markers(&mut self, qi: usize, ri: usize, world: &mut dyn World) -> usize {
        let Some(q) = self.quests.get_mut(qi) else {
            return 0;
        };
        let Some(mut sd) = site_of(q, ri) else {
            return 0;
        };
        let Some(places) = world.places() else {
            return 0;
        };
        if int(&sd, "siteType") != SITE_BUILDING
            || int(&sd, "buildingKey") <= 0
            || !record_stands(places, &sd)
        {
            return 0;
        }
        let Some(name) = sd
            .get("locationName")
            .and_then(Value::as_str)
            .map(str::to_string)
        else {
            return 0;
        };
        if places
            .site_town(int(&sd, "regionIndex") as i32, &name)
            .is_none()
        {
            return 0;
        }
        let n = places.curate_site_markers(&mut sd);
        if n > 0 {
            set_site(q, ri, &sd);
        }
        n
    }

    /// `nameSiteAgain`: a building site with no name, named from its building as its town stands.
    fn name_site_again(&mut self, qi: usize, ri: usize, world: &mut dyn World) -> bool {
        let Some(q) = self.quests.get_mut(qi) else {
            return false;
        };
        let Some(mut sd) = site_of(q, ri) else {
            return false;
        };
        let Some(places) = world.places() else {
            return false;
        };
        if int(&sd, "siteType") != SITE_BUILDING
            || sd.get("buildingName").and_then(Value::as_str) != Some("")
            || !record_stands(places, &sd)
        {
            return false;
        }
        let key = int(&sd, "buildingKey");
        let map = int(&sd, "mapId");
        let town = sd
            .get("locationName")
            .and_then(Value::as_str)
            .and_then(|n| places.site_town(int(&sd, "regionIndex") as i32, n));
        let Some(b) = town.filter(|_| key > 0).and_then(|_| {
            places
                .town_buildings(map)
                .into_iter()
                .find(|b| b.key == key)
        }) else {
            return false;
        };
        if (17..=20).contains(&b.building_type) {
            return false;
        }
        let was = places.name_seed();
        let name = places.building_name(map, b.name_seed, b.building_type, b.faction_id);
        places.set_name_seed(was);
        if name.is_empty() {
            return false;
        }
        sd["buildingName"] = json!(name);
        set_site(q, ri, &sd);
        true
    }

    /// `reseatMovedQuestor`: a questor met in a building of a town that stands in another layout now, seated again
    /// in it - its own record first, then its hall by name, then one of its look (a guild's in its own guild's hall)
    /// - its hall with it. No roll. Answers whether it moved.
    fn reseat_moved_questor(&mut self, qi: usize, ri: usize, world: &mut dyn World) -> bool {
        let Some(q) = self.quests.get_mut(qi) else {
            return false;
        };
        let Some(p) = q.resources.get(ri).and_then(Resource::person).cloned() else {
            return false;
        };
        let qd = p.questor_data.clone();
        let Some(places) = world.places() else {
            return false;
        };
        let rec = json!({ "mapId": qd.map_id, "layout": qd.layout });
        if !p.is_questor
            || qd.building_key <= 0
            || record_stands(places, &rec)
            || record_held_back(places, &rec)
        {
            return false;
        }
        let Some(hi) = p
            .home_place
            .as_ref()
            .and_then(|h| q.resource_index(&h.name))
        else {
            return false;
        };
        let Some(hall) = site_of(q, hi) else {
            return false;
        };
        let region = int(&hall, "regionIndex") as i32;
        let Some(name) = hall
            .get("locationName")
            .and_then(Value::as_str)
            .map(str::to_string)
        else {
            return false;
        };
        if places.site_town(region, &name).is_none() {
            return false;
        }
        let buildings = places.questor_candidate_buildings(qd.map_id, region, &name);
        let look = |n: &NpcData, k: &str| n.extra.get(k).cloned();
        let same_look = |n: &NpcData| {
            n.faction_id == qd.faction_id
                && look(n, "billboardArchiveIndex") == look(&qd, "billboardArchiveIndex")
                && look(n, "billboardRecordIndex") == look(&qd, "billboardRecordIndex")
        };
        let ownself = |n: &NpcData| {
            n.hash == qd.hash
                && n.name_seed == qd.name_seed
                && n.building_key == qd.building_key
                && n.map_id == qd.map_id
        };
        let guild = places.has_guild_service(qd.faction_id);
        let halls: Vec<&crate::bind::QuestorBuilding> = buildings
            .iter()
            .filter(|b| !guild || places.of_quest_guild(q.faction_id, b.faction_id))
            .collect();
        let hall_name = hall.get("buildingName").and_then(Value::as_str);
        let to = buildings
            .iter()
            .find(|b| b.building_key == qd.building_key && b.npcs.iter().any(ownself))
            .or_else(|| {
                buildings.iter().find(|b| {
                    b.is_named_building
                        && Some(b.building_name.as_str()) == hall_name
                        && !b.npcs.is_empty()
                })
            })
            .or_else(|| {
                halls
                    .iter()
                    .copied()
                    .find(|b| b.is_named_building && b.npcs.iter().any(same_look))
            })
            .or_else(|| {
                guild
                    .then(|| {
                        halls
                            .iter()
                            .copied()
                            .find(|b| b.npcs.iter().any(same_look))
                            .or_else(|| {
                                halls
                                    .iter()
                                    .copied()
                                    .find(|b| b.npcs.iter().any(|n| n.faction_id == qd.faction_id))
                            })
                    })
                    .flatten()
            });
        let Some(to) = to else { return false };
        let Some(mut npc) = to
            .npcs
            .iter()
            .find(|n| ownself(n))
            .or_else(|| to.npcs.iter().find(|n| same_look(n)))
            .or_else(|| to.npcs.iter().find(|n| n.faction_id == qd.faction_id))
            .or_else(|| to.npcs.first())
            .cloned()
        else {
            return false;
        };
        npc.extra.remove("isChild");
        npc.layout = places
            .layout_stamp(qd.map_id)
            .filter(|s| !s.is_empty() && s != "classic");
        let mut new_hall = None;
        if int(&hall, "siteType") == SITE_BUILDING {
            let mut site = without(&hall, "unseated");
            site["buildingKey"] = json!(to.building_key);
            site["buildingName"] = json!(to.building_name);
            stamp_layout(places, &mut site);
            new_hall = Some(site);
        }
        if let Some(person) = q.resources.get_mut(ri).and_then(Resource::person_mut) {
            person.questor_data = npc;
        }
        if let Some(site) = new_hall {
            set_site(q, hi, &site);
        }
        true
    }

    /// `_reseatMovedOf`: one quest's re-seat - questors first, their halls with them; then each Place; then the
    /// curation's mends and the nameless sites named.
    fn reseat_moved_of(&mut self, qi: usize, pass: Pass, world: &mut dyn World) -> usize {
        if self.quests.get(qi).is_none_or(|q| q.complete) {
            return 0;
        }
        let mut moved = 0;
        let n = self.quests[qi].resources.len();
        if pass != Pass::Wild {
            for ri in 0..n {
                if self.quests[qi].resources[ri].person().is_none()
                    || !self.reseat_moved_questor(qi, ri, world)
                {
                    continue;
                }
                moved += 1;
                let q = &mut self.quests[qi];
                let hall = q.resources[ri]
                    .person()
                    .and_then(|p| p.home_place.as_ref())
                    .and_then(|h| q.resource_index(&h.name));
                if let Some(hi) =
                    hall.filter(|&hi| q.resources[hi].place().is_some_and(|p| p.site.is_some()))
                {
                    Self::follow_site(q, hi);
                }
            }
        }
        for ri in 0..n {
            let Some(place) = self.quests[qi].resources[ri].place() else {
                continue;
            };
            if pass != Pass::All {
                let typed = {
                    let tables = &self.tables;
                    let declared = tables
                        .places()
                        .ok()
                        .filter(|t| !place.name.is_empty() && t.has_value(&place.name))
                        .and_then(|t| {
                            t.value("p2", &place.name)
                                .ok()
                                .and_then(|v| parse_int(Some(v)).ok())
                        })
                        .map_or(place.p2, i64::from);
                    declared >= 0
                };
                if typed != (pass == Pass::Typed) {
                    continue;
                }
            }
            if !self.reseat_place(qi, ri, Move::Moved, world) {
                continue;
            }
            moved += 1;
            Self::follow_site(&mut self.quests[qi], ri);
            self.reseat_place(qi, ri, Move::Fit, world);
        }
        if pass == Pass::Typed {
            return moved;
        }
        for ri in 0..n {
            if self.quests[qi].resources[ri].place().is_some() {
                self.mend_curated_markers(qi, ri, world);
            }
        }
        for ri in 0..n {
            if self.quests[qi].resources[ri].place().is_some() {
                self.name_site_again(qi, ri, world);
            }
        }
        moved
    }

    /// `reseatMovedSites`: every incomplete quest's sites whose town stands in another layout now, chosen again in
    /// it (the sites of a kind first, every quest's, then the wildcards), their site links following, and its
    /// questors seated again with their halls. Answers how many moved.
    pub fn reseat_moved_sites(&mut self, world: &mut dyn World) -> usize {
        if world.places().is_none() {
            return 0;
        }
        let mut moved = 0;
        for qi in 0..self.quests.len() {
            moved += self.reseat_moved_of(qi, Pass::Typed, world);
        }
        for qi in 0..self.quests.len() {
            moved += self.reseat_moved_of(qi, Pass::Wild, world);
        }
        moved
    }

    /// `reseatHomedSites`: every building site not yet reached that is a player's home now, chosen again in its own
    /// town, its links following and the host told. Answers how many moved.
    pub fn reseat_homed_sites(&mut self, world: &mut dyn World) -> usize {
        if world.places().is_none() {
            return 0;
        }
        let mut moved = 0;
        for qi in 0..self.quests.len() {
            let q = &self.quests[qi];
            if q.complete || q.shelved_at.is_some() {
                continue;
            }
            for ri in 0..q.resources.len() {
                let q = &self.quests[qi];
                let Some(place) = q.resources[ri].place() else {
                    continue;
                };
                let Some(was) = place.site.clone() else {
                    continue;
                };
                let raw = site_of(q, ri).unwrap_or(Value::Null);
                let homed = world.places().is_some_and(|p| {
                    place.scope != Scope::None
                        && was.site_type == SITE_BUILDING as i32
                        && was.building_key > 0
                        && raw.get("unseated").is_none_or(Value::is_null)
                        && !was.reached
                        && p.player_home(was.map_id, was.building_key)
                        && record_stands(p, &raw)
                });
                if !homed || !self.reseat_place(qi, ri, Move::Homed, world) {
                    continue;
                }
                moved += 1;
                let q = &mut self.quests[qi];
                Self::follow_site(q, ri);
                let (uid, name) = (q.uid, q.resources[ri].symbol.name.clone());
                world.quest_site_moved(uid, &name, &was);
            }
        }
        moved
    }

    /// `_reseatArrived`: a copy that arrived (a share, a resync) mended as a load mends a save's, once the host
    /// knows its towns' layouts.
    pub(crate) fn reseat_arrived(&mut self, uid: u64, world: &mut dyn World) -> usize {
        if world.places().is_none() || !world.town_layouts_known() {
            return 0;
        }
        match self.quests.iter().position(|q| q.uid == uid) {
            Some(qi) => self.reseat_moved_of(qi, Pass::All, world),
            None => 0,
        }
    }

    /// `movedQuestorName`: the name a static NPC answers to when it was seated as a questor that stood elsewhere.
    pub fn moved_questor_name(&self, npc: &NpcData) -> Option<String> {
        let (_, r) = self.active_questor(npc)?;
        let p = r.person()?;
        (p.name_seed != npc.name_seed).then(|| p.display_name.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assignments_move_onto_the_new_building() {
        let sd = json!({
            "selectedMarker": {"markerType": 11, "targetResources": [{"original": "_a_", "name": "a"}]},
            "questSpawnMarkers": [{"targetResources": null}, {"targetResources": [{"original": "_b_", "name": "b"}]}],
            "questItemMarkers": [{"targetResources": [{"original": "_c_", "name": "c"}]}],
        });
        let next = json!({
            "buildingKey": 9,
            "selectedMarker": {"targetResources": null},
            "questSpawnMarkers": [{"flatPosition": {"x": 1}}],
            "questItemMarkers": null,
        });
        let out = carry_assignments(&sd, &next, false, &mut Zero).unwrap();
        // the selected marker is the new building's spawn marker, carrying `_a_`, and `_b_` (no second spawn marker
        // there) and `_c_` (no item marker) land on it too
        let sel = &out["selectedMarker"]["targetResources"];
        assert_eq!(sel.as_array().map(Vec::len), Some(3));
        assert_eq!(out["questItemMarkers"], Value::Null);
        assert_eq!(out["questSpawnMarkers"][0]["targetResources"], Value::Null);
        assert!(carry_assignments(&sd, &json!({}), false, &mut Zero).is_none());
    }

    #[test]
    fn an_unseated_site_keeps_its_record() {
        let sd = json!({"buildingKey": 5, "layout": "mods", "mapId": 3});
        let out = unseat(&sd, &sd).unwrap();
        assert_eq!(out["buildingKey"], json!(0));
        assert_eq!(out["unseated"], json!({"buildingKey": 5, "layout": "mods"}));
        assert!(out.get("layout").is_none());
        assert!(unseat(&out, &out).is_none());
    }
}
