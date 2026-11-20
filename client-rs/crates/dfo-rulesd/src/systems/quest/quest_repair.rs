//! `src/systems/quest/questRepair.js`: the repair of the running quests, the dungeon re-lays and the repair's line.
//!
//! The repair puts back what a quest's own completed placements put somewhere and a fault took away: a target no
//! marker holds any more, a site link the quest never got, the map's reveals and a quest's talk topics, and the
//! mount where the player stands. What is gone on purpose stays gone. The re-lays enumerate a dungeon Place's markers
//! again where the dungeon the world builds now differs from the one its markers were chosen on.
//!
//! dfo-quest's `assign_quest_resource` and `create_site_link` are crate-private, so the pin and the link come in
//! through [`RepairHost`], with the world's reads (the map, the topics, the pack, the dungeon builds). The functions
//! take the quests as an iterator of `&mut Quest`; a host holding a `Machine` calls the one-quest functions
//! (`repair_quest`, `relay_quest_online`, `relay_quest_moved_layout`) through `quest_mut`. An item given to a foe
//! is matched by its symbol (dfo-quest queues the item's symbol, the JS its world item).

use std::collections::BTreeSet;

use dfo_quest::action::Kind;
use dfo_quest::resource::{Marker, Resource, ResourceKind, Site};
use dfo_quest::Quest;

/// `SITE_TYPES.Dungeon`.
const DUNGEON: i32 = 2;
/// `SMALLER_DUNGEONS_STATE.Disabled`: the whole dungeon's size.
pub const DUNGEONS_DISABLED: i32 = 1;
/// `MEDIUM_DUNGEONS_STATE`.
pub const MEDIUM_DUNGEONS_STATE: i32 = 3;
/// `ONLINE_DUNGEONS_STATE`.
pub const ONLINE_DUNGEONS_STATE: i32 = 4;

/// `portSize`: a stamp of one of the port's own sizes (the medium build, the world's sizes).
pub fn port_size(state: i32) -> bool {
    state == MEDIUM_DUNGEONS_STATE || state == ONLINE_DUNGEONS_STATE
}

/// A dungeon's marker lists as the world enumerates them (`None`: the list is absent).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DungeonMarkers {
    /// The spawn markers.
    pub spawn: Option<Vec<Marker>>,
    /// The item markers.
    pub item: Option<Vec<Marker>>,
}

/// What the world says of a dungeon Place's dungeon as it builds it now.
#[derive(Clone, Debug, PartialEq)]
pub enum DungeonRead {
    /// No world, no such location, or no blocks.
    Unread,
    /// Built: `distinct` its medium build took a block again; `markers` the enumeration, `None` where it threw.
    Built {
        /// The build moved under the medium law.
        distinct: bool,
        /// The enumeration.
        markers: Option<DungeonMarkers>,
    },
}

/// A host seam that threw (the JS's `catch`): the pass counts the part as not checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Threw;

/// A filter over a dungeon Place's site and whether its build moved.
type Only<'a> = Option<&'a dyn Fn(&Site, bool) -> bool>;

/// What the repair asks of the machine and the world.
pub trait RepairHost {
    /// `Place.assignQuestResource(target, marker, pref, false)` on the quest's Place; `false` where it throws.
    fn assign(&mut self, quest: &mut Quest, place: &str, target: &str, marker: i32, pref: i32) -> bool;
    /// `machine.createSiteLink`: a link for the quest's Place at its site.
    fn create_site_link(&mut self, quest: &mut Quest, place: &str);
    /// `discoverLocation`: `Ok(true)` when newly filed; `Err` where it cannot resolve the name.
    fn discover_location(&mut self, _region: &str, _location: &str) -> Result<bool, Threw> {
        Ok(false)
    }
    /// `hasQuestTopics`; the default (no seam) says yes, so nothing is added.
    fn has_quest_topics(&self, _quest: &Quest) -> bool {
        true
    }
    /// `addQuestTopics`.
    fn add_quest_topics(&mut self, _quest: &Quest) {}
    /// `carriesQuestItem`: the player carries this quest item.
    fn carries_quest_item(&self, _quest: &Quest, _item: &str) -> bool {
        false
    }
    /// `mountCurrentSite`: `Ok(true)` where the room is a re-laid public room that stands none of them
    /// (`'elsewhere'`); `Err` where it threw.
    fn mount_current_site(&mut self) -> Result<bool, Threw> {
        Ok(false)
    }
    /// The dungeon the world builds now for a dungeon Place's site (`relayDungeonPlaces`).
    fn dungeon_read(&mut self, _quest: &Quest, _site: &Site) -> DungeonRead {
        DungeonRead::Unread
    }
    /// The markers of the dungeon as built where the player stands (`relayBuiltDungeon`), `None` with no world or
    /// where the enumeration threw.
    fn built_markers(&mut self, _quest: &Quest, _site: &Site) -> Option<DungeonMarkers> {
        None
    }
}

