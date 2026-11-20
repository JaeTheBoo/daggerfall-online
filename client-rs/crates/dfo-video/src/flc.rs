//! `FlcPlayer` from `src/ui/flcPlayer.js`: Daggerfall Unity's FLCPlayer pacing over the FLC reader. Each tick runs in
//! this order: the end check first (a non-looping animation that has decoded its last frame stops), then the frame
//! clock, then the frame decoded on the previous tick is shown and only after that the next one is decoded. So the
//! frame on screen is always one tick behind the decoder, and the ring frame is never shown.

use dfo_assets::flc::FlcFile;
use dfo_assets::Result;

pub struct FlcPlayer<'a> {
    pub flc: FlcFile<'a>,
    pub looping: bool,
    pub playing: bool,
    time_to_next_frame: f64,
    /// The frame on screen, RGBA top row first, or `None` before the first one lands.
    displayed: Option<Vec<u8>>,
    /// How many frames have been shown; the host uploads the frame again when this moves.
    frames_shown: u32,
}

impl<'a> FlcPlayer<'a> {
    pub fn new(flc: FlcFile<'a>, looping: bool) -> Self {
        Self { flc, looping, playing: false, time_to_next_frame: 0.0, displayed: None, frames_shown: 0 }
    }

    /// `start`: rewind, arm the clock and play. False when the file is not ready to play.
    pub fn start(&mut self) -> bool {
        if !self.flc.ready_to_play {
            return false;
        }
        self.flc.current_frame = 0;
        self.time_to_next_frame = self.flc.frame_delay;
        self.displayed = None;
        self.playing = true;
        true
    }

    /// `stop`: also drops the frame on screen.
    pub fn stop(&mut self) {
        self.playing = false;
        self.displayed = None;
    }

    /// One `tick` of `dt` seconds. `Ok(true)` on the tick a non-looping animation ends (the JS's onAnimEnd).
    pub fn tick(&mut self, dt: f64) -> Result<bool> {
        if self.playing && !self.looping && self.flc.current_frame >= self.flc.header.num_of_frames as i32 {
            self.playing = false;
            return Ok(true);
        }
        if !self.flc.ready_to_play || !self.playing {
            return Ok(false);
        }
        self.time_to_next_frame -= dt;
        if self.time_to_next_frame > 0.0 {
            return Ok(false);
        }
        self.time_to_next_frame = self.flc.frame_delay;
        self.displayed = Some(self.flc.frame(true).iter().flat_map(|c| c.to_le_bytes()).collect());
        self.frames_shown += 1;
        self.flc.buffer_next_frame(-1)?;
        Ok(false)
    }

    /// The frame to draw (RGBA, top row first, `width` x `height`), or `None` before the first one.
    pub fn frame(&self) -> Option<&[u8]> {
        self.displayed.as_deref()
    }

    pub fn frames_shown(&self) -> u32 {
        self.frames_shown
    }

    pub fn width(&self) -> u32 {
        self.flc.width().max(0) as u32
    }

    pub fn height(&self) -> u32 {
        self.flc.height().max(0) as u32
    }
}
