// The lockpick window on a three-pin lock (lock 6, seed 1234): pin 1 set, pin 0 half lifted, the pick under pin 0.
// The machine's tick is held so the still frame does not move.
import { plusHost } from './desk-plus.js';
import { mountLockpickWindow } from '/src/ui/lockpickWindow.js';
import { createLockpickAct } from '/src/systems/lockpick/lockpickAct.js';

export async function mount() {
  const host = plusHost();
  const act = createLockpickAct({ lock: 6, chance: 50, seed: 1234, skill: 40, rng: () => 0.5 });
  Object.assign(act.state.pins[0], { phase: 'rise', y: 0.5 });
  Object.assign(act.state.pins[1], { phase: 'set', y: 1 });
  act.state.next = 1;
  const held = new Proxy(act, { get: (t, k) => (k === 'tick' ? () => {} : t[k]) });
  mountLockpickWindow(host, { act: held, what: 'door', difficulty: 'Hard', picks: () => 3, skill: 40, seed: 1234 });
  await document.fonts?.ready;
}
