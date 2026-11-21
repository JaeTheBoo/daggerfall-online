//! ARENA2 file readers, ported from `src/formats` (the JS readers stay the source of truth).
//!
//! Every reader works on immutable byte slices, as the JS ones do; nothing here touches the disk except
//! [`arena2_path`], which tests use to find the game data (never committed to the repo).

pub mod arch3d;
pub mod arch3d_patch;
pub mod atlas_served;
pub mod baseimage;
pub mod bc7;
pub mod bio;
pub mod blocks;
pub mod book;
pub mod bsa;
pub mod bss;
pub mod cfa;
pub mod cifrci;
pub mod class;
pub mod crunch;
pub mod cstr;
pub mod derived_texture;
pub mod dfmod;
pub mod dxt;
pub mod faction;
pub mod flats;
pub mod flc;
pub mod fnt;
pub mod gfx;
pub mod hmi;
pub mod img;
mod le;
pub mod lz4;
pub mod maps;
pub mod pack_ahead;
pub mod paint;
pub mod pak;
pub mod palette;
pub mod resample;
pub mod rumor;
pub mod save_image;
pub mod sky;
pub mod snd;
pub mod spells;
pub mod text_rsc;
pub mod texture;
pub mod unity_bundle;
pub mod vid;
pub mod woods;

/// Where the ARENA2 folder is: `ARENA2_PATH`, else `/home/claude/dfdata/arena2` (what `tools/fetch-data.sh` writes).
/// Returns `None` when neither exists, so data tests can skip instead of fail.
pub fn arena2_path() -> Option<std::path::PathBuf> {
    let p = std::env::var_os("ARENA2_PATH")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| "/home/claude/dfdata/arena2".into());
    p.is_dir().then_some(p)
}

/// A reader's error: the JS readers throw an `Error` with a message; so do these.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatError(pub String);

impl std::fmt::Display for FormatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for FormatError {}

pub type Result<T> = std::result::Result<T, FormatError>;
