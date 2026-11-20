//! `src/world/capitalCastles.js`: every capital's castle has its halls. Daggerfall keeps no castle past the Bay, so each
//! capital's halls are a Bay castle's palace blocks (S0000160, S0000040-41, S0000080-81), laid as the Bay lays them under
//! names of the port's own, their open sides closed by that castle's own border blocks. The Bay's court stands down: every
//! person's flat but the castle's guards, bards and children goes, with the quest markers, and the court is re-seated as
//! the capital's own under DFU's generic factions ([`CASTLE_SEATS`]).
//!
//! Also the two archive leaves the castle law reads: `src/world/npcFlatArchives.js` (a flat in one is a person) and
//! `src/world/natureArchives.js` (the nature range a sub-record flat swaps to the climate's).

use dfo_assets::blocks::{DfBlock, RdbObject, RDB_RESOURCE_FLAT, RDB_RESOURCE_MODEL};
use std::collections::HashSet;

/// RDBLayout.NPCFlatArchives: a flat in one of these archives is a person.
pub const NPC_FLAT_ARCHIVES: [u16; 13] = [334, 346, 357, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184];

/// src/world/npcFlatArchives.js isNpcFlat.
pub fn is_npc_flat(archive: u16) -> bool {
    NPC_FLAT_ARCHIVES.contains(&archive)
}

/// ClimateTextureSet.Nature_RainForest .. Nature_Mountains_Snow.
pub const NATURE_ARCHIVE_MIN: u16 = 500;
pub const NATURE_ARCHIVE_MAX: u16 = 511;

/// src/world/natureArchives.js isNatureArchive: an archive in the nature range.
pub fn is_nature_archive(archive: u16) -> bool {
    (NATURE_ARCHIVE_MIN..=NATURE_ARCHIVE_MAX).contains(&archive)
}

/// The port blocks' fixed indices: past the capitals' own.
pub const CASTLE_BLOCK_INDEX: usize = 905000;
/// A castle's dungeon type: the crown castles' (MAPS.BSA HumanStronghold).
pub const CASTLE_DUNGEON_TYPE: u8 = 2;

/// A Bay castle's halls: its palace blocks (name, x, z; the first the starting block) and its border blocks in
/// MAPS.BSA's order.
pub struct BayCastle {
    pub key: &'static str,
    pub halls: &'static [(&'static str, i32, i32)],
    pub borders: &'static [&'static str],
}

/// The Bay castles whose halls a capital borrows (measured on the freeware's MAPS.BSA).
pub const BAY_CASTLE_HALLS: [BayCastle; 3] = [
    BayCastle {
        key: "daggerfall",
        halls: &[("S0000160.RDB", 0, 0)],
        borders: &[
            "B0000010.RDB",
            "B0000011.RDB",
            "B0000012.RDB",
            "B0000013.RDB",
            "B0000014.RDB",
            "B0000001.RDB",
            "B0000002.RDB",
            "B0000003.RDB",
            "B0000004.RDB",
            "B0000005.RDB",
        ],
    },
    BayCastle {
        key: "sentinel",
        halls: &[("S0000040.RDB", 0, 0), ("S0000041.RDB", -1, 0)],
        borders: &[
            "B0000005.RDB",
            "B0000006.RDB",
            "B0000007.RDB",
            "B0000008.RDB",
            "B0000010.RDB",
            "B0000011.RDB",
            "B0000012.RDB",
            "B0000013.RDB",
            "B0000014.RDB",
            "B0000001.RDB",
            "B0000002.RDB",
        ],
    },
    BayCastle {
        key: "wayrest",
        halls: &[("S0000080.RDB", 0, 0), ("S0000081.RDB", -1, 0)],
        borders: &[
            "B0000006.RDB",
            "B0000007.RDB",
            "B0000008.RDB",
            "B0000009.RDB",
            "B0000010.RDB",
            "B0000011.RDB",
            "B0000012.RDB",
            "B0000013.RDB",
            "B0000014.RDB",
            "B0000001.RDB",
            "B0000002.RDB",
        ],
    },
];

