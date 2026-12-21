// @ts-check
// A mix at an alchemy station, as the service decides it. The law is src/net/mixLaw.js, which the page reads too: two to
// four ingredients out of the Stores make each effect two of them share, at the mixer's strength. Each try is rolled
// here, with a Brewer's second potion and Frugal's kept ingredients, and one statement decides the mix against the
// Stores as they stand. The mixer's Intelligence, Luck and apparatus are its realm record's: the best of each kind its
// pack holds. A station lends an Apprentice Mortar and Pestle; a mix away from one has only the pack's.
import { mintId, overRate } from './accounts.js';
import { claimBatch } from './stationVouchers.js';
import {
  asks,
  shut,
  trackView,
  trackRow,
  storeOf,
  workableSql,
  workStatements,
  workHeld,
  craftCapSql,
} from './professions.js';
import { tracksOf } from './alchemy.js';
import { dice } from './unitRoll.js';
import { realmSaveTextOf } from './realm.js';
import { firmStatsOf } from './firmament.js';
import { xpPct, scaleXp } from '../../src/net/firmament/firmamentLaw.js';
import { PROF_OPS_MAX, PROF_OPS_WINDOW_S, trackOf } from '../../src/net/professionLaw.js';
import { LOOSE_ORIGIN } from '../../src/net/bagLaw.js';
import { lawTemplate } from '../../src/systems/item/itemLaw.js';
import { alchemyDiscoveryXp } from '../../src/net/alchemyRanks.js';
import {
  MIX_TRIES_MOST,
  mixTemplateOfKey,
  mixPotion,
  mixToolsOf,
  mixToolsChosen,
  mixApparatusOf,
  mixCounterOnly,
  mixDoublePct,
  mixKeepPct,
  mixValue,
  mixXp,
  mixRolls,
  mixNameOk,
  mixNameRefusal,
} from '../../src/net/mixLaw.js';

const ALCHEMY = trackOf('alchemy');

/** A row's JSON, or `fallback` where it is none. @param {unknown} text @param {any} fallback */
function parsed(text, fallback) {
  try {
    return JSON.parse(String(text)) ?? fallback;
  } catch {
    return fallback;
  }
}

/**
 * The mixer as its realm record keeps it in R2: its Intelligence and Luck, and the apparatus its pack holds. The seat's
 * own, since the door takes no other character. None where the character has no record or the service no storage.
 * @param {{ db: any, bucket?: any }} ctx @param {string} playerId @param {string} character
 * @returns {Promise<{ intelligence: number, luck: number, apparatus: number[] }>}
 */
export async function mixerOf({ db, bucket }, playerId, character) {
  const none = { intelligence: 0, luck: 0, apparatus: [] };
  if (!bucket) return none;
  const row = await db
    .prepare('SELECT obj FROM realm_characters WHERE player = ?1 AND id = ?2 AND obj IS NOT NULL')
    .bind(playerId, character)
    .first();
  if (!row?.obj) return none;
  const save = parsed(await realmSaveTextOf(await bucket.get(row.obj)), null);
  const stats = save?.stats;
  const counted = (/** @type {unknown} */ v) =>
    Number.isSafeInteger(v) && /** @type {number} */ (v) > 0 ? /** @type {number} */ (v) : 0;
  return { intelligence: counted(stats?.intelligence), luck: counted(stats?.luck), apparatus: mixApparatusOf(save?.items) };
}

/** A mix's answer, read back from its row. @param {any} db @param {any} player @param {any} row @param {number} nowS */
async function mixAnswer(db, player, row, nowS, extra = {}) {
  /** @type {string[]} */
  const keys = parsed(row.keys, []);
  return {
    ok: true,
    ...extra,
    keys,
    record: parsed(row.record, null),
    tries: Number(row.tries),
    made: Number(row.made),
    failed: Number(row.failed),
    spent: parsed(row.spent, []),
    worth: Number(row.worth),
    xp: Number(row.xp),
    found: Number(row.found),
    track: trackView(await trackRow(db, player.id, row.char_id, ALCHEMY), ALCHEMY, nowS),
    stores: await Promise.all(keys.map((k) => storeOf(db, player.id, row.char_id, k))),
  };
}

