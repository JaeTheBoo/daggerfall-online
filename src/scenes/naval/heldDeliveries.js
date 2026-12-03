// @ts-check
// The harbour office's deliveries where the server holds the fleet (scenes/seaHeld.js, systems/naval/seaActs.js). A
// cargo taken off the board is booked by its act at that port before the ledger holds it; the ledger's contract names
// no boat of its own (`held:<id>`), so no berth or wreck of the page's ends it alone. A berth at its port in the boat
// that took it hands it over by the act, which pays it or keeps it until the seat is by the port; the record's paid
// row ends it on the page with no coin of the page's. A wreck, a term run out or a contract given up drops it.
import { seaHeld, jobTakeHeld, jobDoneHeld, jobDropHeld, jobState } from '../seaHeld.js';
import { takeContract } from '../../systems/naval/harbourBoard.js';
import { t } from '../../systems/textManager.js';
import { createHeldTasks } from './heldTasks.js';

/** The longest a refused hand-over waits before the next berth asks it again (ms); the first wait is HAND_WAIT_MS. */
const HAND_WAIT_MS = 2_000;
const HAND_WAIT_MOST_MS = 60_000;

/**
 * deps = { ledger, now() minutes, mid(text, s), days(n) words, ended(r) said as the ledger's contract event's answer
 * is, with no coin paid by the page }.
 * @param {any} deps
 */
export function createHeldDeliveries(deps) {
  const L = deps.ledger;
  /** The board's other contracts the record holds: their own acts. */
  const tasks = createHeldTasks(deps);
  /** Hand-overs on their way, and each refused one's next ask (ms) and wait. @type {Map<string, { at: number, wait: number }>} */
  const waits = new Map();
  const asking = new Set();

  /** Whether contract `c` is a delivery the record holds. @param {any} c */
  const heldOne = (c) => c?.kind === 'delivery' && c.held != null && typeof c.boat === 'string';
  /** Contract `c` ended on the page as its berth at its port ends it: the record paid it. @param {any} c */
  const ended = (c) => deps.ended?.(L.contractEvent({ type: 'berth', port: c.to?.key, boat: c.boat }));

  /** What the player reads when the harbour office kept the cargo back. */
  const refusedText = () => t('naval.delivery.refused', 'The harbormaster will not give it to you.');
  /** Offer `o` taken by the act, a delivery into `boat`'s hold: `{ ok, text }`. @param {any} o @param {any} boat */
  async function take(o, boat) {
    if (o.kind !== 'delivery') return tasks.take(o);
    const r = await jobTakeHeld(o.id, o.to.key, o.pay);
    if (!r.ok) return { ok: false, text: r.text || refusedText() };
    const c = takeContract(o, { now: Math.floor(Number(deps.now?.()) || 0), boat: `held:${o.id}` });
    c.held = boat.uid;
    if (!L.holdContract(c)) {
      void jobDropHeld(o.id);
      return { ok: false, text: refusedText() };
    }
    return { ok: true, text: t('naval.delivery.stowed', 'The cargo is stowed in your hold. {days} to {port}.', { days: deps.days?.(o.days) ?? o.days, port: o.to.name }) };
  }

  /** Contract `c` handed over by the act: ended when the record pays it, kept, or asked again at a later berth. @param {any} c */
  async function handOver(c) {
    asking.add(c.id);
    const r = await jobDoneHeld(c.id).finally(() => asking.delete(c.id));
    const state = jobState(c.id);
    if (r.ok && state === 2) return ended(c);
    if (r.ok) return deps.mid?.(r.text, 5);
    if (state === null && r.text) return deps.mid?.(r.text, 5);
    const w = waits.get(c.id)?.wait ?? HAND_WAIT_MS / 2;
    const wait = Math.min(HAND_WAIT_MOST_MS, w * 2);
    waits.set(c.id, { at: Date.now() + wait, wait });
  }

  /**
   * What happened at sea, to the deliveries the record holds: a berth at a cargo's port in its boat hands it over, a
   * wreck of its boat drops it. @param {any} ev
   */
  function event(ev) {
    tasks.event(ev);
    for (const c of L.contracts()) {
      if (!heldOne(c) || c.held !== ev?.boat) continue;
      if (ev.type === 'wrecked') {
        deps.ended?.(L.contractEvent({ type: 'wrecked', boat: c.boat }));
        void jobDropHeld(c.id);
      }
      if (ev.type !== 'berth' || ev.port !== c.to?.key || asking.has(c.id)) continue;
      if (jobState(c.id) === 1 || (waits.get(c.id)?.at ?? 0) > Date.now()) continue;
      void handOver(c);
    }
  }

  /** The clock's step: each delivery the record has paid since (a kept one, at the seat by its port) ended here. */
  function tick() {
    tasks.tick();
    for (const c of L.contracts()) if (heldOne(c) && jobState(c.id) === 2 && !asking.has(c.id)) ended(c);
  }

  /** Contract `c` off the ledger unpaid (given up, out of its term): the record lets it go. @param {any} c */
  function dropped(c) {
    tasks.dropped(c);
    if (heldOne(c)) void jobDropHeld(c.id);
  }

  return { held: () => seaHeld(), take, event, tick, dropped };
}
