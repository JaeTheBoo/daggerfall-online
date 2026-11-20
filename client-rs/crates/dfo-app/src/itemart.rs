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
fn rules() -> &'static ItemRules {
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

/// `item`'s picture for `who`.
pub fn key(who: Identity, item: &Item) -> IconKey {
    let from_look = item.look.as_ref().and_then(|l| look_item(l, who.female)).and_then(|it| law_key(&it, who));
    from_look.unwrap_or((item.icon.0, item.icon.1, None))
}

/// Every picture the player's lists show: the pack and the other side of a trade.
pub fn keys(p: &Player) -> impl Iterator<Item = IconKey> + '_ {
    let who = identity(p);
    p.items.iter().chain(p.trade.iter().flat_map(|t| &t.remote)).map(move |i| key(who, i))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_look_draws_the_bodys_picture_in_its_metal() {
        let l = Look { group: 3, template: 120, material: 3, slot: 19, ..Look::default() };
        let male = Identity { female: false, morphology: 2 };
        let it = Item { look: Some(l.clone()), icon: (1, 1), ..Item::default() };
        assert_eq!(key(male, &it), (234, 12, Some((19, DyeTarget::WeaponsAndArmor))));
        assert_eq!(key(Identity { female: true, ..male }, &it).0, 233);
        // no look: the world's picture as named
        assert_eq!(key(male, &Item { icon: (216, 4), ..Item::default() }), (216, 4, None));
    }
}
