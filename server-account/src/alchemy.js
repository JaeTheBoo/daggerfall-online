// @ts-check
// ═══════════════════════════════════════════════════════════════════
// PROF12 (2026-10-02, Mac: "2 and 4"; "lets just finish out everything
// before merge") - ALCHEMY'S BREW AND ENCHANTING'S DISENCHANT, AS THE
// SERVICE KEEPS THEM (bible/06-Systems/Professions-Arc.md 3.3, 4.3, 9.3,
// 37; the law is src/net/alchemyLaw.js, which the client reads too).
//
// TWO DOORS, ONE BOOK (9.3). DFU's own potion maker and item maker stay
// 1:1 and earn nothing online: the service never sees them. What it sees
// is a MIX at an alchemy station (mixing.js) - the brew it decided before
// still answers its own rows - and DISENCHANTING a piece it minted (its
// provenance) into Arcane Essence.
//
// The professions' own laws stand (professions.js): a registered
// account's character, the switch, one statement deciding each act
// against the rows as they stand with a fresh nonce, a request asked twice
// answered from its row (`repeat`), bought units spent first, the
// crafter's limit on the XP, every clock an argument.
// ═══════════════════════════════════════════════════════════════════
import { mintId, overRate } from './accounts.js';
import { claimBatch } from './stationVouchers.js';
import {
  asks, shut, trackView, trackRow, storeOf, workableSql, workStatements,   // FB1020h ESSENCE-LOOSE: the Reforge a station's spend
  craftCapSql,   // AUDIT FB1018f L5-1: the crafter's limit read in the decision itself
} from './professions.js';
import { dice } from './unitRoll.js';   // SILVER-FINDS: the service's dice moved below professions.js and marks.js
import { trackRankOfXp, specsAt, STORES_MAX, PROF_OPS_MAX, PROF_OPS_WINDOW_S, ARCANE_ESSENCE, trackOf } from '../../src/net/professionLaw.js';
import { recipeById, PROVENANCE_RE } from '../../src/net/recipeLaw.js';
import {
  piecePoints, essenceOf, disenchantXp, DISENCHANTER,
} from '../../src/net/alchemyLaw.js';
import { prepareRealmRecord, realmActFirst, recordMovedOf, mustChange, dropObjects, dropIfUnnamed, craftHoldOf } from './realm.js';   // CRAFT-HOLD: a held character's craft   // AUDIT PROF-541 B2: a realm character's piece out of its record
import { takeTradeGoods, tradeableRecord } from '../../src/net/realm/realmTradeLaw.js';   // AUDIT PROF-541 B2: as MARKET-ANY's listGood takes a record's piece
import { pieceListable } from '../../src/net/marketLaw.js';   // AUDIT PROF-541 R2-S6: what the market lists is what disenchants
import { firmStatsOf } from './firmament.js';   // FIRM1: the Firmament's hand on a brew's and a disenchant's XP
import { xpPct, scaleXp } from '../../src/net/firmament/firmamentLaw.js';
import { reforgeEssence, REFORGE_RANK } from '../../src/net/temperLaw.js';   // CRAFT4: the Reforge with Essence
import { LOOSE_ORIGIN } from '../../src/net/bagLaw.js';   // FB1020h ESSENCE-LOOSE: a loose-walled piece's Essence, a station's

/** The character's tracks, their ranks, and the choices one stands under now. */
export async function tracksOf(db, player, character, profession, nowS) {
  const { results: tracks = [] } = await db.prepare('SELECT * FROM prof_tracks WHERE player = ?1 AND char_id = ?2').bind(player, character).all();
  const ranks = Object.fromEntries(tracks.map((t) => [t.profession, trackRankOfXp(t.profession, Number(t.xp))]));
  const craft = trackOf(profession);
  return { ranks, rank: ranks[craft] ?? 0, specs: specsAt(tracks.find((t) => t.profession === craft), nowS) };
}

// ─── THE BREW (9.3) ──────────────────────────────────────────────────

