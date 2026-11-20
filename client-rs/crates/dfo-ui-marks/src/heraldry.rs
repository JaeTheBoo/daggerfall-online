//! The heraldry, drawn: ported from `src/ui/heraldryArt.js`. Each of the forty devices is a few path parts in a
//! 100 x 100 box (a part in the ink, a part in the field's colour cut back out of it, or a stroked line); a banner
//! (100 x 300 cloth with a swallow cut) and a shield (100 x 104) lay the field, the division in the second colour,
//! the border and the device, the device's field-coloured parts parted along the division too.
//!
//! Whether a heraldry is valid (`heraldryOf`, `plainBannerOf`) is src/net/heraldryLaw.js's rule: this reads a checked
//! [`Heraldry`] and paints it into a [`UiImage`]. The SVG-string forms (`bannerSvg`, `shieldSvg`) are the DOM's: the
//! Rust client paints the same layers.

use crate::svgpath::flatten;
use dfo_ui::image::UiImage;
use dfo_ui_world::canvas::{Canvas, Pt, Rgba};

/// One part of a device: its path, whether it is in the field's colour, and its stroke width (0 a fill).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part {
    pub d: &'static str,
    pub bg: bool,
    pub w: f64,
}

/// `DEVICE_ART`, in the record's order.
pub const DEVICE_ART: &[(&str, &[Part])] = &[
    ("wolf", &[
        Part { d: "M84 80 L70 62 L74 30 L65 40 L60 16 L52 36 C40 36 30 42 22 50 L8 56 L10 63 L30 65 L40 72 L46 86 Z", bg: false, w: 0.0 },
        Part { d: "M43.5 47 a3.5 3.5 0 1 0 7 0 a3.5 3.5 0 1 0 -7 0 Z", bg: true, w: 0.0 },
    ]),
    ("bear", &[
        Part { d: "M17 26 a10 10 0 1 0 20 0 a10 10 0 1 0 -20 0 Z", bg: false, w: 0.0 },
        Part { d: "M63 26 a10 10 0 1 0 20 0 a10 10 0 1 0 -20 0 Z", bg: false, w: 0.0 },
        Part { d: "M50 26 C72 26 84 42 82 60 C80 78 66 88 50 88 C34 88 20 78 18 60 C16 42 28 26 50 26 Z", bg: false, w: 0.0 },
        Part { d: "M34 52 a4 4 0 1 0 8 0 a4 4 0 1 0 -8 0 Z", bg: true, w: 0.0 },
        Part { d: "M58 52 a4 4 0 1 0 8 0 a4 4 0 1 0 -8 0 Z", bg: true, w: 0.0 },
        Part { d: "M42 68 C44 62 56 62 58 68 C56 74 44 74 42 68 Z", bg: true, w: 0.0 },
    ]),
    ("boar", &[
        Part { d: "M12 60 C14 44 32 36 54 38 L66 30 L68 40 C78 42 86 50 90 58 L82 60 L86 65 L76 65 C74 70 70 72 66 72 L66 84 L58 84 L58 72 L36 72 L36 84 L28 84 L28 72 C18 70 12 66 12 60 Z", bg: false, w: 0.0 },
        Part { d: "M67 48 a3 3 0 1 0 6 0 a3 3 0 1 0 -6 0 Z", bg: true, w: 0.0 },
        Part { d: "M80 64 L90 56 L88 62 Z", bg: true, w: 0.0 },
    ]),
    ("stag", &[
        Part { d: "M43 92 L41 62 L32 54 L37 49 L46 55 L54 55 L63 49 L68 54 L59 62 L57 92 Z", bg: false, w: 0.0 },
        Part { d: "M42 50 L31 30 L20 26 L27 22 L33 27 L29 12 L37 25 L41 14 L42 30 L48 48 Z", bg: false, w: 0.0 },
        Part { d: "M58 50 L69 30 L80 26 L73 22 L67 27 L71 12 L63 25 L59 14 L58 30 L52 48 Z", bg: false, w: 0.0 },
    ]),
    ("lion", &[
        Part { d: "M50.0 10.0 L57.1 20.8 L68.2 14.2 L70.0 27.0 L82.8 25.8 L78.8 38.1 L90.9 42.7 L82.0 52.0 L90.9 61.3 L78.8 65.9 L82.8 78.2 L70.0 77.0 L68.2 89.8 L57.1 83.2 L50.0 94.0 L42.9 83.2 L31.8 89.8 L30.0 77.0 L17.2 78.2 L21.2 65.9 L9.1 61.3 L18.0 52.0 L9.1 42.7 L21.2 38.1 L17.2 25.8 L30.0 27.0 L31.8 14.2 L42.9 20.8 Z", bg: false, w: 0.0 },
        Part { d: "M36 46 a4 4 0 1 0 8 0 a4 4 0 1 0 -8 0 Z", bg: true, w: 0.0 },
        Part { d: "M56 46 a4 4 0 1 0 8 0 a4 4 0 1 0 -8 0 Z", bg: true, w: 0.0 },
        Part { d: "M42 64 L50 72 L58 64 C54 68 46 68 42 64 Z", bg: true, w: 0.0 },
    ]),
    ("eagle", &[
        Part { d: "M50 14 L57 25 L55 38 L80 28 L92 33 L79 41 L90 46 L75 52 L60 53 L58 65 L67 82 L56 75 L50 87 L44 75 L33 82 L42 65 L40 53 L25 52 L10 46 L21 41 L8 33 L20 28 L45 38 L43 25 Z", bg: false, w: 0.0 },
    ]),
    ("raven", &[
        Part { d: "M16 58 L32 50 C34 38 46 30 58 32 L72 25 L67 36 C75 40 81 50 79 60 L92 76 L72 71 C64 77 50 79 40 73 L26 82 L31 68 Z", bg: false, w: 0.0 },
        Part { d: "M57 40 a3 3 0 1 0 6 0 a3 3 0 1 0 -6 0 Z", bg: true, w: 0.0 },
    ]),
    ("dragon", &[
        Part { d: "M16 82 C28 72 35 62 33 50 L20 41 L35 38 L39 24 L48 35 L60 16 L63 38 L80 28 L71 49 C78 58 82 69 77 79 C71 88 57 88 50 81 C59 81 66 75 64 66 C57 73 49 75 41 73 C34 79 26 84 16 82 Z", bg: false, w: 0.0 },
        Part { d: "M34.5 44 a2.5 2.5 0 1 0 5 0 a2.5 2.5 0 1 0 -5 0 Z", bg: true, w: 0.0 },
    ]),
    ("serpent", &[
        Part { d: "M30 22 C64 8 82 36 50 50 C18 64 38 92 74 78", bg: false, w: 11.0 },
        Part { d: "M19 22 a9 9 0 1 0 18 0 a9 9 0 1 0 -18 0 Z", bg: false, w: 0.0 },
        Part { d: "M22.5 20 a2.5 2.5 0 1 0 5 0 a2.5 2.5 0 1 0 -5 0 Z", bg: true, w: 0.0 },
    ]),
    ("fish", &[
        Part { d: "M10 50 C24 28 56 26 72 43 L90 28 L86 50 L90 72 L72 57 C56 74 24 72 10 50 Z", bg: false, w: 0.0 },
        Part { d: "M22.5 46 a3.5 3.5 0 1 0 7 0 a3.5 3.5 0 1 0 -7 0 Z", bg: true, w: 0.0 },
        Part { d: "M44 36 C50 44 50 56 44 64 L46 64 C53 56 53 44 46 36 Z", bg: true, w: 0.0 },
    ]),
    ("tower", &[
        Part { d: "M28 92 L28 34 L24 34 L24 14 L33 14 L33 21 L42 21 L42 14 L58 14 L58 21 L67 21 L67 14 L76 14 L76 34 L72 34 L72 92 Z", bg: false, w: 0.0 },
        Part { d: "M42 92 L42 74 C42 64 58 64 58 74 L58 92 Z", bg: true, w: 0.0 },
        Part { d: "M46 40 h8 v12 h-8 Z", bg: true, w: 0.0 },
    ]),
    ("gate", &[
        Part { d: "M12 90 L12 22 L88 22 L88 90 Z", bg: false, w: 0.0 },
        Part { d: "M26 90 L26 54 C26 32 74 32 74 54 L74 90 Z", bg: true, w: 0.0 },
        Part { d: "M36 44 h5 v46 h-5 Z", bg: false, w: 0.0 },
        Part { d: "M47.5 38 h5 v52 h-5 Z", bg: false, w: 0.0 },
        Part { d: "M59 44 h5 v46 h-5 Z", bg: false, w: 0.0 },
        Part { d: "M26 60 h48 v5 h-48 Z", bg: false, w: 0.0 },
        Part { d: "M26 76 h48 v5 h-48 Z", bg: false, w: 0.0 },
    ]),
    ("crown", &[
        Part { d: "M16 74 L12 30 L32 50 L50 20 L68 50 L88 30 L84 74 Z", bg: false, w: 0.0 },
        Part { d: "M16 78 h68 v10 h-68 Z", bg: false, w: 0.0 },
        Part { d: "M45 60 a5 5 0 1 0 10 0 a5 5 0 1 0 -10 0 Z", bg: true, w: 0.0 },
    ]),
    ("sword", &[
        Part { d: "M50 4 L56 14 L55 62 L45 62 L44 14 Z", bg: false, w: 0.0 },
        Part { d: "M30 62 h40 v7 h-40 Z", bg: false, w: 0.0 },
        Part { d: "M46 69 h8 v17 h-8 Z", bg: false, w: 0.0 },
        Part { d: "M44 90 a6 6 0 1 0 12 0 a6 6 0 1 0 -12 0 Z", bg: false, w: 0.0 },
    ]),
    ("axe", &[
        Part { d: "M46 10 h8 v82 h-8 Z", bg: false, w: 0.0 },
        Part { d: "M54 18 C72 12 86 24 88 44 C78 41 66 44 54 48 Z", bg: false, w: 0.0 },
        Part { d: "M46 22 L32 26 L32 42 L46 44 Z", bg: false, w: 0.0 },
    ]),
    ("hammer", &[
        Part { d: "M22 14 h56 v24 h-56 Z", bg: false, w: 0.0 },
        Part { d: "M45 38 h10 v54 h-10 Z", bg: false, w: 0.0 },
    ]),
    ("bow", &[
        Part { d: "M34 8 C76 28 76 72 34 92", bg: false, w: 8.0 },
        Part { d: "M34 8 L34 92", bg: false, w: 2.0 },
        Part { d: "M16 50 L80 50", bg: false, w: 4.0 },
        Part { d: "M92 50 L78 42 L78 58 Z", bg: false, w: 0.0 },
    ]),
    ("shield", &[
        Part { d: "M18 12 L82 12 L82 44 C82 70 66 84 50 94 C34 84 18 70 18 44 Z", bg: false, w: 0.0 },
        Part { d: "M18 38 L50 60 L82 38 L82 48 L50 70 L18 48 Z", bg: true, w: 0.0 },
    ]),
    ("sun", &[
        Part { d: "M50.0 6.0 L56.7 24.9 L72.0 11.9 L68.4 31.6 L88.1 28.0 L75.1 43.3 L94.0 50.0 L75.1 56.7 L88.1 72.0 L68.4 68.4 L72.0 88.1 L56.7 75.1 L50.0 94.0 L43.3 75.1 L28.0 88.1 L31.6 68.4 L11.9 72.0 L24.9 56.7 L6.0 50.0 L24.9 43.3 L11.9 28.0 L31.6 31.6 L28.0 11.9 L43.3 24.9 Z", bg: false, w: 0.0 },
        Part { d: "M30 50 a20 20 0 1 0 40 0 a20 20 0 1 0 -40 0 Z", bg: true, w: 0.0 },
        Part { d: "M35 50 a15 15 0 1 0 30 0 a15 15 0 1 0 -30 0 Z", bg: false, w: 0.0 },
    ]),
    ("moon", &[
        Part { d: "M72 10 A40 40 0 0 0 72 90 A46 46 0 0 1 72 10 Z", bg: false, w: 0.0 },
    ]),
    ("star", &[
        Part { d: "M50.0 8.0 L60.6 37.4 L91.8 38.4 L67.1 57.6 L75.9 87.6 L50.0 70.0 L24.1 87.6 L32.9 57.6 L8.2 38.4 L39.4 37.4 Z", bg: false, w: 0.0 },
    ]),
    ("eye", &[
        Part { d: "M6 50 C28 18 72 18 94 50 C72 82 28 82 6 50 Z", bg: false, w: 0.0 },
        Part { d: "M33 50 a17 17 0 1 0 34 0 a17 17 0 1 0 -34 0 Z", bg: true, w: 0.0 },
        Part { d: "M41 50 a9 9 0 1 0 18 0 a9 9 0 1 0 -18 0 Z", bg: false, w: 0.0 },
    ]),
    ("rose", &[
        Part { d: "M35 33 a15 15 0 1 0 30 0 a15 15 0 1 0 -30 0 Z", bg: false, w: 0.0 },
        Part { d: "M51.2 44.7 a15 15 0 1 0 30 0 a15 15 0 1 0 -30 0 Z", bg: false, w: 0.0 },
        Part { d: "M45 63.8 a15 15 0 1 0 30 0 a15 15 0 1 0 -30 0 Z", bg: false, w: 0.0 },
        Part { d: "M25 63.8 a15 15 0 1 0 30 0 a15 15 0 1 0 -30 0 Z", bg: false, w: 0.0 },
        Part { d: "M18.799999999999997 44.7 a15 15 0 1 0 30 0 a15 15 0 1 0 -30 0 Z", bg: false, w: 0.0 },
        Part { d: "M41 50 a9 9 0 1 0 18 0 a9 9 0 1 0 -18 0 Z", bg: true, w: 0.0 },
        Part { d: "M45 50 a5 5 0 1 0 10 0 a5 5 0 1 0 -10 0 Z", bg: false, w: 0.0 },
    ]),
    ("tree", &[
        Part { d: "M44 58 h12 v34 h-12 Z", bg: false, w: 0.0 },
        Part { d: "M28 30 a22 22 0 1 0 44 0 a22 22 0 1 0 -44 0 Z", bg: false, w: 0.0 },
        Part { d: "M15 48 a17 17 0 1 0 34 0 a17 17 0 1 0 -34 0 Z", bg: false, w: 0.0 },
        Part { d: "M51 48 a17 17 0 1 0 34 0 a17 17 0 1 0 -34 0 Z", bg: false, w: 0.0 },
        Part { d: "M34 52 a16 16 0 1 0 32 0 a16 16 0 1 0 -32 0 Z", bg: false, w: 0.0 },
    ]),
    ("skull", &[
        Part { d: "M20 42 a30 30 0 1 0 60 0 a30 30 0 1 0 -60 0 Z", bg: false, w: 0.0 },
        Part { d: "M32 58 h36 v20 a6 6 0 0 1 -6 6 h-24 a6 6 0 0 1 -6 -6 Z", bg: false, w: 0.0 },
        Part { d: "M30 44 a8 8 0 1 0 16 0 a8 8 0 1 0 -16 0 Z", bg: true, w: 0.0 },
        Part { d: "M54 44 a8 8 0 1 0 16 0 a8 8 0 1 0 -16 0 Z", bg: true, w: 0.0 },
        Part { d: "M50 53 L44 64 H56 Z", bg: true, w: 0.0 },
        Part { d: "M41 72 h4 v10 h-4 Z", bg: true, w: 0.0 },
        Part { d: "M48 72 h4 v10 h-4 Z", bg: true, w: 0.0 },
        Part { d: "M55 72 h4 v10 h-4 Z", bg: true, w: 0.0 },
    ]),
    ("key", &[
        Part { d: "M33 24 a17 17 0 1 0 34 0 a17 17 0 1 0 -34 0 Z", bg: false, w: 0.0 },
        Part { d: "M42 24 a8 8 0 1 0 16 0 a8 8 0 1 0 -16 0 Z", bg: true, w: 0.0 },
        Part { d: "M46 39 h8 v53 h-8 Z", bg: false, w: 0.0 },
        Part { d: "M54 72 h13 v7 h-13 Z", bg: false, w: 0.0 },
        Part { d: "M54 84 h9 v7 h-9 Z", bg: false, w: 0.0 },
    ]),
    ("anchor", &[
        Part { d: "M41 13 a9 9 0 1 0 18 0 a9 9 0 1 0 -18 0 Z", bg: false, w: 0.0 },
        Part { d: "M46 13 a4 4 0 1 0 8 0 a4 4 0 1 0 -8 0 Z", bg: true, w: 0.0 },
        Part { d: "M46 21 h8 v61 h-8 Z", bg: false, w: 0.0 },
        Part { d: "M30 30 h40 v7 h-40 Z", bg: false, w: 0.0 },
        Part { d: "M18 60 C22 82 40 90 50 90 C60 90 78 82 82 60", bg: false, w: 8.0 },
        Part { d: "M10 64 L22 52 L28 68 Z", bg: false, w: 0.0 },
        Part { d: "M90 64 L78 52 L72 68 Z", bg: false, w: 0.0 },
    ]),
    ("ship", &[
        Part { d: "M8 62 H92 L78 84 H22 Z", bg: false, w: 0.0 },
        Part { d: "M48 10 h4 v52 h-4 Z", bg: false, w: 0.0 },
        Part { d: "M54 16 C74 24 78 44 54 58 Z", bg: false, w: 0.0 },
        Part { d: "M46 20 C30 28 28 44 46 56 Z", bg: false, w: 0.0 },
        Part { d: "M52 10 L68 15 L52 20 Z", bg: false, w: 0.0 },
        Part { d: "M28 70 h4 v4 h-4 Z", bg: true, w: 0.0 },
        Part { d: "M44 70 h4 v4 h-4 Z", bg: true, w: 0.0 },
        Part { d: "M60 70 h4 v4 h-4 Z", bg: true, w: 0.0 },
    ]),
    ("horse", &[
        Part { d: "M28 92 L34 62 C28 54 26 42 32 32 L28 12 L40 22 C46 18 56 18 63 22 C73 28 81 42 86 57 L78 64 L67 57 C65 66 63 76 65 92 Z", bg: false, w: 0.0 },
        Part { d: "M51 34 a3 3 0 1 0 6 0 a3 3 0 1 0 -6 0 Z", bg: true, w: 0.0 },
        Part { d: "M34 34 C38 44 40 52 38 60 L36 60 C37 52 35 44 32 36 Z", bg: true, w: 0.0 },
    ]),
    ("spider", &[
        Part { d: "M35 58 a15 15 0 1 0 30 0 a15 15 0 1 0 -30 0 Z", bg: false, w: 0.0 },
        Part { d: "M41 36 a9 9 0 1 0 18 0 a9 9 0 1 0 -18 0 Z", bg: false, w: 0.0 },
        Part { d: "M40 50 L22 38 L12 44", bg: false, w: 4.0 },
        Part { d: "M39 56 L18 54 L8 62", bg: false, w: 4.0 },
        Part { d: "M39 62 L20 70 L12 82", bg: false, w: 4.0 },
        Part { d: "M41 67 L30 84 L28 94", bg: false, w: 4.0 },
        Part { d: "M60 50 L78 38 L88 44", bg: false, w: 4.0 },
        Part { d: "M61 56 L82 54 L92 62", bg: false, w: 4.0 },
        Part { d: "M61 62 L80 70 L88 82", bg: false, w: 4.0 },
        Part { d: "M59 67 L70 84 L72 94", bg: false, w: 4.0 },
        Part { d: "M44 34 a2 2 0 1 0 4 0 a2 2 0 1 0 -4 0 Z", bg: true, w: 0.0 },
        Part { d: "M52 34 a2 2 0 1 0 4 0 a2 2 0 1 0 -4 0 Z", bg: true, w: 0.0 },
    ]),
    ("hand", &[
        Part { d: "M30 54 C30 46 34 42 40 42 H64 C70 42 72 48 72 56 V72 C72 84 62 92 50 92 C38 92 30 84 30 72 Z", bg: false, w: 0.0 },
        Part { d: "M31 26 a5 5 0 0 1 10 0 V48 H31 Z", bg: false, w: 0.0 },
        Part { d: "M41 20 a5 5 0 0 1 10 0 V48 H41 Z", bg: false, w: 0.0 },
        Part { d: "M51 20 a5 5 0 0 1 10 0 V48 H51 Z", bg: false, w: 0.0 },
        Part { d: "M61 26 a5 5 0 0 1 10 0 V48 H61 Z", bg: false, w: 0.0 },
        Part { d: "M70 60 L84 46 a5 5 0 0 1 7 7 L76 72 Z", bg: false, w: 0.0 },
    ]),
    ("flame", &[
        Part { d: "M50 6 C58 26 76 34 76 58 C76 78 64 92 50 92 C36 92 24 78 24 58 C24 44 34 36 36 22 C42 32 46 40 46 48 C52 40 56 26 50 6 Z", bg: false, w: 0.0 },
        Part { d: "M50 90 C42 90 37 83 37 75 C37 65 45 61 48 50 C54 61 63 65 63 75 C63 83 58 90 50 90 Z", bg: true, w: 0.0 },
    ]),
    ("scales", &[
        Part { d: "M45 15 a5 5 0 1 0 10 0 a5 5 0 1 0 -10 0 Z", bg: false, w: 0.0 },
        Part { d: "M47 18 h6 v66 h-6 Z", bg: false, w: 0.0 },
        Part { d: "M30 84 h40 v8 h-40 Z", bg: false, w: 0.0 },
        Part { d: "M12 24 h76 v5 h-76 Z", bg: false, w: 0.0 },
        Part { d: "M20 29 L10 58", bg: false, w: 2.0 },
        Part { d: "M20 29 L30 58", bg: false, w: 2.0 },
        Part { d: "M80 29 L70 58", bg: false, w: 2.0 },
        Part { d: "M80 29 L90 58", bg: false, w: 2.0 },
        Part { d: "M5 58 h30 a15 11 0 0 1 -30 0 Z", bg: false, w: 0.0 },
        Part { d: "M65 58 h30 a15 11 0 0 1 -30 0 Z", bg: false, w: 0.0 },
    ]),
    ("book", &[
        Part { d: "M6 24 C24 18 40 20 50 28 C60 20 76 18 94 24 V80 C76 74 60 76 50 84 C40 76 24 74 6 80 Z", bg: false, w: 0.0 },
        Part { d: "M48 30 h4 v52 h-4 Z", bg: true, w: 0.0 },
        Part { d: "M14 36 C24 33 34 34 42 38 v3 C34 37 24 36 14 39 Z", bg: true, w: 0.0 },
        Part { d: "M14 48 C24 45 34 46 42 50 v3 C34 49 24 48 14 51 Z", bg: true, w: 0.0 },
        Part { d: "M86 36 C76 33 66 34 58 38 v3 C66 37 76 36 86 39 Z", bg: true, w: 0.0 },
        Part { d: "M86 48 C76 45 66 46 58 50 v3 C66 49 76 48 86 51 Z", bg: true, w: 0.0 },
    ]),
    ("chalice", &[
        Part { d: "M22 12 H78 C78 40 66 54 55 56 V72 H68 V82 H32 V72 H45 V56 C34 54 22 40 22 12 Z", bg: false, w: 0.0 },
        Part { d: "M30 18 C34 22 40 24 50 24 C60 24 66 22 70 18 Z", bg: true, w: 0.0 },
        Part { d: "M28 86 h44 v6 h-44 Z", bg: false, w: 0.0 },
        Part { d: "M50.0 30.0 L52.5 35.5 L58.0 38.0 L52.5 40.5 L50.0 46.0 L47.5 40.5 L42.0 38.0 L47.5 35.5 Z", bg: true, w: 0.0 },
    ]),
    ("dagger", &[
        Part { d: "M50 12 L61 28 L56 60 L44 60 L39 28 Z", bg: false, w: 0.0 },
        Part { d: "M48.5 22 h3 v34 h-3 Z", bg: true, w: 0.0 },
        Part { d: "M24 58 L76 58 L70 67 L30 67 Z", bg: false, w: 0.0 },
        Part { d: "M45 67 h10 v18 h-10 Z", bg: false, w: 0.0 },
        Part { d: "M44 89 a6 6 0 1 0 12 0 a6 6 0 1 0 -12 0 Z", bg: false, w: 0.0 },
    ]),
    ("owl", &[
        Part { d: "M50 14 C70 14 82 30 82 54 C82 76 68 92 50 92 C32 92 18 76 18 54 C18 30 30 14 50 14 Z", bg: false, w: 0.0 },
        Part { d: "M22 26 L28 6 L42 20 Z", bg: false, w: 0.0 },
        Part { d: "M78 26 L72 6 L58 20 Z", bg: false, w: 0.0 },
        Part { d: "M25 42 a11 11 0 1 0 22 0 a11 11 0 1 0 -22 0 Z", bg: true, w: 0.0 },
        Part { d: "M53 42 a11 11 0 1 0 22 0 a11 11 0 1 0 -22 0 Z", bg: true, w: 0.0 },
        Part { d: "M31 42 a5 5 0 1 0 10 0 a5 5 0 1 0 -10 0 Z", bg: false, w: 0.0 },
        Part { d: "M59 42 a5 5 0 1 0 10 0 a5 5 0 1 0 -10 0 Z", bg: false, w: 0.0 },
        Part { d: "M50 50 L44 58 L50 68 L56 58 Z", bg: true, w: 0.0 },
        Part { d: "M34 74 C40 70 46 72 50 76 C54 72 60 70 66 74 C60 78 54 80 50 84 C46 80 40 78 34 74 Z", bg: true, w: 0.0 },
    ]),
    ("bat", &[
        Part { d: "M50 32 L55 24 L58 38 C66 28 80 26 95 32 C87 39 85 47 87 56 C79 50 70 52 64 60 C60 54 56 56 50 68 C44 56 40 54 36 60 C30 52 21 50 13 56 C15 47 13 39 5 32 C20 26 34 28 42 38 L45 24 Z", bg: false, w: 0.0 },
        Part { d: "M44.2 40 a1.8 1.8 0 1 0 3.6 0 a1.8 1.8 0 1 0 -3.6 0 Z", bg: true, w: 0.0 },
        Part { d: "M52.2 40 a1.8 1.8 0 1 0 3.6 0 a1.8 1.8 0 1 0 -3.6 0 Z", bg: true, w: 0.0 },
    ]),
    ("swords", &[
        Part { d: "M16 10 L26 8 L76 70 L69 77 Z", bg: false, w: 0.0 },
        Part { d: "M84 10 L74 8 L24 70 L31 77 Z", bg: false, w: 0.0 },
        Part { d: "M58 74 L76 58 L81 63 L63 79 Z", bg: false, w: 0.0 },
        Part { d: "M42 74 L24 58 L19 63 L37 79 Z", bg: false, w: 0.0 },
        Part { d: "M69 77 L75 71 L88 85 L82 91 Z", bg: false, w: 0.0 },
        Part { d: "M31 77 L25 71 L12 85 L18 91 Z", bg: false, w: 0.0 },
    ]),
    ("anvil", &[
        Part { d: "M8 28 H76 C82 28 92 32 94 40 H70 V50 C70 58 64 63 58 65 V74 H70 V86 H30 V74 H42 V65 C36 63 30 58 30 50 V40 H22 C15 40 10 35 8 28 Z", bg: false, w: 0.0 },
    ]),
];

