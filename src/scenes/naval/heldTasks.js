// @ts-check
// The harbour office's bounties, hunts, salvage and surveys where the server holds the fleet (systems/naval/seaTasks.js).
// A contract is taken by its act at the port that posted it before the ledger holds it, marked as the record's
// (`task`), so no deed of the page's moves it alone. The fights the server counts move a bounty and a hunt; a ship
// studied through the glass is met by her act first, and she and a wreck's cask hauled are asked by their acts. The
// record's count is shown on the ledger's contract, and its paid row ends it there with no coin of the page's.
import { doAct, actEntity } from '../../systems/realmActs.js';
import { yardHeld } from '../yardHeld.js';
import { seaInTurn } from '../seaHeld.js';
import { seaMeetOf } from './seaFightHeld.js';
import { takeContract } from '../../systems/naval/harbourBoard.js';
import { SHIP_CLASSES } from '../../systems/naval/navalShips.js';
import { seaTaskOf, TASK_KINDS, TASK_STATE } from '../../systems/naval/seaTasks.js';
import { t } from '../../systems/textManager.js';

/** Money act `k` asked of the home in the sea's turn: `{ ok, text }`. @param {string} k @param {any} a */
const ask = (k, a) =>
  seaInTurn(async () => {
    const r = await doAct(actEntity(), k, a, { half: () => null });
    return { ok: !!r.ok, text: r.text ?? '' };
  });

/**
 * deps = { ledger, now() minutes, mid(text, s), days(n) words, ended(r) said as the ledger's contract event's answer
 * is, with no coin paid by the page }.
 * @param {any} deps
 */
export function createHeldTasks(deps) {
  const L = deps.ledger;
  /** The contracts whose refusal was said, so a voyage of them is one word. @type {Set<string>} */
  const told = new Set();

  /** Whether contract `c` is one the record holds. @param {any} c */
  const heldOne = (c) => c?.task === true;
  /** A refusal said once a contract. @param {any} c @param {{ ok: boolean, text: string }} r */
  const said = (c, r) => {
    if (r.ok || !r.text || told.has(c.id)) return;
    told.add(c.id);
    deps.mid?.(r.text, 4);
  };

  /** Offer `o` taken by the act: `{ ok, text }`. @param {any} o */
  async function take(o) {
    const k = TASK_KINDS.indexOf(o.kind);
    const c = o.kind === 'bounty' ? SHIP_CLASSES.findIndex((x) => x.id === o.target?.classId) : -1;
    const r = await ask('taskTake', { o: o.id, k, p: o.pay, d: o.need ?? 1, x: o.target?.px ?? 0, y: o.target?.py ?? 0, c });
    const refused = { ok: false, text: r.text || t('sea.task.refused', 'The harbormaster will not give it to you.') };
    if (!r.ok) return refused;
    const held = takeContract(o, { now: Math.floor(Number(deps.now?.()) || 0) });
    held.task = true;
    if (!L.holdContract(held)) {
      void ask('taskDrop', { o: o.id });
      return refused;
    }
    return { ok: true, text: t('sea.task.taken', 'Taken: {title}. {days}.', { title: o.title, days: deps.days?.(o.days) ?? o.days }) };
  }

  /**
   * What happened at sea, to the contracts the record holds: a ship studied in a survey's crown's waters is met by her
   * act where my ship sails (`ship` her entry), then asked for the survey due soonest; a cask of a wreck for its
   * salvage. A ship ended is the fights' own count.
   * @param {any} ev
   */
  function event(ev) {
    const mine = L.contracts().filter(heldOne).sort((/** @type {any} */ a, /** @type {any} */ b) => a.until - b.until);
    if (ev?.type === 'study' && Number.isFinite(ev.seed)) {
      const c = mine.find((/** @type {any} */ x) => x.kind === 'survey' && x.crown === ev.crown && !(x.seen ?? []).includes(ev.seed >>> 0));
      if (!c) return;
      (c.seen ??= []).push(ev.seed >>> 0);
      void seaMeetOf(ev.ship)
        .then((m) => (m?.ok ? ask('taskStudy', { o: c.id, s: ev.seed >>> 0 }) : { ok: false, text: m?.text ?? '' }))
        .then((r) => said(c, r));
    }
    if (ev?.type === 'haul') {
      const c = mine.find((/** @type {any} */ x) => x.kind === 'salvage' && x.id === ev.site);
      if (c) void ask('taskHaul', { o: c.id }).then((r) => said(c, r));
    }
  }

  /** The clock's step: each contract the record holds shows its count, and each the record has paid ends here. */
  function tick() {
    for (const c of L.contracts()) {
      const row = heldOne(c) ? seaTaskOf(actEntity(), c.id) : null;
      if (!row) continue;
      c.done = row[4];
      if (row[5] === TASK_STATE.paid) deps.ended?.(L.contractEvent({ type: 'settled', id: c.id }));
    }
  }

  /** Contract `c` off the ledger unpaid (given up, out of its term, its quarry gone): the record lets it go. @param {any} c */
  function dropped(c) {
    if (heldOne(c)) void ask('taskDrop', { o: c.id });
  }

  return { held: () => yardHeld(), take, event, tick, dropped };
}
