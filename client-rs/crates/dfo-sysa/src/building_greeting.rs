//! `src/systems/buildingGreeting.js`: what a building says as one walks in (DaggerfallInterior's greetings): a
//! house's "This is a private residence" unless it is owned, broken into or a guild's; a shop's quality line.

/// The house greeting's text id.
pub const HOUSE_GREETING_TEXT_ID: f64 = 256.0;
/// Factions whose houses never greet.
pub const GREETING_EXCLUDED_FACTION_IDS: [f64; 2] = [42.0, 108.0];
/// `BUILDING_TYPES.House1` .. `House4`.
pub const HOUSE1: f64 = 17.0;
pub const HOUSE4: f64 = 20.0;

/// `shopQualityTextId(quality)`.
pub fn shop_quality_text_id(quality: f64) -> f64 {
    if quality <= 3.0 {
        270.0
    } else if quality <= 7.0 {
        269.0
    } else if quality <= 13.0 {
        268.0
    } else if quality <= 17.0 {
        267.0
    } else {
        266.0
    }
}

/// `isGreetingHouse`.
pub fn is_greeting_house(building_type: f64) -> bool {
    (HOUSE1..=HOUSE4).contains(&building_type)
}

/// What one walks into.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Building {
    pub building_type: f64,
    pub quality: f64,
    pub faction_id: f64,
    pub unlocked: bool,
    pub broken_in: bool,
    pub house_owned: bool,
    pub is_shop: bool,
}

/// The greeting's kind and text id.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Greeting {
    House(f64),
    ShopQuality(f64),
}

/// `buildingGreeting(b)`.
pub fn building_greeting(b: &Building) -> Option<Greeting> {
    if b.unlocked
        && is_greeting_house(b.building_type)
        && !GREETING_EXCLUDED_FACTION_IDS.contains(&b.faction_id)
        && !b.house_owned
    {
        return (!b.broken_in).then_some(Greeting::House(HOUSE_GREETING_TEXT_ID));
    }
    b.is_shop.then(|| Greeting::ShopQuality(shop_quality_text_id(b.quality)))
}

/// Where the shop's quality line is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualityShown {
    Popup,
    Hud,
    None,
}

/// `shopQualityPresentation(setting)`: the GUI setting ShopQualityPresentation, 0..2.
pub fn shop_quality_presentation(setting: f64) -> QualityShown {
    if setting == 0.0 {
        QualityShown::Popup
    } else if setting == 1.0 {
        QualityShown::Hud
    } else {
        QualityShown::None
    }
}
