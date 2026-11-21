//! The talk window's rules (`src/systems/talk/talk.js`, `src/systems/talk/talkTopics.js`; DFU's TalkManager): the compass a "where
//! is" answer names, what a townsperson knows, how a tone is taken, and which TEXT.RSC record answers. The words come
//! from TEXT.RSC by record id; the caller expands them.
//!
//! The knowledge and reaction rolls ride Daggerfall's own random stream (`DfRandom`, reseeded per question), so they
//! match the JS bit for bit. The tone's skill roll is an engine roll the caller hands in.

use dfo_sheet::dfrandom::DfRandom;

/// The compass words (`DIRECTION_HINTS`, English).
pub mod hint {
    pub const EAST: &str = "east";
    pub const NORTHEAST: &str = "northeast";
    pub const NORTH: &str = "north";
    pub const NORTHWEST: &str = "northwest";
    pub const WEST: &str = "west";
    pub const SOUTHWEST: &str = "southwest";
    pub const SOUTH: &str = "south";
    pub const SOUTHEAST: &str = "southeast";
    pub const RESOLVING_ERROR: &str = "...never mind...";
    pub const THIS_PLACE: &str = "this place";
}

/// fdlibm's `__ieee754_acos`, as V8's `Math.acos` computes it, so a point on a sector line falls the same side.
pub fn js_acos(x: f64) -> f64 {
    let pi = f64::from_bits(0x400921FB_54442D18);
    let pio2_hi = f64::from_bits(0x3FF921FB_54442D18);
    let pio2_lo = f64::from_bits(0x3C91A626_33145C07);
    let ps = [
        f64::from_bits(0x3FC55555_55555555),
        f64::from_bits(0xBFD4D612_03EB6F7D),
        f64::from_bits(0x3FC9C155_0E884455),
        f64::from_bits(0xBFA48228_B5688F3B),
        f64::from_bits(0x3F49EFE0_7501B288),
        f64::from_bits(0x3F023DE1_0DFDF709),
    ];
    let qs = [
        f64::from_bits(0xC0033A27_1C8A2D4B),
        f64::from_bits(0x40002AE5_9C598AC8),
        f64::from_bits(0xBFE6066C_1B8D0159),
        f64::from_bits(0x3FB3B8C5_B12E9282),
    ];
    let pq = |z: f64| {
        let p = z * (ps[0] + z * (ps[1] + z * (ps[2] + z * (ps[3] + z * (ps[4] + z * ps[5])))));
        let q = 1.0 + z * (qs[0] + z * (qs[1] + z * (qs[2] + z * qs[3])));
        p / q
    };
    let bits = x.to_bits();
    let hx = (bits >> 32) as u32 as i32;
    let lo = bits as u32;
    let ix = hx & 0x7fffffff;
    if ix >= 0x3ff00000 {
        if ((ix - 0x3ff00000) as u32 | lo) == 0 {
            return if hx > 0 { 0.0 } else { pi + 2.0 * pio2_lo };
        }
        return f64::NAN; // acos(|x| > 1), and of a NaN
    }
    if ix < 0x3fe00000 {
        if ix <= 0x3c600000 {
            return pio2_hi + pio2_lo;
        }
        let r = pq(x * x);
        pio2_hi - (x - (pio2_lo - x * r))
    } else if hx < 0 {
        let z = (1.0 + x) * 0.5;
        let s = z.sqrt();
        let w = pq(z) * s - pio2_lo;
        pi - 2.0 * (s + w)
    } else {
        let z = (1.0 - x) * 0.5;
        let s = z.sqrt();
        let df = f64::from_bits(s.to_bits() & 0xFFFFFFFF_00000000);
        let c = (z - df * df) / (s + df);
        let w = pq(z) * s + c;
        2.0 * (df + w)
    }
}

