// @ts-check
// A SPRITE ON EYE OF THE BEHOLDER'S TABLES IN THE FORGE'S DRESS: the player's own body, or another player on foot,
// whose kit has a dressed look (systems/studioArt/forgePeople.js). Each table reads the look's class records as a class
// skin reads Daggerfall's sheet (classSkins.js). A cast plays the look's spell records where it has them, else its
// swing, as DaggerfallMobileUnit.GetStateAnims plays a class with no spell animation. The pictures are the texture
// door's, each with its weapon's pixels for the glow.
import LOOKS from '../../systems/studioArt/forgeLooks.json' with { type: 'json' };
import { CLASS_TABLE_BASE, classRecord, classFrame } from '../classSkins.js';
import { preloadTextureRecord } from '../../systems/textureReplacement.js';
import { heldKept } from '../../systems/studioArt/forgeHeld.js';
import { dressedLookOf } from '../../systems/studioArt/forgeDressed.js';
import { personMove, RIDE_MOVES } from '../../systems/studioArt/forgePersonLook.js';
import { GUN_MOVES } from '../../systems/studioArt/forgeGuns.js';
import { FORGE_DEATH_FPS, dressedLookArchive } from '../../systems/studioArt/forgeMoves.js';
import { isBodyMove, bodyMoveHeld } from '../../systems/studioArt/forgeBodyMoves.js';

/** A dressed picture's key starts so: `FD:<archive>:<record>:<frame>`. */
const PREFIX = 'FD:';
/** Whether a sprite key is a dressed picture's. @param {any} key */
export const isDressedSpriteKey = (key) => typeof key === 'string' && key.startsWith(PREFIX);
/** A dressed picture's look, whose pictures go together: `FD:<archive>`, its class records' archive for its own moves'
 *  pictures too (the archive beside it), so a peer's art store keeps or lets go the whole look. @param {string} key */
export const dressedSpriteLook = (key) => {
  const archive = Number(key.split(':')[1]);
  return `${PREFIX}${dressedLookArchive(archive) ?? archive}`;
};
/** The dressed archive a sprite key draws from, or null for any other key. @param {any} key */
export const dressedSpriteArchive = (key) => (isDressedSpriteKey(key) ? Number(key.split(':')[1]) : null);

/** Each class look's records as a class skin's: their frames, and no bow past the five groups. */
const SKINS = new Map(Object.entries(LOOKS.looks).map(([base, look]) => [Number(base), { bow: false, frames: look.records.map((rec) => rec.frames), anims: look.records.map((rec) => rec.anim) }]));

/** The record a table reads at view `view` of a look on class archive `base`; null for none. @param {string} table @param {number} view @param {number} base */
export function dressedRecord(table, view, base) {
  const skin = SKINS.get(base);
  if (!skin) return null;
  const group = CLASS_TABLE_BASE[/** @type {keyof typeof CLASS_TABLE_BASE} */ (table)];
  const own = table === 'AttackSpell' ? 'spell' : table === 'AttackRanged' ? 'bow' : null;
  if (own && skin.anims[group] !== own) return CLASS_TABLE_BASE.AttackMelee + view;   // none of its own: the swing
  const record = classRecord(skin, table, view);
  return record != null && record < skin.frames.length ? record : null;
}

/** What the dress shows of the body, as personRecord and dressedSprite read it.
 *  @typedef {{ sheathed?: boolean, dead?: boolean, deadFor?: number | null, reload?: number | null, move?: string | null,
 *    moveAt?: number | null }} DressState */
/** The tables a person's weapon worn plays: the idle and the walk while it is put away (a low ready stance plays them
 *  drawn too, so the state decides), a spell readied, and the cast. */
const WORN_TABLES = Object.freeze({ Idle: 'idle', Move: 'walk' });
const HANDS_FREE = Object.freeze({ IdleSpell: 'idle', MoveSpell: 'walk', AttackSpell: 'spell' });
/** The tables a gun's reload stands in for while it runs: the gun held ready, walked or idle. */
const RELOAD_TABLES = new Set(['IdleMelee', 'MoveMelee', 'IdleRanged', 'MoveRanged']);
/** The idle and the walk, each stance of them chooseTable answers: what the crouch and the jump stand in for. An
 *  attack, a cast, a reload or a hurt keeps its own picture. */
const IDLE_MOVE = new Set(['Idle', 'Move', 'IdleMelee', 'MoveMelee', 'IdleRanged', 'MoveRanged', 'IdleSpell', 'MoveSpell']);

/**
 * A person's own move a table plays (forgePersonLook.js) from `view`: `{ record, frames, at, anim }` in the look's own
 * archive, `at` a share of it (null: the table's frame, spread). `state`: the death (`dead`, `deadFor`; alive the Death
 * table is a flinch), a reload's share, the body's `move` at `moveAt` (eotbMoves.js). The death first, the saddle, then
 * the climb over any table (the hands are on the wall), then the run, the crouch and the jump over the idle and the
 * walk, held or worn as the weapon is. A move the look does not draw leaves the table to the rest. Null where the
 * class records play it. @param {any} look @param {string} table @param {number} view @param {DressState} state
 */