/** A brew's answer, read back from its row. */
async function brewAnswer(db, player, row, nowS, extra = {}) {
  /** @type {string[]} */
  const keys = (() => { try { const k = JSON.parse(row.keys); return Array.isArray(k) ? k : []; } catch { return []; } })();
  return {
    ok: true, ...extra, potion: row.potion, keys, count: Number(row.count), potent: Number(row.potent), unbruised: Number(row.unbruised),
    steps: Number(row.steps), xp: Number(row.xp), first: Number(row.first) === 1,
    track: trackView(await trackRow(db, player.id, row.char_id, 'alchemy'), 'alchemy', nowS),
    stores: await Promise.all([...new Set(keys)].map((k) => storeOf(db, player.id, row.char_id, k))),
  };
}

/**
 * A BREW, retired: the station mixes potions now (mixing.js). A brew asked again is answered from its row, so one whose
 * answer was lost still mints its potions on the page; a new one is refused, `prof-brew-retired`, and nothing moves.
 */
export async function brewAtStation(ctx, player, env, { character, rid } = {}) {
  const { db, nowS } = ctx;
  const refused = asks(player, { character, rid });
  if (refused) return refused;
  const prior = await db.prepare('SELECT * FROM prof_brews WHERE player = ?1 AND rid = ?2').bind(player.id, rid).first();
  if (prior) return brewAnswer(db, player, prior, nowS, { repeat: true });
  return { error: 'prof-brew-retired' };
}

// ─── DISENCHANTING (9.3) ─────────────────────────────────────────────

/** A disenchant's answer, read back from its row. */
async function disenchantAnswer(db, player, row, nowS, extra = {}) {
  return {
    ok: true, ...extra, provenance: row.provenance, recipe: row.recipe, points: Number(row.points), essence: Number(row.essence),
    kept: Number(row.kept), origin: row.origin, xp: Number(row.xp),
    track: trackView(await trackRow(db, player.id, row.char_id, 'enchanting'), 'enchanting', nowS),
    store: await storeOf(db, player.id, row.char_id, ARCANE_ESSENCE.key),
  };
}

/**
 * A DISENCHANT: `{ character, provenance, rid }` - a crafted piece this account holds (its provenance id - "Loot cannot be
 * disenchanted": a save item's Essence would be a pack item entering the Stores, law 3) becomes Arcane Essence, ONE PER 100
 * ENCHANTMENT POINTS IT CARRIED (alchemyLaw piecePoints - its DFU template's budget, a jewel's own, read from the service's
 * own record of it, never the client's word), a Disenchanter's twice (3.3), into the Stores, and is gone: its `products`
 * row deleted in the same batch, so it lists, auctions and answers a commission no more. Refused: no such piece
 * (`prof-no-piece`), another's (`prof-not-yours`), one listed, on the road or standing in a home (`prof-piece-busy`), one
 * whose points make no Essence or of a family the market lists not (`prof-no-essence` - AUDIT PROF-541 R2-S6: arrows, a
 * quiver's stack with no provenance in the pack). Full Stores keep what fits (`kept`). The Essence's origin: OWN where this
 * character made it and nobody bought it (PROF0 7: "Essence from an own provenance item (one this character made, never
 * sold)"), GOLD where it was bought with gold (GOLD-MARKET's wall), LOOSE where its gold wall is the goods it was made or
 * raised with (FB1020h ESSENCE-LOOSE: products.loose - AUDIT BAG-CRAFT A1's wall, never a purchase; a station's, as a
 * smelt's products of loose goods are), else BOUGHT. Enchanting XP: alchemyLaw disenchantXp (5
 * x the PIECE's recipe's tier an Essence before the doubling, quartered more than two tiers below the rank's top, none for a
 * piece made wholly of the counter's goods - AUDIT PROF12 E2), under the crafter's limit. The client takes the piece out of its pack
 * on the answer.
 * AUDIT PROF-541 B2: A REALM CHARACTER'S PIECE LEAVES ITS RECORD IN THE SAME ACT - `realm` where its record stands, asked
 * before any other word (realm.js realmActFirst), and the piece taken out of that record by its provenance (realmTradeLaw
 * takeTradeGoods, as MARKET-ANY's listGood takes one) in the disenchant's own batch, guarded (mustChange - no disenchant,
 * no piece out of the record): a record that does not hold it, or holds it worn or bound, is refused (`prof-piece-gone`) -
 * the maker's record says where the piece is, never the products row (a piece sold to a shop or traded away is still
 * "this account's" there), and a client that kept the piece kept nothing the record holds. An offline character's pack is
 * its own save's: a piece whose row a disenchant of THIS account took already is answered `prof-no-piece` with `why:
 * 'disenchanted'`, so a save that kept it past a lost answer lets it go.
 */
