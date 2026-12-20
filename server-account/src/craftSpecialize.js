// @ts-check
// Specialize (POST /v1/prof/specialize): a craft rises past rank 50 only once its player specializes in it, and at most
// three crafts hold a place past Journeyman (professionLaw.js CRAFTS_ABOVE_JOURNEYMAN). A craft that already stands past
// rank 50 holds its place by its XP. One statement writes the place and counts the places taken, so two asks at once
// can never take a third. Asked again, it answers as made. A Profession Scroll's reset gives the place up.
import { asks, shut, TRACK_COLUMNS, trackView } from './professions.js';
import {
  CRAFTS_ABOVE_JOURNEYMAN,
  JOURNEYMAN_RANK,
  PROFESSIONS,
  specializeRefusalOf,
  trackOf,
  trackXpForRank,
} from '../../src/net/professionLaw.js';

/** The six crafts. */
const CRAFTS = PROFESSIONS.filter((p) => p.kind === 'crafting');
/** Their tracks, as an SQL list. */
const CRAFTS_SQL = CRAFTS.map((p) => `'${p.id}'`).join(', ');
/** Rank 51's XP on each craft's own curve, as SQL over a track row `t`: Alchemy climbs its own. */
const PAST_SQL = `(CASE t.profession ${CRAFTS.map((p) => `WHEN '${p.id}' THEN ${trackXpForRank(p.id, JOURNEYMAN_RANK + 1)}`).join(' ')} END)`;

/**
 * POST /v1/prof/specialize `{ character, profession }`: its player specializes in a craft at rank 50. Answers
 * `{ ok, track }`, or `{ error }`: `prof-specialize-full` where three crafts hold their places, `prof-rank` below rank 50,
 * `prof-specialize` for a track that is no craft.
 * @param {{ db: any, nowS: number }} ctx @param {any} player @param {any} env @param {any} [body]
 */
export async function specializeCraft(ctx, player, env, body = {}) {
  const { db, nowS } = ctx;
  const character = body?.character;
  const refused = asks(player, { character, needRid: false }) ?? shut(player, env);
  if (refused) return refused;
  const profession = trackOf(String(body?.profession ?? ''));
  const past = trackXpForRank(profession, JOURNEYMAN_RANK + 1);
  await db
    .prepare(
      `INSERT OR IGNORE INTO prof_places (player, char_id, profession, at)
      SELECT ?1, ?2, ?3, ?4 WHERE ?3 IN (${CRAFTS_SQL})
        AND EXISTS (SELECT 1 FROM prof_tracks WHERE player = ?1 AND char_id = ?2 AND profession = ?3 AND xp >= ?5 AND xp < ?6)
        AND (SELECT COUNT(*) FROM prof_tracks t WHERE t.player = ?1 AND t.char_id = ?2 AND t.profession IN (${CRAFTS_SQL})
          AND (t.xp >= ${PAST_SQL} OR EXISTS (SELECT 1 FROM prof_places q WHERE q.player = ?1 AND q.char_id = ?2 AND q.profession = t.profession))) < ?7`,
    )
    .bind(player.id, character, profession, nowS, trackXpForRank(profession, JOURNEYMAN_RANK), past, CRAFTS_ABOVE_JOURNEYMAN)
    .run();
  const rows = (await db.prepare(`SELECT ${TRACK_COLUMNS} FROM prof_tracks t WHERE t.player = ?1 AND t.char_id = ?2`).bind(player.id, character).all())?.results ?? [];
  const views = rows.map((/** @type {any} */ row) => trackView(row, row.profession, nowS));
  const why = specializeRefusalOf(views, profession);
  if (why !== 'prof-specialized') return { error: why ?? 'prof-specialize' };
  return { ok: true, track: views.find((view) => view.profession === profession) };
}
