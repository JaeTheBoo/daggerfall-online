// @ts-check
// Whether the studio wears the forge's monster pictures. Off, every monster keeps Daggerfall's own sprite, drawn from
// its TEXTURE archive as DFU draws it (EnemyBasics `MaleTexture`, `FemaleTexture`), until a modeler's art replaces the
// forge's. A monster is a foe below the class foes' ids (MobileTypes); the class foes, the people the forge's bodies
// are, wear its looks either way, and so does a peer drawn as one.
// A local build (`npm run dev`) turns it on with `?forgemonsters` in the address, to review the forge's monsters.
import { ENEMY_BASICS, isClassEnemyId } from '../../characters/enemy/enemyBasics.js';
import { LOCAL_BUILD } from '../../localBuild.js';

/** Every archive a monster is drawn from, either body (DFU EnemyBasics). @type {ReadonlySet<number>} */
export const MONSTER_ARCHIVES = new Set(Object.entries(ENEMY_BASICS)
  .filter(([id]) => !isClassEnemyId(Number(id)))
  .flatMap(([, b]) => [b.maleTexture, b.femaleTexture]).filter((n) => Number.isInteger(n) && n > 0));

/** Whether a monster is drawn from archive `archive`. @param {number} archive */
export const isMonsterArchive = (archive) => MONSTER_ARCHIVES.has(archive);

let _worn = LOCAL_BUILD && new URLSearchParams(globalThis.location?.search ?? '').has('forgemonsters');

/** Whether the forge's monster pictures are worn. */
export const forgeMonstersWorn = () => _worn;

/** Wear the forge's monster pictures, or not: a test's seam. Read at the studio's install, so set it before.
 *  @param {boolean} on */
export function setForgeMonstersWorn(on) { _worn = !!on; }
