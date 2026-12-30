// @ts-check
// Refining, as the service decides it (src/net/specialGemLaw.js has the gems, their chances and what it uses). An
// Unknown Gem leaves the character's record and one of the seventy-six comes out of the service's dice, before the
// first blow falls. Three special gems a player does not want make one Unknown Gem of a type they choose. The signed
// answer is what the character's home puts in the pack (madeWords.js). The page then plays the chipping game and may
// send its blows: the service plays them again on the same stone, and a clean opening gives the Essence back.
import { overRate, mintId } from './accounts.js';
import { PROF_OPS_MAX, PROF_OPS_WINDOW_S, STORES_MAX } from '../../src/net/professionLaw.js';
import { PROVENANCE_RE } from '../../src/net/recipeLaw.js';
import { UNKNOWN_GEM_TYPES } from '../../src/net/gemVeins.js';
import { unknownGemTypeOf } from '../../src/net/unknownGemLaw.js';
import { isChipBlows, isCleanOpening } from '../../src/net/chipStone.js';
import {
  GEMS_FOR_ONE,
  REFINE_ESSENCE,
  REFINE_ESSENCE_KEY,
  REFINE_GOODS,
  REFINE_RANK,
  REFINE_XP,
  specialGemAt,
  specialGemOf,
} from '../../src/net/specialGemLaw.js';
import { STATION_ORIGINS } from '../../src/net/bagLaw.js';
import { scaleXp, xpPct } from '../../src/net/firmament/firmamentLaw.js';
import { tracksOf } from './alchemy.js';
import { prepareCraftedPieces } from './craftedPiece.js';
import { firmStatsOf } from './firmament.js';
import { gemRecordsOf } from './gemRecords.js';
import { unknownGemsOpen } from './gemHarvest.js';
import {
  craftCapSql,
  profAsks,
  profShut,
  provenanceId,
  storeOf,
  trackRow,
  trackView,
  workHeld,
  workableSql,
  workStatements,
} from './professions.js';
import { dropIfUnnamed, dropObjects, mustChange, realmActFirst, recordMovedOf } from './realm.js';
import { dice } from './unitRoll.js';

/** The track refining raises. */
const JEWELCRAFTING = 'jewelcrafting';
/** A stone's seed is one of this many. */
const SEEDS = 2 ** 32;
/** The two works, as their rows name them. */
const OPEN = 'open';
const SWAP = 'swap';

/** The most walled origin of the Essence a character's stations spend next, in SQL: a refund is walled as that was. */
const ESSENCE_ORIGIN_SQL = `COALESCE(${STATION_ORIGINS.map(
  (origin) =>
    `(SELECT origin FROM prof_stores WHERE player = ?1 AND char_id = ?2 AND material = '${REFINE_ESSENCE_KEY}' AND origin = '${origin}' AND qty > 0)`,
).join(', ')})`;

/** A work's row by its request. @param {any} db @param {any} player @param {unknown} rid */
const readWork = (db, player, rid) =>
  db.prepare('SELECT * FROM prof_refines WHERE player = ?1 AND rid = ?2').bind(player.id, rid).first();

/** A work's answer, read back from its row. An opening says its stone's seed and rank, for the page to play it.
 *  @param {any} db @param {any} player @param {any} row @param {number} nowS @param {object} [extra] */
async function workAnswer(db, player, row, nowS, extra = {}) {
  const isOpening = row.work === OPEN;
  const stores = isOpening ? REFINE_GOODS.map(({ key }) => storeOf(db, player.id, row.char_id, key)) : [];
  return {
    ok: true,
    ...extra,
    work: row.work,
    type: row.type,
    record: row.made,
    ...(isOpening
      ? { gem: row.gem, seed: Number(row.seed), rank: Number(row.rank), isClean: row.clean_at !== null }
      : {}),
    xp: Number(row.xp),
    track: trackView(await trackRow(db, player.id, row.char_id, JEWELCRAFTING), JEWELCRAFTING, nowS),
    stores: await Promise.all(stores),
  };
}

/** The refusal of gems that cannot be used, which names in `gone` the ones a work has used up: only those leave the
 *  player's pack. @param {Map<string, import('./gemRecords.js').GemRecord>} records @param {readonly string[]} ids */
const goneRefusal = (records, ids) => ({ error: 'prof-gem-gone', gone: ids.filter((id) => records.get(id)?.spent) });

