//! FLIC animations (*.FLC, and the chargen *.CEL files), ported from `src/formats/flcFile.js` (DFU's FlcFile.cs).
//!
//! A 128-byte header, then NumOfFrames + 1 frame headers (the last is the ring frame that loops back), each with
//! sub-chunks. The shipped files use COLOR_256, DELTA_FLC, BYTE_RUN and PSTAMP; COLOR_64 and DELTA_FLI are ported
//! too. DFU's behaviour is kept: the frame buffer is bottom-up (FLIC row 0 is the buffer's last row; [`FlcFile::frame`]
//! answers top-down), the frame after the last wraps to 1, and an unknown chunk's skip is an absolute position
//! applied as a relative one. Palette entries and pixels are packed RGBA words (`r | g << 8 | b << 16 | a << 24`).
//!
//! Departure: a read past the end of the file is an Err for every width; the JS throws for 16- and 32-bit reads but
//! reads a missing byte as undefined.

use crate::{FormatError, Result};
use serde::Serialize;

const FRAME_HEADER_SIZE: i64 = 16;
const CHUNK_HEADER_SIZE: i64 = 6;

pub const FLIC_FORMAT_FLI: i16 = -20719;
pub const FLIC_FORMAT_FLIC: i16 = -20718;
/// The frame-delay divisor DFU uses for every file (its FLI constant is never read).
pub const CINEMATIC_SPEED_FLIC: f64 = 1000.0;

pub mod chunk {
    pub const NONE: i16 = 0;
    pub const COLOR_256: i16 = 4;
    pub const DELTA_FLC: i16 = 7;
    pub const COLOR_64: i16 = 11;
    pub const DELTA_FLI: i16 = 12;
    pub const BYTE_RUN: i16 = 15;
    pub const PSTAMP: i16 = 18;
    /// Every ChunkType value; a frame or chunk header with any other type is refused.
    pub const ALL: &[i16] = &[
        0, 3, 4, 7, 11, 12, 13, 15, 16, 18, 25, 26, 27, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, -3600,
        -3590,
    ];
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FlcHeader {
    pub file_size: i32,
    #[serde(rename = "fileID")]
    pub file_id: i16,
    pub num_of_frames: i16,
    pub width: i16,
    pub height: i16,
    pub pixel_depth: i16,
    pub flags: i16,
    pub frame_delay: i32,
    pub date_created: i32,
    #[serde(rename = "creatorSN")]
    pub creator_sn: i32,
    pub last_update: i32,
    #[serde(rename = "updaterSN")]
    pub updater_sn: i32,
    pub x_aspect: i16,
    pub y_aspect: i16,
    pub ext_flags: i16,
    pub key_frames: i16,
    pub total_frames: i16,
    pub req_memory: i32,
    pub max_regions: i16,
    pub transp_levels: i16,
    pub frame1_offset: i32,
    pub frame2_offset: i32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameHeader {
    pub pos_in_file: i64,
    pub size: i32,
    #[serde(rename = "type")]
    pub kind: i16,
    pub num_sub_chunks: i16,
}

const fn rgba(r: u32, g: u32, b: u32, a: u32) -> u32 {
    (a << 24) | (b << 16) | (g << 8) | r
}

#[derive(Debug, Clone)]
pub struct FlcFile<'a> {
    bytes: &'a [u8],
    pos: i64,
    pub header: FlcHeader,
    pub frame_headers: Vec<FrameHeader>,
    pub palette: Vec<u32>,
    /// width * height, bottom-up.
    pub frame_buffer: Vec<u32>,
    pub current_frame: i32,
    pub color_count: usize,
    /// Seconds.
    pub frame_delay: f64,
    pub flic_type: i16,
    pub ready_to_play: bool,
    /// When set before decoding, a palette entry with this RGB becomes fully transparent.
    pub transparency: Option<(u32, u32, u32)>,
}

fn range() -> FormatError {
    FormatError("FlcFile: frame buffer index out of range.".into())
}

impl<'a> FlcFile<'a> {
    /// `load(bytes, name)`: `Ok(None)` for a name that is not .FLC or .CEL (an empty name passes). `ready_to_play` is
    /// false when a frame header has an unknown type. Err where the JS throws.
    pub fn load(bytes: &'a [u8], name: &str) -> Result<Option<Self>> {
        let up = name.to_uppercase();
        if !name.is_empty() && !up.ends_with(".FLC") && !up.ends_with(".CEL") {
            return Ok(None);
        }
        let mut f = Self {
            bytes,
            pos: 0,
            header: FlcHeader::default(),
            frame_headers: Vec::new(),
            palette: Vec::new(),
            frame_buffer: Vec::new(),
            current_frame: 0,
            color_count: 0,
            frame_delay: 0.0,
            flic_type: 0,
            ready_to_play: false,
            transparency: None,
        };
        f.read_header()?;
        f.flic_type = f.header.file_id;
        let depth = u32::try_from(f.header.pixel_depth).ok().filter(|&d| d <= 24);
        f.color_count = 1usize << depth.ok_or_else(|| FormatError("FlcFile: Invalid typed array length".into()))?;
        f.palette = vec![0; f.color_count];
        let size = f.header.width as i64 * f.header.height as i64;
        f.frame_buffer =
            vec![0; usize::try_from(size).map_err(|_| FormatError("FlcFile: Invalid typed array length".into()))?];
        f.frame_headers = vec![FrameHeader::default(); (f.header.num_of_frames as i64 + 1).max(0) as usize];
        if !f.read_frame_headers()? {
            return Ok(Some(f));
        }
        f.ready_to_play = true;
        f.frame_delay = f.header.frame_delay as f64 / CINEMATIC_SPEED_FLIC;
        f.buffer_next_frame(-1)?;
        Ok(Some(f))
    }

