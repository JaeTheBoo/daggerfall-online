//! The scene hosts' display duties, ported from src/scenes (see HOSTS.md for every file there and where it lives
//! now). Each function takes plain state (a dfo-intent [`WorldView`](dfo_intent::WorldView) and what the view does
//! not carry yet) and returns data for dfo-render (lights, fog, flats, anchors) and dfo-audio (the ambience preset).
//! Nothing here decides an outcome: the weather word, a corpse, a find's worth and a seat's holder are the server's.
//!
//! - [`clock`]: the street's light by the clock (src/world/worldClock.js).
//! - [`weather`]: fog, sun scale, fall and ambience by the weather word (src/world/weather.js).
//! - [`street`]: the exterior and world hosts' per-frame light and sky pick.
//! - [`marks`]: corpses, blood, the magic candle, loot lines, dropped torches.
//! - [`banners`]: where guild-hall and seat banners hang.
//! - [`interior`]: the light of a building's and a dungeon's modes.
//! - [`dungeon`]: the dungeon texture tables of the RandomDungeonTextures setting.
//! - [`doors`]: a door's swing.
//! - [`ambient`]: which creatures stand round the player and their instance layout.
//! - [`ambient_motion`]: the creatures' flight, perching, flocks, runners, butterflies and fireflies.
//! - [`windfall`]: the leaves' sway and picks.
//! - [`windfall_effects`]: Windfall's wind sounds and leaf and snow flows (src/systems/windfallEffects.js).
//! - [`windfall_particles`]: the three particle systems those flows run (src/render/windfallParticles.js).
//! - [`ambience_view`]: Better Ambience's camera shake and dungeon fog (src/systems/betterAmbience.js).
//! - [`snowfall`]: when snow falls and lies, and the box it builds over.
//! - [`npc_marks`]: the marks over people who offer a service or a quest.
//! - [`cart`]: the horse's flat and the wheels' roll.
//! - [`auras`]: the cosmetic auras' and armory pieces' picks.

pub mod ambience_view;
pub mod ambient;
pub mod ambient_motion;
pub mod auras;
pub mod banners;
pub mod cart;
pub mod clock;
pub mod decor_base;
pub mod delve;
pub mod doors;
pub mod dungeon;
pub mod elite;
pub mod events;
pub mod foes;
pub mod frame_clock;
pub mod gate;
pub mod gather_blow;
pub mod halls;
pub mod heat_haze;
pub mod hit_flash;
pub mod interior;
pub mod ketch;
pub mod land;
pub mod lightning;
pub mod living_indoors;
pub mod marks;
pub mod mount_fx;
pub mod naval_fx;
pub mod npc_marks;
pub mod render_scale;
pub mod sd;
pub mod sea;
pub mod seasons;
pub mod snowfall;
pub mod stand_flats;
pub mod street;
pub mod vein_crack;
pub mod weather;
pub mod wind_drive;
pub mod windfall;
pub mod windfall_effects;
pub mod windfall_model;
pub mod windfall_particles;
pub mod wires;
