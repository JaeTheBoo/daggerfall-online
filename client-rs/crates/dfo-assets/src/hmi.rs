//! MIDI.BSA song reader, ported from `src/formats/hmiFile.js`. The archive is a NameRecord BSA of HMI
//! Sound Operating System songs ("HMI-MIDISONG061595"), not XMI; DFU never reads it, so the JS reader (written against
//! the shipped bytes) is the only reference. Its comment block sets out the layout and how strong each size's evidence
//! is; this port keeps every rule, including the clock (60 ticks a quarter at the header's BPM) and the shunt of a
//! delta over 0xFFFF onto the track's latest tick. Anything outside the known vocabulary is an error.

use crate::bsa::{BsaFile, NAME_RECORD};
use crate::cstr::read_cstring_bounded;
use crate::{FormatError, Result};

pub const FILENAME: &str = "MIDI.BSA";
pub const SONG_SIGNATURE: &str = "HMI-MIDISONG061595";
pub const TRACK_SIGNATURE: &str = "HMI-MIDITRACK";
/// The HMI sequencer's ticks per quarter note at the header's BPM: one tick is 1/BPM of a second.
pub const HMI_TICKS_PER_QUARTER: u32 = 60;
/// A delta over this is an authoring artifact, not time: the event lands on the track's latest tick.
pub const HMI_MAX_DELTA: u32 = 0xffff;

const SONG_RESOLUTION: usize = 0xd2;
const SONG_TEMPO_BPM: usize = 0xd4;
const SONG_TRACK_COUNT: usize = 0xe4;
const SONG_TRACK_TABLE: usize = 0xe8;
const SONG_TRAILER_SIZE: usize = 16;
const TRACK_EVENT_COUNT: usize = 0x61;
const TRACK_DATA_OFFSET: usize = 0x63;
const TRACK_CHANNEL: usize = 0x79;
const PROLOGUE_RECORD_SIZE: usize = 6;
const HMI_CHANNEL_SETUP: u8 = 0x10;
const META_END_OF_TRACK: u8 = 0x2f;

// Sort rank at equal ticks: note-offs first so a retrigger is not cut short; a zero-length note's own note-off last.
const RANK_NOTE_OFF: u8 = 0;
const RANK_EVENT: u8 = 1;
const RANK_DEGENERATE_NOTE_OFF: u8 = 2;

