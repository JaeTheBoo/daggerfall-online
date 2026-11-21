//! The corpse window and the corpse prefabs' hosts.
//!
//! - [`CorpsePrefabs`] (src/scenes/corpsePrefabHost.js over src/scenes/corpseMarker.js `createCorpsePrefabs`): a mod's
//!   prefab stood on a dead foe's body by its corpse flat's `<archive>_<record>`, its frames, and the body's fate told
//!   by its runner (`bg`: 1 taken away, 2 burnt to ash). What a spell does to a body is the world's; the host keeps the
//!   body's key (a dungeon's laid foe by its place and index; a street's has none) and the spell's hit sent to the foe's
//!   owner.
//! - [`CorpseWindow`]: the window over one body. It opens on a body within reach (`lootTargets`, an Activate) or on a
//!   window's press, and every take off it is an intent ([`CorpseAsk`]) that the bodies' hosts claim of the server
//!   (hosts::gs::body, gsBodyHost.js and gsLootHost.js's lane) or that asks a peer's body for its places (a peek,
//!   hosts::dungeon::body_loot, bodyLootHost.js). The list it shows is the server's composed view
//!   (src/systems/roomLoot.js `composeRoomView`, dfo-rulesi `compose_room_view`), never a list the client rolled.

use std::collections::{HashMap, HashSet};

use dfo_intent::{Intent, UiAsk};
use serde_json::{json, Map, Value};

pub const UNPORTED: &[(&str, &str)] = &[];

/// The window's screen name for its presses (`UiAsk.screen`).
pub const SCREEN: &str = "corpse";

/// The body a window is over.
#[derive(Clone, Debug, PartialEq)]
pub enum BodyRef {
    /// A foe the game server holds, by the encounter pool's key (`foeCorpse:<key>`).
    Held(u64),
    /// A peer's foe's body, by its owner and number (bodyLootHost.js's readers).
    Peer { from: String, seq: i64 },
    /// A dungeon layout foe's body (`corpse:N`), whose claims are the room's (hosts::dungeon::room_loot `door`).
    Layout(String),
}

impl BodyRef {
    /// A window's key: `foeCorpse:<key>` or `peerCorpse:<from>:<seq>`.
    pub fn parse(k: &str) -> Option<BodyRef> {
        if let Some(n) = k.strip_prefix("foeCorpse:") {
            return n.parse().ok().map(BodyRef::Held);
        }
        if k.strip_prefix("corpse:").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) {
            return Some(BodyRef::Layout(k.to_owned()));
        }
        let rest = k.strip_prefix("peerCorpse:")?;
        let (from, seq) = rest.rsplit_once(':')?;
        Some(BodyRef::Peer { from: from.to_owned(), seq: seq.parse().ok()? })
    }
}

/// What the window asks of the bodies' hosts. Intents only: the server judges every take.
#[derive(Clone, Debug, PartialEq)]
pub enum CorpseAsk {
    /// The window opened over a body: nothing is composed under it; a peer's body is peeked at once.
    Open(BodyRef),
    /// The window closed: its takes are read and claimed now.
    Close(BodyRef),
    /// `n` of row `row` taken off the list.
    Take { body: BodyRef, row: usize, n: f64 },
}

/// The window over one body.
#[derive(Default)]
pub struct CorpseWindow {
    /// The body the window is over.
    pub open: Option<BodyRef>,
    /// The row the plaque lights, which an Activate takes.
    pub lit: usize,
    /// Where the plaque was last drawn (its layout, the virtual pixels' mapping, its rows), for the pointer.
    pub drawn: Option<(dfo_ui_cards::loot_panel::LootLayout, dfo_ui::native::Metrics, usize)>,
    asks: Vec<CorpseAsk>,
}

