//! The cosmetic auras and the Aura Armory's worn pieces (src/scenes/auraHost.js, and the pure picks of src/render/auraRing.js
//! and src/render/armoryPass.js): which wearers draw this frame, in what order, which pieces lie under a cape, and where a
//! sprite's painted body stands off its feet. What a player wears is the account service's word; nothing is decided here.
//!
//! The looks' meshes and programs (twenty-one of them) are dfo-render's when they are ported; this module hands them
//! the wearers.

/// The most auras a frame draws, and the farthest one is drawn from the eye (m).
pub const AURA_DRAW_MAX: usize = 32;
pub const AURA_RANGE_M: f64 = 90.0;
/// The clock every aura rate is whole over (s).
pub const AURA_CLOCK_PERIOD: f64 = 120.0;
/// The seconds an aura takes to kindle when it first stands.
pub const AURA_KINDLE_S: f64 = 0.8;
/// The seconds a peer's aura is remembered unseen before it is forgotten (so a blink does not kindle it again).
pub const AURA_FORGET_S: f64 = 2.0;
/// Past this a wearer's armory draws without embers and motes (m); past ARMORY_RANGE_M none; ARMORY_DRAW_MAX a frame.
pub const ARMORY_DETAIL_M: f64 = 25.0;
pub const ARMORY_RANGE_M: f64 = 60.0;
pub const ARMORY_DRAW_MAX: usize = 24;
/// The "Others' armory" choice's near reach (m).
pub const ARMORY_NEAR_M: f64 = 20.0;

/// What an aura hangs on the body beside its ring (src/render/auraRing.js AURA_LOOK's `mesh`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuraMesh {
    None,
    Cloak,
    Cape,
    Wings,
}

/// AURA_LOOK: each aura's id, its look number (the program the pass draws it with) and its mesh.
pub const AURA_LOOKS: [(&str, u8, AuraMesh); 21] = [
    ("dagonfire", 0, AuraMesh::None),
    ("oblivionward", 1, AuraMesh::None),
    ("radiance", 2, AuraMesh::None),
    ("shadowcloak", 3, AuraMesh::Cloak),
    ("seraphwings", 4, AuraMesh::Wings),
    ("resonance", 5, AuraMesh::None),
    ("turninghour", 6, AuraMesh::None),
    ("firsthour", 7, AuraMesh::None),
    ("maelstrom", 8, AuraMesh::None),
    ("beaconlight", 9, AuraMesh::None),
    ("burningstair", 10, AuraMesh::None),
    ("firstlight", 11, AuraMesh::None),
    ("lilacwarren", 12, AuraMesh::None),
    ("witchfire", 13, AuraMesh::None),
    ("eternal", 15, AuraMesh::Cape),
    ("sagesmoke", 14, AuraMesh::None),
    ("dominion", 16, AuraMesh::None),
    ("aetherium", 17, AuraMesh::None),
    ("gildedcoil", 18, AuraMesh::None),
    ("aetherwings", 19, AuraMesh::Wings),
    ("vampirichaze", 20, AuraMesh::None),
];

/// auraLookOf: an aura's look number and mesh; an id this client does not know draws as Dagon's fire.
pub fn aura_look(aura: &str) -> (u8, AuraMesh) {
    AURA_LOOKS.iter().find(|l| l.0 == aura).map_or((0, AuraMesh::None), |l| (l.1, l.2))
}

/// auraClock: the clock wrapped to its period, so no rate stutters at the wrap.
pub fn aura_clock(seconds: f64) -> f64 {
    ((seconds % AURA_CLOCK_PERIOD) + AURA_CLOCK_PERIOD) % AURA_CLOCK_PERIOD
}

