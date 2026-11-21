//! src/ui/familyPages.js's provider reads (src/scenes/legacyHost.js `switchRefusal`, `mantleRefusal`; world.js
//! `setFamilyProvider`) over a family record the account holds (`/v1/realm/lineages`): the person's card
//! (`personCard`, `personChips`, `ageWord`, `livesLine`), Play as and Pass the mantle with their refusals, the House
//! page (`drawHousePage`, `deedLine`) and the guide (`familyGuide`). The law is dfo-tail's legacy port.
//! The presses (legacyHost.js switchTo, passMantle, moveFamilySeat, markHome) are taken by [`take_press`]: the line
//! written through the realm (realmLineagePut), the switch a join of the member's own realm character, the mantle the
//! elder's tombstone (realmDie 'retired').
// The dials (legacySettings) are the room's online value, else the player's saved switch (modSettings.js
// `dfjs-mod-settings` in the app's storage), else the declared default.

use dfo_tail::legacy::{age, family as fam, household};
use dfo_ui_social::family::{CardAct, HouseView, Model};
use serde_json::Value;

/// What the provider reads of the world (legacyHost.js deps): a fight near, the dials, the place stood.
#[derive(Debug, Clone, Default)]
pub struct Ctx {
    pub in_fight: bool,
    /// `legacySettings()`.
    pub settings: Value,
    /// legacyHost.js `placeHere()`: the town stood, `{ region, loc, mapId }`.
    pub here: Option<Value>,
}

/// LEGACY_TEXT.fight.
pub const FIGHT: &str = "Not while you are in a fight.";

/// The world as the provider reads it.
// shortcut: inFight is a monster within FIGHT_NEAR metres (the JS reads the foes' senses: areEnemiesNearby, a duel,
// a hostile ship); upgrade when the client keeps the foes' AI state.
pub fn ctx_of(world: &dfo_net::intent::NetWorld) -> Ctx {
    use dfo_intent::{MobileKind, WorldSource};
    const FIGHT_NEAR: f32 = 27.0;
    let v = world.view();
    let eye = v.pose.eye;
    let in_fight = v.mobiles.iter().any(|m| {
        matches!(m.kind, MobileKind::Monster { .. }) && (m.feet[0] - eye[0]).hypot(m.feet[2] - eye[2]) < FIGHT_NEAR
    });
    let page = dfo_realm::settings::mods::Page { online: true, room_roll: 0 };
    let store = saved_switches();
    let dial = |k: &str| store.get(fam::LEGACY_MOD, k, page).unwrap_or(Value::Null);
    let settings = dfo_tail::legacy::leaf::legacy_settings(&dial);
    Ctx { in_fight, settings, here: v.place.as_ref().and_then(town_here) }
}

/// modSettings.js `load()`: the player's saved switches, from the app's net storage (appStorage's seam).
// shortcut: read once a run; a switch changed while playing is read at the next start. Upgrade when the client
// writes the switches itself.
fn saved_switches() -> &'static dfo_realm::settings::mods::ModStore {
    use dfo_net::identity::Storage;
    static STORE: std::sync::OnceLock<dfo_realm::settings::mods::ModStore> = std::sync::OnceLock::new();
    STORE.get_or_init(|| {
        let dir = crate::store::config_dir().map(|d| d.join("net"));
        let raw = dir.and_then(|d| dfo_net::identity::FileStorage::new(d).get(dfo_realm::settings::mods::STORE_KEY));
        dfo_realm::settings::mods::ModStore::load(raw.as_deref()).0
    })
}

/// placeHere's town (world.js `town: (h) => ...`): an exterior stood on a town's pixel (`isTownEntry`). On the Bay the
/// map names it; past the Bay the world's own places do (a capital's slice, an Arena city, town or village).
// shortcut: inside a building no town is read.
/// The pixel last read and its town.
type TownAt = ((i32, i32), Option<Value>);

fn town_here(place: &dfo_intent::Place) -> Option<Value> {
    let dfo_intent::Place::Exterior { px, py, region, location } = place else { return None };
    // read once a pixel: the map file is not read again while the player stands on it
    thread_local! {
        static AT: std::cell::RefCell<Option<TownAt>> = const { std::cell::RefCell::new(None) };
    }
    AT.with(|c| {
        let mut c = c.borrow_mut();
        match &*c {
            Some((k, v)) if *k == (*px, *py) => v.clone(),
            _ => {
                let v = if dfo_travel::world::in_bay(f64::from(*px), f64::from(*py)) {
                    town_at_pixel(*px, *py)
                } else {
                    town_past_the_bay(*px, *py, region, location)
                };
                *c = Some(((*px, *py), v.clone()));
                v
            }
        }
    })
}

/// The world's places past the Bay (dfo-scene's bake, as worldPlaces' `tesa` rows stand them), read once.
fn past_bay() -> Option<&'static dfo_scene::places::PlacesBake> {
    static BAKE: std::sync::OnceLock<Option<dfo_scene::places::PlacesBake>> = std::sync::OnceLock::new();
    BAKE.get_or_init(|| dfo_scene::places::PlacesBake::load_default().ok()).as_ref()
}

/// pastBayRows.js's row on (px, py) as placeHere's town: a capital's slice (a TownCity, its map id capitalPlaceId)
/// or an Arena place (arenaPlaceId; every kind a town). The region is the province; the name the place's, else the
/// name the server gave the place stood.
fn town_past_the_bay(px: i32, py: i32, region: &str, location: &str) -> Option<Value> {
    town_in(past_bay()?, px, py, region, location)
}