    pub fn width(&self) -> i16 {
        self.header.width
    }
    pub fn height(&self) -> i16 {
        self.header.height
    }

    fn take<const N: usize>(&mut self) -> Result<[u8; N]> {
        let s = usize::try_from(self.pos).ok().filter(|&s| s + N <= self.bytes.len());
        let s =
            s.ok_or_else(|| FormatError(format!("FlcFile: Offset {} is outside the bounds of the file.", self.pos)))?;
        self.pos += N as i64;
        Ok(self.bytes[s..s + N].try_into().unwrap())
    }
    fn u8(&mut self) -> Result<u8> {
        Ok(self.take::<1>()?[0])
    }
    fn i8(&mut self) -> Result<i8> {
        Ok(self.take::<1>()?[0] as i8)
    }
    fn u16(&mut self) -> Result<u16> {
        self.take().map(u16::from_le_bytes)
    }
    fn i16(&mut self) -> Result<i16> {
        self.take().map(i16::from_le_bytes)
    }
    fn i32(&mut self) -> Result<i32> {
        self.take().map(i32::from_le_bytes)
    }

    fn read_header(&mut self) -> Result<()> {
        let mut h = FlcHeader {
            file_size: self.i32()?,
            file_id: self.i16()?,
            num_of_frames: self.i16()?,
            width: self.i16()?,
            height: self.i16()?,
            pixel_depth: self.i16()?,
            flags: self.i16()?,
            frame_delay: self.i32()?,
            ..Default::default()
        };
        self.pos += 2;
        h.date_created = self.i32()?;
        h.creator_sn = self.i32()?;
        h.last_update = self.i32()?;
        h.updater_sn = self.i32()?;
        h.x_aspect = self.i16()?;
        h.y_aspect = self.i16()?;
        h.ext_flags = self.i16()?;
        h.key_frames = self.i16()?;
        h.total_frames = self.i16()?;
        h.req_memory = self.i32()?;
        h.max_regions = self.i16()?;
        h.transp_levels = self.i16()?;
        self.pos += 24;
        h.frame1_offset = self.i32()?;
        h.frame2_offset = self.i32()?;
        self.pos += 40;
        if h.file_id == FLIC_FORMAT_FLIC {
            self.pos = h.frame1_offset as i64;
        }
        self.header = h;
        Ok(())
    }

