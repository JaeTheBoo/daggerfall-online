// The pieces a character owns at its home (server/src/characterHome.js `_pack`, `_packed`; src/net/realm/
// pieceBook.js): an arrival is answered at once, and a save is kept to what the home holds. Over the real vault and
// account service, with the home's object state and socket faked.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../src/characters/weapons.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { stacks } from '../../src/net/realm/pieceBook.js';
import { ARRIVAL_LATE_MS } from '../../server/src/characterHome.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const sword = (/** @type {string | null} */ uid = null, more = {}) => ({
  group: 'Weapons',
  templateIndex: WEAPONS.Longsword,
  material: 6,
  currentCondition: 100,
  maxCondition: 100,
  stackCount: 1,
  ...(uid ? { uid } : {}),
  ...more,
});
const arrows = (/** @type {number} */ n) => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, stackCount: n });
const singles = (/** @type {any} */ save) => save.items.filter((it) => !stacks(it) && it.group !== 'Currency');

test('home pieces: the save a page is handed has an id on every single piece, and with the setting unset nothing is asked or kept', async () => {
  const on = await standHome('on', { items: [sword(), sword(), arrows(20)] });
  const got = singles(on.kept());
  assert.equal(got.length, 2);
  assert.ok(got.every((it) => /^[0-9a-f]{16}$/.test(it.uid)) && got[0].uid !== got[1].uid, 'each its own');
  const off = await standHome(null, { items: [sword()] });
  assert.equal(singles(off.kept())[0].uid, undefined, 'untouched');
  await off.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: sword() }] });
  assert.deepEqual(off.ws.last('packed'), { t: 'packed', q: 1, ok: false, why: 'off' });
  const save = await off.checkpoint({ ...off.kept(), items: [sword(), sword(U(9))] });
  assert.equal(save.items.length, 2, 'the page\'s word, as before');
});

test('home pieces: where the rules are held, an arrival the home cannot prove waits for its proof, then is refused in one small write', async () => {
  const { home, ws, sendOnce, state } = await standHome('on', { items: [sword()] });
  const mine = singles(JSON.parse(home.held.save))[0];
  const text = home.held.save;
  const frame = (q) => ({ t: 'pack', q, as: [{ i: U(1), k: 'find', it: sword() }, { i: U(2), k: 'gs', it: sword(U(77)) }, { i: U(3), k: 'find', it: mine }, { i: U(4), k: 'find', it: arrows(1), n: 500 }] });
  // the first ask: nothing proves three of them yet, and a grant's word may still be on its way
  await sendOnce(frame(1));
  assert.deepEqual(ws.last('packed').rs, [{ i: U(1), no: 'wait' }, { i: U(2), no: 'wait' }, { i: U(3), has: true }, { i: U(4), most: 0, no: 'wait' }]);
  assert.equal(home.held.flags ?? null, null, 'a wait is no rule\'s word');
  // asked again inside the wait: still waiting
  await sendOnce(frame(2));
  assert.deepEqual(ws.last('packed').rs.map((r) => r.no ?? 'has'), ['wait', 'wait', 'has', 'wait']);
  // and once the wait is over: refused
  for (const [k, at] of home.late) home.late.set(k, at - ARRIVAL_LATE_MS);
  const before = state.writes.put;
  await sendOnce(frame(3));
  assert.deepEqual(ws.last('packed').rs, [{ i: U(1), no: 'source' }, { i: U(2), no: 'source' }, { i: U(3), has: true }, { i: U(4), most: 0, no: 'source' }]);
  assert.deepEqual(home.held.flags, { 'item-source': 3 });
  assert.equal(state.writes.put - before, 1);
  assert.equal(home.held.save, text, 'the save is not rewritten');
  // one not asked for four times the wait starts afresh
  for (const [k, at] of home.late) home.late.set(k, at - ARRIVAL_LATE_MS * 4);
  await sendOnce(frame(4));
  assert.deepEqual(ws.last('packed').rs.map((r) => r.no ?? 'has'), ['wait', 'wait', 'has', 'wait']);
});

test('home pieces: a grant the game server tells a moment after the page holds the piece is waited for, where the rules are held and where the home only watches', async () => {
  for (const mode of ['on', 'log']) {
    const { home, ws, sendOnce, checkpoint } = await standHome(mode);
    const frame = (q) => ({ t: 'pack', q, as: [{ i: U(1), k: 'find', it: sword(U(5)) }, { i: U(2), k: 'find', it: arrows(1), n: 30 }] });
    // the page's ask comes first: the piece carries the grant's id, and the home has not heard of it
    await sendOnce(frame(1));
    assert.deepEqual(ws.last('packed').rs, [{ i: U(1), no: 'wait' }, { i: U(2), most: 0, no: 'wait' }], mode);
    // the game server's word, as its feed brings it
    assert.equal(home._granted(home.held, sword(U(5))), true);
    assert.equal(home._granted(home.held, arrows(30)), true);
    // the page asks again a few seconds on: both are the server's, and no rule speaks
    await sendOnce(frame(2));
    assert.deepEqual(ws.last('packed').rs, [{ i: U(1), has: true }, { i: U(2), most: 30 }], mode);
    assert.equal(home.held.flags ?? null, null, `${mode}: nothing counted, nothing refused`);
    assert.equal(home.late.size, 0, 'and nothing waits');
    const save = await checkpoint({ ...JSON.parse(home.held.save), items: [sword(U(5)), arrows(30)] });
    assert.deepEqual(save.items.map((it) => it.uid ?? it.stackCount), [U(5), 30], `${mode}: both stand in the save`);
  }
});