fn town_in(bake: &dfo_scene::places::PlacesBake, px: i32, py: i32, region: &str, location: &str) -> Option<Value> {
    use dfo_rulesg::past_bay_rows::capital_place_id;
    let or = |a: &str, b: &str| if a.is_empty() { b.to_string() } else { a.to_string() };
    if let Some((k, s, _, _)) = bake.capital_on(px, py) {
        let d = &dfo_scene::places::CAPITALS[k].dims;
        let centre = (d.my * d.w + d.mx) as usize;
        let so = if s == centre { 0 } else { 1 + if s < centre { s } else { s - 1 } };
        let key = dfo_scene::places::CAPITALS[k].key;
        return Some(serde_json::json!({ "region": or(region, key), "loc": or(location, key),
            "mapId": capital_place_id(k as f64, so as f64) }));
    }
    let p = bake.arena_on(px, py)?;
    Some(serde_json::json!({ "region": or(region, &p.province), "loc": or(location, &p.name),
        "mapId": dfo_scene::places::arena_place_id(p) }))
}

fn town_at_pixel(px: i32, py: i32) -> Option<Value> {
    let (px, py) = (&px, &py);
    let bytes = crate::places::maps_bytes(&dfo_assets::arena2_path()?).ok()?;
    let [a, b, c] = &bytes;
    let maps = dfo_assets::maps::MapsFile::new(a, b, c).ok()?;
    // BAY-OWN: MAPS.BSA's region table is the Bay's own data
    let ri = maps.region_index_at(*px, *py);
    let reg = maps.region(usize::try_from(ri).ok()?).ok()?;
    let i = reg.map_table.iter().position(|row| {
        let lon = i32::try_from(row.longitude).unwrap_or(0);
        let lat = i32::try_from(row.latitude).unwrap_or(0);
        dfo_assets::maps::longitude_latitude_to_map_pixel(lon, lat) == (*px, *py)
    })?;
    let row = &reg.map_table[i];
    let e = serde_json::json!({ "locationType": row.location_type });
    dfo_tail::legacy::places::is_town_entry(Some(&e)).then(|| {
        serde_json::json!({ "region": reg.name, "loc": reg.map_names.get(i).cloned().unwrap_or_default(),
            "mapId": row.map_id as u32 })
    })
}

/// legacyHost.js `familySeatHere()`: the town stood, when it is not the seat already.
pub fn seat_here(f: &Value, ctx: &Ctx) -> Option<Value> {
    let me = fam::current_of(f)?;
    if f.get("pending").is_some_and(|v| !v.is_null()) || !fam::is_alive(Some(me)) {
        return None;
    }
    let t = ctx.here.clone()?;
    let seat = f.get("seat");
    let same = |k: &str| seat.and_then(|st| st.get(k)) == t.get(k);
    (!(same("loc") && same("region"))).then_some(t)
}

/// The shown line (a lineage entry `{ id, rev, record }`): the one whose record names the played character, else the
/// first.
pub fn mine(lines: &[Value], me: Option<&str>) -> Option<usize> {
    let names = |l: &Value| {
        let ps = l.pointer("/record/people").and_then(Value::as_array);
        ps.is_some_and(|ps| ps.iter().any(|p| me.is_some() && p.get("character").and_then(Value::as_str) == me))
    };
    lines.iter().position(names).or((!lines.is_empty()).then_some(0))
}

/// A Family window press (inbound_acct::FamilyAsk) taken over the save: legacyHost.js switchTo, passMantle,
/// moveFamilySeat, markHome. Each writes the line through the realm; what it says goes to the player.
/// The line a refused online switch says.
pub const SWITCH_SHUT: &str = "Your game could not be saved here right now, so you cannot switch. Your game is safe.";
/// The line a switch says while the last save is still going out.
pub const SWITCH_BUSY: &str = "Your game is being saved. Try again in a moment.";

