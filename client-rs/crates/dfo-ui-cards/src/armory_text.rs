//! The Aura Armory's words (src/ui/armoryText.js): each piece's and line's name, each slot's, and how a piece looks.

pub fn armory_slot_name(slot: &str) -> &str {
    match slot {
        "head" => "Head",
        "torso" => "Torso",
        "arms" => "Arms",
        "legs" => "Legs",
        "weapon" => "Weapon",
        s => s,
    }
}

pub fn armory_line_name(line: &str) -> &str {
    match line {
        "dagonfire" => "Dagonfire",
        "eternal" => "Eternal",
        "guild" => "Guild",
        "crystal" => "Crystal",
        l => l,
    }
}

/// `armoryPieceName`: a piece's or a set's name; an unknown key is itself.
pub fn armory_piece_name(key: &str) -> &str {
    match key {
        "burningcrown" => "Crown of the Burning Door",
        "emberheart" => "Ember Heart",
        "ashbound" => "Ashbound Bracers",
        "cinderstride" => "Cinderstride",
        "breachbrand" => "Brand of the Breach",
        "eternalhalo" => "Eternal Halo",
        "eternalsigil" => "Eternal Sigil",
        "eternalarmlets" => "Eternal Armlets",
        "eternalgreaves" => "Eternal Greaves",
        "eternaledge" => "Eternal Edge",
        "insigniaarmlet" => "Insignia Armlet",
        "crystalspurs" => "Crystal Spurs",
        "eternalset" => "The Eternal Set",
        k => k,
    }
}

/// `ARMORY_LOOK` and `ARMORY_SET_LOOK`.
pub fn armory_look(key: &str) -> Option<&'static str> {
    Some(match key {
        "burningcrown" => {
            "A circlet of molten iron, with horns of flame and a door of white fire at the brow. Embers lift off the points."
        }
        "emberheart" => {
            "A cracked coal burns in the chest and beats like a heart. Fire runs out along its veins with every beat."
        }
        "ashbound" => "A chain of glowing iron winds round the arms, from the shoulders to the wrists. Ash falls from it.",
        "cinderstride" => {
            "Low flames lick up the shins from a ring of coal at each ankle. Each step leaves an ember on the ground that burns out."
        }
        "breachbrand" => "Fire runs along the weapon from the grip to the point, and drips from the tip.",
        "eternalhalo" => {
            "A band of blue-violet fire turns over the head, runes round it and the Origin's spark at its front."
        }
        "eternalsigil" => {
            "The Origin's dragon of light circles the spark on the chest, biting its own tail. A slow light runs round it."
        }
        "eternalarmlets" => {
            "Engraved bands of blue-violet fire circle the upper arms and the wrists. Flames lick up off them."
        }
        "eternalgreaves" => {
            "Blue-violet fire wraps the legs from the knee to the foot, under a lattice of light. Sparks rise as you walk."
        }
        "eternaledge" => "A blade of blue-violet light runs along the weapon's edge. Sparks trail from it when you swing.",
        "insigniaarmlet" => {
            "A gilt band round the left upper arm, enamelled in your guild's colors, with its arms on a shield of beaten gold."
        }
        "crystalspurs" => {
            "Small spurs of crystal along both arms, each a different size. Their colors shift slowly from amethyst to aqua to rose."
        }
        "eternalset" => "All five Eternal pieces at once: the Halo, the Sigil, the Armlets, the Greaves and the Edge.",
        _ => return None,
    })
}

/// `armoryPieceOf(key).slot`: the catalogue's slot of each piece.
pub fn armory_piece_slot(key: &str) -> Option<&'static str> {
    Some(match key {
        "burningcrown" | "eternalhalo" => "head",
        "emberheart" | "eternalsigil" => "torso",
        "ashbound" | "eternalarmlets" | "insigniaarmlet" | "crystalspurs" => "arms",
        "cinderstride" | "eternalgreaves" => "legs",
        "breachbrand" | "eternaledge" => "weapon",
        _ => return None,
    })
}

/// `armoryPieceSlotName`: empty for a key that is no piece.
pub fn armory_piece_slot_name(key: &str) -> &'static str {
    armory_piece_slot(key).map_or("", |s| match s {
        "head" => "Head",
        "torso" => "Torso",
        "arms" => "Arms",
        "legs" => "Legs",
        _ => "Weapon",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(armory_piece_name("eternalset"), "The Eternal Set");
        assert_eq!(armory_piece_name("nope"), "nope");
        assert_eq!(armory_piece_slot_name("crystalspurs"), "Arms");
        assert_eq!(armory_piece_slot_name("eternalset"), "");
        assert!(armory_look("eternalset").is_some());
    }
}