/// The repair's counts (`report`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RepairReport {
    /// Quests checked.
    pub quests: usize,
    /// People put back.
    pub people: usize,
    /// Items put back.
    pub items: usize,
    /// Foes put back.
    pub foes: usize,
    /// Links made.
    pub relinked: usize,
    /// Locations filed on the map.
    pub revealed: usize,
    /// Quests whose topics were added.
    pub topics: usize,
    /// Parts that could not be checked.
    pub failed: usize,
    /// The room holds none of the quests' things: they are in the player's instance.
    pub elsewhere: bool,
}

/// `questRunning`: neither complete nor tombstoned.
pub fn quest_running(q: &Quest) -> bool {
    !q.complete && !q.tombstoned
}

fn targets<'q>(q: &'q Quest, m: &Marker) -> &'q [dfo_quest::Symbol] {
    m.targets.and_then(|h| q.marker_lists.get(h)).map_or(&[], Vec::as_slice)
}

/// `targetedNames`: every resource name any marker of the quest's Places holds.
pub fn targeted_names(q: &Quest) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for r in &q.resources {
        let Some(sd) = r.place().and_then(|p| p.site.as_ref()) else { continue };
        for m in std::iter::once(&sd.selected).chain(&sd.spawn_markers).chain(&sd.item_markers) {
            names.extend(targets(q, m).iter().filter(|t| !t.name.is_empty()).map(|t| t.name.clone()));
        }
    }
    names
}

/// `placeHoldsTargets`: the Place's selected marker or a spawn marker holds a target (the two the mount reads).
pub fn place_holds_targets(q: &Quest, site: Option<&Site>) -> bool {
    site.is_some_and(|sd| std::iter::once(&sd.selected).chain(&sd.spawn_markers).any(|m| !targets(q, m).is_empty()))
}

/// `goneOnPurpose`: placing it again would undo the quest (or it is out of the world's hands).
pub fn gone_on_purpose(res: &Resource, q: &Quest, carries: &dyn Fn(&str) -> bool) -> bool {
    match &res.kind {
        ResourceKind::Person(p) => p.destroyed || p.is_individual && p.individual_at_home,
        ResourceKind::Item(i) => {
            res.hidden
                || i.made_permanent
                || i.player_dropped
                || carries(&res.symbol.name)
                || q.resources
                    .iter()
                    .filter_map(Resource::foe)
                    .any(|f| f.item_queue.iter().any(|s| s.name == res.symbol.name))
        }
        ResourceKind::Foe(f) => res.hidden || f.kill_count >= f.spawn_count,
        _ => true,
    }
}

/// Where a placed resource belongs (`placementIntents`' value).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Intent {
    /// The Place's name.
    pub place: String,
    /// The marker index, -1 for none.
    pub marker: i32,
    /// The marker preference (`MARKER_PREFERENCE`).
    pub pref: i32,
    /// Two Places and nothing to settle them: left alone.
    pub ambiguous: bool,
}

fn place_of<'q>(q: &'q Quest, name: &str) -> Option<&'q Resource> {
    q.resource(name).filter(|r| r.place().is_some())
}

