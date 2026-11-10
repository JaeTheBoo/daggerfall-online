// @ts-check
// The name the texture door is asked a worn piece's doll record by. Leather, chain and silver armour all carry Silver's
// dye, so Daggerfall asks one name for all three. The forge draws each set apart (tools/sprite-forge/dollarmour.py),
// so a leather or chain piece's picture carries its set's name (`251_27-0_Leather.png`), and a piece of that set asks
// by it where the studio holds one. Anywhere else the ask is the dye's, as Daggerfall's: a mod's picture still answers.
import { isChain, isLeather } from '../armorMaterials.js';

/** The armour sets a doll picture may be named for in place of a dye. */
export const DOLL_SETS = Object.freeze(['Leather', 'Chain']);
/** The dyes a clothing item is asked by (characters/dyes.js), past Unchanged's bare name. The forge draws a clothing
 *  record once, grey (tools/sprite-forge/dollclothes.py), and that one picture answers every dye, dyed as it decodes. */
export const CLOTH_DYE_NAMES = Object.freeze(['Blue', 'Grey', 'Red', 'DarkBrown', 'Purple', 'LightBrown', 'White',
  'Aquamarine', 'Yellow', 'Green']);
/** A clothing archive of the doll's: a woman's four bodies (235-238), then a man's (239-242). @param {number} archive */
export const isClothingArchive = (archive) => archive >= 235 && archive <= 242;
/** The forge's doll pictures' folder under the studio. */
export const FORGE_DOLL_FOLDER = 'forge/doll/';
/** Whether a studio path is one of the forge's doll pictures. @param {string} path */
export const isForgeDollPath = (path) => String(path ?? '').startsWith(FORGE_DOLL_FOLDER);

/** `archive_record_set` for each set-named picture the studio holds. */
let _held = new Set();

/** The set-named pictures the studio registered. @param {Array<{ archive: number, record: number, dye: string }>} entries */
export function holdDollSets(entries) {
  _held = new Set(entries.filter((e) => DOLL_SETS.includes(e.dye)).map((e) => `${e.archive}_${e.record}_${e.dye}`));
}

/** An armour piece's set, where its picture may be named for it: `Leather`, `Chain`, or null. @param {any} item */
export function dollSetOf(item) {
  if (item?.group !== 'Armor') return null;
  const material = item.material ?? 0;
  return isLeather(material) ? 'Leather' : isChain(material) ? 'Chain' : null;
}

/**
 * The studio's pictures as the door registers them: a forge clothing picture (and its mask) under its bare name and
 * again under every clothing dye, since the item asks its record by its dye.
 * @template {{ path: string, archive: number, dye: string | null }} E @param {E[]} entries @returns {E[]}
 */
export function dollDyeEntries(entries) {
  return entries.flatMap((e) => (isForgeDollPath(e.path) && isClothingArchive(e.archive) && e.dye == null
    ? [e, ...CLOTH_DYE_NAMES.map((dye) => ({ ...e, dye }))] : [e]));
}

/**
 * What the door is asked `item`'s record by: its set's name where the studio holds that picture, else `dye`.
 * @param {any} item @param {number} archive @param {number} record @param {any} dye
 */
export function dollAsk(item, archive, record, dye) {
  const set = dollSetOf(item);
  return set && _held.has(`${archive}_${record}_${set}`) ? set : dye;
}
