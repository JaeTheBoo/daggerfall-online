//! Port of src/scenes/comeSailAway/sailEmblem.js: a guild's arms as the emblem its sails wear - the arms drawn as the
//! crest draws them ([`draw_arms`]) on a square of SAIL_EMBLEM_PX.

use super::crest::{canvas, draw_arms};
use dfo_scene::naval::flag::Arms;
use dfo_ui::image::UiImage;

/// The emblem's side, pixels - the port's sails are 64 across.
pub const SAIL_EMBLEM_PX: u32 = 64;

/// `sailEmblemKey(arms)`: its arms' key (dfo_society::guild_arms::arms_key) and whether its logo has loaded - the
/// emblem is drawn again when it does.
pub fn sail_emblem_key(arms_key: &str, logo_loaded: bool) -> String {
    format!("{arms_key}|{}", u8::from(logo_loaded))
}

/// `sailEmblemOf(arms)`: the emblem (RGBA, top-down), or None where there are no arms or nothing draws.
pub fn sail_emblem_of(heraldry: Option<&Arms>, has_arms: bool, logo: Option<&UiImage>) -> Option<UiImage> {
    if !has_arms {
        return None;
    }
    let mut cv = canvas(SAIL_EMBLEM_PX, SAIL_EMBLEM_PX);
    draw_arms(&mut cv, heraldry, 0.0, 0.0, f64::from(SAIL_EMBLEM_PX), logo).then_some(cv)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_arms_no_emblem_and_the_key_marks_the_logo() {
        assert!(sail_emblem_of(None, false, None).is_none());
        assert_eq!(sail_emblem_key("k#", true), "k#|1");
        assert_eq!(sail_emblem_key("k#", false), "k#|0");
        let wolf = Arms { field: "azure".into(), border: "gold".into(), device: "wolf".into(), ..Arms::default() };
        let e = sail_emblem_of(Some(&wolf), true, None).expect("the wolf's emblem");
        assert_eq!((e.width, e.height), (SAIL_EMBLEM_PX, SAIL_EMBLEM_PX));
        assert!(e.rgba.chunks_exact(4).any(|p| p[3] > 0), "the shield is drawn");
    }
}
