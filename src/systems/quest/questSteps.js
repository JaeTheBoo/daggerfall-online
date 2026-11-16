// @ts-check
// What a quest script asks before it gives each reward, read off its tasks as the machine runs them (task.js,
// actions.js), in facts the server holds: a kill of a foe kind (`k16`), the character back at its questor's seat
// (`q`), a building other than the questor's (`b`), a dungeon (`d`), a quest piece it packed (`i:_sym_`), and for an
// ending's gear, pieces held as it ends (`h:`). Each reward's steps are terms joined by `or`, each term atoms joined
// by `and`. A step no server fact shows (a clock, a spell, a `not`) asks nothing, so a reward is never held back on
// what the server cannot see.

import { STEPS_TERMS_MAX, STEPS_ATOMS_MAX } from '../../net/realm/questBook.js';

/** @typedef {string[][]} Steps the terms of a reward's steps; `[[]]` asks nothing, `[]` is never */
const TRUE = /** @type {Steps} */ ([[]]);
const FALSE = /** @type {Steps} */ ([]);
const SYM = /^_[\w.$-]+_$/;
/** An atom the server holds of the play itself: a kill, a building, a dungeon; not the questor's seat or a piece. */
const playAtom = (/** @type {string} */ a) => a !== 'q' && !a.startsWith('i:');
/** Which atoms a term past its most keeps first: a kill, a dungeon, another town, a building, then the rest. */
const RANK = (/** @type {string} */ a) => (a.startsWith('k') ? 0 : a === 'd' ? 1 : a === 'r' ? 2 : a === 'b' ? 3 : a.startsWith('i:') ? 4 : a === 'q' ? 5 : 6);

/**
 * Each term sorted and once, a term that holds another's atoms dropped; past the most, nothing asked. `strict` (an
 * ending's gear): a term of nothing the play shows drops no other, and past the most the terms and atoms the server
 * sees best are kept, never nothing asked. @param {Steps} s
 */
function tidy(s, strict = false) {
  const terms = [...new Map(s.map((t) => [...new Set(t)].sort()).map((t) => [t.join(' '), t])).values()];
  const drops = (/** @type {string[]} */ u) => !strict || u.some(playAtom);
  const kept = terms.filter((t) => !terms.some((u) => u !== t && u.length < t.length && drops(u) && u.every((a) => t.includes(a))));
  if (kept.length <= STEPS_TERMS_MAX && kept.every((t) => t.length <= STEPS_ATOMS_MAX)) return kept;
  if (!strict) return TRUE;
  const fit = kept.map((t) => [...t].sort((a, b) => RANK(a) - RANK(b)).slice(0, STEPS_ATOMS_MAX).sort());
  const seen = (/** @type {string[]} */ t) => (t.some(playAtom) ? 0 : 1);
  return tidy(fit.sort((a, b) => seen(a) - seen(b) || a.length - b.length).slice(0, STEPS_TERMS_MAX), true);
}
/** @param {Steps} a @param {Steps} b */
const OR = (a, b) => tidy([...a, ...b]);
/** @param {Steps} a @param {Steps} b */
const AND = (a, b) => tidy(a.flatMap((x) => b.map((y) => [...x, ...y])));
/** The joins where an ending's gear is read (tidy `strict`). */
const STRICT = {
  or: (/** @type {Steps} */ a, /** @type {Steps} */ b) => tidy([...a, ...b], true),
  and: (/** @type {Steps} */ a, /** @type {Steps} */ b) => tidy(a.flatMap((x) => b.map((y) => [...x, ...y])), true),
};
/** @param {Steps} a @param {Steps} b */
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

/**
 * The script's tasks: each by its symbol, its trigger lines and its action lines. The start-up's lines are the task
 * `''`, triggered from the start; a `variable` is a task with no lines. @param {string[]} qbn the lines after `QBN:`
 */