test('home pieces: a piece the game server granted is known before the page asks, and stands in the save', async () => {
  const { home, ws, send, checkpoint } = await standHome('on');
  assert.equal(home._granted(home.held, sword(U(5))), true);
  assert.equal(home._granted(home.held, arrows(30)), true);
  await send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'gs', it: sword(U(5)) }, { i: U(2), k: 'gs', it: arrows(1), n: 30 }] });
  assert.deepEqual(ws.last('packed').rs, [{ i: U(1), has: true }, { i: U(2), most: 30 }]);
  const save = await checkpoint({ ...JSON.parse(home.held.save), items: [sword(U(5), { equipSlot: 4, currentCondition: 60 }), arrows(30)] });
  assert.deepEqual(save.items.map((it) => it.uid ?? it.stackCount), [U(5), 30]);
  assert.equal(home.held.flags ?? null, null, 'no rule spoke');
});

test('home pieces: a save is kept to what the home holds: a forged piece, a copy and an edited one', async () => {
  const { home, ws, checkpoint } = await standHome('on', { items: [sword(), arrows(20)] });
  const held = JSON.parse(home.held.save);
  const mine = singles(held)[0];
  const page = { ...held, items: [{ ...mine, material: 9 }, { ...mine }, sword(U(66)), sword(), arrows(20), arrows(980)] };
  const save = await checkpoint(page);
  assert.deepEqual(save.items.map((it) => [it.uid ?? it.stackCount, it.material ?? 0]), [[mine.uid, 6], [20, 0]], 'the edited piece put back, the rest gone');
  assert.deepEqual(home.held.flags, { 'item-power': 1, 'item-copy': 1, 'item-piece': 1, 'item-stack': 1 });
  const told = ws.frames.filter((f) => f.t === 'own' && (f.x || f.b)).at(-1);
  assert.deepEqual([told.x, told.xs, told.b.map((it) => [it.uid, it.material])], [[U(66)], 1, [[mine.uid, 6]]], 'the page is told what to give up, and that a save\'s settle did it');
  // an honest save after it: the piece worn down and used, the arrows spent
  const next = await checkpoint({ ...save, items: [{ ...save.items[0], currentCondition: 12, equipSlot: 3 }, arrows(4)] });
  assert.deepEqual(next.items.map((it) => it.uid ?? it.stackCount), [mine.uid, 4]);
  assert.deepEqual(home.held.flags, { 'item-power': 1, 'item-copy': 1, 'item-piece': 1, 'item-stack': 1 }, 'nothing more');
});

test('home pieces: where the home only watches, everything is taken in and counted, and a change of power is asked', async () => {
  const { home, ws, send, checkpoint } = await standHome('log', { items: [sword()] });
  const mine = singles(JSON.parse(home.held.save))[0];
  await send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: sword() }], us: [{ i: U(2), it: { ...mine, maxCondition: 150 } }] });
  const r = ws.last('packed');
  assert.match(r.rs[0].uid, /^[0-9a-f]{16}$/);
  assert.deepEqual(r.us, [{ i: U(2), ok: true }]);
  assert.deepEqual(home.held.flags, { 'log-item-find': 1, 'log-item-power': 1 });
  const save = await checkpoint({ ...JSON.parse(home.held.save), items: [{ ...mine, maxCondition: 150 }, sword(r.rs[0].uid), sword(U(66)), sword()] });
  assert.equal(save.items.length, 4, 'nothing is taken');
  assert.ok(save.items.every((it) => /^[0-9a-f]{16}$/.test(it.uid)), 'each under an id');
  assert.deepEqual(home.held.flags, { 'log-item-find': 1, 'log-item-power': 1, 'log-item-piece': 1 }, 'the two it was asked about pass; the two it was not are counted once');
});

test('home pieces: where the rules are held, a change of power the home cannot prove comes back as the home holds the piece; a soul spent is free', async () => {
  const { home, ws, send } = await standHome('on', { items: [sword(null, { trappedSoulType: 5 })] });
  const mine = singles(JSON.parse(home.held.save))[0];
  await send({ t: 'pack', q: 1, us: [{ i: U(1), it: { ...mine, trappedSoulType: null, material: 9 } }, { i: U(2), it: { ...mine, trappedSoulType: null } }] });
  const r = ws.last('packed');
  assert.deepEqual([r.us[0].ok, r.us[0].it.material, r.us[1]], [false, 6, { i: U(2), ok: true }]);
  assert.deepEqual(home.held.flags, { 'item-source': 1 });
});

test('home pieces: what the home accepted and what is away come back after a restart', async () => {
  const { home, send, restart, checkpoint } = await standHome('log', { items: [sword()] });
  const mine = singles(JSON.parse(home.held.save))[0];
  await send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: sword(U(5)) }] });
  // the sword he started with is put down: a save without it
  await checkpoint({ ...JSON.parse(home.held.save), items: [sword(U(5))] });
  await send({ t: 'pack', q: 2, as: [{ i: U(2), k: 'find', it: sword(U(6)) }] });
  const back = await restart();
  await send({ t: 'pack', q: 3, as: [{ i: U(3), k: 'find', it: sword(U(6)) }, { i: U(4), k: 'back', it: mine }] }, back.ws, back.home);
  assert.deepEqual(back.ws.last('packed').rs, [{ i: U(3), has: true }, { i: U(4), uid: mine.uid }], 'the arrival is still accepted, and his own piece comes back');
});
