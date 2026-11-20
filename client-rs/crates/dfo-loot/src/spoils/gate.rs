//! The gate's spoils (`src/systems/gate/gateSpoils.js`): what one player's kill of the Warden pays, the Tithe-Imp's
//! tithe, the gate's own rows (the Deadlands Ember, the Welkynd Shard, the Portal Stone and Book), the gifts and the
//! pack's folds. `spoils_base` and `magic_or_better` are every other event's makers too.
//!
//! The gold constants, the template rows and the gift gating are `dfo_events::gate::spoils`.

use dfo_items::{Item, ItemRules};
use serde_json::{Map, Value};

use super::kit::{boss_card_roll, boss_gems, roll_dragonfire_oath, roll_regalia, stack_of};
use super::{gold_of, item_of, level_of, n, over_items, seeded_rng, Entry, Flats, Mint, Piece};
use crate::rarity::{rarity_chances, Source};
use crate::shared::js;

/// Gold a level of the player's, before the seed's variation.
pub const SPOILS_GOLD_PER_LEVEL: f64 = 250.0;
/// The Rare-or-better piece is Legendary this share of the time.
pub const SPOILS_LEGENDARY: f64 = 0.1;
/// The Ember's row and name.
pub const SIGIL_STONE_TEMPLATE: i64 = 570;
pub const SIGIL_STONE_NAME: &str = "Deadlands Ember";
pub const WELKYND_SHARD_TEMPLATE: i64 = 571;
pub const PORTAL_STONE_TEMPLATE: i64 = 572;
pub const PORTAL_BOOK_TEMPLATE: i64 = 577;
/// The gift marks and how many stones the gift gives.
pub const PORTAL_GIFT: f64 = 1.0;
pub const PORTAL_GIFT_STONES: f64 = 10.0;
pub const PORTAL_BOOK_GIFT: f64 = 1.0;
/// The Ember glows as the rarest thing there is.
pub const SIGIL_TIER: &str = "artifact";
/// The portents' bits a receipt's `p` may carry, in the order their pieces are drawn.
pub const SPOILS_PORTENT_BITS: [u32; 3] = [1, 2, 4];
/// Gold a level of a Tithe-Imp's tithe.
pub const TITHE_GOLD_PER_LEVEL: f64 = 60.0;

/// The source the Magic-or-better pieces are laddered at: a boss at the ladder's top tier.
pub fn spoils_source() -> Source {
    Source { boss: true, tier: 21.0, ..Source::default() }
}
/// The luck `spoils_source` is read at.
pub const SPOILS_LUCK: f64 = 50.0;

/// `isSigilStone(item)`.
pub fn is_sigil_stone(item: &Item) -> bool {
    item.template_index() == Some(SIGIL_STONE_TEMPLATE as f64)
}

/// `sigilStone()`: the gate's trophy on its own row.
pub fn sigil_stone(m: Mint) -> Item {
    m.minted(&item_of(&[("group", "Gems".into()), ("templateIndex", n(SIGIL_STONE_TEMPLATE as f64))]))
}

/// `welkyndShards(n)`: one stack of at least one.
pub fn welkynd_shards(m: Mint, count: f64) -> Item {
    stack_of(m, "Gems", WELKYND_SHARD_TEMPLATE, count)
}

/// `portalStones(n)`: one stack of at least one.
pub fn portal_stones(m: Mint, count: f64) -> Item {
    stack_of(m, "UselessItems2", PORTAL_STONE_TEMPLATE, count)
}

/// `mintPortalBook()`.
pub fn mint_portal_book(m: Mint) -> Item {
    m.minted(&item_of(&[("group", "UselessItems2".into()), ("templateIndex", n(PORTAL_BOOK_TEMPLATE as f64))]))
}

/// `isPortalBook(item)`.
pub fn is_portal_book(item: &Item) -> bool {
    item.is("UselessItems2", PORTAL_BOOK_TEMPLATE)
}

/// A gift mark as the JS reads it: a safe integer, else 0.
fn mark_of(entity: &Map<String, Value>, key: &str) -> f64 {
    entity
        .get(key)
        .and_then(Value::as_f64)
        .filter(|x| x.fract() == 0.0 && x.abs() <= 9_007_199_254_740_991.0)
        .unwrap_or(0.0)
}

/// The entity's pack (made an empty one when it holds none), as items.
fn pack_of(entity: &mut Map<String, Value>) -> Vec<Item> {
    match entity.get("items") {
        Some(Value::Array(a)) => a.iter().map(|v| Item::from_value(v).unwrap_or_default()).collect(),
        _ => Vec::new(),
    }
}

fn put_pack(entity: &mut Map<String, Value>, pack: Vec<Item>) {
    entity.insert("items".into(), Value::Array(pack.iter().map(Item::to_value).collect()));
}

