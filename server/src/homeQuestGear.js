// @ts-check
// A questline's ending gear where a home keeps the quests (src/net/realm/questBook.js questWon). The judge mints the
// choice the ending pays for the character the home's save restores, on dice the home's seed names, and answers the
// steps the server must hold of the quest's play; the take stands for that gear alone, and the piece chosen is proved
// by it as any quest piece is (homeQuests.js questArrivals): packed before its steps it is kept, and laid on them.
// Pieces a script asks held are asked of the home's copy as the ending is told; an ending the server sees no step of
// pays once a character for its script and ending, each such mint flagged and logged as watched.
import { JUDGE_KEY_HEADER, JUDGE_PATH, JUDGE_WAIT_MS } from '../../src/net/realm/actKinds.js';
import { QUEST_GEAR_KIND, QUEST_OUTCOME_RE, questWon, questNameFree, questGearSym, stepsOf } from '../../src/net/realm/questBook.js';
import { questWatchedFree, questWatchedPaid } from '../../src/net/realm/questBook.js';
import { flagsWith } from '../../src/net/realm/claimBook.js';
import { ITEM_GROUPS } from '../../src/characters/equipRules.js';
import { judgeOn } from './homeActs.js';
import { questPrints } from './homeQuests.js';

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
/** The home's copy as a record, or null. @param {string} text */
const saveOf = (text) => {
  try {
    return JSON.parse(text);
  } catch {
    return null;
  }
};
/** The most pieces an ending offers (qlRewards.js REWARD_CHOICES). */
const PIECES_MOST = 3;
/** A step of play the server sees itself: a kill, a building other than the questor's, one of another town, a dungeon,
 *  pieces held in the home's copy as the ending is told. */
const PLAY_RE = /^(k\d{1,5}|b|r|d|h:\d{1,3}\.\d{1,5}\.\d{1,5})$/;
/** The item group's name by its number, as a script's `class` names it. */
const GROUP_OF = Object.fromEntries(Object.entries(ITEM_GROUPS).map(([name, n]) => [n, name]));

/**
 * The ways of `steps` whose pieces held (`h:` group, template, count) the home's copy `save` holds now in its pack
 * and wagon, those atoms gone: the rest of each way is what the take still holds to. A quest's own piece and a
 * summoned one count nothing, a stack its size, as the script's own count does. @param {string[][]} steps @param {any} save
 */
export function heldWays(steps, save) {
  const rows = [...(Array.isArray(save?.items) ? save.items : []), ...(Array.isArray(save?.wagonItems) ? save.wagonItems : [])];
  const holds = (/** @type {string} */ a) => {
    const [c, t, n] = a.slice(2).split('.').map(Number);
    let got = 0;
    for (const it of rows)
      if (record(it) && it.group === GROUP_OF[c] && it.templateIndex === t && !it.questItem && !it.timeForItemToDisappear) got += Number.isSafeInteger(it.stackCount) && it.stackCount > 1 ? it.stackCount : 1;
    return got >= n;
  };
  return steps.filter((w) => w.every((a) => !a.startsWith('h:') || holds(a))).map((w) => w.filter((a) => !a.startsWith('h:')));
}

/**
 * The judge's mint of an ending's gear for `a` on the save `text`: each piece and the steps, or null where it cannot
 * be reached, the ending pays none or it did not answer well. @param {any} env @param {string} id @param {Record<string, unknown>} a @param {string} text
 * @returns {Promise<{ pieces: { item: any, kind: string, tier: string, named?: true }[], steps: string[][], watch?: true } | null>}
 */
