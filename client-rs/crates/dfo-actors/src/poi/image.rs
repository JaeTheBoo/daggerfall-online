//! `src/poi/poiImage.js`: a POI texture known by its own header. The account service never decodes pixels; it reads
//! the header and refuses what is not PNG, JPEG or WebP, or is larger than a texture may be.

/// `POI_IMAGE_LIMITS`: a side in pixels, a file in bytes.
pub const POI_IMAGE_SIDE: u32 = 4096;
pub const POI_IMAGE_BYTES: usize = 16 * 1024 * 1024;

/// An image's format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageFormat {
    Png,
    Jpeg,
    Webp,
}

impl ImageFormat {
    /// The format's word (`png`, `jpeg`, `webp`).
    pub fn word(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpeg",
            Self::Webp => "webp",
        }
    }

    /// `POI_IMAGE_TYPES`: its media type.
    pub fn media_type(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
        }
    }
}

/// What the header says: the format and the size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageMeta {
    pub format: ImageFormat,
    pub w: u32,
    pub h: u32,
}

fn sig(b: &[u8], i: usize, s: &[u8]) -> bool {
    b.get(i..i + s.len()) == Some(s)
}

fn be16(b: &[u8], i: usize) -> u32 {
    u32::from(b[i]) << 8 | u32::from(b[i + 1])
}

fn le16(b: &[u8], i: usize) -> u32 {
    u32::from(b[i]) | u32::from(b[i + 1]) << 8
}

/// `poiImageMetaOf`: the image these bytes hold, or the error word (`too-many-bytes`, `not-an-image`, `jpeg`, `webp`,
/// `size`, `too-large`). PNG by its signature and IHDR; JPEG by its first start-of-frame marker; WebP by its VP8,
/// VP8L or VP8X chunk.
pub fn poi_image_meta_of(b: &[u8]) -> Result<ImageMeta, &'static str> {
    if b.len() > POI_IMAGE_BYTES {
        return Err("too-many-bytes");
    }
    let n = b.len();
    let (format, w, h) =
        if n >= 33 && sig(b, 0, &[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]) && sig(b, 12, b"IHDR") {
            let be32 = |i: usize| u32::from_be_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
            (ImageFormat::Png, be32(16), be32(20))
        } else if n >= 4 && b[0] == 0xff && b[1] == 0xd8 {
            // walk the markers to the first SOFn (C0-CF, but C4 DHT, C8 JPG and CC DAC are not frames)
            let mut i = 2;
            let mut got = None;
            while i + 9 < n {
                if b[i] != 0xff {
                    return Err("jpeg");
                }
                let m = b[i + 1];
                if m == 0xff {
                    i += 1;
                    continue;
                }
                if m == 0xd8 || m == 0x01 || (0xd0..=0xd7).contains(&m) {
                    i += 2;
                    continue;
                }
                let len = be16(b, i + 2) as usize;
                if len < 2 {
                    return Err("jpeg");
                }
                if (0xc0..=0xcf).contains(&m) && m != 0xc4 && m != 0xc8 && m != 0xcc {
                    got = Some((be16(b, i + 7), be16(b, i + 5)));
                    break;
                }
                if m == 0xda || m == 0xd9 {
                    return Err("jpeg"); // scan data or the end before any frame
                }
                i += 2 + len;
            }
            let (w, h) = got.ok_or("jpeg")?;
            (ImageFormat::Jpeg, w, h)
        } else if n >= 30 && sig(b, 0, b"RIFF") && sig(b, 8, b"WEBP") {
            match &b[12..16] {
                b"VP8 " => {
                    if !sig(b, 23, &[0x9d, 0x01, 0x2a]) {
                        return Err("webp");
                    }
                    (ImageFormat::Webp, le16(b, 26) & 0x3fff, le16(b, 28) & 0x3fff)
                }
                b"VP8L" => {
                    if b[20] != 0x2f {
                        return Err("webp");
                    }
                    let bits = u32::from_le_bytes([b[21], b[22], b[23], b[24]]);
                    (ImageFormat::Webp, (bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1)
                }
                b"VP8X" => {
                    let w = (u32::from(b[24]) | u32::from(b[25]) << 8 | u32::from(b[26]) << 16) + 1;
                    let h = (u32::from(b[27]) | u32::from(b[28]) << 8 | u32::from(b[29]) << 16) + 1;
                    (ImageFormat::Webp, w, h)
                }
                _ => return Err("webp"),
            }
        } else {
            return Err("not-an-image");
        };
    if w == 0 || h == 0 {
        return Err("size");
    }
    if w > POI_IMAGE_SIDE || h > POI_IMAGE_SIDE {
        return Err("too-large");
    }
    Ok(ImageMeta { format, w, h })
}
