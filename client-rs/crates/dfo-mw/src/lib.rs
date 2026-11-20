//! Morrowind-format assets for drawing, ported from src/formats/morrowind: the BSA archive, ESM records, NIF meshes
//! (scene graph, skins, keyframes, particles), DDS textures, and the character assembly built on them. Data only:
//! nothing here decides a game outcome. The player supplies the Morrowind files; none ship with the game.
//!
//! Conformance: `conformance/assets/mw.mjs` runs the JS readers on the repo's generated fixtures
//! (test/fixtures/mw/) and on any Morrowind data in `MW_DATA_PATH`; `tests/conformance.rs` matches the hashes.
pub mod affine;
pub mod anim;
pub mod bsa;
pub mod canon;
pub mod character;
pub mod dds;
pub mod esm;
pub mod jsmath;
pub mod keys;
pub mod mesh;
pub mod nif;
pub mod npc;
pub mod place;
pub mod skin;
pub mod skintransfer;
