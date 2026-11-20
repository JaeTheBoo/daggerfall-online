//! The music service, ported from `src/systems/music.js`: one archive, one player, and the switch law: a new song
//! fades the sounding one out over MUSIC_FADE_OUT_S, then rises over MUSIC_FADE_IN_S; the latest request during a
//! fade is the one that plays, and the song fading out, asked for again, turns round where its fade stands.
//!
//! A music pack (`src/systems/musicReplacement.js`) overrides a song by name behind DFU's AssetInjection gate: the
//! service commits to the song at once, the file decodes off the audio thread, and a file that will not load or
//! decode falls back to the MIDI.BSA song. The track loops at the MusicVolume setting alone (no FM trim), under the
//! same fader. It joins the music bus like the FM song, so the limiter takes it; the JS sends it straight to the
//! speakers, past the limiter its every other bus goes through.
//!
//! Not ported: a MIDI device as the voice, songs made in code, and the wait for a first gesture (a desktop client
//! has a running device from the start).

use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;

use dfo_assets::hmi::{HmiFile, MidiBsaFile};

use crate::packs::{decode_audio, index_replacements, replacement_key, Decoded};
use crate::synth::{ramp, Param, SongPlayer};

/// Reads a picked file's bytes by its name (the host's pick: a folder, an archive). Called off the audio thread.
pub type PackLoader = Arc<dyn Fn(&str) -> Option<Vec<u8>> + Send + Sync>;

/// A decoded track's two channels (a mono file twice) and its rate, built on the decode thread so the audio thread
/// never copies a whole song.
type TrackBuffers = ([Arc<[f32]>; 2], f64);

fn track_buffers(d: Decoded) -> TrackBuffers {
    let mut ch = d.channels.into_iter().map(Arc::<[f32]>::from);
    let first = ch.next().expect("decode_audio answers a channel");
    let second = ch.next().unwrap_or_else(|| Arc::clone(&first));
    ([first, second], d.sample_rate)
}

/// A decoded replacement playing: its two channels (a mono file twice), its step per output frame, where it stands.
struct Track {
    channels: [Arc<[f32]>; 2],
    step: f64,
    at: f64,
    fader: Param,
}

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
    /// DFU's Settings.AssetInjection: with it off, no pack plays.
    pub asset_injection: bool,
    /// The pack: song key to (extension, file name), and its loader.
    pack: HashMap<String, (&'static str, String)>,
    loader: Option<PackLoader>,
    /// A replacement decoding (its song and the answer to come), and the one playing at the MusicVolume setting.
    pending: Option<(String, Receiver<Option<TrackBuffers>>)>,
    track: Option<Track>,
    track_master: Param,
}

impl MusicService {
    pub fn new(sample_rate: f64, archive: Option<Vec<u8>>) -> Self {
        Self {
            player: SongPlayer::new(sample_rate),
            archive,
            songs: HashMap::new(),
            current: None,
            switch: None,
            asset_injection: true,
            pack: HashMap::new(),
            loader: None,
            pending: None,
            track: None,
            track_master: Param {
                start: 0.5,
                events: Vec::new(),
            },
        }
    }

    /// The MusicVolume setting and the video mute: the FM song's master (with its trim) and a pack track's (the
    /// setting alone), each over 50 ms.
    pub fn set_volume(&mut self, music_volume: f64, muted: bool) {
        self.player.set_volume(music_volume, muted);
        let v = if muted || music_volume.is_nan() {
            0.0
        } else {
            music_volume.clamp(0.0, 1.0)
        };
        ramp(&mut self.track_master, self.player.now(), v, 0.05);
    }

    /// `setMusicReplacements`: the picked files' names and their loader. Answers how many songs the pick covers.
    pub fn set_music_pack<S: AsRef<str>>(&mut self, file_names: &[S], loader: PackLoader) -> usize {
        self.pack = index_replacements(file_names);
        self.loader = Some(loader);
        self.pack.len()
    }
    /// `clearMusicReplacements`.
    pub fn clear_music_pack(&mut self) {
        self.pack.clear();
        self.loader = None;
    }
    /// `replacementKeys`: every song the pick covers, sorted.
    pub fn replacement_keys(&self) -> Vec<String> {
        let mut k: Vec<String> = self.pack.keys().cloned().collect();
        k.sort();
        k
    }
    /// `hasReplacement`: behind the AssetInjection gate.
    pub fn has_replacement(&self, song: &str) -> bool {
        self.asset_injection
            && self.loader.is_some()
            && self.pack.contains_key(&replacement_key(song))
    }

    /// The song claimed now (during a switch, the one coming).
    pub fn current(&self) -> Option<&str> {
        self.current.as_deref()
    }