/// The art of a device, or none.
pub fn device_art(device: &str) -> &'static [Part] {
    DEVICE_ART.iter().find(|(k, _)| *k == device).map_or(&[], |(_, p)| p)
}

/// src/net/heraldryLaw.js `HERALDRY_COLOURS`: each colour's key and hex.
pub const HERALDRY_COLOURS: [(&str, &str); 16] = [
    ("azure", "#3b6fd8"),
    ("crimson", "#b3262e"),
    ("gold", "#d4a017"),
    ("argent", "#e6e6e6"),
    ("sable", "#1d1d1d"),
    ("vert", "#2f8f4e"),
    ("purpure", "#7a3fa0"),
    ("tenne", "#c46a1b"),
    ("sanguine", "#7d1f1f"),
    ("celeste", "#7fb3e6"),
    ("murrey", "#8c2f5a"),
    ("ochre", "#b88a2e"),
    ("teal", "#1f7f7f"),
    ("rose", "#d98aa0"),
    ("ash", "#8a8a8a"),
    ("umber", "#5a3e22"),
];

/// `heraldryColourOf(key).hex` as a colour.
pub fn colour_of(key: &str) -> Option<Rgba> {
    HERALDRY_COLOURS
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, h)| dfo_ui_world::canvas::hex(u32::from_str_radix(&h[1..], 16).unwrap_or(0), 1.0))
}

