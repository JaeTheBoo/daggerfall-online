// @ts-check
// THE TEST GROUND'S FIGURES: forged foes and dressed people stood round the player, each looping one move from a facing
// that can turn, so every view of every picture can be looked at in the world's own light. A figure is drawn from the
// same archives a foe or a player is drawn from - its class records, and the forge's own moves beside them - by the
// same billboard path, and nothing else: no mind, no blows. A foe that fights is the location host's own (the panel's
// Fight button). The move list and the frame law are pure, so node checks them.
import LOOKS from '../../systems/studioArt/forgeLooks.json' with { type: 'json' };
import { FORGE_MOVES, FORGE_DEATH_FPS, forgeMovesArchive, forgeView } from '../../systems/studioArt/forgeMoves.js';
import { dressedLookOf, holdDressed } from '../../systems/studioArt/forgeDressed.js';
import { personArchive } from '../../systems/studioArt/forgePeople.js';
import { OWN_MOVES } from '../../characters/enemy/foeOwnMoves.js';
import { ENEMY_BASICS } from '../../characters/enemy/enemyBasics.js';
import { mobileOrientation } from '../../characters/mobile/mobileUnit.js';
import { mobileBillboardSize } from '../../world/rmbFlats.js';
import { GUN_RUNS, CROSSBOW_RUN } from '../../systems/studioArt/forgeGuns.js';
import { BODY_MOVES } from '../../systems/studioArt/forgeBodyMoves.js';
import { BOW_HOLD, BOW_RUN } from '../../systems/studioArt/forgeLayers.js';

/** The class records' moves, each its first record (the front view) in a class archive: five views each. */
export const CLASS_MOVES = Object.freeze({ walk: 0, attack: 5, hurt: 10, idle: 15, spell: 20 });
/** Every move the forge draws of anyone: a foe's own moves, the body's moves and the runs the code names, and every
 *  body's animations the looks list. A move named in code before its art is drawn is offered too. */
export const OWN_ANIMS = Object.freeze([...new Set([...Object.keys(FORGE_MOVES), ...BODY_MOVES, ...Object.values(GUN_RUNS), CROSSBOW_RUN,
  BOW_RUN, ...Object.values(BOW_HOLD), ...Object.values(/** @type {Record<string, { anims: Record<string, any> }>} */ (LOOKS.bodies)).flatMap((body) => Object.keys(body.anims))])].sort());
/** The whole move list the panel offers: the class records' moves, then the forge's own. */
export const FIGURE_MOVES = Object.freeze([...Object.keys(CLASS_MOVES), ...OWN_ANIMS.filter((move) => !Object.hasOwn(CLASS_MOVES, move))]);
/** Moves played once and held, then begun again; any other loops. */
const ONE_SHOT = /^(death|fallen|hurt|parry|warcry|thrust|chop|swing2h|slash|twinslash|attack|spell|cast|bow|block|jump|mantle|vault|gesture|kneel|drink|lie|sit)|shot$|reload$/;
/** How long a move played once rests on its last frame before it begins again (seconds). */
export const ONE_SHOT_REST = 0.8;

/** The pace a move plays at, frames a second: the foe's own paces where it has them, the forge death's, else a swing's
 *  or a step's. @param {string} move */
export function movePace(move) {
  const own = /** @type {Record<string, { fps: number }>} */ (OWN_MOVES)[move];
  if (own) return own.fps;
  if (move === 'death') return FORGE_DEATH_FPS;
  if (/^(idle|breathe|guard|twinguard)/.test(move)) return 3;
  if (/^(thrust|chop|swing2h|slash|twinslash|attack|parry)/.test(move)) return 10;
  return 8;
}
/** Whether a move is played once and held, rather than looped. @param {string} move */
export const playedOnce = (move) => ONE_SHOT.test(move);

/**
 * The frame a move of `frames` shows `seconds` after it began: a loop runs round; a move played once runs to its last
 * frame, rests there ONE_SHOT_REST, and begins again.
 * @param {number} frames @param {string} move @param {number} seconds
 */
export function moveFrame(frames, move, seconds) {
  const count = Math.max(1, frames | 0), pace = movePace(move), at = Math.max(0, seconds);
  if (!playedOnce(move)) return Math.floor(at * pace) % count;
  const cycle = count / pace + ONE_SHOT_REST;
  return Math.min(count - 1, Math.floor((at % cycle) * pace));
}

/**
 * What a figure is drawn from: its class records' archive, the archive of its own moves beside it, and their list
 * (`{ anim, view, frames, worn?, as? }`, each a record). A forged foe's are its class look's; a dressed person's, the
 * look the game composes for that dress. Null where the forge has no look of it (or its art is off).
 * @param {{ kind: string, mobileType?: number, gender?: string, person?: any }} spec
 * @param {(person: any) => any} [dress] personArchive's door
 */
export function figureSource(spec, dress = personArchive) {
  if (spec.kind === 'foe') {
    const row = /** @type {any} */ (ENEMY_BASICS)[spec.mobileType ?? -1];
    const base = spec.gender === 'female' ? row?.femaleTexture : row?.maleTexture;
    const look = /** @type {any} */ (LOOKS.looks)[base];
    const own = forgeMovesArchive(base);
    return look && own != null ? { archive: base, own, records: look.own ?? [], dressed: false } : null;
  }
  const got = spec.person ? dress(spec.person) : null;
  const look = got ? dressedLookOf(got.archive) : null;
  return look ? { archive: got.archive, own: got.archive + 1, records: look.own ?? [], dressed: true } : null;
}
/** The moves a source draws: the class records' moves, then each own move once, in its records' order. @param {any} source */
export const figureMoves = (source) =>
  source ? [...Object.keys(CLASS_MOVES), ...new Set(source.records.map((/** @type {any} */ rec) => rec.anim))] : [];