export function personRecord(look, table, view, state = {}) {
  if (!look?.person) return null;
  const at = (/** @type {string} */ anim, worn = false, share = /** @type {number | null} */ (null)) => {
    const record = personMove(look, anim, view, worn);
    return record < 0 ? null : { record, frames: look.own[record].frames, at: share, anim };
  };
  if (table === 'Death' && state.dead) {   // the forge's death at its own pace, however short the table's clip, to the body lying still
    const death = at('death', !!state.sheathed) ?? at('death');
    return death && { ...death, at: Math.min(1, ((state.deadFor ?? Infinity) * FORGE_DEATH_FPS) / death.frames) };
  }
  const ride = RIDE_MOVES[/** @type {keyof typeof RIDE_MOVES} */ (table)];
  if (ride) return at(ride, true);
  const move = isBodyMove(state.move) ? /** @type {string} */ (state.move) : null;
  const climb = move && !bodyMoveHeld(move) ? at(move, true, state.moveAt ?? null) : null;
  if (climb) return climb;
  if (table === 'Death') {
    if (look.shield && !state.sheathed) return at('block');   // struck with a shield up: it blocks
    return state.sheathed ? at('hurt', true) : null;   // drawn, the class hurt
  }
  const reload = look.gun && GUN_MOVES[/** @type {'rifle'} */ (look.gun)]?.reload;
  if (reload && state.reload != null && RELOAD_TABLES.has(table)) return at(reload, false, state.reload);
  const free = HANDS_FREE[/** @type {keyof typeof HANDS_FREE} */ (table)];
  const body = move && bodyMoveHeld(move) && IDLE_MOVE.has(table) ? at(move, !!state.sheathed || !!free, state.moveAt ?? null) : null;
  if (body) return body;
  if (free) return at(free, true);
  const worn = state.sheathed ? WORN_TABLES[/** @type {keyof typeof WORN_TABLES} */ (table)] : null;
  return worn ? at(worn, true) : null;
}

/**
 * The sprite a table wants of a dressed look (`archive` on class archive `base`): eotbSprite.js spriteFor's answer, its
 * frame spread over the record's as a class skin's is. A person's own moves (`personRecord`) are drawn from the look's
 * own archive beside it, a body move's answer naming it (`move`) for where it stands (eotbMoves.js bodyMoveLift).
 * Null where the look has no record for the table.
 * @param {string} table @param {number} view the wheel's offset, 0..4 @param {number} frame @param {number} tableFrames
 * @param {number} archive @param {number} base @param {boolean} mirror @param {DressState} [state]
 */
export function dressedSprite(table, view, frame, tableFrames, archive, base, mirror, state = {}) {
  const own = personRecord(dressedLookOf(archive), table, view, state);
  if (own) {
    const spans = Math.max(1, tableFrames | 0), n = Math.max(1, own.frames);
    const shown = own.at != null ? Math.min(n - 1, Math.floor(Math.max(0, own.at) * n)) : Math.floor((Math.min(Math.max(frame | 0, 0), spans - 1) * n) / spans);
    return { archive: archive + 1, record: own.record, frame: shown, mirror, key: `${PREFIX}${archive + 1}:${own.record}:${shown}`, rec: `${own.record}-${shown}${mirror ? 'm' : ''}`, view,
      ...(isBodyMove(own.anim) ? { move: own.anim } : {}) };
  }
  if (dressedLookOf(archive)?.mounted) return null;   // a rider's look plays the mounted tables alone
  const record = dressedRecord(table, view, base);
  if (record == null) return null;
  const at = classFrame(/** @type {any} */ (SKINS.get(base)), record, frame, tableFrames);
  return { archive, record, frame: at, mirror, key: `${PREFIX}${archive}:${record}:${at}`, rec: `${record}-${at}${mirror ? 'm' : ''}`, view };
}

/**
 * A dressed picture, composed by the texture door (preloadTextureRecord) and turned for a world billboard: rows bottom
 * first as a Uint32 a pixel, with its weapon's pixels (`held`, top row first) where the forge kept them.
 * @param {string} key @param {typeof preloadTextureRecord} [read]
 */
export async function decodeDressedSprite(key, read = preloadTextureRecord) {
  const [archive, record, frame] = key.slice(PREFIX.length).split(':').map(Number);
  const pic = await read(archive, record, frame);
  if (!pic) throw new Error(`${key}: not composed`);
  const bytes = pic.colors;
  const colors = bytes.byteOffset % 4 === 0 ? new Uint32Array(bytes.buffer, bytes.byteOffset, bytes.byteLength / 4) : new Uint32Array(bytes.slice().buffer);
  const kept = heldKept(archive, record, frame);
  return { width: pic.width, height: pic.height, colors, ...(kept && kept.width === pic.width && kept.height === pic.height ? { held: kept.held } : {}) };
}