/// `placementIntents`: each placed resource's Place by name, in first-placed order. A Person's last-assigned Place
/// settles it.
pub fn placement_intents(q: &Quest) -> Vec<(String, Intent)> {
    let mut out: Vec<(String, Intent)> = Vec::new();
    for a in q.tasks.iter().flat_map(|t| &t.actions).filter(|a| a.is_complete) {
        let (res, place, marker, pref) = match &a.kind {
            Kind::PlaceNpc(p) => (&p.npc_symbol, Some(&p.place_symbol), p.marker, 0),
            Kind::PlaceItem(p) => (&p.item_symbol, Some(&p.place_symbol), p.marker, p.marker_preference),
            Kind::PlaceFoe(p) => (&p.foe_symbol, Some(&p.place_symbol), p.marker, 0),
            Kind::CreateNpc(p) => (&p.npc_symbol, None, -1, 0),
            _ => continue,
        };
        let Some(r) = q.resource(&res.name) else { continue };
        let place = match place {
            Some(s) => place_of(q, &s.name),
            // a `create npc`'s person stands at its generated home; never a questor's or an individual's
            None => r
                .person()
                .filter(|p| !p.is_questor && !p.is_individual)
                .and_then(|p| p.home_place.as_ref())
                .and_then(|s| place_of(q, &s.name)),
        };
        let Some(place) = place else { continue };
        let place = place.symbol.name.clone();
        match out.iter_mut().find(|(n, _)| *n == r.symbol.name) {
            Some((_, prev)) => {
                if prev.place != place {
                    prev.ambiguous = true;
                }
            }
            None => out.push((r.symbol.name.clone(), Intent { place, marker, pref, ambiguous: false })),
        }
    }
    for (name, it) in &mut out {
        let Some(last) = q
            .resource(name)
            .and_then(Resource::person)
            .and_then(|p| p.assigned_place.as_ref())
            .and_then(|s| place_of(q, &s.name))
        else {
            continue;
        };
        if last.symbol.name != it.place {
            *it = Intent { place: last.symbol.name.clone(), marker: -1, pref: 0, ambiguous: false };
        } else {
            it.ambiguous = false;
        }
    }
    out
}

/// `putBackPlacements`: every placement a marker lost, assigned again where its action put it; counted into
/// `report`.
pub fn put_back_placements(q: &mut Quest, host: &mut dyn RepairHost, report: &mut RepairReport) {
    let mut held = targeted_names(q);
    for (name, it) in placement_intents(q) {
        let carried = |item: &str| host.carries_quest_item(q, item);
        let gone = q.resource(&name).is_none_or(|r| gone_on_purpose(r, q, &carried));
        if it.ambiguous || held.contains(&name) || gone {
            continue;
        }
        if !host.assign(q, &it.place, &name, it.marker, it.pref) {
            report.failed += 1;
            continue;
        }
        let place_symbol = q.resource(&it.place).map(|r| r.symbol.clone());
        let Some(i) = q.resource_index(&name) else { continue };
        match &mut q.resources[i].kind {
            ResourceKind::Person(p) => {
                if p.assigned_place.is_none() {
                    p.assigned_place = place_symbol;
                }
                report.people += 1;
            }
            ResourceKind::Item(_) => report.items += 1,
            _ => report.foes += 1,
        }
        held.insert(name);
    }
}

fn marker_addresses(list: &[Marker]) -> String {
    list.iter().map(|m| format!("{},{},{}", m.dungeon_x, m.dungeon_z, m.marker_id)).collect::<Vec<_>>().join(";")
}

fn relay_site(site: &mut Site, markers: DungeonMarkers) {
    site.spawn_markers = markers.spawn.unwrap_or_default();
    site.item_markers = markers.item.unwrap_or_default();
    site.selected = Marker::default();
}

/// `relayDungeonPlaces`: each dungeon Place compared with the dungeon its world builds now (`only` filters by the
/// site and whether the build moved); answers (moved, unread).
fn relay_dungeon_places(q: &mut Quest, host: &mut dyn RepairHost, only: Only<'_>) -> (bool, bool) {
    let (mut moved, mut unread) = (false, false);
    for i in 0..q.resources.len() {
        let Some(sd) = q.resources[i].place().and_then(|p| p.site.clone()) else { continue };
        if sd.site_type != DUNGEON {
            continue;
        }
        let DungeonRead::Built { distinct, markers } = host.dungeon_read(q, &sd) else {
            unread = true;
            continue;
        };
        if only.is_some_and(|f| !f(&sd, distinct)) {
            continue;
        }
        let Some(markers) = markers else {
            unread = true;
            continue;
        };
        if marker_addresses(markers.spawn.as_deref().unwrap_or(&[])) == marker_addresses(&sd.spawn_markers)
            && marker_addresses(markers.item.as_deref().unwrap_or(&[])) == marker_addresses(&sd.item_markers)
        {
            continue;
        }
        if let Some(site) = q.resources[i].place_mut().and_then(|p| p.site.as_mut()) {
            relay_site(site, markers);
        }
        moved = true;
    }
    (moved, unread)
}