impl CorpseWindow {
    /// One frame's intents: an Activate opens the nearest body of `targets` (hosts::combat::foes `loot_targets`,
    /// nearest first) while no window is open; the window's presses (`corpse` `open <key>`, `take <row> <n>`,
    /// `close`) open, take from and close it.
    ///
    /// While a held body's window is open, an Activate takes its lit row whole (`lit`, the first while none is
    /// picked), and the window closes when the body leaves reach (no longer among `targets`).
    pub fn hear(&mut self, intents: &[Intent], targets: &[String]) {
        if let Some(b @ BodyRef::Held(_)) = self.open.clone() {
            if !targets.iter().any(|t| BodyRef::parse(t).as_ref() == Some(&b)) {
                self.open = None;
                self.asks.push(CorpseAsk::Close(b));
            }
        }
        for i in intents {
            match i {
                Intent::Activate if self.open.is_none() => {
                    if let Some(b) = targets.iter().find_map(|t| BodyRef::parse(t)) {
                        self.show(b);
                    }
                }
                Intent::Activate => {
                    if let Some(body @ BodyRef::Held(_)) = self.open.clone() {
                        self.asks.push(CorpseAsk::Take { body, row: self.lit, n: f64::INFINITY });
                    }
                }
                Intent::Ui(a) if a.screen == SCREEN => self.press(a),
                _ => {}
            }
        }
    }

    fn show(&mut self, b: BodyRef) {
        if let Some(was) = self.open.take() {
            self.asks.push(CorpseAsk::Close(was));
        }
        self.asks.push(CorpseAsk::Open(b.clone()));
        self.open = Some(b);
        self.lit = 0;
    }

    /// A window's press.
    pub fn press(&mut self, a: &UiAsk) {
        match a.verb.as_str() {
            "open" => {
                if let Some(b) = a.args.first().and_then(|k| BodyRef::parse(k)) {
                    self.show(b);
                }
            }
            "take" => {
                let Some(body) = self.open.clone() else { return };
                let row = a.args.first().and_then(|r| r.parse().ok());
                let n = a.args.get(1).and_then(|n| n.parse::<f64>().ok()).unwrap_or(1.0);
                if let Some(row) = row.filter(|_| n > 0.0 && n.is_finite()) {
                    self.asks.push(CorpseAsk::Take { body, row, n: n.trunc().max(1.0) });
                }
            }
            "lit" => {
                if let Some(r) = a.args.first().and_then(|r| r.parse().ok()) {
                    self.lit = r;
                }
            }
            "close" => {
                if let Some(b) = self.open.take() {
                    self.asks.push(CorpseAsk::Close(b));
                }
            }
            _ => {}
        }
    }

    /// The plaque's row under window pixel (`x`, `y`), if it is drawn there.
    pub fn row_at(&self, x: f64, y: f64) -> Option<usize> {
        let (l, m, n) = self.drawn?;
        let (vx, vy) = ((x - m.ox) / m.s, (y - m.oy) / m.s);
        if vx < l.x || vx >= l.x + l.w || vy < l.rows_y || l.row_h <= 0.0 {
            return None;
        }
        let r = ((vy - l.rows_y) / l.row_h).floor() as usize;
        (r < n).then_some(r)
    }

    /// The pointer over the plaque lights the row under it.
    pub fn hover(&mut self, x: f64, y: f64) {
        if let Some(r) = self.row_at(x, y) {
            self.lit = r;
        }
    }

    /// A click on the plaque: the row under it is taken whole (classicLootPanel.js's row press). Whether it took it.
    pub fn click(&mut self, x: f64, y: f64) -> bool {
        let (Some(r), Some(body)) = (self.row_at(x, y), self.open.clone()) else { return false };
        self.lit = r;
        self.asks.push(CorpseAsk::Take { body, row: r, n: f64::INFINITY });
        true
    }

    /// The body went (risen, burnt, let go): its window closes with it.
    pub fn gone(&mut self, b: &BodyRef) {
        if self.open.as_ref() == Some(b) {
            self.open = None;
            self.asks.push(CorpseAsk::Close(b.clone()));
        }
    }

    /// The asks of this frame, oldest first, for the bodies' hosts.
    pub fn drain(&mut self) -> Vec<CorpseAsk> {
        std::mem::take(&mut self.asks)
    }
}

