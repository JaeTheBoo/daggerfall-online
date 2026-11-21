//! The mobile sprite pick, ported from src/characters/mobile (src/characters/mobile/mobileUnit.js, src/characters/mobile/mobilePerson.js) and the size and foot
//! laws the scenes apply (src/world/rmbFlats.js scaledBillboardSize, src/characters/enemy/enemyAnchor.js spriteOriginY).
//!
//! The server decides where a mobile stands and what it does; this crate turns that state into a frame: a texture key
//! (archive, record, frame), a size, a mirror flag and the quad's base, which dfo-render's billboard pass draws.
//!
//! Left out, because they decide game outcomes or belong to mods: the damage and arrow latches on the -1 frame, the
//! held swings of telegraphed blows, the gender roll, the Seducer's transform trigger, the XML and elite size scales.

pub mod anims;
pub mod basics;
pub mod creature_bodies;
pub mod dragon_shiny;
pub mod engine_rig;
pub mod foe_bodies;
pub mod foe_look;
pub mod folk_bodies;
pub mod melee;
pub mod motion;
pub mod mount_paint;
pub mod npc_bodies;
pub mod nude_flats;
pub mod people_bodies;
pub mod person;
pub mod piece_loft;
pub mod poses;
pub mod resident_walker;
pub mod rig;
pub mod roster_bodies;
pub mod size;
pub mod traveller_sprites;
pub mod unit;
pub mod werewolf_skin;

pub use basics::{basics, Basics, Behaviour};
pub use person::{person_archive, PersonSprite, GUARD_TEXTURE};
pub use size::{RecordSizes, SpriteFrame};
pub use unit::{mobile_orientation, Intent, MobileUnit, Pick, State};
