// @ts-check
// The summoning's Yes (systems/daedraSummoning.js), as the world host's summoner wires it. Offline the roll is the
// page's, as DFU's. Online it is the realm's act (systems/serviceActs.js summon): the page asks with the quests it can
// make, pays nothing itself, and shows what the realm kept - the prince who answered, from the book, and the gold, from
// the home's change. A coven names its prince of the day from the same public seed the realm reads, never the page's
// own dice, and writes no draw of its own.
import {
  DAEDRA,
  SHEOGORATH_INDEX,
  SUMMON_TEXT,
  WITCHES_GUILD_GROUP,
  attemptSummoning,
  daedraForSummoner,
  noQuestText,
  summoningCost,
} from '../systems/daedraSummoning.js';
import { getReputation, getFlag, FACTION_FLAGS } from '../systems/faction/factionRep.js';
import { totalGoldAmount, deductGold } from '../systems/court.js';
import { SUMMON_ANSWERS, summonPoorText, covenDraw, serviceEventDay } from '../systems/serviceActs.js';
import { servicesThroughHome, askService, bookAnswer, paidOf, lineBox } from '../systems/serviceAsk.js';
import { ServiceFlowWindow } from '../ui/guildServiceWindows.js';
import { t } from '../systems/textManager.js';

/**
 * @typedef {{ t: number, store: any, guildGroup: number | null, offerQuest: (quest: string) => any,
 *   weather: () => { raining: boolean, storming: boolean }, outcome: (r: any) => any, mount: (win: any) => void,
 *   close: (win: any) => void }} Summoner
 * `t` the summoner's faction, `guildGroup` its group (a coven's sets daedra on a failure), `offerQuest` the offer
 * flow's step for a quest or null, `outcome(r)` the host's words and windows for a paid answer (a box, or null once a
 * window is up), `mount` and `close` the host's overlay doors.
 */

/**
 * Who answers a summoner: DFU's draw, the coven's kept on the character, offline; online a coven's prince of the
 * realm's event day from its public seed, with nothing written. @param {any} entity
 * @param {{ factionId: number, factionType: number | null, dayOfYear: number, rerollDay: number }} o
 */
export function summonerPrince(entity, o) {
  if (!servicesThroughHome()) return daedraForSummoner({ ...o, state: entity });
  const day = serviceEventDay();
  return daedraForSummoner({ ...o, rerollDay: day, state: covenDraw(entity, day) });
}

/**
 * The Yes: `called` summoned at `s`'s summoner. Answers the popup's box, or null once a window is up (online, the
 * realm's asking window, which takes the answer in its place). @param {any} entity @param {Summoner} s @param {any} called
 */
export function summonCalled(entity, s, called) {
  if (servicesThroughHome()) return summonOnline(entity, s, called);
  const r = attemptSummoning(
    /** @type {any} */ ({
      daedra: called,
      summonerRep: getReputation(s.store, s.t),
      summonerGuildGroup: s.guildGroup,
      // GetGoldAmount, coins and letters, as the payment below spends letters (DeductGoldAmount)
      gold: totalGoldAmount(entity),
      daedraRep: (/** @type {number} */ fid) => getReputation(s.store, fid),
      hasSummoned: (/** @type {number} */ fid) => getFlag(s.store, fid, FACTION_FLAGS.Summoned),
      offerQuest: s.offerQuest,
      ...s.weather(),
    }),
  );
  if (r.kind === 'poor') return lineBox(t('summon.cost', 'The summoning would cost {cost} gold.', { cost: r.cost }));
  // a prince with no quest that can be made here: nothing spent, nothing recorded
  if (r.kind === 'noQuest') return { rows: [{ text: noQuestText(r.daedra), center: true }] };
  // the gold pays for the summoning, not for the prince turning up
  deductGold(entity, r.cost);
  return s.outcome(r);
}

/**
 * The realm's summoning. The quests the page can make go with the ask, Sheogorath's first and the named prince's last,
 * as the offer flow keeps the quest it made last; the one who answered is offered again when the answer comes.
 * @param {any} entity @param {Summoner} s @param {any} called
 */
function summonOnline(entity, s, called) {
  const d = DAEDRA.indexOf(called);
  if (totalGoldAmount(entity) < summoningCost(getReputation(s.store, s.t))) return lineBox(summonPoorText());
  const sheo = d !== SHEOGORATH_INDEX ? s.offerQuest(DAEDRA[SHEOGORATH_INDEX].quest) : null;
  const named = s.offerQuest(called.quest);
  /** @type {any} */
  let win = null;
  const said = (/** @type {import('../systems/realmActs.js').ActAnswer} */ out) => {
    if (!out.ok) return [lineBox(out.text)];
    const [kind, who] = bookAnswer(entity, 's') ?? [];
    const daedra = DAEDRA[who];
    if (!daedra || !SUMMON_ANSWERS[kind]) return [];
    const quest = SUMMON_ANSWERS[kind] === 'quest';
    const r = {
      kind: SUMMON_ANSWERS[kind],
      daedra,
      cost: paidOf(out),
      textId: SUMMON_TEXT.before,
      spawnFoes: s.guildGroup === WITCHES_GUILD_GROUP,
      flag: FACTION_FLAGS.Summoned,
      offered: quest ? (s.offerQuest(daedra.quest) ?? (who === d ? named : sheo)) : null,
    };
    const box = s.outcome(r);
    return box ? [box] : [];
  };
  const q = (named ? 1 : 0) | (sheo ? 2 : 0);
  const boxes = askService(entity, 'summon', { t: s.t, d, q }, { said, answer: (b) => !!win && win.answer(b) });
  win = new ServiceFlowWindow(boxes, { onClose: () => s.close(win) });
  s.mount(win);
  return null;
}