/// The window's rows as the loot plaque draws them (src/ui/classicLootPanel.js, dfo-ui-cards `loot_panel`): the
/// pieces the body's composed list shows, by name and stack; `mine` a row of this player's own bonus.
pub fn plaque_of(title: &str, list: &[Value], mine: &dyn Fn(usize) -> bool) -> dfo_ui_cards::loot_panel::LootFrame {
    use dfo_ui_cards::loot_panel::{LootFrame, LootRow};
    let name = |it: &Value| {
        ["name", "shortName"].iter().find_map(|k| it.get(*k).and_then(Value::as_str)).unwrap_or("?").to_owned()
    };
    let rows = list
        .iter()
        .enumerate()
        .map(|(i, it)| LootRow {
            name: name(it),
            stack: it.get("stackCount").and_then(Value::as_u64).unwrap_or(1) as u32,
            mine: mine(i),
        })
        .collect();
    LootFrame { title: title.to_owned(), rows, above: 0, rest: 0 }
}

/// A mod's prefab on a body (corpseMarker.js's `make(f, host)` answer).
pub trait CorpsePrefab {
    /// Each frame of the foes' clock while the body lies.
    fn frame(&mut self, _dt: f64) {}
    /// The trigger a spell's missile meets, `(center, radius)`, or None.
    fn sphere(&self) -> Option<([f64; 3], f64)> {
        None
    }
    /// A spell's missile met the prefab's trigger (`struck(spell, casterLevel, caster)`), by its element.
    fn struck(&mut self, _element: u8) {}
    /// The runner's word that the body is gone (`gone(kind)`); false: the prefab has no road of its own.
    fn gone(&mut self, _kind: u8) -> bool {
        false
    }
    /// Freed by another road.
    fn release(&mut self) {}
    /// Where the body lies now (its foot), each frame.
    fn lies(&mut self, _feet: [f64; 3]) {}
}

/// Daggerfall Enemy Expansion's troll corpse (src/systems/enemyExpansion/dexTroll.js `makeTrollCorpse`, dfo-realm
/// `dex::troll`): no loot, a trigger of radius 1 about its centre, and online a body its runner (the game server)
/// counts down, raises and burns. On this page it only stands the trigger and ends with the runner's word.
// shortcut: the countdown, the rise and the burn are the runner's; this page runs no troll. The struck bundle's send to
// the runner waits on the missile carrying its spell record (wire.js hitSpellFields).
pub struct TrollPrefab {
    body: dfo_realm::dex::troll::TrollCorpse,
    feet: Option<[f64; 3]>,
}

/// The troll corpse's flat height the trigger centres on, m (the prefab's billboard: CorpseBillboardHeight).
// shortcut: the flat's own height is the renderer's; the trigger centres a metre up until the size is carried.
const TROLL_BODY_H: f64 = 2.0;

impl CorpsePrefab for TrollPrefab {
    fn sphere(&self) -> Option<([f64; 3], f64)> {
        self.body.sphere(self.feet, TROLL_BODY_H)
    }
    fn gone(&mut self, kind: u8) -> bool {
        // the body ends here; the host takes it away (its ash is the runner's flat, told to every copy)
        let _ = self.body.gone(i64::from(kind));
        false
    }
    fn lies(&mut self, feet: [f64; 3]) {
        self.feet = Some(feet);
    }
}

/// `makeTrollCorpse` as the door's maker.
pub fn make_troll(_key: u64) -> Option<Box<dyn CorpsePrefab>> {
    let art = dfo_realm::dex::troll::troll_corpse();
    Some(Box::new(TrollPrefab { body: dfo_realm::dex::troll::TrollCorpse::new(art.respawn_time, None), feet: None }))
}

/// `make(f, host)`: the prefab for pool foe `key`'s body, or None.
pub type MakePrefab = fn(u64) -> Option<Box<dyn CorpsePrefab>>;

/// What the runner reads and writes of a foe's body.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BodyFate {
    pub dead: bool,
    /// Its body lies.
    pub corpse: bool,
    /// An executed revenant: its body is the port's own fate, never a prefab's.
    pub executed: bool,
    /// `corpseDestroyed`: 1 taken away, 2 burnt to its ash, 0 lying.
    pub destroyed: u8,
}

/// The corpse prefabs' runner of one foe host.
#[derive(Default)]
pub struct CorpsePrefabs {
    makers: HashMap<(i32, i32), MakePrefab>,
    prefabs: HashMap<u64, Box<dyn CorpsePrefab>>,
    dead: bool,
    /// The bodies the runner took away this frame (`vanish`), for the host to drop.
    pub vanished: Vec<u64>,
    /// The window over one body.
    pub window: CorpseWindow,
    /// The encounter pool's bodies as the runner last saw them.
    fates: HashMap<u64, BodyFate>,
    /// The loaded mods' prefabs are on the door.
    pub installed: bool,
}

