//! `src/systems/quest/markerCuration.js`: the town packs' quest markers no player can reach, each moved to its
//! measured floor spot.
//!
//! The table keys each interior design by the pack that lays it out, the block and the building's record; a marker of
//! that record at that very position (block units, y down) stands at its floor spot instead. Only a block a town pack
//! serves under a name the listed pack carries is moved; Daggerfall's own blocks are as they were. Whether a pack
//! carries a block file is the asset registry's answer (`worldDataVendorCarries`), handed in as `carries`.

use dfo_quest::resource::{Marker, Site};
use dfo_quest::Quest;
use serde_json::{json, Value};

use crate::js::round;

/// One curated marker: its editor record (11 a person or foe, 18 an item), where it stands and its floor spot, both
/// in the block's own units (y down).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CuratedMarker {
    /// The editor record.
    pub record: i32,
    /// Where the pack put it.
    pub at: [i32; 3],
    /// Its floor spot.
    pub to: [i32; 3],
}

/// One interior design and every place a pack lays it out: (pack, block, record).
#[derive(Clone, Copy, Debug)]
pub struct CuratedDesign {
    /// The design's name.
    pub design: &'static str,
    /// Its building type.
    pub building_type: i32,
    /// Where it stands (`where`).
    pub places: &'static [(&'static str, &'static str, i32)],
    /// Its unreachable markers.
    pub markers: &'static [CuratedMarker],
}

/// `MeshReader.GlobalScale`.
const UNIT: f64 = 0.025;

/// The block a building stands in, as the door served it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ServedBlock {
    /// The block's own name.
    pub name: Option<String>,
    /// The name the town lays it under (the door's), where it differs.
    pub served_name: Option<String>,
    /// A town pack served it (`fromWorldData`).
    pub from_world_data: bool,
}

/// `blockReplacementFilename`: the block file a pack serves a block by.
pub fn block_replacement_filename(name: &str) -> String {
    format!("{name}.json")
}

/// `curatedMarkerSpot`: where a building's quest marker stands - its floor spot where the curation moves it, else
/// `None`. `carries(pack, file)` is the asset registry's `worldDataVendorCarries`.
pub fn curated_marker_spot(
    block: &ServedBlock,
    record_index: i32,
    texture_record: Option<i32>,
    pos: [i64; 3],
    carries: &dyn Fn(&str, &str) -> bool,
) -> Option<[i32; 3]> {
    let name = block.served_name.as_deref().or(block.name.as_deref()).filter(|n| !n.is_empty())?;
    if !block.from_world_data {
        return None;
    }
    let file = block_replacement_filename(name);
    for d in &CURATED_QUEST_MARKERS {
        for (pack, b, r) in d.places {
            if *b != name || *r != record_index || !carries(pack, &file) {
                continue;
            }
            let hit = d
                .markers
                .iter()
                .find(|k| Some(k.record) == texture_record && k.at.iter().zip(pos).all(|(a, p)| i64::from(*a) == p));
            if let Some(m) = hit {
                return Some(m.to);
            }
        }
    }
    None
}

/// `curateSiteMarkers`: a building site enumerated before the curation, its markers moved where the curation moves
/// them (the spawn list, the item list and the selected marker), each keeping where it stood (`curatedFrom`, in its
/// saved fields) for the foe a save stood there. Answers how many moved. The selected marker's record is its saved
/// `markerType`.
pub fn curate_site_markers(
    site: &mut Site,
    block: &ServedBlock,
    record_index: i32,
    carries: &dyn Fn(&str, &str) -> bool,
) -> usize {
    let mut moved = 0;
    let mut mend = |m: &mut Marker, record: Option<i32>| {
        let p = m.pos;
        let at = [round(p[0] / UNIT), round(-p[1] / UNIT) + 0.0, round(p[2] / UNIT)];
        if at.iter().any(|v| !v.is_finite()) {
            return;
        }
        let Some(spot) = curated_marker_spot(block, record_index, record, at.map(|v| v as i64), carries) else {
            return;
        };
        let to = [f64::from(spot[0]) * UNIT, -f64::from(spot[1]) * UNIT, f64::from(spot[2]) * UNIT];
        m.pos = to;
        if let Some(raw) = m.raw.as_mut() {
            let from = raw.get("flatPosition").cloned().unwrap_or_else(|| xyz(p));
            raw.insert("curatedFrom".into(), from);
            raw.insert("flatPosition".into(), xyz(to));
        }
        moved += 1;
    };
    for m in &mut site.spawn_markers {
        mend(m, Some(11));
    }
    for m in &mut site.item_markers {
        mend(m, Some(18));
    }
    let record = site.selected.raw.as_ref().and_then(|r| r.get("markerType")).and_then(Value::as_i64).map(|v| v as i32);
    mend(&mut site.selected, record);
    moved
}

