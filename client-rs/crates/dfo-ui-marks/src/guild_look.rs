//! The guild window's look, ported from `src/ui/guild/guildWindowLook.js`: the head's crest (the guild's shield on a
//! ring of its border's colour), the pages in three groups down the column, and the head's wash colour.
//!
//! Departures: an approved logo picture is the host's (it loads the image and draws it in the gilt ring instead);
//! the window's CSS is the window's own (dfo-ui-panes). The heraldry handed in is already checked (`heraldryOf`).

use crate::heraldry::{colour_of, draw_shield, Heraldry};
use dfo_ui::image::UiImage;
use dfo_ui_world::canvas::{hex, Canvas, Rgba};

/// `GUILD_NAV_GROUPS`: each group's id and its pages, in the column's order.
pub const GUILD_NAV_GROUPS: [(&str, &[&str]); 3] = [
    ("guild", &["overview", "members", "ranks"]),
    ("wealth", &["treasury", "vault", "stores", "shop"]),
    ("look", &["arms", "settings"]),
];

/// `guildNavGroupName`.
pub fn guild_nav_group_name(id: &str) -> &'static str {
    match id {
        "guild" => "Guild",
        "wealth" => "Wealth",
        _ => "Identity",
    }
}

/// `guildNavGroupAt`: the group whose head goes above `page` (the first of its pages the guild shows), else none.
pub fn guild_nav_group_at(page: &str, shown: &[&str]) -> Option<&'static str> {
    GUILD_NAV_GROUPS
        .iter()
        .find(|(_, pages)| pages.iter().find(|p| shown.contains(p)) == Some(&page))
        .map(|(id, _)| *id)
}

/// `guildFieldHex`: the head's wash, grey with no arms.
pub fn guild_field_colour(h: Option<&Heraldry>) -> Rgba {
    h.and_then(|h| colour_of(&h.field)).unwrap_or(hex(0x5a5f68, 1.0))
}

/// `guildCrestSvg`: the crest at `size` pixels: a dark disc ringed in the border's colour, a faint inner ring, and
/// the shield (a plain grey one with no arms).
pub fn draw_guild_crest(h: Option<&Heraldry>, size: u32) -> UiImage {
    let mut cv = Canvas::new(size, size);
    let k = size as f64 / 100.0;
    let ring = h.and_then(|h| colour_of(&h.border)).unwrap_or(hex(0xc08a3e, 1.0));
    cv.fill_circle((50.0 * k, 50.0 * k), 46.0 * k, hex(0x141a22, 1.0));
    cv.stroke_circle((50.0 * k, 50.0 * k), 46.0 * k, 5.0 * k, ring);
    cv.stroke_circle((50.0 * k, 50.0 * k), 40.0 * k, 1.5 * k, [1.0, 1.0, 1.0, 0.12]);
    match h {
        Some(h) => {
            let s = draw_shield(h, (52.0 * k).round().max(1.0) as u32);
            let (ox, oy) = ((24.0 * k).round() as usize, (20.0 * k).round() as usize);
            for y in 0..s.height as usize {
                for x in 0..s.width as usize {
                    let p = &s.rgba[(y * s.width as usize + x) * 4..][..4];
                    if p[3] > 0 && ox + x < size as usize && oy + y < size as usize {
                        let c = [p[0] as f64 / 255.0, p[1] as f64 / 255.0, p[2] as f64 / 255.0, p[3] as f64 / 255.0];
                        cv.blend_px(ox + x, oy + y, c);
                    }
                }
            }
        }
        None => {
            let d = "M30 24 H70 V52 Q70 72 50 80 Q30 72 30 52 Z";
            let subs = crate::svgpath::flatten(d, &|(x, y)| (x * k, y * k));
            cv.fill_poly(&subs[0].pts, hex(0x8a8f99, 1.0));
            cv.stroke_ring(&subs[0].pts, 2.0 * k, hex(0x3a3f47, 1.0));
        }
    }
    cv.image()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_and_the_crest() {
        let shown = ["overview", "members", "vault", "shop", "settings"];
        assert_eq!(guild_nav_group_at("overview", &shown), Some("guild"));
        assert_eq!(guild_nav_group_at("vault", &shown), Some("wealth"));
        assert_eq!(guild_nav_group_at("shop", &shown), None);
        assert_eq!(guild_nav_group_at("settings", &shown), Some("look"));
        assert_eq!(guild_nav_group_name("look"), "Identity");
        assert_eq!(guild_field_colour(None), hex(0x5a5f68, 1.0));
        let img = draw_guild_crest(None, 76);
        let at = |x: usize, y: usize| img.rgba[(y * 76 + x) * 4..][..4].to_vec();
        assert_eq!(at(0, 0)[3], 0);
        // the plain shield's grey in the middle
        assert_eq!(&at(38, 35)[..3], &[0x8a, 0x8f, 0x99]);
    }
}