/// A checked heraldry: the field, the border, the device (none on a plain banner), the division and its second
/// colour, and the device's own colour (`charge`; else the border's).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Heraldry {
    pub field: String,
    pub border: String,
    pub device: Option<String>,
    pub division: Option<String>,
    pub field2: Option<String>,
    pub charge: Option<String>,
}

/// `divisionPath`: the second colour's part of a `w` x `h` box.
pub fn division_path(division: &str, w: f64, h: f64) -> String {
    let (m, c) = (w / 2.0, h / 2.0);
    match division {
        "pale" => format!("M{m} 0 H{w} V{h} H{m} Z"),
        "fess" => format!("M0 {c} H{w} V{h} H0 Z"),
        "bend" => format!("M0 0 L{w} {h} L0 {h} Z"),
        "bend-sinister" => format!("M{w} 0 L{w} {h} L0 {h} Z"),
        "quarterly" => format!("M{m} 0 H{w} V{c} H{m} Z M0 {c} H{m} V{h} H0 Z"),
        "chevron" => format!("M0 {h} L{m} {:.1} L{w} {h} Z", h * 0.38),
        "saltire" => format!("M0 0 L{m} {c} L0 {h} Z M{w} 0 L{m} {c} L{w} {h} Z"),
        _ => String::new(),
    }
}

