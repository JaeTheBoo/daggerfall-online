// @ts-check
// A town's name as the players' games give it. The game builds the towns past the Iliac Bay in each browser, so the
// service knows a board by its map id alone. The game names a town's board once a page (/v1/board/place), and the
// staff page's Settlements tab finds a town by that name (staffSettlement.js). The newest word stands: a name is only
// what a game said, and staff read it as that.
//
// Also kept here: a board note a moderator removed, held REMOVED_NOTE_KEEP_S so staff can read what was taken down.
import { overRate } from './accounts.js';
import { boardKeyOk } from '../../src/net/boardLaw.js';
import { visibleText, worldPixelOk } from '../../src/net/wire.js';
import { placeLandOk } from '../../src/net/landWitnessLaw.js';

/** A town's longest name, in characters (a MAPS.BSA name is 32 bytes; a town past the Bay is named by the game). */
export const BOARD_PLACE_NAME_MAX = 48;
/** How many towns one account may name an hour: a player walks through a few towns; a script naming every map id stops. */
export const BOARD_PLACES_HOUR_MAX = 60;
/** How long a removed note is kept for staff to read. */
export const REMOVED_NOTE_KEEP_S = 30 * 24 * 60 * 60;

/** A town's name as kept: one line of the characters a player's words may carry, or null. @param {unknown} name */
export function boardPlaceName(name) {
  if (typeof name !== 'string') return null;
  const words = visibleText(name.slice(0, 4 * BOARD_PLACE_NAME_MAX).replace(/\s+/g, ' ')).trim();
  return words && words.length <= BOARD_PLACE_NAME_MAX ? words : null;
}

/**
 * A town's board named: `{ map, name, px, py, land }`, kept as the newest word for that map id. A name the row already
 * holds writes nothing, nor does a board past the Bay named on an older land. The caller has asked whether the board is
 * open to this account.
 * @param {{ db: any, nowS: number }} ctx @param {{ id: string }} player @param {any} body
 */
export async function nameBoardPlace(ctx, player, body) {
  const mapId = Number(body?.map);
  const name = boardPlaceName(body?.name);
  if (!boardKeyOk(mapId) || !name || !worldPixelOk(body?.px) || !worldPixelOk(body?.py)) return { error: 'bad-place' };
  if (!placeLandOk(body.px, body.py, body.land)) return { ok: true, named: false };
  if (await overRate(ctx, `boardplace:${player.id}`, BOARD_PLACES_HOUR_MAX, 3600)) return { error: 'board-rate' };
  const written = await ctx.db
    .prepare(
      `INSERT INTO board_places (map_id, name, name_lc, px, py, by, at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
      ON CONFLICT (map_id) DO UPDATE SET name = excluded.name, name_lc = excluded.name_lc, px = excluded.px, py = excluded.py,
        by = excluded.by, at = excluded.at
      WHERE board_places.name != excluded.name OR board_places.px != excluded.px OR board_places.py != excluded.py`,
    )
    .bind(mapId, name, name.toLowerCase(), body.px, body.py, player.id, ctx.nowS)
    .run();
  return { ok: true, named: Number(written?.meta?.changes ?? 0) > 0 };
}

/**
 * The statements that keep a copy of a note about to be removed, run in the batch that deletes it. The copies past
 * their days go in the same batch, so the hourly clock asks nothing for them; a read shows only a copy in its days.
 * @param {any} db @param {string} noteId @param {{ id?: string }|null} remover @param {string|null} removerName @param {number} nowS
 */
export function keepRemovedNote(db, noteId, remover, removerName, nowS) {
  return [
    db.prepare('DELETE FROM board_notes_removed WHERE until <= ?1').bind(nowS),
    db
      .prepare(
        `INSERT OR REPLACE INTO board_notes_removed (id, map_id, author, author_name, subject, body, at, removed_at, removed_by, removed_by_name, until)
        SELECT id, map_id, author, author_name, subject, body, at, ?2, ?3, ?4, ?5 FROM board_notes WHERE id = ?1`,
      )
      .bind(noteId, nowS, remover?.id ?? null, removerName, nowS + REMOVED_NOTE_KEEP_S),
  ];
}
