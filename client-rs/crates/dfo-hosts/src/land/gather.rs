//! The gathering nodes' looks: a vein's or a boulder's ore and stone (src/scenes/mineHost.js), an herb patch
//! (src/scenes/herbHost.js) and a tree, its stump and its fall (src/scenes/treeHost.js). Each answer is where a node's flats stand, what they
//! wear and how the hand's tool swings. Which nodes stand on a day, their tiers, what E may do at them and what a
//! strike yields are the law's (src/net/nodeLaw.js, the plans): left for dfo-scenerules.

use std::f64::consts::PI;

/// The item flats' archive the nodes draw from; a picture a new ore has none of its own borrows Lodestone's.
pub const ORE_FLAT_ARCHIVE: u16 = 254;
pub const LODESTONE_RECORD: u16 = 66;
pub const HERB_FLAT_ARCHIVE: u16 = 254;

/// ORE_WASH: the wash an ore's flats wear (the batch tint), by material key. Lead's and Lodestone's first picture keep
/// DFU's own colours except Lodestone, which wears a rust red so loose stone differs from it.
pub const ORE_WASH: [(&str, [f32; 3]); 10] = [
    ("metal:copper", [1.9, 1.0, 0.45]),
    ("metal:lodestone", [1.25, 0.6, 0.5]),
    ("metal:silver", [1.6, 1.65, 1.8]),
    ("metal:platinum", [1.75, 1.6, 1.05]),
    ("ore:moonstone", [1.25, 1.55, 2.4]),
    ("ore:dwarven", [1.75, 1.5, 0.4]),
    ("ore:mithril", [0.55, 1.45, 1.6]),
    ("ore:adamantium", [1.35, 0.6, 1.85]),
    ("ore:ebony", [0.32, 0.28, 0.42]),
    ("ore:orichalcum", [0.7, 1.7, 0.5]),
];
/// ORE_DYE: how far a washed node's wash is its colour (the batch dye): all the way.
pub const ORE_DYE: f32 = 1.0;

pub const VEIN_FLATS: usize = 3;
pub const VEIN_SCALE: f64 = 2.2;
pub const VEIN_SPREAD: f64 = 0.45;
pub const STONE_FLATS: usize = 3;
pub const STONE_SCALE: f64 = 1.8;
pub const MOTHERLODE_FLATS: usize = 7;
pub const MOTHERLODE_SCALE: f64 = 3.3;
pub const MOTHERLODE_SPREAD: f64 = 1.1;
/// A boulder's aim point over its loose stones (m).
pub const BOULDER_LIFT: f64 = 0.4;
/// How far off a rock piece's box a node's flats stand (m).
pub const ROCK_OFFSET: f64 = 0.4;
/// The sides a piece's foot may stand on.
pub const FOOT_SIDES: usize = 8;
/// A node's foot stands at least this far inside its own pixel (m).
pub const FOOT_INSET_M: f64 = 0.5;
/// A map pixel's side (m).
pub const PIXEL_M: f64 = 819.2;

/// A node's glow about its foot (m): width, height and, for the compass marks, how far off they show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub w: f64,
    pub h: f64,
    pub reach: Option<f64>,
    /// How far out from the root the mark stands (a jungle tree's), when not the glow's own.
    pub pull: Option<f64>,
}

const fn mark(w: f64, h: f64) -> Mark {
    Mark { w, h, reach: None, pull: None }
}

/// MINE_MARKS, PATCH_MARK, TREE_MARK and MOTHERLODE_MARK.
pub const VEIN_MARK: Mark = mark(1.6, 1.3);
pub const BOULDER_MARK: Mark = mark(2.1, 1.5);
pub const DVEIN_MARK: Mark = mark(1.4, 1.2);
pub const PATCH_MARK: Mark = mark(2.2, 1.3);
pub const TREE_MARK: Mark = mark(2.6, 3.4);
pub const MOTHERLODE_MARK: Mark = Mark { w: 3.4, h: 2.6, reach: Some(400.0), pull: None };
/// A Prospector's veins are marked out to this far (m), a dungeon's to PROSPECT_DEEP_M, a Deep Delver's to all.
pub const PROSPECT_M: f64 = 500.0;
pub const PROSPECT_DEEP_M: f64 = 200.0;
pub const DEEP_DELVER_M: f64 = 2000.0;