/// auraSeedOf: a peer's seed 0..1 off its id (FNV-1a over each character's first UTF-16 unit, a share of 997).
pub fn aura_seed_of(id: &str) -> f64 {
    let mut h: u32 = 2166136261;
    for ch in id.chars() {
        let mut u = [0u16; 2];
        h = (h ^ ch.encode_utf16(&mut u)[0] as u32).wrapping_mul(16777619);
    }
    (h % 997) as f64 / 997.0
}

/// How far an aura has kindled at `now`, 0..1, since it was put on at `since`.
pub fn kindle(now: f64, since: f64) -> f64 {
    ((now - since) / AURA_KINDLE_S).min(1.0)
}

/// peerMounted: on a horse, a cart or a dragon (the pose's `rd`), or driving from a wagon's bench (`bench` 2).
pub fn peer_mounted(rd: bool, bench: i32) -> bool {
    rd || bench == 2
}

/// One body wearing an aura this frame.
#[derive(Clone, Debug, PartialEq)]
pub struct AuraWearer {
    pub id: String,
    /// The feet in the scene.
    pub at: [f64; 3],
    /// The body's facing (the cape hangs off its back).
    pub yaw: f64,
    /// A rider's cape is folded away.
    pub mounted: bool,
    pub aura: String,
    /// How far along the view's right a sprite's painted body stands off its feet (aura_sprite_across), m.
    pub across: f64,
}

/// auraWearers: the indices of `wearers` with an aura within AURA_RANGE_M of `eye`, nearest first, at most AURA_DRAW_MAX.
pub fn aura_wearers(wearers: &[AuraWearer], eye: [f64; 3]) -> Vec<usize> {
    let d2 = |w: &AuraWearer| (0..3).map(|k| (w.at[k] - eye[k]).powi(2)).sum::<f64>();
    let mut out: Vec<usize> = (0..wearers.len())
        .filter(|&i| !wearers[i].aura.is_empty() && d2(&wearers[i]) <= AURA_RANGE_M * AURA_RANGE_M)
        .collect();
    dfo_js::sort_by(&mut out, |&a, &b| d2(&wearers[a]) - d2(&wearers[b]));
    out.truncate(AURA_DRAW_MAX);
    out
}

/// auraClothOver: whether the wearer's cloth (a cloak or cape, not folded on a rider) covers their body from `eye`,
/// which stands on the side the back faces. Their pieces are drawn under it then.
pub fn aura_cloth_over(w: &AuraWearer, eye: [f64; 3]) -> bool {
    if !matches!(aura_look(&w.aura).1, AuraMesh::Cloak | AuraMesh::Cape) || w.mounted {
        return false;
    }
    let yaw = if w.yaw.is_finite() { w.yaw } else { 0.0 };
    (eye[0] - w.at[0]) * yaw.sin() + (eye[2] - w.at[2]) * yaw.cos() < 0.0
}

/// A sprite's figure as the sprite layers answer it: metres a picture pixel, the quad's own shift (m), and its chest
/// and head marks (pixels across from the middle).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpriteFigure {
    pub mpp: f64,
    pub shift: f64,
    pub chest: Option<f64>,
    pub head: Option<f64>,
}

/// auraSpriteAcross: where a sprite's painted body stands along the view's right from its feet (m), or 0.
pub fn aura_sprite_across(fig: Option<&SpriteFigure>) -> f64 {
    match fig {
        Some(f) if f.mpp > 0.0 => {
            (if f.shift.is_finite() { f.shift } else { 0.0 }) + f.chest.or(f.head).unwrap_or(0.0) * f.mpp
        }
        _ => 0.0,
    }
}

/// auraShiftAcross: each wearer moved `sign` times its `across` along `right` (on before the pass, back after it).
pub fn aura_shift_across(list: &mut [AuraWearer], right: [f64; 3], sign: f64) {
    for w in list {
        let a = if w.across.is_finite() { w.across * sign } else { 0.0 };
        if a != 0.0 {
            w.at[0] += right[0] * a;
            w.at[2] += right[2] * a;
        }
    }
}