/// `givePortalGift(entity)`: the stones once to a character not yet marked, onto the pack's stack. Answers how many
/// stones it gave (the host's notice adds them).
pub fn give_portal_gift(m: Mint, entity: &mut Map<String, Value>) -> f64 {
    if mark_of(entity, "portalGift") >= PORTAL_GIFT {
        return 0.0;
    }
    entity.insert("portalGift".into(), n(PORTAL_GIFT));
    let mut pack = pack_of(entity);
    m.gen.rules.add_item(&mut pack, portal_stones(m, PORTAL_GIFT_STONES), false);
    put_pack(entity, pack);
    PORTAL_GIFT_STONES
}

/// `givePortalBookGift(entity)`: one book, once; 1 for a book given.
pub fn give_portal_book_gift(m: Mint, entity: &mut Map<String, Value>) -> f64 {
    if mark_of(entity, "portalBookGift") >= PORTAL_BOOK_GIFT {
        return 0.0;
    }
    entity.insert("portalBookGift".into(), n(PORTAL_BOOK_GIFT));
    let mut pack = pack_of(entity);
    if pack.iter().any(is_portal_book) {
        put_pack(entity, pack);
        return 0.0;
    }
    m.gen.rules.add_item(&mut pack, mint_portal_book(m), false);
    put_pack(entity, pack);
    1.0
}

/// `restackStones(list)`: each Ember into the first earlier one it stacks with. Answers how many records it folded.
pub fn restack_stones(rules: &ItemRules, list: &mut Vec<Item>) -> usize {
    let mut folded = 0;
    let mut i = 0;
    while i < list.len() {
        if !is_sigil_stone(&list[i]) {
            i += 1;
            continue;
        }
        let into = (0..i).find(|&j| is_sigil_stone(&list[j]) && rules.stacks_with(&list[j], &list[i]));
        let Some(into) = into else {
            i += 1;
            continue;
        };
        let count = |it: &Item| it.get("stackCount").filter(|v| !v.is_null()).map_or(1.0, |v| js::to_number(Some(v)));
        let sum = count(&list[into]) + count(&list[i]);
        list[into].set("stackCount", n(sum));
        list.remove(i);
        folded += 1;
    }
    folded
}

/// `nameEmbers(list)`: every Ember under another name takes the template's. Answers how many it renamed.
pub fn name_embers(list: &mut [Item]) -> usize {
    let mut renamed = 0;
    for it in list.iter_mut() {
        if is_sigil_stone(it) && it.str("name") != Some(SIGIL_STONE_NAME) {
            it.set("name", SIGIL_STONE_NAME.into());
            renamed += 1;
        }
    }
    renamed
}

/// `spoilsBase(level, rolls)`: a weapon (never ammunition), armour or a jewel, made again (up to 32 times) while the
/// port has no row for it or no slot takes it; its condition minted.
pub fn spoils_base(m: Mint, level: f64, rolls: &mut dyn FnMut() -> f64) -> Item {
    let mut item = make_base(m, level, rolls);
    let mut tries = 0;
    while tries < 32 && (m.gen.rules.book.of(item.template_index()).is_none() || !m.gen.wearable(&item)) {
        item = make_base(m, level, rolls);
        tries += 1;
    }
    m.gen.rules.mint_condition(&mut item);
    item
}

fn make_base(m: Mint, level: f64, rolls: &mut dyn FnMut() -> f64) -> Item {
    let k = (rolls() * 3.0).floor();
    if k == 0.0 {
        let mut w = m.gen.create_random_weapon(level, rolls);
        let mut tries = 0;
        while tries < 32 && m.gen.rules.is_ammunition(&w) {
            w = m.gen.create_random_weapon(level, rolls);
            tries += 1;
        }
        return w;
    }
    if k == 1.0 {
        return m.gen.create_random_armor(level, rolls);
    }
    let group = m.gen.item_group("Jewellery");
    let i = (rolls() * group.len() as f64).floor() as usize;
    let mut it = item_of(&[("group", "Jewellery".into())]);
    if let Some(&t) = group.get(i) {
        it.set("templateIndex", n(t as f64));
    }
    m.gen.set_item_fields(&it)
}

/// `magicOrBetter(rolls, source)`: a Magic-or-better tier by the source's own chances, the Common share cut away.
pub fn magic_or_better(source: &Source, luck: f64, rolls: &mut dyn FnMut() -> f64) -> &'static str {
    let c = rarity_chances(source, luck, 1.0, source.roller_level);
    let r = rolls() * c.magic;
    if r < c.legendary {
        "legendary"
    } else if r < c.rare {
        "rare"
    } else {
        "magic"
    }
}

/// `rollSpoils(seed, level, p)`'s answer.
#[derive(Clone, Debug, PartialEq)]
pub struct GateSpoils {
    pub gold: f64,
    pub pieces: Vec<Piece>,
    pub sigil: Item,
    pub card: Option<Item>,
    pub gems: Vec<Item>,
    /// How many of the last pieces a portent paid.
    pub portent: usize,
}

/// A Magic-or-better piece at the gate's source.
fn gate_piece(m: Mint, lv: f64, rolls: &mut dyn FnMut() -> f64) -> Piece {
    let base = spoils_base(m, lv, rolls);
    let tier = magic_or_better(&spoils_source(), SPOILS_LUCK, rolls);
    m.graded(base, tier, rolls)
}

