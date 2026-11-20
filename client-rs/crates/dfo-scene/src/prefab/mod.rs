//! The prefab runtime the Come Sail Away boats are drawn through: the instantiated Unity node tree
//! (`src/world/prefabNode.js`, [`node`]), the static batch builder (`src/render/staticBatch.js`, [`batch`]), the
//! skinned bake (`src/world/skinnedBake.js`, [`bake`]) and the meshes' frustum cull (`src/render/bounds.js`, [`cull`]).
//!
//! Not here: `src/world/unityParticles.js` (the particle systems a boat's flag and wake run; their simulation and
//! drawing are `src/render/comeSailAwayRender.js`'s, not ported).

pub mod bake;
pub mod batch;
pub mod cull;
pub mod node;

pub use node::{NodeId, PrefabTree};
