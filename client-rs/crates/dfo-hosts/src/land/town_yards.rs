//! Port of src/world/merchantYards/townYards.js: a town's ways and its own yards for its ground - its fabric's plan
//! ([`super::town_fabric_stand`], none where it wears none) and, where its capital names them, its own yards' sites
//! on its grid (src/world/imperialYards.js `imperialSliceYards`, not ported yet: the host hands them in).

use super::town_fabric_stand::Fabric;
use std::rc::Rc;

/// `townYardsOf(dfLocation)`'s answer.
pub struct TownYards<S> {
    pub plan: Option<Rc<Fabric>>,
    pub fixed: Option<Vec<S>>,
}

/// `townYardsOf(dfLocation)`: `fabric` the town's kept fabric, `family_yards` its capital family's slice yards where
/// its capital has a family (else none: the law places them).
pub fn town_yards_of<S>(fabric: Option<&Rc<Fabric>>, family_yards: Option<Vec<S>>) -> TownYards<S> {
    TownYards { plan: fabric.cloned(), fixed: family_yards }
}
