//! An item's names as the pack and the tooltip show them (`src/systems/item/itemInfo.js` shownItemName,
//! resolveItemName, itemNameParts, itemLongName, itemSaysMaterial, armorShouldShowMaterial), and a maker's mark
//! (`src/net/recipeLaw.js` makerName, makerMark).
//!
//! The default locale only: English reads no table, so every localized lookup the JS makes (an item's template name,
//! a MAGIC.DEF name, a soul's name, a book's title, the format strings) answers its English fallback, and none of
//! them needs ARENA2. The names the JS keeps as its own data (book titles, the bestiary's names, the Iliac cards, the
//! wagons, the potion recipes) come from `data/names.json`.

use serde_json::Value;

use crate::armor::is_shield_template;
use crate::info::material_name;
use crate::inventory::item_is_identified;
use crate::item::Item;
use crate::js;
use crate::namefilter::{mask_text, text_caught, NameData};
use crate::weapons::HAND_WRAPS_TEMPLATE;
use crate::ItemRules;

/// `TEMPLATES.Helm`.
const HELM_TEMPLATE: i64 = 107;
/// The soul trap's template.
const SOUL_TRAP_TEMPLATE: i64 = 274;
/// An Iliac Hand card's template.
const ILIAC_CARD_TEMPLATE: i64 = 581;
/// The wagon's template (the Small Cart's).
const SMALL_CART_TEMPLATE: i64 = 93;
/// A potion's bottle.
const GLASS_BOTTLE_TEMPLATE: i64 = 83;
/// `ARMOR_MATERIAL.Chain` and `.Iron`, the HelmAndShieldMaterialDisplay gates.
const CHAIN: f64 = 256.0;
const IRON: f64 = 512.0;
/// `RARE_OR_BETTER`.
const RARE_OR_BETTER: [&str; 4] = ["rare", "legendary", "aetheric", "gilded"];

/// What a name reads with besides the item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NameOpts {
    /// The GUI setting HelmAndShieldMaterialDisplay (0 to 3; 0 the default).
    pub helm_shield_material: i64,
    /// `differentiatePlantIngredients`: a plant says (northern) or (southern).
    pub plant_regions: bool,
}

impl Default for NameOpts {
    fn default() -> Self {
        NameOpts {
            helm_shield_material: 0,
            plant_regions: true,
        }
    }
}

/// A long name in its two parts: the name, and the metal a skin draws on its own line ('' for none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameParts {
    pub name: String,
    pub material: String,
}

/// `armorShouldShowMaterial(item, setting)`: an artifact never; a helm or shield by the setting; other armour always.
pub fn armor_should_show_material(item: &Item, setting: i64) -> bool {
    if item.truthy("artifact") {
        return false;
    }
    let helm_or_shield =
        is_shield_template(item.template_index()) || item.is_template(HELM_TEMPLATE);
    if !helm_or_shield {
        return true;
    }
    let none = Value::from(-1);
    let m = Some(js::nullish_or(item.get("material"), &none));
    match setting {
        1 => js::ge(m, Some(&Value::from(IRON))),
        2 => js::ge(m, Some(&Value::from(CHAIN))),
        3 => true,
        _ => false,
    }
}

/// `makerName(name)`: a maker's name as a record signs it - no control characters, trimmed, at most the bound in
/// UTF-16 units (a pair the cut would split dropped whole).
pub fn maker_name(name: &Value) -> Option<String> {
    let name = name.as_str()?;
    let clean: String = name
        .chars()
        .filter(|c| !matches!(*c as u32, 0..=0x1f | 0x7f))
        .collect();
    let max = NameData::get().maker_max;
    let mut units = 0;
    let cut: String = js::trim(&clean)
        .chars()
        .take_while(|c| {
            units += c.len_utf16();
            units <= max
        })
        .collect();
    let n = js::trim(&cut);
    (!n.is_empty()).then(|| n.to_string())
}

/// `makerMark(name)`: the maker's name, unless the name filter catches a word in it.
pub fn maker_mark(name: &Value) -> Option<String> {
    maker_name(name).filter(|n| text_caught(n).is_none())
}

/// `shownItemName(item)`: the item's own name with a player's words starred; `None` where it has none.
pub fn shown_item_name(item: &Item) -> Option<String> {
    match item.get("name") {
        None | Some(Value::Null) => None,
        Some(v) => Some(mask_text(&js::value_to_string(v))),
    }
}

