//! The Overworld's own display duties outside its window: a quest mark's words (src/scenes/travelViewMarks.js), where
//! a known dungeon's model stands grown on the travel view (src/scenes/travelViewDungeonModels.js) and the forecast
//! line's search for the hour the weather turns (src/scenes/overworldForecastHost.js). What the marks are, which
//! dungeons are known and the weather itself come from their own homes.

use dfo_js::round as js_round;
use dfo_scene::mat::Mat4;
use dfo_scene::travel_dungeon::{grown_model_matrix, model_foot, ow_dungeon_drawn, ow_dungeon_grow};

/// A quest title on the Overworld is cut to this many characters (a word's end, an ellipsis).
pub const QUEST_OW_TITLE_MAX: usize = 40;
/// src/systems/travel/travelFarPlaces.js PIXEL_KM: a map pixel's width, km.
pub const PIXEL_KM: f64 = 0.8192;

/// src/systems/travel/travelFarPlaces.js `farDistanceText`: tenths of a kilometre under ten, whole kilometres past it.
pub fn far_distance_text(km: f64) -> String {
    if !km.is_finite() || km < 0.0 {
        return String::new();
    }
    if km < 10.0 {
        format!("{:.1} km", js_round(km * 10.0) / 10.0)
    } else {
        format!("{} km", dfo_js::num_str(js_round(km)))
    }
}

/// How far a native spot (x, z) is from `here`, km (32768 natives a pixel).
pub fn km_between(here: (f64, f64), x: f64, z: f64) -> f64 {
    (dfo_motor::jsmath::hypot2(x - here.0, z - here.1) / 32768.0) * PIXEL_KM
}

/// `questMarkWords`: a quest mark's label (its first quest's title, cut at QUEST_OW_TITLE_MAX on a word's end, and
/// how many more ride the spot) and its sub (the distance, and the first quest's time left).
pub fn quest_mark_words(titles: &[(&str, &str)], label: &str, distance: &str) -> (String, String) {
    let mut title: String = titles.first().map_or(label, |q| if q.0.is_empty() { label } else { q.0 }).to_string();
    if title.encode_utf16().count() > QUEST_OW_TITLE_MAX {
        let cut: Vec<u16> = title.encode_utf16().take(QUEST_OW_TITLE_MAX - 1).collect();
        let cut = String::from_utf16_lossy(&cut);
        // `\s+\S*$`: the last whitespace run and the partial word after it go.
        let trimmed = if cut.chars().any(char::is_whitespace) {
            cut.trim_end_matches(|c: char| !c.is_whitespace()).trim_end().to_string()
        } else {
            cut
        };
        title = format!("{trimmed}\u{2026}");
    }
    let more = if titles.len() > 1 { format!(" (+{})", titles.len() - 1) } else { String::new() };
    let left = titles.first().map_or("", |q| q.1);
    let sub = if left.is_empty() { distance.to_string() } else { format!("{distance} \u{b7} {left}") };
    (format!("{title}{more}"), sub)
}

/// A loaded dungeon model on the travel view: its placement in its location, its box there and its height.
#[derive(Clone, Debug)]
pub struct TvDungeon {
    pub local: Mat4,
    pub bx: [f64; 6],
    pub h: f64,
}

/// `drawTvDungeonModels`' one model: where its foot stands (its pixel's translation `t`, on its location's level where
/// the pixel is built, else on the far ring's ground `ground_y`) and its matrix grown by the view's `blend`; None
/// where it is not drawn (over a built pixel until grown past the world's own).
pub fn tv_dungeon_matrix(e: &TvDungeon, t: [f64; 3], level: Option<f64>, ground_y: f64, blend: f64) -> Option<Mat4> {
    let foot = model_foot(&e.bx);
    let at = [t[0] + foot[0], level.map_or(ground_y, |l| t[1] + l), t[2] + foot[2]];
    let g = ow_dungeon_grow(e.h, blend);
    ow_dungeon_drawn(g, level.is_some()).then(|| grown_model_matrix(&e.local, &e.bx, at, g))
}

/// The model's height as the host measures it: its box's top over the level (never under half a metre).
pub fn tv_dungeon_height(bx: &[f64; 6]) -> f64 {
    (bx[4] - bx[1].max(0.0)).max(0.5)
}

/// src/scenes/overworldForecastHost.js: the line is read again every FORECAST_EVERY_MS, FORECAST_SLICE samples a frame, and
/// FORECAST_CARDS_MAX places' lines are kept.
pub const FORECAST_EVERY_MS: f64 = 2000.0;
pub const FORECAST_SLICE: usize = 4;
pub const FORECAST_CARDS_MAX: usize = 64;

/// `changeAt`: the first minute in (from, to] whose weather word is not `word`, by halving (the forecast's steps are
/// coarse; the line names the hour the weather turns).
pub fn change_at(from: f64, to: f64, word: &str, read: impl Fn(f64) -> String) -> f64 {
    let (mut lo, mut hi) = (from, to);
    while hi - lo > 1.0 {
        let m = ((lo + hi) / 2.0).floor();
        if read(m) == word {
            lo = m;
        } else {
            hi = m;
        }
    }
    hi
}

/// `wayAhead`: the journey's way still to walk as far as its legs keep the driver's kind (sea or land): its points,
/// each leg's pace, whether it reaches the end. `points` are src/systems/travel/travelRoute.js wayStillToWalk's (one more than `legs`),
/// `pace(leg)` the leg's pace with its `sea` flag.
pub fn way_ahead<P: Clone>(
    points: &[[f64; 2]],
    legs: &[usize],
    pace: impl Fn(usize) -> Option<(P, bool)>,
    sea: bool,
) -> Option<(Vec<[f64; 2]>, Vec<P>, bool)> {
    let first = *points.first()?;
    let (mut pts, mut paces, mut whole) = (vec![first], Vec::new(), true);
    for (i, leg) in legs.iter().enumerate() {
        match pace(*leg) {
            Some((p, s)) if s == sea => {
                pts.push(points[i + 1]);
                paces.push(p);
            }
            _ => {
                whole = false;
                break;
            }
        }
    }
    Some((pts, paces, whole))
}