/// `rollSpoils(seed, level, p)`: THE SPOILS of one kill for one player, off the receipt's seed `c` and portents `p`.
pub fn roll_spoils(m: Mint, seed: f64, level: f64, p: f64) -> GateSpoils {
    let mut rolls = seeded_rng(seed);
    let r: &mut dyn FnMut() -> f64 = &mut rolls;
    let lv = level_of(level);
    let gold = gold_of(SPOILS_GOLD_PER_LEVEL, lv, r);
    let mut pieces = Vec::new();
    let first = if r() < SPOILS_LEGENDARY { "legendary" } else { "rare" };
    let base = spoils_base(m, lv, r);
    pieces.push(m.graded(base, first, r));
    for _ in 0..2 {
        pieces.push(gate_piece(m, lv, r));
    }
    if let Some(reg) = roll_regalia(m, r) {
        pieces.push(Piece::own(reg));
    }
    over_items(&mut pieces, |items| m.last_pass(items, r));
    let card = boss_card_roll(m, "gate", r);
    over_items(&mut pieces, |items| m.sockets(items, r));
    let gems = boss_gems(m, "gate", r);
    over_items(&mut pieces, |items| m.ladder.technique_pass(items, r));
    if let Some(oath) = roll_dragonfire_oath(m, r) {
        pieces.push(Piece::own(oath));
    }
    let bits = js::to_int32(p) as u32;
    let mut more: Vec<Piece> = Vec::new();
    for bit in SPOILS_PORTENT_BITS {
        if bits & bit != 0 {
            more.push(gate_piece(m, lv, r));
        }
    }
    let portent = more.len();
    if !more.is_empty() {
        over_items(&mut more, |items| {
            m.last_pass(items, r);
            m.sockets(items, r);
            m.ladder.technique_pass(items, r);
        });
        for mut q in more {
            if let Some(t) = q.item.str("rarity") {
                q.tier = t.to_string();
            }
            pieces.push(q);
        }
    }
    GateSpoils { gold, pieces, sigil: sigil_stone(m), card, gems, portent }
}

/// The receipt's claims a list reads: `x` ("rite" for the rite alone), `r` (1: the rite broken too) and `p`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GateClaims {
    pub x: Option<String>,
    pub r: Option<f64>,
    pub p: Option<f64>,
}

/// `gateSpoilsList(seed, level, claims)`: one player's spoils as the floor holds them - the pieces, the card, the
/// gems, the Ember (a second for a broken rite), then the gold, each in the flat the seed dresses it in.
pub fn gate_spoils_list(m: Mint, seed: f64, level: f64, claims: Option<&GateClaims>) -> Vec<Entry> {
    let mut look = Flats::new(js::to_uint32(seed) ^ 0x5eed);
    if claims.and_then(|c| c.x.as_deref()) == Some("rite") {
        return vec![Entry::item(sigil_stone(m), SIGIL_TIER).at(look.flat())];
    }
    let s = roll_spoils(m, seed, level, claims.and_then(|c| c.p).unwrap_or(0.0));
    let first_portent = s.pieces.len() - s.portent;
    let mut pieces: Vec<Entry> = Vec::new();
    for (i, p) in s.pieces.into_iter().enumerate() {
        let late = p.tier == "gilded" || i >= first_portent;
        let e = Entry::item(p.item, &p.tier);
        pieces.push(if late { e } else { e.at(look.flat()) });
    }
    let ember = Entry::item(s.sigil, SIGIL_TIER).at(look.flat());
    let gold = Entry::gold(s.gold).at(look.flat());
    let card: Vec<Entry> = s.card.into_iter().map(|c| Entry::item(c, "aetheric").at(look.flat())).collect();
    let gems: Vec<Entry> = s.gems.into_iter().map(|g| Entry::item(g, "common").at(look.flat())).collect();
    for p in pieces.iter_mut() {
        if p.record.is_none() {
            p.record = Some(look.flat());
        }
    }
    let mut out = pieces;
    out.extend(card);
    out.extend(gems);
    let broken = claims.and_then(|c| c.r) == Some(1.0);
    let second = broken.then(|| Entry { loot: super::Loot::Item(sigil_stone(m)), ..ember.clone() });
    out.push(ember);
    out.extend(second);
    out.push(gold);
    out
}

/// `titheList(seed, level)`: a Tithe-Imp's tithe - gold, then one of the classic eight gems.
pub fn tithe_list(m: Mint, seed: f64, level: f64) -> Vec<Entry> {
    let mut rolls = seeded_rng(f64::from(js::to_uint32(seed) ^ 0x7177e));
    let lv = level_of(level);
    let gold = gold_of(TITHE_GOLD_PER_LEVEL, lv, &mut rolls);
    let gem = m.gen.create_random_of_group("Gems", &mut rolls);
    vec![Entry::gold(gold), Entry::item(m.minted(&gem), "common")]
}
