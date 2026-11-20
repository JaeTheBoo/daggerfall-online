//! The season's words in the world (`src/systems/pass/seasonWords.js`): the tremor's line by the stage, a Brass
//! Fissure's card and legend, the Colossus's and the Maul's lines.

use dfo_society::guild_words::{t, Arg, Words};

/// The tremor's line, by the stage: it grows.
pub fn tremor_text(w: &dyn Words, stage: i64) -> Option<String> {
    Some(match stage {
        0 => t(w, "season.tremor.0", "The ground shudders. Far below, brass grinds on brass.", &[]),
        1 => t(w, "season.tremor.1", "The ground heaves. Steam hisses out of cracks in the earth.", &[]),
        2 => t(w, "season.tremor.2", "The earth roars. Deep below, something vast is waking.", &[]),
        _ => return None,
    })
}
pub fn fissure_name(w: &dyn Words) -> String {
    t(w, "season.fissure.name", "Brass Fissure", &[])
}
pub fn fissure_heart(w: &dyn Words) -> String {
    t(w, "season.fissure.heart", "Heart Fissure", &[])
}
pub fn fissure_near(w: &dyn Words, near: &str) -> String {
    t(w, "season.fissure.near", "Near {near}", &[("near", Arg::Str(near.into()))])
}
pub fn fissure_guards(w: &dyn Words) -> String {
    t(w, "season.fissure.guards", "Dwemer constructs guard it.", &[])
}
pub fn fissure_wakes(w: &dyn Words) -> String {
    t(w, "season.fissure.wakes", "The Brass Colossus waits below it.", &[])
}
pub fn fissure_quiet(w: &dyn Words) -> String {
    t(w, "season.fissure.quiet", "Quiet while the gate stands beside it.", &[])
}
pub fn fissure_legend(w: &dyn Words) -> String {
    t(w, "season.fissure.legend", "Brass Fissure", &[])
}
pub fn colossus_name(w: &dyn Words) -> String {
    t(w, "season.colossus.name", "Brass Colossus", &[])
}
pub fn colossus_wakes(w: &dyn Words, near: &str) -> String {
    t(
        w,
        "season.colossus.wakes",
        "The Brass Colossus climbs out of the Heart Fissure near {near}.",
        &[("near", Arg::Str(near.into()))],
    )
}
pub fn colossus_falls(w: &dyn Words) -> String {
    t(w, "season.colossus.falls", "The Brass Colossus falls, and its heart-bell rings out.", &[])
}
pub fn colossus_maul(w: &dyn Words) -> String {
    t(w, "season.colossus.maul", "You take the Resonant Maul from the wreck.", &[])
}