/// `wagonItemName(item)`: a marked wagon's kind's name.
fn wagon_item_name(item: &Item) -> Option<String> {
    if !item.is_template(SMALL_CART_TEMPLATE) {
        return None;
    }
    let kind = item.str("wagonKind").filter(|k| *k != "cart")?;
    NameData::get().wagons.get(kind).cloned()
}

/// `bookTitle(message ?? -1)`: a classic book's title (the legacy 10000 read as 5), else the port's book's.
fn book_title(message: Option<&Value>) -> Option<String> {
    let id = match message {
        None | Some(Value::Null) => -1.0,
        Some(v) => v.as_f64()?,
    };
    let d = NameData::get();
    let key = if id == 10000.0 { 5.0 } else { id };
    d.books
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, t)| t.clone())
        .or_else(|| {
            d.port_books
                .iter()
                .find(|(k, _)| *k == id)
                .and_then(|(_, t)| t.clone())
        })
}

/// `iliacCardName(item)` of a card (`isIliacCard`): "Card: Rat", or "Card" for one the catalogue lacks.
fn iliac_card_name(item: &Item) -> Option<String> {
    if !item.is("UselessItems2", ILIAC_CARD_TEMPLATE) {
        return None;
    }
    let id = item.str("card")?;
    Some(
        NameData::get()
            .cards
            .iter()
            .find(|(k, _)| k == id)
            .map_or_else(|| "Card".into(), |(_, n)| format!("Card: {n}")),
    )
}

/// The soul trap's suffix: " (Rat)" for a trapped soul the bestiary names.
fn soul_trap_suffix(item: &Item) -> String {
    if !item.is("MiscItems", SOUL_TRAP_TEMPLATE) {
        return String::new();
    }
    let Some(id) = item
        .num("trappedSoulType")
        .filter(|x| x.fract() == 0.0)
        .map(|x| x as i64)
    else {
        return String::new();
    };
    let at = match id {
        0..=42 => id,
        128..=146 => 43 + id - 128,
        _ => return String::new(),
    };
    usize::try_from(at)
        .ok()
        .and_then(|i| NameData::get().enemies.get(i).cloned().flatten())
        .filter(|n| !n.is_empty())
        .map(|n| format!(" ({n})"))
        .unwrap_or_default()
}

/// `potionMacroName(item)` of a potion: "Potion of" its recipe's name, or of Unknown Powers.
fn potion_name(item: &Item) -> String {
    let key = item.num("potionRecipeKey");
    let name = NameData::get()
        .potions
        .iter()
        .find(|(k, _)| Some(*k) == key)
        .map_or("Unknown Powers", |(_, n)| n.as_str());
    format!("Potion of {name}")
}

/// `withholdsMaterialPrefix(item)`: the name takes no metal in front.
fn withholds_material_prefix(item: &Item) -> bool {
    item.is_true("qlNamed")
        || !item_is_identified(item)
        || ["artifact", "legendary", "aetheric", "gilded"]
            .iter()
            .any(|k| item.truthy(k))
}

/// `saysWithheldMaterial(item)`: a bare name still says its metal on the sub-line.
fn says_withheld_material(item: &Item) -> bool {
    let rare_or_better = item
        .str("rarity")
        .is_some_and(|r| RARE_OR_BETTER.contains(&r))
        || ["legendary", "aetheric", "gilded"]
            .iter()
            .any(|k| item.truthy(k));
    !item.truthy("artifact") && (item_is_identified(item) || rare_or_better)
}

impl ItemRules {
    /// `templateText(templateByIndex(item.templateIndex))`: the template's name, '' for none.
    fn template_text(&self, item: &Item) -> String {
        self.book
            .of(item.template_index())
            .and_then(|t| t.name.clone())
            .unwrap_or_default()
    }

    /// `gearMaterialText(item)`: the metal a weapon or a piece of armour says, '' where it is withheld.
    fn gear_material_text(&self, item: &Item, opts: NameOpts) -> String {
        let says = (item.in_group("Weapons")
            && !self.is_ammunition(item)
            && !item.is_template(HAND_WRAPS_TEMPLATE))
            || (item.in_group("Armor")
                && armor_should_show_material(item, opts.helm_shield_material));
        if says {
            material_name(item).to_string()
        } else {
            String::new()
        }
    }