/// `directionHintString(x, y)`: the compass word for a vector (y north), DFU's eight 45-degree sectors.
pub fn direction_hint(x: f64, y: f64) -> &'static str {
    let magnitude = (x * x + y * y).sqrt();
    let mut angle = (js_acos(x / magnitude) / std::f64::consts::PI) * 180.0;
    if y < 0.0 {
        angle = 180.0 + (180.0 - angle);
    }
    let within = |a: f64, b: f64| angle >= a && angle < b;
    if within(0.0, 22.5) || (angle >= 337.5 && angle <= 360.0) {
        hint::EAST
    } else if within(22.5, 67.5) {
        hint::NORTHEAST
    } else if within(67.5, 112.5) {
        hint::NORTH
    } else if within(112.5, 157.5) {
        hint::NORTHWEST
    } else if within(157.5, 202.5) {
        hint::WEST
    } else if within(202.5, 247.5) {
        hint::SOUTHWEST
    } else if within(247.5, 292.5) {
        hint::SOUTH
    } else if within(292.5, 337.5) {
        hint::SOUTHEAST
    } else {
        hint::RESOLVING_ERROR
    }
}

/// A building the directory lists: its key and its position (world units, x and z read).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ListedBuilding {
    pub building_key: i64,
    pub position: [f64; 3],
}

/// `buildingCompassDirection(ctx, key)`: the compass from the player (or, inside, from the building they are in) to
/// a listed building; "this place" for the building they stand in.
pub fn building_compass_direction(
    list: &[ListedBuilding],
    player_pos: Option<[f64; 3]>,
    is_player_inside: bool,
    current_building_key: i64,
    building_key: i64,
) -> &'static str {
    let zero = ListedBuilding { building_key: 0, position: [0.0; 3] };
    let find = |k: i64| list.iter().find(|b| b.building_key == k).copied().unwrap_or(zero);
    let target = find(building_key);
    let (px, pz) = if !is_player_inside {
        let Some(p) = player_pos else { return hint::RESOLVING_ERROR };
        (p[0], p[2])
    } else {
        let current = find(current_building_key);
        if current.building_key == target.building_key {
            return hint::THIS_PLACE;
        }
        (current.position[0], current.position[2])
    };
    direction_hint(target.position[0] - px, target.position[2] - pz)
}

/// `KNOWLEDGE_MODIFIERS`: 8 question rows by 5 social groups.
pub const KNOWLEDGE_MODIFIERS: [f64; 40] = [
    5.0, 7.0, 0.0, 0.0, 4.0, 1.0, 2.0, -2.0, 3.0, 7.0, -3.0, 0.0, 7.0, 2.0, 4.0, 4.0, 3.0, -2.0, -4.0, -3.0, 0.0, 3.0,
    5.0, 2.0, 0.0, -4.0, -3.0, -6.0, -3.0, 4.0, -7.0, -5.0, 7.0, 0.0, 1.0, -1.0, 1.0, 6.0, 4.0, 2.0,
];
/// `BUILDING_KEY_0`: the key block 0,0 record 0 takes, so it stays distinct from "none".
pub const BUILDING_KEY_0: i64 = 1 << 24;

/// `makeBuildingKey(layoutX, layoutY, recordIndex)`.
pub fn make_building_key(layout_x: i32, layout_y: i32, record_index: i32) -> i64 {
    let key = i64::from(layout_x.wrapping_shl(16)) + i64::from(layout_y.wrapping_shl(8)) + i64::from(record_index);
    if key == 0 {
        BUILDING_KEY_0
    } else {
        key
    }
}

/// `npcKnowsAboutItem(npcSeed, buildingKey, socialGroup, questionIndex)`: the same townsperson always gives the same
/// answer about the same building.
pub fn npc_knows_about_item(npc_seed: u32, building_key: u32, social_group: usize, question_index: usize) -> bool {
    let mut r = DfRandom::default();
    r.srand(i64::from(npc_seed.wrapping_add(building_key)));
    let beat = KNOWLEDGE_MODIFIERS.get(question_index * 5 + social_group).map_or(f64::NAN, |m| m + 10.0);
    r.random_range_inclusive(1.0, 20.0) <= beat
}

