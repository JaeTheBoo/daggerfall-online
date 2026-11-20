//! *.CIF and *.RCI files, ported from `src/formats/cifRciFile.js` (DFU's CifRciFile.cs). A CIF is a run of IMG
//! records; WEAPON*.CIF adds animation records; an RCI is a grid of fixed-size raw images (FACES.CIF is one too).
//!
//! Departure from the JS: frames decode on each [`CifRciFile::bitmap`] call instead of into a cache.

use crate::baseimage::{
    alloc, i16_at, read_img_file_header, read_rle_data, set_at, subarray, u16_at, DfBitmap, ImgFileHeader,
    RLE_COMPRESSED, UNCOMPRESSED,
};
use crate::palette::DfPalette;
use crate::{FormatError, Result};

/// DFU sizes its record array at 64. A weapon record of TotalSize 0 never moves the read head, so the 65th record
/// fails the load there; without this bound the walk would never end.
const MAX_WEAPON_RECORDS: usize = 64;

/// The fixed image size of an RCI-style file, by name.
fn rci_dimensions(file_name: &str) -> Option<(i16, i16)> {
    Some(match file_name {
        "FACES.CIF" | "CHLD00I0.RCI" | "TFAC00I0.RCI" => (64, 64),
        "BUTTONS.RCI" => (32, 16),
        "MPOP.RCI" => (17, 17),
        "NOTE.RCI" => (44, 9),
        "SPOP.RCI" => (22, 22),
        _ => return None,
    })
}

/// A weapon animation record's header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeaponAnimHeader {
    pub position: i64,
    pub width: u16,
    pub height: u16,
    pub last_frame_width: u16,
    pub x_offset: i16,
    pub last_frame_y_offset: i16,
    pub data_length: i16,
    /// 31 frame offsets from `position`; the non-zero ones count the frames.
    pub frame_data_offset_list: [u16; 31],
    pub total_size: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CifRecord {
    /// An IMG header; all zero for a weapon animation record, as DFU's default struct.
    pub header: ImgFileHeader,
    pub frame_count: u32,
    /// `Some` for a weapon animation record.
    pub anim: Option<WeaponAnimHeader>,
}

pub struct CifRciFile<'a> {
    bytes: &'a [u8],
    file_name: String,
    records: Vec<CifRecord>,
    pub palette: DfPalette,
}

fn image_record(header: ImgFileHeader) -> CifRecord {
    CifRecord { header, frame_count: 1, anim: None }
}

impl<'a> CifRciFile<'a> {
    /// Loads a CIF or RCI file; `file_name` routes RCI and weapon files. Fails where the JS `load` answers false.
    pub fn load(bytes: &'a [u8], file_name: &str, palette: Option<DfPalette>) -> Result<Self> {
        let upper = file_name.to_ascii_uppercase();
        if !upper.ends_with(".CIF") && !upper.ends_with(".RCI") {
            return Err(FormatError(format!("{file_name} is not a CIF or RCI file.")));
        }
        let mut f =
            Self { bytes, file_name: file_name.to_string(), records: Vec::new(), palette: palette.unwrap_or_default() };
        if file_name.ends_with(".RCI") || file_name == "FACES.CIF" {
            f.read_rci();
        } else if file_name.contains("WEAPO") {
            f.read_weapon_cif()?;
        } else {
            let mut pos = 0i64;
            loop {
                let header = read_img_file_header(bytes, pos)?;
                pos = header.data_position + header.pixel_data_length as i64;
                f.records.push(image_record(header));
                if pos >= bytes.len() as i64 {
                    break;
                }
            }
        }
        Ok(f)
    }

    fn read_rci(&mut self) {
        let Some((w, h)) = rci_dimensions(&self.file_name) else { return };
        let size = w as i64 * h as i64;
        for i in 0..self.bytes.len() as i64 / size {
            let pos = i * size;
            self.records.push(image_record(ImgFileHeader {
                position: pos,
                width: w,
                height: h,
                compression: UNCOMPRESSED,
                pixel_data_length: size as u16,
                data_position: pos,
                ..Default::default()
            }));
        }
    }

