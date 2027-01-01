// The dungeon host's wiring of its room's layout (scenes/hostLayout.js) as source, for the tests that mount a slice of
// scenes/dungeonContext.js: with it stand `clearSurplus`, `dropSurplus`, `followHostLayout`, `surplusRecord` and
// `_surplus`, over the mounted state's own foes.
import assert from 'node:assert/strict';
import { createHostLayout } from '../src/scenes/hostLayout.js';

/** What a mounted state needs beside its own foes: the module, and packs that never grow. */
export const HOST_LAYOUT_STATE = Object.freeze({
  createHostLayout,
  _packs: Object.freeze({ companions: () => [], standing: 0 }),
});

/** The wiring's own lines out of `host`, the dungeon context's source. */
export function hostLayoutSource(host) {
  const wiring = /const _hostLayout = createHostLayout\(\{[\s\S]*?\n {2}\}\);\s*const \{[^}]*\} = _hostLayout;/.exec(
    host,
  );
  assert.ok(wiring, "the dungeon context wires its room's layout");
  return wiring[0];
}
