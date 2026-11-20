//! DaggerfallLootDataTables (`src/systems/loot/lootDataTables.js`): the treasure pile's archive and icons, and the
//! drop icons the inventory window cycles through.

/// `RANDOM_TREASURE_ARCHIVE`: the default texture archive of a random treasure pile.
pub const RANDOM_TREASURE_ARCHIVE: i64 = 216;

/// `DROP_ICON_ARCHIVES`: the archives of dropped loot icons, by name.
pub const DROP_ICON_ARCHIVES: [(&str, i64); 6] = [
    ("clothing", 204),
    ("boxesNbottles", 205),
    ("combat", 207),
    ("academic", 209),
    ("misc", 211),
    ("randomTreasure", RANDOM_TREASURE_ARCHIVE),
];

/// `RANDOM_TREASURE_ICONS`: the icon a pile rolls when nobody picked one.
pub const RANDOM_TREASURE_ICONS: [i64; 20] =
    [0, 20, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 37, 43, 44, 45, 46, 47];

/// `DROP_ICON_IDXS`: each drop archive's icons, in the table's own order (the window takes the archive after the
/// current one, wrapping to the first).
pub const DROP_ICON_IDXS: [(i64, &[i64]); 6] = [
    (204, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
    (205, &[1, 11, 12, 13, 14, 15, 16, 17, 19, 20, 21, 22, 23, 24, 25, 26, 31, 32, 33, 34, 35, 36, 42, 43, 44]),
    (207, &[3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 16]),
    (209, &[0, 1, 2, 3, 5, 6, 7, 8, 10]),
    (211, &[2, 49, 51, 57]),
    (
        RANDOM_TREASURE_ARCHIVE,
        &[
            0, 1, 3, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 36, 37, 38, 39, 40, 43, 44,
            45, 46, 47,
        ],
    ),
];

/// The icons of one drop archive, or `None` for an archive the table has not.
pub fn drop_icons(archive: i64) -> Option<&'static [i64]> {
    DROP_ICON_IDXS.iter().find(|(a, _)| *a == archive).map(|(_, l)| *l)
}
