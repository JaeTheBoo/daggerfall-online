//! The court's warm-up of its bodies' sprites (src/scenes/gate/gateSpriteWarm.js): which mobiles a night can show,
//! so their frames are uploaded before the first one rises. The upload loop itself is dfo-render's texture store's.

use super::host::{flame_mobile, host_look_of, kind, BOSS_MOBILE};

/// The most frames decoded and uploaded in one frame, and the most looked over.
pub const SPRITE_WARM_UPLOADS: usize = 4;
pub const SPRITE_WARM_LOOKS: usize = 48;

/// nightMobiles: him, the Tithe-Imp, his host on a Legion-Lord's night, the Vanguard's kinds, his Flame on a
/// Sundering's and the Gaolers on a Captive's, each by his `aspect`, first seen first. None without a night.
pub fn night_mobiles(has_night: bool, aspect: &str, legion: bool, portents: &[&str]) -> Vec<u16> {
    if !has_night {
        return Vec::new();
    }
    let mut m: Vec<u16> = Vec::new();
    let mut add = |x: u16| {
        if !m.contains(&x) {
            m.push(x);
        }
    };
    add(BOSS_MOBILE);
    add(host_look_of(kind::TITHE, aspect).mobile);
    if legion {
        for k in [kind::HARRIER, kind::SAPPER, kind::BEARER] {
            add(host_look_of(k, aspect).mobile);
        }
    }
    if portents.contains(&"vanguard") {
        for k in [kind::HARRIER, kind::BRUTE, kind::CASTER, kind::MARKYNAZ] {
            add(host_look_of(k, aspect).mobile);
        }
    }
    if portents.contains(&"sunder") {
        add(flame_mobile(aspect));
    }
    if portents.contains(&"captive") {
        add(host_look_of(kind::GAOLER, aspect).mobile);
    }
    m
}
