// Whether a piece is known, played through its character's home with `claims` on and every skill the server's. A
// counter's paid identification is an act the real judge runs, and the home lays the flag with its answer. An
// Identify cast lands on the game server, which counts one pass owed; the staged pieces go up as a deed, which spends
// it, rolls each piece and tells the home; the home lays the flag on the ones the roll took and tells them as a
// numbered change, and the page says the tally. An honest caster or customer keeps the flag through a checkpoint. A
// flag the page sets itself, a deed with no cast and a second deed for one cast give nothing.
import '../modsOff.js';
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { skip, room, caster, castOf, ARENA2 } from './spellRoom.mjs';
import { openSeatEvents } from '../../game-server/src/seatEvents.js';
import { seatDeed } from '../../game-server/src/seatDeeds.js';
import { readGsDeed, DEED_IDENTIFY_MOST } from '../../src/net/gsDeedLaw.js';
import { openRealm, closeJudges } from '../../tools/lib/redHome.mjs';
import { buildCustomSpell, blankEffectSettings } from '../../src/systems/spell/spellMaker.js';
import { createRegularMagicItem } from '../../src/systems/loot/loot.js';
import { setItemFields, mintCondition } from '../../src/systems/item/itemTemplates.js';
import { fakeMagicTemplates, seeded } from '../honestItems.mjs';
import { servedPieceValid, IDENTIFY_PIECES_MOST } from '../../src/net/realm/servedPieceLaw.js';
import { identifyCast, identifyTold } from '../../src/systems/identifyAsk.js';
import { identifiedTallyText } from '../../src/systems/tradeModes.js';
import { setDeedDoor } from '../../src/systems/deedDoor.js';
import { setServedCasts } from '../../src/systems/servedCasts.js';
import { setSoulHome } from '../../src/systems/soulHome.js';
import { registerPresenter } from '../../src/systems/notify.js';
import { pageOver } from '../pageOverHome.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
/** A building of a Bay town, where the judge reads the shop's quality off the files (homeservices.test.js). */
const SHOP = `interior:m233992630.${266 + 3 * 0x1000000}`;
/** A regular magic item as the world mints it, unknown, under id `n` (honestItems.mjs): the law holds it lawful. */
const ring = (/** @type {number} */ n) => Object.assign(mintCondition(setItemFields(createRegularMagicItem(fakeMagicTemplates(), 10, 'male', seeded(n)))), { isIdentified: false, uid: U(n) });
const identify = (/** @type {number} */ chance) => buildCustomSpell({ slots: [{ type: 40, subType: 255, settings: { ...blankEffectSettings(), chanceBase: chance, chanceMod: 0 } }], rangeType: 0 });

const realm = skip ? null : await openRealm({ arena2: ARENA2 });
after(async () => {
  realm?.release();
  await closeJudges();
});

/** Whether the home's save holds piece `n` known. @param {any} c @param {number} n */
const known = (c, n) => c.items().find((/** @type {any} */ it) => it.uid === U(n))?.isIdentified === true;

/**
 * A caster on a real character home holding pieces 1 to 3 unknown, its seat on the game server's room. `cast()` casts
 * Identify (at `chance`) on itself there; `stage(us)` sends the window's deed for pieces `us` as the page frames it.
 * Each answers the `idfy` events the seat was told since.
 */
async function casterOn(chance = 100) {
  const c = await realm.character({ items: [ring(1), ring(2), ring(3)] });
  const { foes, used: [f] } = await room([[1.5, 0, 0]]);
  const spell = identify(chance);
  const seat = Object.assign(caster([0, 0, 0], [spell], 'seer1'), { ci: c.id, account: 'acct-seer', sheetFrom: 'record' });
  /** @type {any[]} */
  const heard = [];
  openSeatEvents(seat, (/** @type {any} */ ev) => heard.push(ev));
  let at = 0;
  let n = 0;
  const since = (/** @type {() => void} */ fn) => {
    const from = heard.length;
    fn();
    return heard.slice(from).filter((ev) => ev.k === 'idfy').map(({ k, u, y }) => ({ k, u, y }));
  };
  const cast = () => since(() => {
    at += 10_000;
    assert.deepEqual(foes.spells.cast(seat, castOf(seat, spell, f, ++n), at), { landed: 0 });
  });
  const stage = (/** @type {number[]} */ us) => since(() => {
    const d = readGsDeed({ k: 'id', u: us.map(U), c: ++n });
    assert.ok(d, 'the deed is one');
    seatDeed({ foes }, seat, /** @type {any} */ (d), at);
  });
  return { c, cast, stage };
}

test('honest: a counter\'s paid identification is laid by the home with the judge\'s answer, and a checkpoint keeps it', { skip }, async () => {
  const c = await realm.character({ items: [ring(1), ring(2)] });
  await c.seat(SHOP);
  const did = await c.act('identify', { u: [U(1)], g: 400 });
  assert.equal(did?.ok, true, JSON.stringify(did));
  assert.deepEqual([known(c, 1), known(c, 2)], [true, false], 'the piece paid for is known, at the home');
  const page = c.save();
  const kept = await c.checkpoint(page);
  assert.equal(kept.items.find((/** @type {any} */ it) => it.uid === U(1)).isIdentified, true, 'kept through the checkpoint');
});

