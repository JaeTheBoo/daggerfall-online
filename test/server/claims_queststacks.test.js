// A quest's stack packed before its steps, where the home holds the rules (claims on), over the real vault and the
// real judge: the giant's quest (M0B00Y16), its take given a stack of potions minted beside the giant's reward. The
// stack leaves the page with the reason it is kept, and comes back as the home's change the moment the game server
// tells the kill: laid in the save as the take minted it, never more than it minted, never on the page's word.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { questBookHeld, clockQuested } from '../../server/src/homeQuests.js';
import { changeValid } from '../../src/net/realm/homeChange.js';
import { piecesLaidIn } from '../../src/net/realm/questKeptPieces.js';
import { questKeyOf } from '../../src/net/realm/questBook.js';
import { printOf } from '../../src/net/realm/pieceBook.js';
import { POTION_RECIPES, potionRecipeKey } from '../../src/systems/potionRecipes.js';
import { TEMPLATES } from '../../src/systems/item/itemKinds.js';
import { refusedLine } from '../../src/systems/packRefusals.js';
import { standHome } from '../homeHarness.mjs';

const judgeCtx = await judgeSetup({ arena2: process.env.ARENA2_PATH });
const withJudge = (/** @type {any} */ env) =>
  Object.assign(env, {
    GS_JUDGE_KEY: 'k'.repeat(40),
    JUDGE: { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), judgeCtx).body) },
  });
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const S = 'M0B00Y16';
const GIANT = 16;
const FEED = 'f'.repeat(16);
const HEALING = potionRecipeKey(POTION_RECIPES.find((r) => r.name === 'healing').ingredients);

async function stood(/** @type {string} */ mode = 'on') {
  const H = await standHome(mode, { goldPieces: 100, items: [] });
  withJudge(H.env);
  let q = 0;
  let s = 0;
  const n = questBookHeld(H.home.held)?.n ?? 0;
  await H.send({ t: 'quest', q: ++q, k: 'take', s: S, n, f: 0, rp: 1000 });
  assert.equal(H.ws.last('quested').ok, true);
  // the take is given three potions under its own symbol, held to the giant's steps
  const pot = (/** @type {number} */ c, more = {}) => ({ group: 'UselessItems1', templateIndex: TEMPLATES.Glass_Bottle, stackCount: c, potionRecipeKey: HEALING, value: 50, questKey: questKeyOf(S, n, '_pots_'), ...more });
  const book = questBookHeld(H.home.held);
  const take = book.t.find((/** @type {any} */ t) => t.s === S && t.n === n);
  take.p = [...(take.p ?? []), ['_pots_', printOf(pot(1)), 3]];
  if (take.st) take.st._pots_ = take.st._magic_;
  H.home.held.heldClock = clockQuested(H.home.held.heldClock, book);
  const killed = (/** @type {number} */ t) => H.home._events(FEED, [{ s: ++s, ci: H.a.character, k: 'kill', t, l: 9 }]);
  const pack = async (/** @type {any} */ it, /** @type {number} */ c) => {
    await H.send({ t: 'pack', q: ++q, as: [{ i: U(++q), k: 'quest', it, n: c }] });
    return H.ws.last('packed').rs[0];
  };
  const potsIn = (/** @type {any[]} */ items) => items.filter((it) => it?.potionRecipeKey === HEALING).reduce((t, it) => t + (it.stackCount ?? 1), 0);
  const laidTold = () => H.ws.all('own').flatMap((/** @type {any} */ f) => f.a ?? []);
  return { H, pot, killed, pack, potsIn, laidTold };
}

test('quest stacks, an honest page under claims on: kept off the page before the giant, laid and told back on the kill (mutants: left waiting; laid with no steps; not told)', async () => {
  const { H, pot, killed, pack, potsIn, laidTold } = await stood();
  const r = await pack(pot(1), 3);
  assert.deepEqual([r.no, r.most], ['kept', 0], JSON.stringify(r));
  assert.match(refusedLine([{ it: pot(3), n: 3, no: 'kept' }]), /quest step/);
  assert.equal(potsIn(JSON.parse(H.home.held.save).items), 0, 'not the save\'s before its steps');
  // the page held to the answer checkpoints none, and the save stays without them
  await H.checkpoint({ ...H.kept(), items: [] });
  await killed(0);
  assert.equal(potsIn(JSON.parse(H.home.held.save).items), 0, 'not laid with no giant slain');
  await killed(GIANT);
  assert.equal(potsIn(JSON.parse(H.home.held.save).items), 3);
  // a kill may drop sheet music on the home's own dice, told after the quest's change: read the change with the stack
  const told = H.ws
    .all('own')
    .findLast((/** @type {any} */ frame) => (frame.a ?? []).some((/** @type {any} */ it) => it?.potionRecipeKey === HEALING));
  assert.ok(told && changeValid(told), 'a change the page places');
  const page = { items: [] };
  assert.equal(piecesLaidIn(page, told), 1);
  assert.equal(potsIn(page.items), 3);
  assert.equal(page.items[0].potent, undefined, 'as the take minted it');
  const save = await H.checkpoint({ ...H.kept(), items: page.items });
  assert.equal(potsIn(save.items), 3);
  assert.equal(laidTold().length, 1);
});

test('quest stacks, a cheating page under claims on: more than minted, a Potent copy, the stack saved early (mutants: the count not held to the mint; the print not checked)', async () => {
  const { H, pot, killed, pack, potsIn } = await stood();
  // a Potent copy under the take's key is no piece its judge minted
  const forged = await pack(pot(1, { potent: 25, value: 999 }), 3);
  assert.equal(forged.no, 'source');
  assert.equal(forged.most, 0);
  // five asked where three were minted: three are kept
  const r = await pack(pot(1), 5);
  assert.equal(r.no, 'kept');
  // the save the page keeps before the steps holds none of them
  const early = await H.checkpoint({ ...H.kept(), items: [pot(5)] });
  assert.equal(potsIn(early.items), 0);
  await killed(GIANT);
  assert.equal(potsIn(JSON.parse(H.home.held.save).items), 3);
  assert.equal(JSON.parse(H.home.held.save).items.find((/** @type {any} */ x) => x.potionRecipeKey === HEALING).potent, undefined);
});

test('quest stacks, claims log: a stack before its steps is not kept', async () => {
  const { H, pot, pack } = await stood('log');
  const r = await pack(pot(1), 3);
  assert.notEqual(r.no, 'kept');
  assert.equal((questBookHeld(H.home.held)?.t ?? []).some((/** @type {any} */ t) => t.ks?.length), false);
});
