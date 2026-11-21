//! The first-person weapon view: what the held weapon looks like and how it moves, frame for frame as the JS.
//!
//! - [`machine`]: the swing machine's clock (src/characters/weaponStates.js): states, frames, ticks, the bow's draw
//!   and hold, cooldowns, and each blow's schedule.
//! - [`kind`]: the animation set an item swings and its metal dye (src/combat/fpsWeapon.js).
//! - [`view`]: the machine's frame as a screen sprite, through dfo-render's `fp_weapon` placement.
//! - [`widget`]: Weapon Widget's sheathe offset, bob, inertia and rect (src/combat/weapon/weaponWidgetMotion.js).
//! - [`technique_fx`]: a weapon technique's camera springs, hands' dip and moment cues (src/combat/technique/techniqueFx.js).
//! - [`gun_flash`]: the guns' flash core, muzzle point and flame mask (src/combat/gun/gunFlash.js).
//! - [`riding`]: the riding sprite's rect, trot and sound (src/systems/riding.js).
//! - [`arm`]: the Morrowind arm's pace and pose tables (src/combat/fpArm.js); its meshes and clips are dfo-mw's.
//! - [`eotb`]: Eye Of The Beholder's sprite body, its camera and what it carries (src/player/eyeOfTheBeholder/).
//! - [`mw_view`], [`mw_camera`]: the Morrowind body's view lanes and its third-person camera (src/player/).
//! - [`sheathing`]: where a sheathed weapon hangs and its scabbard parts (src/systems/weaponSheathing.js).
//! - [`climb_hands`]: the classic lane's fists on the wall and the reaching arm (src/combat/climbHands.js).
//! - [`pistol_stance`]: the pistol's stances on the Morrowind skeleton (src/combat/gun/pistolStance.js).
//! - [`spell_hand_arm`]: the Morrowind arm's spell hand (src/combat/twoHands/spellHandArm.js).
//! - [`widget_assets`]: Weapon Widget's and Shield Widget's picture names, files and sizes (src/combat/weapon/weaponWidgetAssets.js,
//!   src/combat/shieldWidgetAssets.js).
//!
//! The client only draws: the hit frame is a cue for the picture and its sound, and hits and damage are the
//! server's rules.

// `!(x > 0.0)` is the JS's own test: it is true for NaN, which the ported clocks rely on.
#![allow(clippy::neg_cmp_op_on_partial_ord)]
pub mod arm;
pub mod climb_hands;
pub mod eotb;
pub mod gun;
pub mod gun_art;
pub mod gun_flash;
pub mod kind;
pub mod machine;
pub mod mw_camera;
pub mod mw_view;
pub mod pistol_stance;
pub mod riding;
pub mod sheathing;
pub mod shield_widget;
pub mod spell_hand_arm;
pub mod technique_fx;
pub mod two_hands;
pub mod view;
pub mod widget;
pub mod widget_assets;