/** The records of `ids`, each unspent and of `kind`, or `{ error }`: a gem the service has no word of yet was found a
 *  moment ago, and one it has already used up is nobody's any more.
 *  @param {any} db @param {readonly string[]} ids @param {string} kind */
async function unspentRecords(db, ids, kind) {
  const records = await gemRecordsOf(db, ids);
  if (ids.some((id) => !records.has(id))) return { error: 'prof-gem-new' };
  if (ids.some((id) => records.get(id)?.kind !== kind || records.get(id)?.spent)) return goneRefusal(records, ids);
  return { records };
}

/**
 * What both works ask before they look at a gem: an online character whose record stands where the page says, an open
 * switch, the ops' own rate, and the rank. Answers `{ answer }` for a request this character asked before, `{ error }`,
 * or `{ at, rank }`.
 * @param {any} ctx @param {any} player @param {any} env @param {{ character: string, rid: string, realm: any }} asked
 */
async function admitted(ctx, player, env, { character, rid, realm }) {
  const { db, nowS } = ctx;
  const refused = profAsks(player, { character, rid });
  if (refused) return refused;
  const side = realm ? await realmActFirst(db, player.id, String(character), realm) : null;
  if (side?.error) return side;
  const prior = await readWork(db, player, rid);
  // one work gives one character one gem: another character of the account does not hear its answer
  if (prior && prior.char_id !== character) return { error: 'prof-gem-gone' };
  if (prior) return { answer: await workAnswer(db, player, prior, nowS, { repeat: true }) };
  if (!side?.at) return { error: 'realm-needed' }; // with no record named, it only asks what a work came to
  const closed = profShut(player, env);
  if (closed) return closed;
  if (!(await unknownGemsOpen(ctx, player, env))) return { error: 'prof-refining-closed' };
  if (await overRate(ctx, `prof:${player.id}`, PROF_OPS_MAX, PROF_OPS_WINDOW_S)) return { error: 'prof-rate' };
  const { rank } = await tracksOf(db, player.id, character, JEWELCRAFTING, nowS);
  return rank < REFINE_RANK ? { error: 'prof-rank' } : { at: side.at, rank };
}

/**
 * A decided work: the gems out of the character's record, the row, the old records spent and the new one written, all
 * in one batch or not at all. An opening's goods leave the Stores, and its experience is paid under the crafter's limit.
 * @param {any} ctx @param {any} player @param {any} row the row as it is to stand @param {any} prep the record's own steps
 * @param {{ id: string }} at where the record stood
 */
