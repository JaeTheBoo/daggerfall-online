//! Unleveled Loot 1.1.2 (Ralzar, MIT): src/systems/unleveledLoot.js.
//!
//! The mod replaces FormulaHelper's RandomMaterial and RandomArmorMaterial with rolls driven by Luck, the shop's
//! quality and the dungeon's type, divides a corpse's gold by the level, and may add a Daedric or Orcish piece to a
//! Daedra's or an Orc's corpse. The JS keeps the mod's statics in module globals and reads the world through a
//! reader; here they are `UnleveledLoot` and `UnleveledWorld`. A switch list is the ten MaterialSwitching keys
//! (`matSwitchList`), index -> WeaponMaterialTypes.

use dfo_items::{inventory::GOLD_TEMPLATE, Item};
use dfo_loot::generate::{dice100, tables, Gen};
use serde_json::{Map, Value};

use crate::js::number;

pub const UNLEVELED_LOOT_VENDOR: &str = "unleveledLoot";
pub const UNLEVELED_LOOT_VERSION: &str = "1.1.2";
/// `UNLEVELED_MATERIAL_NAMES`: WeaponMaterialTypes, the order of the ten switch keys.
pub const UNLEVELED_MATERIAL_NAMES: [&str; 10] =
    ["Iron", "Steel", "Silver", "Elven", "Dwarven", "Mithril", "Adamantium", "Ebony", "Orcish", "Daedric"];
/// `METAL_RAMP_FULL`: from this level a granted drop is always its race's metal.
pub const METAL_RAMP_FULL: f64 = 20.0;
/// `DAEDRIC_KEEP`: the share of granted Daedric drops that stay Daedric.
pub const DAEDRIC_KEEP: f64 = 0.1;

/// UnityEngine.Random.Range(int, int): min inclusive, max exclusive.
pub fn range_int(min: f64, max: f64, r: &mut dyn FnMut() -> f64) -> f64 {
    if max <= min {
        min
    } else {
        min + (r() * (max - min)).floor()
    }
}

/// UnityEngine.Random.Range(float, float), in float32.
pub fn range_float(min: f64, max: f64, r: &mut dyn FnMut() -> f64) -> f64 {
    let (lo, hi) = (min as f32, max as f32);
    f64::from(lo + (hi - lo) * (r() as f32))
}

/// What the mod reads of the world (PlayerEnterExit, PlayerGPS, PlayerEntity). `luck` is the player's live Luck.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UnleveledWorld {
    pub inside_open_shop: bool,
    pub inside_dungeon: bool,
    pub building_quality: f64,
    pub region_index: f64,
    pub location_dungeon_type: f64,
    pub level: f64,
    pub luck: f64,
}

impl UnleveledWorld {
    /// `playerLevel()`: at least 1.
    fn player_level(&self) -> f64 {
        f64::from(crate::js::to_int32(self.level)).max(1.0)
    }
}

/// The mod's statics.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UnleveledLoot {
    pub luck_mod: f64,
    pub mat_roll: f64,
    pub region: f64,
    pub dungeon: f64,
}

/// `dungeonQuality(d, level)`: the DFRegion.DungeonTypes ladder.
pub fn dungeon_quality(d: f64, level: f64) -> f64 {
    match d as i64 {
        _ if d.fract() != 0.0 => 0.0,
        7 | 16 => 21.0,
        4 | 14 => 18.0,
        8 | 15 => 15.0,
        0 | 1 => 12.0,
        9 | 10 => 10.0,
        13 => 5.0,
        2 | 3 | 11 => level.min(15.0),
        _ => 0.0,
    }
}

/// `shopLevel(quality)`: a building's quality into 1..5.
pub fn shop_level(quality: f64) -> f64 {
    if quality > 16.0 {
        5.0
    } else if quality > 12.0 {
        4.0
    } else if quality > 8.0 {
        3.0
    } else if quality > 4.0 {
        2.0
    } else {
        1.0
    }
}

/// `randomHighTier`: Range(0, 201), Daedric over 199, Orcish over 192, Ebony over 180, Adamantium over 100.
pub fn random_high_tier(r: &mut dyn FnMut() -> f64) -> f64 {
    let num = range_int(0.0, 201.0, r);
    if num > 199.0 {
        9.0
    } else if num > 192.0 {
        8.0
    } else if num > 180.0 {
        7.0
    } else if num > 100.0 {
        6.0
    } else {
        5.0
    }
}

