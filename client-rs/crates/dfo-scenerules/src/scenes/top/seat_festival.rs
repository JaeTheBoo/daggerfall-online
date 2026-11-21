//! The pure rules of `src/scenes/seatFestival.js`: a Festival's lanterns before its banners and the music its streets
//! play. The banners' anchors are the hall banners' geometry (src/scenes/hallBanners.js), not here.

/// `FESTIVAL_BANNERS_MAX`, `FESTIVAL_LANTERN_DROP_M`, `FESTIVAL_LANTERN_OUT_M`.
pub const FESTIVAL_BANNERS_MAX: usize = 6;
pub const FESTIVAL_LANTERN_DROP_M: f64 = 0.4;
pub const FESTIVAL_LANTERN_OUT_M: f64 = 0.6;

/// A banner's anchor as the lanterns read it: its cloth's top and the way out from its wall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BannerAnchor {
    pub top: [f64; 3],
    pub out: [f64; 3],
}

/// `festivalLanternsOf`: one lantern before each banner, below its cloth's top and out before it (pixel-local).
pub fn festival_lanterns_of(anchors: &[BannerAnchor]) -> Vec<[f64; 3]> {
    anchors
        .iter()
        .map(|a| {
            [
                a.top[0] + a.out[0] * FESTIVAL_LANTERN_OUT_M,
                a.top[1] - FESTIVAL_LANTERN_DROP_M,
                a.top[2] + a.out[2] * FESTIVAL_LANTERN_OUT_M,
            ]
        })
        .collect()
}

/// `festivalEnvironment`: a Festival town's City music is the Tavern's; any other environment is kept.
pub fn festival_environment(environment: &str, festival: bool) -> &str {
    if festival && environment == "city" {
        "tavern"
    } else {
        environment
    }
}