/// Whose halls each capital (src/world/tamrielCapitals.js CAPITALS, by index) borrows.
pub const CAPITAL_CASTLE_HALLS: [&str; 7] =
    ["wayrest", "sentinel", "wayrest", "daggerfall", "daggerfall", "sentinel", "daggerfall"];

/// A Bay palace block's port copy's name: its S kept, a C where the Bay's has its first nought.
pub fn castle_block_name(name: &str) -> String {
    format!("SC{}", &name[2..])
}

/// A port copy: its name, the Bay block it copies and its fixed index.
#[derive(Clone, Debug, PartialEq)]
pub struct CastleBlock {
    pub name: String,
    pub from: &'static str,
    pub index: usize,
}

/// The port copies, in order: each Bay palace block once.
pub fn castle_blocks() -> Vec<CastleBlock> {
    let mut seen = Vec::new();
    for c in &BAY_CASTLE_HALLS {
        for &(n, _, _) in c.halls {
            if !seen.contains(&n) {
                seen.push(n);
            }
        }
    }
    seen.into_iter()
        .enumerate()
        .map(|(i, from)| CastleBlock { name: castle_block_name(from), from, index: CASTLE_BLOCK_INDEX + i })
        .collect()
}

/// One block of a castle's dungeon, as MAPS.BSA lists a location's.
#[derive(Clone, Debug, PartialEq)]
pub struct CastlePiece {
    pub block_name: String,
    pub x: i32,
    pub z: i32,
    pub is_starting_block: bool,
}

/// The four sides, in the closing order: north, west, east, south.
const SIDES: [(i32, i32); 4] = [(0, -1), (-1, 0), (1, 0), (0, 1)];

/// Capital k's castle: its halls under their port names where the Bay lays them (the first the starting block), then
/// every open side of every hall, in their order and SIDES order, closed by the Bay castle's border blocks in turn.
pub fn capital_castle_blocks(k: usize) -> Option<Vec<CastlePiece>> {
    let key = CAPITAL_CASTLE_HALLS.get(k)?;
    let src = BAY_CASTLE_HALLS.iter().find(|c| c.key == *key)?;
    let at: HashSet<(i32, i32)> = src.halls.iter().map(|&(_, x, z)| (x, z)).collect();
    let mut closed = HashSet::new();
    let mut blocks: Vec<CastlePiece> = src
        .halls
        .iter()
        .enumerate()
        .map(|(i, &(n, x, z))| CastlePiece { block_name: castle_block_name(n), x, z, is_starting_block: i == 0 })
        .collect();
    let mut b = 0;
    for &(_, x, z) in src.halls {
        for (dx, dz) in SIDES {
            let key = (x + dx, z + dz);
            if at.contains(&key) || !closed.insert(key) {
                continue;
            }
            let block_name = src.borders[b % src.borders.len()].to_string();
            b += 1;
            blocks.push(CastlePiece { block_name, x: x + dx, z: z + dz, is_starting_block: false });
        }
    }
    Some(blocks)
}

/// A court seat: its generic faction, its flats by gender (none for the people, who keep their look) and the Bay
/// court's FACTION.TXT ids that take it.
pub struct CastleSeat {
    pub faction: u16,
    pub flats: Option<[(u16, u16); 2]>,
    pub ids: &'static [u16],
}

/// The castle's court, the capital's own: the ruler, the nobles, the knights and the people.
pub const CASTLE_SEATS: [CastleSeat; 4] = [
    CastleSeat { faction: 852, flats: Some([(183, 6), (183, 8)]), ids: &[364, 380, 390] },
    CastleSeat {
        faction: 242,
        flats: Some([(183, 6), (183, 8)]),
        ids: &[365, 366, 367, 371, 377, 387, 381, 382, 383, 386, 391, 392, 393, 394, 397, 499, 595, 596],
    },
    CastleSeat { faction: 853, flats: Some([(183, 3), (183, 14)]), ids: &[368, 384, 408, 409] },
    CastleSeat { faction: 0, flats: None, ids: &[518, 523, 526] },
];

