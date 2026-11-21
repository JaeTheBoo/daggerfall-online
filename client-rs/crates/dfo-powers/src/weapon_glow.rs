//! The weapon glow (src/systems/weaponGlow.js): the look a weapon in the hand wears and its colours, the one answer
//! the classic sprite's outline and the Morrowind hand's shell both read.
//!
//! The laws, first to answer wins: a staff's `/glow` word on the piece (law 9, [`super::staff::glow`]); Hand Wraps
//! glow by the Aura Armory's weapon piece alone; a Gilded piece the rung's crimson (law 8); the element its blow
//! carries at its strength (laws 1-3); the Aura Armory's weapon piece (law 7); the arcane look for an enchanted piece
//! where the hand asks for it (law 5). The piece's facts come in as a [`GlowPiece`]: its lines are the loot ladder's
//! (dfo-loot `read_lines`, `valid_affix`).

/// The pref the Features row stores.
pub const WEAPON_GLOW_PREF: &str = "weaponGlow";
/// The looks by the code the shaders read (`uGlowLook`): 0 is none.
pub const GLOW_LOOKS: [&str; 8] = ["none", "fire", "frost", "shock", "arcane", "brand", "edge", "gilded"];
/// Law 3: the strength a total reads at (the elemental bands' own edges).
pub const GLOW_LEVEL_EDGES: [f64; 2] = [3.0, 6.0];
/// The elements a blow carries, in the ladder's order (src/systems/loot/lootRarity.js PROC_ELEMENTS).
pub const PROC_ELEMENTS: [&str; 3] = ["fire", "frost", "shock"];
/// Law 7's one strength.
pub const ARMORY_LEVEL: u8 = 2;
/// Law 5's one strength.
pub const ARCANE_LEVEL: u8 = 2;
/// Law 8's one strength.
pub const GILDED_LEVEL: u8 = 2;
/// The Aura Armory's weapon pieces and the look each wears.
pub const ARMORY_GLOW: [(&str, &str); 2] = [("breachbrand", "brand"), ("eternaledge", "edge")];

/// The looks' colours: four stops each, dark to hot, linear 0..1 RGB.
pub const GLOW_RAMPS: [(&str, [[f64; 3]; 4]); 7] = [
    ("fire", [[0.45, 0.06, 0.02], [0.88, 0.27, 0.04], [1.0, 0.62, 0.12], [1.0, 0.93, 0.62]]),
    ("frost", [[0.08, 0.2, 0.52], [0.25, 0.55, 0.92], [0.6, 0.85, 1.0], [0.92, 0.98, 1.0]]),
    ("shock", [[0.22, 0.1, 0.55], [0.48, 0.32, 1.0], [0.75, 0.7, 1.0], [0.97, 0.95, 1.0]]),
    ("arcane", [[0.3, 0.26, 0.78], [0.38, 0.5, 1.0], [0.6, 0.76, 1.0], [0.88, 0.94, 1.0]]),
    ("brand", [[0.3, 0.02, 0.01], [0.75, 0.14, 0.03], [1.0, 0.45, 0.08], [1.0, 0.82, 0.45]]),
    ("edge", [[0.247, 0.388, 1.0], [0.561, 0.357, 1.0], [0.839, 0.722, 1.0], [0.957, 0.933, 1.0]]),
    // The third stop is the Gilded rung's colour, #ff3b4a.
    ("gilded", [[0.45, 0.04, 0.1], [0.72, 0.08, 0.15], [1.0, 59.0 / 255.0, 74.0 / 255.0], [1.0, 0.82, 0.84]]),
];

/// The sprite's search window per look (src/render/weaponGlowGlsl.js GLOW_SPRITE_WINDOW).
pub const GLOW_SPRITE_WINDOW: [(&str, [u32; 3]); 7] = [
    ("fire", [10, 4, 18]),
    ("frost", [6, 6, 6]),
    ("shock", [10, 10, 10]),
    ("arcane", [2, 2, 2]),
    ("brand", [3, 3, 3]),
    ("edge", [3, 3, 3]),
    ("gilded", [3, 3, 3]),
];

/// `glowLevel`: the strength a total reads at.
pub fn glow_level(total: f64) -> u8 {
    if total <= GLOW_LEVEL_EDGES[0] {
        1
    } else if total <= GLOW_LEVEL_EDGES[1] {
        2
    } else {
        3
    }
}

/// The switch: the pref (absent reads on), and no `?weaponglow=off` on the address.
pub fn weapon_glow_on(url_off: bool, pref: Option<bool>) -> bool {
    !url_off && pref != Some(false)
}

/// A look at a level as a drawer takes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlowSpec {
    pub look: &'static str,
    /// The shader's look code.
    pub code: u8,
    pub level: u8,
    /// The ramp's twelve floats.
    pub ramp: [f64; 12],
    /// The sprite's search window.
    pub win: [u32; 3],
}

impl GlowSpec {
    /// `glowWord`: the wire's word, `fire2`, `arcane2`.
    pub fn word(&self) -> String {
        format!("{}{}", self.look, self.level)
    }
}

/// `glowRampFlat`: a look's ramp, twelve floats, or none.
pub fn glow_ramp_flat(look: &str) -> Option<[f64; 12]> {
    GLOW_RAMPS.iter().find(|r| r.0 == look).map(|r| {
        let mut out = [0.0; 12];
        for (i, s) in r.1.iter().enumerate() {
            out[i * 3..i * 3 + 3].copy_from_slice(s);
        }
        out
    })
}