pub fn take_press(world: &mut dfo_net::intent::NetWorld, e: &Value, minutes: Option<f64>, ctx: &Ctx) {
    use dfo_net::ui::inbound_acct::FamilyAsk;
    let Some(asked) = world.acct.family_asked.take() else { return };
    let me = e.get("id").and_then(Value::as_str);
    let lines = world.acct.lineages.clone().unwrap_or_default();
    let Some(l) = mine(&lines, me).and_then(|i| lines.get(i)) else { return };
    let mut f = l.get("record").cloned().unwrap_or(Value::Null);
    let (id, base) = (l.get("id").cloned().unwrap_or(Value::Null), l.get("rev").cloned().unwrap_or(Value::Null));
    let acct = &mut world.acct;
    match asked {
        FamilyAsk::Play(pid) => {
            let Some(p) = fam::person_of(&f, Some(&pid.into())).cloned() else { return };
            let Some(act) = play_act(&f, &p) else { return };
            if let Some(why) = act.why.or(ctx.in_fight.then(|| FIGHT.to_string())) {
                acct.said.push(why);
                return;
            }
            // world.js loadCharacter: online a member is a realm character of their own
            // shortcut: a member with no realm character yet (play's birth) is not born here; upgrade with the
            // realm's birth door (legacyRealmBirth).
            let cid = p.get("characterId").or(p.get("character")).and_then(Value::as_str).map(str::to_string);
            let Some(cid) = cid else {
                acct.said.push(format!("{} has no realm character yet.", s(&p, "given")));
                return;
            };
            // legacyHost.js switchTo saves first (saveNow): the driver's switch hands the last save over, then
            // joins the member. A save that was lost or is still going out refuses the switch.
            match acct.save_state {
                Some((true, _)) => acct.said.push(SWITCH_SHUT.into()),
                Some((_, true)) => acct.said.push(SWITCH_BUSY.into()),
                _ => acct.leave = Some(Some(cid)),
            }
        }
        FamilyAsk::Mantle => {
            let Some(p) = fam::current_of(&f).cloned() else { return };
            let Some(act) = mantle_act(&f, &p) else { return };
            if let Some(why) = act.why.or(ctx.in_fight.then(|| FIGHT.to_string())) {
                acct.said.push(why);
                return;
            }
            let rules = dfo_items::ItemRules::new(dfo_items::Rri::default());
            let items = e.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
            let name = fam::full_name_of(s(&p, "given"), s(&p, "surname"));
            let bequest: Vec<Value> = dfo_tail::legacy::heirloom::pick_heirloom(&rules, &items)
                .map(|it| {
                    let (line, house) = (f.get("id").cloned().unwrap_or_default(), f.get("surname").cloned());
                    let house = house.unwrap_or_default();
                    let of = p.get("id").cloned().unwrap_or_default();
                    dfo_tail::legacy::heirloom::mark_heirloom(&rules, it, &line, &house, &of, &name.clone().into())
                })
                .into_iter()
                .collect();
            let at = minutes.unwrap_or(0.0).floor();
            if let Some(q) = f
                .get_mut("people")
                .and_then(Value::as_array_mut)
                .and_then(|ps| ps.iter_mut().find(|q| q.get("id") == p.get("id")))
            {
                q["retired"] = at.into();
            }
            f["pending"] = serde_json::json!({ "fallenId": p.get("id"), "at": at, "estate": 0, "bequest": bequest });
            fam::touch(&mut f);
            // entomb: the realm's tombstone under the joined lease; no realm, no retirement (notSaved)
            if !acct.ask_die("retired") {
                acct.said.push("Your game could not be saved here right now.".into());
                return;
            }
            acct.lineage_put(&id, &f, &base);
        }
        FamilyAsk::Seat => {
            let Some(t) = seat_here(&f, ctx) else {
                let pending = f.get("pending").is_some_and(|v| !v.is_null());
                acct.said.push(if pending {
                    "Wait until the Succession is settled.".into()
                } else {
                    "To move the family seat, stand anywhere in another town, or at a home your family owns.".into()
                });
                return;
            };
            let wall = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
            let was = f.pointer("/seat/at").and_then(Value::as_f64).unwrap_or(0.0);
            let mut seat = t.clone();
            seat["at"] = (was + 1.0).max(wall as f64).into();
            f["seat"] = seat;
            let named = fam::name_at_seat(&mut f);
            fam::touch(&mut f);
            acct.lineage_put(&id, &f, &base);
            acct.said.push(format!("The house moves its seat: {} is your family's seat.", s(&t, "loc")));
            if named {
                let w = dfo_tail::legacy::leaf::house_word(f.get("surname"));
                acct.said.push(format!("Your house takes its seat's name: the house of {w}."));
            }
        }
        FamilyAsk::Home(i) => {
            let Some(h) = f.get("houses").and_then(Value::as_array).and_then(|hs| hs.get(i)).cloned() else { return };
            if household::set_family_home(&mut f, &h) {
                fam::touch(&mut f);
                acct.lineage_put(&id, &f, &base);
            }
        }
    }
}

/// The mantle's Succession (world.js openLegacySuccession over legacyHost.js `fallOutcome`), while it waits.
pub fn succession(
    world: &dfo_net::intent::NetWorld,
    e: &Value,
    ctx: &Ctx,
) -> Option<dfo_ui_systems::legacy::Succession> {
    if !world.acct.heir_wait {
        return None;
    }
    let lines = world.acct.lineages.as_deref().unwrap_or_default();
    let f = lines.get(mine(lines, e.get("id").and_then(Value::as_str))?)?.get("record")?;
    let fall = dfo_tail::legacy::host::fall_outcome(f, Some(&ctx.settings));
    (!fall.is_null()).then(|| crate::hosts::windows::legacy::succession_of(f, &fall))
}

/// The Succession's press: legacyHost.js `succeed(choice)` (the heir made current, of age, then played) or `endLine`.
// shortcut: a newborn heir is not born online (addChild, legacyRealmBirth); upgrade with the realm's birth door.
pub fn take_heir(world: &mut dfo_net::intent::NetWorld, e: &Value, minutes: Option<f64>) {
    let Some(asked) = world.acct.heir_asked.take() else { return };
    let lines = world.acct.lineages.clone().unwrap_or_default();
    let Some(l) = mine(&lines, e.get("id").and_then(Value::as_str)).and_then(|i| lines.get(i)) else { return };
    let mut f = l.get("record").cloned().unwrap_or(Value::Null);
    let (id, base) = (l.get("id").cloned().unwrap_or(Value::Null), l.get("rev").cloned().unwrap_or(Value::Null));
    let acct = &mut world.acct;
    let Some(key) = asked else {
        fam::end_family(&mut f, minutes.unwrap_or(0.0).floor().into());
        acct.lineage_put(&id, &f, &base);
        acct.heir_wait = false;
        acct.leave = Some(None);
        return;
    };
    if key == "newborn" {
        acct.said.push("A newborn heir cannot be raised online yet. Choose a grown member of the house.".into());
        acct.open_succession = true;
        return;
    }
    let pid = key.strip_prefix('p').and_then(|n| n.parse::<i64>().ok()).map(Value::from);
    let heir = fam::person_of(&f, pid.as_ref())
        .cloned()
        .filter(|h| fam::is_alive(Some(h)) && kind(h) == "member" && h.get("retired").is_none_or(Value::is_null));
    let Some(heir) = heir else {
        acct.said.push("That one cannot take up the name now.".into());
        acct.open_succession = true;
        return;
    };
    if let Some(q) = f
        .get_mut("people")
        .and_then(Value::as_array_mut)
        .and_then(|ps| ps.iter_mut().find(|q| q.get("id") == heir.get("id")))
    {
        q["minor"] = false.into();
    }
    fam::set_current(&mut f, heir.get("id").unwrap_or(&Value::Null));
    fam::touch(&mut f);
    acct.lineage_put(&id, &f, &base);
    acct.heir_wait = false;
    let cid = heir.get("characterId").or(heir.get("character")).and_then(Value::as_str).map(str::to_string);
    if cid.is_none() {
        acct.said.push(format!("{} has no realm character yet.", s(&heir, "given")));
    }
    acct.leave = Some(cid);
}

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0),
        Some(Value::String(t)) => !t.is_empty(),
        _ => true,
    }
}