export async function disenchantPiece(ctx, player, env, { character, provenance, rid, realm = null } = {}, claim = null) {
  const { db, nowS, rand, bucket } = ctx;
  const refused = asks(player, { character, rid });
  if (refused) return refused;
  const side = await realmActFirst(db, player.id, character, realm);   // AUDIT PROF-541 B2: where the record stands, first
  if (side.error) return side;
  const prior = await db.prepare('SELECT * FROM prof_disenchants WHERE player = ?1 AND rid = ?2').bind(player.id, rid).first();
  if (prior) return disenchantAnswer(db, player, prior, nowS, { repeat: true });
  const closed = shut(player, env);
  if (closed) return closed;
  if (typeof provenance !== 'string' || !PROVENANCE_RE.test(provenance)) return { error: 'bad-piece' };
  if (await overRate(ctx, `prof:${player.id}`, PROF_OPS_MAX, PROF_OPS_WINDOW_S)) return { error: 'prof-rate' };
  const p = await db.prepare('SELECT * FROM products WHERE provenance = ?1').bind(provenance).first();
  if (!p) return { error: 'prof-no-piece', ...(await db.prepare('SELECT 1 FROM prof_disenchants WHERE player = ?1 AND provenance = ?2').bind(player.id, provenance).first() ? { why: 'disenchanted' } : {}) };   // AUDIT PROF-541 B2
  if (p.owner !== player.id) return { error: 'prof-not-yours' };
  // CRAFT-HOLD (the exploit audit): its Essence goes to the Stores the market sells from - a held character's craft is
  // never turned to goods under another character's name (prepareRealmRecord's outbound hold reads the acting record alone).
  // AUDIT CRAFT-HOLD: asked only where no record is - a realm actor's own record proves the piece its, below
  const pieceHeld = side.at ? null : await craftHoldOf(db, player.id, provenance);
  if (pieceHeld) return pieceHeld;
  const r = recipeById(p.recipe);
  if (!pieceListable(p.recipe)) return { error: 'prof-no-essence' };   // AUDIT PROF-541 R2-S6: arrows (marketLaw pieceListable) - no piece the pack holds by its record
  const points = piecePoints(r, p.hand == null ? null : Number(p.hand));
  const { rank, specs } = await tracksOf(db, player.id, character, 'enchanting', nowS);
  const base = essenceOf(points);
  const essence = essenceOf(points, specs[50] === DISENCHANTER);
  if (essence < 1) return { error: 'prof-no-essence' };
  const origin = p.bought_with === 'gold' ? (Number(p.loose) === 1 ? LOOSE_ORIGIN : 'gold') : p.char_id === character && p.bought_with == null ? 'own' : 'bought';   // FB1020h ESSENCE-LOOSE
  const cap = craftCapSql('?1', '?2', 'enchanting');   // AUDIT FB1018f L5-1: the crafter's limit read in the decision itself
  const xp = scaleXp(disenchantXp(r, rank, base, p.bought_with == null), xpPct(await firmStatsOf(db, player, env, character), 'enchanting'));   // AUDIT PROF12 E2: the piece's recipe's tier, quartered; none for the counter's goods alone - CLOTH-GEMS: but for a piece of them made of own units (S1 judged by the units: never bought) - FIRM1: the Firmament's hand on it
  // AUDIT PROF-541 B2: THE RECORD'S OWN PIECE - a realm character's, out of the record its tab last checkpointed
  const prep = side.at ? await prepareRealmRecord(ctx, player.id, side.at, (save) => {
    const items = Array.isArray(save.items) ? save.items : [];
    const at = items.findIndex((rec) => rec?.provenance === provenance);
    return at >= 0 && tradeableRecord(items[at]) && takeTradeGoods(save, { items: [items[at]], gold: 0 }, [at]) ? null : 'prof-piece-gone';
  }, { outbound: true }) : null;   // INT3: the Essence it yields goes to the Stores, and the market sells it
  if (prep?.error) return prep;
  const nonce = mintId(rand);
  const decided = 'EXISTS (SELECT 1 FROM prof_disenchants WHERE player = ?1 AND rid = ?2 AND n = ?3)';
  const sv = claimBatch(db, claim, { rid, n: nonce, table: 'prof_disenchants', at: nowS });   // a held character's fee (stationVouchers.js)
  const batch = [
    ...(prep ? prep.steps : []),
    ...sv.first,
    // THE DECISION: the piece this account's, on no listing, no road and in no home - the Essence the Stores' room keeps,
    // every origin counted, and the XP what the track can take under the crafter's limit. Full Stores refuse nothing:
    // the rest of the Essence is lost and the XP comes whole, since disenchanting is Enchanting's only XP and Essence
    // is spent only from rank 50, so a refusal would stall an enchanter below it.
    db.prepare(`INSERT OR IGNORE INTO prof_disenchants (player, rid, char_id, provenance, recipe, points, essence, kept, origin, xp, at, n)
      SELECT ?1, ?3, ?2, ?4, ?5, ?6, ?7,
        MAX(0, MIN(?7, ?13 - COALESCE((SELECT SUM(qty) FROM prof_stores WHERE player = ?1 AND char_id = ?2 AND material = ?12), 0))),
        ?8,
        MAX(0, MIN(?9, ${cap} - COALESCE((SELECT xp FROM prof_tracks WHERE player = ?1 AND char_id = ?2 AND profession = 'enchanting'), 0))),
        ?10, ?11
      WHERE EXISTS (SELECT 1 FROM products WHERE provenance = ?4 AND owner = ?1 AND listed = 0)
        AND NOT EXISTS (SELECT 1 FROM market_deliveries WHERE provenance = ?4 AND collected = 0)
        AND NOT EXISTS (SELECT 1 FROM home_decor WHERE json_extract(item, '$.pv') = ?4)${sv.held}`)
      .bind(player.id, character, rid, provenance, p.recipe, points, essence, origin, xp, nowS, nonce, ARCANE_ESSENCE.key, STORES_MAX),
    ...(prep ? [mustChange(db)] : []),   // AUDIT PROF-541 B2: no disenchant, no piece out of the record - the record's step rolls back with it
    // the piece gone
    db.prepare(`DELETE FROM products WHERE provenance = ?4 AND ${decided}`).bind(player.id, rid, nonce, provenance),
    // the Essence kept in, of its origin
    db.prepare(`INSERT INTO prof_stores (player, char_id, material, origin, qty)
      SELECT player, char_id, ?4, origin, kept FROM prof_disenchants WHERE player = ?1 AND rid = ?2 AND n = ?3 AND kept > 0
      ON CONFLICT (player, char_id, material, origin) DO UPDATE SET qty = prof_stores.qty + excluded.qty`).bind(player.id, rid, nonce, ARCANE_ESSENCE.key),
    // the XP the decision credited
    db.prepare(`INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at)
      SELECT ?1, ?2, 'enchanting', MIN(${cap}, xp), ?4 FROM prof_disenchants WHERE player = ?1 AND rid = ?3 AND n = ?5
      ON CONFLICT (player, char_id, profession) DO UPDATE SET xp = MAX(prof_tracks.xp, MIN(${cap}, prof_tracks.xp + excluded.xp)), updated_at = excluded.updated_at`)
      .bind(player.id, character, rid, nowS, nonce),
    ...sv.last,
  ];
  if (!prep) await db.batch(batch);
  else {
    try {
      await db.batch(batch);
      await dropObjects(bucket, [prep.prev]);
    } catch {
      await dropIfUnnamed(db, bucket, player.id, side.at.id, prep.key);   // AUDIT REALM2 S3: a batch that landed keeps its save
      const moved = await recordMovedOf(db, player.id, side.at);
      if (moved && !(moved.error === 'seq' && moved.seq === prep.seq)) return moved;
    }
  }
  const made = await db.prepare('SELECT * FROM prof_disenchants WHERE player = ?1 AND rid = ?2').bind(player.id, rid).first();
  if (made?.n === nonce) return disenchantAnswer(db, player, made, nowS, prep ? { realm: { seq: prep.seq } } : {});
  if (made) return disenchantAnswer(db, player, made, nowS, { repeat: true });
  const now = await db.prepare('SELECT owner, listed FROM products WHERE provenance = ?1').bind(provenance).first();
  if (!now) return { error: 'prof-no-piece' };   // another request took it first
  if (now.owner !== player.id) return { error: 'prof-not-yours' };
  return { error: 'prof-piece-busy' };
}

