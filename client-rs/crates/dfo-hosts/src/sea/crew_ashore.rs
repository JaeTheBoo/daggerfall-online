//! A companion's look (the display half of src/scenes/crewAshore.js): the seed his body's race, face, head, hair and
//! clothes are drawn by, the same through every door, load and machine. Where the companions stand, follow and fight is
//! the companions' law (dfo-combat's AI); the portal effects they arrive and leave by are the place's.

/// A member's party key: his own key, else his boat's and his name.
pub fn companion_key_of(key: Option<&str>, boat: &str, name: &str) -> String {
    key.map_or_else(|| format!("{boat}:{name}"), str::to_string)
}

/// A companion's person seed: the member's own (a whole number 0..2^32) where the party keeps one, else FNV-1a over his
/// party key's UTF-16 code units.
pub fn companion_person(person: Option<f64>, key: &str) -> u32 {
    if let Some(p) = person.filter(|p| p.fract() == 0.0 && (0.0..=4294967295.0).contains(p)) {
        return p as u32;
    }
    super::fnv_utf16(key)
}
