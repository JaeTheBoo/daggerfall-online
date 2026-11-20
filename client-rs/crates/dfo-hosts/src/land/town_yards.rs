//! Port of src/world/merchantYards/townYards.js: a town's ways and its own yards for its ground - its fabric's plan
//! ([`super::town_fabric_stand`], none where it wears none) and, where its capital names them, its own yards' sites
//! on its grid (dfo-scene `makers::imperial_yards`, the Imperial City's slice's share).

use super::town_fabric_stand::Fabric;
use dfo_scene::makers::imperial_yards::{imperial_slice_yards, ImperialYard};
use std::rc::Rc;

/// src/world/tamrielCapitals.js CAPITALS: the one capital whose blocks are a family (`family: true`), the Imperial
/// City at index 0.
pub const FAMILY_CAPITAL: u32 = 0;

/// `townYardsOf(dfLocation)`'s answer.
pub struct TownYards {
    pub plan: Option<Rc<Fabric>>,
    pub fixed: Option<Vec<ImperialYard>>,
}

/// `townYardsOf(dfLocation)`: `fabric` the town's kept fabric, `capital` its `dfLocation.capital` as (`k`, `s`) - its
/// CAPITALS index and its slice. A family capital's slice gets its own yards (often none); else none (the law places
/// them).
pub fn town_yards_of(fabric: Option<&Rc<Fabric>>, capital: Option<(u32, i32)>) -> TownYards {
    TownYards {
        plan: fabric.cloned(),
        fixed: capital.filter(|&(k, _)| k == FAMILY_CAPITAL).map(|(_, s)| imperial_slice_yards(s)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_family_capital_names_its_yards() {
        assert!(town_yards_of(None, None).fixed.is_none());
        assert!(town_yards_of(None, Some((1, 5))).fixed.is_none());
        let all: usize = (0..625).map(|s| town_yards_of(None, Some((0, s))).fixed.unwrap().len()).sum();
        // node: imperialYardSites().length
        assert_eq!(all, 18);
        assert!(town_yards_of(None, Some((0, 9999))).fixed.unwrap().is_empty());
    }
}