/// What a mine node is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MineWhat {
    Vein,
    Boulder,
    /// A dungeon's vein on its wall.
    DVein,
    Motherlode,
}

/// mineWash: a node's flats' wash, or `None` for DFU's own colours (a boulder's loose stone, an ore with none).
pub fn mine_wash(what: MineWhat, material: &str) -> Option<[f32; 3]> {
    if what == MineWhat::Boulder {
        return None;
    }
    ORE_WASH.iter().find(|(k, _)| *k == material).map(|(_, w)| *w)
}

/// mineFlats: a node's flats, a cluster round its foot turned by its slot.
pub fn mine_flats(what: MineWhat, slot: u32, local: [f64; 3]) -> Vec<[f64; 3]> {
    let [x, y, z] = local;
    let n = match what {
        MineWhat::Boulder => STONE_FLATS,
        MineWhat::Motherlode => MOTHERLODE_FLATS,
        _ => VEIN_FLATS,
    };
    (0..n)
        .map(|i| {
            let a = slot as f64 * 1.7 + (i as f64 * 2.0 * PI) / n as f64;
            let r = match (i, what) {
                (0, _) => 0.0,
                (_, MineWhat::DVein) => VEIN_SPREAD / 2.0,
                (_, MineWhat::Motherlode) => MOTHERLODE_SPREAD,
                _ => VEIN_SPREAD,
            };
            [x + a.cos() * r, y, z + a.sin() * r]
        })
        .collect()
}

/// mineFlats' size: the item's own flat size times the node's scale.
pub fn mine_scale(what: MineWhat) -> f64 {
    match what {
        MineWhat::Boulder => STONE_SCALE,
        MineWhat::Motherlode => MOTHERLODE_SCALE,
        _ => VEIN_SCALE,
    }
}

/// mineRecord: the picture a node's flats draw: its metal's own item flat (`world_texture_record`, the template's),
/// or Lodestone's for a new ore and for loose stone.
pub fn mine_record(what: MineWhat, world_texture_record: Option<u16>) -> u16 {
    if what == MineWhat::Boulder {
        return LODESTONE_RECORD;
    }
    world_texture_record.unwrap_or(LODESTONE_RECORD)
}

/// mineNodeName: what a mine node is called, off its material's label ("Iron Ore" names "Iron Vein").
pub fn mine_node_name(what: MineWhat, material_label: &str) -> String {
    let metal = material_label.strip_suffix(" Ore").unwrap_or(material_label);
    match what {
        MineWhat::Boulder => "Boulder".to_string(),
        MineWhat::Motherlode => format!("Motherlode of {metal}"),
        _ => format!("{metal} Vein"),
    }
}

/// onPixel: whether a pixel-local (x, z) stands on the pixel's own ground, FOOT_INSET_M in.
pub fn on_pixel(x: f64, z: f64) -> bool {
    (FOOT_INSET_M..=PIXEL_M - FOOT_INSET_M).contains(&x) && (FOOT_INSET_M..=PIXEL_M - FOOT_INSET_M).contains(&z)
}

/// rockFoot: the point of a box's footprint ([x0, y0, z0, x1, y1, z1]) nearest (x, z), on its edge, pushed
/// ROCK_OFFSET out along the way from its centre.
pub fn rock_foot(b: [f64; 6], x: f64, z: f64) -> [f64; 2] {
    let (cx, cz) = ((b[0] + b[3]) / 2.0, (b[2] + b[5]) / 2.0);
    let mut qx = b[0].max(b[3].min(x));
    let mut qz = b[2].max(b[5].min(z));
    if qx > b[0] && qx < b[3] && qz > b[2] && qz < b[5] {
        let d = [qx - b[0], b[3] - qx, qz - b[2], b[5] - qz];
        let m = d.iter().enumerate().fold(0, |m, (i, v)| if *v < d[m] { i } else { m });
        match m {
            0 => qx = b[0],
            1 => qx = b[3],
            2 => qz = b[2],
            _ => qz = b[5],
        }
    }
    let (mut dx, mut dz) = (qx - cx, qz - cz);
    let l = dx.hypot(dz);
    let l = if l == 0.0 { 1.0 } else { l };
    dx /= l;
    dz /= l;
    [qx + dx * ROCK_OFFSET, qz + dz * ROCK_OFFSET]
}