/// `relayQuestOnline`: one quest re-laid on the whole dungeon (stamped Disabled unless a dungeon could not be read);
/// whether its markers moved.
pub fn relay_quest_online(q: &mut Quest, host: &mut dyn RepairHost) -> bool {
    if q.smaller_dungeons_state == DUNGEONS_DISABLED {
        return false;
    }
    let (moved, unread) = relay_dungeon_places(q, host, None);
    if !unread {
        q.smaller_dungeons_state = DUNGEONS_DISABLED;
    }
    if !moved {
        return false;
    }
    put_back_placements(q, host, &mut RepairReport::default());
    true
}

/// `relayOnlineDungeons`: the running quests re-laid online; how many moved.
pub fn relay_online_dungeons<'q>(quests: impl IntoIterator<Item = &'q mut Quest>, host: &mut dyn RepairHost) -> usize {
    quests.into_iter().filter(|q| quest_running(q)).map(|q| relay_quest_online(q, host)).filter(|m| *m).count()
}

/// `relayQuestMovedLayout`: a running quest stamped at a port size re-laid where its dungeon's build moved (offline,
/// only a dungeon a link holds: `linked(map_id)` any quest's dungeon link there); whether its markers moved.
pub fn relay_quest_moved_layout(
    q: &mut Quest,
    host: &mut dyn RepairHost,
    online: bool,
    linked: &dyn Fn(i64) -> bool,
) -> bool {
    if !quest_running(q) || !port_size(q.smaller_dungeons_state) {
        return false;
    }
    let only = |sd: &Site, distinct: bool| distinct && (online || linked(sd.map_id));
    if !relay_dungeon_places(q, host, Some(&only)).0 {
        return false;
    }
    put_back_placements(q, host, &mut RepairReport::default());
    true
}

/// `relayMovedLayouts`: how many quests moved.
pub fn relay_moved_layouts<'q>(
    quests: impl IntoIterator<Item = &'q mut Quest>,
    host: &mut dyn RepairHost,
    online: bool,
    linked: &dyn Fn(i64) -> bool,
) -> usize {
    quests.into_iter().map(|q| relay_quest_moved_layout(q, host, online, linked)).filter(|m| *m).count()
}

/// `relayBuiltDungeon`: before a built dungeon's mount, every running quest linked to it (`map_id`) whose Place there
/// holds a target on a marker this build has not is re-laid on the build and put back; how many Places. The caller
/// asks only for a dungeon it built (the JS answers 0 for one with no blocks).
pub fn relay_built_dungeon<'q>(
    quests: impl IntoIterator<Item = &'q mut Quest>,
    map_id: i64,
    host: &mut dyn RepairHost,
) -> usize {
    let mut quests: Vec<&mut Quest> = quests.into_iter().collect();
    let mut links: Vec<(u64, usize, String)> = quests
        .iter()
        .enumerate()
        .flat_map(|(i, q)| q.site_links.iter().map(move |l| (l, i)))
        .filter(|(l, _)| l.site.is_some_and(|(t, m, _, _)| t == DUNGEON && m == map_id))
        .map(|(l, i)| (l.seq, i, l.place.name.clone()))
        .collect();
    links.sort_by_key(|l| l.0);
    let mut seen: Vec<(usize, String)> = Vec::new();
    let mut relaid = 0;
    for (_, qi, place) in links {
        let q = &mut *quests[qi];
        if !quest_running(q) || q.shelved_at.is_some() {
            continue;
        }
        let Some(pi) = q.resources.iter().position(|r| r.symbol.name == place && r.place().is_some()) else { continue };
        let Some(sd) = q.resources[pi].place().and_then(|p| p.site.clone()) else { continue };
        let key = (qi, q.resources[pi].symbol.name.clone());
        if sd.site_type != DUNGEON || seen.contains(&key) {
            continue;
        }
        seen.push(key);
        let Some(markers) = host.built_markers(q, &sd) else { continue };
        let here: BTreeSet<String> = format!(
            "{};{}",
            marker_addresses(markers.spawn.as_deref().unwrap_or(&[])),
            marker_addresses(markers.item.as_deref().unwrap_or(&[]))
        )
        .split(';')
        .map(str::to_string)
        .collect();
        let held: Vec<&Marker> = std::iter::once(&sd.selected)
            .chain(&sd.spawn_markers)
            .chain(&sd.item_markers)
            .filter(|m| !targets(q, m).is_empty())
            .collect();
        if held.is_empty() || held.iter().all(|m| here.contains(&marker_addresses(std::slice::from_ref(*m)))) {
            continue;
        }
        if markers.spawn.is_none() && markers.item.is_none() {
            continue;
        }
        if let Some(site) = q.resources[pi].place_mut().and_then(|p| p.site.as_mut()) {
            relay_site(site, markers);
        }
        put_back_placements(q, host, &mut RepairReport::default());
        relaid += 1;
    }
    relaid
}

