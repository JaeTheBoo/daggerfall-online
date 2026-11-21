//! src/world/interior/fabricInteriorKit.js: the Daggerfall pieces a fabric building's interior is laid from (classic units, forty a
//! metre), measured off its own models: the kit's cell, storey and inset, the building sets, the pieces and their
//! shifts, the door and the ladder, the furniture's extents, and what each pool's building is laid out as.

/// A kit cell's side and a storey's pitch; a wall's face stands KIT_INSET in from its cell's edge.
pub const KIT_CELL: f64 = 128.0;
pub const KIT_STOREY: f64 = 129.0;
pub const KIT_INSET: f64 = 6.0;

/// The building sets' texture archives, by the model id's hundreds digit.
pub const KIT_SET_ARCHIVES: [u32; 9] = [116, 128, 137, 140, 144, 160, 163, 166, 171];

/// KIT_PIECE: the pieces at set 0.
pub mod piece {
    pub const FLOOR: i32 = 1000;
    pub const CEILING: i32 = 2000;
    pub const DOORWAY: i32 = 3000;
    pub const EXIT: i32 = 3002;
    pub const WALL: i32 = 3004;
    pub const WINDOW: i32 = 3018;
    pub const POST: i32 = 4000;
    pub const STAIR: i32 = 31023;
}

/// kitModel: a piece's model id in a set.
pub fn kit_model(piece: i32, set: i32) -> i32 {
    piece + 100 * set
}

/// KIT_SHIFT: a set's piece whose geometry is set 0's moved (x, up, z).
pub fn kit_shift(id: i32) -> Option<[f64; 3]> {
    Some(match id {
        2400 | 2600 | 2800 => [0.0, 128.0, -1.0],
        3218 | 3318 | 3518 | 3802 | 3804 | 3818 => [58.0, 64.0, 0.0],
        3800 => [61.0, 64.0, 0.0],
        4500 | 4800 => [-64.0, 64.0, 57.0],
        31623 => [0.0, 128.0, 0.0],
        _ => return None,
    })
}

/// KIT_MEASURE.
pub mod measure {
    pub const WALL_HALF: f64 = 58.0;
    pub const WALL_HALF_H: f64 = 63.0;
    pub const DOORWAY_BACK: f64 = 3.0;
    pub const EXIT_DOOR_MID: f64 = -25.0;
    pub const POST_FACE: f64 = 1.0;
    pub const FLOOR_BOX: [f64; 4] = [-64.0, 64.0, -64.0, 64.0];
    pub const CEILING_BOX: [f64; 4] = [-64.0, 64.0, -63.0, 65.0];
}

/// KIT_DOOR: Daggerfall's action door in a 3000 doorway.
pub mod door {
    pub const ALONG: f64 = 23.0;
    pub const OUT: f64 = 71.0;
    pub const Y: i32 = -45;
    pub const Y_ROTATION: i32 = 1536;
    pub const OPEN_ROTATION: i16 = 90;
    pub const INDEX: u8 = 0;
    pub const UNKNOWN: u8 = 10;
}

/// KIT_LADDER: DaggerfallInterior's ladder model.
pub const KIT_LADDER: i32 = 41409;

/// The side a piece stands against a wall by (the face its model does not carry), or none (it stands free).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Back {
    MinusZ,
    PlusZ,
    MinusX,
    Free,
}

/// A FURNITURE entry: its extent at rest [x0, x1, z0, z1], its height, its back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Furniture {
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
    pub h: f64,
    pub back: Back,
}

/// FURNITURE: each prop by its id.
pub fn furniture(id: i32) -> Option<Furniture> {
    use Back::*;
    let (b, back) = match id {
        41000 => ([-51, 37, -32, 32, 19], MinusX),
        41001 => ([-48, 35, -20, 21, 25], MinusX),
        41002 => ([-53, 43, -27, 26, 85], MinusX),
        41003 | 41800 => ([-36, 36, -17, 21, 92], MinusZ),
        41004 | 41801 => ([-68, 68, -17, 21, 92], MinusZ),
        41032 | 41037 | 41804 => ([-18, 18, -8, 10, 72], MinusZ),
        41051 => ([-21, 21, -8, 10, 71], MinusZ),
        41033 => ([-17, 17, -8, 8, 34], MinusZ),
        41034 => ([-18, 18, -6, 6, 35], MinusZ),
        41007 | 41008 | 41802 | 41803 => ([-17, 17, -11, 11, 24], Free),
        41811 => ([-13, 13, -13, 13, 21], Free),
        41812 => ([-13, 13, -13, 14, 21], Free),
        41813 => ([-12, 12, -12, 12, 20], Free),
        41818 => ([-12, 12, -12, 12, 23], Free),
        41822 => ([-16, 16, -16, 16, 31], Free),
        41826 => ([-15, 15, -15, 15, 16], Free),
        41827 => ([-19, 19, -19, 19, 24], Free),
        41829 => ([-19, 19, -19, 19, 16], Free),
        41831 => ([-19, 19, -16, 16, 24], Free),
        41832 => ([-26, 26, -26, 26, 52], Free),
        41108 => ([-35, 35, -24, 24, 31], Free),
        41112 => ([-46, 46, -19, 19, 26], Free),
        41109 => ([-60, 60, -26, 25, 33], Free),
        41121 => ([-82, 82, -24, 24, 31], Free),
        41126 => ([-40, 40, -14, 13, 38], Free),
        41100 => ([-17, 16, -17, 13, 50], MinusZ),
        41102 => ([-12, 13, -13, 11, 54], MinusZ),
        41103 => ([-14, 15, -14, 11, 46], MinusZ),
        41105 | 41106 => ([-36, 36, -10, 10, 22], Free),
        41116 => ([-32, 32, -10, 10, 50], MinusZ),
        41117 => ([-44, 44, -29, 15, 62], MinusZ),
        41005 | 41012 => ([-26, 26, -4, 9, 74], PlusZ),
        41006 | 41013 | 41044 => ([-45, 45, -4, 9, 68], PlusZ),
        41018 => ([-26, 26, -9, 4, 74], MinusZ),
        41019 => ([-45, 45, -9, 4, 74], MinusZ),
        41026 | 41031 | 41040 => ([-48, 48, -6, 6, 72], MinusZ),
        41028 => ([-28, 28, -10, 10, 54], MinusZ),
        41036 => ([-18, 18, -8, 10, 72], MinusZ),
        41049 => ([-24, 24, -5, 5, 72], MinusZ),
        41011 | 41042 | 41046 => ([-45, 45, -12, 12, 68], Free),
        41014 => ([-26, 26, -12, 12, 74], Free),
        41015 => ([-45, 45, -12, 12, 76], Free),
        41016 | 41047 => ([-24, 24, -8, 8, 72], Free),
        41017 | 41029 | 41048 => ([-48, 48, -12, 12, 72], Free),
        41020 => ([-11, 11, -11, 11, 38], Free),
        41409 => ([-28, 28, -3, 5, 126], PlusZ),
        _ => return None,
    };
    let [x0, x1, z0, z1, h] = b.map(|v: i32| v as f64);
    Some(Furniture { x0, x1, z0, z1, h, back })
}

