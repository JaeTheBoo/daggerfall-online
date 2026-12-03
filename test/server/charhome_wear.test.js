// A piece's wear at its character's home (server/src/characterHome.js `_pack`, `_folded`, `_packed`; src/net/realm/
// pieceBook.js wearVerdict): told as it changes, held in memory, laid on the save at the next batch save and at the
// logout's, and handed back at the next login. Over the real vault and account service, the home's state faked.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../src/characters/weapons.js';
import { stacks } from '../../src/net/realm/pieceBook.js';
import { HOME_FLUSH_LATER_MS, HOME_LAW_V } from '../../src/net/realm/charHome.js';
import { Character } from '../../server/src/characterHome.js';
import { standHome, fakeState, fakeSocket, skew } from '../homeHarness.mjs';
import { recordOf } from '../realmSeat.mjs';

const sword = (more = {}) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1, ...more });
const torch = (left = 30) => ({ group: 'UselessItems2', templateIndex: 247, currentCondition: left, maxCondition: 30 });
const kit = (left = 20) => ({ group: 'UselessItems2', templateIndex: 530, currentCondition: left, maxCondition: 20 });
const singles = (/** @type {any} */ save) => save.items.filter((it) => !stacks(it) && it.group !== 'Currency');
const wears = (/** @type {any} */ save) => singles(save).map((it) => it.currentCondition);
const book = (/** @type {any} */ home) => home._pieceBook(home.held);

test('home wear: wear told is held in memory with no save written, and the next batch save carries it to the vault', async () => {
  const H = await standHome('log', { items: [sword(), torch()] });
  const [blade, light] = singles(H.kept());
  const [text, gen] = [H.home.held.save, H.home.held.gen];
  await H.send({ t: 'pack', q: 1, n: 0, ws: [[blade.uid, 61], [light.uid, 12]] });
  assert.deepEqual([H.ws.last('packed').ok, H.ws.last('packed').ws], [true, undefined]);
  assert.deepEqual(book(H.home).wr, [[blade.uid, 61, 0], [light.uid, 12, 0]], 'kept in the piece book');
  assert.deepEqual([H.home.held.save === text, H.home.held.gen], [true, gen], 'no save is written for a word of wear');
  assert.deepEqual(wears(recordOf(H.S.env, H.a.character)), [100, 30], 'the vault holds the old wear until a save goes');
  assert.equal(H.home.held.dirty, true, 'and a save is due');
  skew.ms += HOME_FLUSH_LATER_MS + 1000;
  await H.home.alarm();
  assert.deepEqual(wears(recordOf(H.S.env, H.a.character)), [61, 12], 'the batch save carries it');
  assert.deepEqual([wears(H.kept()), book(H.home)?.wr], [[61, 12], undefined], 'and the home\'s save holds it, the book let go');
  assert.equal(H.home.held.flags ?? null, null, 'a fall is no rule\'s word');
});

test('home wear: a player who logs out with a torch half burnt is saved with what it has left, and logs in with it', async () => {
  const H = await standHome('log', { items: [sword(), torch()] });
  const [blade, light] = singles(H.kept());
  await H.send({ t: 'pack', q: 1, n: 0, ws: [[light.uid, 9]] });
  await H.send({ t: 'pack', q: 2, n: 0, ws: [[light.uid, 7], [blade.uid, 88]] });
  // no checkpoint follows: the page closes
  await H.home.webSocketMessage(H.ws, JSON.stringify({ t: 'bye' }));
  await H.home.alarm();
  assert.equal(H.home.held, null, 'the character is given back');
  assert.deepEqual(wears(recordOf(H.S.env, H.a.character)), [88, 7], 'the vault holds the wear told last');
  // the next login: a fresh home checks the character out of the vault
  const state = fakeState();
  const home = new Character(state, H.env);
  H.homes.set(H.a.character, home);
  const ws = fakeSocket(state, H.a.character);
  skew.ms += 1000;
  await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await H.mint() }));
  assert.ok(home.held, JSON.stringify(ws.frames.at(-1)));
  assert.deepEqual(wears(JSON.parse(home.held.save)), [88, 7], 'handed back as it was saved');
});