/// Bytes an HMI private event takes after its 0xFE status, by subtype (0x10 is variable, see `read_track`).
fn hmi_fixed_size(subtype: u8) -> Option<usize> {
    match subtype {
        0x12..=0x14 => Some(3),
        0x15 => Some(7),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HmiEventKind {
    /// HMI's note-on carries its length in ticks; its note-off is made from it.
    NoteOn {
        note: u8,
        velocity: u8,
        duration: u32,
    },
    NoteOff {
        note: u8,
        velocity: u8,
    },
    PolyPressure {
        note: u8,
        pressure: u8,
    },
    Controller {
        controller: u8,
        value: u8,
    },
    ProgramChange {
        program: u8,
    },
    ChannelPressure {
        pressure: u8,
    },
    /// 14 bits, msb << 7 | lsb.
    PitchBend {
        value: u16,
    },
    Meta {
        meta_type: u8,
        data: Vec<u8>,
    },
    /// An 0xFE private event; `data` is everything after its subtype byte.
    Hmi {
        subtype: u8,
        data: Vec<u8>,
    },
    SysEx {
        status: u8,
        data: Vec<u8>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HmiEvent {
    pub tick: u64,
    /// `None` for meta, HMI and sysex events.
    pub channel: Option<u8>,
    pub track: usize,
    pub kind: HmiEventKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HmiTrack {
    pub index: usize,
    /// The channel byte of the track header (each event still carries its own).
    pub channel: u8,
    pub byte_offset: usize,
    pub byte_length: usize,
    pub data_offset: usize,
    pub header_event_count: u16,
    /// The undecoded track header, verbatim.
    pub header: Vec<u8>,
    /// The undecoded prologue: its count byte and records, verbatim.
    pub prologue: Vec<u8>,
    /// Tick-ordered, note-offs resolved, the end-of-track meta left out.
    pub events: Vec<HmiEvent>,
    /// Events present in the byte stream, before note-offs are made.
    pub stream_event_count: usize,
    pub end_tick: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HmiFile {
    pub name: String,
    pub header_resolution: u16,
    pub beats_per_minute: u16,
    pub tracks: Vec<HmiTrack>,
    /// Every track's events merged in tick order: all a synth needs with `seconds_per_tick`.
    pub events: Vec<HmiEvent>,
    pub duration_ticks: u64,
    /// The NUL-padded source name in the trailing 16 bytes.
    pub source_name: String,
}

fn u16_at(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}

impl HmiFile {
    /// Decodes a song. `Ok(None)` when the bytes are not an HMI song at all; an error when they are one this reader
    /// cannot fully decode. `name` is used in error messages only.
    pub fn load(bytes: &[u8], name: &str) -> Result<Option<Self>> {
        if bytes.len() < SONG_TRACK_TABLE + 4
            || read_cstring_bounded(bytes, 0, SONG_SIGNATURE.len()) != SONG_SIGNATURE
        {
            return Ok(None);
        }
        let fail = |m: String| {
            FormatError(format!(
                "{}: {m}",
                if name.is_empty() { "HMI song" } else { name }
            ))
        };
        let header_resolution = u16_at(bytes, SONG_RESOLUTION);
        let beats_per_minute = u16_at(bytes, SONG_TEMPO_BPM);
        let track_count = u32_at(bytes, SONG_TRACK_COUNT) as usize;
        let table = u32_at(bytes, SONG_TRACK_TABLE) as usize;
        if header_resolution == 0 {
            return Err(fail("bad header resolution".into()));
        }
        if beats_per_minute == 0 {
            return Err(fail("bad tempo".into()));
        }
        if track_count == 0 {
            return Err(fail("no tracks".into()));
        }
        if table.saturating_add(track_count.saturating_mul(4)) > bytes.len() {
            return Err(fail("track table out of range".into()));
        }
        let mut offsets = Vec::with_capacity(track_count);
        for i in 0..track_count {
            let off = u32_at(bytes, table + 4 * i) as usize;
            if off >= bytes.len() {
                return Err(fail(format!("track {i} offset {off} out of range")));
            }
            offsets.push(off);
        }
        // An event's place in the whole song's stream, for the merge's tie-break (the JS `_seq`).
        let mut seq = 0usize;
        let mut tracks = Vec::with_capacity(track_count);
        let mut merged = Vec::new();
        for i in 0..track_count {
            let limit = if i + 1 < track_count {
                offsets[i + 1]
            } else {
                bytes.len().saturating_sub(SONG_TRAILER_SIZE)
            };
            let (track, ranked) =
                read_track(bytes, i, offsets[i], limit, &mut seq).map_err(fail)?;
            merged.extend(ranked);
            tracks.push(track);
        }
        merged.sort_by_key(|(e, rank, s)| (e.tick, *rank, *s));
        let duration_ticks = tracks
            .iter()
            .map(|t: &HmiTrack| t.end_tick)
            .max()
            .unwrap_or(0);
        let source_name =
            read_cstring_bounded(bytes, bytes.len() - SONG_TRAILER_SIZE, SONG_TRAILER_SIZE);
        Ok(Some(Self {
            name: name.to_string(),
            header_resolution,
            beats_per_minute,
            tracks,
            events: merged.into_iter().map(|(e, _, _)| e).collect(),
            duration_ticks,
            source_name,
        }))
    }

    pub fn track_count(&self) -> usize {
        self.tracks.len()
    }
    /// 1/BPM: sixty ticks a quarter note at the header's tempo.
    pub fn seconds_per_tick(&self) -> f64 {
        60.0 / (self.beats_per_minute as f64 * HMI_TICKS_PER_QUARTER as f64)
    }
    /// Standard-MIDI microseconds per quarter note, rounded as `Math.round`.
    pub fn microseconds_per_quarter_note(&self) -> u32 {
        (60_000_000.0 / self.beats_per_minute as f64 + 0.5).floor() as u32
    }
    pub fn duration_seconds(&self) -> f64 {
        self.duration_ticks as f64 * self.seconds_per_tick()
    }
}

type Ranked = (HmiEvent, u8, usize);

/// One track, as `_readTrack`: its record, and its events with their sort keys for the song's merge.
fn read_track(
    bytes: &[u8],
    index: usize,
    start: usize,
    limit: usize,
    seq: &mut usize,
) -> std::result::Result<(HmiTrack, Vec<Ranked>), String> {
    let at = |m: &str, p: usize| format!("track {index} {m} at byte {p}");
    if start + TRACK_CHANNEL >= bytes.len()
        || read_cstring_bounded(bytes, start, TRACK_SIGNATURE.len()) != TRACK_SIGNATURE
    {
        return Err(at(&format!("is not {TRACK_SIGNATURE}"), start));
    }
    let data_offset = u32_at(bytes, start + TRACK_DATA_OFFSET) as usize;
    let channel = bytes[start + TRACK_CHANNEL];
    let mut p = start.saturating_add(data_offset);
    if p >= limit {
        return Err(at("data offset out of range", start));
    }
    let prologue_end = p + 1 + PROLOGUE_RECORD_SIZE * bytes[p] as usize;
    if prologue_end > limit {
        return Err(at("prologue out of range", p));
    }
    let prologue = bytes[p..prologue_end].to_vec();
    p = prologue_end;

    let mut events: Vec<Ranked> = Vec::new();
    let mut pending: Vec<Ranked> = Vec::new();
    let (mut tick, mut last_tick) = (0u64, 0u64);
    let mut status = 0u8;

    let vlq = |p: &mut usize| -> std::result::Result<u32, String> {
        let mut value = 0u32;
        for _ in 0..4 {
            if *p >= limit {
                return Err(at("ran past its data", *p));
            }
            let c = bytes[*p];
            *p += 1;
            value = (value << 7) | (c & 0x7f) as u32;
            if c & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err(at("over-long variable-length quantity", *p))
    };
    let data = |p: &mut usize| -> std::result::Result<u8, String> {
        if *p >= limit {
            return Err(at("ran past its data", *p));
        }
        let b = bytes[*p];
        *p += 1;
        if b & 0x80 != 0 {
            return Err(at(&format!("data byte 0x{b:x} has bit 7 set"), *p - 1));
        }
        Ok(b)
    };
    // A payload as the JS `slice`: clamped to the file, while `p` moves its full length (the gate catches a short one).
    let payload = |p: usize, len: usize| {
        bytes[p.min(bytes.len())..p.saturating_add(len).min(bytes.len())].to_vec()
    };

    let mut end_tick = loop {
        let delta = vlq(&mut p)?;
        if delta > HMI_MAX_DELTA {
            tick = last_tick;
        } else {
            tick += delta as u64;
            last_tick = last_tick.max(tick);
        }
        if p >= limit {
            return Err(at("ended without end-of-track", p));
        }
        let mut st = bytes[p];
        if st & 0x80 != 0 {
            p += 1;
        } else if status != 0 {
            st = status;
        } else {
            return Err(at("running status with no status", p));
        }
        let mut push = |channel: Option<u8>, kind: HmiEventKind, rank: u8| {
            events.push((
                HmiEvent {
                    tick,
                    channel,
                    track: index,
                    kind,
                },
                rank,
                *seq,
            ));
            *seq += 1;
            *seq - 1
        };
        match st {
            0xff => {
                if p >= bytes.len() {
                    return Err(at("ran past its data", p));
                }
                let meta_type = bytes[p];
                p += 1;
                let len = vlq(&mut p)? as usize;
                let d = payload(p, len);
                p += len;
                if meta_type == META_END_OF_TRACK {
                    break tick;
                }
                push(None, HmiEventKind::Meta { meta_type, data: d }, RANK_EVENT);
            }
            0xfe => {
                if p + 4 > limit {
                    return Err(at("HMI event runs past its data", p));
                }
                let subtype = bytes[p];
                let size = if subtype == HMI_CHANNEL_SETUP {
                    Some(1 + 2 + 1 + bytes[p + 3] as usize + 4)
                } else {
                    hmi_fixed_size(subtype)
                };
                let Some(size) = size else {
                    return Err(at(&format!("unknown HMI event 0xFE 0x{subtype:x}"), p));
                };
                if p + size > limit {
                    return Err(at("HMI event runs past its data", p));
                }
                push(
                    None,
                    HmiEventKind::Hmi {
                        subtype,
                        data: bytes[p + 1..p + size].to_vec(),
                    },
                    RANK_EVENT,
                );
                p += size;
            }
            0xf0 | 0xf7 => {
                let len = vlq(&mut p)? as usize;
                let d = payload(p, len);
                p += len;
                push(
                    None,
                    HmiEventKind::SysEx {
                        status: st,
                        data: d,
                    },
                    RANK_EVENT,
                );
            }
            _ => {
                status = st;
                let ch = Some(st & 0x0f);
                match st & 0xf0 {
                    0x80 => {
                        let (note, velocity) = (data(&mut p)?, data(&mut p)?);
                        push(ch, HmiEventKind::NoteOff { note, velocity }, RANK_NOTE_OFF);
                    }
                    0x90 => {
                        let (note, velocity) = (data(&mut p)?, data(&mut p)?);
                        let duration = vlq(&mut p)?;
                        let on = push(
                            ch,
                            HmiEventKind::NoteOn {
                                note,
                                velocity,
                                duration,
                            },
                            RANK_EVENT,
                        );
                        let rank = if duration == 0 {
                            RANK_DEGENERATE_NOTE_OFF
                        } else {
                            RANK_NOTE_OFF
                        };
                        let off = HmiEvent {
                            tick: tick + duration as u64,
                            channel: ch,
                            track: index,
                            kind: HmiEventKind::NoteOff { note, velocity: 0 },
                        };
                        pending.push((off, rank, on));
                    }
                    0xa0 => {
                        let (note, pressure) = (data(&mut p)?, data(&mut p)?);
                        push(
                            ch,
                            HmiEventKind::PolyPressure { note, pressure },
                            RANK_EVENT,
                        );
                    }
                    0xb0 => {
                        let (controller, value) = (data(&mut p)?, data(&mut p)?);
                        push(
                            ch,
                            HmiEventKind::Controller { controller, value },
                            RANK_EVENT,
                        );
                    }
                    0xc0 => {
                        let program = data(&mut p)?;
                        push(ch, HmiEventKind::ProgramChange { program }, RANK_EVENT);
                    }
                    0xd0 => {
                        let pressure = data(&mut p)?;
                        push(ch, HmiEventKind::ChannelPressure { pressure }, RANK_EVENT);
                    }
                    0xe0 => {
                        let (lsb, msb) = (data(&mut p)?, data(&mut p)?);
                        push(
                            ch,
                            HmiEventKind::PitchBend {
                                value: (msb as u16) << 7 | lsb as u16,
                            },
                            RANK_EVENT,
                        );
                    }
                    _ => return Err(at(&format!("unknown status byte 0x{st:x}"), p - 1)),
                }
            }
        }
    };

    let stream_event_count = events.len();
    for off in pending {
        end_tick = end_tick.max(off.0.tick);
        events.push(off);
    }
    events.sort_by_key(|(e, rank, s)| (e.tick, *rank, *s));
    // The gate: a track that does not end exactly at its limit was misparsed.
    if p != limit {
        return Err(at(&format!("consumed to {p}, not its limit {limit}"), p));
    }
    let track = HmiTrack {
        index,
        channel,
        byte_offset: start,
        byte_length: limit - start,
        data_offset,
        header_event_count: u16_at(bytes, start + TRACK_EVENT_COUNT),
        header: bytes[start..start + data_offset].to_vec(),
        prologue,
        events: events.iter().map(|(e, _, _)| e.clone()).collect(),
        stream_event_count,
        end_tick,
    };
    Ok((track, events))
}

/// MIDI.BSA: the song archive, a NameRecord BSA of HMI songs. Songs decode on demand; the caller keeps what it needs.
pub struct MidiBsaFile<'a> {
    bsa: BsaFile<'a>,
}

impl<'a> MidiBsaFile<'a> {
    /// Fails where the JS `load` answers false: the archive is not a NameRecord BSA.
    pub fn new(bytes: &'a [u8]) -> Result<Self> {
        let bsa = BsaFile::new(bytes)?;
        if bsa.directory_type() != NAME_RECORD {
            return Err(FormatError("MIDI.BSA is not a NameRecord BSA.".into()));
        }
        Ok(Self { bsa })
    }
    pub fn count(&self) -> usize {
        self.bsa.count()
    }
    /// The record name of a song, e.g. "D1.HMI".
    pub fn song_name(&self, index: usize) -> Option<&str> {
        self.bsa.entries().get(index).map(|e| e.name.as_str())
    }
    pub fn song_index(&self, name: &str) -> Option<usize> {
        self.bsa.record_index(name)
    }
    /// The decoded song at `index`: `None` for a bad index, an error for a record that is not a decodable HMI song.
    pub fn song(&self, index: usize) -> Result<Option<HmiFile>> {
        let (Some(name), Some(bytes)) = (self.song_name(index), self.bsa.record(index)) else {
            return Ok(None);
        };
        match HmiFile::load(bytes, name)? {
            Some(s) => Ok(Some(s)),
            None => Err(FormatError(format!(
                "{name}: not an {SONG_SIGNATURE} record"
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A one-track song: `stream` is the track's bytes after its prologue (one record), ending wherever it ends.
    fn song(stream: &[u8]) -> Vec<u8> {
        let track_at = 0x172 + 8;
        let mut b = vec![0u8; track_at];
        b[..SONG_SIGNATURE.len()].copy_from_slice(SONG_SIGNATURE.as_bytes());
        b[SONG_RESOLUTION..SONG_RESOLUTION + 2].copy_from_slice(&480u16.to_le_bytes());
        b[SONG_TEMPO_BPM..SONG_TEMPO_BPM + 2].copy_from_slice(&120u16.to_le_bytes());
        b[SONG_TRACK_COUNT..SONG_TRACK_COUNT + 4].copy_from_slice(&1u32.to_le_bytes());
        b[SONG_TRACK_TABLE..SONG_TRACK_TABLE + 4].copy_from_slice(&0x172u32.to_le_bytes());
        b[0x172..0x176].copy_from_slice(&(track_at as u32).to_le_bytes());
        let mut t = vec![0u8; 0xae];
        t[..TRACK_SIGNATURE.len()].copy_from_slice(TRACK_SIGNATURE.as_bytes());
        t[TRACK_DATA_OFFSET..TRACK_DATA_OFFSET + 4].copy_from_slice(&0xaeu32.to_le_bytes());
        t[TRACK_CHANNEL] = 3;
        t.extend_from_slice(&[1, 0x80, 1, 0, 0, 0, 0]);
        t.extend_from_slice(stream);
        b.extend_from_slice(&t);
        b.extend_from_slice(b"song.mid\0\0\0\0\0\0\0\0");
        b
    }

    #[test]
    fn notes_get_their_note_offs_and_running_status_holds() {
        // note on 60 at 0 for 10 ticks; running status note 62 at 5 for 0 ticks; end at 20
        let b = song(&[0, 0x93, 60, 100, 10, 5, 62, 90, 0, 15, 0xff, 0x2f, 0]);
        let s = HmiFile::load(&b, "T").unwrap().unwrap();
        let kinds: Vec<_> = s.events.iter().map(|e| (e.tick, e.kind.clone())).collect();
        use HmiEventKind::*;
        assert_eq!(
            kinds,
            vec![
                (
                    0,
                    NoteOn {
                        note: 60,
                        velocity: 100,
                        duration: 10
                    }
                ),
                (
                    5,
                    NoteOn {
                        note: 62,
                        velocity: 90,
                        duration: 0
                    }
                ),
                (
                    5,
                    NoteOff {
                        note: 62,
                        velocity: 0
                    }
                ),
                (
                    10,
                    NoteOff {
                        note: 60,
                        velocity: 0
                    }
                ),
            ]
        );
        assert_eq!(
            (
                s.duration_ticks,
                s.source_name.as_str(),
                s.tracks[0].channel
            ),
            (20, "song.mid", 3)
        );
        assert_eq!(s.seconds_per_tick(), 1.0 / 120.0);
    }

    #[test]
    fn a_huge_delta_is_shunted_onto_the_latest_tick() {
        let b = song(&[
            7, 0xb0, 7, 100, 0x84, 0x80, 0x00, 0xb0, 91, 0, 0, 0xff, 0x2f, 0,
        ]);
        let s = HmiFile::load(&b, "T").unwrap().unwrap();
        assert_eq!(
            s.events.iter().map(|e| e.tick).collect::<Vec<_>>(),
            vec![7, 7]
        );
        assert_eq!(s.duration_ticks, 7);
    }

    #[test]
    fn crafted_data_is_refused_not_misread() {
        assert_eq!(HmiFile::load(b"not a song", "T").unwrap(), None);
        // an undefined status byte
        assert!(HmiFile::load(&song(&[0, 0xf8, 0, 0xff, 0x2f, 0]), "T").is_err());
        // an early end-of-track leaves bytes before the limit
        assert!(HmiFile::load(&song(&[0, 0xff, 0x2f, 0, 0, 0xb0, 1, 1]), "T").is_err());
        // running past the data
        assert!(HmiFile::load(&song(&[0, 0x90, 60]), "T").is_err());
        // an unknown 0xFE subtype
        assert!(HmiFile::load(&song(&[0, 0xfe, 0x11, 0, 0, 0, 0xff, 0x2f, 0]), "T").is_err());
    }
}
