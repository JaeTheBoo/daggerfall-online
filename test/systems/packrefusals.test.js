// A piece the home takes back out of the pack is told to the player in one plain line (src/systems/packRefusals.js,
// packWatch.js): the first piece by its name, how many more went, and why. Over the real home, then line by line.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../src/characters/weapons.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { setPackHome, packRead } from '../../src/systems/packWatch.js';
import { refusedLine, REFUSED_WHY } from '../../src/systems/packRefusals.js';
import { registerPresenter, _resetNotifyForTests } from '../../src/systems/notify.js';
import { stringBreach } from '../../tools/plainText.mjs';
import { standHome } from '../homeHarness.mjs';

const sword = (more = {}) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1, ...more });
const arrows = (/** @type {number} */ n) => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, stackCount: n });

/** A home and a page over it, and the HUD lines the page speaks. */
async function stood(/** @type {string} */ claims) {
  const H = await standHome(claims, { items: [sword(), arrows(20)] });
  const save = JSON.parse(H.home.held.save);
  const entity = { items: structuredClone(save.items), wagonItems: [], bagItems: [], goldPieces: save.goldPieces };
  let q = 0;
  const session = {
    pack: async (/** @type {any} */ asks) => {
      const at = ++q;
      await H.send({ t: 'pack', q: at, ...asks });
      const f = H.ws.frames.find((g) => g.t === 'packed' && g.q === at);
      return f?.ok ? { ok: true, rs: f.rs ?? [], us: f.us ?? [], ws: f.ws ?? [] } : { ok: false, why: f?.why ?? 'timeout' };
    },
  };
  /** @type {string[]} */
  const lines = [];
  _resetNotifyForTests();
  registerPresenter({ hudText: (text) => (lines.push(text), true) });
  setPackHome(session, entity, { later: () => {} });
  return { ...H, entity, lines };
}

test('pack refusals: a piece the law refuses leaves the pack with a line that names it and says why', async () => {
  const { entity, lines, home } = await stood('on');
  entity.items.push(sword({ currentCondition: 500 }));
  assert.equal(await packRead(), 1);
  assert.equal(entity.items.length, 2, 'the piece is gone');
  assert.deepEqual(home.held.flags, { 'item-law': 1 });
  assert.deepEqual(lines, [`The server took back Adamantium Longsword. ${REFUSED_WHY.law}`]);
  assert.equal(await packRead(), 0);
  assert.equal(lines.length, 1, 'said once');
});

test('pack refusals: two pieces in one answer are one line; a stack held down names how many left; nothing taken says nothing', async () => {
  const { entity, lines } = await stood('on');
  entity.items.push(sword({ material: 9 }));
  entity.items[1].stackCount = 35;
  assert.equal(await packRead(), 2);
  assert.equal(lines.length, 1, 'one line for the answer');
  assert.match(lines[0], /^The server took back (Daedric Longsword|Arrow \(15\)) and one more piece\. /);
  assert.ok(lines[0].endsWith(REFUSED_WHY.source));
  // where the home only watches, the pieces stand and nothing is said
  const watched = await stood('log');
  watched.entity.items.push(sword({ material: 9 }));
  await packRead();
  assert.equal(watched.entity.items.length, 3);
  assert.deepEqual(watched.lines, []);
});

test('pack refusals: every reason reads plainly, a stack names its count, an unknown reason reads as an unknown source', () => {
  for (const [no, why] of Object.entries(REFUSED_WHY)) {
    const line = refusedLine([{ it: sword(), n: 1, no }]);
    assert.equal(line, `The server took back Adamantium Longsword. ${why}`);
    assert.equal(stringBreach(line), null, line);
  }
  assert.equal(refusedLine([{ it: arrows(1), n: 12, no: 'gone' }]), `The server took back Arrow (12). ${REFUSED_WHY.gone}`);
  assert.equal(refusedLine([{ it: sword(), n: 1, no: 'kind' }]), `The server took back Adamantium Longsword. ${REFUSED_WHY.source}`);
  assert.equal(refusedLine([{ it: sword(), n: 1, no: 'law' }, { it: sword(), n: 1, no: 'law' }, { it: arrows(1), n: 3, no: 'gone' }]), `The server took back Adamantium Longsword and 2 more pieces. ${REFUSED_WHY.law}`);
  assert.equal(refusedLine([{ it: { group: 'Weapons', templateIndex: 9999 }, n: 1, no: 'law' }]).startsWith('The server took back '), true);
  assert.equal(refusedLine([{ it: null, n: 1, no: 'law' }]), `The server took back a piece. ${REFUSED_WHY.law}`);
  assert.equal(refusedLine([]), '');
  assert.equal(refusedLine([{ it: sword(), n: 0, no: 'law' }]), '');
});
