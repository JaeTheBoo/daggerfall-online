// @ts-check
// A Profession Scroll read (POST /v1/prof/scroll): one craft's place past Journeyman given up, the craft back at rank 50,
// so its player can specialize in another (professionLaw.js CRAFTS_ABOVE_JOURNEYMAN). The scroll is the home's word:
// its voucher (net/scrollVoucher.js) says one was taken from the pack for this read, and the read's row spends it in
// the reset's own batch. A read the service refuses is written unmade and answered with the signed refusal (`rs`), on
// which the home gives the scroll back once. A read asked again after it was made answers as made. The reset clears the
// rank-100 choice, which needs rank 100 again, and a Firmament its lower Craft points no longer pay for is cleared free.
import { asks, freeBit, shut, trackRow, trackView } from './professions.js';
import { firmamentKeptWithin } from './firmament.js';
import { mustChange } from './realm.js';
import {
  JOURNEYMAN_RANK,
  PROFESSIONS,
  holdsCraftPlace,
  isCraftTrack,
  rankOfXp,
  trackOf,
  trackRankOfXp,
  trackXpForRank,
} from '../../src/net/professionLaw.js';
import { scrollRefusalSig, scrollVoucherTrue } from '../../src/net/scrollVoucher.js';

/** How many times a read is decided again when a batch it raced with changed what it read. */
const READ_TRIES = 3;
/** The rank whose choice the reset clears: rank 50's stays, as the craft still holds rank 50. */
const CLEARED_SPEC_RANK = 100;

/** A read's row, or null. @param {any} db @param {string} characterId @param {string} w */
const readRow = (db, characterId, w) =>
  db.prepare('SELECT player, profession, made FROM prof_scroll_reads WHERE char_id = ?1 AND w = ?2').bind(characterId, w).first();

/**
 * Every known track's rank once craft `profession` stands at rank 50: the purse the Firmament is read against after
 * it, counted as the Firmament counts it, on the shared scale (firmament.js pursesOf).
 * @param {any} db @param {string} playerId @param {string} characterId @param {string} profession
 * @returns {Promise<Record<string, number>>}
 */
async function ranksAfterReset(db, playerId, characterId, profession) {
  const rows = await db.prepare('SELECT profession, xp FROM prof_tracks WHERE player = ?1 AND char_id = ?2').bind(playerId, characterId).all();
  /** @type {Record<string, number>} */
  const ranks = {};
  for (const row of rows?.results ?? [])
    if (PROFESSIONS.some((p) => p.id === row.profession)) ranks[row.profession] = rankOfXp(Number(row.xp ?? 0));
  ranks[profession] = rankOfXp(trackXpForRank(profession, JOURNEYMAN_RANK));
  return ranks;
}

/**
 * POST /v1/prof/scroll `{ character, profession, v }`: the craft taken back to rank 50 by the scroll voucher `v` spends.
 * Answers `{ ok, track, firmament? }` (`firmament: 'cleared'` when its tree no longer fit), `{ ok, repeat, track }` for
 * a read made before, or `{ error, rs? }`: `rs` the signed refusal a scroll comes back on.
 * @param {{ db: any, nowS: number }} ctx @param {any} player @param {any} env @param {any} [body]
 */
export async function readProfScroll(ctx, player, env, body = {}) {
  const { db, nowS } = ctx;
  const character = body?.character;
  const refused = asks(player, { character, needRid: false });
  if (refused) return refused;
  const closed = shut(player, env);
  if (closed) return closed;
  const voucher = await scrollVoucherTrue(env?.VAULT_KEY, character, body?.v);
  if (!voucher) return { error: 'prof-scroll-voucher' };
  const profession = trackOf(body?.profession);
  const answer = async (/** @type {Record<string, unknown>} */ extra = {}) => ({
    ok: true,
    ...extra,
    track: trackView(await trackRow(db, player.id, character, profession), profession, nowS),
  });
  /** What a read already written answers: made for this craft, as made; made for another, used; unmade, refused. */
  const settled = async (/** @type {any} */ row, /** @type {string} */ error) => {
    if (Number(row?.made) === 1)
      return row.player === player.id && row.profession === profession ? answer({ repeat: true }) : { error: 'prof-scroll-used' };
    const rs = await scrollRefusalSig(env?.VAULT_KEY, character, voucher.w);
    return { error, ...(rs ? { rs } : {}) };
  };

  /** A read refused for `error`: written unmade, so its voucher pays for nothing later, and answered with the refusal. */
  const refuse = async (/** @type {string} */ error) => {
    await db
      .prepare('INSERT OR IGNORE INTO prof_scroll_reads (char_id, w, player, profession, made, at) VALUES (?1, ?2, ?3, ?4, 0, ?5)')
      .bind(character, voucher.w, player.id, String(profession ?? ''), nowS)
      .run();
    return settled(await readRow(db, character, voucher.w), error);
  };
  const pastJourneyman = trackXpForRank(profession, JOURNEYMAN_RANK + 1);
  for (let tries = 0; tries < READ_TRIES; tries++) {
    const before = await readRow(db, character, voucher.w);
    if (before) return settled(before, 'prof-scroll-used');
    if (!isCraftTrack(profession)) return refuse('prof-scroll-craft');
    const track = await trackRow(db, player.id, character, profession);
    const placed = Number(track?.past_journeyman ?? 0) === 1;
    if (!holdsCraftPlace(trackRankOfXp(profession, Number(track?.xp ?? 0)), placed)) return refuse('prof-scroll-rank');
    const ranks = await ranksAfterReset(db, player.id, character, profession);
    const firmament = await firmamentKeptWithin(ctx, player.id, character, ranks, nowS);
    try {
      await db.batch([
        // a plain INSERT: a read written meanwhile under this voucher refuses the whole batch
        db
          .prepare('INSERT INTO prof_scroll_reads (char_id, w, player, profession, made, at) VALUES (?1, ?2, ?3, ?4, 1, ?5)')
          .bind(character, voucher.w, player.id, profession, nowS),
        db
          .prepare(
            `UPDATE prof_tracks SET xp = CASE WHEN xp >= ?8 THEN ?4 ELSE xp END, spec100 = NULL, spec100_at = NULL,
              respec_to = CASE WHEN respec_rank = ?5 THEN NULL ELSE respec_to END,
              free_respec = free_respec & ~?6, updated_at = ?7
            WHERE player = ?1 AND char_id = ?2 AND profession = ?3 AND (xp >= ?8
              OR EXISTS (SELECT 1 FROM prof_places q WHERE q.player = ?1 AND q.char_id = ?2 AND q.profession = ?3))`,
          )
          .bind(player.id, character, profession, trackXpForRank(profession, JOURNEYMAN_RANK), CLEARED_SPEC_RANK, freeBit(CLEARED_SPEC_RANK), nowS, pastJourneyman),
        mustChange(db),
        db.prepare('DELETE FROM prof_places WHERE player = ?1 AND char_id = ?2 AND profession = ?3').bind(player.id, character, profession),
        ...firmament.steps,
      ]);
      return answer(firmament.cleared ? { firmament: 'cleared' } : {});
    } catch {
      // a read, a track or a tree moved while this one was decided: read them again
    }
  }
  return { error: 'prof-scroll-busy' };
}