/// The tone tables (TalkManager): by question, and by social group for the polite and blunt tones.
pub const QUESTION_TYPE_REACTION_MODS: [f64; 8] = [5.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0];
pub const ETIQUETTE_REACTION_MODS: [f64; 5] = [-10.0, 5.0, 10.0, 15.0, -15.0];
pub const STREETWISE_REACTION_MODS: [f64; 5] = [10.0, 5.0, -10.0, -15.0, 15.0];

/// A social group, the Merchants' fold applied (group 5 and above reads as a Merchant's).
fn fold(group: i64) -> i64 {
    if group >= 5 {
        1
    } else {
        group
    }
}

fn row(table: &[f64], i: i64) -> f64 {
    usize::try_from(i).ok().and_then(|i| table.get(i)).copied().unwrap_or(f64::NAN)
}

/// `toneTaste(toneIndex, socialGroup)`: 1 a tone the group takes kindly, -1 one it takes ill, 0 Normal (0 Polite,
/// 1 Normal, 2 Blunt).
pub fn tone_taste(tone_index: i64, social_group: i64) -> i32 {
    let group = fold(social_group);
    let m = match tone_index {
        0 => row(&ETIQUETTE_REACTION_MODS, group),
        2 => row(&STREETWISE_REACTION_MODS, group),
        _ => 0.0,
    };
    if m > 0.0 {
        1
    } else if m < 0.0 {
        -1
    } else {
        0
    }
}

/// One question's reaction inputs (`reactionTier012`'s arguments).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReactionAsk {
    pub personality: f64,
    pub npc_seed: u32,
    pub social_group: i64,
    pub question_index: i64,
    /// 0 Polite (Etiquette), 1 Normal, 2 Blunt (Streetwise).
    pub tone_index: usize,
    pub skill_value: f64,
}

/// `reactionTier012`: the reaction band (0, 1, 2), and the skill to tally (Etiquette or Streetwise) the first time
/// the tone is used this session. `session` is the talk session's cache of each tone's reaction (0: none yet); `roll`
/// is the engine's uniform roll in [0, 1) for the tone's skill check.
pub fn reaction_tier_012(a: ReactionAsk, session: Option<&mut [f64; 3]>, roll: f64) -> (u8, Option<&'static str>) {
    let sg = fold(a.social_group);
    let mut tone = 0.0;
    let mut tally = None;
    let unseen = |i: usize| session.as_ref().is_none_or(|s| s[i] == 0.0);
    if a.tone_index == 0 {
        tone += row(&ETIQUETTE_REACTION_MODS, sg);
        if unseen(0) {
            tally = Some("Etiquette");
        }
    } else if a.tone_index == 2 {
        tone += row(&STREETWISE_REACTION_MODS, sg);
        if unseen(2) {
            tally = Some("Streetwise");
        }
    }
    if a.tone_index != 1 {
        tone += if (roll * 100.0).floor() >= a.skill_value { -10.0 } else { 5.0 };
    }
    let mut reaction = (a.personality / 5.0).trunc() + row(&QUESTION_TYPE_REACTION_MODS, a.question_index) + tone;
    let mut r = DfRandom::default();
    r.srand(i64::from(a.npc_seed));
    let beat = r.random_range_inclusive(0.0, 20.0);
    if let Some(s) = session {
        match s.get_mut(a.tone_index) {
            Some(cached) if *cached != 0.0 => reaction = *cached,
            Some(cached) => *cached = reaction,
            // the JS reads an absent cache slot as undefined: no number, the top band
            None => reaction = f64::NAN,
        }
    }
    let tier = if reaction.is_nan() {
        2
    } else if reaction < beat {
        0
    } else if reaction < beat + 20.0 {
        1
    } else {
        2
    };
    (tier, tally)
}

/// `reactionTier(personality, npcSeed)`: the Normal tone's band.
pub fn reaction_tier(personality: f64, npc_seed: u32) -> u8 {
    let ask =
        ReactionAsk { personality, npc_seed, social_group: 0, question_index: 0, tone_index: 1, skill_value: 0.0 };
    reaction_tier_012(ask, None, 0.0).0
}

