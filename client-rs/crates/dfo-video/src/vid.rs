//! `VideoPlayer` from `src/ui/videoPlayer.js`: Daggerfall Unity's DaggerfallVideo clock over the VID reader. Each
//! host frame reads at most one block (two when the first is a null block), and only when the audio clock has reached
//! the next event time less one frame delay. An audio block schedules its clip at the next event time and moves it on
//! one frame delay. A video block changes the frame, and moves the time on only when the block before it was not
//! audio, so stretches of video with no audio do not play too fast.

use dfo_assets::vid::{block, VidFile};
use dfo_assets::{FormatError, Result};

const VIDEO_BLOCKS: [u8; 3] =
    [block::VIDEO_START_FRAME, block::VIDEO_INCREMENTAL_FRAME, block::VIDEO_INCREMENTAL_ROW_OFFSET_FRAME];
const AUDIO_BLOCKS: [u8; 2] = [block::AUDIO_START_FRAME, block::AUDIO_INCREMENTAL_FRAME];

/// One audio block, ready to play: mono samples in -1..1 with one silent sample at each end (against clicks), to start
/// at `at` seconds on the audio clock, at `volume` (the SoundVolume setting).
#[derive(Debug, Clone, PartialEq)]
pub struct Clip {
    pub at: f64,
    pub samples: Vec<f32>,
    pub sample_rate: u32,
    pub volume: f64,
}

pub struct VideoPlayer<'a> {
    pub vid: VidFile<'a>,
    pub playing: bool,
    /// The SoundVolume setting each clip is scheduled at.
    pub sound_volume: f64,
    next_event_time: f64,
    last_played_audio_frame: bool,
    /// How many times the frame changed; the host uploads the frame again when this moves.
    frames_shown: u32,
}

impl<'a> VideoPlayer<'a> {
    /// `play`: open the VID and start playing, with `now` the audio clock in seconds. `None` when the bytes do not
    /// open (empty, or a bad header or palette); the JS logs that and the video is skipped.
    pub fn play(bytes: &'a [u8], now: f64, sound_volume: f64) -> Option<Self> {
        let vid = VidFile::open(bytes).ok().flatten()?;
        Some(Self {
            vid,
            playing: true,
            sound_volume,
            next_event_time: now,
            last_played_audio_frame: false,
            frames_shown: 0,
        })
    }

    /// `next`: once per host frame. Answers the clip an audio block scheduled, if one was read. Err when the reader
    /// throws (the stream ends inside a block type, or a block comes before any audio); the JS stops the video there.
    pub fn next(&mut self, now: f64) -> Result<Option<Clip>> {
        if self.vid.end_of_file || !self.playing {
            return Ok(None);
        }
        if now + self.vid.frame_delay < self.next_event_time {
            return Ok(None);
        }
        // Read the next block, or skip over one null block.
        self.vid.read_next_block()?;
        if self.vid.last_block_type == block::NULL {
            self.vid.read_next_block()?;
        }
        let mut clip = None;
        if AUDIO_BLOCKS.contains(&self.vid.last_block_type) {
            clip = Some(self.clip()?);
            self.next_event_time += self.vid.frame_delay;
            self.last_played_audio_frame = true;
        }
        if VIDEO_BLOCKS.contains(&self.vid.last_block_type) {
            self.frames_shown += 1;
            if !self.last_played_audio_frame {
                self.next_event_time += self.vid.frame_delay;
            }
            self.last_played_audio_frame = false;
        }
        Ok(clip)
    }

    /// Err when an audio block failed before its samples were read: the JS throws on the missing buffer and stops.
    fn clip(&self) -> Result<Clip> {
        let src =
            self.vid.audio_buffer.ok_or_else(|| FormatError("VideoPlayer: audio block with no samples.".into()))?;
        let mut samples = vec![0.0f32; src.len() + 2];
        for (d, &b) in samples[1..].iter_mut().zip(src) {
            *d = ((b as f64 - 128.0) * (1.0 / 128.0)) as f32;
        }
        Ok(Clip {
            at: self.next_event_time,
            samples,
            sample_rate: dfo_assets::vid::VID_SAMPLE_RATE,
            volume: self.sound_volume,
        })
    }