/// `glowSpec`: a look at a level, or none for a pair the table does not hold (arcane, brand, edge and gilded have
/// one level each, the elements 1-3).
pub fn glow_spec(look: &str, level: u8) -> Option<GlowSpec> {
    let code = GLOW_LOOKS.iter().position(|&l| l == look).filter(|&c| c > 0)?;
    let ok = match look {
        "arcane" => level == ARCANE_LEVEL,
        "brand" | "edge" => level == ARMORY_LEVEL,
        "gilded" => level == GILDED_LEVEL,
        _ => (1..=3).contains(&level),
    };
    if !ok {
        return None;
    }
    Some(GlowSpec {
        look: GLOW_LOOKS[code],
        code: code as u8,
        level,
        ramp: glow_ramp_flat(look)?,
        win: GLOW_SPRITE_WINDOW.iter().find(|w| w.0 == look)?.1,
    })
}

/// `glowFromWord`: a spec by the wire's word (the thirteen), or none.
pub fn glow_from_word(word: &str) -> Option<GlowSpec> {
    let split = word.len().checked_sub(1).filter(|&i| word.is_char_boundary(i))?;
    let (look, level) = word.split_at(split);
    let level = level.parse::<u8>().ok()?;
    glow_spec(look, level).filter(|s| s.word() == word)
}

/// `armoryWeaponLook`: the look of the kit's weapon piece (its key, src/net/armoryLaw.js `armoryKitPieces(kit).weapon`).
pub fn armory_weapon_look(weapon_piece: Option<&str>) -> Option<&'static str> {
    let key = weapon_piece?;
    ARMORY_GLOW.iter().find(|g| g.0 == key).map(|g| g.1)
}

/// `fistGlow`: the kit's weapon piece on a bare fist.
pub fn fist_glow(weapon_piece: Option<&str>, on: bool) -> Option<GlowSpec> {
    let look = if on { armory_weapon_look(weapon_piece) } else { None };
    look.and_then(|l| glow_spec(l, ARMORY_LEVEL))
}

/// The facts of a piece in the hand the laws read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GlowPiece<'a> {
    /// The staff's `/glow` word on it (`glowSet`).
    pub glow_set: Option<&'a str>,
    pub hand_wraps: bool,
    /// Its rarity is the Gilded rung.
    pub gilded: bool,
    pub enchanted: bool,
    /// Its lines can be read: it has affixes and its rarity is known (law 4).
    pub lines_known: bool,
    /// Its valid `elemental` lines as (element, value).
    pub elemental: Vec<(&'a str, f64)>,
}

/// Laws 1 and 2: the element a blow carries and its total, or none (law 4: unknown lines, or the ladder off).
pub fn weapon_element(piece: &GlowPiece, ladder: bool) -> Option<(&'static str, f64)> {
    if !ladder || !piece.lines_known {
        return None;
    }
    let mut sums = [0.0f64; 3];
    for &(param, value) in &piece.elemental {
        if let Some(i) = PROC_ELEMENTS.iter().position(|&e| e == param) {
            sums[i] += value;
        }
    }
    let mut best: Option<usize> = None;
    for i in 0..sums.len() {
        if sums[i] > 0.0 && best.is_none_or(|b| sums[i] > sums[b]) {
            best = Some(i);
        }
    }
    best.map(|i| (PROC_ELEMENTS[i], sums[i]))
}

/// `specOf`: the spec a piece wears, or none. `armory` is this player's kit's weapon piece.
fn spec_of(piece: &GlowPiece, arcane: bool, on: bool, ladder: bool, armory: Option<&str>) -> Option<GlowSpec> {
    if !on {
        return None;
    }
    if let Some(set) = piece.glow_set.and_then(glow_from_word) {
        return Some(set);
    }
    if piece.hand_wraps {
        return fist_glow(armory, true);
    }
    if piece.gilded && ladder {
        return glow_spec("gilded", GILDED_LEVEL);
    }
    if let Some((element, total)) = weapon_element(piece, ladder) {
        return glow_spec(element, glow_level(total));
    }
    if let Some(worn) = armory_weapon_look(armory) {
        return glow_spec(worn, ARMORY_LEVEL);
    }
    if arcane && piece.enchanted {
        glow_spec("arcane", ARCANE_LEVEL)
    } else {
        None
    }
}

/// `weaponGlow`: the look a weapon in the hand wears, or none; `arcane` asks for law 5.
pub fn weapon_glow(piece: &GlowPiece, arcane: bool, on: bool, ladder: bool, armory: Option<&str>) -> Option<GlowSpec> {
    spec_of(piece, arcane, on, ladder, armory)
}

/// `spriteGlow`: the classic hand's outline (Hand Wraps take law 5 too: the fists have no enchanted sheet).
pub fn sprite_glow(piece: &GlowPiece, on: bool, ladder: bool, armory: Option<&str>) -> Option<GlowSpec> {
    spec_of(piece, piece.hand_wraps, on, ladder, armory)
}

/// `meshGlow`: the Morrowind hand's shell, the arcane look for an enchanted piece with no element showing.
pub fn mesh_glow(piece: &GlowPiece, on: bool, ladder: bool, armory: Option<&str>) -> Option<GlowSpec> {
    spec_of(piece, true, on, ladder, armory)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_thirteen_words_read_back() {
        let words: Vec<String> = GLOW_LOOKS[1..]
            .iter()
            .flat_map(|l| (1..=3).filter_map(move |v| glow_spec(l, v)).map(|s| s.word()))
            .collect();
        assert_eq!(words.len(), 13);
        for w in &words {
            assert_eq!(glow_from_word(w).unwrap().word(), *w);
        }
        assert!(
            glow_from_word("arcane3").is_none() && glow_from_word("").is_none() && glow_from_word("fire02").is_none()
        );
    }
}