/// The "Others' armory" choice: every peer's pieces, those near, or none (one's own always draws).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArmoryOthers {
    All,
    Near,
    None,
}

/// othersShown: whether a peer's pieces draw under the choice.
pub fn armory_others_shown(mode: ArmoryOthers, at: [f64; 3], eye: [f64; 3]) -> bool {
    match mode {
        ArmoryOthers::All => true,
        ArmoryOthers::Near => (at[0] - eye[0]).hypot(at[1] - eye[1]).hypot(at[2] - eye[2]) <= ARMORY_NEAR_M,
        ArmoryOthers::None => false,
    }
}

/// One body wearing an armory kit.
#[derive(Clone, Debug, PartialEq)]
pub struct KitWearer {
    pub id: String,
    pub at: [f64; 3],
    pub kit: String,
    /// Its pose has been read this frame (a body's bones, a sprite's figure or the rest pose).
    pub posed: bool,
}

/// armoryWearers: the indices of the kits within ARMORY_RANGE_M of `eye`, nearest first, at most ARMORY_DRAW_MAX.
pub fn armory_wearers(list: &[KitWearer], eye: [f64; 3]) -> Vec<usize> {
    let d = |w: &KitWearer| (w.at[0] - eye[0]).hypot(w.at[1] - eye[1]).hypot(w.at[2] - eye[2]);
    let mut out: Vec<usize> = (0..list.len())
        .filter(|&i| !list[i].kit.is_empty() && list[i].posed && d(&list[i]) <= ARMORY_RANGE_M)
        .collect();
    dfo_js::sort_by(&mut out, |&a, &b| d(&list[a]) - d(&list[b]));
    out.truncate(ARMORY_DRAW_MAX);
    out
}

/// armoryLayers: split the drawn kits into those under their wearer's cloth from `eye` (drawn before the auras) and
/// the rest (after). Answers (under, over) as indices into `kits`.
pub fn armory_layers(kits: &[KitWearer], auras: &[AuraWearer], eye: [f64; 3]) -> (Vec<usize>, Vec<usize>) {
    (0..kits.len()).partition(|&i| auras.iter().find(|a| a.id == kits[i].id).is_some_and(|a| aura_cloth_over(a, eye)))
}

/// mirroredVp: whether a view-projection's linear part mirrors the screen (its determinant turned positive).
pub fn mirrored_vp(m: &[f64; 16]) -> bool {
    m[0] * (m[5] * m[10] - m[9] * m[6]) - m[4] * (m[1] * m[10] - m[9] * m[2]) + m[8] * (m[1] * m[6] - m[5] * m[2]) > 0.0
}