pub const BANNER_CLOTH: &str = "M0 0 H100 V300 L50 262 L0 300 Z";
pub const BANNER_BORDER_W: f64 = 16.0;
/// Where the device sits on the banner: its box's top-left and scale.
pub const BANNER_DEVICE: (f64, f64, f64) = (14.0, 84.0, 0.72);
pub const SHIELD_CLOTH: &str = "M8 4 H92 V46 C92 74 74 92 50 102 C26 92 8 74 8 46 Z";
pub const SHIELD_BORDER_W: f64 = 10.0;
pub const SHIELD_DEVICE: (f64, f64, f64) = (22.0, 16.0, 0.56);

/// A coverage mask the size of the canvas: a path's rings filled white.
fn mask(w: u32, h: u32, d: &str, k: f64) -> Vec<f64> {
    let mut c = Canvas::new(w, h);
    fill_d(&mut c, d, k, (0.0, 0.0, 1.0), [1.0; 4]);
    (0..w * h).map(|i| c.get(i % w, i / w)[3]).collect()
}

fn fill_d(c: &mut Canvas, d: &str, k: f64, (x, y, s): (f64, f64, f64), col: Rgba) {
    let subs = flatten(d, &|p: Pt| ((x + p.0 * s) * k, (y + p.1 * s) * k));
    let rings: Vec<&[Pt]> = subs.iter().map(|s| s.pts.as_slice()).collect();
    c.fill_polys(&rings, col);
}