test('home wear: a rise with no word of why is taken and counted where the home only watches, and refused with the home\'s wear where it holds the rules', async () => {
  const log = await standHome('log', { items: [sword({ currentCondition: 40 })] });
  const [worn] = singles(log.kept());
  await log.send({ t: 'pack', q: 1, n: 0, ws: [[worn.uid, 100]] });
  assert.deepEqual([log.ws.last('packed').ws, log.home.held.flags, book(log.home).wr], [undefined, { 'log-item-wear': 1 }, [[worn.uid, 100, 0]]]);
  const on = await standHome('on', { items: [sword({ currentCondition: 40 })] });
  const [mine] = singles(on.kept());
  await on.send({ t: 'pack', q: 1, n: 0, ws: [[mine.uid, 100]] });
  assert.deepEqual([on.ws.last('packed').ws, on.home.held.flags, book(on.home)], [[[mine.uid, 40]], { 'item-wear': 1 }, null], 'the page is told the wear to set');
  // and the save that says it anyway is put back, the page told
  const save = await on.checkpoint({ ...on.kept(), items: [{ ...mine, currentCondition: 100 }] });
  assert.equal(singles(save)[0].currentCondition, 40);
  assert.deepEqual(on.ws.frames.filter((f) => f.t === 'own' && f.b).at(-1).b.map((it) => [it.uid, it.currentCondition]), [[mine.uid, 40]]);
});

test('home wear: a save the page took before the wear was told lands after it, and the newer wear stands with no rule speaking', async () => {
  const H = await standHome('on', { items: [sword()] });
  const [blade] = singles(H.kept());
  const taken = { ...H.kept(), items: [{ ...blade }] };
  // the page took save 1 with the blade whole, then the blade wore and the word went first
  await H.send({ t: 'pack', q: 1, n: 1, ws: [[blade.uid, 55]] });
  const save = await H.checkpoint(taken);
  assert.deepEqual([wears(save), H.home.held.flags ?? null, book(H.home)?.wr], [[55], null, undefined]);
  // a save taken after the word carries its own wear
  await H.send({ t: 'pack', q: 2, n: 1, ws: [[blade.uid, 50]] });
  assert.deepEqual(wears(await H.checkpoint({ ...H.kept(), items: [{ ...blade, currentCondition: 44 }] })), [44]);
  assert.equal(H.home.held.flags ?? null, null);
});

test('home wear: a kit pitched is the character\'s still - it leaves the pack with no rule speaking, wears where it stands, and comes back as itself', async () => {
  const H = await standHome('on', { items: [sword(), kit()] });
  const [blade, tent] = singles(H.kept());
  // pitched: out of the pack, on the camp's record
  const pitched = await H.checkpoint({ ...H.kept(), items: [blade], world: { camps: [{ id: 'me:1:5', kind: 'tent', pos: [0, 0, 0], yaw: 0, wear: 20, gear: { ...tent } }] } });
  assert.deepEqual([H.home.held.flags ?? null, pitched.world.camps[0].gear.uid], [null, tent.uid]);
  // two nights slept in it, told as the camp wears
  await H.send({ t: 'pack', q: 1, n: 1, ws: [[tent.uid, 18]] });
  assert.equal(H.ws.last('packed').ok, true);
  skew.ms += HOME_FLUSH_LATER_MS + 1000;
  await H.home.alarm();
  assert.equal(recordOf(H.S.env, H.a.character).world.camps[0].gear.currentCondition, 18, 'the vault holds the camp\'s gear with its wear');
  // packed again: back in the pack, the camp gone
  const packed = await H.checkpoint({ ...H.kept(), items: [blade, { ...tent, currentCondition: 18 }], world: { camps: [] } });
  assert.deepEqual([singles(packed).map((it) => [it.uid, it.currentCondition]), H.home.held.flags ?? null], [[[blade.uid, 100], [tent.uid, 18]], null]);
});
