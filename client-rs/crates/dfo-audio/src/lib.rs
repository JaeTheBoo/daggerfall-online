//! Sound and music for the Rust client, ported from `src/systems/audio.js` (sound effects), `src/systems/music.js` (the music
//! service), `src/systems/song/songManager.js` (which song plays) and `src/systems/song/songPlayer.js` with `src/systems/gmSynth.js` (the FM synth that
//! voices MIDI.BSA). The client plays what the game state asks for; nothing here decides game outcomes.
//!
//! Everything renders to plain stereo samples, so the logic is testable without a sound card; the `device` feature
//! feeds the default output device from an [`engine::AudioEngine`].

pub mod beds;
pub mod better_ambience;
pub mod clips;
pub mod crowd;
pub mod cues;
#[cfg(feature = "device")]
pub mod device;
pub mod dynamics;
pub mod ears;
pub mod eg_reverb;
pub mod engine;
pub mod gather;
pub mod head;
pub mod horse;
pub mod immersive;
pub mod impact;
pub mod made;
pub mod midi_out;
pub mod mix;
pub mod music;
pub mod packs;
pub mod reverb;
pub mod scape;
pub mod scores;
pub mod sd_air;
pub mod songs;
pub mod synth;
pub mod theme;
