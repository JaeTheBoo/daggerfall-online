//! *.VID movies, ported from `src/formats/vidFile.js` (DFU's VidFile.cs).
//!
//! A 15-byte header, a palette block (768 bytes of 6-bit VGA, x4), then typed blocks read one at a time by
//! [`VidFile::read_next_block`]. Video blocks decode into one persistent RGBA frame buffer. DFU's quirks are kept: a
//! mid-stream palette block is not skipped; the frame delay comes from the last audio block, at least 740/11025 s;
//! a block that fails leaves the stream on it, so the next call reads it again.
//!
//! Departure: a frame of more than 2^24 pixels is refused at open (the JS allocates it, up to 17 GB).

use crate::{FormatError, Result};
use serde::Serialize;

pub const VID_SAMPLE_RATE: u32 = 11025;
pub const VID_MIN_FRAME_DELAY: f64 = 740.0 / 11025.0;
const PALETTE_DATA_LENGTH: usize = 768;
/// The largest frame open accepts (4096 x 4096); the shipped movies are 320 x 200.
pub const MAX_FRAME_PIXELS: usize = 1 << 24;

pub mod block {
    pub const NULL: u8 = 0;
    pub const VIDEO_INCREMENTAL_FRAME: u8 = 1;
    pub const PALETTE: u8 = 2;
    pub const VIDEO_START_FRAME: u8 = 3;
    pub const VIDEO_INCREMENTAL_ROW_OFFSET_FRAME: u8 = 4;
    pub const END_OF_FILE: u8 = 20;
    pub const AUDIO_START_FRAME: u8 = 124;
    pub const AUDIO_INCREMENTAL_FRAME: u8 = 125;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VidHeader {
    pub vid: String,
    pub unknown1: u16,
    pub frame_count: u16,
    pub frame_width: u16,
    pub frame_height: u16,
    pub global_delay: u16,
    pub unknown2: u16,
}

fn eos() -> FormatError {
    FormatError("VidFile: end of stream.".into())
}

#[derive(Debug, Clone)]
pub struct VidFile<'a> {
    bytes: &'a [u8],
    pos: usize,
    pub header: VidHeader,
    /// 256 RGBA entries.
    pub palette: Vec<u8>,
    /// width * height RGBA, top row first.
    pub frame_buffer: Vec<u8>,
    /// Unsigned 8-bit PCM of the last audio block; `None` before the first.
    pub audio_buffer: Option<&'a [u8]>,
    pub last_block_type: u8,
    pub current_block: u32,
    pub last_delay: u16,
    /// Seconds.
    pub frame_delay: f64,
    pub stream_position: usize,
    pub end_of_file: bool,
}

impl<'a> VidFile<'a> {
    /// `open`: `Ok(None)` for empty bytes (the JS answers false), Err for a bad header or palette block.
    pub fn open(bytes: &'a [u8]) -> Result<Option<Self>> {
        if bytes.is_empty() {
            return Ok(None);
        }
        let mut v = Self {
            bytes,
            pos: 0,
            header: VidHeader {
                vid: String::new(),
                unknown1: 0,
                frame_count: 0,
                frame_width: 0,
                frame_height: 0,
                global_delay: 0,
                unknown2: 0,
            },
            palette: vec![0; 1024],
            frame_buffer: Vec::new(),
            audio_buffer: None,
            last_block_type: block::NULL,
            current_block: 0,
            last_delay: 0,
            frame_delay: 0.0,
            stream_position: 0,
            end_of_file: false,
        };
        let raw = v.read_bytes(3);
        let end = raw.iter().rposition(|&b| b != 0).map_or(0, |i| i + 1);
        let vid = crate::cstr::latin1(&raw[..end]);
        if vid != "VID" {
            return Err(FormatError("VidFile: Invalid VID header encountered.".into()));
        }
        v.header = VidHeader {
            vid,
            unknown1: v.read_u16()?,
            frame_count: v.read_u16()?,
            frame_width: v.read_u16()?,
            frame_height: v.read_u16()?,
            global_delay: v.read_u16()?,
            unknown2: v.read_u16()?,
        };
        let pixels = v.header.frame_width as usize * v.header.frame_height as usize;
        if pixels > MAX_FRAME_PIXELS {
            return Err(FormatError(format!("VidFile: a {pixels}-pixel frame is too large.")));
        }
        v.frame_buffer = vec![0; pixels * 4];
        if v.read_byte()? != block::PALETTE {
            return Err(FormatError("VidFile: Palette block not encountered after header.".into()));
        }
        let data = v.read_bytes(PALETTE_DATA_LENGTH);
        for i in 0..256 {
            for c in 0..3 {
                // A missing byte is undefined in the JS, which stores 0.
                v.palette[i * 4 + c] = data.get(i * 3 + c).map_or(0, |&b| b.wrapping_mul(4));
            }
            v.palette[i * 4 + 3] = 255;
        }
        v.stream_position = v.pos;
        Ok(Some(v))
    }

    pub fn frame_count(&self) -> u16 {
        self.header.frame_count
    }
    pub fn frame_width(&self) -> u16 {
        self.header.frame_width
    }
    pub fn frame_height(&self) -> u16 {
        self.header.frame_height
    }