async function decide(ctx, player, row, prep, at) {
  const { db, nowS, bucket } = ctx;
  const isOpening = row.work === OPEN;
  const goods = isOpening ? REFINE_GOODS : [];
  const cap = craftCapSql('?1', '?2', JEWELCRAFTING);
  const trackXp = `COALESCE((SELECT xp FROM prof_tracks WHERE player = ?1 AND char_id = ?2 AND profession = '${JEWELCRAFTING}'), 0)`;
  const spent = JSON.stringify(row.spent);
  const held = goods.map((_, i) => `${workableSql('?1', '?2', `?${14 + 2 * i}`)} >= ?${15 + 2 * i}`);
  const decided = 'EXISTS (SELECT 1 FROM prof_refines WHERE player = ?1 AND rid = ?2 AND n = ?3)';
  const batch = [
    ...prep.steps,
    db
      .prepare(
        `INSERT OR IGNORE INTO prof_refines (player, char_id, rid, work, spent, type, gem, made, seed, rank, xp, at, n, origin)
        SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, MAX(0, MIN(?11, ${cap} - ${trackXp})), ?12, ?13, ${isOpening ? ESSENCE_ORIGIN_SQL : 'NULL'}
        WHERE (SELECT COUNT(*) FROM gem_records WHERE id IN (SELECT value FROM json_each(?5)) AND spent_at IS NULL) = ${row.spent.length}
        ${held.map((sql) => `AND ${sql}`).join(' ')}`,
      )
      .bind(
        player.id,
        row.character,
        row.rid,
        row.work,
        spent,
        row.type,
        row.gem,
        row.made,
        row.seed,
        row.rank,
        row.xp,
        nowS,
        row.n,
        ...goods.flatMap((good) => [good.key, good.n]),
      ),
    mustChange(db), // no work, no gem out of the record
    db
      .prepare(`UPDATE gem_records SET spent_at = ?4 WHERE id IN (SELECT value FROM json_each(?5)) AND ${decided}`)
      .bind(player.id, row.rid, row.n, nowS, spent),
    db
      .prepare(
        `INSERT INTO gem_records (id, kind, type, gem, source, player, char_id, found_at)
        SELECT made, ?4, type, gem, work, player, char_id, at FROM prof_refines WHERE player = ?1 AND rid = ?2 AND n = ?3`,
      )
      .bind(player.id, row.rid, row.n, isOpening ? 'special' : 'unknown'),
    ...goods.flatMap((good) =>
      workStatements(db, {
        player: player.id,
        character: row.character,
        materialSql: '?3',
        qtySql: '?4',
        guard: 'EXISTS (SELECT 1 FROM prof_refines WHERE player = ?1 AND rid = ?5 AND n = ?6)',
        binds: [good.key, good.n, row.rid, row.n],
      }),
    ),
    db
      .prepare(
        `INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at)
        SELECT ?1, ?2, '${JEWELCRAFTING}', MIN(${cap}, xp), ?3 FROM prof_refines WHERE player = ?1 AND rid = ?4 AND n = ?5 AND xp > 0
        ON CONFLICT (player, char_id, profession) DO UPDATE SET
          xp = MAX(prof_tracks.xp, MIN(${cap}, prof_tracks.xp + excluded.xp)), updated_at = excluded.updated_at`,
      )
      .bind(player.id, row.character, nowS, row.rid, row.n),
  ];
  try {
    await db.batch(batch);
    await dropObjects(bucket, [prep.prev]);
  } catch {
    await dropIfUnnamed(db, bucket, player.id, at.id, prep.key); // a batch that landed keeps its save
    const moved = await recordMovedOf(db, player.id, at);
    if (moved && !(moved.error === 'seq' && moved.seq === prep.seq)) return moved;
  }
  const made = await readWork(db, player, row.rid);
  if (made)
    return workAnswer(db, player, made, nowS, made.n === row.n ? { realm: { seq: prep.seq } } : { repeat: true });
  for (const good of goods) {
    if (workHeld(await storeOf(db, player.id, row.character, good.key)) < good.n)
      return { error: 'stores-short', material: good.key };
  }
  // gems still unspent were refused by the database's own fault, and the page asks again
  const refusal = goneRefusal(await gemRecordsOf(db, row.spent), row.spent);
  return refusal.gone.length ? refusal : { error: 'server' };
}

/** The gems of `ids` out of the character's record, each a gem `isRight` takes, in the pack's own way out.
 *  @param {any} ctx @param {any} player @param {any} at @param {readonly string[]} ids @param {(item: any, id: string) => boolean} isRight */
async function takenOut(ctx, player, at, ids, isRight) {
  const prep = await prepareCraftedPieces(ctx, player.id, at, ids, false, (moved) =>
    moved.every((item, index) => isRight(item, ids[index])) ? null : 'prof-gem-gone',
  );
  return prep.error === 'market-piece-gone' ? { error: 'prof-gem-gone' } : prep;
}

/**
 * An Unknown Gem opened: `{ character, gem, rid, realm }`, `gem` its record's id and `realm` where the character's
 * record stands. The answer names the special gem, its record, and the seed and rank its stone is played by. Refused
 * while the switch is closed, below the rank, with the goods short, or where the gem is not in the character's pack.
 * @param {any} ctx @param {any} player @param {any} env @param {any} [body]
 */
export async function refineGem(ctx, player, env, body = {}) {
  const { character, gem, rid, realm = null } = body;
  const { db, nowS, rand } = ctx;
  const door = await admitted(ctx, player, env, { character, rid, realm });
  if (door.answer || door.error) return door.answer ?? door;
  if (typeof gem !== 'string' || !PROVENANCE_RE.test(gem)) return { error: 'bad-piece' };
  const found = await unspentRecords(db, [gem], 'unknown');
  if (!found.records) return found;
  const type = String(found.records.get(gem)?.type);
  const prep = await takenOut(ctx, player, door.at, [gem], (item) => unknownGemTypeOf(item) === type);
  if (prep.error) return prep;
  const row = {
    character,
    rid,
    work: OPEN,
    spent: [gem],
    type,
    gem: specialGemAt(type, dice(rand)).id,
    made: provenanceId(rand),
    seed: Math.floor(dice(rand) * SEEDS),
    rank: door.rank,
    xp: scaleXp(REFINE_XP, xpPct(await firmStatsOf(db, player, env, character), JEWELCRAFTING)),
    n: mintId(rand),
  };
  return decide({ ...ctx, nowS }, player, row, prep, door.at);
}