/// footTargets: the sides a piece's foot may stand on, as far points for rock_foot to face: (x, z) first, then the
/// FOOT_SIDES bearings by how near they are to it.
pub fn foot_targets(b: [f64; 6], x: f64, z: f64) -> Vec<[f64; 2]> {
    let (cx, cz) = ((b[0] + b[3]) / 2.0, (b[2] + b[5]) / 2.0);
    let far = (b[3] - b[0]).max(b[5] - b[2]) + 10.0;
    let toward = (z - cz).atan2(x - cx);
    let mut sides: Vec<(f64, f64)> = (0..FOOT_SIDES)
        .map(|k| {
            let a = (k as f64 * 2.0 * PI) / FOOT_SIDES as f64;
            (a, (a - toward).sin().atan2((a - toward).cos()).abs())
        })
        .collect();
    dfo_js::sort_by(&mut sides, |p, q| {
        let d = p.1 - q.1;
        if d != 0.0 && !d.is_nan() {
            d
        } else {
            p.0 - q.0
        }
    });
    std::iter::once([x, z]).chain(sides.into_iter().map(|(a, _)| [cx + a.cos() * far, cz + a.sin() * far])).collect()
}

/// The tool in the hand while gathering: DFU's own weapon art (group Weapons, a template index, material Iron).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HandTool {
    pub template_index: u16,
    pub material: u8,
}

/// PICK_HAND (DFU's Warhammer), AXE_HAND (War Axe) and SICKLE_HAND (Tanto).
pub const PICK_HAND: HandTool = HandTool { template_index: 126, material: 0 };
pub const AXE_HAND: HandTool = HandTool { template_index: 128, material: 0 };
pub const SICKLE_HAND: HandTool = HandTool { template_index: 114, material: 0 };

/// The hand's weapon state while gathering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandState {
    Idle,
    StrikeDown,
    StrikeDownRight,
}

const STRIKE_FRAMES: f64 = 5.0;

fn swing_frame(swing: f64, state: HandState) -> (HandState, u32) {
    if swing > 0.0 {
        (state, (STRIKE_FRAMES - 1.0).min(((1.0 - swing) * STRIKE_FRAMES).floor()) as u32)
    } else {
        (HandState::Idle, 0)
    }
}

/// pickHandFrame: the pick's StrikeDown frame for a swing's phase (1 just struck, 0 none), Idle between swings.
pub fn pick_hand_frame(swing: f64) -> (HandState, u32) {
    swing_frame(swing, HandState::StrikeDown)
}

/// axeHandFrame: the axe's StrikeDownRight frame for a chop's phase, Idle between chops.
pub fn axe_hand_frame(swing: f64) -> (HandState, u32) {
    swing_frame(swing, HandState::StrikeDownRight)
}

// ---- herbs ----

pub const PATCH_FLATS: usize = 5;
pub const PATCH_SPREAD: f64 = 0.7;
pub const PATCH_SCALE: f64 = 1.6;

/// patchFlats: a patch's flats, one at its point and the rest in a ring turned by its slot.
pub fn patch_flats(slot: u32, local: [f64; 3]) -> Vec<[f64; 3]> {
    let [x, y, z] = local;
    let mut out = vec![local];
    for i in 1..PATCH_FLATS {
        let a = slot as f64 * 1.3 + (i as f64 * 2.0 * PI) / (PATCH_FLATS - 1) as f64;
        let r = PATCH_SPREAD * if i % 2 == 1 { 1.0 } else { 0.6 };
        out.push([x + a.cos() * r, y, z + a.sin() * r]);
    }
    out
}

