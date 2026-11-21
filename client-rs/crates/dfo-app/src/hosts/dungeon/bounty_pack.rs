//! A bounty's pack underground (src/scenes/bountyDungeonPack.js `standBountyDungeonPack`): its lair picked among the
//! dungeon's quest spawn markers (src/systems/quest/place.js `dungeonQuestSpawnSpots`) by dfo-trades'
//! `dungeon_pack_anchor`, and the anchor's offset from the hunter the bounty host keeps. The members themselves stand
//! through the dungeon's loose-foe chain (placeFoeFreely, spawnLooseFoe), which dfo-app does not hold yet.

use dfo_scene::dungeon::DungeonLayout;
use dfo_scene::dungeon_dress::Marker;
use dfo_trades::bounty::places::dungeon_pack_anchor;

type V3 = [f64; 3];

/// src/systems/quest/place.js: the editor flats' archive and the quest spawn marker's record.
const EDITOR_FLAT_ARCHIVE: u32 = 199;
const SPAWN_MARKER_RECORD: u32 = 11;

/// `dungeonQuestSpawnSpots(blocks)`: every quest spawn marker in the dungeon's frame, those of the inner blocks alone
/// where any stands (QUEST_CAP_BLOCK_RE: a border block's pockets are no lair).
pub fn quest_spawn_spots(laid: &DungeonLayout, markers: &[Vec<Marker>]) -> Vec<V3> {
    let (mut spots, mut inner) = (Vec::new(), Vec::new());
    for (b, ms) in laid.blocks.iter().zip(markers) {
        let cap = b.name.starts_with(['b', 'B']);
        for m in ms {
            if m.archive.unwrap_or(EDITOR_FLAT_ARCHIVE) != EDITOR_FLAT_ARCHIVE || m.record != SPAWN_MARKER_RECORD {
                continue;
            }
            let p = [m.x + b.origin[0], m.y, m.z + b.origin[1]];
            spots.push(p);
            if !cap {
                inner.push(p);
            }
        }
    }
    if inner.is_empty() {
        spots
    } else {
        inner
    }
}

/// A pack stood: its lair, and the lair's offset from the hunter's feet (`{ dx, dz }`).
#[derive(Clone, Debug, PartialEq)]
pub struct Pack {
    pub mobile_type: u32,
    pub count: u32,
    pub anchor: V3,
    pub dx: f64,
    pub dz: f64,
}

/// The lair of a pack of `count` `mobile_type` round the hunter at `feet`; `places` the quest spawn spots, else the
/// dungeon's own foes' feet. None where nothing could stand.
pub fn stand_pack(places: &[V3], feet: V3, random: f64, mobile_type: u32, count: u32) -> Option<Pack> {
    if count == 0 {
        return None;
    }
    let anchor = dungeon_pack_anchor(places, feet, random)?;
    Some(Pack { mobile_type, count, anchor, dx: anchor[0] - feet[0], dz: anchor[2] - feet[2] })
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_scene::dungeon::LaidBlock;

    fn block(name: &str, x: f64) -> LaidBlock {
        LaidBlock { name: name.into(), block_index: 0, origin: [x, 0.0], starting: false, layout: Default::default() }
    }
    fn spawn(x: f64) -> Marker {
        Marker { archive: None, record: SPAWN_MARKER_RECORD, x, y: 0.0, z: 0.0 }
    }

    #[test]
    fn the_lair_stands_in_an_inner_block_inside_the_band() {
        let laid = DungeonLayout {
            blocks: vec![block("B0000001.RDB", 0.0), block("N0000002.RDB", 100.0)],
            texture_table: [0; 6],
            start_marker: None,
            enter_marker: None,
        };
        let marks = vec![vec![spawn(5.0)], vec![spawn(-60.0), spawn(10.0), Marker { record: 10, ..spawn(0.0) }]];
        let spots = quest_spawn_spots(&laid, &marks);
        assert_eq!(spots, vec![[40.0, 0.0, 0.0], [110.0, 0.0, 0.0]], "the border block's and the start marker go");
        let p = stand_pack(&spots, [0.0; 3], 0.0, 12, 3).unwrap();
        assert_eq!((p.anchor, p.dx), ([40.0, 0.0, 0.0], 40.0));
        assert_eq!(stand_pack(&[], [0.0; 3], 0.0, 12, 3), None);
    }
}