fn kind(p: &Value) -> &str {
    p.get("kind").and_then(Value::as_str).unwrap_or("member")
}

fn name(p: &Value) -> String {
    fam::full_name_of(s(p, "given"), s(p, "surname"))
}

pub fn model_of(f: &Value) -> Model {
    if s(f, "model") == "enduring" {
        Model::Enduring
    } else {
        Model::Bloodline
    }
}

/// familyPages.js `raceWord`.
fn race_word(race: &str) -> String {
    match race {
        "DarkElf" => "Dark Elf".into(),
        "HighElf" => "High Elf".into(),
        "WoodElf" => "Wood Elf".into(),
        r => r.into(),
    }
}

/// familyPages.js `identityLine`.
pub fn identity_line(p: &Value) -> String {
    let race = race_word(s(p, "race"));
    if kind(p) != "member" {
        let house = p.pointer("/realm/house").and_then(dfo_seats::house::house_line);
        return match house {
            Some(h) if kind(p) == "player" => format!("{race} - {h}"),
            _ => race,
        };
    }
    let level = p.get("level").and_then(Value::as_f64).unwrap_or(1.0);
    let lv = if truthy(p.get("characterId")) || level > 1.0 { format!(", level {level}") } else { String::new() };
    format!("{race} {}{lv}", s(p, "className"))
}

/// world.js `legacyDateText`: "day month, 3E year".
pub fn date_text(minutes: f64) -> String {
    let d = dfo_travel::clock::date_from_classic_minutes(minutes.floor().max(0.0));
    let month = dfo_ui_marks::quest::MONTH_NAMES.get(d.month as usize).copied().unwrap_or("");
    format!("{} {month}, 3E {}", d.day + 1.0, d.year)
}

/// familyPages.js `personChips`.
pub fn person_chips(f: &Value, p: &Value) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let died = p.get("died").filter(|d| !d.is_null());
    let current = p.get("id").is_some() && p.get("id") == f.get("currentId");
    if let Some(d) = died {
        out.push(
            match s(d, "cause") {
                "years" => "Died of years",
                "gone" => "Gone from the realm",
                _ => "Fallen",
            }
            .into(),
        );
    }
    let rest =
        died.and_then(|_| f.get("remains").and_then(Value::as_array)?.iter().find(|r| r.get("of") == p.get("id")));
    match rest {
        Some(r) if s(r, "state") == "rested" => out.push("At peace".into()),
        Some(r) => out.push(if s(r, "state") == "taken" { "Carried home" } else { "Lies unclaimed" }.into()),
        None if current => out.push("Played".into()),
        None if truthy(p.get("retired")) || p.get("retired").is_some_and(|r| r.is_number()) => {
            out.push("Retired".into())
        }
        None => {}
    }
    if died.is_none() && model_of(f) == Model::Enduring && age::is_elder(Some(p), None) {
        out.push("Elder".into());
    }
    match kind(p) {
        "resident" => out.push("Wed into the house".into()),
        "player" => out.push("Wed from another house".into()),
        "union" => out.push(dfo_tail::legacy::union_kin::raised_word(p)),
        _ => {}
    }
    let minor = truthy(p.get("minor"));
    if died.is_none() && minor {
        out.push("A child".into());
    }
    if died.is_none() && p.get("characterId").is_none_or(Value::is_null) && !current && kind(p) == "member" {
        out.push("Not yet played".into());
    }
    if died.is_none()
        && kind(p) == "member"
        && model_of(f) == Model::Bloodline
        && p.get("heir") == Some(&Value::Bool(true))
    {
        out.push("Has an heir".into());
    }
    out
}

/// familyPages.js `ageWord`.
fn age_word(f: &Value, p: &Value) -> Option<String> {
    let died = p.get("died").is_some_and(|d| !d.is_null());
    if kind(p) != "member" || (truthy(p.get("minor")) && !died) {
        return None;
    }
    let a = age::age_of(Some(p), None);
    if died {
        return Some(format!("{a} at death"));
    }
    (model_of(f) == Model::Enduring).then(|| format!("{a} of {}", age::span_of(p.get("race"))))
}

