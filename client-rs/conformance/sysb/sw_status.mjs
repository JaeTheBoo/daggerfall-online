// The live status readout (crates/dfo-sysb/src/sw/status_readout.rs): statusReadout.js driven by a script of holds,
// forgets, closes and actions, with stub boxes recording their closes and the hosts' drops.
import * as sr from '../../../src/systems/statusReadout.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const log = [];
const boxes = [1, 2, 3].map((id) => ({ id, input() { log.push(['input', id]); sr.forgetStatusReadout(this); } }));
const drop = (b) => log.push(['drop', b.id]);
const steps = [
  ['up'], ['act', 'Inventory'], ['hold', 0, true], ['up'], ['act', 'MoveForward'], ['up'], ['act', 'Inventory'], ['up'],
  ['hold', 1, false], ['act', 'Escape'], ['hold', 2, true], ['forget', 0], ['up'], ['forget', 2], ['up'], ['close'],
  ['hold', 0, true], ['close'], ['close'], ['hold', 1, true], ['act', 'ToggleConsole'], ['act', 'QuickLoad'],
];
const out = [];
for (const [k, a, b] of steps) {
  log.length = 0;
  let r = null;
  if (k === 'up') r = sr.statusReadoutUp();
  else if (k === 'act') r = sr.statusReadoutTakesAction(a);
  else if (k === 'hold') sr.holdStatusReadout(boxes[a], b ? drop : null);
  else if (k === 'forget') sr.forgetStatusReadout(boxes[a]);
  else r = sr.closeStatusReadout();
  out.push([r, [...log]]);
}
c.add('script', [steps], out);
sr._resetStatusReadout();
c.add('hint', [null], sr.statusReadoutHint());
console.log(`sysb sw_status: ${c.write('sw_status.json')} cases`);