export async function askQuestGear(env, id, a, text) {
  if (!judgeOn(env)) return null;
  const init = {
    method: 'POST',
    headers: { 'content-type': 'application/json', [JUDGE_KEY_HEADER]: String(env.GS_JUDGE_KEY) },
    body: `{"id":${JSON.stringify(id)},"k":${JSON.stringify(QUEST_GEAR_KIND)},"a":${JSON.stringify(a)},"save":${text}}`,
    signal: AbortSignal.timeout(JUDGE_WAIT_MS),
  };
  try {
    const svc = env.JUDGE;
    const res =
      typeof svc?.fetch === 'function'
        ? await svc.fetch(new Request(`https://judge${JUDGE_PATH}`, init))
        : await fetch(`${env.GS_JUDGE_URL}${JUDGE_PATH}`, init);
    const out = await res.json().catch(() => null);
    // an ending the server sees no step of is watched: its gear stands on no way, once a character (questGearEnded)
    const watch = out?.watch === 1;
    const steps = watch ? [[]] : stepsOf(out?.steps);
    const pieces = Array.isArray(out?.pieces) ? out.pieces.slice(0, PIECES_MOST) : [];
    // never on nothing: each way to the gear holds a kill, a dungeon or a building other than the questor's
    if (!watch && (!steps?.length || !steps.every((t) => t.some((x) => PLAY_RE.test(x))))) return null;
    if (out?.ok !== true || !pieces.length || !pieces.every((p) => record(p) && record(p.item) && typeof p.kind === 'string' && typeof p.tier === 'string')) return null;
    return { pieces: pieces.map((p) => ({ item: p.item, kind: p.kind, tier: p.tier, ...(p.named === true ? { named: /** @type {true} */ (true) } : {}) })), steps: /** @type {string[][]} */ (steps), ...(watch ? { watch: /** @type {true} */ (true) } : {}) };
  } catch {
    return null;
  }
}

/**
 * What the end of `take`'s quest, on the page's ending `m.o`, pays of its gear for held character `h`: the book with
 * the take kept for it, and the pieces the page offers, or null where the ending pays none, the judge did not answer,
 * or no step it asks can still hold. Its name is the ending's only while the book holds it free.
 * @param {any} env @param {any} h @param {import('../../src/net/realm/questBook.js').QuestBook} book @param {any} take @param {any} m
 */
export async function questGearEnded(env, h, book, take, m) {
  if (!take || typeof m.o !== 'string' || !QUEST_OUTCOME_RE.test(m.o) || typeof h.save !== 'string' || typeof book.sd !== 'string') return null;
  const a = { s: take.s, sd: book.sd, n: take.n, o: m.o, ...(take.lv ? { lv: take.lv } : {}), ...(questNameFree(book, take.s) ? { nd: 1 } : {}) };
  const gear = await askQuestGear(env, h.id, a, h.save);
  if (!gear) return null;
  // a watched ending's gear goes once a character for its script and ending: taken and ended again, none
  if (gear.watch && !questWatchedFree(book, take.s, m.o)) {
    h.flags = flagsWith(h.flags, 'watch-ending-gear-again');
    console.log(`quests: ${h.id} watch-ending-gear-again ${take.s} ${m.o}: its gear was paid once already`);
    return null;
  }
  const steps = gear.watch ? gear.steps : heldWays(gear.steps, saveOf(h.save));
  if (!steps.length) {
    console.log(`quests: ${h.id} ${take.s} ended ${m.o}: the pieces its script asks are not in the home's copy, no gear`);
    return null;
  }
  const items = Object.fromEntries(gear.pieces.map((p, i) => [questGearSym(i), p.item]));
  const named = gear.pieces.findIndex((p) => p.named === true);
  const next = questWon(book, take.s, { prints: /** @type {any} */ (questPrints(items)), named: named >= 0 ? questGearSym(named) : null, steps, rooms: h.owned?.rooms ?? [], wonGold: m.ok === 1 });
  if (!next) return null;
  if (!gear.watch) return { book: next, gear: gear.pieces };
  h.flags = flagsWith(h.flags, 'watch-ending-gear');
  console.log(`quests: ${h.id} watch-ending-gear ${take.s} ${m.o}: its gear minted on the page's word, once a character`);
  return { book: questWatchedPaid(next, take.s, m.o), gear: gear.pieces };
}
