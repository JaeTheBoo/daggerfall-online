// @ts-check
// A questline's ending gear minted on a judge's thread (src/net/realm/questBook.js QUEST_GEAR_KIND): the choice of
// three its sheet's ending pays (questlines/qlRewards.js rollRewardChoice), fitted to the character the home's save
// restores, at the tier the quest was taken at and the ending's step, on dice the home's seed names; and the steps
// the server must hold of the quest's play before it lays a piece (quest/questSteps.js questEndingSteps).
import { restoredSheet } from './character.js';
import { questLines, questRead } from './questRolls.js';
import { questMetaOf } from './questorFaction.js';
import { SAVE_VERSION } from '../../src/systems/save/save.js';
import { sheetFor } from '../../src/systems/questlines/qlSheets.js';
import { questTierOf } from '../../src/systems/questlines/qlLaw.js';
import { rollRewardChoice, rewardTier, payProfileOf } from '../../src/systems/questlines/qlRewards.js';
import { questEndingSteps, questRewardWays } from '../../src/systems/quest/questSteps.js';
import {
  QUEST_GEAR_KIND, QUEST_NAME_RE, QUEST_OUTCOME_RE, QUEST_SEED_RE, questGearSeed, questGearSym, questKeyOf,
} from '../../src/net/realm/questBook.js';

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const answer = (/** @type {number} */ status, /** @type {any} */ body, /** @type {string} */ id) => ({ status, body, k: QUEST_GEAR_KIND, id, ...(body.ok ? {} : { refused: true }) });

/** Whether `a` asks a mint: the script, the seed and the take's roll, the ending, the level it was taken at, and
 *  whether its name is free. @param {any} a */
const askOk = (a) =>
  record(a) &&
  typeof a.s === 'string' &&
  QUEST_NAME_RE.test(a.s) &&
  QUEST_SEED_RE.test(a.sd) &&
  Number.isSafeInteger(a.n) &&
  a.n >= -1 &&
  a.n <= 1_000_000_000 &&
  typeof a.o === 'string' &&
  QUEST_OUTCOME_RE.test(a.o) &&
  (a.lv === undefined || (Number.isSafeInteger(a.lv) && a.lv >= 1 && a.lv <= 1000)) &&
  (a.nd === undefined || a.nd === 1);

/**
 * The gear ending `a.o` of script `a.s` pays the character `entity`: each piece under its symbol's key, its kind,
 * its rung and whether it bears the ending's name, and the steps, none and `watch` where the server sees no step of
 * its play; null for an ending that pays no gear.
 * @param {any} entity @param {any} a
 */
export function questGearOf(entity, a) {
  const sheet = sheetFor(a.s);
  const claimed = (sheet?.outcomes ?? []).find((/** @type {any} */ x) => x.id === a.o);
  if (!sheet || !claimed || !gearOf(claimed) || !Array.isArray(sheet.outcomes)) return null;
  const lines = questLines(a.s);
  const read = lines ? questRead({ s: a.s, sd: a.sd, n: a.n, lv: a.lv ?? 1, f: 0, rp: 0 }) : null;
  if (!lines || !read) return null;
  const stepsOf = (/** @type {any} */ x) => questEndingSteps(lines, read.facts, x, x.id === (sheet.success ?? 'done'));
  const own = stepsOf(claimed);
  if (!own) return null;
  // an ending that shows the server no way of its own stands on the quest's own reward; one that shows none there
  // either is watched: its own gear, once a character (server/src/homeQuestGear.js), never a sibling's
  const steps = own.length ? own : questRewardWays(read.steps);
  const watch = !steps.length;
  const ending = bestOf(sheet, claimed, steps, stepsOf);
  // the tier its page stamped as the quest began: its list's row, the level it was taken at, the sheet's own
  const meta = questMetaOf(a.s);
  const tier = questTierOf({
    minReq: meta?.scope === 'init' ? null : (meta?.quest?.minReq ?? null),
    social: meta?.scope === 'social',
    level: a.lv ?? entity.level ?? 1,
    sheetTier: sheet.tier ?? null,
  });
  // the mint, its dice and its named piece are the best ending's: the same pieces as that ending's own
  const named = a.nd === 1 ? (ending.named ?? null) : null;
  const pieces = rollRewardChoice({ seed: questGearSeed(a.sd, a.n, a.s, ending.id), level: entity.level ?? 1, tier: rewardTier(tier, ending), entity, named });
  return {
    pieces: pieces.map((p, i) => ({ ...p, item: { ...p.item, questKey: questKeyOf(a.s, a.n, questGearSym(i)) } })),
    steps,
    ...(watch ? { watch: 1 } : {}),
  };
}

/** Whether ending `x` pays gear. @param {any} x */
const gearOf = (x) => !!x && !x.failure && payProfileOf(x).gear === true;
/** Whether every way of `a` holds a way of `b`: a play of `a` is one of `b` too (a building of another town is a
 *  building). No way at all shows no play, so it holds none. @param {string[][]} a @param {string[][]} b */
const holds = (a, b) => a.length > 0 && a.every((t) => b.some((u) => u.every((x) => t.includes(x) || (x === 'b' && t.includes('r')))));
/**
 * The ending the gear of `claimed` is minted as: of the endings that pay gear and whose seen steps every play of
 * `steps` shows too (each way of `steps` holds a way of the sibling's), the one paying the best step, `claimed` on a
 * tie. The server cannot tell such a play from the sibling's, so the better pay goes to whichever the page ends.
 * @param {any} sheet @param {any} claimed @param {string[][]} steps @param {(x: any) => string[][] | null} stepsOf
 */
export function bestOf(sheet, claimed, steps, stepsOf) {
  let best = claimed;
  for (const x of sheet.outcomes ?? []) {
    if (x === claimed || !gearOf(x) || payProfileOf(x).step <= payProfileOf(best).step) continue;
    const s = stepsOf(x);
    if (s?.length && holds(steps, s)) best = x;
  }
  return best;
}

/** The answer to a gear ask's body `{ id, k, a, save }`, as the judge answers an act: never the save.
 *  @param {any} m @param {string} id @param {Map<number, any> | null} spellsByIndex */
export function questGearBody(m, id, spellsByIndex) {
  if (!askOk(m.a)) return answer(400, { ok: false, why: 'shape' }, id);
  let entity = null;
  try {
    entity = restoredSheet({ ...m.save, v: SAVE_VERSION }, spellsByIndex);
  } catch {
    entity = null;
  }
  if (!entity) return answer(400, { ok: false, why: 'unread' }, id);
  try {
    const gear = questGearOf(entity, m.a);
    return answer(200, gear ? { ok: true, ...gear } : { ok: false, why: 'ending' }, id);
  } catch (e) {
    return { status: 500, body: { ok: false, why: 'error' }, k: QUEST_GEAR_KIND, id, note: /** @type {any} */ (e)?.name ?? 'Error' };
  }
}