fn stroke_d(c: &mut Canvas, d: &str, k: f64, (x, y, s): (f64, f64, f64), pen: f64, col: Rgba) {
    for sub in flatten(d, &|p: Pt| ((x + p.0 * s) * k, (y + p.1 * s) * k)) {
        let mut pts = sub.pts.clone();
        if sub.closed {
            pts.push(pts[0]);
        }
        c.stroke(&pts, pen * s * k, col);
    }
}

/// `layer` laid over `base` through `mask` (source-over, the layer's alpha times the mask).
fn composite(base: &mut Canvas, layer: &Canvas, mask: Option<&[f64]>) {
    let (w, h) = (base.width, base.height);
    for y in 0..h {
        for x in 0..w {
            let mut p = layer.get(x, y);
            if let Some(m) = mask {
                p[3] *= m[(y * w + x) as usize];
            }
            if p[3] > 0.0 {
                base.blend_px(x as usize, y as usize, p);
            }
        }
    }
}

/// `drawDevice` onto `base` (a `k` canvas pixels a cloth unit): each part in the ink or, for a field part on a
/// divided cloth, the field's colour off the division and the second colour on it.
fn draw_device(
    base: &mut Canvas,
    device: &str,
    ink: Rgba,
    field: Rgba,
    at: (f64, f64, f64),
    k: f64,
    div: Option<(&[f64], Rgba)>,
) {
    for p in device_art(device) {
        let col = if p.bg { field } else { ink };
        match (p.bg, div) {
            (true, Some((m, f2))) => {
                let mut layer = Canvas::new(base.width, base.height);
                fill_d(&mut layer, p.d, k, at, field);
                let comp: Vec<f64> = m.iter().map(|v| 1.0 - v).collect();
                composite(base, &layer, Some(&comp));
                let mut layer2 = Canvas::new(base.width, base.height);
                fill_d(&mut layer2, p.d, k, at, f2);
                composite(base, &layer2, Some(m));
            }
            _ if p.w > 0.0 => stroke_d(base, p.d, k, at, p.w, col),
            _ => fill_d(base, p.d, k, at, col),
        }
    }
}

