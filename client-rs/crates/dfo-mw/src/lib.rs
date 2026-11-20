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
pub mod climb_rig;
pub mod cloakfit;
pub mod dds;
pub mod esm;
pub mod facematch;
pub mod fp_records;
pub mod fp_rig;
pub mod fp_tables;
pub mod gpuskin;
pub mod horse_model;
pub mod itemmap;
pub mod jsmath;
pub mod keys;
pub mod mesh;
pub mod mirror_rig;
pub mod nif;
pub mod npc;
pub mod own_assets;
pub mod partclock;
pub mod particles;
pub mod place;
pub mod skin;
pub mod skintransfer;
pub mod spellfx;
pub mod texture;
pub mod vfx;
