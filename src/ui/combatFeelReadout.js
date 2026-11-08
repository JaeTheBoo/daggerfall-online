// The `?perf=combat` readout: the combat feel's measures (net/combatFeel.js) in a few short lines at the screen's top
// left, each p50/p95/p99, redrawn once a second. It reads only what the feel kept, so a redraw costs a sort or two.

/** How often the readout is redrawn. */
export const READOUT_EVERY_MS = 1000;

const shown = (/** @type {number | null} */ value) =>
  value == null ? '-' : value >= 10 ? String(Math.round(value)) : value.toFixed(value >= 1 ? 1 : 2);
const spread = (/** @type {{ n: number, p50: number | null, p95: number | null, p99: number | null }} */ one) =>
  one.n ? `${shown(one.p50)}/${shown(one.p95)}/${shown(one.p99)}` : '-';

/** The readout's lines for a snapshot of the feel. Pure. */
export function combatFeelText(/** @type {any} */ snap) {
  const measures = snap.measures;
  const counts = snap.counts;
  return [
    `combat ${snap.windowS} s, ${snap.served ? 'server' : 'room host'}${snap.fighting ? ', fighting' : ''}`,
    `round trip ${spread(measures.roundTrip)} ms`,
    `blow ${spread(measures.blow)} ms (${measures.blow.n}, ${counts.unanswered} unanswered)`,
    `shot ${spread(measures.shot)}  cast ${spread(measures.cast)} ms`,
    `take ${spread(measures.take)} ms (${measures.take.n}, ${counts.takesRefused} refused)`,
    `foe blow ${spread(measures.foeBlow)} ms (${measures.foeBlow.n})`,
    `foes every ${spread(measures.foeGap)} ms`,
    `snap ${spread(measures.snap)} m (${counts.snapsFar} far)`,
    `fixes ${counts.fixes} (${counts.fixesPerMinute}/min, ${spread(measures.fix)} m)  cuts ${counts.cuts}`,
    `frame ${shown(measures.frame.p50)} ms, 1% ${shown(measures.frame.p99)} ms`,
  ].join('\n');
}

/**
 * Shows the readout over the page and redraws it every READOUT_EVERY_MS from `read()`, a snapshot of the feel.
 * Answers its dispose.
 * @param {() => any} read
 */
export function mountCombatFeelReadout(read, { doc = globalThis.document, every = READOUT_EVERY_MS } = {}) {
  if (!doc?.body) return () => {};
  const box = doc.createElement('div');
  box.id = 'combat-feel';
  box.style.cssText =
    'position:fixed;top:calc(8px + env(safe-area-inset-top, 0px));left:calc(8px + env(safe-area-inset-left, 0px));z-index:9;' +
    'padding:4px 8px;border-radius:8px;font:600 12px/1.3 ui-monospace,Menlo,Consolas,monospace;color:#e9e4d9;' +
    'background:rgba(14,16,19,.65);pointer-events:none;white-space:pre;max-width:calc(100vw - 16px);overflow:hidden';
  doc.body.appendChild(box);
  const draw = () => {
    box.textContent = combatFeelText(read());
  };
  draw();
  const timer = setInterval(draw, every);
  return () => {
    clearInterval(timer);
    box.remove();
  };
}