/**
 * Three special gems for one Unknown Gem: `{ character, gems, type, rid, realm }`, `gems` their records' ids. It uses
 * nothing else and pays no experience, or a player could open and trade the same gems for ever.
 * @param {any} ctx @param {any} player @param {any} env @param {any} [body]
 */
export async function swapGems(ctx, player, env, body = {}) {
  const { character, gems, type, rid, realm = null } = body;
  const { db, rand } = ctx;
  const door = await admitted(ctx, player, env, { character, rid, realm });
  if (door.answer || door.error) return door.answer ?? door;
  const isList = Array.isArray(gems) && gems.length === GEMS_FOR_ONE && new Set(gems).size === GEMS_FOR_ONE;
  if (!isList || !gems.every((id) => typeof id === 'string' && PROVENANCE_RE.test(id))) return { error: 'bad-piece' };
  if (!UNKNOWN_GEM_TYPES.includes(type)) return { error: 'prof-gem-type' };
  const found = await unspentRecords(db, gems, 'special');
  if (!found.records) return found;
  const { records } = found;
  const prep = await takenOut(
    ctx,
    player,
    door.at,
    gems,
    (item, id) => specialGemOf(item)?.id === records.get(id)?.gem,
  );
  if (prep.error) return prep;
  const row = {
    character,
    rid,
    work: SWAP,
    spent: gems,
    type,
    gem: null,
    made: provenanceId(rand),
    seed: null,
    rank: door.rank,
    xp: 0,
    n: mintId(rand),
  };
  return decide(ctx, player, row, prep, door.at);
}

/**
 * A clean opening claimed: `{ character, rid, blows }`, `rid` the opening's request and `blows` the page's, in their
 * order. They are played again on the opening's own stone, and one that comes open with no slip gives its Arcane
 * Essence back, once, as far as the Stores have room.
 * @param {any} ctx @param {any} player @param {any} _env @param {any} [body]
 */
export async function claimClean(ctx, player, _env, { character, rid, blows } = {}) {
  const { db, nowS } = ctx;
  const refused = profAsks(player, { character, rid });
  if (refused) return refused;
  const opening = await readWork(db, player, rid);
  if (!opening || opening.work !== OPEN || opening.char_id !== character) return { error: 'prof-gem-gone' };
  if (opening.clean_at !== null) return workAnswer(db, player, opening, nowS, { repeat: true });
  if (!isChipBlows(blows)) return { error: 'prof-not-clean' };
  if (await overRate(ctx, `prof:${player.id}`, PROF_OPS_MAX, PROF_OPS_WINDOW_S)) return { error: 'prof-rate' };
  if (!isCleanOpening(opening.gem, Number(opening.seed), Number(opening.rank), blows))
    return { error: 'prof-not-clean' };
  const room = `MIN(${REFINE_ESSENCE}, ${STORES_MAX} - COALESCE((SELECT SUM(qty) FROM prof_stores WHERE player = ?1 AND char_id = ?3 AND material = '${REFINE_ESSENCE_KEY}'), 0))`;
  await db.batch([
    db
      .prepare(
        `INSERT INTO prof_stores (player, char_id, material, origin, qty)
        SELECT player, char_id, '${REFINE_ESSENCE_KEY}', origin, ${room} FROM prof_refines
          WHERE player = ?1 AND rid = ?2 AND char_id = ?3 AND clean_at IS NULL AND ${room} > 0
        ON CONFLICT (player, char_id, material, origin) DO UPDATE SET qty = prof_stores.qty + excluded.qty`,
      )
      .bind(player.id, rid, character),
    db
      .prepare('UPDATE prof_refines SET clean_at = ?3 WHERE player = ?1 AND rid = ?2 AND clean_at IS NULL')
      .bind(player.id, rid, nowS),
  ]);
  return workAnswer(db, player, await readWork(db, player, rid), nowS);
}
