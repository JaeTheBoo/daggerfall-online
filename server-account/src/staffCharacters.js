// @ts-check
// The staff page's Characters tab (staff/app/charactersTab.js): the realm's characters, in play now or not; one
// character's record read off its row and its save; its trends from the hours the service already keeps; every piece it
// owns; its trade hold (staffCharacterHolds.js); and two acts no other door makes, a purse lowered and an account's
// silver taken. Every door is an Admin's (on the beta, the Discord role Project Lead or Lead Developer), asked here on
// every request, and each act writes its audit row. A piece's Hold, Release and Revoke are staffRealm.js's, beside the
// Remove whose walk they share.
import { displayName, mintId, isMuted } from './accounts.js';
import { findAccount, strikesOf, isBanned } from './sanctions.js';
import { REALM_ID_RE, REALM_PLAYING_S, realmSaveTextOf, seizeRealmRecord, dropIfUnnamed, dropObjects } from './realm.js';
import { staffFinding, NOTE_MAX } from './review.js';
import { balanceOf } from './marks.js';
import { charView, lawOf, flagged, saveViewOf, pieceNameOf, onlineNow } from './staffPlayers.js';
import { renownForXp } from '../../src/net/renown.js';
import { utcDay } from '../../src/net/marksLaw.js';
import { worldPixelOk } from '../../src/net/wire.js';
import { BAN_FOREVER } from '../../src/net/safety/safetyLaw.js';
import { ENCHANTMENT_TYPES } from '../../src/formats/magicDef.js';
import { enchantmentName, enchantmentParamName } from '../../src/systems/enchantmentCatalogue.js';
import { WEAPON_MATERIALS } from '../../src/characters/weapons.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';
import { tellServiceMove } from './liveMove.js';
import { characterHolds } from './staffCharacterHolds.js';

export const CHARACTER_ROUTES = Object.freeze([
  '/v1/staff/characters',
  '/v1/staff/character',
  '/v1/staff/character/trends',
  '/v1/staff/character/items',
  '/v1/staff/character/holds',
  '/v1/staff/character/gold',
  '/v1/staff/marks/remove',
]);

/** Characters one page of the list answers. */
export const CHARACTERS_PAGE = 50;
/** The trends' window: its days by default, and at most (the wealth hours and the progress hours are kept 30). */
export const TRENDS_DAYS = 7;
export const TRENDS_DAYS_MAX = 30;
/** The most gold one Remove gold takes, and the most silver one Remove silver takes (a balance's own bound). */
export const GOLD_REMOVE_MAX = 1_000_000_000;
export const MARKS_REMOVE_MAX = 10_000_000;
/** The ledger's word for silver staff took: the service's alone, so no rule the relay reads names it. */
export const MARKS_STAFF_KIND = 'staff-remove';
/** A read of one view is written once in this, a member and a view (staff.js STAFF_READ_ROW_S's reason). */
const READ_ROW_S = 10 * 60;
const DAY_S = 86_400;

const parse = (/** @type {unknown} */ text) => {
  try {
    return typeof text === 'string' ? JSON.parse(text) : null;
  } catch {
    return null;
  }
};
const noteOf = (/** @type {unknown} */ value) => (typeof value === 'string' && value.trim() ? value.trim().slice(0, NOTE_MAX) : null);
const wholeIn = (/** @type {unknown} */ value, /** @type {number} */ most) =>
  Number.isSafeInteger(value) && /** @type {number} */ (value) >= 1 && /** @type {number} */ (value) <= most ? /** @type {number} */ (value) : null;

/** An enchantment's type number to its catalogue key, and a material's number to its name, a weapon's and an armour's. */
const ENCHANTMENT_KEY_OF = new Map(Object.entries(ENCHANTMENT_TYPES).map(([key, type]) => [type, key]));
const WEAPON_MATERIAL_OF = new Map(Object.entries(WEAPON_MATERIALS).map(([name, value]) => [value, name]));
const ARMOR_MATERIAL_OF = new Map(Object.entries(ARMOR_MATERIAL).map(([name, value]) => [value, name]));