    fn read_byte(&mut self) -> Result<u8> {
        let b = *self.bytes.get(self.pos).ok_or_else(eos)?;
        self.pos += 1;
        Ok(b)
    }

    fn read_u16(&mut self) -> Result<u16> {
        Ok(self.read_byte()? as u16 | (self.read_byte()? as u16) << 8)
    }

    /// BinaryReader.ReadBytes: a short read returns what there is.
    fn read_bytes(&mut self, count: usize) -> &'a [u8] {
        let s = self.pos.min(self.bytes.len());
        let end = (s + count).min(self.bytes.len());
        self.pos = end;
        &self.bytes[s..end]
    }

    /// Reads the next block. Err when the block type byte runs past the end, or when a block is read before any audio
    /// block (the C# dereferences a null audio buffer); both throw out of the JS too.
    pub fn read_next_block(&mut self) -> Result<()> {
        if self.end_of_file {
            return Ok(());
        }
        self.pos = self.stream_position;
        let block_type = self.read_byte()?;
        self.last_block_type = block_type;
        if block_type == block::NULL {
            self.stream_position = self.pos;
            return Ok(());
        }
        let read = match block_type {
            block::PALETTE => {
                // Undone below once the block succeeds, as in DFU; it stays when the audio check fails.
                self.stream_position += PALETTE_DATA_LENGTH;
                Ok(())
            }
            block::AUDIO_START_FRAME => self.audio_start_frame(),
            block::AUDIO_INCREMENTAL_FRAME => self.read_u16().map(|n| {
                self.audio_buffer = Some(self.read_bytes(n as usize));
            }),
            block::VIDEO_START_FRAME => self.read_u16().and_then(|d| {
                self.last_delay = d;
                self.full_frame()
            }),
            block::VIDEO_INCREMENTAL_FRAME => self.read_u16().and_then(|d| {
                self.last_delay = d;
                self.partial_frame(0)
            }),
            block::VIDEO_INCREMENTAL_ROW_OFFSET_FRAME => self.read_u16().and_then(|d| {
                self.last_delay = d;
                let row = self.read_u16()?;
                self.partial_frame(row as usize * self.header.frame_width as usize)
            }),
            block::END_OF_FILE => {
                self.end_of_file = true;
                Ok(())
            }
            _ => Err(FormatError("VidFile: Invalid/Unknown block type encountered.".into())),
        };
        if read.is_err() {
            return Ok(()); // swallowed, the stream stays on this block
        }
        let audio = self.audio_buffer.ok_or_else(|| FormatError("VidFile: no audio block before this one.".into()))?;
        self.frame_delay = (audio.len() as f64 / VID_SAMPLE_RATE as f64).max(VID_MIN_FRAME_DELAY);
        self.stream_position = self.pos;
        self.current_block += 1;
        Ok(())
    }

    fn audio_start_frame(&mut self) -> Result<()> {
        self.read_u16()?;
        let playback_rate = self.read_byte()?;
        let n = self.read_u16()?;
        self.audio_buffer = Some(self.read_bytes(n as usize));
        if playback_rate != 166 {
            return Err(FormatError("VidFile: Unknown PlaybackRate encountered.".into()));
        }
        Ok(())
    }

    fn put_pixel(&mut self, pos: usize, index: u8) -> Result<()> {
        let d = pos * 4;
        if d >= self.frame_buffer.len() {
            return Err(FormatError("VidFile: frame buffer index out of range.".into()));
        }
        let s = index as usize * 4;
        self.frame_buffer[d..d + 4].copy_from_slice(&self.palette[s..s + 4]);
        Ok(())
    }

    fn full_frame(&mut self) -> Result<()> {
        let length = self.frame_buffer.len() / 4;
        let mut pos = 0;
        while pos < length {
            let input = self.read_byte()?;
            if input >= 0x80 {
                let index = self.read_byte()?;
                for _ in 0..input - 0x80 {
                    self.put_pixel(pos, index)?;
                    pos += 1;
                }
            } else if input == 0 {
                break;
            } else {
                for _ in 0..input {
                    let index = self.read_byte()?;
                    self.put_pixel(pos, index)?;
                    pos += 1;
                }
            }
        }
        Ok(())
    }

    fn partial_frame(&mut self, mut pos: usize) -> Result<()> {
        let length = self.frame_buffer.len() / 4;
        while pos < length {
            let input = self.read_byte()?;
            if input >= 0x80 {
                pos += (input - 0x80) as usize;
            } else if input == 0 {
                break;
            } else {
                for _ in 0..input {
                    let index = self.read_byte()?;
                    self.put_pixel(pos, index)?;
                    pos += 1;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_huge_frame_is_refused_not_allocated() {
        let mut h = b"VID".to_vec();
        h.extend_from_slice(&[0, 2, 1, 0, 0xff, 0xff, 0xff, 0xff, 0, 0, 14, 0, 2]);
        assert!(VidFile::open(&h).is_err());
        assert!(VidFile::open(&[]).unwrap().is_none());
    }
}