/// The cloth: its field, its division, its border (a stroke twice `border_w` cut to the cloth), its device.
fn cloth(h: &Heraldry, cloth_d: &str, (bw, bh): (f64, f64), border_w: f64, dev: (f64, f64, f64), px_w: u32) -> Canvas {
    let k = px_w as f64 / bw;
    let px_h = (bh * k).round() as u32;
    let ash = colour_of("ash").unwrap_or([0.54, 0.54, 0.54, 1.0]);
    let field = colour_of(&h.field).unwrap_or(ash);
    let border = colour_of(&h.border).unwrap_or(ash);
    let ink = h.charge.as_deref().and_then(colour_of).unwrap_or(border);
    let mut c = Canvas::new(px_w, px_h);
    fill_d(&mut c, cloth_d, k, (0.0, 0.0, 1.0), field);
    let clip = mask(px_w, px_h, cloth_d, k);
    let div_d = h.division.as_deref().map(|d| division_path(d, bw, bh)).unwrap_or_default();
    let f2 = h.field2.as_deref().and_then(colour_of).unwrap_or(field);
    let div = (!div_d.is_empty()).then(|| mask(px_w, px_h, &div_d, k));
    let mut inner = Canvas::new(px_w, px_h);
    if !div_d.is_empty() {
        fill_d(&mut inner, &div_d, k, (0.0, 0.0, 1.0), f2);
    }
    stroke_d(&mut inner, cloth_d, k, (0.0, 0.0, 1.0), border_w * 2.0, border);
    composite(&mut c, &inner, Some(&clip));
    if let Some(device) = h.device.as_deref() {
        draw_device(&mut c, device, ink, field, dev, k, div.as_deref().map(|m| (m, f2)));
    }
    c
}

