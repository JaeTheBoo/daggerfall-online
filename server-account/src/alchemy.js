// @ts-check
// ═══════════════════════════════════════════════════════════════════
// PROF12 (2026-10-02, Mac: "2 and 4"; "lets just finish out everything
// before merge") - ALCHEMY'S BREW AND THE REFORGE WITH ESSENCE, AS THE
// SERVICE KEEPS THEM (bible/06-Systems/Professions-Arc.md 3.3, 4.3, 9.3,
// 37; the law is src/net/alchemyLaw.js, which the client reads too).
//
// TWO DOORS, ONE BOOK (9.3). DFU's own potion maker and item maker stay
// 1:1 and earn nothing online: the service never sees them. What it sees
// is a MIX at an alchemy station (mixing.js) - the brew it decided before
// still answers its own rows - and DISENCHANTING a piece it minted (its
// provenance) into Arcane Essence (disenchant.js).
//
// The professions' own laws stand (professions.js): a registered
// account's character, the switch, one statement deciding each act
// against the rows as they stand with a fresh nonce, a request asked twice
// answered from its row (`repeat`), bought units spent first, every clock
// an argument.
// ═══════════════════════════════════════════════════════════════════
import { mintId, overRate } from './accounts.js';
import { claimBatch } from './stationVouchers.js';
import {
  asks, shut, trackView, trackRow, storeOf, workableSql, workStatements,   // FB1020h ESSENCE-LOOSE: the Reforge a station's spend
} from './professions.js';
import { dice } from './unitRoll.js';   // SILVER-FINDS: the service's dice moved below professions.js and marks.js
import { trackRankOfXp, specsAt, PROF_OPS_MAX, PROF_OPS_WINDOW_S, ARCANE_ESSENCE, trackOf } from '../../src/net/professionLaw.js';
import { reforgeEssence, REFORGE_RANK } from '../../src/net/temperLaw.js';   // CRAFT4: the Reforge with Essence

/** The character's tracks, their ranks, and the experience and the choices one stands under now. */
export async function tracksOf(db, player, character, profession, nowS) {
  const { results: tracks = [] } = await db.prepare('SELECT * FROM prof_tracks WHERE player = ?1 AND char_id = ?2').bind(player, character).all();
  const ranks = Object.fromEntries(tracks.map((t) => [t.profession, trackRankOfXp(t.profession, Number(t.xp))]));
  const craft = trackOf(profession);
  const track = tracks.find((t) => t.profession === craft);
  return { ranks, rank: ranks[craft] ?? 0, xp: Number(track?.xp ?? 0), specs: specsAt(track, nowS) };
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
