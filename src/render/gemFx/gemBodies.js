// @ts-check
// The bodies that gem effects show and no scene holds: the ghost of an enemy, and the copy a player leaves behind.
// Each is a moving body's own Daggerfall pictures, turned as the scene's enemies are (characters/mobile/mobileUnit.js),
// drawn by the gem effects' own pass so that it can be clear and wear their colours.
import { ENEMY_BASICS } from '../../characters/enemy/enemyBasics.js';
import { MobileUnit } from '../../characters/mobile/mobileUnit.js';
import { MOBILE_TYPES } from '../../characters/mobile/mobileTypes.js';
import { mobileBillboardSize } from '../../world/rmbFlats.js';
import { withBody } from './gemSprites.js';

/** @typedef {{ mobileType: number, gender: string }} BodyKind which moving body it is */
/** @typedef {import('./gemPainter.js').GemPainter} GemPainter */
/** @typedef {import('./gemPainter.js').PictureLook} PictureLook */
/** @typedef {{ unit: MobileUnit, prefix: string }} ShownBody a body on the screen, and its pictures' names in the atlas */

/** A body's pictures, by its kind. One that has none, such as a body of another mod's, is Daggerfall's own ghost.
 *  @param {BodyKind} kind */
function bodyOf({ mobileType, gender }) {
  const known = ENEMY_BASICS[mobileType];
  const basics = known?.maleTexture ? known : ENEMY_BASICS[MOBILE_TYPES.Ghost];
  const kind = basics === known ? mobileType : MOBILE_TYPES.Ghost;
  return { kind, basics, archive: (gender === 'female' && basics.femaleTexture) || basics.maleTexture };
}

/** The most kinds of body whose pictures are kept, beside the effects' own. */
const KINDS_KEPT = 3;

export class GemBodies {
  /** @param {(archive: number) => Promise<any>} getTexture @param {() => import('./gemSprites.js').GemAtlas | null} plain
   *   the effects' own atlas, once it is made */
  constructor(getTexture, plain) {
    this.getTexture = getTexture;
    this.plain = plain;
    /** @type {Map<number, any>} the files in use, by archive, the newest last */
    this.files = new Map();
    /** @type {Set<number>} */
    this.asked = new Set();
    /** @type {import('./gemSprites.js').GemAtlas | null} */
    this.atlas = null;
  }

  /** The atlas to draw from: the effects' own pictures, with those of the bodies in use. */
  current() {
    this.atlas ??= [...this.files].reduce(
      (atlas, [archive, file]) =>
        atlas && withBody(atlas, `${archive}`, file, recordsOf(file), (record) => mobileBillboardSize(file, record).h),
      this.plain(),
    );
    return this.atlas;
  }

  /** Loads a body's pictures. @param {number} archive */
  #load(archive) {
    if (this.asked.has(archive)) return;
    this.asked.add(archive);
    this.getTexture(archive).then(
      (file) => {
        this.files.set(archive, file);
        for (const [oldest] of this.files) if (this.files.size > KINDS_KEPT) this.#forget(oldest);
        this.atlas = null;
      },
      () => this.asked.delete(archive),
    );
  }

  /** @param {number} archive */
  #forget(archive) {
    this.files.delete(archive);
    this.asked.delete(archive);
  }

  /** A body of a kind, or null while its pictures load. @param {BodyKind} shown @returns {ShownBody | null} */
  make(shown) {
    const { kind, basics, archive } = bodyOf(shown);
    const file = this.files.get(archive);
    if (!file) {
      this.#load(archive);
      return null;
    }
    const count = (/** @type {number} */ record) => file.getFrameCount(record);
    return { unit: new MobileUnit(kind, basics, count, Math.random, shown.gender), prefix: `${archive}` };
  }
}

/** The records of a body that it is drawn from: all it has. @param {any} file */
const recordsOf = (file) => Array.from({ length: file.recordCount }, (_, record) => record);

/**
 * Moves a body on and draws it.
 * @param {GemPainter} brush @param {ShownBody} body
 * @param {{ feet: import('./gemPainter.js').Place, yaw: number, dt: number, moving?: boolean, striking?: boolean,
 *   lift?: number }} pose `striking` turns true for each blow
 * @param {PictureLook} look
 */
export function drawBody(brush, { unit, prefix }, { feet, yaw, dt, moving = false, striking = false, lift = 0 }, look) {
  const { record, frame, flip } = unit.update(dt, { moving, striking }, yaw, feet, brush.eye);
  brush.stand(feet);
  brush.put(`${prefix}/${record}`, frame, 0, lift, 0, { near: 0, foot: true, flip, ...look });
}
