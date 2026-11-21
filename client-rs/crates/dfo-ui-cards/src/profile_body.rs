//! The profile's body preview (src/ui/profileBody.js): which bodies it may show (the MW model when third person is on, the
//! Eye of the Beholder sprite), the sprite's look from the mod's settings, and the key a drawn body is kept by. The
//! model's stage and the sprite's decode are the renderer's.

/// `PROFILE_BODY_KINDS`.
pub const PROFILE_BODY_KINDS: [&str; 2] = ["mw", "sprite"];
/// `CAPSULE_HEIGHT`: the head's height without a model to ask.
pub const CAPSULE_HEIGHT: f64 = 1.8;
/// `LAYERED_OWN`: Graphics.LayeredGear's "the character's own body".
pub const LAYERED_OWN: i64 = 3;

/// The Eye of the Beholder settings the preview reads.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct EotbSettings {
    pub layered_gear: i64,
    pub on_foot: i64,
    pub billboard_scale: Option<f64>,
    pub fine_billboard_scale: f64,
}

/// `profileSpriteLook`: the sprite's look; `gender` is the worn-armour body ("female", "male") or none for off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpriteLook {
    pub on_foot: i64,
    pub gender: Option<&'static str>,
    pub outfit: Option<String>,
}

/// `layeredGenderOf`.
pub fn layered_gender_of(choice: i64, own: Option<&str>) -> Option<&'static str> {
    match choice {
        1 => Some("female"),
        2 => Some("male"),
        LAYERED_OWN => Some(if own == Some("female") { "female" } else { "male" }),
        _ => None,
    }
}

pub fn profile_sprite_look(gender: Option<&str>, outfit: Option<&str>, s: &EotbSettings) -> SpriteLook {
    let g = layered_gender_of(s.layered_gear, gender);
    SpriteLook {
        on_foot: s.on_foot,
        gender: g,
        outfit: g.map(|_| outfit.filter(|o| !o.is_empty()).unwrap_or("lll").to_string()),
    }
}

/// `spriteScaleOf`.
pub fn sprite_scale_of(s: &EotbSettings) -> f64 {
    s.billboard_scale.unwrap_or(1.0) + s.fine_billboard_scale
}

/// `mwHeadOf`: the model's height, else the capsule's at the race's scale.
pub fn mw_head_of(body_height: Option<f64>, race_scale: Option<f64>) -> f64 {
    body_height.unwrap_or(CAPSULE_HEIGHT * race_scale.unwrap_or(1.0))
}

/// `profileBodies().kinds`: the model only with third person on.
pub fn profile_body_kinds(third_person: bool) -> Vec<&'static str> {
    PROFILE_BODY_KINDS.iter().copied().filter(|k| *k != "mw" || third_person).collect()
}

/// `lookKey`: what a drawn body is kept by, so a settings change draws it again.
pub fn look_key(kind: &str, look: &SpriteLook, scale: f64) -> String {
    if kind == "mw" {
        return "mw".into();
    }
    let mut j = format!("{{\"onFoot\":{},\"wornArmour\":{}", look.on_foot, look.gender.is_some());
    if let (Some(g), Some(o)) = (look.gender, &look.outfit) {
        j.push_str(&format!(",\"gender\":\"{g}\",\"outfit\":\"{o}\""));
    }
    format!("{j}}}@{scale}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks() {
        let s = EotbSettings { layered_gear: LAYERED_OWN, billboard_scale: Some(1.5), ..EotbSettings::default() };
        let l = profile_sprite_look(Some("female"), None, &s);
        assert_eq!(
            look_key("sprite", &l, sprite_scale_of(&s)),
            "{\"onFoot\":0,\"wornArmour\":true,\"gender\":\"female\",\"outfit\":\"lll\"}@1.5"
        );
        assert_eq!(profile_body_kinds(false), ["sprite"]);
        assert_eq!(mw_head_of(None, Some(1.1)), 1.8 * 1.1);
    }
}