    fn read_weapon_cif(&mut self) -> Result<()> {
        let b = self.bytes;
        let mut pos = 0i64;
        // the "wielding" image first, except in WEAPON09.CIF (the bow)
        if self.file_name != "WEAPON09.CIF" {
            let header = read_img_file_header(b, pos)?;
            pos = header.data_position + header.pixel_data_length as i64;
            self.records.push(image_record(header));
        }
        loop {
            if self.records.len() >= MAX_WEAPON_RECORDS {
                return Err(FormatError("CifRciFile: record overflow".into()));
            }
            let position = pos;
            let mut anim = WeaponAnimHeader {
                position,
                width: u16_at(b, pos)?,
                height: u16_at(b, pos + 2)?,
                last_frame_width: u16_at(b, pos + 4)?,
                x_offset: i16_at(b, pos + 6)?,
                last_frame_y_offset: i16_at(b, pos + 8)?,
                data_length: i16_at(b, pos + 10)?,
                frame_data_offset_list: [0; 31],
                total_size: 0,
            };
            pos += 12;
            for slot in &mut anim.frame_data_offset_list {
                *slot = u16_at(b, pos)?;
                pos += 2;
            }
            anim.total_size = u16_at(b, pos)?;
            let frame_count = anim.frame_data_offset_list.iter().filter(|&&o| o != 0).count() as u32;
            pos = position + anim.total_size as i64;
            self.records.push(CifRecord { header: ImgFileHeader::default(), frame_count, anim: Some(anim) });
            if pos >= b.len() as i64 {
                return Ok(());
            }
        }
    }

    pub fn file_name(&self) -> &str {
        &self.file_name
    }
    /// Always ART_PAL.COL.
    pub fn palette_name(&self) -> &'static str {
        "ART_PAL.COL"
    }
    pub fn description(&self) -> &'static str {
        if self.file_name.ends_with(".CIF") {
            "CIF File"
        } else if self.file_name.ends_with(".RCI") {
            "RCI File"
        } else {
            "Unknown"
        }
    }
    pub fn records(&self) -> &[CifRecord] {
        &self.records
    }
    pub fn record_count(&self) -> usize {
        self.records.len()
    }

    fn record(&self, record: i32) -> Option<&CifRecord> {
        usize::try_from(record).ok().and_then(|r| self.records.get(r))
    }

    /// Frames in a record, or 0 for a bad one.
    pub fn frame_count(&self, record: i32) -> i32 {
        self.record(record).map_or(0, |r| r.frame_count as i32)
    }

    /// `(width, height)`: the animation's size for a record of several frames, else the IMG header's.
    pub fn size(&self, record: i32) -> (i32, i32) {
        match self.record(record) {
            None => (0, 0),
            Some(CifRecord { frame_count, anim: Some(a), .. }) if *frame_count > 1 => (a.width as i32, a.height as i32),
            Some(r) => (r.header.width as i32, r.header.height as i32),
        }
    }

    /// `(x, y)` offset; (0, 0) for an animated record.
    pub fn offset(&self, record: i32) -> (i16, i16) {
        match self.record(record) {
            Some(r) if r.frame_count <= 1 => (r.header.x_offset, r.header.y_offset),
            _ => (0, 0),
        }
    }

    /// One frame's indexed pixels. `Ok(None)` where the JS answers an empty bitmap; `Err` where it throws.
    pub fn bitmap(&self, record: i32, frame: i32) -> Result<Option<DfBitmap>> {
        if frame < 0 || frame >= self.frame_count(record) {
            return Ok(None);
        }
        let rec = &self.records[record as usize];
        let b = self.bytes;
        if let Some(a) = &rec.anim {
            let (w, h) = (a.width as i64, a.height as i64);
            let mut data = alloc(w * h)?;
            read_rle_data(b, a.position + a.frame_data_offset_list[frame as usize] as i64, w * h, &mut data, 0);
            return Ok(Some(DfBitmap { width: w as i32, height: h as i32, data }));
        }
        let h = &rec.header;
        let data = match h.compression {
            RLE_COMPRESSED => {
                let len = h.width as i64 * h.height as i64;
                let mut data = alloc(len)?;
                read_rle_data(b, h.data_position, len, &mut data, 0);
                data
            }
            UNCOMPRESSED => {
                let mut data = vec![0; h.pixel_data_length as usize];
                set_at(&mut data, subarray(b, h.data_position, h.data_position + h.pixel_data_length as i64), 0)?;
                data
            }
            _ => return Ok(None),
        };
        Ok(Some(DfBitmap { width: h.width as i32, height: h.height as i32, data }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rci_grid_and_weapon_overflow() {
        let f = CifRciFile::load(&[1u8; 17 * 17 * 3 + 5], "MPOP.RCI", None).unwrap();
        assert_eq!(f.record_count(), 3);
        assert_eq!(f.bitmap(2, 0).unwrap().unwrap().data.len(), 289);
        assert_eq!(CifRciFile::load(&[0; 9], "OTHER.RCI", None).unwrap().record_count(), 0);
        // the bow file of all-zero records: TotalSize 0 never advances, so the 65th record fails the load
        assert!(CifRciFile::load(&[0u8; 100], "WEAPON09.CIF", None).is_err());
        assert!(CifRciFile::load(&[0u8; 100], "X.IMG", None).is_err());
    }
}