    fn read_frame_headers(&mut self) -> Result<bool> {
        for i in 0..self.frame_headers.len() {
            let pos_in_file = self.pos;
            let fh = FrameHeader { pos_in_file, size: self.i32()?, kind: self.i16()?, num_sub_chunks: self.i16()? };
            self.pos += 8;
            if !chunk::ALL.contains(&fh.kind) {
                return Ok(false);
            }
            self.frame_headers[i] = fh;
            // The ring frame's size runs past the file: no room to seek past it ends the walk.
            if self.pos + fh.size as i64 - FRAME_HEADER_SIZE < self.bytes.len() as i64 {
                self.pos += fh.size as i64 - FRAME_HEADER_SIZE;
            } else {
                break;
            }
        }
        Ok(true)
    }

    /// Decodes one frame into the frame buffer and advances `current_frame`: `frame_num` when it is in range, else the
    /// current one. `Ok(false)` for an unknown chunk type or a skip past the end of the file.
    pub fn buffer_next_frame(&mut self, frame_num: i32) -> Result<bool> {
        if !self.ready_to_play {
            return Ok(false);
        }
        let last = self.header.num_of_frames as i32;
        let mut n = if (0..=last).contains(&frame_num) { frame_num } else { self.current_frame };
        let fh = *usize::try_from(n)
            .ok()
            .and_then(|i| self.frame_headers.get(i))
            .ok_or_else(|| FormatError("FlcFile: no such frame header.".into()))?;
        self.pos = fh.pos_in_file + FRAME_HEADER_SIZE;
        for _ in 0..fh.num_sub_chunks.max(0) {
            let size = self.i32()? as i64;
            let kind = self.i16()?;
            if !chunk::ALL.contains(&kind) {
                return Ok(false);
            }
            match kind {
                chunk::COLOR_256 => self.decode_color(1)?,
                chunk::COLOR_64 => self.decode_color(4)?,
                chunk::DELTA_FLC => self.decode_delta_flc()?,
                chunk::DELTA_FLI => self.decode_delta_fli()?,
                chunk::BYTE_RUN => self.decode_byte_run()?,
                chunk::PSTAMP => self.pos += size - CHUNK_HEADER_SIZE,
                _ => {
                    let skip = self.pos + size - CHUNK_HEADER_SIZE;
                    if skip > self.header.file_size as i64 {
                        self.ready_to_play = false;
                        return Ok(false);
                    }
                    self.pos += skip;
                }
            }
        }
        n += 1;
        self.current_frame = if n <= last { n } else { 1 };
        Ok(true)
    }

    fn decode_color(&mut self, scale: u32) -> Result<()> {
        let packets = self.i16()?;
        let mut index = 0usize;
        for _ in 0..packets.max(0) {
            self.pos += self.u8()? as i64 * 3;
            let mut count = self.u8()? as usize;
            if count == 0 {
                count = 256;
            }
            for _ in 0..count {
                let (r, g, b) = (self.u8()? as u32 * scale, self.u8()? as u32 * scale, self.u8()? as u32 * scale);
                let color = match self.transparency {
                    Some(t) if t == (r, g, b) => 0,
                    _ => rgba(r & 0xff, g & 0xff, b & 0xff, 255),
                };
                *self
                    .palette
                    .get_mut(index)
                    .ok_or_else(|| FormatError("FlcFile: palette index out of range.".into()))? = color;
                index += 1;
            }
        }
        Ok(())
    }

    fn decode_byte_run(&mut self) -> Result<()> {
        for y in 0..self.header.height.max(0) as i64 {
            self.u8()?;
            let mut x = 0i64;
            while x < self.header.width as i64 {
                let size_type = self.i8()? as i64;
                if size_type < 0 {
                    self.copy_seg(x, y, -size_type)?;
                } else if size_type > 0 {
                    self.repeat_one(x, y, size_type)?;
                }
                x += size_type.abs();
            }
        }
        Ok(())
    }

