//! What a player attaches over the classic sounds: loose WAVs over two DAGGER.SND clips
//! (`src/systems/soundReplacer.js`, DFU's StreamingAssets/Sound) with the two switches that silence them, and music
//! packs over MIDI.BSA's songs (`src/systems/musicReplacement.js`, DFU's SoundReplacement.TryImportSong). Nothing is
//! bundled; the host hands over the files the player picked. Files decode as the browser's `decodeAudioData` would
//! take them (ogg/vorbis, mp3, m4a/aac, flac, wav).

use std::collections::HashMap;
use std::io::Cursor;

use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

/// `SOUND_REPLACEMENTS`: a classic sound index and the loose file's name.
pub const SOUND_REPLACEMENTS: [(usize, &str); 2] = [(6, "AmbientCrickets"), (113, "AmbientDistantHowl")];
/// `SOUND_SWITCHES`: a classic sound index and the uiPrefs switch that silences it.
pub const SOUND_SWITCHES: [(usize, &str); 2] = [(6, "nightCrickets"), (113, "distantHowl")];

/// `soundEntry`: the clip a supplied file answers for (`AmbientCrickets.wav`, any case, any folder), or `None`.
pub fn sound_entry(file_name: &str) -> Option<&'static str> {
    let base = file_name.rsplit(['/', '\\']).next().unwrap_or("").to_lowercase();
    SOUND_REPLACEMENTS.iter().map(|&(_, n)| n).find(|n| base == format!("{}.wav", n.to_lowercase()))
}

/// `MUSIC_EXTENSIONS`, in preference order.
pub const MUSIC_EXTENSIONS: [&str; 5] = ["ogg", "mp3", "m4a", "flac", "wav"];

/// `replacementKey`: `GDAY___D.HMI` to `GDAY___D` (one trailing `.HMI`, any case), uppercased.
pub fn replacement_key(song: &str) -> String {
    let s = song.trim();
    let s = match s.len().checked_sub(4).and_then(|i| s.get(i..).map(|t| (i, t))) {
        Some((i, t)) if t.eq_ignore_ascii_case(".HMI") => &s[..i],
        _ => s,
    };
    s.to_uppercase()
}

/// `replacementEntry`: a supplied file's song key (DFU's `song_` prefix dropped) and extension, or `None` for a file
/// no song can take.
pub fn replacement_entry(file_name: &str) -> Option<(String, &'static str)> {
    let name = file_name.trim();
    let base = &name[name.rfind('/').map_or(0, |i| i + 1)..];
    let dot = base.rfind('.').filter(|&d| d > 0)?;
    let ext = base[dot + 1..].to_lowercase();
    let ext = MUSIC_EXTENSIONS.into_iter().find(|e| *e == ext)?;
    let stem = &base[..dot];
    let stem = if stem.get(..5).is_some_and(|p| p.eq_ignore_ascii_case("song_")) { &stem[5..] } else { stem };
    Some((stem.to_uppercase(), ext))
}