/// familyPages.js `livesLine`.
pub fn lives_line(f: &Value, p: &Value) -> Option<String> {
    let alive = fam::is_alive(Some(p));
    if alive && kind(p) == "player" {
        return Some("With their own house, wherever its road leads".into());
    }
    if !alive || kind(p) != "member" || p.get("id") == f.get("currentId") {
        return None;
    }
    let home = household::home_of(f, p);
    if home.is_null() {
        return Some("Out on their own travels".into());
    }
    if truthy(home.get("lent")) {
        let seat = f.pointer("/seat/loc").and_then(Value::as_str).unwrap_or("the family seat");
        return Some(format!("In {seat}, among its townsfolk"));
    }
    let houses = f.get("houses").and_then(Value::as_array).cloned().unwrap_or_default();
    let h = houses.iter().find(|x| household::same_house(Some(x), Some(&home)));
    let loc = h.map(|h| s(h, "location")).unwrap_or("");
    let at = if loc.is_empty() { String::new() } else { format!(" in {loc}") };
    Some(if household::same_house(Some(&home), household::family_home(f)) {
        format!("At the family home{at}")
    } else {
        format!("In their own house{at}")
    })
}

/// familyPages.js `deedLine`.
pub fn deed_line(f: &Value, h: &Value) -> String {
    let Some(holder) = fam::person_of(f, h.get("by")) else { return "A deed of the house".into() };
    let n = name(holder);
    if !fam::is_alive(Some(holder)) {
        return format!("The late {n}'s deed, which passes to whoever carries on the line");
    }
    match h.get("from").filter(|v| v.is_i64() || v.is_u64()).and_then(|id| fam::person_of(f, Some(id))) {
        Some(from) => format!("{n}'s deed, left by {}", name(from)),
        None => format!("{n}'s deed"),
    }
}

const STAT_KEYS: [&str; 8] =
    ["strength", "intelligence", "willpower", "agility", "endurance", "personality", "speed", "luck"];

fn cap(k: &str) -> String {
    let mut c = k.chars();
    c.next().map_or(String::new(), |h| h.to_uppercase().chain(c).collect())
}

