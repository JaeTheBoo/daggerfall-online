//! The classic dial pictures, ported from `src/ui/dialClassicArt.js`: the quick dial's four doors in Daggerfall's own
//! art, read out of the player's ARENA2 when the dial rises. SKILLS is the player's face (the race's head at the
//! chosen face, or the curse's head), MAGIC, ITEMS and MAP are the spellbook star, the sack and the scroll cut off the
//! classic HUD bar (MAIN00I0.IMG) along their own outlines. The bar icons are drawn at four screen pixels to each of
//! theirs, a face at three, fitted down to [`CLASSIC_FACE_MAX`] when longer.
//!
//! The doors wear the pictures through [`crate::pixel_dial::DialEntry::art`]; a picture that cannot be read is left
//! out and that door keeps its word.

use dfo_assets::baseimage::DfBitmap;
use dfo_assets::cifrci::CifRciFile;
use dfo_assets::img::ImgFile;
use dfo_assets::palette::DfPalette;
use dfo_ui::image::{bitmap_rgba, UiImage};
use dfo_ui_social::chargen_art::{face_cif_name, RACES};

/// The bar the three icons are cut from.
pub const CLASSIC_BAR_FILE: &str = "MAIN00I0.IMG";

/// One bar icon: its name, its box on the bar `[x, y, w, h]`, and its pixels' `[from, to)` spans along each row of
/// the box, left to right (the icon and its dark outline, the stone left out).
pub struct DialIcon {
    pub name: &'static str,
    pub bx: [usize; 4],
    pub rows: &'static [&'static str],
}

pub const CLASSIC_DIAL: [DialIcon; 3] = [
    DialIcon {
        name: "magic",
        bx: [97, 2, 21, 20],
        rows: &[
            "10-11",
            "9-12",
            "9-12",
            "4-7 8-12 14-16",
            "4-7 8-12 13-17",
            "3-17",
            "4-16",
            "5-15",
            "1-20",
            "0-21",
            "0-20",
            "1-18",
            "5-15",
            "4-17",
            "4-17",
            "3-12 13-16",
            "4-6 8-12 14-15",
            "8-12",
            "8-11",
            "9-10",
        ],
    },
    DialIcon {
        name: "items",
        bx: [184, 2, 34, 20],
        rows: &[
            "27-29",
            "25-31",
            "24-32",
            "23-33",
            "9-11 22-34",
            "6-12 13-20 22-34",
            "3-21 22-33",
            "2-32",
            "1-29",
            "1-30",
            "0-31",
            "0-31",
            "1-32",
            "3-32",
            "7-32",
            "9-10 11-31",
            "12-31",
            "15-17 19-30",
            "19-31",
            "20-30",
        ],
    },
    DialIcon {
        name: "map",
        bx: [193, 25, 22, 19],
        rows: &[
            "16-18 20-21",
            "1-21",
            "0-21",
            "0-21",
            "1-20",
            "2-20",
            "2-20",
            "2-20",
            "2-20",
            "2-20",
            "2-20",
            "2-20",
            "2-20",
            "2-20",
            "1-20",
            "0-21",
            "0-22",
            "0-22",
            "1-21",
        ],
    },
];

/// Screen pixels to each of a bar icon's own, and to each of a face's; the longest side a face is drawn at.
pub const CLASSIC_ICON_SCALE: f64 = 4.0;
pub const CLASSIC_FACE_SCALE: f64 = 3.0;
pub const CLASSIC_FACE_MAX: f64 = 108.0;
/// The picture a Morrowind head is taken at: twice the longest side a face is drawn at.
pub const HEAD_DIAL_PX: f64 = CLASSIC_FACE_MAX * 2.0;

/// One door's picture: its pixels, the screen pixels to each of its own, and whether it is drawn smooth.
#[derive(Debug, Clone, PartialEq)]
pub struct DialPicture {
    pub image: UiImage,
    pub scale: f64,
    pub smooth: bool,
}

impl DialPicture {
    /// The size it is drawn at (`--dial-classic-w-*`, `-h-*`).
    pub fn drawn(&self) -> (f64, f64) {
        ((self.image.width as f64 * self.scale).round(), (self.image.height as f64 * self.scale).round())
    }
}

/// The four doors' pictures; `None` keeps that door's word.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClassicDialArt {
    pub skills: Option<DialPicture>,
    pub magic: Option<DialPicture>,
    pub items: Option<DialPicture>,
    pub map: Option<DialPicture>,
}

impl ClassicDialArt {
    /// A door's picture by its name (`skills`, `magic`, `items`, `map`).
    pub fn get(&self, name: &str) -> Option<&DialPicture> {
        match name {
            "skills" => self.skills.as_ref(),
            "magic" => self.magic.as_ref(),
            "items" => self.items.as_ref(),
            "map" => self.map.as_ref(),
            _ => None,
        }
    }
}

/// A face's scale: three, unless its longer painted side would pass [`CLASSIC_FACE_MAX`]; then fitted to it.
pub fn face_scale(w: f64, h: f64) -> f64 {
    CLASSIC_FACE_SCALE.min(CLASSIC_FACE_MAX / w.max(h).max(1.0))
}