// ─── CRAFT4: THE REFORGE WITH ESSENCE (Professions-Arc 41.7) ─────────

/** A Reforge with Essence's answer, read back from its row. */
async function reforgeAnswer(db, player, row, nowS, extra = {}) {
  return {
    ok: true, ...extra, tier: row.tier, essence: Number(row.essence), seed: Number(row.seed),
    track: trackView(await trackRow(db, player.id, row.char_id, 'enchanting'), 'enchanting', nowS),
    store: await storeOf(db, player.id, row.char_id, ARCANE_ESSENCE.key),
  };
}

/**
 * A REFORGE WITH ESSENCE (CRAFT4, Professions-Arc 41.2 and 41.7): `{ character, tier, count?, rid }` - an Enchanter of
 * rank 50 (temperLaw REFORGE_RANK; `prof-rank`) spends 2 Arcane Essence for a Magic piece's line or 5 for a Rare's the
 * first time - REFORGE-REPLACE (the owner: "Replace, price rises"): doubled for every reforge the piece has taken,
 * `count` (absent, none - a page from before the count) - (temperLaw reforgeEssence - Legendary and up, or a count no
 * piece holds, none: law 7, `prof-reforge`), a station's spend of any origin (loose first, then gold's,
 * then bought, then own, as a craft's), and is answered the seed the line
 * is replaced with - the service's CSPRNG, as a craft's quality is its roll. The service cannot see the pack: the
 * piece, its line and its count are the client's (systems/loot/lootRarity.js reforgeAffix and reforgeCount - the Loot
 * arc's own Reforge: one line, any line, always by another kind), the save's word as its tier is and as the Mages
 * Guild's reforge is; the Essence is the bound.
 * DECIDED: no XP - the Essence's XP was its disenchanting's. Refused: the Essence short (`stores-short`).
 */