/// `drawBanner`: the banner `w` pixels wide (three times as tall); `None` draws the plain ash cloth.
pub fn draw_banner(h: Option<&Heraldry>, w: u32) -> UiImage {
    match h {
        Some(h) => cloth(h, BANNER_CLOTH, (100.0, 300.0), BANNER_BORDER_W, BANNER_DEVICE, w).image(),
        None => {
            let k = w as f64 / 100.0;
            let mut c = Canvas::new(w, (300.0 * k).round() as u32);
            fill_d(&mut c, BANNER_CLOTH, k, (0.0, 0.0, 1.0), colour_of("ash").unwrap_or([0.5; 4]));
            c.image()
        }
    }
}

/// `drawShield`: the shield `size` pixels wide, with its dark rim.
pub fn draw_shield(h: &Heraldry, size: u32) -> UiImage {
    let mut c = cloth(h, SHIELD_CLOTH, (100.0, 104.0), SHIELD_BORDER_W, SHIELD_DEVICE, size);
    let k = size as f64 / 100.0;
    stroke_d(&mut c, SHIELD_CLOTH, k, (0.0, 0.0, 1.0), 3.0, [0.0, 0.0, 0.0, 0.6]);
    c.image()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_device_is_drawn() {
        assert_eq!(DEVICE_ART.len(), 40);
        for (k, parts) in DEVICE_ART {
            assert!(!parts.is_empty(), "{k}");
            for p in *parts {
                assert!(!flatten(p.d, &|p| p).is_empty(), "{k}: {}", p.d);
            }
        }
        assert!(device_art("nope").is_empty());
    }

    #[test]
    fn divisions_match_the_js_strings() {
        assert_eq!(division_path("pale", 100.0, 300.0), "M50 0 H100 V300 H50 Z");
        assert_eq!(division_path("chevron", 100.0, 104.0), "M0 104 L50 39.5 L100 104 Z");
        assert_eq!(division_path("plain", 100.0, 104.0), "");
    }

    #[test]
    fn a_shield_lays_field_border_and_device() {
        let h = Heraldry {
            field: "azure".into(),
            border: "gold".into(),
            device: Some("star".into()),
            division: Some("pale".into()),
            field2: Some("crimson".into()),
            charge: Some("argent".into()),
        };
        let img = draw_shield(&h, 100);
        assert_eq!((img.width, img.height), (100, 104));
        let px = |x: u32, y: u32| &img.rgba[((y * 100 + x) * 4) as usize..((y * 100 + x) * 4 + 3) as usize];
        assert_eq!(px(0, 0), [0, 0, 0], "off the cloth is clear");
        assert_eq!(px(25, 20), [0x3b, 0x6f, 0xd8], "the field, left of the pale");
        assert_eq!(px(75, 20), [0xb3, 0x26, 0x2e], "the second colour, right of it");
        assert_eq!(px(50, 50), [0xe6, 0xe6, 0xe6], "the star in its charge");
        assert_eq!(px(12, 30), [0xd4, 0xa0, 0x17], "the border inside the cloth");
        let b = draw_banner(None, 30);
        assert_eq!((b.width, b.height), (30, 90));
    }
}