/// `materialSwitch(material, list)`: the switch's metal for `material`, or the material past the list.
pub fn material_switch(material: f64, list: &[f64]) -> f64 {
    if material >= 0.0 && material.fract() == 0.0 {
        if let Some(m) = list.get(material as usize) {
            return *m;
        }
    }
    material
}

/// `rampMetal(level)`: the middle metal a level's withheld drop takes (Elven 3 .. Ebony 7).
pub fn ramp_metal(level: f64) -> f64 {
    let l = f64::from(crate::js::to_int32(level)).max(1.0);
    (3.0 + ((l - 1.0) / 4.0).trunc()).min(7.0)
}

impl UnleveledLoot {
    /// `unleveledLootPreTransition`: the region and the location's dungeon type, at every transition.
    pub fn pre_transition(&mut self, w: &UnleveledWorld) {
        self.region = w.region_index;
        self.dungeon = w.location_dungeon_type;
    }

    /// `unleveledLootExteriorTransition`: a building's exit only.
    pub fn exterior_transition(&mut self) {
        self.dungeon = -1.0;
    }

    /// `randomMat`: the wilderness and dungeon ladder over the shared roll.
    pub fn random_mat(&mut self, w: &UnleveledWorld, r: &mut dyn FnMut() -> f64) -> f64 {
        if w.inside_dungeon {
            self.mat_roll = self.mat_roll - 15.0 + dungeon_quality(self.dungeon, w.player_level());
        } else {
            self.mat_roll -= range_int(10.0, 20.0, r);
        }
        if dice100(self.luck_mod * 2.0, r()) {
            if (self.region == 26.0 || self.dungeon == 1.0) && dice100(self.luck_mod, r()) {
                return 8.0;
            }
            self.mat_roll += self.luck_mod * 4.0;
        }
        let m = self.mat_roll;
        if m > 90.0 {
            if dice100(self.luck_mod * 3.0, r()) {
                random_high_tier(r)
            } else {
                4.0
            }
        } else if m > 83.0 {
            3.0
        } else if m > 75.0 {
            2.0
        } else if m > 35.0 {
            1.0
        } else {
            0.0
        }
    }

    /// `shopMat`: the shelf ladder; Orsinium's shelves may carry Orcish.
    pub fn shop_mat(&mut self, w: &UnleveledWorld, r: &mut dyn FnMut() -> f64) -> f64 {
        self.mat_roll = self.mat_roll - 35.0 + shop_level(w.building_quality) * 8.0;
        let m = self.mat_roll;
        if w.region_index == 26.0 && m > 70.0 && range_int(0.0, 90.0, r) + self.luck_mod > 90.0 {
            return 8.0;
        }
        [(99.0, 7.0), (97.0, 6.0), (94.0, 5.0), (88.0, 4.0), (80.0, 3.0), (70.0, 2.0)]
            .iter()
            .find(|(over, _)| m > *over)
            .map_or(if m < 10.0 { 0.0 } else { 1.0 }, |(_, t)| *t)
    }

    /// `wpnMatSelector`: a shop's shelf or the world's roll, then the switch.
    pub fn wpn_mat_selector(&mut self, w: &UnleveledWorld, r: &mut dyn FnMut() -> f64, list: &[f64]) -> f64 {
        let m = if w.inside_open_shop { self.shop_mat(w, r) } else { self.random_mat(w, r) };
        material_switch(m, list)
    }

    /// `armMatSelector`: over 80 plate of the weapon roll's metal, over 50 chain, else leather.
    pub fn arm_mat_selector(&mut self, w: &UnleveledWorld, r: &mut dyn FnMut() -> f64, list: &[f64]) -> f64 {
        let arm = range_int(1.0, 91.0, r) + self.luck_mod;
        let lift = if w.inside_open_shop {
            w.building_quality * 6.0
        } else if w.inside_dungeon {
            dungeon_quality(self.dungeon, w.player_level())
        } else {
            0.0
        };
        if arm + lift > 50.0 {
            if arm + lift > 80.0 {
                return 512.0 + self.wpn_mat_selector(w, r, list);
            }
            return 256.0;
        }
        0.0
    }

    fn roll(&mut self, luck: f64, r: &mut dyn FnMut() -> f64) {
        self.luck_mod = (luck / 10.0).trunc();
        self.mat_roll = range_int(0.0, 92.0, r) + self.luck_mod;
    }