    fn decode_delta_flc(&mut self) -> Result<()> {
        let lines = self.u16()?;
        let (mut y, mut packets) = (0i64, 0i64);
        for _ in 0..lines {
            loop {
                let opcode = self.i16()? as i32;
                if opcode & (1 << 15) != 0 {
                    if opcode & (1 << 14) != 0 {
                        y += opcode.abs() as i64; // DFU's Math.Abs, kept
                    } else {
                        break;
                    }
                } else if opcode & (1 << 14) == 0 {
                    packets = opcode as i64;
                    break;
                }
            }
            let mut x = 0i64;
            for _ in 0..packets {
                x += self.u8()? as i64;
                let size_type = self.i8()? as i64;
                if size_type > 0 {
                    self.copy_two_seg(x, y, size_type)?;
                } else if size_type < 0 {
                    self.repeat_two(x, y, -size_type)?;
                }
                x += size_type.abs() * 2;
            }
            y += 1;
        }
        Ok(())
    }

    fn decode_delta_fli(&mut self) -> Result<()> {
        let first = self.i16()? as i64;
        let lines = self.i16()? as i64;
        for y in first..lines {
            let packets = self.u8()?;
            let mut x = 0i64;
            for _ in 0..packets {
                x += self.u8()? as i64;
                let size_type = self.i8()? as i64;
                if size_type > 0 {
                    self.copy_seg(x, y, size_type)?;
                } else if size_type < 0 {
                    self.repeat_one(x, y, -size_type)?;
                }
                x += size_type.abs();
            }
        }
        Ok(())
    }

    /// The bottom-up address.
    fn at(&self, x: i64, y: i64) -> i64 {
        let (w, h) = (self.header.width as i64, self.header.height as i64);
        x + (h - 1) * w - y * w
    }

    fn pal(&self, i: u8) -> Result<u32> {
        self.palette.get(i as usize).copied().ok_or_else(|| FormatError("FlcFile: palette index out of range.".into()))
    }

    fn put(&mut self, pos: i64, color: u32) -> Result<()> {
        *usize::try_from(pos).ok().and_then(|p| self.frame_buffer.get_mut(p)).ok_or_else(range)? = color;
        Ok(())
    }

    fn copy_seg(&mut self, x: i64, y: i64, count: i64) -> Result<()> {
        let start = self.at(x, y);
        for pos in start..start + count {
            let i = self.u8()?;
            let c = self.pal(i)?;
            self.put(pos, c)?;
        }
        Ok(())
    }

    fn repeat_one(&mut self, x: i64, y: i64, count: i64) -> Result<()> {
        let i = self.u8()?;
        let c = self.pal(i)?;
        let start = self.at(x, y);
        for pos in start..start + count {
            self.put(pos, c)?;
        }
        Ok(())
    }

    fn repeat_two(&mut self, x: i64, y: i64, count: i64) -> Result<()> {
        let (i1, i2) = (self.u8()?, self.u8()?);
        let (c1, c2) = (self.pal(i1)?, self.pal(i2)?);
        let mut pos = self.at(x, y);
        for _ in 0..count {
            self.put(pos, c1)?;
            self.put(pos + 1, c2)?;
            pos += 2;
        }
        Ok(())
    }

    fn copy_two_seg(&mut self, x: i64, y: i64, count: i64) -> Result<()> {
        let mut pos = self.at(x, y);
        for _ in 0..count {
            let i = self.u8()?;
            let c = self.pal(i)?;
            self.put(pos, c)?;
            let i = self.u8()?;
            let c = self.pal(i)?;
            self.put(pos + 1, c)?;
            pos += 2;
        }
        Ok(())
    }

    /// The frame top-down (`flip`) or as stored, bottom-up.
    pub fn frame(&self, flip: bool) -> Vec<u32> {
        if !flip {
            return self.frame_buffer.clone();
        }
        let w = self.header.width.max(0) as usize;
        if w == 0 {
            return Vec::new();
        }
        self.frame_buffer.chunks(w).rev().flatten().copied().collect()
    }
}
