//! The music service, ported from `src/systems/music.js`: one archive, one player, and the switch law: a new song
//! fades the sounding one out over MUSIC_FADE_OUT_S, then rises over MUSIC_FADE_IN_S; the latest request during a
//! fade is the one that plays, and the song fading out, asked for again, turns round where its fade stands.
//!
//! Not ported: music packs (replacement tracks), a MIDI device as the voice, songs made in code, and the wait for a
//! first gesture (a desktop client has a running device from the start).

use std::collections::HashMap;
use std::sync::Arc;

use dfo_assets::hmi::{HmiFile, MidiBsaFile};

use crate::synth::SongPlayer;

pub const MUSIC_FADE_OUT_S: f64 = 1.5;
pub const MUSIC_FADE_IN_S: f64 = 1.0;

/// A switch under way: the song fading out, the one to start when it is done (none for a fade to silence), and when.
#[derive(Debug, Clone, PartialEq)]
struct Switch {
    from: Option<String>,
    to: Option<String>,
    at: f64,
}

pub struct MusicService {
    pub player: SongPlayer,
    archive: Option<Vec<u8>>,
    songs: HashMap<String, Arc<HmiFile>>,
    current: Option<String>,
    switch: Option<Switch>,
}

impl MusicService {
    /// `archive` is MIDI.BSA's bytes; without it there is no music, and every request answers false.
    pub fn new(sample_rate: f64, archive: Option<Vec<u8>>) -> Self {
        Self {
            player: SongPlayer::new(sample_rate),
            archive,
            songs: HashMap::new(),
            current: None,
            switch: None,
        }
    }

    /// The song claimed now (during a switch, the one coming).
    pub fn current(&self) -> Option<&str> {
        self.current.as_deref()
    }

    /// Is a song sounding? It stays true through a fade, so a director never reads a fade as a song that ended.
    pub fn playing(&self) -> bool {
        self.player.playing()
    }

    /// Play a song by its MIDI.BSA name. False when nothing sounds and the song cannot start (no archive, no such
    /// decodable song). While a song sounds the request is taken: a bad name then fades to silence, as in the JS.
    pub fn play_song(&mut self, name: &str) -> bool {
        if let Some(sw) = &mut self.switch {
            if sw.from.as_deref() == Some(name) {
                self.switch = None;
                self.current = Some(name.to_string());
                self.fade_sounding(1.0, MUSIC_FADE_IN_S);
            } else {
                sw.to = Some(name.to_string());
                self.current = Some(name.to_string());
            }
            return true;
        }
        if self.current.as_deref() == Some(name) && self.playing() {
            return true;
        }
        if self.playing() && self.current.is_some() {
            self.begin_switch(name.to_string(), MUSIC_FADE_OUT_S);
            return true;
        }
        self.start(name)
    }

    /// An ending, where `stop` is a cut: the song sounding fades out over `seconds`, then stops.
    pub fn fade_out(&mut self, seconds: f64) {
        if let Some(sw) = &mut self.switch {
            sw.to = None;
            self.current = None;
            return;
        }
        if !self.playing() || self.current.is_none() {
            self.stop();
            return;
        }
        let from = self.current.take();
        self.switch = Some(Switch {
            from,
            to: None,
            at: self.player.now() + seconds,
        });
        self.fade_sounding(0.0, seconds);
    }

    /// Silence at once; a stop mid-fade starts nothing after it.
    pub fn stop(&mut self) {
        self.current = None;
        self.player.stop();
        self.switch = None;
    }

    /// Run the switch's clock and render the music into `out` (interleaved stereo, mixed in).
    pub fn render(&mut self, out: &mut [f32]) {
        if self
            .switch
            .as_ref()
            .is_some_and(|sw| self.player.now() >= sw.at)
        {
            let sw = self.switch.take().unwrap();
            self.player.stop();
            if let Some(to) = sw.to {
                if !self.start(&to) && self.current.as_deref() == Some(&to) {
                    self.current = None;
                }
            }
        }
        self.player.render(out);
    }

    fn begin_switch(&mut self, name: String, seconds: f64) {
        let from = self.current.replace(name.clone());
        self.switch = Some(Switch {
            from,
            to: Some(name),
            at: self.player.now() + seconds,
        });
        self.fade_sounding(0.0, seconds);
    }

    fn fade_sounding(&mut self, level: f64, seconds: f64) {
        if self.player.playing() {
            self.player.fade_to(level, seconds);
        }
    }

    /// `_playBuiltIn`: the song from MIDI.BSA, rising from nothing under its fader.
    fn start(&mut self, name: &str) -> bool {
        let Some(song) = self.song(name) else {
            return false;
        };
        self.current = Some(name.to_string());
        let fresh = !self.player.song().is_some_and(|s| Arc::ptr_eq(s, &song));
        if fresh {
            self.player.fade_to(0.0, 0.0);
        }
        let ok = self.player.play(song);
        if ok && fresh {
            self.player.fade_to(1.0, MUSIC_FADE_IN_S);
        }
        ok
    }

    /// A decoded song, kept after its first decode. A song that will not decode is no song, not a fault.
    fn song(&mut self, name: &str) -> Option<Arc<HmiFile>> {
        if let Some(s) = self.songs.get(name) {
            return Some(Arc::clone(s));
        }
        let bsa = MidiBsaFile::new(self.archive.as_deref()?).ok()?;
        let song = Arc::new(bsa.song(bsa.song_index(name)?).ok()??);
        self.songs.insert(name.to_string(), Arc::clone(&song));
        Some(song)
    }
}
