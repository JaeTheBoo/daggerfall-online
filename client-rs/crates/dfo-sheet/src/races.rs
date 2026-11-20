//! The playable races (src/systems/races.js): RaceTemplate's identity, art names and racial effect flags.

/// One race (RaceTemplate).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RaceTemplate {
    /// The enum key (`DarkElf`).
    pub key: &'static str,
    /// The name a window prints (`Dark Elf`).
    pub name: &'static str,
    /// EntityEnums.Races, 1-based.
    pub id: u8,
    /// The art index (0..7).
    pub art_index: u8,
    /// The TEXT.RSC record of the chargen description.
    pub description_id: u16,
    /// The voice clip.
    pub clip_id: u16,
    /// The body morphology (`Human`, `Elf`, `Khajiit`, `Argonian`).
    pub morphology: &'static str,
    /// GetBodyMorphology's index.
    pub morphology_index: u8,
    /// DFCareer.EffectFlags the race resists.
    pub resistance_flags: u8,
    /// DFCareer.EffectFlags the race is immune to.
    pub immunity_flags: u8,
    /// Low tolerance flags (no playable race sets them).
    pub low_tolerance_flags: u8,
    /// Critical weakness flags (none set).
    pub critical_weakness_flags: u8,
    /// Special abilities (none set).
    pub special_abilities: u8,
}

impl RaceTemplate {
    fn two(n: u8) -> String {
        format!("{n:02}")
    }

    /// The chargen background, `SCBGnnI0.IMG`.
    pub fn background(&self) -> String {
        format!("SCBG{}I0.IMG", Self::two(self.art_index))
    }

    /// The two male body images.
    pub fn body_male(&self) -> [String; 2] {
        let t = Self::two(self.art_index);
        [format!("BODY{t}I0.IMG"), format!("BODY{t}I1.IMG")]
    }

    /// The two female body images.
    pub fn body_female(&self) -> [String; 2] {
        let a = self.art_index;
        [format!("BODY1{a}I0.IMG"), format!("BODY1{a}I1.IMG")]
    }

    /// The male heads file.
    pub fn heads_male(&self) -> String {
        format!("FACE{}I0.CIF", Self::two(self.art_index))
    }

    /// The female heads file.
    pub fn heads_female(&self) -> String {
        format!("FACE1{}I0.CIF", self.art_index)
    }
}

#[allow(clippy::too_many_arguments)]
const fn race(
    key: &'static str,
    name: &'static str,
    id: u8,
    description_id: u16,
    clip_id: u16,
    morphology: &'static str,
    morphology_index: u8,
    resistance_flags: u8,
    immunity_flags: u8,
) -> RaceTemplate {
    RaceTemplate {
        key,
        name,
        id,
        art_index: id - 1,
        description_id,
        clip_id,
        morphology,
        morphology_index,
        resistance_flags,
        immunity_flags,
        low_tolerance_flags: 0,
        critical_weakness_flags: 0,
        special_abilities: 0,
    }
}

/// `RACE_TEMPLATES`, in EntityEnums.Races order.
pub const RACE_TEMPLATES: [RaceTemplate; 8] = [
    race("Breton", "Breton", 1, 2003, 209, "Human", 2, 2, 0),
    race("Redguard", "Redguard", 2, 2002, 210, "Human", 2, 0, 0),
    race("Nord", "Nord", 3, 2000, 211, "Human", 2, 16, 0),
    race("DarkElf", "Dark Elf", 4, 2007, 212, "Elf", 1, 0, 0),
    race("HighElf", "High Elf", 5, 2006, 213, "Elf", 1, 0, 1),
    race("WoodElf", "Wood Elf", 6, 2005, 214, "Elf", 1, 0, 0),
    race("Khajiit", "Khajiit", 7, 2001, 215, "Khajiit", 3, 0, 0),
    race("Argonian", "Argonian", 8, 2004, 216, "Argonian", 0, 0, 0),
];

/// `FACES_PER_RACE`.
pub const FACES_PER_RACE: u8 = 10;

/// `raceByKey(key)`.
pub fn race_by_key(key: &str) -> Option<&'static RaceTemplate> {
    RACE_TEMPLATES.iter().find(|r| r.key == key)
}

/// `raceById(id)`.
pub fn race_by_id(id: u8) -> Option<&'static RaceTemplate> {
    RACE_TEMPLATES.iter().find(|r| r.id == id)
}