    /// The RandomMaterial override (`unleveledRandomMaterial`).
    pub fn random_material(&mut self, w: &UnleveledWorld, r: &mut dyn FnMut() -> f64, list: &[f64]) -> f64 {
        self.roll(w.luck, r);
        self.wpn_mat_selector(w, r, list)
    }

    /// The RandomArmorMaterial override (`unleveledRandomArmorMaterial`).
    pub fn random_armor_material(&mut self, w: &UnleveledWorld, r: &mut dyn FnMut() -> f64, list: &[f64]) -> f64 {
        self.roll(w.luck, r);
        self.arm_mat_selector(w, r, list)
    }

    /// `unleveledGoldLootPiles` (registered, read nowhere, as in DFU 1.1.1): a book worn to 20-75%, a currency
    /// stack divided by the level (never under 1). Answers the books changed.
    pub fn gold_loot_piles(&mut self, items: &mut [Item], r: &mut dyn FnMut() -> f64, level: f64, luck: f64) -> usize {
        self.luck_mod = (luck / 10.0).trunc();
        let mut changes = 0;
        for item in items.iter_mut() {
            if item.group() == Some("Books") && !item.truthy("artifact") {
                let m = range_float(0.2, 0.75, r) as f32;
                let max = item.num("maxCondition").unwrap_or(0.0) as f32;
                item.set_num("currentCondition", f64::from(max * m).trunc());
                changes += 1;
            } else if item.group() == Some("Currency") {
                let n = (item.num("stackCount").unwrap_or(0.0) / level).trunc();
                item.set_num("stackCount", if n < 1.0 { 1.0 } else { n });
            }
        }
        changes
    }
}

/// A corpse the mod reads: its mobile type, `basics.affinity`, `basics.team`, and its items.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Corpse {
    pub mobile_type: f64,
    pub affinity: Option<String>,
    pub team: Option<String>,
    pub items: Vec<Item>,
}

/// One raise of a corpse: the item rules, the rolls, the switches, and the raiser's Luck and level (which the
/// armour drop's material roll reads too).
pub struct Raise<'a> {
    pub gen: &'a Gen,
    pub r: &'a mut dyn FnMut() -> f64,
    pub list: &'a [f64],
    pub world: UnleveledWorld,
}