/// The seat a Bay court person takes in a castle's copy, or None.
pub fn castle_seat_of(faction_id: u16) -> Option<&'static CastleSeat> {
    CASTLE_SEATS.iter().find(|s| s.ids.contains(&faction_id))
}

/// The castle's own folk, who are no court's (bards, prostitutes, children) and a flat no faction claims.
const CASTLE_FOLK: [u16; 4] = [0, 511, 512, 514];
/// The quest markers (archive 199): a quest's item and its person.
const QUEST_MARKERS: [u16; 2] = [11, 18];

/// Does a castle's port copy keep this object? Its quest markers no; a court person only re-seated.
pub fn castle_keeps(o: &RdbObject) -> bool {
    if o.object_type != RDB_RESOURCE_FLAT {
        return true;
    }
    let f = &o.resources.flat_resource;
    if f.texture_archive == 199 {
        return !QUEST_MARKERS.contains(&f.texture_record);
    }
    !is_npc_flat(f.texture_archive)
        || CASTLE_FOLK.contains(&f.faction_or_mobile_id)
        || castle_seat_of(f.faction_or_mobile_id).is_some()
}

/// A kept object as the copy carries it: a court person under its seat's faction (magnitude and sound index the id's
/// two bytes) and, with a seat's flats, its flat by the person's gender (flags bit 32); anything else as it is.
pub fn castle_seated(o: &RdbObject) -> RdbObject {
    let mut o = o.clone();
    if o.object_type != RDB_RESOURCE_FLAT {
        return o;
    }
    let f = &mut o.resources.flat_resource;
    let Some(seat) = is_npc_flat(f.texture_archive).then(|| castle_seat_of(f.faction_or_mobile_id)).flatten() else {
        return o;
    };
    let id = seat.faction;
    (f.faction_or_mobile_id, f.magnitude, f.sound_index) = (id, (id & 0xff) as u8, (id >> 8) as u8);
    if let Some(flats) = seat.flats {
        let (a, r) = flats[if f.flags & 32 == 32 { 1 } else { 0 }];
        (f.texture_archive, f.texture_record, f.texture_bitfield) = (a, r, (a << 7) | r);
    }
    o
}

/// A flat that starts an action chain.
fn chain_head(o: &RdbObject) -> bool {
    let f = &o.resources.flat_resource;
    o.object_type == RDB_RESOURCE_FLAT && f.action > 0 && f.next_object_offset > 0
}

/// A Bay palace block's port copy: the same block under its port name and index, every object it keeps
/// ([`castle_keeps`], re-seated) and every object an action chain names or starts kept whatever it is.
pub fn castle_block_of(block: &DfBlock, copy: &CastleBlock) -> Option<DfBlock> {
    let rdb = block.rdb_block.as_ref()?;
    let mut linked: HashSet<i64> = HashSet::new();
    for g in &rdb.object_root_list {
        for o in g.rdb_objects.iter().flatten() {
            let (a, f) = (&o.resources.model_resource.action_resource, &o.resources.flat_resource);
            if o.object_type == RDB_RESOURCE_MODEL {
                if a.next_object_offset > 0 {
                    linked.insert(a.next_object_offset as i64);
                }
                if a.previous_object_offset > 0 {
                    linked.insert(a.previous_object_offset);
                }
            }
            if o.object_type == RDB_RESOURCE_FLAT && f.next_object_offset > 0 {
                linked.insert(f.next_object_offset as i64);
            }
        }
    }
    let mut out = block.clone();
    out.index = copy.index;
    out.name = copy.name.clone();
    if let Some(rdb) = out.rdb_block.as_mut() {
        for g in &mut rdb.object_root_list {
            if let Some(objs) = g.rdb_objects.as_mut() {
                *objs = objs
                    .iter()
                    .filter(|o| linked.contains(&(o.position as i64)) || chain_head(o) || castle_keeps(o))
                    .map(castle_seated)
                    .collect();
            }
        }
    }
    Some(out)
}