/// familyPages.js `personCard`'s lines, in the card's order: the name, the identity, the generation, the chips, the
/// facts, the attributes (or the blood), the skill groups and the kin.
pub fn card_lines(f: &Value, p: &Value) -> Vec<String> {
    let mut out = vec![name(p), identity_line(p)];
    if kind(p) == "member" {
        let word = dfo_tail::legacy::leaf::house_word(f.get("surname"));
        let of = if word.is_empty() { String::new() } else { format!(" of {word}") };
        let gen = p.get("gen").and_then(Value::as_i64).unwrap_or(0);
        out.push(format!("Generation {} of the house{of}", gen + 1));
    }
    let chips = person_chips(f, p);
    if !chips.is_empty() {
        out.push(chips.join(" · "));
    }
    if let Some(a) = age_word(f, p) {
        out.push(format!("Age: {a}"));
    }
    if let Some(b) = p.get("born").and_then(Value::as_f64).filter(|b| *b != 0.0) {
        out.push(format!("Born: {}", date_text(b)));
    }
    if let Some(d) = p.get("died").filter(|d| !d.is_null()) {
        if s(d, "cause") != "gone" {
            out.push(format!("Died: {}", date_text(d.get("at").and_then(Value::as_f64).unwrap_or(0.0))));
        }
        if let Some(loc) = d.pointer("/place/loc").filter(|l| truthy(Some(l))) {
            let label = if matches!(s(d, "cause"), "fell" | "slain") { "Fell at" } else { "Died at" };
            let loc = loc.as_str().map_or_else(|| loc.to_string(), str::to_string);
            out.push(format!("{label}: {loc}"));
        }
    }
    let toll = p.get("toll").and_then(Value::as_i64).unwrap_or(0);
    if model_of(f) == Model::Enduring && toll > 0 {
        out.push(format!("Arkay\u{2019}s toll: {toll} years"));
    }
    if let Some(l) = lives_line(f, p) {
        out.push(format!("Lives: {l}"));
    }
    if let Some(st) = p.get("stats").filter(|v| v.is_object()) {
        out.push("Attributes".into());
        for k in STAT_KEYS {
            let v = st.get(k).map(|v| v.to_string()).unwrap_or_default();
            out.push(format!("{}: {v}", cap(k)));
        }
    } else if let Some(b) =
        p.get("blood").filter(|b| STAT_KEYS.iter().any(|k| b.get(k).and_then(Value::as_f64).unwrap_or(0.0) > 0.0))
    {
        out.push("The blood".into());
        for k in STAT_KEYS {
            if let Some(v) = b.get(k).and_then(Value::as_f64).filter(|v| *v > 0.0) {
                out.push(format!("{}: +{v}", cap(k)));
            }
        }
    }
    for (label, key) in [("Primary skills", "primary"), ("Major skills", "major"), ("Minor skills", "minor")] {
        let ids: Vec<i64> = p
            .pointer(&format!("/groups/{key}"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_i64)
            .collect();
        if ids.is_empty() {
            continue;
        }
        out.push(label.into());
        for id in ids {
            let sk = dfo_sheet::skills::SKILL_NAMES_EN
                .get(id as usize)
                .map_or_else(|| format!("Skill {id}"), |n| n.to_string());
            let k = id.to_string();
            let v = match p.get("skills") {
                Some(sv) if sv.is_object() || sv.is_array() => {
                    sv.get(&k).or_else(|| sv.get(id as usize)).map(|v| v.to_string()).unwrap_or_default()
                }
                _ => p
                    .get("hearth")
                    .and_then(|h| h.get(&k).or_else(|| h.get(id as usize)))
                    .and_then(Value::as_f64)
                    .filter(|v| *v != 0.0)
                    .map(|v| format!("+{v}"))
                    .unwrap_or_default(),
            };
            out.push(format!("{sk}: {v}"));
        }
    }
    let kin = |label: &str, list: Vec<&Value>, out: &mut Vec<String>| {
        if !list.is_empty() {
            out.push(format!("{label}: {}", list.iter().map(|k| name(k)).collect::<Vec<_>>().join(", ")));
        }
    };
    kin("Parents", fam::parents_of(f, Some(p)), &mut out);
    kin("Spouse", p.get("spouse").and_then(|sp| fam::person_of(f, Some(sp))).into_iter().collect(), &mut out);
    kin("Siblings", fam::siblings_of(f, Some(p)), &mut out);
    kin("Children", fam::children_of(f, Some(p)), &mut out);
    out
}

/// legacyHost.js `switchRefusal(id)`: 'none' (no press at all) as `None`, else the press with its reason, if any.
pub fn play_act(f: &Value, p: &Value) -> Option<CardAct> {
    let retired = p.get("retired").is_some_and(|r| !r.is_null());
    if !fam::is_alive(Some(p)) || kind(p) != "member" || p.get("id") == f.get("currentId") || retired {
        return None;
    }
    let given = s(p, "given");
    let why = if f.get("pending").is_some_and(|v| !v.is_null()) {
        Some("Wait until the Succession is settled.".to_string())
    } else if truthy(p.get("minor")) {
        Some(format!("{given} is still a child. They come of age when the mantle passes to them."))
    } else {
        None
    };
    let n = name(p);
    let arm_text = if truthy(p.get("characterId")) {
        format!("{n} picks up where they left off. Your game is saved where you stand.")
    } else {
        format!("{n} sets out for the first time from the family seat. Your game is saved where you stand.")
    };
    Some(CardAct { label: format!("Play as {given}"), armed_label: format!("Yes, play as {given}"), arm_text, why })
}

/// legacyHost.js `mantleRefusal`, offered on the played elder's card of an Enduring house.
pub fn mantle_act(f: &Value, p: &Value) -> Option<CardAct> {
    let played = p.get("id").is_some() && p.get("id") == f.get("currentId");
    if !played || model_of(f) != Model::Enduring || !age::is_elder(Some(p), None) {
        return None;
    }
    let given = s(p, "given");
    let why = f.get("pending").filter(|v| !v.is_null()).map(|_| "Wait until the Succession is settled.".to_string());
    Some(CardAct {
        label: "Pass the mantle".into(),
        armed_label: "Yes, pass the mantle".into(),
        arm_text: format!(
            "{given} will retire for good, to keep the house. Press again to choose who carries the line on."
        ),
        why,
    })
}

/// familyPages.js `drawHousePage`.
pub fn house_view(f: &Value) -> HouseView {
    let people: Vec<&Value> = f.get("people").and_then(Value::as_array).into_iter().flatten().collect();
    let me = fam::current_of(f);
    let mut facts = vec![("Model".to_string(), dfo_ui_social::family::model_word(model_of(f)).to_string())];
    let seat = f.get("seat").filter(|v| truthy(v.get("loc")));
    facts.push((
        "Seat".into(),
        match seat {
            Some(st) => format!("{}, {}", s(st, "loc"), s(st, "region")),
            None => "None yet (the first town you stand in)".into(),
        },
    ));
    let gens = 1 + people
        .iter()
        .filter(|p| kind(p) == "member")
        .map(|p| p.get("gen").and_then(Value::as_i64).unwrap_or(0))
        .max()
        .unwrap_or(0);
    facts.push(("Generations".into(), gens.to_string()));
    let living = people.iter().filter(|p| fam::is_alive(Some(p)) && kind(p) == "member").count();
    facts.push(("Living".into(), living.to_string()));
    let fallen_n = people.iter().filter(|p| p.get("died").is_some_and(|d| !d.is_null()) && kind(p) == "member").count();
    facts.push(("Fallen".into(), fallen_n.to_string()));
    if let Some(me) = me {
        facts.push(("Head of the house".into(), name(me)));
    }
    if let Some(at) = f.get("founded").and_then(Value::as_f64).filter(|v| *v != 0.0) {
        facts.push(("Founded".into(), date_text(at)));
    }
    let home = household::family_home(f);
    let homes = f
        .get("houses")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|h| {
            let is_home = household::same_house(Some(h), home);
            let loc = if s(h, "location").is_empty() { "A house" } else { s(h, "location") };
            let place = if is_home { format!("{loc} - the family home") } else { loc.to_string() };
            (place, deed_line(f, h), !is_home)
        })
        .collect();
    let mut fallen: Vec<&&Value> = people
        .iter()
        .filter(|p| p.get("died").is_some_and(|d| !d.is_null() && s(d, "cause") != "gone") && kind(p) != "union")
        .collect();
    let at = |p: &Value| p.pointer("/died/at").and_then(Value::as_f64).unwrap_or(0.0);
    fallen.sort_by(|a, b| at(b).partial_cmp(&at(a)).unwrap_or(std::cmp::Ordering::Equal));
    let fallen = fallen
        .into_iter()
        .map(|p| {
            let d = &p["died"];
            let by = s(d, "by");
            let how = match s(d, "cause") {
                "years" => "died of their years".to_string(),
                "slain" if !by.is_empty() => format!("was slain by {by}"),
                "slain" => "was slain".into(),
                _ if !by.is_empty() => format!("fell to {by}"),
                _ => "fell".into(),
            };
            let wed = if kind(p) == "member" { "" } else { " (wed into the house)" };
            let loc = d.pointer("/place/loc").and_then(Value::as_str).filter(|l| !l.is_empty());
            let mut words = vec![how];
            if let Some(l) = loc {
                words.push(format!("at {l}"));
            }
            words.push(format!("on {}", date_text(at(p))));
            (format!("{} - {}{wed}", name(p), identity_line(p)), words.join(" "))
        })
        .collect();
    let seat_hint =
        seat.is_some() && f.get("pending").is_none_or(Value::is_null) && me.is_some_and(|m| fam::is_alive(Some(m)));
    HouseView {
        title: {
            let w = dfo_tail::legacy::leaf::house_word(f.get("surname"));
            if w.is_empty() {
                "The House".into()
            } else {
                format!("The House of {w}")
            }
        },
        model: model_of(f),
        facts,
        // familySeatHere is the provider's (Family::house, over the place stood)
        seat_here: None,
        seat_hint,
        seat: seat.map(|st| s(st, "loc").to_string()),
        homes,
        world_note: "Your family lives in the world while you play one of them. Talk to one to play as them.".into(),
        fallen,
    }
}

