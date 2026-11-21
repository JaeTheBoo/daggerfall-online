//! A granted piece's id (`src/systems/loot/grantUid.js`): a pure hash of where the piece came from and who took it,
//! so the game server that grants it and the client that receives it stamp the same id.

use crate::shared::{js, seeded_rolls};

/// A grant's place: a base place's number or a stored piece's id.
#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    Base(f64),
    Stored(String),
}

/// One grant: the room, the container and its generation, the bonus or base side, the place, the realm character
/// (`None` for a seat with no record) and, for a stack or gold, the count granted from that place before.
#[derive(Clone, Debug, PartialEq)]
pub struct Grant {
    pub room: String,
    pub canon: String,
    pub g: f64,
    pub bonus: bool,
    pub p: Place,
    pub ci: Option<String>,
    pub before: Option<f64>,
}

/// `grantUidKey(...)`: what a grant's id hashes.
pub fn grant_uid_key(grant: &Grant) -> String {
    let place = match &grant.p {
        Place::Base(n) => js::number_to_string(*n),
        Place::Stored(s) => s.clone(),
    };
    let before = grant.before.map_or(String::new(), |b| format!("|{}", js::number_to_string(b)));
    format!(
        "{}|{}#{}|{}{}|{}{}",
        grant.room,
        grant.canon,
        js::number_to_string(grant.g),
        if grant.bonus { 'b' } else { 'p' },
        place,
        grant.ci.as_deref().unwrap_or("null"),
        before
    )
}

/// `grantUid(grant)`: 16 lowercase hex digits, two words of the key's dice.
pub fn grant_uid(grant: &Grant) -> String {
    let mut r = seeded_rolls(&grant_uid_key(grant));
    let mut word = || format!("{:08x}", (r() * 4_294_967_296.0).floor() as u64);
    let a = word();
    a + &word()
}