impl CorpsePrefabs {
    /// `installDexTroll`: the Enemy Expansion's troll corpse on the door, once (its tables ship with the client).
    pub fn install_dex_troll(&mut self) {
        let art = dfo_realm::dex::troll::troll_corpse();
        if art.archive > 0 {
            self.register(art.archive as i32, art.record as i32, make_troll);
        }
    }

    /// `registerCorpsePrefab(archive, record, make)`: a loaded mod's prefab for a corpse flat.
    pub fn register(&mut self, archive: i32, record: i32, make: MakePrefab) {
        self.makers.insert((archive, record), make);
    }

    fn release(&mut self, key: u64) {
        if let Some(mut c) = self.prefabs.remove(&key) {
            c.release();
        }
    }

    fn vanish(&mut self, key: u64, f: &mut BodyFate) {
        f.destroyed = 1;
        f.corpse = false;
        self.vanished.push(key);
        self.window.gone(&BodyRef::Held(key));
    }

    /// `mint(f, corpseTexture)`: the body's prefab, stood by its corpse flat (`texture`: archive and record) unless
    /// the foe was executed. Answers whether one stood.
    pub fn mint(&mut self, key: u64, f: &BodyFate, texture: Option<(i32, i32)>) -> bool {
        self.release(key);
        if self.dead {
            return false;
        }
        let made = texture.filter(|_| !f.executed).and_then(|t| self.makers.get(&t)).and_then(|make| make(key));
        match made {
            Some(p) => {
                self.prefabs.insert(key, p);
                true
            }
            None => false,
        }
    }

    /// `frame(foes, dt)`: each lying body's prefab.
    pub fn frame(&mut self, foes: &[(u64, BodyFate)], dt: f64) {
        for (key, f) in foes {
            if let Some(p) = self.prefabs.get_mut(key).filter(|_| f.dead && f.corpse) {
                p.frame(dt);
            }
        }
    }

    /// `told(f, kind)`: the runner's record says the body is gone (`bg` 1 or 2); this copy loses it too.
    pub fn told(&mut self, key: u64, f: &mut BodyFate, kind: u8) {
        if !f.dead || f.destroyed != 0 || (kind != 1 && kind != 2) {
            return;
        }
        if self.prefabs.get_mut(&key).is_some_and(|p| p.gone(kind)) {
            return;
        }
        // a copy with no prefab of its own (none to name the ash): the body goes, as its runner's did
        self.vanish(key, f);
    }

    /// `forget(f)`: the foe stands again (a load's rewind); its body's fate goes with its body.
    pub fn forget(&mut self, key: u64, f: &mut BodyFate) {
        self.release(key);
        f.destroyed = 0;
    }

    /// `settle(f, kind)`: a load's or the room's memory's word that the body is gone, no rise and no ash.
    pub fn settle(&mut self, key: u64, f: &mut BodyFate, kind: u8) {
        if kind != 1 && kind != 2 {
            return;
        }
        self.release(key);
        if f.corpse {
            self.vanish(key, f);
        }
        f.destroyed = kind;
    }

    /// `destroy()`: the host went; every prefab minted is let go.
    pub fn destroy(&mut self) {
        self.dead = true;
        let keys: Vec<u64> = self.prefabs.keys().copied().collect();
        keys.into_iter().for_each(|k| self.release(k));
    }