function tasksOf(qbn, ql = false) {
  /** @type {Map<string, { triggers: string[][], actions: string[][], clock?: true }>} */
  const tasks = new Map([['', { triggers: [], actions: [] }]]);
  let at = '';
  let begun = false;
  for (const raw of qbn) {
    const line = raw.replace(/--.*$/, '').trim();
    if (!line) continue;
    const words = line.split(/\s+/);
    // a task's name may be bare (`yes task:`, a prompt's answer): read as one, its lines are no other task's
    const head = (ql ? /^(_[\w.$-]+_|[\w.$-]+)\s+task:$/i : /^(_[\w.$-]+_)\s+task:$/i).exec(line);
    const until = /^until\s+(_[\w.$-]+_)\s+performed:?$/i.exec(line);
    if (head || until) {
      at = head ? head[1] : `until:${until?.[1]}`;
      begun = true;
      if (!tasks.has(at)) tasks.set(at, { triggers: [], actions: [] });
      continue;
    }
    if (/^variable$/i.test(words[0]) && SYM.test(words[1] ?? '')) {
      if (!tasks.has(words[1])) tasks.set(words[1], { triggers: [], actions: [] });
      at = '';
      continue;
    }
    // a clock's task is set when it runs out, on the game's own time: no step the server holds
    if (!begun && /^clock$/i.test(words[0]) && SYM.test(words[1] ?? '')) tasks.set(words[1], { triggers: [], actions: [], clock: true });
    // the declarations above the start-up are no lines of a task
    if (!begun && /^(item|person|place|clock|foe)$/i.test(words[0]) && SYM.test(words[1] ?? '')) continue;
    const t = /** @type {{ triggers: string[][], actions: string[][] }} */ (tasks.get(at));
    const w = words.map((x) => x.toLowerCase());
    (TRIGGERS.some((re) => re.test(w.join(' '))) || (ql && QL_TRIGGERS.some((re) => re.test(w.join(' ')))) ? t.triggers : t.actions).push(words);
  }
  return tasks;
}
const TRIGGERS = [/^when /, /^killed /, /^injured /, /^clicked /, /^toting /, /^daily from /, /^level \d+ completed/, /^pc at .* set /, /^pc at /, /^have /, /^cast /, /^repute /, /^ifi?tem/, /^player /];
/** The questlines' own conditions (questlines/qlActions.js QlAct, QlGone): an act the page heard, foes gone. */
const QL_TRIGGERS = [/^ql act /, /^ql gone /];

/**
 * Each reward's steps, by its symbol, of the script's lines. `foes` names each Foe symbol's kind as the game reads
 * it; `questor` is the questor's Person symbol. Answers null for a script whose tasks it cannot read.
 * @param {string[]} lines @param {{ foes: Record<string, number>, places: Record<string, 'd' | 'b'>, questor: string | null, rewards: string[] }} o
 * @returns {Record<string, Steps> | null}
 */
export function questSteps(lines, { foes, places, questor, rewards }) {
  const read = stepsRead(lines, { foes, places, questor });
  if (!read) return null;
  const { tasks, trig, foeOf, placeOf, sym } = read;
  /** @type {Record<string, Steps>} */
  const out = {};
  for (const r of rewards) {
    let s = FALSE;
    for (const [k, t] of tasks)
      for (const w of t.actions) {
        const l = w.map((x) => x.toLowerCase());
        const by = /** @type {Steps} */ (trig.get(k));
        if (l[0] === 'give' && l[1] === 'pc' && w[2] === r) s = OR(s, by);
        else if (l[0] === 'get' && l[1] === 'item' && w[2] === r) s = OR(s, by);
        else if (l[0] === 'give' && l[1] === 'item' && w[2] === r && l[3] === 'to') s = OR(s, AND(by, foeOf(sym(w[4]))));
        else if (l[0] === 'place' && l[1] === 'item' && w[2] === r && l[3] === 'at') s = OR(s, AND(by, placeOf(sym(w[4]))));
      }
    // a reward its tasks never give, as this reads them, asks nothing: the machine is the one that gives it
    out[r] = s.length ? s : TRUE;
  }
  return out;
}

/**
 * The steps of a questline's ending `outcome` (systems/questlines/qlLaw.js holds): its binding read as the steps its
 * tasks ask, and the script's pay, since the page gives an ending's gear only to a quest that paid (qlLayer.js
 * ending). The success fallback stands on the pay alone. A step the server cannot see asks no more than the steps on
 * the way to it; a way of no play step is none (`[]` where none is left). Null for a script it cannot read.
 * @param {string[]} lines @param {{ foes: Record<string, number>, places: Record<string, 'd' | 'b'>, questor: string | null, far?: Record<string, 'r'> }} o
 * @param {any} outcome @param {boolean} fallback @returns {Steps | null}
 */
