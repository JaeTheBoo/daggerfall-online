//! The gate's spoils as the client names and tells them apart: the Ember's, the Welkynd Shard's, the Portal Stone's and
//! the Portal Book's rows, the spoils' numbers and the portents' bits. Ports those of `src/systems/gate/gateSpoils.js`.
//! The rolls themselves (`rollSpoils`, `gateSpoilsList`, `titheList`, `spoilsBase`) draw on the loot generator, which
//! no crate here holds yet; the game server rolls them (game-server/spoilRolls.js).

/// Gold a level of the player's, before the seed's variation.
pub const SPOILS_GOLD_PER_LEVEL: f64 = 250.0;
/// The Rare-or-better piece is Legendary this share of the time.
pub const SPOILS_LEGENDARY: f64 = 0.1;
/// The source the two Magic-or-better pieces are laddered at: a boss, tier 21, even luck.
pub const SPOILS_SOURCE_TIER: f64 = 21.0;
pub const SPOILS_SOURCE_LUCK: f64 = 50.0;

/// A custom template row, in DFU's ItemTemplates.txt columns and the port's laws.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TemplateRow {
    pub index: f64,
    pub name: &'static str,
    pub base_weight: f64,
    pub hit_points: f64,
    pub base_price: f64,
    pub rarity: f64,
    pub world_texture_archive: f64,
    pub world_texture_record: f64,
    pub stackable: bool,
    pub bound: bool,
    pub has_no_encumbrance: bool,
    pub pack_only: bool,
}

/// The gate's trophy: the Deadlands Ember (the Sigil Stone's row).
pub const SIGIL_STONE_TEMPLATE: f64 = 570.0;
pub const SIGIL_STONE_NAME: &str = "Deadlands Ember";
pub const SIGIL_STONE_VALUE: f64 = 5000.0;
pub const WELKYND_SHARD_TEMPLATE: f64 = 571.0;
pub const WELKYND_SHARD_NAME: &str = "Welkynd Shard";
pub const WELKYND_SHARD_VALUE: f64 = 250.0;
pub const PORTAL_STONE_TEMPLATE: f64 = 572.0;
/// What a stone costs at the counter, in Welkynd Shards.
pub const PORTAL_STONE_SHARDS: f64 = 5.0;
pub const PORTAL_STONE_NAME: &str = "Portal Stone";
pub const PORTAL_STONE_VALUE: f64 = PORTAL_STONE_SHARDS * WELKYND_SHARD_VALUE;
pub const PORTAL_BOOK_TEMPLATE: f64 = 577.0;

const ROW: TemplateRow = TemplateRow {
    index: 0.0,
    name: "",
    base_weight: 0.25,
    hit_points: 1000.0,
    base_price: 0.0,
    rarity: 20.0,
    world_texture_archive: 254.0,
    world_texture_record: 0.0,
    stackable: true,
    bound: true,
    has_no_encumbrance: false,
    pack_only: false,
};
/// The four rows the gate registers.
pub const GATE_TEMPLATES: [TemplateRow; 4] = [
    TemplateRow { index: SIGIL_STONE_TEMPLATE, name: SIGIL_STONE_NAME, base_price: SIGIL_STONE_VALUE, ..ROW },
    TemplateRow {
        index: WELKYND_SHARD_TEMPLATE,
        name: WELKYND_SHARD_NAME,
        base_weight: 0.1,
        base_price: WELKYND_SHARD_VALUE,
        world_texture_record: 2.0,
        ..ROW
    },
    TemplateRow {
        index: PORTAL_STONE_TEMPLATE,
        name: PORTAL_STONE_NAME,
        base_price: PORTAL_STONE_VALUE,
        world_texture_record: 3.0,
        ..ROW
    },
    TemplateRow {
        index: PORTAL_BOOK_TEMPLATE,
        name: "Portal Book",
        base_weight: 0.0,
        hit_points: 0.0,
        base_price: 1.0,
        world_texture_archive: 209.0,
        stackable: false,
        has_no_encumbrance: true,
        pack_only: true,
        ..ROW
    },
];
/// `isSigilStone`.
pub fn is_sigil_stone(template_index: Option<f64>) -> bool {
    template_index == Some(SIGIL_STONE_TEMPLATE)
}
/// `isWelkyndShard`.
pub fn is_welkynd_shard(template_index: Option<f64>) -> bool {
    template_index == Some(WELKYND_SHARD_TEMPLATE)
}
/// `isPortalStone`.
pub fn is_portal_stone(template_index: Option<f64>) -> bool {
    template_index == Some(PORTAL_STONE_TEMPLATE)
}
/// `isPortalBook`: its row, and the UselessItems2 group.
pub fn is_portal_book(template_index: Option<f64>, group: Option<&str>) -> bool {
    template_index == Some(PORTAL_BOOK_TEMPLATE) && group == Some("UselessItems2")
}
/// The gifts: every character is given PORTAL_GIFT_STONES stones once, and one Portal Book once.
pub const PORTAL_GIFT: f64 = 1.0;
pub const PORTAL_GIFT_STONES: f64 = 10.0;
pub const PORTAL_BOOK_GIFT: f64 = 1.0;
/// Is a character's gift mark (`portalGift` or `portalBookGift`, `None` absent) short of the gift `gift`?
pub fn gift_due(mark: Option<f64>, gift: f64) -> bool {
    mark.filter(|m| crate::js::is_safe_integer(*m)).unwrap_or(0.0) < gift
}
/// `n` of a stack, as `welkyndShards` and `portalStones` count it: at least one, whole.
pub fn stack_count(n: f64) -> f64 {
    1f64.max(if n.is_nan() || n == 0.0 { 1.0 } else { n.trunc() })
}
/// The Ember glows as the rarest thing there is.
pub const SIGIL_TIER: &str = "artifact";
/// The portents' bits a receipt's `p` may carry, in the order their pieces are drawn.
pub const SPOILS_PORTENT_BITS: [u32; 3] = [1, 2, 4];
/// A Tithe-Imp's gold a level.
pub const TITHE_GOLD_PER_LEVEL: f64 = 60.0;