/// The painted box of a palette bitmap (every pixel not `clear`) `[x, y, w, h]`, or `None` for an empty one.
pub fn painted_box(bmp: &DfBitmap, clear: u8) -> Option<[usize; 4]> {
    let w = bmp.width.max(0) as usize;
    bounds(w, bmp.height.max(0) as usize, |i| bmp.data.get(i).is_some_and(|&p| p != clear))
}

/// The painted box of an RGBA picture (every pixel not clear), or `None` for an empty one.
pub fn alpha_box(img: &UiImage) -> Option<[usize; 4]> {
    bounds(img.width as usize, img.height as usize, |i| img.rgba.get(i * 4 + 3).is_some_and(|&a| a != 0))
}

fn bounds(w: usize, h: usize, painted: impl Fn(usize) -> bool) -> Option<[usize; 4]> {
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
    let mut any = false;
    for y in 0..h {
        for x in 0..w {
            if painted(y * w + x) {
                (x0, y0, x1, y1, any) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y), true);
            }
        }
    }
    any.then(|| [x0, y0, x1 - x0 + 1, y1 - y0 + 1])
}

/// A row's spans, read.
pub fn spans_of(row: &str) -> Vec<(usize, usize)> {
    row.split(' ')
        .filter_map(|sp| {
            let (a, b) = sp.split_once('-')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .collect()
}

/// `[x, y, w, h]` of an RGBA picture, copied out.
fn crop(img: &UiImage, [bx, by, bw, bh]: [usize; 4]) -> UiImage {
    let mut rgba = Vec::with_capacity(bw * bh * 4);
    for y in by..by + bh {
        let at = (y * img.width as usize + bx) * 4;
        rgba.extend_from_slice(&img.rgba[at..at + bw * 4]);
    }
    UiImage { width: bw as u32, height: bh as u32, rgba }
}

/// One bar icon cut off `bar` (the bar's palette-index bitmap): an RGBA picture of its box, every pixel outside
/// the icon's spans clear, and the bar's own clear index too.
pub fn cut_bar_icon(bar: &DfBitmap, palette: &DfPalette, icon: &DialIcon) -> DialPicture {
    let [bx, by, bw, bh] = icon.bx;
    let mut rgba = vec![0u8; bw * bh * 4];
    for (y, row) in icon.rows.iter().enumerate() {
        for (a, b) in spans_of(row) {
            for x in a..b {
                let idx = bar.data.get((by + y) * bar.width.max(0) as usize + bx + x).copied().unwrap_or(0);
                if idx == 0 {
                    continue;
                }
                let [r, g, bl] = palette.get(idx);
                rgba[(y * bw + x) * 4..(y * bw + x) * 4 + 4].copy_from_slice(&[r, g, bl, 255]);
            }
        }
    }
    DialPicture {
        image: UiImage { width: bw as u32, height: bh as u32, rgba },
        scale: CLASSIC_ICON_SCALE,
        smooth: false,
    }
}

/// The curse whose head the player wears, if any (src/systems/vampirism.js `racialOverrideHeadArt`; whether the curse
/// is live and transformed is the world's to say).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadCurse {
    None,
    Werewolf,
    Wereboar,
    Vampire,
}

/// A head picture: its file and record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaceSource {
    pub file: String,
    pub record: i32,
}

/// `faceSourceOf`: the curse's head first, else the race's heads at the chosen face. `race` the race's key
/// (`Breton`, `DarkElf`, ...); an unknown one reads as a Breton.
pub fn face_source_of(race: &str, female: bool, face_index: i32, curse: HeadCurse) -> FaceSource {
    let r = RACES.iter().find(|r| r.key == race).copied().unwrap_or(RACES[0]);
    let (file, record) = match curse {
        HeadCurse::Wereboar => ("WERE00I0.IMG".to_string(), 0),
        HeadCurse::Werewolf => ("WERE01I0.IMG".to_string(), 0),
        HeadCurse::Vampire => ("VAMP00I0.CIF".to_string(), if female { 0 } else { 8 } + r.id as i32 - 1),
        HeadCurse::None => (face_cif_name(r, female), face_index.max(0)),
    };
    FaceSource { file, record }
}

/// `headDialPicture`: a Morrowind head's picture as the SKILLS door wears it, trimmed to its painted pixels, drawn
/// at `CLASSIC_FACE_MAX / HEAD_DIAL_PX` of its own, smooth; `None` for an empty one.
pub fn head_dial_picture(img: &UiImage) -> Option<DialPicture> {
    let b = alpha_box(img)?;
    Some(DialPicture { image: crop(img, b), scale: CLASSIC_FACE_MAX / HEAD_DIAL_PX, smooth: true })
}