export function questEndingSteps(lines, o, outcome, fallback) {
  const read = stepsRead(lines, o, true);
  if (!read) return null;
  const { tasks, trig, foeOf } = read;
  const { or, and } = STRICT;
  const named = (/** @type {unknown} */ s) => (typeof s === 'string' && s ? (s.startsWith('_') ? s : `_${s}_`) : null);
  // a task nothing this reads sets is set by what it cannot read: it asks nothing more of the way to it
  const seen = (/** @type {Steps | undefined} */ s) => (s?.length ? s : TRUE);
  /** @param {any} b @returns {Steps} */
  const bound = (b) => {
    if (!b || typeof b !== 'object') return FALSE;
    if (Array.isArray(b.all)) return b.all.length ? b.all.map(bound).reduce(and, TRUE) : FALSE;
    if (Array.isArray(b.any)) return b.any.map(bound).reduce(or, FALSE);
    if (b.task != null) return seen(trig.get(/** @type {string} */ (named(b.task))));
    if (b.foeDead != null) return foeOf(named(b.foeDead));
    if (b.item != null && named(b.item)) return [[`i:${named(b.item)}`]];
    // a `not`, a choice, a clock, a journal step, an act the layer heard: no fact the server holds
    return TRUE;
  };
  const letters = new Set(lines.map((l) => /^\s*item\s+(_[\w.$-]+_)\s+letter\b/i.exec(l)?.[1]).filter(Boolean));
  let paid = FALSE;
  for (const [k, t] of tasks)
    for (const w of t.actions) {
      const l = w.map((x) => x.toLowerCase());
      const pays = (l[0] === 'give' && l[1] === 'pc' && !letters.has(w[2])) || (l[0] === 'train' && l[1] === 'pc') || (l[0] === 'ql' && l[1] === 'paid');
      if (pays) paid = or(paid, /** @type {Steps} */ (trig.get(k)));
    }
  // a piece the take hands over is packed at once: no step of the play; and a way of no step the play shows, none
  const handed = new Set((tasks.get('')?.actions ?? []).filter((w) => /^get$/i.test(w[0]) && /^item$/i.test(w[1] ?? '')).map((w) => `i:${w[2]}`));
  const ways = and(fallback ? TRUE : bound(outcome?.on), seen(paid))
    .map((t) => t.filter((a) => !handed.has(a)))
    .filter((t) => t.some(playAtom));
  return tidy(ways, true);
}

/**
 * The ways a quest's own rewards are paid on (questSteps, by symbol), each holding a step of the play: what an ending
 * that shows the server no way of its own stands on. `[]` where no way holds one. @param {Record<string, Steps> | null | undefined} st
 * @returns {Steps}
 */
export function questRewardWays(st) {
  if (!st || typeof st !== 'object') return FALSE;
  return tidy(Object.values(st).flat(1).filter((t) => Array.isArray(t) && t.some(playAtom)), true);
}

/**
 * A script's tasks and what sets each, in facts the server holds, and the readers of a foe, a person and a place; null
 * for a script with no `qbn:`. `ql`: the questlines' own lines read too, a step of no play atom dropping no other
 * way (tidy `strict`), a piece held on the way it is given, a person another town holds as `r`. @param {string[]} lines
 * @param {{ foes: Record<string, number>, places: Record<string, 'd' | 'b'>, questor: string | null, far?: Record<string, 'r'> }} o
 */