    /// The encounter pool's frame (exteriorFoes.js's runner wiring): a foe that fell is minted at its corpse, one that
    /// stands again forgets its body's fate, one gone from the pool lets its prefab go; then each body's frame.
    /// Each pool foe is `(key, dead, mobile type, bg)`: its corpse flat is its MobileTypes row's (corpseTextureOf), and
    /// `bg` the runner's word that its body is gone (`told`).
    pub fn pool_frame(&mut self, pool: &[(u64, bool, u16, u8, [f64; 3])], dt: f64) {
        let here: HashSet<u64> = pool.iter().map(|p| p.0).collect();
        let gone: Vec<u64> = self.fates.keys().filter(|k| !here.contains(k)).copied().collect();
        for k in gone {
            self.fates.remove(&k);
            self.release(k);
        }
        for &(k, dead, mobile, bg, feet) in pool {
            if let Some(p) = self.prefabs.get_mut(&k) {
                p.lies(feet);
            }
            let was = self.fates.get(&k).copied().unwrap_or_default();
            let mut f = was;
            if dead && !was.dead {
                f = BodyFate { dead: true, corpse: true, ..was };
                let flat =
                    dfo_hosts::marks::corpse_texture(mobile).map(|t| (i32::from(t.archive), i32::from(t.record)));
                self.mint(k, &f, flat);
            } else if !dead && was.dead {
                f = BodyFate::default();
                self.forget(k, &mut f);
            }
            if bg != 0 {
                self.told(k, &mut f, bg);
            }
            self.fates.insert(k, f);
        }
        let foes: Vec<(u64, BodyFate)> = self.fates.iter().map(|(k, f)| (*k, *f)).collect();
        self.frame(&foes, dt);
    }

    /// `corpsePrefabStruck(pos, foes, reach)`: the body a missile at `pos` meets, among the dead foes whose prefab
    /// stands a trigger.
    pub fn struck(&self, pos: [f64; 3], foes: &[(u64, BodyFate)], reach: f64) -> Option<u64> {
        foes.iter().filter(|(_, f)| f.dead && f.corpse).find_map(|(k, _)| {
            let (c, r) = self.prefabs.get(k)?.sphere()?;
            let d = ((pos[0] - c[0]).powi(2) + (pos[1] - c[1]).powi(2) + (pos[2] - c[2]).powi(2)).sqrt();
            (d <= r + reach).then_some(*k)
        })
    }

    /// The missiles in flight against the pool's bodies (DEX5b): one that meets a body's prefab trigger is spent on it
    /// (its `struck`), and answers the body's key; the others fly on. `missiles` is each one's place and element.
    /// A body this page does not run is a copy: its bundle goes to the runner through [`Self::sends`].
    pub fn missiles(&mut self, missiles: &[([f64; 3], u8)], reach: f64) -> Vec<(usize, u64)> {
        let foes: Vec<(u64, BodyFate)> = self.fates.iter().map(|(k, f)| (*k, *f)).collect();
        let mut hit = Vec::new();
        for (i, (pos, element)) in missiles.iter().enumerate() {
            if let Some(k) = self.struck(*pos, &foes, reach) {
                if let Some(p) = self.prefabs.get_mut(&k) {
                    p.struck(*element);
                }
                hit.push((i, k));
            }
        }
        hit
    }

    /// The struck missiles' bundles for the bodies' runners (DEX5b `send`): each `(missile, body)` hit with its spell
    /// record and level, as the hit the runner applies.
    pub fn sends(hits: &[(usize, u64)], spells: &[(Option<&Value>, f64)]) -> Vec<(u64, Value)> {
        hits.iter()
            .filter_map(|(i, k)| {
                let (spell, level) = spells.get(*i)?;
                Some((*k, Self::send(spell.as_ref()?, *level)?))
            })
            .collect()
    }

    /// The bodies with a prefab standing.
    pub fn minted(&self) -> HashSet<u64> {
        self.prefabs.keys().copied().collect()
    }

    /// A dungeon body's key: `location|index` for a foe the layout laid (`index < laid`), else None.
    pub fn dungeon_key(location: &str, index: Option<usize>, laid: usize) -> Option<String> {
        index.filter(|&i| i < laid).map(|i| format!("{location}|{i}"))
    }

    /// corpsePrefabHost.js `send(f, spell, level)`: a copy's missile on a body, as the hit for the foe's runner
    /// (wire.js `hitSpellFields`), or None for a spell the projection refuses.
    pub fn send(spell: &Value, level: f64) -> Option<Value> {
        match dfo_rulesk::hit_spell::hit_spell_fields(Some(spell), level)? {
            Value::Object(sp) => Some(Self::spell_hit(&sp)),
            _ => None,
        }
    }

