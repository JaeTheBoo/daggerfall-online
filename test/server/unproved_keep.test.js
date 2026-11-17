// What nothing proves, kept where the setting says so (UNPROVED `keep`: src/net/realm/handOverLaw.js unprovedKeptOf,
// server/src/characterHome.js `_pack` and `_packed`), played through a real home with `claims` on. A found stack and a
// found piece no list, grant or quest of the server gave are taken in, marked as the page's word, and the log names
// each with the reason its rule would refuse it. A save's forged, copied and edited pieces stand the same way. Gold is
// held as ever, a piece past the game's bounds is refused as ever, and what was kept is not handed on: its sale's gold
// is marked, and the hand-over gate refuses the piece itself. With the setting unset every one is refused, as before.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../src/characters/weapons.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { itemWorth } from '../../src/systems/item/itemLaw.js';
import { countGold } from '../../src/net/realm/homeChange.js';
import { heldOf } from '../../src/net/realm/heldClock.js';
import { stacks, stackKeyOf, keptWhy } from '../../src/net/realm/pieceBook.js';
import { questKeyOf } from '../../src/net/realm/questBook.js';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { handOverGate, unprovedKeptOf } from '../../src/net/realm/handOverLaw.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const sword = (/** @type {string | null} */ uid = null, more = {}) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1, ...(uid ? { uid } : {}), ...more });
const arrows = (/** @type {number} */ n) => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, stackCount: n });
const singles = (/** @type {any} */ save) => save.items.filter((/** @type {any} */ it) => !stacks(it) && it.group !== 'Currency');
const gold = (/** @type {any} */ save) => countGold(save).c + countGold(save).p;
const book = (/** @type {any} */ A) => /** @type {any} */ (heldOf(A.home.held.heldClock))?.pb ?? {};

/** A home with `claims` on that keeps what nothing proves, and every line it logs. @param {any} t @param {any} save */
async function keeper(t, save) {
  const A = await standHome('on', save);
  A.env.UNPROVED = 'keep';
  /** @type {string[]} */
  const lines = [];
  t.mock.method(console, 'log', (/** @type {unknown[]} */ ...a) => lines.push(a.join(' ')));
  return { ...A, lines };
}

test('unproved kept: the setting reads `keep` alone', () => {
  assert.deepEqual([{ UNPROVED: 'keep' }, { UNPROVED: 'refuse' }, { UNPROVED: 'on' }, {}, null].map(unprovedKeptOf), [true, false, false, false, false]);
});

test('unproved kept: arrows and a sword no source gave are kept, marked and named in the log with the reason; unset, both are refused (mutants: the arrival held, the reason unsaid)', async (t) => {
  const frame = { t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: sword() }, { i: U(2), k: 'find', it: arrows(1), n: 14 }] };
  const strict = await standHome('on', { items: [] });
  await strict.send(frame);
  assert.deepEqual(strict.ws.last('packed').rs, [{ i: U(1), no: 'source' }, { i: U(2), most: 0, no: 'source' }], 'unset: refused (guard)');

  const A = await keeper(t, { items: [] });
  await A.send(frame);
  const rs = A.ws.last('packed').rs;
  assert.match(rs[0].uid, /^[0-9a-f]{16}$/, 'the sword is his under an id the home minted');
  assert.deepEqual([rs[0].no, rs[1]], [undefined, { i: U(2), most: 14 }], 'and all fourteen arrows');
  assert.deepEqual(A.home.held.flags, { 'log-item-find': 2 }, 'counted as watched, not as refused');
  assert.deepEqual([book(A).un, book(A).uc], [[rs[0].uid], { [stackKeyOf(arrows(1))]: 14 }], 'each marked as the page\'s word');
  const said = A.lines.find((l) => l.includes(' keep kept unproved: '));
  assert.ok(said, `the reader's line: ${A.lines.join(' | ')}`);
  assert.match(said, /Weapons #\d+ \(find off no list\): no grant, list, stock or quest of the server gave it; Weapons #\d+ x14 \(find off no list\): no grant/);
  // the next save holds them, and no rule sets them back
  const save = await A.checkpoint({ ...A.kept(), items: [sword(rs[0].uid), arrows(14)] });
  assert.deepEqual(save.items.filter((/** @type {any} */ it) => it.group === 'Weapons').map((/** @type {any} */ it) => it.uid ?? it.stackCount), [rs[0].uid, 14]);
  assert.deepEqual(A.home.held.flags, { 'log-item-find': 2 }, 'nothing more said');
});

test('unproved kept: a save\'s forged piece, copy, edited piece and risen stack stand, marked and named with each rule\'s reason; a piece past the game\'s bounds is refused as ever (mutants: the save settled strictly; the bounds unheld at the save)', async (t) => {
  const A = await keeper(t, { items: [sword(), arrows(20)] });
  const held = A.kept();
  const mine = singles(held)[0];
  const save = await A.checkpoint({ ...held, items: [{ ...mine, material: 9 }, { ...mine }, sword(U(66)), arrows(20), arrows(980)] });
  assert.deepEqual(save.items.filter((/** @type {any} */ it) => it.group === 'Weapons').map((/** @type {any} */ it) => (stacks(it) ? it.stackCount : it.material)), [9, 6, 6, 20, 980], 'all five stand as the page told them');
  assert.deepEqual(A.home.held.flags, { 'log-item-power': 1, 'log-item-copy': 1, 'log-item-piece': 1, 'log-item-stack': 1 });
  assert.equal(A.ws.frames.filter((/** @type {any} */ f) => f.t === 'own' && (f.x || f.b)).length, 0, 'the page is told to give nothing up');
  const these = A.lines.find((l) => l.includes(' keep save these: '));
  assert.ok(these, A.lines.join(' | '));
  for (const k of ['power', 'copy', 'piece', 'stack']) assert.ok(these.includes(`${k}: ${keptWhy(k)}`), `${k} is explained`);
  assert.match(these, /power Weapons #\d+, copy Weapons #\d+, piece Weapons #\d+, stack Weapons #\d+ x980/);
  assert.equal(book(A).un.length, 3, 'the edited piece, the copy under its new id and the forged one are marked');
  // an arrival past the game's bounds: the law's refusal is no source's
  await A.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: sword(null, { material: 99 }) }] });
  assert.deepEqual(A.ws.last('packed').rs, [{ i: U(1), no: 'law' }]);
  // and written straight into a save, such a piece is dropped and the page told to give it up
  const next = await A.checkpoint({ ...save, items: [...save.items, sword(U(67), { material: 99 })] });
  assert.equal(next.items.some((/** @type {any} */ it) => it.uid === U(67)), false, 'not in the save');
  assert.deepEqual(A.ws.frames.filter((/** @type {any} */ f) => f.t === 'own' && f.x).at(-1)?.x, [U(67)]);
});

