//! src/world/capitalCastles.js CASTLE_SEATS: the seat a Bay court person takes in a capital castle's copy - the crown's
//! ruler, its nobles, its knights, its people - by the FACTION.TXT id the palace block carries, and the faction and
//! flat the copy re-seats them under. Building the copied blocks (castleBlockOf, castleKeeps) is the scene's.

/// One seat: the faction it re-seats under, its flats by gender (male, female) or none, and the Bay ids it takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CastleSeat {
    pub role: &'static str,
    pub faction: u32,
    pub flats: Option<[(u32, u32); 2]>,
    pub ids: &'static [u32],
}

/// The four seats.
pub const CASTLE_SEATS: [CastleSeat; 4] = [
    CastleSeat { role: "ruler", faction: 852, flats: Some([(183, 6), (183, 8)]), ids: &[364, 380, 390] },
    CastleSeat {
        role: "noble",
        faction: 242,
        flats: Some([(183, 6), (183, 8)]),
        ids: &[365, 366, 367, 371, 377, 387, 381, 382, 383, 386, 391, 392, 393, 394, 397, 499, 595, 596],
    },
    CastleSeat { role: "knight", faction: 853, flats: Some([(183, 3), (183, 14)]), ids: &[368, 384, 408, 409] },
    CastleSeat { role: "people", faction: 0, flats: None, ids: &[518, 523, 526] },
];

/// The seat a Bay court person of `faction_id` takes, if any.
pub fn castle_seat_of(faction_id: u32) -> Option<&'static CastleSeat> {
    CASTLE_SEATS.iter().find(|s| s.ids.contains(&faction_id))
}

/// A re-seated person: the seat's faction, the magnitude and sound-index bytes BLOCKS.BSA packs the id in, and the
/// flat the seat gives it, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seated {
    pub faction: u32,
    pub magnitude: u32,
    pub sound_index: u32,
    pub flat: Option<(u32, u32)>,
}

/// How a Bay court person of `faction_id` is re-seated, its flat chosen by the gender flag (bit 32 set: the female
/// flat). The caller asks only for a person's flat (src/world/npcFlatArchives.js isNpcFlat); anything else stays as it is.
pub fn castle_seated(faction_id: u32, flags: u32) -> Option<Seated> {
    let seat = castle_seat_of(faction_id)?;
    let id = seat.faction;
    Some(Seated {
        faction: id,
        magnitude: id & 0xff,
        sound_index: id >> 8,
        flat: seat.flats.map(|f| f[usize::from(flags & 32 == 32)]),
    })
}
