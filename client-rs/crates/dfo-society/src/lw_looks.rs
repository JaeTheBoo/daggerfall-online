//! What a resident looks like (`src/systems/livingWorld/looks.js`): the class they walk the town in, and the still
//! picture one keeping their place alone stands as (Daggerfall's own NPC flats, by kind and sex).

use crate::lw_seed::{lw_seed, text_seed};
use crate::town_tables::{is_order_faction, mobile as m, FIGHTERS_GUILD, MAGES_GUILD};

/// The classes a guild's own members walk the town in.
pub const MAGES_CLASSES: [i32; 6] = [m::MAGE, m::HEALER, m::SORCERER, m::BATTLEMAGE, m::SPELLSWORD, m::NIGHTBLADE];
pub const FIGHTERS_CLASSES: [i32; 6] = [m::WARRIOR, m::BARBARIAN, m::ARCHER, m::RANGER, m::MONK, m::KNIGHT];
/// A temple's priest walks in the healer's robes.
pub const PRIEST_CLASS: i32 = m::HEALER;

/// `townClassOf(res)`: the class a resident walks the town in, or none (their own outfit).
pub fn town_class_of(id: &str, job: &str, cls: Option<i32>, faction: Option<f64>) -> Option<i32> {
    if cls.is_some() {
        return cls;
    }
    if job == "priest" {
        return Some(PRIEST_CLASS);
    }
    if job != "guildsman" {
        return None;
    }
    let f = faction.unwrap_or(0.0);
    if is_order_faction(f) {
        return Some(m::KNIGHT);
    }
    let list: &[i32] = if f == MAGES_GUILD {
        &MAGES_CLASSES
    } else if f == FIGHTERS_GUILD {
        &FIGHTERS_CLASSES
    } else {
        return None;
    };
    Some(list[lw_seed(&[f64::from(text_seed(id)), f64::from(0x636c7373)]) as usize % list.len()])
}

/// A kind of still picture's flats by sex: (archive, record).
pub struct StillKind {
    pub role: &'static str,
    pub male: &'static [(i32, i32)],
    pub female: &'static [(i32, i32)],
}

/// `STILL_FLATS`: Daggerfall's still pictures of its people by kind and sex.
pub const STILL_FLATS: [StillKind; 7] = [
    StillKind {
        role: "beggar",
        male: &[(182, 21), (182, 29), (184, 27), (182, 30), (182, 31), (182, 14), (182, 16)],
        female: &[(182, 44), (183, 15)],
    },
    StillKind {
        role: "merchant",
        male: &[(184, 0), (183, 16), (184, 16), (180, 3), (182, 1), (182, 3), (182, 2), (182, 0)],
        female: &[(182, 27), (182, 11), (180, 0)],
    },
    StillKind {
        role: "crafter",
        male: &[(182, 59), (182, 7), (182, 8), (184, 17), (184, 16), (182, 1), (182, 3), (182, 2)],
        female: &[(182, 26), (182, 12), (182, 11), (180, 0)],
    },
    StillKind {
        role: "labourer",
        male: &[(184, 17), (182, 39), (182, 19), (182, 20), (182, 23), (182, 17)],
        female: &[(182, 12), (182, 26), (184, 26)],
    },
    StillKind { role: "fisher", male: &[(182, 25), (182, 35)], female: &[(182, 12), (184, 26)] },
    StillKind {
        role: "priest",
        male: &[(183, 12), (182, 22), (181, 2)],
        female: &[(182, 56), (182, 28), (182, 9), (182, 10)],
    },
    StillKind {
        role: "court",
        male: &[(180, 2), (183, 4), (175, 14), (182, 15), (183, 5), (182, 40)],
        female: &[(180, 1), (182, 47), (184, 5), (184, 29), (182, 27)],
    },
];

/// `MOVING_STILLS`: the still pictures whose record moves.
pub const MOVING_STILLS: [(i32, i32); 7] = [(180, 3), (182, 0), (181, 2), (180, 2), (175, 14), (180, 1), (182, 47)];

/// `stillRoleOf(res, e)`: the kind of still picture one keeping their place alone stands as at this stay (`kind`, and
/// the building of the spot it is at), or none.
pub fn still_role_of(
    job: &str,
    work: Option<f64>,
    kind: Option<&str>,
    at_building: Option<f64>,
) -> Option<&'static str> {
    let kind = kind?;
    if kind == "beg" {
        return Some("beggar");
    }
    if kind == "stall" {
        return match job {
            "merchant" => Some("merchant"),
            "crafter" => Some("crafter"),
            "fisher" => Some("fisher"),
            "labourer" => Some("labourer"),
            _ => None,
        };
    }
    (job == "priest" && kind == "social" && work.is_some() && at_building == work).then_some("priest")
}

/// `stillFlatOf(res, role)`: the still picture a resident stands as, their seed's among their kind's of their sex
/// that move; none where there is none.
pub fn still_flat_of(id: &str, sex: &str, role: &str) -> Option<(i32, i32)> {
    let kind = STILL_FLATS.iter().find(|k| k.role == role)?;
    let all = if sex == "female" { kind.female } else { kind.male };
    let list: Vec<(i32, i32)> = all.iter().copied().filter(|f| MOVING_STILLS.contains(f)).collect();
    if list.is_empty() {
        return None;
    }
    Some(list[lw_seed(&[f64::from(text_seed(id)), f64::from(0x7374696c)]) as usize % list.len()])
}
