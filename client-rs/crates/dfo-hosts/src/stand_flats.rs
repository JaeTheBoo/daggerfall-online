//! Port of src/world/standFlats.js: flats that stand for a body - a town horse (its heading, idle seed and coat off
//! its id, the road's strangers' law) or a person's flat (their born picture, their identity).

use dfo_trades::horse::coats::stranger_horse_look;
use dfo_worldrules::horses::{is_standing_horse_flat, standing_horse_seed, standing_horse_yaw};

/// `isStandFlat(archive, record)`: a town horse, or a person's flat.
pub fn is_stand_flat(archive: u32, record: u32) -> bool {
    is_standing_horse_flat(archive, record) || u16::try_from(archive).is_ok_and(dfo_scene::castles::is_npc_flat)
}

/// `standFlatId(place, x, z)`: its host's place and its own, to the centimetre.
pub fn stand_flat_id(place: &str, x: f64, z: f64) -> String {
    let cm = |v: f64| dfo_js::num_str(dfo_js::round(v * 100.0) + 0.0);
    format!("flat:{place}:{},{}", cm(x), cm(z))
}

/// The record a host keeps for a stand flat it batched (`standFlatRecord`).
#[derive(Clone, Debug, PartialEq)]
pub enum StandFlat {
    Horse { at: [f64; 3], batch: usize, yaw: f64, seed: u32, look: f64 },
    Person { at: [f64; 3], batch: usize, id: String, flat: [u32; 2] },
}

/// `standFlatRecord(sf, batch, id)`: `at` its billboard's base in the host's frame.
pub fn stand_flat_record(archive: u32, record: u32, at: [f64; 3], batch: usize, id: &str) -> StandFlat {
    if is_standing_horse_flat(archive, record) {
        return StandFlat::Horse {
            at,
            batch,
            yaw: standing_horse_yaw(id),
            seed: standing_horse_seed(id),
            look: stranger_horse_look(id),
        };
    }
    StandFlat::Person { at, batch, id: id.into(), flat: [archive, record] }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_round_to_the_centimetre() {
        assert_eq!(stand_flat_id("p1", 1.234, -0.001), "flat:p1:123,0");
        assert_eq!(stand_flat_id("p1", -1.235, 2.0), "flat:p1:-124,200");
        assert!(matches!(stand_flat_record(1, 2, [0.0; 3], 0, "x"), StandFlat::Person { .. }));
    }
}