/// One quest's part of the pass: its placements put back, a link for each Place that holds targets, its reveals
/// filed again and its topics where it never had any.
pub fn repair_quest(q: &mut Quest, host: &mut dyn RepairHost, report: &mut RepairReport) {
    put_back_placements(q, host, report);
    for i in 0..q.resources.len() {
        let r = &q.resources[i];
        if !place_holds_targets(q, r.place().and_then(|p| p.site.as_ref())) {
            continue;
        }
        let name = r.symbol.name.clone();
        if q.site_links.iter().any(|l| l.place.name == name) {
            continue;
        }
        host.create_site_link(q, &name);
        report.relinked += 1;
    }
    let reveals: Vec<String> = q
        .tasks
        .iter()
        .flat_map(|t| &t.actions)
        .filter(|a| a.is_complete)
        .filter_map(|a| match &a.kind {
            Kind::RevealLocation(r) => Some(r.place_symbol.name.clone()),
            _ => None,
        })
        .collect();
    for place in reveals {
        let Some(sd) = place_of(q, &place).and_then(|r| r.place()).and_then(|p| p.site.as_ref()) else { continue };
        match host.discover_location(&sd.region_name, &sd.location_name) {
            Ok(true) => report.revealed += 1,
            Ok(false) => {}
            Err(Threw) => report.failed += 1,
        }
    }
    if !host.has_quest_topics(q) {
        host.add_quest_topics(q);
        report.topics += 1;
    }
}

/// `repairActiveQuests`: the pass over every running quest not set aside, then the mount where the player stands.
/// Answers the counts and the line the player reads.
pub fn repair_active_quests<'q>(
    quests: impl IntoIterator<Item = &'q mut Quest>,
    host: &mut dyn RepairHost,
) -> (RepairReport, String) {
    let mut report = RepairReport::default();
    let quests: Vec<&mut Quest> = quests.into_iter().filter(|q| quest_running(q) && q.shelved_at.is_none()).collect();
    report.quests = quests.len();
    for q in quests {
        repair_quest(q, host, &mut report);
    }
    match host.mount_current_site() {
        Ok(true) => report.elsewhere = true,
        Ok(false) => {}
        Err(Threw) => report.failed += 1,
    }
    let text = quest_repair_text(&report);
    (report, text)
}

/// `questElsewhereLine`.
pub const QUEST_ELSEWHERE_LINE: &str =
    "Your quest's targets in this dungeon are only in your own instance. Leave and enter again, choosing Your instance.";

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// `questRepairText`: the line the player reads after a repair (English).
pub fn quest_repair_text(r: &RepairReport) -> String {
    if r.quests == 0 {
        return "You have no active quests to repair.".into();
    }
    let put: Vec<String> = [(r.people, "person", "people"), (r.items, "item", "items"), (r.foes, "foe", "foes")]
        .iter()
        .filter(|(n, _, _)| *n > 0)
        .map(|(n, one, many)| plural(*n, one, many))
        .collect();
    let mut parts = Vec::new();
    if !put.is_empty() {
        parts.push(format!("put back {}", put.join(", ")));
    }
    if r.relinked > 0 {
        parts.push(format!("reconnected {}", plural(r.relinked, "place", "places")));
    }
    if r.revealed > 0 {
        parts.push(format!("marked {} on your map", plural(r.revealed, "location", "locations")));
    }
    if r.topics > 0 {
        parts.push(format!("restored what people know about {}", plural(r.topics, "quest", "quests")));
    }
    let head = if !parts.is_empty() {
        format!("Quests repaired: {}.", parts.join("; "))
    } else if r.elsewhere {
        QUEST_ELSEWHERE_LINE.to_string()
    } else if r.quests == 1 {
        "Nothing was missing from your active quest.".to_string()
    } else {
        format!("Nothing was missing from your {} active quests.", r.quests)
    };
    let said = if !parts.is_empty() && r.elsewhere { format!("{head} {QUEST_ELSEWHERE_LINE}") } else { head };
    if r.failed > 0 {
        format!("{said} {} could not be checked.", plural(r.failed, "part", "parts"))
    } else {
        said
    }
}