test('unproved kept: gold is held as ever, and what was kept is not handed on (mutants: the purse watched too)', async (t) => {
  const A = await keeper(t, { items: [], goldPieces: 100 });
  // a purse written higher and a claim from no source: cut and unpaid, as where the setting is unset
  assert.equal(gold(await A.checkpoint({ ...A.kept(), goldPieces: 5_100 })), 100);
  assert.equal(A.home.held.flags?.purse, 1);
  await A.send({ t: 'gain', q: 1, cs: [{ i: U(9), k: 'misc', c: 30 }] });
  assert.deepEqual(A.ws.last('gained').rs, [{ i: U(9), c: 0, why: 'cap' }]);
  // a sword kept on the page's word may not leave for another player
  await A.send({ t: 'pack', q: 2, as: [{ i: U(1), k: 'find', it: sword() }] });
  const uid = A.ws.last('packed').rs[0].uid;
  const with1 = await A.checkpoint({ ...A.kept(), items: [sword(uid)] });
  const gate = handOverGate(with1);
  assert.equal(gate?.({ ...with1, items: [] }), 'piece-unproved', 'the hand-over gate refuses it');
  // sold at a counter, its gold is paid and marked, so that gold is not handed on either
  const worth = itemWorth(sword(uid));
  await A.send({ t: 'pack', q: 3, of: [{ uid, sold: 1 }] });
  await A.send({ t: 'gain', q: 4, cs: [{ i: U(2), k: 'sale', c: worth }] });
  assert.deepEqual(A.ws.last('gained').rs, [{ i: U(2), c: worth }]);
  assert.equal(/** @type {any} */ (heldOf(A.home.held.heldClock))?.cb?.ov, worth, 'every coin of the sale is marked');
});

test('unproved kept: the letter of a quest the home never took is kept and named as from a quest; unset, it is refused', async (t) => {
  const letter = { group: 'UselessItems2', templateIndex: 279, material: 0, stackCount: 1, name: 'Parchment', message: 1040, maxCondition: 1, currentCondition: 1, questKey: questKeyOf('_STARTIB', 0, '_letter_') };
  const frame = { t: 'pack', q: 1, as: [{ i: U(1), k: 'quest', it: letter }] };
  const strict = await standHome('on', { items: [] });
  await strict.send(frame);
  assert.equal(strict.ws.last('packed').rs[0].no, 'source', 'unset: refused (guard)');
  const A = await keeper(t, { items: [] });
  await A.send(frame);
  const r = A.ws.last('packed').rs[0];
  assert.deepEqual([r.no, /^[0-9a-f]{16}$/.test(r.uid ?? '')], [undefined, true], JSON.stringify(r));
  assert.match(A.lines.find((l) => l.includes(' keep kept unproved: ')) ?? '', /Parchment #279 \(quest off no list\): no grant, list, stock or quest of the server gave it/);
  const save = await A.checkpoint({ ...A.kept(), items: [{ ...letter, uid: r.uid }] });
  assert.equal(save.items.some((/** @type {any} */ it) => it.uid === r.uid && it.message === 1040), true, 'the letter stands in the save, readable');
});

test('unproved kept: a piece under the key of a quest taken that is not the piece the judge minted is kept as the page told it; unset, it is refused (mutants: the wait of a quest left standing)', async (t) => {
  const judgeCtx = await judgeSetup({ arena2: process.env.ARENA2_PATH });
  const judged = (/** @type {any} */ env) => Object.assign(env, { GS_JUDGE_KEY: 'k'.repeat(40), JUDGE: { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), judgeCtx).body) } });
  const played = async (/** @type {any} */ A) => {
    judged(A.env);
    await A.send({ t: 'quest', q: 1, k: 'take', s: 'M0B00Y16', n: 0, f: 0, rp: 1000 });
    const { items } = A.ws.last('quested');
    await A.send({ t: 'pack', q: 2, as: [{ i: U(8), k: 'quest', it: { ...items._magic_, uid: undefined, value: 999_999, questKey: questKeyOf('M0B00Y16', 0, '_magic_') } }] });
    return A.ws.last('packed').rs[0];
  };
  assert.equal((await played(await standHome('on', { items: [] }))).no, 'source', 'unset: refused (guard)');
  const A = await keeper(t, { items: [] });
  const r = await played(A);
  assert.deepEqual([r.no, /^[0-9a-f]{16}$/.test(r.uid ?? '')], [undefined, true], JSON.stringify(r));
  assert.ok(A.lines.some((l) => l.includes(' keep kept unproved: ') && l.includes('(quest off no list)')), A.lines.join(' | '));
});
