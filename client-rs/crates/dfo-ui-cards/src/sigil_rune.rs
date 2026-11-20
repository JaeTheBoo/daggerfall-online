//! The sigil's rune (src/ui/sigilRune.js): an octagonal ring with a four-point star, drawn on a 16-pixel grid. The JS
//! keeps it as an SVG string for CSS; here it is the same pixels as an RGBA picture, with the tile corner's black
//! outline in a one-pixel margin (18 by 18).

/// The sigil's teal, the colour a tile's corner rune wears when no set colour is given.
pub const SIGIL_TEAL: [u8; 3] = [0x72, 0xf0, 0xd8];
const OUTLINE: [u8; 3] = [0x05, 0x06, 0x08];

/// The ring's outer edge, then its hole, as the SVG path's corners (the even-odd rule cuts the hole).
const OUTER: &[(i32, i32)] = &[
    (6, 1),
    (10, 1),
    (10, 2),
    (12, 2),
    (12, 3),
    (13, 3),
    (13, 5),
    (14, 5),
    (14, 11),
    (13, 11),
    (13, 13),
    (12, 13),
    (12, 14),
    (10, 14),
    (10, 15),
    (6, 15),
    (6, 14),
    (4, 14),
    (4, 13),
    (3, 13),
    (3, 11),
    (2, 11),
    (2, 5),
    (3, 5),
    (3, 3),
    (4, 3),
    (4, 2),
    (6, 2),
];
const HOLE: &[(i32, i32)] = &[
    (6, 3),
    (6, 4),
    (5, 4),
    (5, 5),
    (4, 5),
    (4, 11),
    (5, 11),
    (5, 12),
    (6, 12),
    (6, 13),
    (10, 13),
    (10, 12),
    (11, 12),
    (11, 11),
    (12, 11),
    (12, 5),
    (11, 5),
    (11, 4),
    (10, 4),
    (10, 3),
];
/// The star: x, y, width, height.
const STAR: &[(i32, i32, i32, i32)] = &[(7, 4, 2, 8), (4, 7, 8, 2), (6, 6, 4, 4)];

fn crossings(poly: &[(i32, i32)], px: f64, py: f64) -> usize {
    let mut n = 0;
    for i in 0..poly.len() {
        let (x0, y0) = poly[i];
        let (x1, y1) = poly[(i + 1) % poly.len()];
        let (y0, y1, x0, x1) = (y0 as f64, y1 as f64, x0 as f64, x1 as f64);
        if (y0 > py) != (y1 > py) && px < x0 + (py - y0) * (x1 - x0) / (y1 - y0) {
            n += 1;
        }
    }
    n
}

/// Whether the 16-pixel rune fills pixel (x, y).
pub fn rune_pixel(x: i32, y: i32) -> bool {
    let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
    let ring = (crossings(OUTER, px, py) + crossings(HOLE, px, py)) % 2 == 1;
    ring || STAR.iter().any(|&(rx, ry, w, h)| x >= rx && x < rx + w && y >= ry && y < ry + h)
}

/// The tile corner's rune as 18x18 RGBA. A colour that is not `#rrggbb` answers the sigil's teal, as in the JS.
// shortcut: the 2-wide stroke is drawn as the filled pixels' 8-neighbour ring, which is what it rasterises to on
// this axis-aligned shape; use a real stroker if the rune ever gains a slanted edge.
pub fn sigil_rune_tile(colour: &str) -> Vec<u8> {
    let fill = parse_hex(colour).unwrap_or(SIGIL_TEAL);
    let filled = |x: i32, y: i32| (0..16).contains(&x) && (0..16).contains(&y) && rune_pixel(x, y);
    let mut out = vec![0u8; 18 * 18 * 4];
    for ty in 0..18 {
        for tx in 0..18 {
            let (x, y) = (tx - 1, ty - 1);
            let rgb = if filled(x, y) {
                fill
            } else if (-1..=1).any(|dy| (-1..=1).any(|dx| filled(x + dx, y + dy))) {
                OUTLINE
            } else {
                continue;
            };
            let i = ((ty * 18 + tx) * 4) as usize;
            out[i..i + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
        }
    }
    out
}

fn parse_hex(c: &str) -> Option<[u8; 3]> {
    let h = c.strip_prefix('#')?;
    if h.len() != 6 || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let v = u32::from_str_radix(h, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_star_and_hole() {
        // The SVG's rows: the ring's top run is x 6..10 on row 1, the hole is open at (5,5), the star's heart fills
        // (7,7), and the corner outside the octagon is empty.
        assert!(rune_pixel(6, 1) && rune_pixel(9, 1) && !rune_pixel(5, 1) && !rune_pixel(10, 1));
        assert!(!rune_pixel(5, 5) && rune_pixel(7, 7) && rune_pixel(4, 7) && !rune_pixel(0, 0));
        assert!(rune_pixel(2, 5) && rune_pixel(3, 5) && !rune_pixel(4, 5));
        let t = sigil_rune_tile("#ABCDEF");
        let px = |x: usize, y: usize| &t[(y * 18 + x) * 4..(y * 18 + x) * 4 + 4];
        assert_eq!(px(7, 2), &[0xab, 0xcd, 0xef, 255]);
        assert_eq!(px(7, 1), &[5, 6, 8, 255]);
        assert_eq!(px(0, 0), &[0, 0, 0, 0]);
        assert_eq!(&sigil_rune_tile("teal")[(2 * 18 + 7) * 4..(2 * 18 + 7) * 4 + 3], &SIGIL_TEAL);
    }
}