fn xyz(p: [f64; 3]) -> Value {
    json!({ "x": p[0], "y": p[1], "z": p[2] })
}

fn curated_from(m: &Marker) -> Option<[f64; 3]> {
    let c = m.raw.as_ref()?.get("curatedFrom")?;
    let n = |k: &str| c.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
    Some([n("x"), n("y"), n("z")])
}

/// `mendedFoeSpot`: where the foe a restored behaviour stands for (by its quest and symbol name) was stood by a marker
/// the curation moved: (the marker's old flat position, its new one); else `None`.
pub fn mended_foe_spot(q: &Quest, symbol: &str) -> Option<([f64; 3], [f64; 3])> {
    if symbol.is_empty() {
        return None;
    }
    for r in &q.resources {
        let Some(sd) = r.place().and_then(|p| p.site.as_ref()) else { continue };
        for m in std::iter::once(&sd.selected).chain(&sd.spawn_markers) {
            let Some(from) = curated_from(m) else { continue };
            let holds =
                m.targets.and_then(|h| q.marker_lists.get(h)).is_some_and(|l| l.iter().any(|s| s.name == symbol));
            if holds {
                return Some((from, m.pos));
            }
        }
    }
    None
}

/// The list `tools/townQuestMarkers.mjs` prints (`CURATED_QUEST_MARKERS`).
pub const CURATED_QUEST_MARKERS: [CuratedDesign; 20] = [
    CuratedDesign {
        design: "PAWNGM00.RMB#0",
        building_type: 20,
        places: &[
            ("beautiful-villages", "PAWNGM00.RMB", 0),
            ("beautiful-villages", "RESIBM01.RMB", 3),
            ("beautiful-villages", "RESIGM02.RMB", 2),
            ("beautiful-villages", "TVRNBM00.RMB", 2),
            ("beautiful-cities", "MAGEGA04.RMB", 9),
            ("beautiful-cities", "MANRBL00.RMB", 1),
            ("beautiful-cities", "PAWNBL00.RMB", 9),
            ("beautiful-cities", "PAWNBL00.RMB", 14),
            ("beautiful-cities", "PAWNGL00.RMB", 2),
            ("beautiful-cities", "PAWNGL00.RMB", 7),
            ("beautiful-cities", "RESIBL00.RMB", 0),
            ("beautiful-cities", "RESIBL00.RMB", 3),
            ("beautiful-cities", "RESIGL00.RMB", 0),
            ("beautiful-cities", "RESIGL04.RMB", 0),
            ("beautiful-cities", "TVRNBL01.RMB", 4),
            ("beautiful-cities", "TVRNBL04.RMB", 2),
            ("beautiful-cities", "TVRNBL04.RMB", 4),
            ("beautiful-cities", "TVRNBL04.RMB", 5),
            ("beautiful-cities", "TVRNGL01.RMB", 4),
            ("beautiful-cities", "TVRNGL01.RMB", 5),
        ],
        markers: &[CuratedMarker { record: 18, at: [-354, 0, -100], to: [-300, 0, -43] }],
    },
    CuratedDesign {
        design: "RESIGM02.RMB#3",
        building_type: 20,
        places: &[
            ("beautiful-villages", "RESIGM02.RMB", 3),
            ("beautiful-villages", "RESIGM02.RMB", 5),
            ("beautiful-villages", "TVRNBM00.RMB", 5),
            ("beautiful-villages", "TVRNBM01.RMB", 4),
            ("beautiful-villages", "TVRNBS00.RMB", 0),
            ("beautiful-villages", "TVRNGM01.RMB", 4),
            ("beautiful-cities", "ARMRBL00.RMB", 15),
            ("beautiful-cities", "MAGEBA02.RMB", 4),
            ("beautiful-cities", "MAGEBA02.RMB", 7),
            ("beautiful-cities", "MANRBL00.RMB", 3),
            ("beautiful-cities", "PAWNGL00.RMB", 12),
            ("beautiful-cities", "RESIBL04.RMB", 0),
            ("beautiful-cities", "TVRNBL01.RMB", 2),
            ("beautiful-cities", "TVRNBL04.RMB", 0),
            ("beautiful-cities", "TVRNBL04.RMB", 1),
            ("beautiful-cities", "TVRNGL04.RMB", 5),
            ("beautiful-cities", "WALLAA09.TVRNBS00.RMB", 4),
        ],
        markers: &[CuratedMarker { record: 18, at: [-354, 0, -100], to: [-300, 0, -43] }],
    },
    CuratedDesign {
        design: "GENRAS03.RMB#4",
        building_type: 18,
        places: &[
            ("beautiful-villages", "GENRAS03.RMB", 4),
            ("beautiful-villages", "MANRAS02.RMB", 0),
            ("beautiful-villages", "RESIAS02.RMB", 7),
            ("beautiful-villages", "TEMPASA1.RMB", 2),
            ("beautiful-villages", "TEMPASD1.RMB", 4),
            ("beautiful-villages", "TVRNAM03.RMB", 10),
            ("beautiful-cities", "BANKAL03.RMB", 13),
            ("beautiful-cities", "BOOKAL01.RMB", 12),
            ("beautiful-cities", "GENRAL02.RMB", 1),
            ("beautiful-cities", "KOWLAL00.RMB", 14),
            ("beautiful-cities", "KSCAAL01.RMB", 7),
            ("beautiful-cities", "MAGEAA12.RMB", 4),
            ("beautiful-cities", "TVRNAL10.RMB", 2),
            ("beautiful-cities", "WALLAA10.TVRNAS01.RMB", 5),
            ("beautiful-cities", "WALLAA11.TVRNAS00.RMB", 9),
            ("beautiful-cities", "WALLAA11.TVRNAS02.RMB", 8),
        ],
        markers: &[CuratedMarker { record: 18, at: [-131, 131, 100], to: [-108, 0, 132] }],
    },
    CuratedDesign {
        design: "ARMRAM02.RMB#4",
        building_type: 18,
        places: &[
            ("beautiful-villages", "ARMRAM02.RMB", 4),
            ("beautiful-villages", "BANKAM02.RMB", 3),
            ("beautiful-villages", "BANKAM02.RMB", 13),
            ("beautiful-villages", "GEMSAM02.RMB", 10),
            ("beautiful-villages", "PAWNAM01.RMB", 4),
            ("beautiful-villages", "TVRNAS04.RMB", 3),
            ("beautiful-cities", "ARMRAL01.RMB", 13),
            ("beautiful-cities", "DARKAA02.RMB", 8),
            ("beautiful-cities", "KHORAL00.RMB", 12),
            ("beautiful-cities", "MAGEAA04.RMB", 2),
            ("beautiful-cities", "TEMPAAD0.RMB", 10),
            ("beautiful-cities", "TVRNAL09.RMB", 2),
            ("beautiful-cities", "TVRNAL09.RMB", 8),
        ],
        markers: &[CuratedMarker { record: 11, at: [36, 148, -72], to: [30, 0, -80] }],
    },
    CuratedDesign {
        design: "ALCHAM00.RMB#4",
        building_type: 18,
        places: &[
            ("beautiful-villages", "ALCHAM00.RMB", 4),
            ("beautiful-villages", "GENRAS04.RMB", 4),
            ("beautiful-villages", "TEMPASG0.RMB", 8),
            ("beautiful-cities", "DARKAA01.RMB", 2),
            ("beautiful-cities", "DARKAA01.RMB", 8),
            ("beautiful-cities", "FIGHAA00.RMB", 7),
            ("beautiful-cities", "KSCAAL00.RMB", 9),
            ("beautiful-cities", "LIBRAL02.RMB", 1),
            ("beautiful-cities", "TEMPAAD0.RMB", 5),
            ("beautiful-cities", "TEMPAAD0.RMB", 21),
            ("beautiful-cities", "TEMPAAG0.RMB", 6),
            ("beautiful-cities", "TVRNAL08.RMB", 6),
        ],
        markers: &[CuratedMarker { record: 11, at: [52, 128, -192], to: [4, 0, -100] }],
    },
    CuratedDesign {
        design: "BANKAM01.RMB#4",
        building_type: 18,
        places: &[
            ("beautiful-villages", "BANKAM01.RMB", 4),
            ("beautiful-villages", "MANRAS02.RMB", 3),
            ("beautiful-villages", "PAWNAM00.RMB", 7),
            ("beautiful-villages", "TVRNAM07.RMB", 9),
            ("beautiful-villages", "TVRNAS08.RMB", 5),
            ("beautiful-cities", "GEMSAL00.RMB", 7),
            ("beautiful-cities", "GEMSAL00.RMB", 8),
            ("beautiful-cities", "KRAVAL01.RMB", 11),
            ("beautiful-cities", "KROSAL01.RMB", 9),
            ("beautiful-cities", "LIBRAL01.RMB", 4),
            ("beautiful-cities", "LIBRAL02.RMB", 11),
            ("beautiful-cities", "WALLAA11.TVRNAS01.RMB", 8),
        ],
        markers: &[CuratedMarker { record: 11, at: [4, 126, 256], to: [-64, 0, 60] }],
    },
    CuratedDesign {
        design: "GEMSAM01.RMB#12",
        building_type: 18,
        places: &[
            ("beautiful-villages", "GEMSAM01.RMB", 12),
            ("beautiful-villages", "TEMPASD0.RMB", 1),
            ("beautiful-cities", "BOOKAL00.RMB", 12),
            ("beautiful-cities", "BOOKAL01.RMB", 13),
            ("beautiful-cities", "KDRAAL00.RMB", 9),
            ("beautiful-cities", "KOWLAL00.RMB", 5),
            ("beautiful-cities", "TEMPAAD0.RMB", 0),
            ("beautiful-cities", "TEMPAAD0.RMB", 17),
            ("beautiful-cities", "TEMPAAE0.RMB", 11),
            ("beautiful-cities", "THIEAL00.RMB", 13),
            ("beautiful-cities", "TVRNAL09.RMB", 4),
            ("beautiful-cities", "WALLAA10.TVRNAS01.RMB", 6),
        ],
        markers: &[CuratedMarker { record: 11, at: [-24, 125, 52], to: [28, -2, 216] }],
    },
    CuratedDesign {
        design: "GENRAM00.RMB#8",
        building_type: 18,
        places: &[
            ("beautiful-villages", "GENRAM00.RMB", 8),
            ("beautiful-villages", "GENRAM02.RMB", 3),
            ("beautiful-cities", "ALCHAL01.RMB", 7),
            ("beautiful-cities", "DARKAA02.RMB", 2),
            ("beautiful-cities", "KHORAL01.RMB", 8),
            ("beautiful-cities", "KROSAL00.RMB", 1),
            ("beautiful-cities", "KROSAL00.RMB", 10),
            ("beautiful-cities", "MAGEAA04.RMB", 13),
            ("beautiful-cities", "TEMPAAC0.RMB", 16),
            ("beautiful-cities", "TVRNAL06.RMB", 4),
            ("beautiful-cities", "TVRNAL08.RMB", 10),
        ],
        markers: &[CuratedMarker { record: 18, at: [-192, -128, 44], to: [-198, 0, 170] }],
    },
    CuratedDesign {
        design: "BANKAM00.RMB#2",
        building_type: 18,
        places: &[
            ("beautiful-villages", "BANKAM00.RMB", 2),
            ("beautiful-villages", "BANKAM02.RMB", 10),
            ("beautiful-villages", "CLOTAS01.RMB", 6),
            ("beautiful-villages", "GEMSAM00.RMB", 7),
            ("beautiful-villages", "THIEAM00.RMB", 3),
            ("beautiful-cities", "KHORAL00.RMB", 14),
            ("beautiful-cities", "MAGEAA04.RMB", 7),
            ("beautiful-cities", "MAGEAA13.RMB", 1),
            ("beautiful-cities", "PAWNAL03.RMB", 7),
        ],
        markers: &[CuratedMarker { record: 11, at: [-194, -128, 62], to: [-216, 0, 170] }],
    },
    CuratedDesign {
        design: "BANKAM00.RMB#7",
        building_type: 18,
        places: &[
            ("beautiful-villages", "BANKAM00.RMB", 7),
            ("beautiful-villages", "GENRAM00.RMB", 3),
            ("beautiful-villages", "MANRAS01.RMB", 0),
            ("beautiful-villages", "THIEAM00.RMB", 9),
            ("beautiful-cities", "BANKAL01.RMB", 2),
            ("beautiful-cities", "BANKAL01.RMB", 9),
            ("beautiful-cities", "KHORAL01.RMB", 4),
            ("beautiful-cities", "PAWNAL03.RMB", 4),
            ("beautiful-cities", "TVRNAL04.RMB", 13),
        ],
        markers: &[CuratedMarker { record: 11, at: [-184, -128, -7], to: [-194, 0, 180] }],
    },
    CuratedDesign {
        design: "GEMSAM03.RMB#12",
        building_type: 18,
        places: &[
            ("beautiful-villages", "GEMSAM03.RMB", 12),
            ("beautiful-villages", "TEMPASA0.RMB", 18),
            ("beautiful-villages", "TVRNAM05.RMB", 0),
            ("beautiful-cities", "FIGHAA01.RMB", 13),
            ("beautiful-cities", "KOWLAL01.RMB", 11),
            ("beautiful-cities", "TEMPAAA0.RMB", 7),
            ("beautiful-cities", "TVRNAL05.RMB", 8),
            ("beautiful-cities", "WALLAA10.TVRNAS01.RMB", 11),
        ],
        markers: &[CuratedMarker { record: 11, at: [80, 128, 234], to: [-148, 1, 154] }],
    },
    CuratedDesign {
        design: "BANKAM01.RMB#1",
        building_type: 18,
        places: &[
            ("beautiful-villages", "BANKAM01.RMB", 1),
            ("beautiful-cities", "BANKAL01.RMB", 10),
            ("beautiful-cities", "GEMSAL01.RMB", 11),
            ("beautiful-cities", "KFLAAL00.RMB", 6),
            ("beautiful-cities", "KFLAAL00.RMB", 10),
            ("beautiful-cities", "MAGEAA11.RMB", 5),
            ("beautiful-cities", "TEMPAAD0.RMB", 3),
        ],
        markers: &[CuratedMarker { record: 11, at: [120, 128, 8], to: [160, -2, -214] }],
    },
    CuratedDesign {
        design: "TEMPASF0.RMB#7",
        building_type: 18,
        places: &[
            ("beautiful-villages", "TEMPASF0.RMB", 7),
            ("beautiful-cities", "GENRAL01.RMB", 16),
            ("beautiful-cities", "MAGEAA10.RMB", 1),
            ("beautiful-cities", "MAGEAA10.RMB", 10),
            ("beautiful-cities", "TEMPAAF0.RMB", 16),
            ("beautiful-cities", "TVRNAL00.RMB", 15),
            ("beautiful-cities", "TVRNAL00.RMB", 16),
        ],
        markers: &[CuratedMarker { record: 11, at: [-118, 127, -324], to: [-38, 0, -152] }],
    },
    CuratedDesign {
        design: "DARKAA01.RMB#11",
        building_type: 18,
        places: &[
            ("beautiful-cities", "DARKAA01.RMB", 11),
            ("beautiful-cities", "GEMSAL02.RMB", 8),
            ("beautiful-cities", "KFLAAL00.RMB", 8),
            ("beautiful-cities", "MAGEAA01.RMB", 7),
            ("beautiful-cities", "MAGEAA06.RMB", 8),
            ("beautiful-cities", "TVRNAL08.RMB", 1),
        ],
        markers: &[CuratedMarker { record: 11, at: [-68, 150, -116], to: [-72, 0, -97] }],
    },
    CuratedDesign {
        design: "GEMSAM02.RMB#13",
        building_type: 18,
        places: &[
            ("beautiful-villages", "GEMSAM02.RMB", 13),
            ("beautiful-villages", "TVRNAM00.RMB", 13),
            ("beautiful-villages", "WEAPAS00.RMB", 4),
            ("beautiful-cities", "GEMSAL03.RMB", 2),
            ("beautiful-cities", "TVRNAL04.RMB", 4),
            ("beautiful-cities", "TVRNAL09.RMB", 10),
        ],
        markers: &[CuratedMarker { record: 11, at: [-200, -138, 88], to: [-174, 0, 86] }],
    },
    CuratedDesign {
        design: "TVRNAS01.RMB#1",
        building_type: 18,
        places: &[
            ("beautiful-villages", "TVRNAS01.RMB", 1),
            ("beautiful-cities", "KOWLAL01.RMB", 5),
            ("beautiful-cities", "MAGEAA00.RMB", 16),
            ("beautiful-cities", "MAGEAA00.RMB", 17),
            ("beautiful-cities", "MAGEAA12.RMB", 7),
        ],
        markers: &[CuratedMarker { record: 11, at: [76, 127, 270], to: [-44, -2, 170] }],
    },
    CuratedDesign {
        design: "RESIAS09.RMB#5",
        building_type: 18,
        places: &[
            ("beautiful-villages", "RESIAS09.RMB", 5),
            ("beautiful-villages", "TEMPASH0.RMB", 4),
            ("beautiful-cities", "FIGHAA01.RMB", 9),
            ("beautiful-cities", "TEMPAAB0.RMB", 1),
        ],
        markers: &[CuratedMarker { record: 11, at: [22, 129, 10], to: [206, 0, -126] }],
    },
    CuratedDesign {
        design: "ARMRAM01.RMB#7",
        building_type: 18,
        places: &[
            ("beautiful-villages", "ARMRAM01.RMB", 7),
            ("beautiful-villages", "TVRNAM00.RMB", 9),
            ("beautiful-cities", "BANKAL00.RMB", 3),
        ],
        markers: &[CuratedMarker { record: 11, at: [-334, 128, -316], to: [-254, 0, -22] }],
    },
    CuratedDesign {
        design: "DALIBRBL01.RMB#14",
        building_type: 10,
        places: &[("beautiful-cities", "DALIBRBL01.RMB", 14)],
        markers: &[
            CuratedMarker { record: 11, at: [540, 0, -100], to: [364, 0, -100] },
            CuratedMarker { record: 11, at: [335, 0, -200], to: [364, 0, -130] },
        ],
    },
    CuratedDesign {
        design: "DALIBRBL03.RMB#3",
        building_type: 10,
        places: &[("beautiful-cities", "DALIBRBL03.RMB", 3)],
        markers: &[
            CuratedMarker { record: 11, at: [540, 0, -100], to: [364, 0, -100] },
            CuratedMarker { record: 11, at: [335, 0, -200], to: [364, 0, -130] },
        ],
    },
];