/// The face picture of `face`, trimmed to its painted pixels.
fn face_picture(read: &dyn Fn(&str) -> Option<Vec<u8>>, palette: &DfPalette, face: &FaceSource) -> Option<DialPicture> {
    let bytes = read(&face.file)?;
    let bmp = if face.file.ends_with(".IMG") {
        ImgFile::load(&bytes, &face.file, Some(palette.clone())).ok()?.bitmap(0, 0).cloned()?
    } else {
        CifRciFile::load(&bytes, &face.file, Some(palette.clone())).ok()?.bitmap(face.record, 0).ok()??
    };
    let b = painted_box(&bmp, 0)?;
    let image = crop(&bitmap_rgba(&bmp, palette, Some(0)), b);
    let scale = face_scale(image.width as f64, image.height as f64);
    Some(DialPicture { image, scale, smooth: false })
}

/// `readClassicDial`: the four pictures. `read` the data door (an ARENA2 file's bytes by name), `palette` the game's,
/// `face` the player's head, `head` the player's Morrowind head picture when one is drawn (it wins over the face).
pub fn read_classic_dial(
    read: &dyn Fn(&str) -> Option<Vec<u8>>,
    palette: &DfPalette,
    face: &FaceSource,
    head: Option<&UiImage>,
) -> ClassicDialArt {
    let mut out = ClassicDialArt::default();
    let bar = read(CLASSIC_BAR_FILE)
        .and_then(|b| ImgFile::load(&b, CLASSIC_BAR_FILE, Some(palette.clone())).ok())
        .and_then(|f| f.bitmap(0, 0).cloned());
    if let Some(bar) = bar {
        let [m, i, p] = &CLASSIC_DIAL;
        out.magic = Some(cut_bar_icon(&bar, palette, m));
        out.items = Some(cut_bar_icon(&bar, palette, i));
        out.map = Some(cut_bar_icon(&bar, palette, p));
    }
    out.skills = head.and_then(head_dial_picture).or_else(|| face_picture(read, palette, face));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faces_draw_at_three_unless_too_long() {
        assert_eq!(face_scale(30.0, 29.0), 3.0);
        assert_eq!(face_scale(54.0, 20.0), 2.0);
        assert_eq!(face_scale(0.0, 0.0), 3.0);
    }

    #[test]
    fn spans_read_and_boxes_trim() {
        assert_eq!(spans_of("4-7 8-12 14-16"), vec![(4, 7), (8, 12), (14, 16)]);
        assert!(spans_of("").is_empty());
        let bmp = DfBitmap { width: 4, height: 3, data: vec![0, 0, 0, 0, 0, 5, 6, 0, 0, 0, 7, 0] };
        assert_eq!(painted_box(&bmp, 0), Some([1, 1, 2, 2]));
        assert_eq!(painted_box(&DfBitmap { width: 2, height: 1, data: vec![0, 0] }, 0), None);
    }

    #[test]
    fn every_icon_row_fits_its_box() {
        for icon in &CLASSIC_DIAL {
            assert_eq!(icon.rows.len(), icon.bx[3], "{}", icon.name);
            for row in icon.rows {
                assert!(spans_of(row).iter().all(|&(a, b)| a < b && b <= icon.bx[2]), "{} {row}", icon.name);
            }
        }
    }

    #[test]
    fn the_icon_keeps_only_its_spans() {
        let mut pal = DfPalette::new();
        pal.set(9, 10, 20, 30);
        let bar = DfBitmap { width: 320, height: 46, data: vec![9; 320 * 46] };
        let p = cut_bar_icon(&bar, &pal, &CLASSIC_DIAL[0]);
        assert_eq!((p.image.width, p.image.height, p.scale), (21, 20, 4.0));
        // row 0 is "10-11": only x = 10 painted
        assert_eq!(&p.image.rgba[10 * 4..10 * 4 + 4], &[10, 20, 30, 255]);
        assert_eq!(p.image.rgba[9 * 4 + 3], 0);
        assert_eq!(p.drawn(), (84.0, 80.0));
    }

    #[test]
    fn the_curse_head_wins() {
        let f = |c| face_source_of("Nord", true, 4, c);
        assert_eq!(f(HeadCurse::None), FaceSource { file: "FACE12I0.CIF".into(), record: 4 });
        assert_eq!(f(HeadCurse::Vampire), FaceSource { file: "VAMP00I0.CIF".into(), record: 2 });
        assert_eq!(face_source_of("Nord", false, 4, HeadCurse::Vampire).record, 10);
        assert_eq!(f(HeadCurse::Wereboar).file, "WERE00I0.IMG");
        assert_eq!(f(HeadCurse::Werewolf).file, "WERE01I0.IMG");
        assert_eq!(face_source_of("Nobody", false, -2, HeadCurse::None).file, "FACE00I0.CIF");
    }

    #[test]
    fn a_morrowind_head_is_trimmed_and_smooth() {
        let mut rgba = vec![0u8; 4 * 4 * 4];
        rgba[(5 * 4) + 3] = 255; // (1, 1)
        rgba[(10 * 4) + 3] = 255; // (2, 2)
        let p = head_dial_picture(&UiImage { width: 4, height: 4, rgba }).unwrap();
        assert_eq!((p.image.width, p.image.height, p.scale, p.smooth), (2, 2, 0.5, true));
        assert!(head_dial_picture(&UiImage { width: 1, height: 1, rgba: vec![0; 4] }).is_none());
    }
}
