// A Create Item cast where the game server holds it, played through the caster's home with `claims` on. The self cast
// lands on the game server, which counts one piece owed; the picker's row goes up as a deed, which spends it and tells
// the home; the home mints the piece under its own id and tells it as a numbered change that adds it, and the page lays
// it and says it. An honest caster keeps the piece through a checkpoint. A deed with no cast, a second deed for one
// cast, and a piece the page mints itself give nothing. Over the real game server's spells and deeds, the real home.
import '../modsOff.js';
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { skip, room, caster, castOf, ARENA2 } from './spellRoom.mjs';
import { openSeatEvents } from '../../game-server/src/seatEvents.js';
import { seatDeed } from '../../game-server/src/seatDeeds.js';
import { readGsDeed } from '../../src/net/gsDeedLaw.js';
import { openRealm, closeJudges } from '../../tools/lib/redHome.mjs';
import { buildCustomSpell, blankEffectSettings } from '../../src/systems/spell/spellMaker.js';
import { createTempItem, grantCreatedItem, CREATE_ITEM_ROWS } from '../../src/systems/createItem.js';
import { servedPiecesAdded, servedPieceValid } from '../../src/net/realm/servedPieceLaw.js';
import { changeValid } from '../../src/net/realm/homeChange.js';
import { conjurePicked, conjuredLine } from '../../src/systems/createItemAsk.js';
import { setDeedDoor } from '../../src/systems/deedDoor.js';
import { setServedCasts } from '../../src/systems/servedCasts.js';
import { setSoulHome } from '../../src/systems/soulHome.js';
import { registerPresenter } from '../../src/systems/notify.js';
import { pageOver } from '../pageOverHome.mjs';

const ARROWS = 26;
const STEEL_CUIRASS = 14;
const conjure = () => buildCustomSpell({ slots: [{ type: 2, subType: 255, settings: { ...blankEffectSettings(), durationBase: 20 } }], rangeType: 0 });

const realm = skip ? null : await openRealm({ arena2: ARENA2 });
after(async () => {
  realm?.release();
  await closeJudges();
});

/**
 * A caster on a real character home: its seat on the game server's room, whose events go to the home. `cast()` casts
 * Create Item on itself there; `pick(x)` sends the picker's deed for row `x` as the page frames it. Each answers the
 * events the seat was told since.
 */
async function casterOn() {
  const c = await realm.character();
  const { foes, used: [f] } = await room([[1.5, 0, 0]]);
  const spell = conjure();
  const seat = Object.assign(caster([0, 0, 0], [spell], 'conjurer1'), { ci: c.id, account: 'acct-conj', sheetFrom: 'record' });
  /** @type {any[]} */
  const heard = [];
  openSeatEvents(seat, (/** @type {any} */ ev) => heard.push(ev));
  let at = 0;
  let n = 0;
  const since = (/** @type {() => void} */ fn) => {
    const from = heard.length;
    fn();
    return heard.slice(from).filter((ev) => ev.k === 'conj');
  };
  const cast = () => since(() => {
    at += 10_000;
    assert.deepEqual(foes.spells.cast(seat, castOf(seat, spell, f, ++n), at), { landed: 0 });
  });
  const pick = (/** @type {number} */ x) => since(() => {
    const d = readGsDeed({ k: 'ci', x, c: ++n });
    assert.ok(d, 'the deed is one');
    seatDeed({ foes }, seat, /** @type {any} */ (d), at);
  });
  return { c, cast, pick };
}
const strip = (/** @type {any[]} */ evs) => evs.map(({ k, x, r }) => ({ k, x, r }));
const conjured = (/** @type {any} */ save) => (save.items ?? []).filter((it) => (it.timeForItemToDisappear ?? 0) > 0);