impl Raise<'_> {
    fn ramped_metal(&mut self, top: f64, level: f64) -> f64 {
        if level >= METAL_RAMP_FULL || range_int(0.0, METAL_RAMP_FULL, self.r) < level {
            top
        } else {
            material_switch(ramp_metal(level), self.list)
        }
    }

    fn drop_weapon(&mut self, loot: &mut Vec<Item>, material: f64) {
        let t = range_int(113.0, 131.0, self.r) as i64;
        let mut item = self.gen.create_weapon(t, material, self.r);
        let c = range_float(0.3, 0.75, self.r) as f32 * item.num("maxCondition").unwrap_or(0.0) as f32;
        item.set_num("currentCondition", f64::from(c).trunc());
        item.set_num("foundCondition", f64::from(c).trunc());
        loot.push(item);
    }

    /// 1.1.2's armour drop: a random piece (its material the mod's own armour roll), then a new item of its
    /// template in `material`, its condition read off the random piece and kept under its own maximum.
    fn drop_armor(&mut self, ul: &mut UnleveledLoot, loot: &mut Vec<Item>, material: f64) {
        let pieces = &tables().armor;
        let customs = self.gen.customs.get("Armor").map(Vec::as_slice).unwrap_or_default();
        let i = ((self.r)() * (pieces.len() + customs.len()) as f64).floor() as usize;
        let piece = pieces.get(i).or_else(|| customs.get(i.saturating_sub(pieces.len()))).copied();
        let arm = ul.random_armor_material(&self.world, self.r, self.list);
        let mut random = Item(Map::new());
        random.set("group", "Armor".into());
        random.set("templateIndex", piece.map_or(Value::Null, |p| number(p as f64)));
        random.set_num("material", arm);
        // createRandomArmor's own SetItem, then the drop's `mintCondition(named(...))` over it
        let mut random = self.gen.set_item_fields(&self.gen.set_item_fields(&random));
        self.gen.rules.mint_condition(&mut random);
        let mut item = Item(Map::new());
        item.set("group", "Armor".into());
        item.set("templateIndex", random.get("templateIndex").cloned().unwrap_or(Value::Null));
        item.set_num("material", material);
        item.set_num("variant", 0.0);
        let mut item = self.gen.set_item_fields(&item);
        self.gen.rules.mint_condition(&mut item);
        let c = range_float(0.3, 0.75, self.r) as f32 * random.num("maxCondition").unwrap_or(0.0) as f32;
        let mut cur = f64::from(c).trunc();
        if let Some(max) = item.num("maxCondition").filter(|m| m.is_finite()) {
            cur = cur.min(max);
        }
        item.set_num("currentCondition", cur);
        item.set_num("foundCondition", cur);
        loot.push(item);
    }

    /// `addDaedric`: the Lord over 70, the Seducer over 75 (always a weapon), the Fire and Frost Daedra and the
    /// Daedroth over 80; the metal ramped by level, and Daedric kept on DAEDRIC_KEEP of its draws, else Ebony.
    pub fn add_daedric(&mut self, ul: &mut UnleveledLoot, loot: &mut Vec<Item>, enemy: f64, level: f64) -> bool {
        let num = range_int(0.0, 101.0, self.r) + (ul.luck_mod - 5.0);
        let flag = (enemy == 31.0 && num > 70.0)
            || (enemy == 29.0 && num > 75.0)
            || ((enemy == 26.0 || enemy == 25.0 || enemy == 27.0) && num > 80.0);
        if !flag {
            return false;
        }
        let mut metal = self.ramped_metal(9.0, level);
        if metal == 9.0 && (self.r)() >= DAEDRIC_KEEP {
            metal = material_switch(7.0, self.list);
        }
        if range_int(0.0, 100.0, self.r) > 50.0 || enemy == 29.0 {
            self.drop_weapon(loot, metal);
        } else {
            self.drop_armor(ul, loot, 512.0 + metal);
        }
        true
    }

    /// `addOrcish`: the Warlord over 80, the Shaman over 90, the Sergeant over 95, the Orc over 98.
    pub fn add_orcish(&mut self, ul: &mut UnleveledLoot, loot: &mut Vec<Item>, enemy: f64, level: f64) -> bool {
        let num = range_int(0.0, 101.0, self.r) + (ul.luck_mod - 5.0);
        let flag = (enemy == 24.0 && num > 80.0)
            || (enemy == 21.0 && num > 90.0)
            || (enemy == 12.0 && num > 95.0)
            || (enemy == 7.0 && num > 98.0);
        if !flag {
            return false;
        }
        let metal = self.ramped_metal(8.0, level);
        if range_int(0.0, 100.0, self.r) > 50.0 {
            self.drop_weapon(loot, metal);
        } else {
            self.drop_armor(ul, loot, 512.0 + metal);
        }
        true
    }

    /// `unlevelDroppedLoot`: a Daedra or an Orc may drop its metal (when the switch keeps it), then every gold
    /// stack is divided by the level (never under 1) and multiplied by Range(1, luck's tenth + 1). `self.world`'s
    /// Luck and level are the raiser's.
    pub fn unlevel_dropped_loot(&mut self, ul: &mut UnleveledLoot, corpse: &mut Corpse) {
        let level = self.world.player_level();
        ul.luck_mod = (self.world.luck / 10.0).trunc();
        let daedric = crate::js::to_int32(material_switch(9.0, self.list)) == 9;
        let orcish = crate::js::to_int32(material_switch(8.0, self.list)) == 8;
        if corpse.affinity.as_deref() == Some("Daedra") && daedric {
            self.add_daedric(ul, &mut corpse.items, corpse.mobile_type, level);
        } else if corpse.team.as_deref() == Some("Orcs") && orcish {
            self.add_orcish(ul, &mut corpse.items, corpse.mobile_type, level);
        }
        ul.luck_mod = (self.world.luck / 10.0).trunc();
        for item in corpse.items.iter_mut() {
            if item.group() != Some("Currency") || !item.is_template(GOLD_TEMPLATE) {
                continue;
            }
            let n = (item.num("stackCount").unwrap_or(0.0) / level).trunc();
            let n = if n < 1.0 { 1.0 } else { n };
            item.set_num("stackCount", n * range_int(1.0, ul.luck_mod + 1.0, self.r));
        }
    }
}