    /// The spell's hit on a body's foe (`send`): no damage, a spell, cast; `spell` the spell's own fields.
    pub fn spell_hit(spell: &Map<String, Value>) -> Value {
        let mut hit = Map::new();
        hit.insert("dmg".into(), json!(0));
        hit.insert("kind".into(), json!("spell"));
        hit.extend(spell.clone());
        hit.insert("cs".into(), json!(1));
        Value::Object(hit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_laid_foe_has_a_key_and_a_spell_hit_no_damage() {
        assert_eq!(CorpsePrefabs::dungeon_key("dun:1", Some(2), 3).as_deref(), Some("dun:1|2"));
        assert_eq!(CorpsePrefabs::dungeon_key("dun:1", Some(3), 3), None);
        let mut sp = Map::new();
        sp.insert("sp".into(), json!("ash"));
        assert_eq!(CorpsePrefabs::spell_hit(&sp), json!({ "dmg": 0, "kind": "spell", "sp": "ash", "cs": 1 }));
        assert_eq!(CorpsePrefabs::send(&json!(7), 1.0), None, "no record, no hit");
    }

    struct Troll(u32);
    impl CorpsePrefab for Troll {
        fn frame(&mut self, _dt: f64) {
            self.0 += 1;
        }
        fn sphere(&self) -> Option<([f64; 3], f64)> {
            Some(([0.0; 3], 1.0))
        }
    }

    #[test]
    fn a_prefab_stands_by_its_flat_and_a_copy_without_one_loses_the_body() {
        let mut c = CorpsePrefabs::default();
        c.register(1618, 20, |_| Some(Box::new(Troll(0))));
        let lying = BodyFate { dead: true, corpse: true, ..Default::default() };
        assert!(c.mint(4, &lying, Some((1618, 20))));
        assert!(!c.mint(5, &lying, Some((1, 1))), "no mod's prefab for that flat");
        let executed = BodyFate { executed: true, ..lying };
        assert!(!c.mint(6, &executed, Some((1618, 20))), "an executed revenant's body is never a prefab's");
        assert_eq!(c.struck([1.5, 0.0, 0.0], &[(4, lying)], 0.6), Some(4));
        assert_eq!(c.struck([3.0, 0.0, 0.0], &[(4, lying)], 0.6), None);
        let mut copy = lying;
        c.window.press(&UiAsk { screen: SCREEN.into(), verb: "open".into(), args: vec!["foeCorpse:5".into()] });
        c.told(5, &mut copy, 2);
        assert_eq!((copy.destroyed, copy.corpse), (1, false));
        assert_eq!(c.vanished, vec![5]);
        assert_eq!(c.window.open, None, "the window closes with the body");
        c.settle(4, &mut lying.clone(), 1);
        assert!(c.minted().is_empty());
    }

    #[test]
    fn a_missile_at_a_prefabs_trigger_is_spent_on_it() {
        let mut c = CorpsePrefabs::default();
        c.register(1618, 20, |_| Some(Box::new(Troll(0))));
        let lying = BodyFate { dead: true, corpse: true, ..Default::default() };
        c.mint(4, &lying, Some((1618, 20)));
        c.fates.insert(4, lying);
        assert_eq!(c.missiles(&[([5.0, 0.0, 0.0], 0), ([0.5, 0.0, 0.0], 1)], 0.45), vec![(1, 4)]);
    }

    #[test]
    fn the_troll_corpse_stands_its_trigger_where_it_lies() {
        let mut c = CorpsePrefabs::default();
        c.install_dex_troll();
        let art = dfo_realm::dex::troll::troll_corpse();
        assert!(art.archive > 0, "the prefab's table ships");
        let lying = BodyFate { dead: true, corpse: true, ..Default::default() };
        assert!(c.mint(7, &lying, Some((art.archive as i32, art.record as i32))));
        c.fates.insert(7, lying);
        c.pool_frame(&[(7, true, 0, 0, [10.0, 0.0, 0.0])], 0.016);
        assert_eq!(c.missiles(&[([10.0, 1.5, 0.0], 0)], 0.45), vec![(0, 7)]);
    }

    #[test]
    fn a_struck_copy_sends_no_hit_without_a_record() {
        assert!(CorpsePrefabs::sends(&[(0, 4)], &[(None, 3.0)]).is_empty());
        assert!(CorpsePrefabs::sends(&[(1, 4)], &[(None, 3.0)]).is_empty(), "no such missile");
    }

    #[test]
    fn the_pool_mints_a_fallen_foe_and_forgets_one_that_stands() {
        let mut c = CorpsePrefabs::default();
        c.pool_frame(&[(1, false, 0, 0, [0.0; 3])], 0.016);
        c.pool_frame(&[(1, true, 0, 0, [0.0; 3])], 0.016);
        assert_eq!(c.fates[&1], BodyFate { dead: true, corpse: true, ..Default::default() });
        c.pool_frame(&[(1, true, 0, 2, [0.0; 3])], 0.016);
        assert_eq!(c.fates[&1].destroyed, 1, "told gone: a copy with no prefab loses the body");
        assert_eq!(c.vanished, vec![1]);
        c.pool_frame(&[(1, false, 0, 0, [0.0; 3])], 0.016);
        assert_eq!(c.fates[&1], BodyFate::default());
        c.pool_frame(&[], 0.016);
        assert!(c.fates.is_empty());
    }

    #[test]
    fn the_plaque_names_each_row_and_its_stack() {
        let f = plaque_of("Body", &[json!({ "name": "Gold", "stackCount": 12 }), json!({})], &|i| i == 1);
        assert_eq!(f.rows.len(), 2);
        assert_eq!((f.rows[0].name.as_str(), f.rows[0].stack, f.rows[1].mine), ("Gold", 12, true));
    }

    #[test]
    fn a_click_on_a_drawn_row_takes_it() {
        let mut w = CorpseWindow { open: Some(BodyRef::Held(2)), ..Default::default() };
        let l = dfo_ui_cards::loot_panel::LootLayout {
            x: 10.0,
            y: 10.0,
            w: 50.0,
            h: 40.0,
            parchment: false,
            row_h: 8.0,
            rows_y: 20.0,
            middle: 0.0,
            title_y: 12.0,
            foot_y: 40.0,
        };
        w.drawn = Some((l, dfo_ui::native::Metrics { s: 2.0, ox: 0.0, oy: 0.0 }, 2));
        assert!(!w.click(0.0, 0.0));
        assert!(w.click(40.0, 2.0 * 29.0));
        assert_eq!(w.drain(), vec![CorpseAsk::Take { body: BodyRef::Held(2), row: 1, n: f64::INFINITY }]);
        assert!(!w.click(40.0, 2.0 * 37.0), "past the rows");
    }

    #[test]
    fn the_window_turns_presses_into_asks() {
        let mut w = CorpseWindow::default();
        let ui = |verb: &str, args: &[&str]| {
            Intent::Ui(UiAsk {
                screen: SCREEN.into(),
                verb: verb.into(),
                args: args.iter().map(|s| s.to_string()).collect(),
            })
        };
        w.hear(&[ui("take", &["0", "1"])], &[]);
        assert!(w.drain().is_empty(), "no window, no take");
        w.hear(&[Intent::Activate, ui("take", &["1", "3"]), ui("close", &[])], &["foeCorpse:9".into()]);
        let t = ["foeCorpse:9".to_string()];
        let b9 = BodyRef::Held(9);
        let first = w.drain();
        w.hear(&[Intent::Activate], &t);
        w.hear(&[Intent::Activate], &t);
        assert_eq!(
            w.drain()[1],
            CorpseAsk::Take { body: b9.clone(), row: 0, n: f64::INFINITY },
            "a second Activate takes"
        );
        w.hear(&[], &[]);
        assert_eq!(w.drain(), vec![CorpseAsk::Close(b9)], "out of reach, the window shuts");
        let mut w2 = CorpseWindow { asks: first, ..Default::default() };
        let b = BodyRef::Held(9);
        assert_eq!(
            w2.drain(),
            vec![CorpseAsk::Open(b.clone()), CorpseAsk::Take { body: b.clone(), row: 1, n: 3.0 }, CorpseAsk::Close(b)]
        );
        w.hear(&[ui("open", &["corpse:3"])], &[]);
        assert_eq!(w.drain(), vec![CorpseAsk::Open(BodyRef::Layout("corpse:3".into()))]);
        w.hear(&[ui("close", &[])], &[]);
        w.drain();
        w.hear(&[ui("open", &["peerCorpse:p:1:7"])], &[]);
        assert_eq!(w.drain(), vec![CorpseAsk::Open(BodyRef::Peer { from: "p:1".into(), seq: 7 })]);
    }
}