/// `ANSWERS_TO_DIRECTIONS`: 15 doesn't-know then 15 knows records, 3 tiers by 5 social groups.
pub const ANSWERS_TO_DIRECTIONS: [i64; 30] = [
    7251, 7266, 7281, 7250, 7265, 7280, 7252, 7267, 7282, 7253, 7268, 7283, 7304, 7269, 7284, 7256, 7271, 7286, 7255,
    7270, 7285, 7257, 7272, 7287, 7258, 7273, 7288, 7259, 7274, 7289,
];
/// `ANSWERS_TO_NON_DIRECTIONS`: the Tell-me-about table.
pub const ANSWERS_TO_NON_DIRECTIONS: [i64; 30] = [
    7251, 7266, 7281, 7250, 7265, 7280, 7252, 7267, 7282, 7253, 7268, 7283, 7304, 7269, 7284, 7261, 7276, 7291, 7260,
    7275, 7290, 7262, 7277, 7292, 7263, 7278, 7293, 7264, 7279, 7294,
];

/// A "where is" answer: the TEXT.RSC record, the compass word for `%di`, the band, and whether they knew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WhereIs {
    pub text_id: Option<i64>,
    pub direction: &'static str,
    pub tier: u8,
    pub knows: bool,
}

/// `whereIsAnswer(playerPos, building, personality, npcSeed, socialGroup, opts)`: a mobile townsperson's answer.
/// `tier` is the host's toned band, else the Normal tone's.
#[allow(clippy::too_many_arguments)]
pub fn where_is_answer(
    player_pos: [f64; 3],
    building_key: u32,
    building_pos: [f64; 3],
    personality: f64,
    npc_seed: u32,
    social_group: usize,
    tier: Option<u8>,
) -> WhereIs {
    let tier = tier.unwrap_or_else(|| reaction_tier(personality, npc_seed));
    let knows = npc_knows_about_item(npc_seed, building_key, social_group, 0);
    let text_id = ANSWERS_TO_DIRECTIONS.get(if knows { 15 } else { 0 } + 3 * social_group + tier as usize).copied();
    let direction = direction_hint(building_pos[0] - player_pos[0], building_pos[2] - player_pos[2]);
    WhereIs { text_id, direction, tier, knows }
}

/// `%hnt`: the chance a hint reveals the building on the map, and the two records.
pub const CHANCE_TO_REVEAL_LOCATION_ON_MAP: f64 = 0.35;
pub const DIRECTION_TEXT_ID: i64 = 7333;
pub const MAP_REVEAL_TEXT_ID: i64 = 7332;

/// `buildingHint(roll, isInside)`: `(reveal, text id)`; never a reveal inside. `roll` is uniform in [0, 1).
pub fn building_hint(roll: f64, is_inside: bool) -> (bool, i64) {
    if roll > CHANCE_TO_REVEAL_LOCATION_ON_MAP || is_inside {
        (false, DIRECTION_TEXT_ID)
    } else {
        (true, MAP_REVEAL_TEXT_ID)
    }
}

/// `TOPIC_CATEGORIES`: the "where is" building groups, in DFU's enum order, `(building type, English caption)`.
pub const TOPIC_CATEGORIES: [(i64, &str); 13] = [
    (0, "Alchemists"),
    (2, "Armorers"),
    (3, "Banks"),
    (5, "Bookstores"),
    (6, "Clothing stores"),
    (8, "Gem stores"),
    (9, "General stores"),
    (10, "Libraries"),
    (11, "Guilds"),
    (12, "Pawn shops"),
    (13, "Weapon smiths"),
    (14, "Local temples"),
    (15, "Taverns"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odd_input_does_not_panic() {
        let ask = ReactionAsk {
            personality: 50.0,
            npc_seed: 1,
            social_group: 9,
            question_index: 99,
            tone_index: 3,
            skill_value: 0.0,
        };
        assert_eq!(reaction_tier_012(ask, Some(&mut [0.0; 3]), 0.5).0, 2);
        let g = crate::guild_rank::GUILDS[0];
        assert_eq!(crate::guild_rank::num_high_low_skills(&g, 10, |_| 100.0), (0, 0));
    }
}
