//! Each pack item's picture (`Item::icon`) as the JS picks it for the player's body (`inventoryItemImage(item,
//! identity)`, dfo-items' picture law): the item rebuilt from its [`Look`] (group, template, material, variant, a
//! garment's dye, an artifact's own record), drawn for the player's gender and race's morphology. An item with no
//! look, or one the law cannot draw, keeps the picture the world named.

use dfo_intent::{Look, Player};
use dfo_items::picture::{inventory_item_image, Identity};
use dfo_items::{ItemRules, Rri};
use serde_json::json;
use std::sync::OnceLock;

/// src/ui/paperDoll.js's artifact archives: SetArtifact writes an artifact's own record in the body's one.
const ARTIFACT_MALE_ARCHIVE: i32 = 432;
const ARTIFACT_FEMALE_ARCHIVE: i32 = 433;
/// src/systems/armorMaterials.js `HUMAN_MORPHOLOGY`: a race this client does not know draws as a human.
const HUMAN_MORPHOLOGY: i64 = 2;

fn rules() -> &'static ItemRules {
    static RULES: OnceLock<ItemRules> = OnceLock::new();
    RULES.get_or_init(|| ItemRules::new(Rri::default()))
}

/// The body the pictures follow: `{ gender, race }`, the race by its morphology (`raceByKey(race).morphologyIndex`,
/// its key written without spaces).
pub fn identity(p: &Player) -> Identity {
    let key: String = p.race.split_whitespace().collect();
    let morphology = dfo_sheet::races::race_by_key(&key).map_or(HUMAN_MORPHOLOGY, |r| i64::from(r.morphology_index));
    Identity { female: p.female, morphology }
}

/// The picture the law draws for a look on `who`: TEXTURE archive and record, or none.
pub fn look_icon(l: &Look, who: Identity) -> Option<(u16, u16)> {
    let group = ["MensClothing", "WomensClothing", "Armor", "Weapons", "Jewellery"].get(l.group as usize)?;
    let mut it = json!({ "group": group, "templateIndex": l.template, "material": l.material, "variant": l.variant });
    if let Some(d) = l.dye {
        it["dye"] = json!(d);
    }
    if let Some(r) = l.artifact_record {
        it["artifact"] = json!(true);
        it["playerTextureRecord"] = json!(r);
        it["playerTextureArchive"] = json!(if who.female { ARTIFACT_FEMALE_ARCHIVE } else { ARTIFACT_MALE_ARCHIVE });
    }
    let item = dfo_items::Item::from_value(&it)?;
    let r = rules();
    inventory_item_image(&item, &r.book, &r.rri, who)?.address()
}

/// Every pack item's, the trade's other side's and an open container's picture filled for the player's body, each
/// in its own dye.
pub fn fill_icons(p: &mut Player) {
    let who = identity(p);
    let items = p.items.iter_mut().chain(p.trade.iter_mut().flat_map(|t| t.remote.iter_mut()));
    let items = items.chain(p.loot.iter_mut().flat_map(|l| l.items.iter_mut()));
    for it in items {
        // the item's own dye is the one inventoryItemImage reads (`item.dye`); a look's is its copy
        let look = it.look.as_ref().map(|l| Look { dye: it.dye.or(l.dye), ..l.clone() });
        if let Some(icon) = look.and_then(|l| look_icon(&l, who)) {
            it.icon = icon;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_intent::Item;

    #[test]
    fn a_look_draws_the_bodys_picture() {
        // the same piece dfo-app's itemart test draws: a weapon's picture in its metal's archive
        let l = Look { group: 3, template: 120, material: 3, slot: 19, ..Look::default() };
        let mut p = Player { race: "Breton".into(), ..Player::default() };
        p.items =
            vec![Item { look: Some(l), icon: (1, 1), ..Item::default() }, Item { icon: (216, 4), ..Item::default() }];
        fill_icons(&mut p);
        assert_eq!(p.items[0].icon, (234, 12));
        assert_eq!(p.items[1].icon, (216, 4), "no look keeps the world's picture");
        // the item's own dye draws as the look's would
        let shirt = Look { group: 0, template: 154, ..Look::default() };
        let dyed = look_icon(&Look { dye: Some(10), ..shirt.clone() }, identity(&p));
        p.items = vec![Item { look: Some(shirt), dye: Some(10), ..Item::default() }];
        fill_icons(&mut p);
        assert_eq!(Some(p.items[0].icon), dyed);
        assert_eq!(identity(&Player { race: "Dark Elf".into(), female: true, ..Player::default() }).morphology, 1);
        assert_eq!(identity(&Player { race: "Nobody".into(), ..Player::default() }).morphology, 2);
    }
}
