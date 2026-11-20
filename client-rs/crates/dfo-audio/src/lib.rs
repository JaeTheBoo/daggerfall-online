//! Sound and music for the Rust client, ported from `src/systems/audio.js` (sound effects), `music.js` (the music
//! service), `song/songManager.js` (which song plays) and `song/songPlayer.js` with `gmSynth.js` (the FM synth that
//! voices MIDI.BSA). The client plays what the game state asks for; nothing here decides game outcomes.
//!
//! Everything renders to plain stereo samples, so the logic is testable without a sound card; the `device` feature
//! feeds the default output device from an [`engine::AudioEngine`].

#[cfg(feature = "device")]
pub mod device;
pub mod dynamics;
pub mod engine;
pub mod head;
pub mod mix;
pub mod music;
pub mod packs;
pub mod reverb;
pub mod songs;
pub mod synth;