/** A piece's row with its material and enchantments in words, for the page's hover card. @param {any} row */
export function namedPiece(row) {
  const materials = row.group === 'Armor' ? ARMOR_MATERIAL_OF : row.group === 'Weapons' ? WEAPON_MATERIAL_OF : null;
  const enchantments = (row.ench ?? []).map((/** @type {[number, number]} */ [type, param]) => {
    const key = ENCHANTMENT_KEY_OF.get(type);
    return { type, param, name: key ? enchantmentName(key) : `Enchantment ${type}`, setting: key && param >= 0 ? enchantmentParamName(key, param) || null : null };
  });
  return { ...row, materialName: materials?.get(row.material) ?? null, ...(enchantments.length ? { enchantments } : {}) };
}

/**
 * Where a save stands: the world map pixel the travel map draws the player at (bounded as every world pixel is), its
 * location key, and whether it is indoors or in a dungeon. Null for a save that says none of it. @param {any} save
 */
export function locationOf(save) {
  if (!save || typeof save !== 'object') return null;
  const pixel = save.world?.pixel;
  const x = Number(pixel?.x);
  const y = Number(pixel?.y);
  const key = typeof save.locationKey === 'string' ? save.locationKey.slice(0, 64) : null;
  return {
    pixel: Number.isSafeInteger(x) && Number.isSafeInteger(y) && worldPixelOk(x, y) ? { x, y } : null,
    key,
    indoors: !!save.interior,
    dungeon: !!save.dungeon || (key ?? '').startsWith('dungeon:'),
  };
}

/** A list page's cursor, `<sort value>:<character id>`, read back, or null. @param {unknown} from */
function cursorOf(from) {
  const parts = typeof from === 'string' ? /^(\d{1,16}):(.+)$/.exec(from) : null;
  return parts && REALM_ID_RE.test(parts[2]) ? { at: Number(parts[1]), id: parts[2] } : null;
}

/** A search word as a LIKE prefix, its own wildcards escaped. @param {string} word */
const prefixOf = (word) => `${word.replace(/[\\%_]/g, (mark) => `\\${mark}`)}%`;

const CHARACTER_SQL = `SELECT c.*, p.handle, p.guest_name, p.played_at AS account_played_at, p.last_seen AS account_last_seen,
  p.registered_at AS account_registered_at, p.muted_until, p.banned_until, p.ban_reason, p.frozen_until
  FROM realm_characters c LEFT JOIN players p ON p.id = c.player WHERE c.id = ?1`;

/** The save a character's row names now, parsed, or null (none written, no storage, not a save). */
async function saveOf(/** @type {any} */ bucket, /** @type {any} */ character) {
  if (!bucket || !character?.obj) return null;
  const save = parse(await realmSaveTextOf(await bucket.get(character.obj)));
  return save && typeof save === 'object' && !Array.isArray(save) ? save : null;
}

/**
 * THE CHARACTERS TAB'S DOORS - an Admin's alone. Answers the route's body, or `{ error }` (staff.js STAFF_STATUS its status).
 * @param {any} ctx @param {any} env @param {string} path @param {any} body
 * @param {{ player: any, role: string }} who
 * @param {(act: string, target?: string|null, detail?: object|null, how?: object) => any} audit
 */