/// herbsWet: rain or thunder falling on the player wets the herbs (the steady hand's window narrows: the act's).
pub fn herbs_wet(weather_word: &str) -> bool {
    matches!(weather_word, "rain" | "thunder")
}

// ---- trees ----

/// The stump a felled tree leaves (the archive's Tree Trunk where the table names one) and the logs at its foot.
pub const STUMP_RECORD: u16 = 19;
pub const STUMP_ARCHIVES: [u16; 4] = [504, 506, 508, 510];
pub const LOGS_RECORD: u16 = 31;
pub const LOGS_ARCHIVES: [u16; 2] = [504, 508];
/// The fall's length (s) and the angle it ends at (flat on the ground).
pub const FALL_S: f64 = 1.5;
pub const FALL_ANGLE: f64 = PI / 2.0;
/// Where a tree is struck: the trunk, this high above its root (m).
pub const TRUNK_LIFT: f64 = 1.2;
pub const JUNGLE_MARK_CLEAR: f64 = 0.6;

/// The stump's picture for a nature archive, if it has one.
pub fn stump_record(archive: u16) -> Option<u16> {
    STUMP_ARCHIVES.contains(&archive).then_some(STUMP_RECORD)
}

/// The logs' picture for a nature archive, if it has them.
pub fn logs_record(archive: u16) -> Option<u16> {
    LOGS_ARCHIVES.contains(&archive).then_some(LOGS_RECORD)
}

/// The felled tree's tilt `t` seconds into its fall (0 upright, FALL_ANGLE flat): slow, then all at once.
pub fn fall_angle(t: f64) -> f64 {
    let k = (t / FALL_S).min(1.0);
    FALL_ANGLE * k * k
}

/// felled: the way a tree tips (away from the player at `from`, world; `centre` its root and `tr` its pixel's
/// translation), as the batch's tip [dx, dz], and where its logs lie (0.8 m along it from the root).
pub fn fall_way(centre: [f64; 3], tr: [f64; 3], from: [f64; 3]) -> ([f64; 2], [f64; 3]) {
    let (mut dx, mut dz) = (centre[0] + tr[0] - from[0], centre[2] + tr[2] - from[2]);
    let l = dx.hypot(dz);
    if l < 1e-6 {
        (dx, dz) = (0.0, 1.0);
    } else {
        dx /= l;
        dz /= l;
    }
    ([dx, dz], [centre[0] + dx * 0.8, centre[1], centre[2] + dz * 0.8])
}

/// How near the feet take the logs (m).
pub const LOGS_TAKE_M: f64 = 1.5;

/// jungleTreeMark: a jungle tree's mark stands outside what it draws about its root: its trunk at its scale, or its
/// foot where its crown hangs to the ground, plus JUNGLE_MARK_CLEAR. `trunk`, `foot` and `hung` are the species'
/// measures (dfo-terrain's jungle tables), `scale` the flat's.
pub fn jungle_tree_mark(trunk: f64, foot: f64, hung: bool, scale: f64) -> Mark {
    Mark { pull: Some((if hung { foot } else { trunk }) * scale + JUNGLE_MARK_CLEAR), ..TREE_MARK }
}