    pub fn playing(&self) -> bool {
        self.player.playing() || self.track.is_some() || self.pending.is_some()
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

    pub fn stop(&mut self) {
        self.current = None;
        self.stop_players();
        self.switch = None;
    }

    /// Both players cut: the FM song, and a pack track playing or decoding.
    fn stop_players(&mut self) {
        self.player.stop();
        self.track = None;
        self.pending = None;
    }

    pub fn render(&mut self, out: &mut [f32]) {
        if self
            .switch
            .as_ref()
            .is_some_and(|sw| self.player.now() >= sw.at)
        {
            let sw = self.switch.take().unwrap();
            self.stop_players();
            if let Some(to) = sw.to {
                if !self.start(&to) && self.current.as_deref() == Some(&to) {
                    self.current = None;
                }
            }
        }
        self.take_decoded();
        let t0 = self.player.now();
        self.player.render(out);
        if let Some(tr) = &mut self.track {
            let dt = 1.0 / self.player.sample_rate;
            let len = tr.channels[0].len().min(tr.channels[1].len()) as f64;
            for (k, frame) in out.chunks_exact_mut(2).enumerate() {
                // the JS's AudioBufferSourceNode loops: round to the top
                if tr.at >= len {
                    tr.at %= len;
                }
                let t = t0 + k as f64 * dt;
                let g = (self.track_master.value(t) * tr.fader.value(t)) as f32;
                let i = tr.at as usize;
                let (x, j) = (
                    (tr.at - i as f64) as f32,
                    if i + 1 < len as usize { i + 1 } else { 0 },
                );
                for (o, c) in frame.iter_mut().zip(&tr.channels) {
                    *o += (c[i] * (1.0 - x) + c[j] * x) * g;
                }
                tr.at += tr.step;
            }
        }
    }

    /// `_startReplacement`'s second half: a decode that has come back plays, rising in, if its song is still the one
    /// wanted; a file that would not load or decode gives way to the MIDI.BSA song.
    fn take_decoded(&mut self) {
        let Some((name, rx)) = &self.pending else {
            return;
        };
        let got = match rx.try_recv() {
            Ok(d) => d,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => None,
        };
        let name = name.clone();
        self.pending = None;
        if self.current.as_deref() != Some(name.as_str()) {
            return;
        }
        let Some((channels, rate)) = got.filter(|d| d.1 > 0.0) else {
            self.play_built_in(&name);
            return;
        };
        let now = self.player.now();
        let mut fader = Param {
            start: 0.0,
            events: Vec::new(),
        };
        ramp(&mut fader, now, 1.0, MUSIC_FADE_IN_S);
        self.track = Some(Track {
            channels,
            step: rate / self.player.sample_rate,
            at: 0.0,
            fader,
        });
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
        let now = self.player.now();
        if self.player.playing() {
            self.player.fade_to(level, seconds);
        }
        if let Some(tr) = &mut self.track {
            ramp(&mut tr.fader, now, level, seconds);
        }
    }

    /// `_start`: the pack's track when it has one for `name` (committed now, sounding once decoded), else the song.
    fn start(&mut self, name: &str) -> bool {
        if !self.has_replacement(name) {
            return self.play_built_in(name);
        }
        self.current = Some(name.to_string());
        self.player.stop();
        self.track = None;
        let (loader, file) = (
            Arc::clone(self.loader.as_ref().unwrap()),
            self.pack[&replacement_key(name)].clone(),
        );
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let _ = tx.send(
                loader(&file.1)
                    .filter(|b| !b.is_empty())
                    .and_then(|b| decode_audio(b, Some(file.0)))
                    .map(track_buffers),
            );
        });
        self.pending = Some((name.to_string(), rx));
        true
    }

    /// `_playBuiltIn`: the song from MIDI.BSA, rising from nothing under its fader.
    fn play_built_in(&mut self, name: &str) -> bool {
        let Some(song) = self.song(name) else {
            return false;
        };
        self.track = None;
        self.pending = None;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packs::tests::wav;

    const RATE: f64 = 8000.0;

    fn service(bytes: Vec<u8>) -> MusicService {
        let mut m = MusicService::new(RATE, None);
        m.set_volume(1.0, false);
        let loader: PackLoader =
            Arc::new(move |name: &str| (name == "Music/song_gday___d.wav").then(|| bytes.clone()));
        assert_eq!(
            m.set_music_pack(&["Music/song_gday___d.wav", "cover.png"], loader),
            1
        );
        m
    }

    /// Render until the decode lands (or a few seconds pass); answer the last block's peak.
    fn settle(m: &mut MusicService) -> f32 {
        let mut out = vec![0f32; 1600];
        for _ in 0..400 {
            out.fill(0.0);
            m.render(&mut out);
            if m.track.is_some() || m.pending.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        for _ in 0..10 {
            out.fill(0.0);
            m.render(&mut out);
        }
        out.iter().fold(0f32, |a, s| a.max(s.abs()))
    }

    #[test]
    fn a_pack_track_plays_over_the_missing_song() {
        let mut m = service(wav(&[vec![0.5; 4000]], 4000));
        assert_eq!(m.replacement_keys(), vec!["GDAY___D".to_string()]);
        assert!(m.has_replacement("gday___d.hmi"));
        assert!(
            m.play_song("GDAY___D.HMI"),
            "no MIDI.BSA, but the pack has it"
        );
        assert!(m.playing());
        let peak = settle(&mut m);
        assert!((peak - 0.5).abs() < 0.01, "{peak}");
        assert_eq!(m.current(), Some("GDAY___D.HMI"));
        m.stop();
        assert!(!m.playing());
    }

    #[test]
    fn the_gate_and_a_bad_file_fall_back_to_the_song() {
        let mut m = service(wav(&[vec![0.5; 4000]], 4000));
        m.asset_injection = false;
        assert!(
            !m.play_song("GDAY___D.HMI"),
            "gate off: MIDI.BSA only, and there is none"
        );
        let mut m = service(b"garbage".to_vec());
        assert!(m.play_song("GDAY___D.HMI"));
        assert_eq!(settle(&mut m), 0.0);
        assert!(!m.playing(), "the fallback has no archive to play");
    }
}