function stepsRead(lines, { foes, places, questor, far = {} }, ql = false) {
  const from = lines.findIndex((l) => /^\s*qbn:/i.test(l));
  if (from < 0) return null;
  const tasks = tasksOf(lines.slice(from + 1), ql);
  const { or, and } = ql ? STRICT : { or: OR, and: AND };
  // a bare task name is a symbol where the questlines are read
  const sym = (/** @type {string | undefined} */ w) => (w && (SYM.test(w) || (ql && tasks.has(w) && w !== '')) ? w : null);
  const foeOf = (/** @type {string | null} */ s) => (s && Object.hasOwn(foes, s) ? [[`k${foes[s]}`]] : TRUE);
  const personOf = (/** @type {string | null} */ s) => (s && s === questor ? [['q']] : s ? [[ql && far[s] === 'r' ? 'r' : 'b']] : TRUE);
  const placeOf = (/** @type {string | null} */ s) => (s && Object.hasOwn(places, s) ? [[places[s]]] : TRUE);
  const open = (/** @type {string} */ k) => k === '' || k.startsWith('until:') || tasks.get(k)?.clock === true;
  /** @type {Map<string, Steps>} */
  let trig = new Map([...tasks.keys()].map((k) => [k, open(k) ? TRUE : FALSE]));
  // where the questlines are read, a piece held is held on the way the script gives it: a piece is minted at the take,
  // so packing it shows nothing of the play, but the task that hands it over or lays it in a place does
  /** @type {Map<string, { k: string, at: string | null, foe: string | null }[]>} */
  const gives = new Map();
  for (const [k, t] of tasks)
    for (const w of t.actions) {
      const handed = /^(get|give)$/i.test(w[0]) && /^(item|pc)$/i.test(w[1] ?? '');
      const laid = /^place$/i.test(w[0]) && /^item$/i.test(w[1] ?? '') && /^at$/i.test(w[3] ?? '');
      // a piece given to a foe is taken off its body
      const foe = /^give$/i.test(w[0]) && /^item$/i.test(w[1] ?? '') && /^to$/i.test(w[3] ?? '') ? sym(w[4]) : null;
      if ((handed || laid) && SYM.test(w[2] ?? '')) gives.set(w[2], [...(gives.get(w[2]) ?? []), { k, at: laid ? sym(w[4]) : null, foe }]);
    }
  /** @param {string} s @returns {Steps} */
  const pieceOf = (s) => {
    const by = ql ? (gives.get(s) ?? []) : [];
    const ways = by.map(({ k, at, foe }) => and(and(/** @type {Steps} */ (trig.get(k) ?? FALSE), at ? placeOf(at) : TRUE), foe ? foeOf(foe) : TRUE));
    return and([[`i:${s}`]], by.length ? ways.reduce(or, FALSE) : TRUE);
  };
  /** @param {string[]} w the trigger's words, as written */
  const triggerOf = (w) => {
    const l = w.map((x) => x.toLowerCase());
    // a kill the game server tells; a foe only hurt is no fact the server holds
    if (l[0] === 'killed') return foeOf(sym(w.find((x) => SYM.test(x))));
    if (l[0] === 'clicked' && l[1] === 'item') return sym(w[2]) ? pieceOf(w[2]) : TRUE;
    if (l[0] === 'clicked') return personOf(sym(w.find((x) => SYM.test(x))));
    if (l[0] === 'toting') return and(sym(w[1]) ? pieceOf(w[1]) : TRUE, personOf(sym(w[3])));
    if (l[0] === 'pc' && l[1] === 'at') return placeOf(sym(w[2]));
    // pieces held (`h:9.1604.2`: their group, template and count), asked of the home's copy of the pack and the
    // wagon as an ending is told (server/src/homeQuestGear.js heldWays); a take's own steps ask it as nothing
    const held = /^player possesses (\d{1,5}) items class (\d{1,3}) subclass (\d{1,5})$/.exec(l.join(' '));
    if (held) return [[`h:${held[2]}.${held[3]}.${held[1]}`]];
    if (l[0] === 'when') {
      let out = TRUE;
      let first = true;
      for (let i = 1; i < w.length; i++) {
        const op = first ? 'and' : l[i];
        if (!first) i++;
        const not = l[i] === 'not';
        if (not) i++;
        const s = sym(w[i]);
        // a `not` is no step the server holds: it asks nothing
        const x = not || !s ? TRUE : (trig.get(s) ?? TRUE);
        out = first ? x : op === 'or' ? (not ? TRUE : or(out, x)) : and(out, x);
        first = false;
      }
      return out;
    }
    return TRUE;
  };
  for (let round = 0; round < 32; round++) {
    /** @type {Map<string, Steps>} */
    const next = new Map(trig);
    for (const [k, t] of tasks) {
      let s = open(k) ? TRUE : FALSE;
      for (const w of t.triggers) s = or(s, triggerOf(w));
      next.set(k, or(next.get(k) ?? FALSE, s));
    }
    // a task another starts is set when its starter is: `start task`, `setvar`, `pick one of`, `pc at _p_ set _t_`
    for (const [k, t] of tasks) {
      const by = /** @type {Steps} */ (next.get(k));
      for (const w of [...t.actions, ...t.triggers]) {
        const l = w.map((x) => x.toLowerCase());
        /** @type {string[]} */
        let started = [];
        let also = TRUE;
        if (l[0] === 'start' && l[1] === 'task') started = w.slice(2);
        else if (l[0] === 'setvar') started = w.slice(1);
        else if (l[0] === 'pick' && l[1] === 'one' && l[2] === 'of') started = w.slice(3);
        // a questline's `ask`: the choice the player takes starts its task (qlActions.js QlAsk)
        else if (ql && l[0] === 'ask' && l[2] === 'choices') started = w.slice(3);
        // and a prompt's yes or no starts the task it names (quest/actions.js Prompt)
        else if (ql && l[0] === 'prompt') started = w.slice(2);
        else {
          // a condition that sets or does a task when it holds: `pc at _p_ set _t_`, `_item_ used do _t_`
          const j = l.findIndex((x, i) => i > 0 && (x === 'set' || x === 'do'));
          if (j > 0) {
            started = w.slice(j + 1);
            also = triggerOf(w.slice(0, j));
          }
        }
        for (const s of started.filter((x) => (SYM.test(x) || ql) && x !== '' && next.has(x))) next.set(s, or(/** @type {Steps} */ (next.get(s)), and(by, also)));
      }
    }
    const settled = [...next].every(([k, v]) => same(v, /** @type {Steps} */ (trig.get(k))));
    trig = next;
    if (settled) break;
  }
  return { tasks, trig, foeOf, placeOf, sym };
}