/// cardRightOf: the right a sprite's card is drawn along: the view's first row, flipped under a mirrored projection.
pub fn card_right_of(proj: &[f64; 16], view: &[f64; 16]) -> [f64; 3] {
    let k = if mirrored_vp(proj) { -1.0 } else { 1.0 };
    [view[0] * k, view[4] * k, view[8] * k]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(id: &str, at: [f64; 3], aura: &str) -> AuraWearer {
        AuraWearer { id: id.into(), at, yaw: 0.0, mounted: false, aura: aura.into(), across: 0.0 }
    }

    #[test]
    fn seeds_and_clock_match_the_js() {
        // node: auraSeedOf('peer7'), auraSeedOf('é😀'), auraClock(-5), auraClock(250.5).
        assert_eq!(aura_seed_of("peer7"), 0.7412236710130391);
        assert_eq!(aura_seed_of("é😀"), 0.6890672016048145);
        assert_eq!(aura_clock(-5.0), 115.0);
        assert_eq!(aura_clock(250.5), 10.5);
        assert_eq!(aura_look("eternal"), (15, AuraMesh::Cape));
        assert_eq!(aura_look("nothing"), (0, AuraMesh::None));
        assert!((kindle(10.4, 10.0) - 0.5).abs() < 1e-12);
        assert_eq!(kindle(20.0, 10.0), 1.0);
    }

    #[test]
    fn wearers_are_the_near_ones_nearest_first() {
        // node: auraWearers over a..d from the origin answers d, b.
        let ws = [
            w("a", [100.0, 0.0, 0.0], "radiance"),
            w("b", [3.0, 0.0, 4.0], "eternal"),
            w("c", [1.0, 0.0, 0.0], ""),
            w("d", [0.0, 0.0, 2.0], "x"),
        ];
        assert_eq!(aura_wearers(&ws, [0.0; 3]), vec![3, 1]);
    }

    #[test]
    fn the_cloth_covers_from_behind_only() {
        let cape = AuraWearer { yaw: std::f64::consts::FRAC_PI_2, ..w("p", [0.0; 3], "eternal") };
        assert!(aura_cloth_over(&cape, [-1.0, 0.0, 0.0]));
        assert!(!aura_cloth_over(&cape, [1.0, 0.0, 0.0]));
        assert!(!aura_cloth_over(&AuraWearer { mounted: true, ..cape.clone() }, [-1.0, 0.0, 0.0]));
        assert!(!aura_cloth_over(&AuraWearer { aura: "radiance".into(), ..cape.clone() }, [-1.0, 0.0, 0.0]));
        let kits = [
            KitWearer { id: "p".into(), at: [0.0; 3], kit: "k".into(), posed: true },
            KitWearer { id: "q".into(), at: [0.0; 3], kit: "k".into(), posed: true },
        ];
        assert_eq!(armory_layers(&kits, &[cape], [-1.0, 0.0, 0.0]), (vec![0], vec![1]));
    }

    #[test]
    fn a_sprites_body_stands_off_its_feet() {
        // node: auraSpriteAcross({mpp:0.02,shift:0.1,marks:{chest:5,head:9}}) 0.2, without shift or chest 0.18.
        let f = SpriteFigure { mpp: 0.02, shift: 0.1, chest: Some(5.0), head: Some(9.0) };
        assert_eq!(aura_sprite_across(Some(&f)), 0.2);
        assert_eq!(aura_sprite_across(Some(&SpriteFigure { mpp: 0.02, head: Some(9.0), ..Default::default() })), 0.18);
        assert_eq!(aura_sprite_across(None), 0.0);
        let mut l = [AuraWearer { across: 0.5, ..w("a", [1.0, 0.0, 1.0], "eternal") }, w("b", [0.0; 3], "eternal")];
        aura_shift_across(&mut l, [0.6, 0.0, 0.8], 1.0);
        assert_eq!((l[0].at, l[1].at), ([1.3, 0.0, 1.4], [0.0; 3]));
    }

    #[test]
    fn the_armory_reads_range_choice_and_the_mirror() {
        let k = |x: f64, posed| KitWearer { id: "k".into(), at: [x, 0.0, 0.0], kit: "burningcrown".into(), posed };
        assert_eq!(armory_wearers(&[k(70.0, true), k(5.0, true), k(2.0, false), k(1.0, true)], [0.0; 3]), vec![3, 1]);
        assert!(armory_others_shown(ArmoryOthers::Near, [19.0, 0.0, 0.0], [0.0; 3]));
        assert!(!armory_others_shown(ArmoryOthers::Near, [21.0, 0.0, 0.0], [0.0; 3]));
        assert!(!armory_others_shown(ArmoryOthers::None, [0.0; 3], [0.0; 3]));
        // node: cardRightOf under the game's mirrored lens answers [-1, -0, -0].
        let proj = [-1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, -1.0, -1.0, 0.0, 0.0, -0.2, 0.0];
        let mut view = [0.0; 16];
        (view[0], view[5], view[10], view[15]) = (1.0, 1.0, 1.0, 1.0);
        assert!(mirrored_vp(&proj));
        assert_eq!(card_right_of(&proj, &view), [-1.0, 0.0, 0.0]);
    }
}