test('honest: an Identify cast on the game server owes one pass; the deed rolls each staged piece and the home lays the flag', { skip }, async () => {
  const { c, cast, stage } = await casterOn(100);
  assert.deepEqual(cast(), [], 'the cast alone identifies nothing');
  const evs = stage([1, 2]);
  assert.deepEqual(evs, [{ k: 'idfy', u: [U(1), U(2)], y: [U(1), U(2)] }], 'at a whole chance the roll took both');
  const before = c.H.home.held.owned.tn;
  const page = c.save();
  await c.told(evs);
  assert.deepEqual([known(c, 1), known(c, 2), known(c, 3)], [true, true, false]);
  const ch = c.H.ws.all('own').at(-1);
  assert.equal(ch.sp, 1);
  assert.deepEqual(ch.b.map((/** @type {any} */ it) => it.uid).sort(), [U(1), U(2)]);
  assert.deepEqual(c.H.ws.all('served').filter((f) => f.w === 'idfy').map(({ s, n }) => ({ s, n })), [{ s: 2, n: 2 }]);
  const kept = await c.H.checkpoint(page, before);
  assert.deepEqual(kept.items.filter((/** @type {any} */ it) => it.isIdentified).map((/** @type {any} */ it) => it.uid).sort(), [U(1), U(2)], 'a checkpoint the page took before it heard keeps them');
});

test('honest: at no chance the roll takes nothing, and the tally says none of two', { skip }, async () => {
  const { c, cast, stage } = await casterOn(0);
  cast();
  const evs = stage([1, 2]);
  assert.deepEqual(evs, [{ k: 'idfy', u: [U(1), U(2)], y: [] }]);
  await c.told(evs);
  assert.deepEqual([known(c, 1), known(c, 2)], [false, false]);
  assert.deepEqual(c.H.ws.all('served').filter((f) => f.w === 'idfy').map(({ s, n }) => ({ s, n })), [{ s: 0, n: 2 }]);
});

test('cheat: a deed with no cast identifies nothing, and two deeds for one cast make one pass', { skip }, async () => {
  const { c, cast, stage } = await casterOn(100);
  assert.deepEqual(stage([1]), [], 'no cast, no pass');
  cast();
  const first = stage([1]);
  assert.deepEqual(stage([2]), [], 'the cast was spent');
  await c.told(first);
  assert.deepEqual([known(c, 1), known(c, 2)], [true, false]);
});

test('cheat: a flag the page sets itself is put back, and the page is told', { skip }, async () => {
  const c = await realm.character({ items: [ring(1), ring(2)] });
  const page = c.save();
  for (const it of page.items) if (it.uid === U(1)) it.isIdentified = true;
  const kept = await c.checkpoint(page);
  assert.equal(kept.items.find((/** @type {any} */ it) => it.uid === U(1)).isIdentified, false, 'known no more');
  assert.equal(known(c, 1), false);
  const ch = c.H.ws.all('own').at(-1);
  assert.deepEqual([ch.sp, ch.b?.map((/** @type {any} */ it) => [it.uid, it.isIdentified])], [1, [[U(1), false]]]);
  assert.ok(c.gains().some((/** @type {string} */ l) => /identified 1/.test(l)), 'and logged');
});

test('cheat: an event that says the roll took a piece the deed did not stage is no event', () => {
  assert.equal(servedPieceValid({ k: 'idfy', u: [U(1)], y: [U(1)] }), true);
  assert.equal(servedPieceValid({ k: 'idfy', u: [U(1)], y: [] }), true);
  for (const bad of [{ u: [U(1)], y: [U(2)] }, { u: [U(1), U(1)], y: [] }, { u: [], y: [] }, { u: [U(1)], y: [U(1), U(1)] }, { u: ['x'], y: [] }, { u: [U(1)] }])
    assert.equal(servedPieceValid({ k: 'idfy', ...bad }), false, JSON.stringify(bad));
  assert.equal(IDENTIFY_PIECES_MOST, DEED_IDENTIFY_MOST, 'the event and the deed name as many pieces');
  assert.equal(readGsDeed({ k: 'id', u: Array.from({ length: DEED_IDENTIFY_MOST + 1 }, (_, i) => U(i + 1)) }), null);
  assert.equal(readGsDeed({ k: 'id', u: [U(1), U(1)] }), null);
});

test('the page: it tells the pass where the server holds the cast and identifies nothing itself; elsewhere it rolls as it did', () => {
  /** @type {any[]} */
  const sent = [];
  setDeedDoor({ live: () => true, send: (f) => (sent.push(f), true) });
  setServedCasts(/** @type {any} */ ({ holds: () => false, cast: () => true }));
  setSoulHome(true);
  try {
    const staged = [ring(1), ring(2)];
    const pass = identifyCast(staged, 100);
    assert.deepEqual([pass.said, pass.spendMagicka, pass.identified.length], [false, true, 0]);
    assert.deepEqual(staged.map((it) => it.isIdentified), [false, false], 'the page knows nothing of its own');
    assert.deepEqual(sent.map(({ k, u }) => ({ k, u })), [{ k: 'id', u: [U(1), U(2)] }]);
    setSoulHome(false);
    const own = identifyCast(staged, 100);
    assert.deepEqual([own.said, own.successCount, staged.map((it) => it.isIdentified)], [true, 2, [true, true]], 'with no home that holds the rules, the page rolls it');
  } finally {
    setDeedDoor(null);
    setServedCasts(null);
    setSoulHome(false);
  }
});

test('honest, the page over its home: the pieces the home identified are known in the page\'s pack and the tally said', { skip }, async (t) => {
  /** @type {string[]} */
  const said = [];
  const off = registerPresenter({ hudText: (line) => (said.push(String(line)), true) });
  t.after(() => off?.());
  const { entity, told } = await pageOver(t, 'on', { items: [ring(1), ring(2)] });
  await told([{ k: 'idfy', u: [U(1), U(2)], y: [U(2)] }]);
  assert.deepEqual(entity.items.filter((/** @type {any} */ it) => it.uid).map((/** @type {any} */ it) => [it.uid, it.isIdentified]), [[U(1), false], [U(2), true]]);
  assert.deepEqual(said, [identifiedTallyText(1, 2)]);
});
