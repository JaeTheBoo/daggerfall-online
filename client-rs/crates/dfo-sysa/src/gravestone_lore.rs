//! `src/systems/gravestoneLore.js`: a graveyard's stone read in Info mode answers one weathered, anonymous line. The
//! port's own flavour; no stone names a villager.

/// The sixteen phrases.
pub const GRAVESTONE_PHRASES: [&str; 16] = [
    "Here lies one the plague did not ask twice.",
    "The stone is worn smooth. Only \"beloved\" still reads.",
    "Born in one age, buried in another.",
    "A merchant, honest by the end.",
    "Taken by the road, brought home by it too.",
    "No name. The moss took it first.",
    "They said the wolves would not come this far.",
    "Rest well. The vault beneath answers no knock.",
    "A soldier who never once drew steel in anger.",
    "The dates are close together. The winter, they say.",
    "Carved by a hand that loved them, and could not spell.",
    "Do not linger past dusk to read the rest.",
    "A debt is owed here, and no one living remembers whose.",
    "This one, they buried facing east. No one recalls why.",
    "Once a name here. Now only a shape in the stone.",
    "The ground is soft. Something was dug, and something was put back.",
];

/// `randomEpitaph(rolls)`: the phrase at `floor(roll * 16)`, never past the last. A roll under 0 or NaN reads none.
pub fn random_epitaph(roll: f64) -> Option<&'static str> {
    let i = (roll * GRAVESTONE_PHRASES.len() as f64).floor();
    let i = crate::js::jsmath::min(i, (GRAVESTONE_PHRASES.len() - 1) as f64);
    if i >= 0.0 {
        Some(GRAVESTONE_PHRASES[i as usize])
    } else {
        None
    }
}
