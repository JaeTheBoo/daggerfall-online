//! The jungle's floor (src/scenes/jungleFloorHost.js): a second grass field about the eye wearing the floor's plants
//! (archive 500), made the first time the jungle comes within `JUNGLE_FLOOR.near` of the eye and kept. Where the floor
//! claims a point the meadow's own grass keeps out. The field itself (src/render/labGrass.js) is the grass pass's; this is
//! when it is made, its density and seed, and which points it claims.

/// src/render/jungleFloorArt.js JUNGLE_FLOOR_ARCHIVE.
pub const JUNGLE_FLOOR_ARCHIVE: u32 = 500;
/// Plants a square metre where the floor is whole (src/render/jungleFloorArt.js JUNGLE_FLOOR_PLANTS_M2, from a Node run).
pub const JUNGLE_FLOOR_PLANTS_M2: f64 = 3.185573696145125;
/// The floor field's seed ('JFLR'), never the meadow's.
pub const JUNGLE_FLOOR_SEED: u32 = 0x4a46_4c52;
/// How far outside the jungle's line (m) the eye comes before the floor is made: LAB_GRASS.range (300) +
/// JUNGLE_EDGE.out (60) + 400.
pub const JUNGLE_FLOOR_NEAR: f64 = 760.0;
/// src/render/grassMeadow.js MEADOW_BLADES_PER_TUFT and src/render/labGrass.js LAB_GRASS.densitySpan.
pub const MEADOW_BLADES_PER_TUFT: f64 = 3.0;
pub const LAB_GRASS_DENSITY_SPAN: f64 = 210.0;

/// floorDensity: the floor field's density in the lab's units at grass density share `scale` (1 is Full).
pub fn floor_density(scale: f64) -> f64 {
    JUNGLE_FLOOR_PLANTS_M2 * MEADOW_BLADES_PER_TUFT * (2.0 * LAB_GRASS_DENSITY_SPAN).powi(2) * scale
}

/// Where the floor is in its making.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Floor {
    /// Not asked yet.
    #[default]
    Idle,
    /// Its pictures are being read.
    Loading,
    /// A read or a build failed: never asked again.
    Failed,
    /// Its renderer stands; `paired` once the host's meadow field is paired with a floor field.
    Ready { paired: bool },
}

impl Floor {
    /// Whether the floor stands (its field made).
    pub fn on(self) -> bool {
        self == Floor::Ready { paired: true }
    }

    /// claims: whether the floor claims a point, given the jungle's own claim there (off: never).
    pub fn claims(self, jungle_claims: bool) -> bool {
        self.on() && jungle_claims
    }

    /// update's gate: whether to start making the floor, the eye `depth` m inside the jungle's line (negative outside).
    pub fn should_make(self, depth: f64) -> bool {
        self == Floor::Idle && depth > -JUNGLE_FLOOR_NEAR
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floor_numbers_and_gate() {
        assert!((floor_density(1.0) - 1_685_805.6).abs() < 1e-6);
        assert!((floor_density(0.5) - 842_902.8).abs() < 1e-6);
        assert_eq!(JUNGLE_FLOOR_SEED, 1_246_121_042);
        assert!(Floor::Idle.should_make(-759.0));
        assert!(!Floor::Idle.should_make(-760.0));
        assert!(!Floor::Failed.should_make(10.0));
        assert!(!Floor::Ready { paired: false }.claims(true));
        assert!(Floor::Ready { paired: true }.claims(true));
        assert!(!Floor::Ready { paired: true }.claims(false));
    }
}