/// FURNITURE[id], for an id the kit has.
pub(crate) fn furn(id: i32) -> Furniture {
    furniture(id).unwrap_or_else(|| panic!("no furniture {id}"))
}

/// TALL: a piece taller than this is not stood against a window if another wall will take it.
pub const TALL: f64 = 60.0;

/// POOL_SHELVES: the shelves a building keeps, by its pool.
pub fn pool_shelves(pool: &str) -> Option<&'static [i32]> {
    Some(match pool {
        "alchemist" => &[41042, 41040, 41031, 41019, 41046],
        "armorer" => &[41048, 41031, 41028, 41047],
        "bank" => &[41019, 41018],
        "bookseller" => &[41015, 41017, 41026, 41019, 41018],
        "clothing" => &[41011, 41013, 41036],
        "furniture" => &[41019, 41018],
        "gems" => &[41042, 41044, 41011, 41006, 41018],
        "general" => &[41046, 41040, 41006, 41029, 41012],
        "library" => &[41015, 41019, 41018, 41017],
        "mages" => &[41016, 41015, 41019, 41017, 41018],
        "fighters" => &[41049, 41015, 41019, 41017],
        "pawn" => &[41040, 41046, 41029, 41005, 41012],
        "weaponsmith" => &[41048, 41031, 41040, 41049],
        "tavern" => &[41018, 41005],
        "house1" => &[41005, 41012, 41040, 41019],
        "house2" => &[41031, 41018, 41028, 41037],
        "house3" => &[41019, 41037, 41029, 41013],
        "house4" => &[41015, 41011, 41006, 41016],
        "temple" => &[41006, 41019, 41015],
        "thieves" => &[41031, 41018, 41028, 41037],
        _ => return None,
    })
}

/// PIECES: what a room part is furnished with.
pub fn pieces_of(part: &str) -> &'static [i32] {
    match part {
        "bed" => &[41000, 41001],
        "bedWealthy" => &[41002, 41000],
        "wardrobe" => &[41003, 41800, 41004, 41801],
        "cupboard" => &[41032, 41037, 41051, 41804],
        "dresser" => &[41034, 41033],
        "cabinet" => &[41007, 41008, 41802, 41803],
        "chest" => &[41811, 41812, 41813],
        "crate" => &[41822, 41826, 41827, 41829, 41831, 41832, 41818],
        "table" => &[41108, 41112],
        "bigTable" => &[41109, 41121],
        "counter" => &[41126],
        "chair" => &[41100, 41102, 41103],
        "bench" => &[41105, 41106],
        "hearth" => &[41116, 41117],
        "pedestal" => &[41020],
        _ => panic!("no pieces {part}"),
    }
}

/// POOL_KIND: what a pool's building is laid out as.
pub fn pool_kind(pool: &str) -> Option<&'static str> {
    Some(match pool {
        "house1" | "house2" | "house3" | "house4" | "thieves" => "house",
        "tavern" => "tavern",
        "mages" | "fighters" => "guild",
        "bank" => "bank",
        "library" => "library",
        "alchemist" | "armorer" | "bookseller" | "clothing" | "furniture" | "gems" | "general" | "pawn"
        | "weaponsmith" => "shop",
        "temple" => "temple",
        _ => return None,
    })
}

/// POOL_SETS: the building sets a pool's (or a kind's) building wears.
pub fn pool_sets(name: &str) -> Option<&'static [i32]> {
    Some(match name {
        "house1" => &[3, 4],
        "house2" | "thieves" => &[0, 4, 7],
        "house3" => &[0, 7],
        "house4" => &[0, 3, 4],
        "tavern" => &[3, 5],
        "mages" => &[2],
        "fighters" => &[0, 3],
        "bank" => &[3, 4],
        "library" => &[2, 3],
        "shop" => &[0, 4],
        "temple" => &[6],
        _ => return None,
    })
}
