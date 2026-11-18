// @ts-check
// A SPRITE ON EYE OF THE BEHOLDER'S TABLES IN THE FORGE'S DRESS: the player's own body, or another player on foot,
// whose kit has a dressed look (systems/studioArt/forgePeople.js). Each table reads the look's class records as a class
// skin reads Daggerfall's sheet (classSkins.js). A cast plays the look's spell records where it has them, else its
// swing, as DaggerfallMobileUnit.GetStateAnims plays a class with no spell animation. The pictures are the texture
// door's, each with its weapon's pixels for the glow. A person's cast lays its element's colours on the spark in its
// hand, the first-person hands' own (combat/castLight.js): each element's frames are pictures of their own.
import LOOKS from '../../systems/studioArt/forgeLooks.json' with { type: 'json' };
import { CLASS_TABLE_BASE, classRecord, classFrame } from '../classSkins.js';
import { preloadTextureRecord } from '../../systems/textureReplacement.js';
import { heldMade } from '../../systems/studioArt/forgeHeld.js';
import { dressedLookOf } from '../../systems/studioArt/forgeDressed.js';
import { personMove, RIDE_MOVES, DRIVE_MOVES } from '../../systems/studioArt/forgePersonLook.js';
import { GUN_MOVES } from '../../systems/studioArt/forgeGuns.js';
import { FORGE_DEATH_FPS, blowDrawn, blowMove, dressedLookArchive } from '../../systems/studioArt/forgeMoves.js';
import { blowShare } from './eotbStrike.js';
import { isBodyMove, bodyMoveHeld } from '../../systems/studioArt/forgeBodyMoves.js';
import { mirrorTwinOf } from '../../systems/studioArt/forgeMirror.js';
import { onTheMove } from '../../systems/studioArt/forgeOnTheMove.js';
import { CAST_MOVE } from '../../systems/studioArt/forgeLayers.js';
import { castLightRamp, castLightRgb } from '../../combat/castLight.js';
import { dfLook } from '../../world/dfLook.js';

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

/** What the dress shows of the body, as personRecord and dressedSprite read it; `cast` the element of the cast its
 *  hands throw (fpsSpellCasting.js ELEMENT_TYPES); `benchAt` the bench's share; `swing` how far a blow's swing has run,
 *  in the weapon's frames, `stroke` its stroke (eotbStrike.js), `moving` whether the body walks (forgeOnTheMove.js).
 *  @typedef {{ sheathed?: boolean, dead?: boolean, deadFor?: number | null, reload?: number | null, move?: string | null,
 *    moveAt?: number | null, cast?: number | null, benchAt?: number | null, swing?: number | null,
 *    stroke?: string | null, moving?: boolean }} DressState */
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
 * A person's own move a table plays (forgePersonLook.js) from `view`: `{ record, frames, at, anim }` in its own archive,
 * `at` a share of it (null: the table's frame, spread). `state` (DressState): the death (alive, the Death table is a
 * flinch), a reload's share, the body's `move`, the bench's, a blow's `swing` and `stroke`, and `moving`. In order: the
 * death, the saddle and the bench, the climb, a blow on its own clock, a reload, a shot, then the run, the crouch and
 * the jump over the idle and the walk. Moving, an action plays its own on the move where drawn. A move not drawn leaves
 * the table to the rest; null where the class records play it.
 * @param {any} look @param {string} table @param {number} view @param {DressState} state */