/// sinkFelled's place for one flat: a felled tree stands below the ground by its height and a metre, the rest where
/// they grew (`centre` the drawn centre, `height` the flat's).
pub fn sunk_centre(centre: [f64; 3], height: f64, felled: bool) -> [f64; 3] {
    if felled {
        [centre[0], centre[1] - height - 1.0, centre[2]]
    } else {
        centre
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: [f64; 3], b: [f64; 3]) {
        for k in 0..3 {
            assert!((a[k] - b[k]).abs() < 1e-12, "{a:?} {b:?}");
        }
    }

    #[test]
    fn flats_match_js() {
        let v = mine_flats(MineWhat::Vein, 3, [10.0, 2.0, 20.0]);
        near(v[1], [10.275755573231176, 2.0, 20.35561055078828]);
        near(v[2], [9.554154442547983, 2.0, 20.061006056259195]);
        let b = mine_flats(MineWhat::Boulder, 1, [0.0; 3]);
        near(b[1], [-0.35747310183442016, 0.0, -0.27333675469076285]);
        near(mine_flats(MineWhat::DVein, 2, [1.0; 3])[1], [1.1585584410301084, 1.0, 0.8403622200790125]);
        let m = mine_flats(MineWhat::Motherlode, 5, [100.0, 3.0, -4.0]);
        assert_eq!(m.len(), 7);
        near(m[6], [100.27382748917972, 3.0, -2.934627527026568]);
        let p = patch_flats(4, [5.0, 6.0, 7.0]);
        near(p[1], [5.618418259004107, 6.0, 7.327961669910264]);
        near(p[4], [5.196777001946158, 6.0, 6.628949044597536]);
    }

    #[test]
    fn rock_foot_matches_js() {
        let b = [0.0, 0.0, 0.0, 4.0, 2.0, 6.0];
        assert_eq!(rock_foot(b, 10.0, 3.0), [4.4, 3.0]);
        let f = rock_foot(b, 1.0, 2.5);
        assert!((f[0] + 0.38805700005813276).abs() < 1e-12 && (f[1] - 2.4029857499854668).abs() < 1e-12);
        let f = rock_foot(b, 3.5, 5.9);
        assert!((f[0] - 3.678885438199983).abs() < 1e-12 && (f[1] - 6.357770876399966).abs() < 1e-12);
        let t = foot_targets(b, 10.0, 3.0);
        assert_eq!(t.len(), FOOT_SIDES + 1);
        assert_eq!(t[0], [10.0, 3.0]);
        assert_eq!(t[1], [2.0 + 16.0, 3.0]); // bearing 0 faces east, the way to (10, 3)
        assert!(on_pixel(0.5, 818.7) && !on_pixel(0.4, 10.0));
    }

    #[test]
    fn hands_wash_and_names() {
        assert_eq!(pick_hand_frame(0.0), (HandState::Idle, 0));
        assert_eq!(pick_hand_frame(1.0), (HandState::StrikeDown, 0));
        assert_eq!(pick_hand_frame(0.33), (HandState::StrikeDown, 3));
        assert_eq!(pick_hand_frame(0.01), (HandState::StrikeDown, 4));
        assert_eq!(axe_hand_frame(0.5), (HandState::StrikeDownRight, 2));
        assert_eq!(mine_wash(MineWhat::Vein, "ore:ebony"), Some([0.32, 0.28, 0.42]));
        assert_eq!(mine_wash(MineWhat::Boulder, "ore:ebony"), None);
        assert_eq!(mine_wash(MineWhat::Vein, "metal:iron"), None);
        assert_eq!(mine_record(MineWhat::Boulder, Some(63)), 66);
        assert_eq!(mine_record(MineWhat::Vein, Some(63)), 63);
        assert_eq!(mine_node_name(MineWhat::Vein, "Iron Ore"), "Iron Vein");
        assert_eq!(mine_node_name(MineWhat::Motherlode, "Ebony"), "Motherlode of Ebony");
        assert!(herbs_wet("thunder") && !herbs_wet("snow"));
    }

    #[test]
    fn trees_fall_and_mark() {
        // src/scenes/treeHost.js jungleTreeMark({ jungle: 0, js: 1.25 }) gave pull 10.975: species 0 hangs to the ground, foot 8.3.
        let m = jungle_tree_mark(1.44, 8.3, true, 1.25);
        assert!((m.pull.unwrap() - 10.975).abs() < 1e-12 && m.w == 2.6 && m.h == 3.4);
        assert_eq!(stump_record(506), Some(19));
        assert_eq!(logs_record(506), None);
        assert_eq!(fall_angle(3.0), FALL_ANGLE);
        assert_eq!(fall_angle(0.75), FALL_ANGLE * 0.25);
        let (tip, logs) = fall_way([0.0, 1.0, 0.0], [10.0, 0.0, 0.0], [10.0, 0.0, -4.0]);
        assert_eq!(tip, [0.0, 1.0]);
        assert_eq!(logs, [0.0, 1.0, 0.8]);
        assert_eq!(sunk_centre([1.0, 2.0, 3.0], 5.0, true), [1.0, -4.0, 3.0]);
    }
}
