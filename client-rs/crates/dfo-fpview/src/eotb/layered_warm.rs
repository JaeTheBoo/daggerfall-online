//! A layered body's clips composed before they play (src/player/eyeOfTheBeholder/layeredWarm.js): when the look
//! changes, the frames its hands can play next are queued and composed a few a frame, so a blow never holds the walk's
//! frame while its own are composed.

use super::layered_weapon::is_bow_code;

/// How many of a look's clip frames are asked for a frame.
pub const LAYERED_WARM_A_FRAME: usize = 4;

/// A layered look as warmed: the body, the outfit and the hands.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WarmLook {
    pub worn_armour: bool,
    pub gender: Option<String>,
    pub outfit: Option<String>,
    pub weapon: Option<String>,
    pub offhand: Option<String>,
    pub cast: Option<i32>,
    pub spell_hand: bool,
}

/// What a look's clip frames are keyed by, or None for no layered body.
pub fn warm_sig_of(lk: &WarmLook) -> Option<String> {
    let outfit = lk.outfit.as_deref().filter(|o| !o.is_empty())?;
    if !lk.worn_armour {
        return None;
    }
    Some(
        [
            lk.gender.as_deref().unwrap_or(""),
            outfit,
            lk.weapon.as_deref().unwrap_or(""),
            lk.offhand.as_deref().unwrap_or(""),
            &lk.cast.map(|c| c.to_string()).unwrap_or_default(),
            if lk.spell_hand { "1" } else { "0" },
        ]
        .join("|"),
    )
}

/// One frame to warm: the table, the view, the frame, and the strike a pair's blow is drawn with (the look's own,
/// sheathed and strike dropped, otherwise).
#[derive(Clone, Debug, PartialEq)]
pub struct WarmFrame {
    pub table: &'static str,
    pub view: i32,
    pub frame: i32,
    pub strike: Option<char>,
}

/// The frames the look's hands can play next, drawn: the swing (each hand's for a pair), the loose for a bow, the
/// cast where a spell is readied - every view.
pub fn warm_frames_of(lk: &WarmLook, frame_count: impl Fn(&str) -> i32, views: i32) -> Vec<WarmFrame> {
    if warm_sig_of(lk).is_none() {
        return Vec::new();
    }
    let mut clips: Vec<(&'static str, Option<char>)> = if lk.weapon.as_deref().is_some_and(is_bow_code) {
        vec![("AttackRanged", None)]
    } else if lk.offhand.as_deref().is_some_and(|o| !o.is_empty()) {
        vec![("AttackMelee", Some('R')), ("AttackMelee", Some('L'))]
    } else {
        vec![("AttackMelee", None)]
    };
    if lk.cast.is_some() {
        clips.push(("AttackSpell", None));
    }
    let mut out = Vec::new();
    for (table, strike) in clips {
        for frame in 0..frame_count(table) {
            for view in 0..views {
                out.push(WarmFrame { table, view, frame, strike });
            }
        }
    }
    out
}