/// familyPages.js `familyGuide(model, tollShare)`; the numbers are the legacy law's (dfo-tail's consts).
pub fn family_guide(model: Option<Model>, toll_share: f64) -> Vec<(String, String)> {
    let pct = |f: f64| format!("{}%", (f * 100.0).round());
    let enduring = format!(
        "In an Enduring house a death is not the end, but it costs years: Arkay's toll takes {} of your race's lifespan each time (vampires and werebeasts pay none). From {} of your lifespan you are an Elder, and once it is spent, your next death is final.",
        pct(toll_share),
        pct(age::ELDER_SHARE)
    );
    let bloodline = "In a Bloodline house every death is final.";
    let death = match model {
        Some(Model::Bloodline) => bloodline.to_string(),
        Some(Model::Enduring) => enduring,
        None => format!("{enduring} {bloodline} A house's model is chosen once, when its founder is made."),
    };
    let rows: [(&str, String); 8] = [
        ("Your house", "You belong to a family with a surname, a seat town and a family tree. Every member has their own face, age, stats and skills, and any grown, living member of the blood can be played.".into()),
        ("Death", death),
        ("Who carries on", "At a final death you choose who carries the line: any grown, living member of the blood who has not retired, or a newborn heir of the fallen if one is born. In a Bloodline house, the tree shows Has an heir on a member who will leave one, and an Elder who passes the mantle can always choose a newborn. Heirs are born in the family seat. With nobody left, the line ends and goes to the Hall of Ancestors.".into()),
        ("What carries on", "Whoever carries the line on receives the estate: a quarter of the gold the fallen carried, at most 9,900. A newborn is also born with the blood (up to +3 on each stat, from the better parent's) and the hearth (up to +3 on each of a parent's primary and major skills).".into()),
        ("Heirlooms and remains", "When one of the house dies for good, their best weapon or armor may stay where they fell as an heirloom, with their remains and a tenth of their purse (at most 2,500). The next of the line gets a quest to bring them home. An heirloom grows a step each time it is laid to rest beside the remains of the one who carried it (+5% damage or +2 armor a step, up to 5). Laying the remains to rest also gives +3 to the fallen's best skill (at most +9 on one skill).".into()),
        ("Marriage and children", "With the Living World on, befriend a townsperson (a regard of +40) - not one of the watch, a traveller or your own blood - by talking with them once a day; townsfolk take Blunt kindly and Polite ill, and a regard fades half a point for each of your days apart. Paying a compliment and giving a gift (50 gold) raise it faster, each once a day under Tell me about. You are told when they count you a friend. Then court them under Tell me about, once a day - and a compliment, a gift, a hug, and from 34 affection a kiss, each once a day, warm the courtship too. At 100 affection you can propose, and you are wed at the temple in their town. While you both live, there is a 1 in 4 chance of a child every 30 days you play as the married one, up to 6 children. You can only play a child once the line passes to them.".into()),
        ("Playing another", "Click anyone on the Family Tree to see their card. A grown, living member of the blood can be played from it with Play as, but not during a fight or while a Succession waits. An Enduring Elder can Pass the mantle and retire. With the Living World and Family In World on, your family lives in the world, and you can meet one of them there to play them.".into()),
        ("The tree", "Each plate is a person. \u{25c6} marks the one you play, and \u{271d} with a gray face marks the dead. A dotted line joins a married couple, and a solid line runs from parents to their children. Drag to move, and use the mouse wheel or + and \u{2212} to zoom.".into()),
    ];
    rows.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

/// The guide's numbers are the law's: a pin, so a change of the law's consts is seen here.
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_seat_past_the_bay_is_the_world_place_stood() {
        let bake = dfo_scene::places::PlacesBake::from_json(
            r#"{"version":1,"capitals":[],"country":[],"arena":[{"bx":-862,"by":300,"province":"Skyrim",
            "provinceIndex":3,"id":12,"kind":"town","name":"Riverwood","port":false,"climate":0,"look":0}]}"#,
        )
        .unwrap();
        let t = town_in(&bake, -862, 300, "", "").expect("a town past the Bay");
        assert_eq!((t["region"].as_str(), t["loc"].as_str()), (Some("Skyrim"), Some("Riverwood")));
        assert!(t["mapId"].as_u64().is_some());
        assert!(town_in(&bake, -861, 300, "", "").is_none());
        // the server's names stand over the bake's
        assert_eq!(town_in(&bake, -862, 300, "Skyrim", "Riverwood Hold").unwrap()["loc"], "Riverwood Hold");
    }

    #[test]
    fn guide_numbers_are_the_laws() {
        use dfo_tail::legacy::{heirloom as hl, marriage as mr};
        assert_eq!((hl::HEIRLOOM_GEN_MAX, hl::BLESSING_POINTS, hl::BLESSING_SKILL_MAX), (5.0, 3.0, 9.0));
        assert_eq!((mr::AFFECTION_MAX, mr::CHILD_DAYS, mr::CHILDREN_MAX), (100.0, 30.0, 6));
        let g = family_guide(Some(Model::Enduring), 0.06);
        assert!(g[1].1.contains("takes 6% of") && g[1].1.contains("From 75%"));
    }

    #[test]
    fn presses_write_the_line_and_play_the_member() {
        use dfo_net::ui::inbound_acct::FamilyAsk;
        let rec = json!({
            "id": "L1", "model": "enduring", "surname": "Hlaalu", "currentId": 1, "rev": 3,
            "seat": { "loc": "Daggerfall", "region": "Daggerfall" },
            "people": [
                { "id": 1, "given": "Ysolde", "surname": "Hlaalu", "characterId": "c1", "character": "c1", "gen": 0 },
                { "id": 2, "given": "Bran", "surname": "Hlaalu", "characterId": "c2", "gen": 1, "parents": [1] }
            ]
        });
        let mut w = dfo_net::intent::NetWorld::default();
        w.acct.lineages = Some(vec![json!({ "id": "L1", "rev": 3, "record": rec })]);
        let e = json!({ "id": "c1", "items": [] });
        // a fight near refuses the switch
        let fight = Ctx { in_fight: true, ..Ctx::default() };
        w.acct.family_asked = Some(FamilyAsk::Play(2));
        take_press(&mut w, &e, Some(10.0), &fight);
        assert_eq!(w.acct.said, vec![FIGHT.to_string()]);
        assert!(w.acct.leave.is_none());
        // a lost save refuses the switch, a busy one waits, a kept one plays the member (the driver saves first)
        w.acct.said.clear();
        w.acct.realm = Some(("r1".into(), "L".into(), 4.0));
        for (state, said) in [((true, false), SWITCH_SHUT), ((false, true), SWITCH_BUSY)] {
            w.acct.save_state = Some(state);
            w.acct.family_asked = Some(FamilyAsk::Play(2));
            take_press(&mut w, &e, Some(10.0), &Ctx::default());
            assert!(w.acct.leave.is_none() && w.acct.take_asks().is_empty());
            assert_eq!(w.acct.said.pop(), Some(said.to_string()));
        }
        w.acct.save_state = Some((false, false));
        w.acct.family_asked = Some(FamilyAsk::Play(2));
        take_press(&mut w, &e, Some(10.0), &Ctx::default());
        assert_eq!(w.acct.leave.take(), Some(Some("c2".into())));
        // the mantle's Succession: the heir chosen is made current and played
        w.acct.leave = None;
        w.acct.heir_wait = true;
        w.acct.heir_asked = Some(Some("p2".into()));
        take_heir(&mut w, &e, Some(10.0));
        assert_eq!(w.acct.leave, Some(Some("c2".into())));
        assert!(!w.acct.heir_wait);
        assert_eq!(w.acct.take_asks()[0].route, "realmLineagePut");
        w.acct.leave = None;
        // the seat moves to the town stood (Wayrest), said
        let here = Ctx { here: Some(json!({ "region": "Wayrest", "loc": "Wayrest", "mapId": 9 })), ..Ctx::default() };
        assert_eq!(seat_here(&rec, &here).unwrap()["loc"], "Wayrest");
        w.acct.family_asked = Some(FamilyAsk::Seat);
        take_press(&mut w, &e, Some(10.0), &here);
        assert!(w.acct.said.last().unwrap().contains("Wayrest is your family's seat"));
        assert!(format!("{:?}", w.acct.take_asks()[0].body).contains("Wayrest"));
    }

    #[test]
    fn card_play_mantle_and_house() {
        let f = json!({
            "model": "enduring", "surname": "Hlaalu", "currentId": 1,
            "seat": { "loc": "Daggerfall", "region": "Daggerfall" },
            "houses": [{ "mapId": 5, "buildingKey": 7, "location": "Daggerfall", "by": 1 }],
            "people": [
                { "id": 1, "given": "Ysolde", "surname": "Hlaalu", "race": "DarkElf", "className": "Nightblade", "level": 7, "characterId": "c1", "gen": 0, "startAge": 900, "children": [2] },
                { "id": 2, "given": "Bran", "surname": "Hlaalu", "race": "Breton", "className": "Knight", "level": 1, "gen": 1, "parents": [1] },
                { "id": 3, "given": "Aldric", "surname": "Hlaalu", "race": "Nord", "gen": 0, "died": { "cause": "slain", "by": "a troll", "at": 0 } }
            ]
        });
        let bran = &f["people"][1];
        let lines = card_lines(&f, bran);
        assert_eq!(lines[0], "Bran Hlaalu");
        assert_eq!(lines[1], "Breton Knight");
        assert!(lines.iter().any(|l| l == "Parents: Ysolde Hlaalu"));
        assert!(lines.iter().any(|l| l.contains("Not yet played")));
        let p = play_act(&f, bran).unwrap();
        assert_eq!(p.label, "Play as Bran");
        assert!(p.why.is_none());
        assert!(play_act(&f, &f["people"][0]).is_none(), "never the one played");
        assert!(mantle_act(&f, &f["people"][0]).is_some(), "an elder of an Enduring house");
        let h = house_view(&f);
        assert_eq!(h.title, "The House of Hlaalu");
        assert_eq!(h.homes[0].1, "Ysolde Hlaalu's deed");
        assert_eq!(h.fallen[0].1.split(" on ").next(), Some("was slain by a troll"));
    }
}