export function personRecord(look, table, view, state = {}) {
  if (!look?.person) return null;
  const at = (/** @type {string} */ anim, worn = false, share = /** @type {number | null} */ (null)) => {
    const record = personMove(look, anim, view, worn);
    return record < 0 ? null : { record, frames: look.own[record].frames, at: share, anim };
  };
  /** An action's own on the move, while the body walks and the look draws it. */
  const walking = (/** @type {string} */ act, worn = false, share = /** @type {number | null} */ (null)) => (state.moving ? at(onTheMove(act), worn, share) : null);
  if (table === 'Death' && state.dead) {   // the forge's death at its own pace, however short the table's clip, to the body lying still
    const death = at('death', !!state.sheathed) ?? at('death');
    return death && { ...death, at: Math.min(1, ((state.deadFor ?? Infinity) * FORGE_DEATH_FPS) / death.frames) };
  }
  const ride = RIDE_MOVES[/** @type {keyof typeof RIDE_MOVES} */ (table)];
  if (ride) return at(ride, true);
  const drive = DRIVE_MOVES[/** @type {keyof typeof DRIVE_MOVES} */ (table)];
  if (drive) return at(drive, true, state.benchAt ?? null);
  const move = isBodyMove(state.move) ? /** @type {string} */ (state.move) : null;
  const climb = move && !bodyMoveHeld(move) ? at(move, true, state.moveAt ?? null) : null;
  if (climb) return climb;
  if (table === 'Death') {
    if (look.shield && !state.sheathed) return at('block');   // struck with a shield up: it blocks
    return state.sheathed ? at('hurt', true) : null;   // drawn, the class hurt
  }
  const blow = table === 'AttackMelee' && state.swing != null && blowDrawn(look, state.stroke) ? blowMove(/** @type {string} */ (state.stroke), look.hold) : null;
  const struck = blow ? walking(blow, false, blowShare(/** @type {number} */ (state.swing))) ?? at(blow, false, blowShare(/** @type {number} */ (state.swing))) : null;   // its own frames, where drawn
  if (struck) return struck;
  const reload = look.gun && GUN_MOVES[/** @type {'rifle'} */ (look.gun)]?.reload;
  if (reload && state.reload != null && RELOAD_TABLES.has(table)) return walking(reload, false, state.reload) ?? at(reload, false, state.reload);
  // a shot on the move, a gun's (its swing) or a bow's: standing, the class record plays it
  const shot = table === 'AttackMelee' && look.gun ? GUN_MOVES[/** @type {'rifle'} */ (look.gun)]?.attack : table === 'AttackRanged' && look.bow ? 'bow' : null;
  const fired = shot ? walking(shot) : null;
  if (fired) return fired;
  const free = HANDS_FREE[/** @type {keyof typeof HANDS_FREE} */ (table)];
  const body = move && bodyMoveHeld(move) && IDLE_MOVE.has(table) ? at(move, !!state.sheathed || !!free, state.moveAt ?? null) : null;
  if (body) return body;
  if (free) return (table === 'AttackSpell' ? walking(CAST_MOVE, true) : null) ?? at(free, true);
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
  const look = dressedLookOf(archive);
  const own = personRecord(look, table, view, state);
  if (own) {
    const spans = Math.max(1, tableFrames | 0), n = Math.max(1, own.frames);
    const shown = own.at != null ? Math.min(n - 1, Math.floor(Math.max(0, own.at) * n)) : Math.floor((Math.min(Math.max(frame | 0, 0), spans - 1) * n) / spans);
    const element = own.anim === 'spell' && castLightRamp(state.cast) ? state.cast : null;   // the cast's, in its hands
    const record = mirror ? mirrorTwinOf(look, own.record) : own.record;   // a mirrored view: its twin, where it has one
    return { archive: archive + 1, record, frame: shown, mirror,
      key: `${PREFIX}${archive + 1}:${record}:${shown}${element == null ? '' : `:${element}`}`,
      rec: `${record}-${shown}${mirror ? 'm' : ''}${element == null ? '' : `!${element}`}`, view, ...(isBodyMove(own.anim) ? { move: own.anim } : {}) };
  }
  if (look?.mounted || look?.seated) return null;   // a rider's look plays the mounted tables alone, a driver's the bench's
  const record = dressedRecord(table, view, base);
  if (record == null) return null;
  const at = classFrame(/** @type {any} */ (SKINS.get(base)), record, frame, tableFrames);
  return { archive, record, frame: at, mirror, key: `${PREFIX}${archive}:${record}:${at}`, rec: `${record}-${at}${mirror ? 'm' : ''}`, view };
}

/**
 * A dressed picture, composed by the texture door (preloadTextureRecord) and turned for a world billboard: rows bottom
 * first as a Uint32 a pixel, with its weapon's pixels (`held`, top row first) where the forge kept them. A key that
 * names a cast's element (dressedSprite) has its spark in that element's colours (`dyeCastLight`).
 * @param {string} key @param {typeof preloadTextureRecord} [read]
 */
export async function decodeDressedSprite(key, read = preloadTextureRecord) {
  const [archive, record, frame, element] = key.slice(PREFIX.length).split(':').map(Number);
  const pic = await read(archive, record, frame);
  if (!pic) throw new Error(`${key}: not composed`);
  const kept = await heldMade(archive, record, frame);   // a frame whose masks were let go is composed again for them
  const fits = kept && kept.width === pic.width && kept.height === pic.height;
  const bytes = fits && kept.light ? dyeCastLight(pic, kept.light, element) : pic.colors;
  const colors = bytes.byteOffset % 4 === 0 ? new Uint32Array(bytes.buffer, bytes.byteOffset, bytes.byteLength / 4) : new Uint32Array(bytes.slice().buffer);
  return { width: pic.width, height: pic.height, colors, ...(fits ? { held: kept.held } : {}) };
}

/**
 * A picture's spark in an element's light, in a new copy of its bytes (rows bottom first; the texture door's own are
 * left as they are); the bytes themselves for no element. As the hands' light is drawn, the spark's brightness is laid
 * on the element's share for share: each pixel takes the colour at the share of the spark's pixels dimmer than it.
 * Snapped to the palette, as the rest of the frame is.
 * @param {{ width: number, height: number, colors: Uint8Array }} pic @param {Uint8Array} light 1 the spark, top row
 * first @param {number} element
 */
export function dyeCastLight(pic, light, element) {
  const { width, height, colors } = pic;
  const sparks = [];   // each spark pixel's first byte, in the world's rows
  if (castLightRamp(element)) for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) if (light[y * width + x]) sparks.push(((height - 1 - y) * width + x) * 4);
  if (!sparks.length) return colors;
  const brightness = (/** @type {number} */ byte) => Math.max(colors[byte], colors[byte + 1], colors[byte + 2]);
  const count = new Float64Array(256);
  for (const byte of sparks) count[brightness(byte)]++;
  const share = new Float64Array(256);   // each brightness: the share of the spark below it, and half the share at it
  let below = 0;
  for (let level = 0; level < 256; level++) {
    share[level] = (below + count[level] / 2) / sparks.length;
    below += count[level];
  }
  const dyed = new Uint8Array(sparks.length * 4);
  sparks.forEach((byte, i) => {
    dyed.set(/** @type {number[]} */ (castLightRgb(element, share[brightness(byte)])), i * 4);
    dyed[i * 4 + 3] = 255;
  });
  const snapped = dfLook({ width: sparks.length, height: 1, data: dyed }, 0, 0).data;
  const out = colors.slice();
  sparks.forEach((byte, i) => out.set(snapped.subarray(i * 4, i * 4 + 3), byte));
  return out;
}