export async function reforgeWithEssence(ctx, player, env, { character, tier, count = 0, rid } = {}, claim = null) {
  const { db, nowS, rand } = ctx;
  const refused = asks(player, { character, rid });
  if (refused) return refused;
  const prior = await db.prepare('SELECT * FROM prof_reforges WHERE player = ?1 AND rid = ?2').bind(player.id, rid).first();
  if (prior) return reforgeAnswer(db, player, prior, nowS, { repeat: true });
  const closed = shut(player, env);
  if (closed) return closed;
  const essence = reforgeEssence(tier, count);   // REFORGE-REPLACE: the piece's count, doubling it
  if (!essence) return { error: 'prof-reforge' };
  if (await overRate(ctx, `prof:${player.id}`, PROF_OPS_MAX, PROF_OPS_WINDOW_S)) return { error: 'prof-rate' };
  const { rank } = await tracksOf(db, player.id, character, 'enchanting', nowS);
  if (rank < REFORGE_RANK) return { error: 'prof-rank' };
  const seed = Math.floor(dice(rand) * 4294967296);
  const nonce = mintId(rand);
  const sv = claimBatch(db, claim, { rid, n: nonce, table: 'prof_reforges', at: nowS });   // a held character's fee (stationVouchers.js)
  await db.batch([
    ...sv.first,
    // THE DECISION: the Essence held - a station's (workableSql), every origin
    db.prepare(`INSERT OR IGNORE INTO prof_reforges (player, rid, char_id, tier, essence, seed, at, n)
      SELECT ?1, ?3, ?2, ?4, ?5, ?6, ?7, ?8 WHERE ${workableSql('?1', '?2', '?9')} >= ?5${sv.held}`)
      .bind(player.id, character, rid, tier, essence, seed, nowS, nonce, ARCANE_ESSENCE.key),
    // the Essence out, a station's spend (workStatements)
    ...workStatements(db, { player: player.id, character, materialSql: '?3', qtySql: '?4', guard: 'EXISTS (SELECT 1 FROM prof_reforges WHERE player = ?1 AND rid = ?5 AND n = ?6)', binds: [ARCANE_ESSENCE.key, essence, rid, nonce] }),
    ...sv.last,
  ]);
  const made = await db.prepare('SELECT * FROM prof_reforges WHERE player = ?1 AND rid = ?2').bind(player.id, rid).first();
  if (made?.n === nonce) return reforgeAnswer(db, player, made, nowS);
  if (made) return reforgeAnswer(db, player, made, nowS, { repeat: true });
  return { error: 'stores-short', material: ARCANE_ESSENCE.key };
}