    /// `draw`'s gate: the frame to show (RGBA, top row first, `width` x `height`), or `None` before the first video
    /// block and after the end of the file. The host stretches it over the whole 320x200 panel.
    pub fn frame(&self) -> Option<&[u8]> {
        (self.frames_shown > 0 && !self.vid.end_of_file).then_some(&self.vid.frame_buffer[..])
    }

    pub fn frames_shown(&self) -> u32 {
        self.frames_shown
    }

    pub fn width(&self) -> u32 {
        self.vid.frame_width() as u32
    }

    pub fn height(&self) -> u32 {
        self.vid.frame_height() as u32
    }

    pub fn next_event_time(&self) -> f64 {
        self.next_event_time
    }

    pub fn end_of_file(&self) -> bool {
        self.vid.end_of_file
    }

    /// `shouldClose` for this player: see [`crate::should_close`].
    pub fn should_close(&self, any_key: bool, end_on_any_key: bool, back: bool) -> bool {
        crate::should_close(any_key, end_on_any_key, back, self.vid.end_of_file, self.playing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tiny VID: 2x1 frame, a palette, an audio block of 4 samples, a start frame, a null block, an incremental frame
    /// with no audio before it, then the end.
    fn tiny() -> Vec<u8> {
        let mut b = b"VID".to_vec();
        b.extend_from_slice(&[0, 0, 2, 0, 2, 0, 1, 0, 0, 0, 0, 0]);
        b.push(block::PALETTE);
        b.extend((0..768).map(|i| (i % 64) as u8));
        b.extend_from_slice(&[block::AUDIO_START_FRAME, 0, 0, 166, 4, 0, 128, 192, 64, 0]);
        b.extend_from_slice(&[block::VIDEO_START_FRAME, 0, 0, 2, 1, 2]);
        b.push(block::NULL);
        b.extend_from_slice(&[block::VIDEO_INCREMENTAL_FRAME, 0, 0, 1, 3, 0]);
        b.push(block::END_OF_FILE);
        b
    }

    #[test]
    fn paces_blocks_on_the_clock() {
        let bytes = tiny();
        let mut p = VideoPlayer::play(&bytes, 10.0, 0.5).unwrap();
        assert!(p.frame().is_none());
        let clip = p.next(10.0).unwrap().unwrap();
        assert_eq!(clip.at, 10.0);
        assert_eq!(clip.samples, vec![0.0, 0.0, 0.5, -0.5, -1.0, 0.0]);
        let d = p.vid.frame_delay;
        assert_eq!(p.next_event_time(), 10.0 + d);
        // the start frame follows audio, so the time does not move
        assert!(p.next(10.0).unwrap().is_none());
        assert_eq!(p.frames_shown(), 1);
        assert_eq!(p.next_event_time(), 10.0 + d);
        assert_eq!(p.frame().unwrap()[..4], p.vid.palette[4..8]);
        // the gate: too early for the next block
        let before = p.vid.stream_position;
        p.next(10.0 - 0.001).unwrap();
        assert_eq!(p.vid.stream_position, before);
        // null skipped in the same call; a video block after video moves the time
        p.next(10.0).unwrap();
        assert_eq!(p.frames_shown(), 2);
        assert_eq!(p.next_event_time(), 10.0 + d + d);
        assert!(!p.should_close(false, true, false));
        p.next(20.0).unwrap();
        assert!(p.end_of_file() && p.frame().is_none());
        assert!(p.should_close(false, true, false));
    }

    #[test]
    fn bad_bytes_do_not_play() {
        assert!(VideoPlayer::play(&[], 0.0, 1.0).is_none());
        assert!(VideoPlayer::play(b"NOPE", 0.0, 1.0).is_none());
    }
}
