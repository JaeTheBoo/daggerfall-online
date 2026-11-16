// @ts-check
// A transformed player drawn as the forge's own beast (tools/sprite-forge/beasts/werewolf.py, wereboar.py) wherever the
// studio wears it: Eye of the Beholder's beast tables answered from the archive Daggerfall draws the foe from and the
// forge's own moves beside it. Standing is its breath; moving, its lope, or running its gallop on all fours; a claw
// swing, its swipe. Its death stays the mod's. A leaf the sprite picker asks before the mod's own sheets.
import { BEAST_MOVES, FORGE_MOVES_ARCHIVE } from '../../systems/studioArt/forgeMoves.js';
import { hasTextureReplacement } from '../../systems/textureReplacement.js';

/** The archive each curse's beast is drawn from (DFU EnemyBasics: the werewolf's TEXTURE.264, the wereboar's 269). */
export const WERE_ARCHIVE = Object.freeze({ 1: 264, 2: 269 });
/** The forge draws a beast at forty pixels a metre (a record of header scale 0); the mod's beast sheets at 0.029 m a
 *  pixel (eotbSprite.js SIZE_RIDING_OR_TRANSFORMED). Its pixels a sheet's pixel. */
export const WERE_ART_SCALE = 0.029 / 0.025;
/** The gallop's pace, frames a second: the foe's run's (characters/enemy/foeOwnMoves.js OWN_MOVES.run). */
export const WERE_RUN_FPS = 8;
const RUN_FRAMES = 6;
const PREFIX = 'forge-were:';

/** Whether `archive` is a beast's the forge draws, or its own moves'. @param {number} archive */
const isWereArchive = (archive) => Object.values(WERE_ARCHIVE).some((a) => archive === a || archive === FORGE_MOVES_ARCHIVE + a);

/** A sprite's pixels per sheet pixel: the forge's beasts', else 1. @param {number} archive */
export const wereArtScale = (archive) => (isWereArchive(archive) ? WERE_ART_SCALE : 1);

/** Whether `key` names a forge beast's picture: it is its own address (`url`), as a worn-armour key is.
 *  @param {string} key */
export const isWereSpriteKey = (key) => typeof key === 'string' && key.startsWith(PREFIX);

/** The served picture a forge beast's key names. @param {string} key @param {(path: string) => string} url */
export const wereSpriteUrl = (key, url) => url(key.slice(PREFIX.length));

/**
 * The forge's picture for a beast table, or null where the studio wears none (its first frame says) or the table is
 * the death. `view` 0 the front to 4 the back; `frame` the table's own; `look.lycanthropyType` the curse,
 * `look.lycanRun` whether the beast runs.
 * @param {string} table @param {number} view @param {number} frame @param {boolean} mirror @param {any} look
 * @param {number} [now] ms, the gallop's clock @param {(archive: number, record: number) => boolean} [worn]
 */
export function wereSprite(table, view, frame, mirror, look, now = globalThis.performance?.now?.() ?? Date.now(),
  worn = (archive, record) => hasTextureReplacement(archive, record, 0)) {
  const base = WERE_ARCHIVE[/** @type {1|2} */ (look?.lycanthropyType)];
  if (!base || table === 'DeathLycan' || !worn(base, 0)) return null;
  const own = FORGE_MOVES_ARCHIVE + base;
  /** @type {number} */
  let archive = base;
  let record = 0, drawn = frame;
  if (table === 'AttackMeleeLycan') record = 5 + view;
  else if (table === 'IdleLycan' || table === 'IdleMeleeLycan') [archive, record, drawn] = [own, BEAST_MOVES.breathe + view, 0];
  else if (look.lycanRun && worn(own, BEAST_MOVES.run)) {
    [archive, record, drawn] = [own, BEAST_MOVES.run + view, Math.floor((now / 1000) * WERE_RUN_FPS) % RUN_FRAMES];
  } else record = view;
  if (archive === own && !worn(own, record)) [archive, record, drawn] = [base, view, 0];
  const path = `forge/${archive}/${archive}_${record}-${drawn}.png`;
  return { archive, record, frame: drawn, mirror, key: `${PREFIX}${path}`, rec: `${record}-${drawn}${mirror ? 'm' : ''}`, view };
}