/**
 * The picture a figure shows: `{ archive, record, frame, flip }`, its move `move` seen from MobileUnit's `orientation`,
 * `seconds` into it; `framesOf(archive, record)` counts a class record's frames. Null for a move it does not draw.
 * @param {any} source @param {string} move @param {number} orientation @param {number} seconds
 * @param {(archive: number, record: number) => number} framesOf
 */
export function figureFrame(source, move, orientation, seconds, framesOf) {
  if (!source) return null;
  const { view, flip } = forgeView(orientation);
  const first = /** @type {Record<string, number>} */ (CLASS_MOVES)[move];
  if (first != null) {
    const record = first + view, frames = framesOf(source.archive, record);
    return frames > 0 ? { archive: source.archive, record, frame: moveFrame(frames, move, seconds), flip } : null;
  }
  const find = (/** @type {boolean} */ worn) => source.records.findIndex((/** @type {any} */ rec) => rec.anim === move && rec.view === view && !!rec.worn === worn);
  const record = find(false) >= 0 ? find(false) : find(true);
  if (record < 0) return null;
  return { archive: source.own, record, frame: moveFrame(source.records[record].frames, move, seconds), flip };
}

/**
 * The figures in the world: `add(spec)` stands one, `frame(dt, eye)` turns and poses them, `batches()` hands their
 * billboards to the host's person pass. The deps are the location host's: its renderer, the pipeline's getTexture and
 * uploadRecordFrame. A spec: `{ kind: 'foe' | 'person', mobileType, gender, person, move, feet, yaw, turn }`, the
 * facing and the turn in degrees (a second).
 * @param {{ renderer: any, getTexture: (archive: number) => Promise<any>, uploadRecordFrame: (archive: number, record: number, frame: number) => void }} deps
 */
export function createFigures({ renderer, getTexture, uploadRecordFrame }) {
  /** @type {any[]} */
  const figures = [];
  /** @type {Map<number, any>} */
  const textures = new Map();
  let clock = 0, next = 1;
  const load = async (/** @type {number} */ archive) => {
    if (!textures.has(archive)) textures.set(archive, await getTexture(archive));
    return textures.get(archive);
  };
  const framesOf = (/** @type {number} */ archive, /** @type {number} */ record) => {
    const tex = textures.get(archive);
    return tex && record < (tex.recordCount ?? 0) ? (tex.getFrameCount?.(record) ?? 1) : 0;
  };
  async function add(/** @type {any} */ spec) {
    const source = figureSource(spec);
    if (!source) return null;
    const id = next++;
    if (source.dressed) holdDressed(`testground:${id}`, [source.archive]);
    await Promise.all([load(source.archive), load(source.own)]);
    const batch = renderer.createBillboardBatch(source.archive, 0, { w: 1, h: 1 }, [[0, 0, 0]]);
    const figure = { id, spec: { ...spec }, source, batch, yaw: ((spec.yaw ?? 0) * Math.PI) / 180, began: clock, shown: false };
    figures.push(figure);
    return figure;
  }
  function remove(/** @type {number} */ id) {
    const at = figures.findIndex((figure) => figure.id === id);
    if (at < 0) return;
    const [figure] = figures.splice(at, 1);
    renderer.destroyBillboardBatch?.(figure.batch);
    if (figure.source.dressed) holdDressed(`testground:${id}`, []);
  }
  /** Change a figure's move, facing or turn; a new move begins from its first frame. */
  function set(/** @type {number} */ id, /** @type {any} */ change) {
    const figure = figures.find((one) => one.id === id);
    if (!figure) return;
    if (change.move != null && change.move !== figure.spec.move) figure.began = clock;
    if (change.yaw != null) figure.yaw = (change.yaw * Math.PI) / 180;
    Object.assign(figure.spec, change);
  }
  function frame(/** @type {number} */ dt, /** @type {number[]} */ eye) {
    clock += Math.max(0, dt);
    for (const figure of figures) {
      figure.yaw += ((figure.spec.turn ?? 0) * Math.PI * dt) / 180;
      const orientation = mobileOrientation(figure.yaw, figure.spec.feet, eye);
      const shown = figureFrame(figure.source, figure.spec.move, orientation, clock - figure.began, framesOf);
      figure.shown = !!shown;
      if (!shown) continue;
      const key = `${shown.record}#${shown.frame}`;
      if (!renderer.textures.has(`${shown.archive}_${key}`)) uploadRecordFrame(shown.archive, shown.record, shown.frame);
      const size = mobileBillboardSize(textures.get(shown.archive), shown.record);
      figure.batch.archive = shown.archive;
      figure.batch.record = key;
      figure.batch.size = { w: shown.flip ? -size.w : size.w, h: size.h };
      figure.batch.origin = figure.spec.feet;
      figure.batch.castOnly = false;
    }
  }
  return {
    add, remove, set, frame,
    batches: () => figures.filter((figure) => figure.shown).map((figure) => figure.batch),
    list: () => figures.map((figure) => ({ id: figure.id, ...figure.spec, moves: figureMoves(figure.source), shown: figure.shown })),
    clear: () => [...figures].forEach((figure) => remove(figure.id)),
  };
}