export async function staffCharacters(ctx, env, path, body, who, audit) {
  const { db, nowS, rand } = ctx;
  if (who.role !== 'admin') {
    await audit('refused', null, { path, need: 'admin' }, { outcome: 'denied' }).run();
    return { error: 'staff-admin' };
  }
  const bucket = env?.SAVES ?? ctx.bucket ?? null;
  const me = who.player;
  const playing = (/** @type {any} */ row) => !!row.lease && nowS - Number(row.lease_at ?? 0) < REALM_PLAYING_S;
  /** An act's audit row with its outcome - a refusal 'failed' with its word - and its answer handed back. */
  const said = async (/** @type {string} */ act, /** @type {string|null} */ target, /** @type {any} */ detail, /** @type {any} */ answer) => {
    await (answer?.error ? audit(act, target, { ...detail, error: answer.error }, { outcome: 'failed' }) : audit(act, target, detail)).run();
    return answer;
  };

  if (path === '/v1/staff/characters') {
    const inactive = body.inactive === true;
    const after = cursorOf(body.from);
    const word = typeof body.q === 'string' ? body.q.trim().slice(0, 32) : '';
    const seatedSince = nowS - REALM_PLAYING_S;
    // a search is every character it names, in play or not: an account's name lists all of that account's characters
    const searching = word.length > 0;
    const byLastSaved = inactive || searching;
    const sortColumn = byLastSaved ? 'c.updated_at' : 'c.lease_at';
    const where = searching ? ['?1 = ?1'] : [inactive ? 'NOT (c.lease IS NOT NULL AND c.lease_at > ?1)' : 'c.lease IS NOT NULL AND c.lease_at > ?1'];
    const args = [seatedSince, CHARACTERS_PAGE + 1];
    if (searching) {
      where.push(`(c.name LIKE ?${args.length + 1} ESCAPE '\\' OR p.handle_lc LIKE ?${args.length + 2} ESCAPE '\\')`);
      args.push(prefixOf(word), prefixOf(word.toLowerCase()));
    }
    if (after) {
      where.push(`(${sortColumn}, c.id) < (?${args.length + 1}, ?${args.length + 2})`);
      args.push(after.at, after.id);
    }
    const [found, , seated] = await db.batch([
      db
        .prepare(
          `SELECT c.id, c.name, c.player, c.summary, c.level_seen, c.lease, c.lease_at, c.seq, c.updated_at, c.created_at, c.dead_at, c.held,
          c.held_until, c.strikes, c.wealth, c.review, p.handle, p.guest_name FROM realm_characters c LEFT JOIN players p ON p.id = c.player
          WHERE ${where.join(' AND ')} ORDER BY ${sortColumn} DESC, c.id DESC LIMIT ?2`,
        )
        .bind(...args),
      audit('characters-read', null, { inactive }, { onceIn: READ_ROW_S }),
      // every character in play now, whatever the page lists, read off the seated index (realm_characters_seated)
      db.prepare('SELECT COUNT(*) AS n FROM realm_characters WHERE lease IS NOT NULL AND lease_at > ?1').bind(seatedSince),
    ]);
    const rows = found?.results ?? [];
    const shown = rows.slice(0, CHARACTERS_PAGE);
    const last = shown[shown.length - 1];
    return {
      characters: shown.map((character) => ({
        ...charView(character, nowS),
        account: { id: character.player, name: displayName(character) },
        seatedAt: character.lease_at ?? null,
        createdAt: character.created_at,
      })),
      inactive,
      searched: searching,
      inPlay: Number(seated?.results?.[0]?.n) || 0,
      next: rows.length > CHARACTERS_PAGE ? `${Number(byLastSaved ? last.updated_at : last.lease_at) || 0}:${last.id}` : null,
    };
  }

  if (path === '/v1/staff/marks/remove') {
    const account = await findAccount(db, { target: body.target, name: body.name });
    const asked = wholeIn(body.amount, MARKS_REMOVE_MAX);
    const note = noteOf(body.note);
    if ('error' in account) return said('marks-remove', null, { asked: String(body.target ?? body.name ?? '').slice(0, 64) }, account);
    const detail = { asked, note };
    if (!asked) return said('marks-remove', account.id, detail, { error: 'bad-amount' });
    if (!note) return said('marks-remove', account.id, detail, { error: 'staff-note' });
    // one line of exactly what the balance read holds of the ask, taken only while the balance still holds it: the
    // ledger's own trigger moves the balance. The audit row commits with the line, ok only when the line is written
    const removing = Math.min(asked, await balanceOf(db, account.id));
    if (removing <= 0) return said('marks-remove', account.id, detail, { error: 'marks-none' });
    const requestId = `staff:${mintId(rand)}`;
    const stillHeld = { sql: 'EXISTS (SELECT 1 FROM marks WHERE account = ? AND balance >= ?)', args: [account.id, removing] };
    await db.batch([
      audit('marks-remove', account.id, { ...detail, removed: removing }, { okIf: stillHeld }),
      db
        .prepare(
          `INSERT INTO marks_ledger (src_kind, src_id, dst_kind, dst_id, kind, amount, day, at, actor, who, rid)
          SELECT 'account', ?1, 'burn', NULL, ?2, ?3, ?4, ?5, ?6, ?7, ?8 FROM marks WHERE account = ?1 AND balance >= ?3`,
        )
        .bind(account.id, MARKS_STAFF_KIND, removing, utcDay(nowS), nowS, me.id, displayName(me), requestId),
    ]);
    const line = await db.prepare('SELECT amount FROM marks_ledger WHERE actor = ?1 AND rid = ?2').bind(me.id, requestId).first();
    if (!line) return { error: 'marks-moved' };
    return { ok: true, removed: Number(line.amount), balance: await balanceOf(db, account.id) };
  }

  // ═══ ONE CHARACTER'S DOORS, by its id ═══
  const character =
    typeof body.id === 'string' && REALM_ID_RE.test(body.id) ? await db.prepare(CHARACTER_SQL).bind(body.id).first() : null;
  if (!character) return typeof body.id === 'string' ? { error: 'no-realm-character' } : { error: 'body' };
  const named = { char: character.id, name: character.name };

  if (path === '/v1/staff/character') {
    // the renown and the read's audit row in one batch, beside the save, the strikes and the silver
    const [[renown], save, strikes, silver] = await Promise.all([
      db.batch([
        db.prepare('SELECT xp FROM renown_tracks WHERE player = ?1 AND char_id = ?2').bind(character.player, character.id),
        audit('character-read', character.player, named, { onceIn: READ_ROW_S }),
      ]),
      saveOf(bucket, character),
      strikesOf(db, character.player, nowS),
      balanceOf(db, character.player),
    ]);
    const view = save ? saveViewOf(save) : null;
    const summary = parse(character.summary);
    const renownXp = Number(renown?.results?.[0]?.xp ?? 0);
    const account = { ...character, played_at: character.account_played_at };
    return {
      character: {
        ...charView(character, nowS),
        claimedLevel: Number.isFinite(summary?.level) ? summary.level : (view?.level ?? null),
        trustedLevel: character.level_seen ?? null,
        createdAt: character.created_at,
        deadAt: character.dead_at ?? null,
        deadWhy: character.dead_why ?? null,
      },
      account: {
        id: character.player,
        name: displayName(character),
        handle: character.handle ?? null,
        lastOnline: character.account_played_at ?? character.account_last_seen ?? null,
        online: onlineNow(account, nowS),
        registeredAt: character.account_registered_at ?? null,
      },
      location: locationOf(save),
      gold: view ? { purse: view.purse, banks: view.banks } : null,
      renown: { xp: renownXp, level: renownForXp(renownXp) },
      silver: { balance: silver, of: 'account' },
      standing: {
        strikes,
        mutedUntil: isMuted(character, nowS) ? character.muted_until : 0,
        bannedUntil: isBanned(character, nowS) ? character.banned_until : 0,
        banForever: isBanned(character, nowS) && character.banned_until >= BAN_FOREVER,
        banReason: isBanned(character, nowS) ? (character.ban_reason ?? null) : null,
        frozenUntil: Number(character.frozen_until) > nowS ? character.frozen_until : 0,
      },
      saved: !!save,
    };
  }

  if (path === '/v1/staff/character/trends') {
    const days = wholeIn(body.days, TRENDS_DAYS_MAX) ?? TRENDS_DAYS;
    const since = Math.floor((nowS - days * DAY_S) / 3600) * 3600;
    const [hours, before, renown, silverIn, silverOut] = await db.batch([
      db.prepare('SELECT hour, level, tally FROM realm_wealth_hours WHERE char_id = ?1 AND hour >= ?2 ORDER BY hour').bind(character.id, since),
      // the gold the window opens on: the newest tally before it, carried in
      db
        .prepare('SELECT tally FROM realm_wealth_hours WHERE char_id = ?1 AND hour < ?2 AND tally IS NOT NULL ORDER BY hour DESC LIMIT 1')
        .bind(character.id, since),
      db
        .prepare("SELECT hour, SUM(amount) AS amount FROM progress_hours WHERE player = ?1 AND stream = 'renown' AND hour >= ?2 GROUP BY hour ORDER BY hour")
        .bind(character.player, since),
      db
        .prepare("SELECT day, SUM(amount) AS amount FROM marks_ledger WHERE dst_kind = 'account' AND dst_id = ?1 AND day >= ?2 GROUP BY day")
        .bind(character.player, utcDay(since)),
      db
        .prepare("SELECT day, SUM(amount) AS amount FROM marks_ledger WHERE src_kind = 'account' AND src_id = ?1 AND day >= ?2 GROUP BY day")
        .bind(character.player, utcDay(since)),
      audit('character-trends', character.player, { ...named, days }, { onceIn: READ_ROW_S }),
    ]);
    // a tally is written only when it changed, so each hour carries the last gold told
    let gold = parse(before?.results?.[0]?.tally)?.g ?? null;
    const goldPoints = [];
    const levelPoints = [];
    for (const row of hours?.results ?? []) {
      const told = parse(row.tally)?.g;
      if (Number.isFinite(told)) gold = told;
      if (Number.isFinite(gold)) goldPoints.push([row.hour, gold]);
      if (Number.isFinite(row.level)) levelPoints.push([row.hour, row.level]);
    }
    /** @type {Map<number, [number, number]>} */
    const silverByDay = new Map();
    for (const row of silverIn?.results ?? []) silverByDay.set(row.day, [Number(row.amount), 0]);
    for (const row of silverOut?.results ?? []) silverByDay.set(row.day, [silverByDay.get(row.day)?.[0] ?? 0, Number(row.amount)]);
    return {
      days,
      from: since,
      gold: { of: 'character', points: goldPoints },
      level: { of: 'character', points: levelPoints },
      renown: { of: 'account', points: (renown?.results ?? []).map((row) => [row.hour, Number(row.amount)]) },
      silver: {
        of: 'account',
        points: [...silverByDay].sort((first, second) => first[0] - second[0]).map(([day, [gained, spent]]) => [day * DAY_S, gained, spent]),
      },
    };
  }

  if (path === '/v1/staff/character/items') {
    const [save, law, copies, held] = await Promise.all([
      saveOf(bucket, character),
      lawOf(db, character),
      db.prepare('SELECT uid FROM item_dupes WHERE char_id = ?1').bind(character.id).all(),
      db
        .prepare(
          `SELECT id, item, key, note, by_name, at FROM staff_evidence WHERE char_id = ?1 AND kind = 'player' AND state = 'kept'
          AND json_extract(detail, '$.hold') = 1 ORDER BY at DESC`,
        )
        .bind(character.id)
        .all(),
    ]);
    await audit('character-items', character.player, named, { onceIn: READ_ROW_S }).run();
    const locked = new Set((copies?.results ?? []).map((/** @type {any} */ copy) => copy.uid));
    const rows = save ? flagged(saveViewOf(save).items, law, character.seq, locked) : [];
    return {
      character: { id: character.id, name: character.name, account: { id: character.player, name: displayName(character) } },
      seq: character.seq,
      saved: !!save,
      playing: playing(character),
      items: rows.map(namedPiece),
      held: (held?.results ?? []).map((row) => {
        const piece = parse(row.item);
        return { evidence: row.id, name: pieceNameOf(piece ?? {}), key: row.key ?? null, note: row.note, by: row.by_name ?? null, at: row.at };
      }),
    };
  }

  if (path === '/v1/staff/character/holds') return characterHolds(db, character, nowS, audit('trade-hold-read', character.player, named, { onceIn: READ_ROW_S }));

  if (path === '/v1/staff/character/gold') {
    const asked = wholeIn(body.amount, GOLD_REMOVE_MAX);
    const note = noteOf(body.note);
    const detail = { ...named, asked, note };
    if (!asked) return said('gold-remove', character.player, detail, { error: 'bad-amount' });
    if (!note) return said('gold-remove', character.player, detail, { error: 'staff-note' });
    if (character.dead_at != null) return said('gold-remove', character.player, detail, { error: 'dead' });
    if (body.seq !== character.seq) return said('gold-remove', character.player, detail, { error: 'seq' }); // the record moved since staff looked
    if (!bucket || !character.obj) return said('gold-remove', character.player, detail, { error: 'no-data' });
    let was = 0;
    let now = 0;
    const prep = await seizeRealmRecord(
      { ...ctx, bucket },
      character.player,
      character.id,
      (save) => {
        was = Number.isSafeInteger(save.goldPieces) ? save.goldPieces : 0;
        if (was <= 0) return 'no-gold';
        now = Math.max(0, was - asked);
        save.goldPieces = now;
        return null;
      },
      { escrow: false },
    );
    if ('error' in prep) return said('gold-remove', character.player, detail, { error: prep.error });
    const removed = was - now;
    try {
      await db.batch([
        ...prep.steps,
        staffFinding(db, character, nowS, { act: 'gold-remove', by: me.handle, note, removed, was, now, from: character.seq, to: prep.seq }),
        // the act's audit row commits with it, so no removal stands unwritten
        audit('gold-remove', character.player, { ...detail, removed, was, now }),
      ]);
    } catch {
      await dropIfUnnamed(db, bucket, character.player, character.id, prep.key);
      return said('gold-remove', character.player, detail, { error: 'seq' });
    }
    await dropObjects(bucket, [prep.prev]);
    // a player in play goes to the title screen, so the purse they hold is the record's at once (liveMove.js)
    const live = await tellServiceMove(ctx, env, character, prep.seq);
    return { ok: true, removed, purse: now, seq: prep.seq, playing: playing(character), live };
  }

  return { error: 'not-found' };
}