/// `indexReplacements`: song key to (extension, file name); of two files for one song, the preferred extension wins
/// whatever order they come in.
pub fn index_replacements<S: AsRef<str>>(file_names: &[S]) -> HashMap<String, (&'static str, String)> {
    let rank = |e: &str| MUSIC_EXTENSIONS.iter().position(|x| *x == e);
    let mut index: HashMap<String, (&'static str, String)> = HashMap::new();
    for f in file_names {
        let Some((key, ext)) = replacement_entry(f.as_ref()) else { continue };
        if index.get(&key).is_some_and(|(held, _)| rank(held) <= rank(ext)) {
            continue;
        }
        index.insert(key, (ext, f.as_ref().to_string()));
    }
    index
}

/// A decoded file: one sample vector per channel, at its own rate.
#[derive(Debug, Clone, PartialEq)]
pub struct Decoded {
    pub channels: Vec<Vec<f32>>,
    pub sample_rate: f64,
}

impl Decoded {
    /// The channels averaged to one (a positional voice is mono).
    pub fn mono(&self) -> Vec<f32> {
        let n = self.channels.len().max(1) as f32;
        let len = self.channels.iter().map(Vec::len).min().unwrap_or(0);
        (0..len).map(|i| self.channels.iter().map(|c| c[i]).sum::<f32>() / n).collect()
    }
}

/// Decode a whole file. `ext` (the file's extension) helps the probe. `None` for anything that will not decode, as
/// the JS falls back to the classic sound or song then.
pub fn decode_audio(bytes: Vec<u8>, ext: Option<&str>) -> Option<Decoded> {
    let mss = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
    let mut hint = Hint::new();
    if let Some(e) = ext {
        hint.with_extension(e);
    }
    let mut format =
        symphonia::default::get_probe().probe(&hint, mss, FormatOptions::default(), MetadataOptions::default()).ok()?;
    let track = format.default_track(TrackType::Audio)?;
    let params = track.codec_params.as_ref()?.audio()?.clone();
    let id = track.id;
    let mut decoder =
        symphonia::default::get_codecs().make_audio_decoder(&params, &AudioDecoderOptions::default()).ok()?;
    let mut channels: Vec<Vec<f32>> = Vec::new();
    let mut rate = params.sample_rate;
    let mut planar: Vec<Vec<f32>> = Vec::new();
    loop {
        let packet = match format.next_packet() {
            Ok(Some(p)) => p,
            Ok(None) => break,
            Err(_) => break,
        };
        if packet.track_id != id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(buf) => {
                rate = rate.or(Some(buf.spec().rate()));
                buf.copy_to_vecs_planar(&mut planar);
                if channels.is_empty() {
                    channels = vec![Vec::new(); planar.len()];
                }
                for (c, p) in channels.iter_mut().zip(&planar) {
                    c.extend_from_slice(p);
                }
            }
            Err(Error::DecodeError(_)) | Err(Error::IoError(_)) => continue,
            Err(_) => break,
        }
    }
    let sample_rate = rate? as f64;
    (channels.first().is_some_and(|c| !c.is_empty())).then_some(Decoded { channels, sample_rate })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A 16-bit PCM WAV of the given channels (made here, never game data).
    pub fn wav(channels: &[Vec<f32>], rate: u32) -> Vec<u8> {
        let (n, len) = (channels.len() as u16, channels[0].len() as u32);
        let data = len * n as u32 * 2;
        let mut b = Vec::new();
        b.extend_from_slice(b"RIFF");
        b.extend_from_slice(&(36 + data).to_le_bytes());
        b.extend_from_slice(b"WAVEfmt ");
        b.extend_from_slice(&16u32.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&n.to_le_bytes());
        b.extend_from_slice(&rate.to_le_bytes());
        b.extend_from_slice(&(rate * n as u32 * 2).to_le_bytes());
        b.extend_from_slice(&(n * 2).to_le_bytes());
        b.extend_from_slice(&16u16.to_le_bytes());
        b.extend_from_slice(b"data");
        b.extend_from_slice(&data.to_le_bytes());
        for i in 0..len as usize {
            for c in channels {
                b.extend_from_slice(&((c[i] * 32767.0) as i16).to_le_bytes());
            }
        }
        b
    }

    #[test]
    fn a_wav_decodes_to_its_samples() {
        let l: Vec<f32> = (0..1000).map(|i| (i as f32 / 50.0).sin() * 0.5).collect();
        let r: Vec<f32> = l.iter().map(|s| -s).collect();
        let d = decode_audio(wav(&[l.clone(), r], 22050), Some("wav")).expect("decodes");
        assert_eq!(d.sample_rate, 22050.0);
        assert_eq!(d.channels.len(), 2);
        assert_eq!(d.channels[0].len(), 1000);
        assert!(d.channels[0].iter().zip(&l).all(|(a, b)| (a - b).abs() < 1e-4));
        assert!(d.mono().iter().all(|s| s.abs() < 1e-4));
        assert_eq!(decode_audio(b"not audio at all".to_vec(), Some("ogg")), None);
    }

    #[test]
    fn names_match_the_js_rules() {
        assert_eq!(sound_entry("pack\\Sound/AMBIENTcrickets.WAV"), Some("AmbientCrickets"));
        assert_eq!(sound_entry("AmbientCrickets.ogg"), None);
        assert_eq!(replacement_key(" gday___d.hmi "), "GDAY___D");
        assert_eq!(replacement_key("A.HMI.HMI"), "A.HMI");
        assert_eq!(replacement_entry("music/song_gday___d.MP3"), Some(("GDAY___D".into(), "mp3")));
        assert_eq!(replacement_entry(".ogg"), None);
        assert_eq!(replacement_entry("cover.jpg"), None);
        let ix = index_replacements(&["a/GDAY___D.wav", "song_gday___d.mp3", "gday___d.ogg", "x.mp3"]);
        assert_eq!(ix["GDAY___D"], ("ogg", "gday___d.ogg".to_string()));
        assert_eq!(ix.len(), 2);
    }
}
