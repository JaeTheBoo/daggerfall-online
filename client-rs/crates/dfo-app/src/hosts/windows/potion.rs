//! The potion maker's door (src/scenes/potionMakerHost.js `potionMakerHooks`): at an alchemy station, online, a mix the
//! recipe law accepts is the station's brew, asked of the service; elsewhere the classic mix stands and the maker says
//! why it earned nothing. The window is dfo-ui-panes' potion maker (`--screen potion`); its grid and the classic mix
//! (DFU's minter) are the pack's, which the client does not keep: the brew's answer is the service's.

use dfo_magic::alchemy::{brew_spends, ingredient_keys, potion_by_id};
use dfo_trades::professions::law::profession_name;
use dfo_trades::professions::materials::PLANT_GROUPS;

use super::{ask, WinOut};
use crate::panels::PanelId;

pub const SCREEN: &str = "potion";

pub const UNPORTED: &[(&str, &str)] = &[];

/// The maker's presses as `craftDoorPresses({ payer, mix: null })` hands them back: `mix` the realm's ask route where
/// the crafts go through a home, None where the mix is the page's own.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MixPresses {
    pub mix: Option<&'static str>,
}

/// The realm home's door as the maker sees it (craftDoor.js `setCraftDoor`'s door): served while acts go through a home.
pub struct HomeCraftDoor {
    pub served: bool,
}

impl dfo_rulesp::craft_door::CraftDoor<MixPresses> for HomeCraftDoor {
    fn served(&self) -> bool {
        self.served
    }
    fn presses(&self, _deps: MixPresses) -> MixPresses {
        MixPresses { mix: Some("mix") }
    }
}

/// The words a classic mix says online.
pub mod words {
    use super::profession_name;

    pub fn away() -> String {
        let p = profession_name("alchemy");
        format!(
            "A potion mixed here earns no {p} experience. At an alchemy station (an Alchemist's, a Mages Guild hall or your own home) the potion maker brews it from your Stores and what you carry, and it does."
        )
    }
    pub fn rank(potion: &str, rank: f64) -> String {
        let p = profession_name("alchemy");
        format!("Mixed as the classic potion maker mixes, it earns no {p} experience: {potion} is brewed from {p} rank {rank}.")
    }
    pub fn fee(fee: f64) -> String {
        let p = profession_name("alchemy");
        format!(
            "Mixed as the classic potion maker mixes, it earns no {p} experience: brewing it here costs {fee} gold."
        )
    }
    pub fn stored(potion: &str, rank: f64) -> String {
        let p = profession_name("alchemy");
        format!("{potion} is brewed from {p} rank {rank}. Take your Stores' ingredients out of the cauldron to mix it from what you carry.")
    }
    pub const BREWING: &str = "Brewing...";
}

/// One unit in the cauldron: a Stores unit carries its key; a carried one its template and (an herb) its group.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Unit {
    pub stores: Option<String>,
    pub template: f64,
    pub group: Option<String>,
}

/// `cauldronKey`: the Stores key a unit is spent under, or None for an ingredient the Stores never hold.
pub fn cauldron_key(u: &Unit) -> Option<String> {
    if let Some(k) = &u.stores {
        return Some(k.clone());
    }
    let keys = ingredient_keys(u.template);
    if keys.len() > 1 {
        let group_of = |k: &str| PLANT_GROUPS.iter().find(|(p, _)| k.starts_with(p)).map(|(_, g)| *g);
        let hit = keys.iter().find(|k| group_of(k).is_some() && group_of(k) == u.group.as_deref());
        return hit.or(keys.first()).map(|k| (*k).to_string());
    }
    keys.first().map(|k| (*k).to_string())
}

/// The profession's door at the maker (ui/professions/profPages.js `potionMakerDoor`): None offline.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Door {
    pub station: bool,
    pub rank: f64,
    pub fee: f64,
}

/// What a Mix asked first answers (`brew(result, cauldron)`).
#[derive(Clone, Debug, PartialEq)]
pub enum Brew {
    /// Offline, or no station's business: the classic mix, nothing said.
    Classic,
    /// The classic mix, and why it earned nothing.
    Said(String),
    /// Refused, nothing spent: the window's "potionFailed" (None) or a line.
    Refused(Option<String>),
    /// The station's brew, asked: the wait line, and the request.
    Asked(String, WinOut),
}

