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
import { swingFrame } from '../../systems/studioArt/forgeAttacks.js';

/** A dressed picture's key starts so: `FD:<archive>:<record>:<frame>`. */
const PREFIX = 'FD:';
/** Whether a sprite key is a dressed picture's. @param {any} key */
export const isDressedSpriteKey = (key) => typeof key === 'string' && key.startsWith(PREFIX);
/** A dressed picture's look, whose pictures go together: `FD:<archive>`. @param {string} key */
export const dressedSpriteLook = (key) => key.split(':').slice(0, 2).join(':');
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

/**
 * The sprite a table wants of a dressed look (`archive` on class archive `base`): eotbSprite.js spriteFor's answer, its
 * frame spread over the record's as a class skin's is. A melee blow (`blow`, the swing count every machine shares)
 * draws the swing it plays among those the look's record holds (forgeAttacks.js). Null where the look has no record
 * for the table.
 * @param {string} table @param {number} view the wheel's offset, 0..4 @param {number} frame @param {number} tableFrames
 * @param {number} archive @param {number} base @param {boolean} mirror @param {number | null} [blow]
 */
export function dressedSprite(table, view, frame, tableFrames, archive, base, mirror, blow = null) {
  const record = dressedRecord(table, view, base);
  if (record == null) return null;
  const skin = /** @type {any} */ (SKINS.get(base));
  const own = classFrame(skin, record, frame, tableFrames);
  const at = table === 'AttackMelee' && blow != null ? swingFrame(archive, record, own, skin.frames[record], blow) : own;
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
