//! Each item's picture in a list, as the JS picks it (`inventoryItemImage` and its dye, dfo-items' picture law): from
//! the item's picture fields (its [`Look`]) for the player's body. An item with no look draws the picture the world
//! named for it, undyed.

use std::sync::OnceLock;

use dfo_intent::{Item, Look, Player};
use dfo_items::equip::Hands;
use dfo_items::picture::{inventory_item_image, Identity};
use dfo_items::{ItemRules, Rri};
use dfo_ui::paperdoll::{DyeTarget, ARTIFACT_FEMALE_ARCHIVE, ARTIFACT_MALE_ARCHIVE};
use serde_json::json;

/// A picture as the icon cache keys it: the TEXTURE archive and record, and the dye on its swatch.
pub type IconKey = (u16, u16, Option<(u8, DyeTarget)>);

/// The item rules the law reads, as the client boots them.
pub(crate) fn rules() -> &'static ItemRules {
    static RULES: OnceLock<ItemRules> = OnceLock::new();
    RULES.get_or_init(|| ItemRules::new(Rri::default()))
}

/// `getItemHands(item) === Either`: a weapon the doll draws by its next record in the right hand.
pub fn either_hand(group: &str, template: i64) -> bool {
    rules().item_hands(&dfo_items::Item::new(group, template), false) == Hands::Either
}

/// The body the player archive follows: the player's gender and race's morphology.
pub fn identity(p: &Player) -> Identity {
    Identity { female: p.female, morphology: crate::doll::race_art(&p.race).1 as i64 }
}

/// The item the law reads from a look: its group, template, material, variant, a garment's dye and an artifact's
/// own record (in the archive SetArtifact writes for the body).
pub fn look_item(l: &Look, female: bool) -> Option<dfo_items::Item> {
    let group = ["MensClothing", "WomensClothing", "Armor", "Weapons", "Jewellery"].get(l.group as usize)?;
    let mut it = json!({ "group": group, "templateIndex": l.template, "material": l.material, "variant": l.variant });
    if let Some(d) = l.dye {
        it["dye"] = json!(d);
    }
    if let Some(r) = l.artifact_record {
        let archive = if female { ARTIFACT_FEMALE_ARCHIVE } else { ARTIFACT_MALE_ARCHIVE };
        it["artifact"] = json!(true);
        it["playerTextureRecord"] = json!(r);
        it["playerTextureArchive"] = json!(archive);
    }
    dfo_items::Item::from_value(&it)
}

/// The law's picture for an item, or none (an unknown template, no art of its own).
pub fn law_key(item: &dfo_items::Item, who: Identity) -> Option<IconKey> {
    let r = rules();
    let img = inventory_item_image(item, &r.book, &r.rri, who)?;
    let (a, r) = img.address()?;
    let dye = img.dye_pair().map(|(d, t)| (d, if t == 0 { DyeTarget::Clothing } else { DyeTarget::WeaponsAndArmor }));
    Some((a, r, dye))
}

/// `item`'s picture for `who`: the world's picture when it names one (the server runs the picture law), in the item's
/// own dye (a weapon or armour piece's metal swatch, else the clothing one); else the law's own from the look, as the
/// offline sample leaves it.
pub fn key(who: Identity, item: &Item) -> IconKey {
    let target = if item.tab == 0 { DyeTarget::WeaponsAndArmor } else { DyeTarget::Clothing };
    let world = (item.icon.0, item.icon.1, item.dye.map(|d| (d, target)));
    if item.icon != (0, 0) {
        return world;
    }
    item.look.as_ref().and_then(|l| look_item(l, who.female)).and_then(|it| law_key(&it, who)).unwrap_or(world)
}

/// Every picture the player's lists show: the pack, the other side of a trade and an open container.
pub fn keys(p: &Player) -> impl Iterator<Item = IconKey> + '_ {
    let who = identity(p);
    let remote = p.trade.iter().flat_map(|t| &t.remote).chain(p.loot.iter().flat_map(|l| &l.items));
    p.items.iter().chain(remote).map(move |i| key(who, i))
}

/// What a list's line says of `item` beside its name (`itemLine`): the metal its long name withholds
/// (`itemNameParts`' material), the condition's word and, for a weapon or armour piece, the share of condition left
/// (`wearPct`). The words are the item law's; the world gives the fields.
pub fn facts(item: &Item, female: bool) -> (Option<String>, Option<String>, Option<f64>) {
    let mut it = item.look.as_ref().and_then(|l| look_item(l, female)).unwrap_or_else(|| dfo_items::Item::new("", -1));
    let Some((now, max)) = item.condition.filter(|c| c.1 > 0) else {
        return (None, None, None);
    };
    it.set("currentCondition", json!(now));
    it.set("maxCondition", json!(max));
    let material = item.look.as_ref().map(|_| rules().item_name_parts(&it, Default::default()).material);
    let wear = item
        .look
        .as_ref()
        .filter(|l| l.group == 2 || l.group == 3)
        .map(|_| dfo_items::value::condition_percentage(&it));
    (material.filter(|m| !m.is_empty()), Some(dfo_items::info::condition_word(&it)), wear)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_look_draws_the_bodys_picture_in_its_metal() {
        let l = Look { group: 3, template: 120, material: 3, slot: 19, ..Look::default() };
        let male = Identity { female: false, morphology: 2 };
        let it = Item { look: Some(l.clone()), ..Item::default() };
        assert_eq!(key(male, &it), (234, 12, Some((19, DyeTarget::WeaponsAndArmor))));
        assert_eq!(key(Identity { female: true, ..male }, &it).0, 233);
        // the world's picture, when it sends one, wins over the look
        assert_eq!(
            key(male, &Item { icon: (234, 12), dye: Some(19), ..it.clone() }),
            (234, 12, Some((19, DyeTarget::WeaponsAndArmor)))
        );
        // no look: the world's picture as named
        assert_eq!(key(male, &Item { icon: (216, 4), ..Item::default() }), (216, 4, None));
        // no look but a dye of its own: the world's picture dyed
        let dyed = Item { icon: (204, 1), dye: Some(5), tab: 2, ..Item::default() };
        assert_eq!(key(male, &dyed), (204, 1, Some((5, DyeTarget::Clothing))));
    }
}