/**
 * A MIX: `{ character, keys, tries, name?, away?, use?, seat?, rid }` - the ingredients' Stores keys, the potions to try,
 * the maker's name, true at no station, the apparatus chosen (else the best). It holds `tries` units of each key at the
 * station's origins and credits each potion's XP and each effect found under the crafter's limit. Refused: `bad-mix`,
 * `mix-name` (`why` the word), the law's `mix-count`, `mix-same`, `mix-unknown`, `mix-none`, `mix-mortar`, `mix-weak`
 * and `mix-tools` (a choice the pack cannot make), then `prof-rate` and `stores-short`.
 * @param {{ db: any, nowS: number, rand: any, bucket?: any }} ctx @param {any} player @param {any} env @param {any} body
 * @param {import('./stationVouchers.js').Claim | null} [claim] */
export async function mixAtStation(ctx, player, env, { character, keys, tries, name, away, use, rid } = {}, claim = null) {
  const { db, nowS, rand } = ctx;
  const refused = asks(player, { character, rid });
  if (refused) return refused;
  const prior = await db
    .prepare('SELECT * FROM prof_mixes WHERE player = ?1 AND rid = ?2')
    .bind(player.id, rid)
    .first();
  if (prior) return mixAnswer(db, player, prior, nowS, { repeat: true });
  const closed = shut(player, env);
  if (closed) return closed;
  if (!Array.isArray(keys) || !keys.every((k) => typeof k === 'string')) return { error: 'bad-mix' };
  if (!Number.isSafeInteger(tries) || tries < 1 || tries > MIX_TRIES_MOST) return { error: 'bad-mix' };
  if (away != null && typeof away !== 'boolean') return { error: 'bad-mix' };
  if (use != null && !Array.isArray(use)) return { error: 'bad-mix' };
  if (name != null) {
    if (!mixNameOk(name)) return { error: 'bad-mix' };
    const word = mixNameRefusal(name);
    if (word) return { error: 'mix-name', why: word };
  }
  const templates = keys.map((k) => mixTemplateOfKey(k) ?? -1);
  if (await overRate(ctx, `prof:${player.id}`, PROF_OPS_MAX, PROF_OPS_WINDOW_S)) return { error: 'prof-rate' };
  const { rank, specs } = await tracksOf(db, player.id, character, 'alchemy', nowS);
  const { intelligence, luck, apparatus } = await mixerOf(ctx, player.id, character);
  const tools = use == null ? mixToolsOf(apparatus, away !== true) : mixToolsChosen(apparatus, use, away !== true);
  if (!tools) return { error: 'mix-tools' };
  const potion = mixPotion({ templates, tools, rank, intelligence, luck, spec50: specs[50], spec100: specs[100] });
  if ('error' in potion) return { error: `mix-${potion.error}` };
  const record = name != null ? { ...potion.record, n: name } : potion.record;
  const counterOnly = mixCounterOnly(templates);
  const rolled = mixRolls(
    {
      tries,
      ingredients: keys.length,
      successPct: potion.successPct,
      doublePct: mixDoublePct(specs[50], counterOnly),
      keepPct: mixKeepPct(specs[100], counterOnly),
    },
    () => dice(rand),
  );
  const ingredientsWorth = templates.reduce((sum, t) => sum + (Number(lawTemplate(t)?.basePrice) || 0), 0);
  const worth = mixValue(potion.factor, tools.mortar, ingredientsWorth, counterOnly);
  const cameOut = tries - rolled.failed;
  const firm = xpPct(await firmStatsOf(db, player, env, character), ALCHEMY);
  const xp = scaleXp(mixXp({ effects: record.e.length, templates, rank }) * cameOut, firm);
  const discovery = counterOnly ? 0 : alchemyDiscoveryXp(rank);
  const cap = craftCapSql('?1', '?2', 'alchemy');
  const nonce = mintId(rand);
  // ?1 player ?2 character ?3 rid ?4 keys ?5 record ?6 tries ?7 made ?8 failed ?9 spent ?10 worth ?11 xp ?12 a discovery's
  // XP ?13 the effects ?14 now ?15 nonce; then each key and the units it must hold, from ?16
  const binds = [
    player.id,
    character,
    rid,
    JSON.stringify(keys),
    JSON.stringify(record),
    tries,
    rolled.made,
    rolled.failed,
    JSON.stringify(rolled.spent),
    worth,
    xp,
    discovery,
    JSON.stringify(record.e.map(([id]) => id)),
    nowS,
    nonce,
  ];
  const held = keys.map((key, i) => {
    binds.push(key, tries);
    return `${workableSql('?1', '?2', `?${16 + 2 * i}`)} >= ?${17 + 2 * i}`;
  });
  const keySlots = keys.map((_, i) => `?${16 + 2 * i}`).join(', ');
  const loose = `EXISTS (SELECT 1 FROM prof_stores WHERE player = ?1 AND char_id = ?2 AND origin = '${LOOSE_ORIGIN}' AND qty > 0 AND material IN (${keySlots}))`;
  // the effects a potion that came out finds: each the character has not made, and none for the counter's goods alone
  const found = `CASE WHEN ?7 > 0 AND ?12 > 0 THEN (SELECT COUNT(*) FROM json_each(?13) e WHERE NOT EXISTS
    (SELECT 1 FROM prof_mix_found f WHERE f.player = ?1 AND f.char_id = ?2 AND f.effect = e.value)) ELSE 0 END`;
  const decided = 'EXISTS (SELECT 1 FROM prof_mixes WHERE player = ?1 AND rid = ?5 AND n = ?6)';
  const sv = claimBatch(db, claim, { rid, n: nonce, table: 'prof_mixes', at: nowS });
  await db.batch([
    ...sv.first,
    db
      .prepare(
        `INSERT OR IGNORE INTO prof_mixes (player, rid, char_id, keys, record, tries, made, failed, spent, worth, xp, found, at, n, witnessed)
      SELECT ?1, ?3, ?2, ?4, ?5, ?6, ?7, ?8, ?9, ?10,
        MAX(0, MIN(?11 + f * ?12, ${cap} - COALESCE((SELECT xp FROM prof_tracks WHERE player = ?1 AND char_id = ?2 AND profession = '${ALCHEMY}'), 0))),
        f, ?14, ?15, CASE WHEN ${loose} THEN 0 ELSE 1 END
      FROM (SELECT ${found} AS f)
      WHERE ${held.join(' AND ')}${sv.held}`,
      )
      .bind(...binds),
    db
      .prepare(
        `INSERT OR IGNORE INTO prof_mix_found (player, char_id, effect, at)
      SELECT ?1, ?2, e.value, ?4 FROM json_each(?3) e
      WHERE EXISTS (SELECT 1 FROM prof_mixes WHERE player = ?1 AND rid = ?5 AND n = ?6 AND found > 0)`,
      )
      .bind(player.id, character, JSON.stringify(record.e.map(([id]) => id)), nowS, rid, nonce),
    ...keys.flatMap((key, i) =>
      rolled.spent[i] > 0
        ? workStatements(db, {
            player: player.id,
            character,
            materialSql: '?3',
            qtySql: '?4',
            guard: decided,
            binds: [key, rolled.spent[i], rid, nonce],
          })
        : [],
    ),
    db
      .prepare(
        `INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at)
      SELECT ?1, ?2, '${ALCHEMY}', MIN(${cap}, xp), ?4 FROM prof_mixes WHERE player = ?1 AND rid = ?3 AND n = ?5
      ON CONFLICT (player, char_id, profession) DO UPDATE SET xp = MAX(prof_tracks.xp, MIN(${cap}, prof_tracks.xp + excluded.xp)), updated_at = excluded.updated_at`,
      )
      .bind(player.id, character, rid, nowS, nonce),
    ...sv.last,
  ]);
  const made = await db.prepare('SELECT * FROM prof_mixes WHERE player = ?1 AND rid = ?2').bind(player.id, rid).first();
  if (made?.n === nonce) return mixAnswer(db, player, made, nowS);
  if (made) return mixAnswer(db, player, made, nowS, { repeat: true });
  for (const key of keys) {
    if (workHeld(await storeOf(db, player.id, character, key)) < tries) return { error: 'stores-short', material: key };
  }
  return { error: 'stores-short' };
}