/// potions.js:mixCauldron (dfo-rulesc's): the recipe the cauldron's templates answer, as the potion's id `brew` takes.
// shortcut: DFU's recipes only (the realm's override rows are not fed here); upgrade when the realm's book reaches the window.
pub fn mixed_of(templates: &[f64]) -> Option<String> {
    let (key, _) = dfo_rulesc::systems::potions::Potions::default().mix_cauldron(templates)?;
    dfo_magic::alchemy::potions().iter().find(|p| p.key == key).map(|p| p.id.clone())
}

#[derive(Default)]
pub struct PotionDoor;

impl PotionDoor {
    // shortcut: the maker is opened at the profession's station, which no host routes yet; call it there.
    /// The maker opened over the world.
    #[allow(dead_code)]
    pub fn open(&self) -> WinOut {
        WinOut { opens: vec![PanelId::Potion], ..Default::default() }
    }

    /// potionMakerHost.js `mixAsk(cauldron)`: the classic mix asked of the realm through
    /// `craftDoorPresses` (craftDoor.js), or None where the mix is the page's own.
    pub fn mix_ask(
        &self,
        door: Option<&dyn dfo_rulesp::craft_door::CraftDoor<MixPresses>>,
        cauldron: &[Unit],
    ) -> Option<WinOut> {
        let realm = dfo_rulesp::craft_door::craft_door_presses(door, MixPresses::default());
        let route = realm.mix?;
        let keys: Vec<String> = cauldron.iter().filter_map(cauldron_key).collect();
        let args: Vec<&str> = keys.iter().map(String::as_str).collect();
        Some(WinOut { intents: vec![ask(SCREEN, route, &args)], ..Default::default() })
    }

    /// `brew(result, cauldron)`: `mixed` the recipe the classic law found (None: no recipe), `gold` the purse.
    pub fn brew(&self, door: Option<&Door>, mixed: Option<&str>, cauldron: &[Unit], gold: f64) -> Brew {
        let Some(d) = door else { return Brew::Classic };
        if !d.station {
            return Brew::Said(words::away());
        }
        let stored = cauldron.iter().any(|u| u.stores.is_some());
        let failed = || if stored { Brew::Refused(None) } else { Brew::Classic };
        let Some(potion) = mixed.and_then(potion_by_id) else { return failed() };
        let keys: Vec<Option<String>> = cauldron.iter().map(cauldron_key).collect();
        let refs: Vec<Option<&str>> = keys.iter().map(Option::as_deref).collect();
        if refs.iter().any(Option::is_none) || brew_spends(Some(potion), &refs).is_none() {
            return failed();
        }
        if d.rank < potion.rank {
            return if stored {
                Brew::Refused(Some(words::stored(&potion.name, potion.rank)))
            } else {
                Brew::Said(words::rank(&potion.name, potion.rank))
            };
        }
        if !stored && d.fee > gold {
            return Brew::Said(words::fee(d.fee));
        }
        let mut args: Vec<&str> = vec![&potion.id];
        args.extend(refs.iter().flatten());
        Brew::Asked(words::BREWING.into(), WinOut { intents: vec![ask(SCREEN, "brew", &args)], ..Default::default() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mix_is_asked_of_the_realm_only_through_a_served_home() {
        let p = PotionDoor;
        assert!(p.mix_ask(None, &[]).is_none());
        assert!(p.mix_ask(Some(&HomeCraftDoor { served: false }), &[]).is_none());
        let out = p.mix_ask(Some(&HomeCraftDoor { served: true }), &[]).expect("asked");
        assert_eq!(out.intents.len(), 1);
    }

    #[test]
    fn offline_the_mix_is_classic_and_away_from_a_station_it_says_why() {
        let p = PotionDoor;
        assert_eq!(p.brew(None, Some("healing"), &[], 0.0), Brew::Classic);
        let away = Door { station: false, ..Default::default() };
        assert!(matches!(p.brew(Some(&away), None, &[], 0.0), Brew::Said(w) if w.contains("alchemy station")));
    }

    #[test]
    fn a_stores_unit_with_no_recipe_is_refused_and_a_carried_one_mixes_classic() {
        let p = PotionDoor;
        let d = Door { station: true, rank: 9.0, fee: 0.0 };
        let stored = [Unit { stores: Some("p1:16".into()), ..Default::default() }];
        assert_eq!(p.brew(Some(&d), None, &stored, 0.0), Brew::Refused(None));
        assert_eq!(p.brew(Some(&d), None, &[Unit::default()], 0.0), Brew::Classic);
        assert_eq!(cauldron_key(&stored[0]).as_deref(), Some("p1:16"));
        assert_eq!(mixed_of(&[]), None);
        assert_eq!(p.open().opens, vec![PanelId::Potion]);
    }
}