    /// `resolveItemName(item)`: the item's own name with `%it` filled from its template's; an unidentified item's is
    /// the bare template, an artifact's its own, a book's its title, a card's the catalogue's.
    pub fn resolve_item_name(&self, item: &Item) -> String {
        let template_name = self.template_text(item);
        if let Some(w) = wagon_item_name(item) {
            return w;
        }
        if !item_is_identified(item) {
            return template_name;
        }
        let short = shown_item_name(item).unwrap_or_else(|| template_name.clone());
        if item.truthy("artifact") {
            return short;
        }
        if item.in_group("Books") {
            return book_title(item.get("message")).unwrap_or(short);
        }
        if let Some(card) = iliac_card_name(item) {
            return card;
        }
        if template_name.is_empty() {
            short
        } else {
            short.replace("%it", &template_name)
        }
    }

    /// `namePartsOf(item)`: ResolveItemLongName's arms. A quest letter's signoff is not read: the client has no quest
    /// machine, so the plain name stands, as the JS's own answer with none.
    fn name_parts_of(&self, item: &Item, opts: NameOpts) -> NameParts {
        let base = self.resolve_item_name(item);
        let parts = |name: String, material: String| NameParts { name, material };
        if withholds_material_prefix(item) {
            let material = if says_withheld_material(item) {
                self.gear_material_text(item, opts)
            } else {
                String::new()
            };
            return parts(base, material);
        }
        if opts.plant_regions && js::lt(item.get("templateIndex"), Some(&Value::from(18))) {
            if item.in_group("PlantIngredients1") {
                return parts(format!("{base} (northern)"), String::new());
            }
            if item.in_group("PlantIngredients2") {
                return parts(format!("{base} (southern)"), String::new());
            }
        }
        let material = self.gear_material_text(item, opts);
        let marked =
            item.get("quality").and_then(Value::as_f64) == Some(4.0) || item.is_true("marked");
        let provenance_ok =
            item.str("provenance").is_some() && js::is_hex16(item.get("provenance"));
        let maker = item.str("maker").filter(|m| {
            marked && provenance_ok && maker_mark(&Value::from(*m)).as_deref() == Some(*m)
        });
        if let Some(maker) = maker {
            let metal = if material.is_empty() {
                String::new()
            } else {
                format!("{material} ")
            };
            return parts(format!("{maker}'s {metal}{base}"), String::new());
        }
        if item.is("UselessItems1", GLASS_BOTTLE_TEMPLATE) {
            let potent = if item.is_integer("potent") && item.num_or("potent", 0.0) > 0.0 {
                "Potent "
            } else {
                ""
            };
            return parts(format!("{potent}{}", potion_name(item)), material);
        }
        parts(format!("{base}{}", soul_trap_suffix(item)), material)
    }

    /// `itemNameParts(item, opts)`: the long name in its two parts, a Project Legacy heirloom's house on the whole.
    pub fn item_name_parts(&self, item: &Item, opts: NameOpts) -> NameParts {
        let parts = self.name_parts_of(item, opts);
        let house = item
            .get("heirloom")
            .and_then(|h| h.get("house"))
            .and_then(Value::as_str);
        let Some(house) = house.filter(|h| !h.is_empty() && item_is_identified(item)) else {
            return parts;
        };
        let bare = withholds_material_prefix(item);
        let whole = if !parts.material.is_empty() && !bare {
            format!("{} {}", parts.material, parts.name)
        } else {
            parts.name
        };
        NameParts {
            name: if house.starts_with("of ") {
                format!("{whole} of the house {house}")
            } else {
                format!("{house}'s {whole}")
            },
            material: if bare { parts.material } else { String::new() },
        }
    }

    /// `itemLongName(item, opts)`: the name every item list's tooltip shows, its metal in front where it says one.
    pub fn item_long_name(&self, item: &Item, opts: NameOpts) -> String {
        let NameParts { name, material } = self.item_name_parts(item, opts);
        let names_its_metal = self
            .template_text(item)
            .to_lowercase()
            .starts_with(&format!("{} ", material.to_lowercase()));
        if material.is_empty() || withholds_material_prefix(item) || names_its_metal {
            return name;
        }
        format!("{material} {name}")
    }

    /// `itemSaysMaterial(item)`: whether the pack says the piece's metal anywhere, so a filter by metal finds it.
    pub fn item_says_material(&self, item: &Item, opts: NameOpts) -> bool {
        !self.gear_material_text(item, opts).is_empty()
            && (!withholds_material_prefix(item) || says_withheld_material(item))
    }
}
