// The wizard's window: chargenSession.js createChargenWindow (withLevelingChoice's questions after the wizard and
// classicChargenWindow's fire-once door), driven over a stub flow with the switches set through modSettings.
import { rulessCases } from './cases.mjs';

const { createChargenWindow } = await import('../../../src/systems/chargenSession.js');
const { setModSetting } = await import('../../../src/systems/modSettings.js');
const { ORL_VENDOR } = await import('../../../src/systems/oblivionLeveling.js');
const { LEGACY_MOD } = await import('../../../src/systems/legacy/family.js');
const { STARTS, BAY_START } = await import('../../../src/systems/starts/starts.js');

const { add, write } = rulessCases();
// the ops: a key to the wizard (Enter finishes it, Escape cancels), a prompt's answer, a dispose
const SCRIPTS = [
  [['key', 'Enter'], ['answer', 'a1'], ['answer', 'a2'], ['answer', 'a3'], ['key', 'Enter']],
  [['key', 'Escape'], ['key', 'Enter'], ['answer', 'x']],
  [['key', 'Enter'], ['dispose']],
  [['answer', 'early'], ['key', 'Enter'], ['key', 'Enter'], ['answer', 'b1'], ['dispose'], ['answer', 'late']],
  [['key', 'KeyQ'], ['key', 'Enter'], ['answer', 'c1'], ['key', 'Escape'], ['answer', 'c2'], ['answer', 'c3']],
];
for (const orl of [false, true]) for (const legacy of [false, true]) for (const start of [false, true]) for (const [si, script] of SCRIPTS.entries()) {
  setModSetting(ORL_VENDOR, 'Enabled', orl);
  setModSetting(LEGACY_MOD, 'Enabled', legacy);
  const flow = {
    done: false, cancelled: false,
    input(a) { if (a === 'confirm') this.done = true; if (a === 'back') this.cancelled = true; },
    result() { return { name: 'Hero', careerIndex: 3 }; },
  };
  const events = [];
  const win = createChargenWindow(flow, {
    onDone: (r) => events.push(['done', r]),
    onCancel: () => events.push(['cancel']),
    startChoice: start ? { open: (s) => s !== BAY_START, why: () => '' } : null,
  });
  const trace = [];
  for (const op of script) {
    const before = events.length;
    const p = win.levelingPrompt;
    if (op[0] === 'key') win.input(op[1]);
    else if (op[0] === 'answer') p?.answer(op[1]);
    else if (op[0] === 'dispose') win.dispose?.();
    const asked = win.levelingPrompt;
    trace.push([events.slice(before), asked ? (asked === p ? 'same' : 'next') : null, !!win.done]);
  }
  add('window', [{ orl, legacy, start, online: false, starts: STARTS.length > 1 }, script], trace);
}
// a disposed question's default: the screens' defaultId (the first open option), what the window folds on
console.log(`dfo-ruless e_window: ${write('e_window.json')} cases`);
process.exit(0);