test('honest: a Create Item cast on the game server owes one piece; the pick mints it at the home, the page lays it and a checkpoint keeps it', { skip }, async () => {
  const { c, cast, pick } = await casterOn();
  assert.deepEqual(cast(), [], 'the cast alone makes nothing');
  const evs = pick(ARROWS);
  assert.deepEqual(strip(evs), [{ k: 'conj', x: ARROWS, r: 24 }], 'the deed spent the cast, for the rounds the server rolled: 20 and 1 a level at 5, less the round spent at once');
  const page = c.save();
  await c.told(strip(evs));
  const made = conjured(c.save());
  assert.equal(made.length, 1);
  assert.equal(made[0].templateIndex, CREATE_ITEM_ROWS[ARROWS].templateIndex);
  assert.match(made[0].uid, /^[0-9a-f]{16}$/, 'under an id the home minted');
  const ch = c.H.ws.all('own').at(-1);
  assert.equal(ch.sp, 1);
  assert.equal(changeValid(ch), true, 'a numbered change may add a piece');
  assert.deepEqual(ch.m.map((it) => it.uid), [made[0].uid]);
  assert.deepEqual(c.H.ws.all('served').map((f) => f.u), [made[0].uid]);
  assert.equal(servedPiecesAdded(page, ch), 1);
  assert.equal(servedPiecesAdded(page, ch), 0, 'laid once');
  const kept = await c.checkpoint(page);
  assert.deepEqual(conjured(kept).map((it) => it.uid), [made[0].uid], 'kept through the checkpoint');
});

test('honest: a checkpoint the page took before it heard the piece keeps it', { skip }, async () => {
  const { c, cast, pick } = await casterOn();
  cast();
  const before = c.H.home.held.owned.tn;
  const page = c.save();
  await c.told(strip(pick(STEEL_CUIRASS)));
  const kept = await c.H.checkpoint(page, before);
  assert.equal(conjured(kept).length, 1);
});

test('cheat: a deed with no cast makes nothing, and two deeds for one cast make one piece', { skip }, async () => {
  const { c, cast, pick } = await casterOn();
  assert.deepEqual(pick(ARROWS), [], 'no cast, no piece');
  cast();
  const first = pick(ARROWS);
  const second = pick(ARROWS);
  assert.equal(first.length, 1);
  assert.deepEqual(second, [], 'the cast was spent');
  await c.told(strip(first));
  assert.equal(conjured(c.save()).length, 1);
});

test('cheat: a piece the page conjures itself is put back', { skip }, async () => {
  const { c } = await casterOn();
  const page = c.save();
  grantCreatedItem(page, STEEL_CUIRASS, { nowMinutes: 100, rounds: 20 });
  const kept = await c.checkpoint(page);
  assert.equal(conjured(kept).length, 0);
});

test('the law: an event names a row the picker holds; the page tells the pick where the server holds the cast, and mints it itself elsewhere', () => {
  assert.equal(servedPieceValid({ k: 'conj', x: ARROWS, r: 20 }), true);
  for (const bad of [{ x: CREATE_ITEM_ROWS.length, r: 1 }, { x: -1, r: 1 }, { x: 1, r: -1 }, { x: 1.5, r: 1 }, { x: 1 }]) assert.equal(servedPieceValid({ k: 'conj', ...bad }), false, JSON.stringify(bad));
  assert.equal(readGsDeed({ k: 'ci', x: CREATE_ITEM_ROWS.length }), null);
  /** @type {any[]} */
  const sent = [];
  setDeedDoor({ live: () => true, send: (f) => (sent.push(f), true) });
  setServedCasts(/** @type {any} */ ({ holds: () => false, cast: () => true }));
  setSoulHome(true);
  try {
    const entity = { items: [] };
    assert.equal(conjurePicked(entity, ARROWS, { rounds: 20 }), null);
    assert.deepEqual(entity.items, [], 'the page mints nothing of its own');
    assert.deepEqual(sent.map(({ k, x }) => ({ k, x })), [{ k: 'ci', x: ARROWS }]);
    setSoulHome(false);
    assert.ok(conjurePicked(entity, ARROWS, { rounds: 20 }), 'with no home that holds the rules, the page mints it');
  } finally {
    setDeedDoor(null);
    setServedCasts(null);
    setSoulHome(false);
  }
});

test('honest, the page over its home: the piece the home conjured is added to the page\'s pack and said', { skip }, async (t) => {
  /** @type {string[]} */
  const said = [];
  const off = registerPresenter({ hudText: (line) => (said.push(String(line)), true) });
  t.after(() => off?.());
  const { entity, told } = await pageOver(t, 'on');
  await told([{ k: 'conj', x: STEEL_CUIRASS, r: 20 }]);
  const made = conjured(entity);
  assert.equal(made.length, 1);
  assert.equal(made[0].templateIndex, createTempItem(STEEL_CUIRASS).templateIndex);
  assert.deepEqual(said, [conjuredLine(made[0])]);
});
