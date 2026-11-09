// @ts-check
// Decor in a room no online home holds (a deed's house, the ship's or a boat's cabin, the caravan) through a home: the
// record's money acts. The judge prices a piece by the decor law and keeps half of it as the room's refund units, and a
// refund pays only from those units. The page asks the acts in place of its own purse at every pay site, and a sale
// takes its room's half from the record.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { createBankAccounts } from '../../src/systems/banking.js';
import { REALM_EMPIRE_ACCOUNT } from '../../src/net/realm/realmGoldLaw.js';
import { ACT_KINDS, ACT_FRAME_MAX, DECOR_PIECE_MOST, DECOR_ROWS_MOST, actValid, goldKind } from '../../src/net/realm/actKinds.js';
import { DECOR_PAID_MOST, DECOR_PAID_ROWS_MOST } from '../../src/net/realm/saveOwners.js';
import { placeChange } from '../../src/net/realm/homeChange.js';
import { DECOR_PRICE_MAX, DECOR_STATION_FEES } from '../../src/net/decorLaw.js';
import { interiorSceneName } from '../../src/systems/sceneCache.js';
import { cabinSceneName } from '../../src/systems/sailingCabin.js';
import { CARAVAN_SCENE_NAME } from '../../src/systems/caravanRoom.js';
import { homeSceneName } from '../../src/net/homeScene.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { roomActs, roomRowed, roomPay, roomBack, roomMove, roomDraft, roomHeld, roomSalePaid, roomSaleBack, cabinSaleBack } from '../../src/scenes/decor/decorRoomPay.js';
import { createShipyardHost } from '../../src/scenes/shipyardHost.js';
import { _resetFleetForTests, titleDeed, fleetShip } from '../../src/systems/fleet.js';
import { mintDeed } from '../../src/systems/comeSailAway/comeSailAwayItems.js';
import { HULL_PRICES } from '../../src/systems/comeSailAway/comeSailAwayHulls.js';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { judgeRun } from '../../tools/gsCheatBots.mjs';

const src = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const ID = 'r0123456789abcdef0123';
const MONEY_ID = '0123456789abcdef';
const ROW = CARAVAN_SCENE_NAME;
/** The longest room name a deed's house can have. */
const LONGEST = interiorSceneName(-2147483648, 4294967295);
const E = REALM_EMPIRE_ACCOUNT;

/** A realm character's page entity: `gold` coins, `bank` in the Empire's account, `paid` its rooms' refund units. */
function entityOf({ gold = 0, bank = 0, paid = null } = {}) {
  const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  Object.assign(e, { goldPieces: gold, characterId: ID, items: [] });
  e.bankAccounts = createBankAccounts();
  e.bankAccounts[E].accountGold = bank;
  if (paid) e.sceneDecorPaid = paid;
  return e;
}
const saveOf = (o) => JSON.parse(JSON.stringify(snapshotPlayer(entityOf(o))));

const ctx = await judgeSetup();
/** The judge's answer to act `k` on `save`, asked as a home asks it. */
const act = (k, a, save) => judgeBody(new TextEncoder().encode(JSON.stringify({ id: ID, k, a: { ...a, i: MONEY_ID }, save })), ctx);
/** `save` after a yes: the act's fields and its coin. */
const after = (save, body) => ({ ...save, ...body.set, goldPieces: save.goldPieces + (body.own?.c ?? 0) });

/** A home whose acts the judge answers on the page's own save: its coin placed as the numbered change, as a session
 *  places it, then settled. `frames` holds each act's frame as the page would send it. */
function judgedHome(entity) {
  let n = 0;
  const home = {
    lost: null,
    ca: 0,
    /** @type {any[]} */ asked: [],
    /** @type {string[]} */ frames: [],
    act(/** @type {string} */ k, /** @type {any} */ a, settle = (/** @type {any} */ r) => r) {
      home.asked.push({ k, a });
      home.frames.push(JSON.stringify({ t: 'do', n: 2 ** 31 - 1, k, a, m: MONEY_ID }));
      const { body } = act(k, a, JSON.parse(JSON.stringify(snapshotPlayer(entity))));
      if (!body.ok) return Promise.resolve(settle({ ok: false, why: body.why }, false));
      const own = body.own ? { ...body.own, n: ++n } : null;
      if (own) {
        placeChange(entity, own);
        home.ca = n;
      }
      return Promise.resolve(settle({ ok: true, set: body.set, ...(own ? { own } : {}) }, false));
    },
  };
  return home;
}

test('the shapes: a decor act names a room no online home holds, and pieces that grow or are made a station, priced within the decor law (mutants: the room unread; a shrink paid for, made a station or not; the price unbounded)', () => {
  const ok = (/** @type {string} */ k, /** @type {any} */ a) => actValid({ k, a: { ...a, i: MONEY_ID } });
  for (const w of [interiorSceneName(-123456789, 1 << 24), interiorSceneName(1050578, 1 << 24), cabinSceneName(42), CARAVAN_SCENE_NAME, LONGEST]) {
    assert.ok(ok('decorPay', { w, p: [[200, 0]] }), w);
    assert.ok(ok('decorBack', { w, g: 1 }), w);
    assert.ok(ok('decorBack', { w, g: 1, s: 1 }), w);
  }
  assert.equal(ok('decorPay', { w: homeSceneName(5, 7), p: [[200, 0]] }), false, "an online home's decor is the service's");
  assert.equal(ok('decorBack', { w: 'Any room', g: 5 }), false);
  assert.equal(ok('decorPay', { w: ROW, p: [[100, 200]] }), false, 'a shrink pays nothing');
  assert.equal(ok('decorPay', { w: ROW, p: [[200, 200]] }), false, 'nor a piece as it was');
  assert.ok(ok('decorPay', { w: ROW, p: [[200, 200, 'alchemy']] }), "a station's licence");
  assert.equal(ok('decorPay', { w: ROW, p: [[100, 200, 'alchemy']] }), false, 'nor a shrink made a station');
  assert.equal(ok('decorPay', { w: ROW, p: [[DECOR_PRICE_MAX + 1, 0]] }), false);
  assert.equal(DECOR_PIECE_MOST, DECOR_PRICE_MAX);
  assert.equal(ok('decorPay', { w: ROW, p: Array(DECOR_ROWS_MOST + 1).fill([20, 0]) }), false);
  assert.equal(ok('decorPay', { w: ROW, p: [] }), false);
  assert.equal(ok('decorBack', { w: ROW, g: 0 }), false);
  assert.equal(ok('decorBack', { w: ROW, g: DECOR_PAID_MOST + 1 }), false);
  assert.equal(ok('decorBack', { w: ROW, g: 5, s: 2 }), false);
  for (const k of ['decorPay', 'decorBack']) {
    assert.deepEqual(ACT_KINDS[k].keys, ['bankAccounts', 'sceneDecorPaid']);
    assert.equal(goldKind(k), true);
  }
});

test('the judge: a piece costs its price and keeps half of it for the room; a growth its difference; a station its licence, from the purse then the Empire account; short, refused (mutants: the units unkept; the growth paid whole; the station free; the purse unweighed; a craft unknown)', () => {
  let save = saveOf({ gold: 1000, bank: 100_000 });
  let r = act('decorPay', { w: ROW, p: [[200, 0]] }, save);
  assert.deepEqual([r.status, r.body.ok, r.body.own], [200, true, { c: -200 }]);
  assert.deepEqual(r.body.set.sceneDecorPaid, { [ROW]: 100 });
  assert.deepEqual(Object.keys(r.body.set).sort(), ['bankAccounts', 'sceneDecorPaid']);
  save = after(save, r.body);
  r = act('decorPay', { w: ROW, p: [[301, 200]] }, save);
  assert.deepEqual([r.body.own, r.body.set.sceneDecorPaid], [{ c: -101 }, { [ROW]: 150 }], 'the difference, and its half of the new price');
  save = after(save, r.body);
  r = act('decorPay', { w: ROW, p: [[301, 301, 'alchemy']] }, save);
  assert.deepEqual(r.body.own, { c: -699 });
  assert.equal(r.body.set.bankAccounts[E].accountGold, 100_000 - (DECOR_STATION_FEES.alchemy - 699), 'the rest from the account');
  assert.deepEqual(r.body.set.sceneDecorPaid, { [ROW]: 150 }, 'a licence never comes back');
  const poor = act('decorPay', { w: ROW, p: [[200, 0]] }, saveOf({ gold: 150, bank: 49 }));
  assert.deepEqual([poor.body.ok, poor.body.why], [false, 'Not enough gold.']);
  assert.equal(act('decorPay', { w: ROW, p: [[200, 200, 'nostation']] }, save).body.ok, false, 'no such craft');
  assert.equal(act('decorPay', { w: ROW, p: [[300, 200, 'nostation']] }, save).body.ok, false, 'nor a growth that names one');
});

test('the judge: a refund pays only what the room holds, then nothing; a sale\'s goes into the account; no room grows past its bound (mutants: the refund unbounded; the units unspent; the sale into the purse; the rows unbounded)', () => {
  let save = saveOf({ gold: 1000 });
  for (const p of [[[21, 0]], [[22, 21]]]) save = after(save, act('decorPay', { w: ROW, p }, save).body);
  assert.deepEqual([save.goldPieces, save.sceneDecorPaid], [978, { [ROW]: 11 }], 'a 22-gold piece keeps the 11 its removal gives');
  let r = act('decorBack', { w: ROW, g: 1_000 }, save);
  assert.deepEqual([r.body.ok, r.body.own, r.body.set.sceneDecorPaid], [true, { c: 11 }, {}], 'never more than the room holds');
  save = after(save, r.body);
  r = act('decorBack', { w: ROW, g: 11 }, save);
  assert.deepEqual([r.body.ok, r.body.why], [false, "This room's decor holds no gold to give back."]);
  const sold = act('decorBack', { w: ROW, g: 40, s: 1 }, saveOf({ paid: { [ROW]: 60 } }));
  assert.deepEqual([sold.body.own, sold.body.set.bankAccounts[E].accountGold, sold.body.set.sceneDecorPaid], [undefined, 40, { [ROW]: 20 }]);
  const full = Object.fromEntries(Array.from({ length: DECOR_PAID_ROWS_MOST }, (_, i) => [cabinSceneName(i + 1), 10]));
  assert.equal(act('decorPay', { w: ROW, p: [[200, 0]] }, saveOf({ gold: 500, paid: full })).body.ok, false, 'a row past the bound');
  assert.equal(act('decorPay', { w: ROW, p: [[200, 0]] }, saveOf({ gold: 500, paid: { [ROW]: DECOR_PAID_MOST - 50 } })).body.ok, false);
  assert.equal(act('decorPay', { w: cabinSceneName(1), p: [[200, 0]] }, saveOf({ gold: 500, paid: full })).body.ok, true, 'a room it holds');
});

test('the page: through a home the room\'s gold is the record\'s act - the coin moves once, the units land as the server\'s; nothing held, nothing asked (mutants: the row unnamed; a refund asked past the units; a refund asked of nothing; a shrink given nothing)', async () => {
  const e = entityOf({ gold: 1000 });
  const home = judgedHome(e);
  const r = roomRowed({ kind: 'caravan', where: 'Your caravan' }, () => ROW);
  assert.equal(roomActs(r), false, 'no home, the purse pays');
  try {
    setActHome(home, e);
    assert.equal(roomActs(r), true);
    assert.equal(roomActs(roomRowed({ kind: 'home', where: 'Your home' }, () => ROW)), false, "an online home's is the service's");
    assert.equal((await roomPay(r, [[200, 0]])).ok, true);
    assert.deepEqual([e.goldPieces, e.sceneDecorPaid], [800, { [ROW]: 100 }]);
    assert.deepEqual(await roomMove(r, 200, { pay: 100, refund: 0, paid: 300 }), { ok: true, text: '' });
    assert.deepEqual([e.goldPieces, roomHeld(ROW)], [700, 150]);
    assert.deepEqual(await roomMove(r, 300, { pay: 0, refund: 50, paid: 200 }), { ok: true, text: '', gold: 50 });
    assert.deepEqual([e.goldPieces, roomHeld(ROW)], [750, 100], 'a shrink gives its half back');
    assert.deepEqual(await roomBack(ROW, 500), { ok: true, text: '', gold: 100 });
    assert.deepEqual([e.goldPieces, roomHeld(ROW)], [850, 0]);
    const asked = home.asked.length;
    assert.deepEqual(await roomBack(ROW, 100), { ok: true, text: '', gold: 0 }, 'decor from before the record gives nothing');
    assert.equal(home.asked.length, asked, 'and asks nothing');
  } finally {
    setActHome(null);
  }
});

test('the page: a caravan\'s draft gives back first, then pays a frame at a time, each frame inside the act\'s bound; kept in part, it asks only the rest (mutants: the draft paid by the purse; a frame past the bound; the kept part asked again; the licence of a shrunk station unpaid)', async () => {
  const e = entityOf({ gold: 2_000, paid: { [ROW]: 300 } });
  const home = judgedHome(e);
  const r = roomRowed({ kind: 'caravan' }, () => ROW);
  const snap = (/** @type {any} */ p) => JSON.parse(JSON.stringify(p));
  try {
    setActHome(home, e);
    const before = new Map([['a', { id: 'a', paid: 200 }], ['b', { id: 'b', paid: 100 }], ['c', { id: 'c', paid: 300 }]]);
    const now = [{ id: 'a', paid: 200 }, { id: 'c', paid: 100 }, { id: 'd', paid: 200 }];
    assert.deepEqual(await roomDraft(r, before, now, snap), { ok: true, text: '' });
    assert.deepEqual(home.asked.map((x) => [x.k, x.a.g ?? x.a.p]), [['decorBack', 150], ['decorPay', [[200, 0]]]]);
    assert.deepEqual([e.goldPieces, roomHeld(ROW)], [2_000 + 150 - 200, 300 - 150 + 100]);
    assert.deepEqual([...before.keys()].sort(), ['a', 'c', 'd']);
    // a piece shrunk and made a station in one draft: its half back, then its licence
    home.asked.length = 0;
    e.goldPieces = DECOR_STATION_FEES.workbench;
    const made = new Map([['s', { id: 's', paid: 300 }]]);
    assert.equal((await roomDraft(r, made, [{ id: 's', paid: 200, station: 'workbench' }], snap)).ok, true);
    assert.deepEqual(home.asked.map((x) => [x.k, x.a.g ?? x.a.p]), [['decorBack', 50], ['decorPay', [[200, 200, 'workbench']]]]);
    assert.equal(e.goldPieces, 50);
    // sixty pieces, each a station: frames inside the bound, and a purse that runs out keeps what it paid
    const many = Array.from({ length: 60 }, (_, i) => ({ id: `p${i}`, paid: 399, station: 'workbench' }));
    const kept = new Map();
    e.goldPieces = 25 * (399 + DECOR_STATION_FEES.workbench);
    const part = await roomDraft({ ...r, row: LONGEST }, kept, many, snap);
    assert.equal(part.ok, false);
    const paidFor = kept.size;
    assert.ok(paidFor > 0 && paidFor < 60, `${paidFor} kept`);
    e.goldPieces = 60 * (399 + DECOR_STATION_FEES.workbench);
    home.asked.length = 0;
    assert.equal((await roomDraft({ ...r, row: LONGEST }, kept, many, snap)).ok, true);
    assert.equal(home.asked.reduce((n, x) => n + x.a.p.length, 0), 60 - paidFor, 'only the rest');
    assert.equal(kept.size, 60);
    for (const f of home.frames) assert.ok(f.length <= ACT_FRAME_MAX, `${f.length} > ${ACT_FRAME_MAX}`);
  } finally {
    setActHome(null);
  }
});

test('the decorator asks the record at every pay site of a room no online home holds, and the host names the room\'s row (mutants: each site paid by the purse)', () => {
  const dt = src('src/scenes/decor/decorTool.js');
  assert.match(dt, /const lent = roomActs\(r\) \? await roomDraft\(r, d\.before, roomPieces\(\), snapPiece\) : null;/);
  assert.match(dt, /\} else if \(roomActs\(r\)\) \{[^\n]*\n\s+const res = await roomPay\(r, \[\[price, 0\]\]\);/);
  assert.match(dt, /const lent = !act && roomActs\(r\) \? await roomMove\(r, was\.paid, price\) : null;/);
  assert.match(dt, /const lent = roomActs\(r\) \? await roomBack\(r\.row, decorRefund\(paid\)\) : null;/);
  assert.match(dt, /if \(lent\) back = lent\.gold;[^\n]*\n\s+else if \(back > 0\) deps\.wallet\?\.\(\)\.credit\?\.\(back\);/);
  assert.match(dt, /const lent = !act && fee > 0 && roomActs\(r\) \? await roomPay\(r, \[\[cur\.paid \?\? 0, cur\.paid \?\? 0, want\]\]\) : null;/);
  assert.match(src('src/scenes/worldModes.js'), /room: \(\) => roomRowed\(decorRoomHere\(\), currentInteriorScene\),/);
});

test('the cheat bot asks a decor refund with no units paid, and its row passes only when the rule refused it', () => {
  assert.match(src('tools/gsCheatBots.mjs'), /const back = await ask\(37, 'decorBack', \{ w: 'Caravan \[WAGONS1\]', g: 200 \}\);[^\n]*\n\s+tries\.push\(\{ name, try: 'a decor refund with no units paid', answer: said\(back\), pass: ruled\(back\) \}\);/);
  const tries = [{ name: 'b', try: 'forged balance', answer: '120 gold', pass: true }];
  const refused = { name: 'b', try: 'a decor refund with no units paid', answer: "This room's decor holds no gold to give back.", pass: true };
  assert.equal(judgeRun({ bots: [], bank: [...tries, refused] }, [])[0].pass, true);
  assert.equal(judgeRun({ bots: [], bank: [...tries, { ...refused, answer: 'done', pass: false }] }, [])[0].pass, false);
});

test('a sale through a home: the bank\'s ship sale says what its act paid, and a boat\'s or a deed\'s house\'s half is asked of the record first, into the Empire\'s account (mutants: the sale read off the record; the half into the purse; the cabin unnamed)', async () => {
  const e = entityOf({ gold: 100, paid: { [cabinSceneName(501)]: 40, [ROW]: 7 } });
  const home = judgedHome(e);
  assert.equal(roomSalePaid(ROW), null, 'no home: the page pays as before');
  assert.equal(roomSaleBack(ROW), null);
  assert.equal(cabinSaleBack(501), null);
  try {
    setActHome(home, e);
    assert.equal(roomSalePaid(ROW), 7, 'the ship sale act pays what the record holds');
    assert.deepEqual(await cabinSaleBack(501), { ok: true, text: '', gold: 40 });
    assert.deepEqual(home.asked.map((x) => [x.k, x.a.w, x.a.g, x.a.s]), [['decorBack', cabinSceneName(501), 40, 1]]);
    assert.deepEqual([e.goldPieces, e.bankAccounts[E].accountGold, e.sceneDecorPaid], [100, 40, { [ROW]: 7 }]);
    assert.deepEqual(await cabinSaleBack(502), { ok: true, text: '', gold: 0 }, 'a cabin with nothing held');
    assert.equal(home.asked.length, 1, 'and nothing asked');
  } finally {
    setActHome(null);
  }
});

const YARD = Object.freeze({ regionIndex: 17, townName: 'Sentinel' });
/** A shipyard where boat 501, the player's, lies at hand; `cabinBack` her cabin's ask, else the host's own. */
function yardWith(cabinBack = null) {
  _resetFleetForTests();
  titleDeed(mintDeed(2, 0, 501, HULL_PRICES[2]));
  const log = { sold: [], credited: [] };
  const boat = { uid: 501, hull: 2, Cargo: { Items: [] } };
  const fleet = {
    model: () => ({ ships: fleetShip(501) ? [{ uid: 501, hull: 2, status: { hull: 100, maxHull: 100 } }] : [] }),
    whereIs: () => ({ where: 'here', boat }),
  };
  const host = createShipyardHost({
    fleet: () => fleet,
    naval: () => null,
    csa: () => ({ state: {}, LayUpBoat: () => true, forgetHold: () => true }),
    forgetBoat: () => {},
    pack: () => [],
    gold: () => 0,
    skills: () => ({ mercantile: 40, personality: 50 }),
    credit: (n) => log.credited.push(n),
    cabinHolds: () => 0,
    passengersAboard: () => 0,
    cabinSold: (uid, region, paid) => log.sold.push([uid, region, paid]),
    ...(cabinBack ? { cabinBack } : {}),
  });
  return { log, host };
}

test('a boat sold at a yard through a home: her cabin\'s half from the record first, then the sale asked again with it; a refusal sells nothing (mutants: the half never asked; the sale made on a refusal; the half unsaid)', async () => {
  let y = yardWith();
  assert.equal(y.host.act(YARD, 'sell', 501).ok, true, 'no home: the page sells at once');
  assert.deepEqual(y.log.sold, [[501, 17, null]]);
  y = yardWith(() => Promise.resolve({ ok: false, text: 'The realm refused this change. Try again later.' }));
  const no = await y.host.act(YARD, 'sell', 501);
  assert.deepEqual([no.ok, y.log.sold, y.log.credited, !!fleetShip(501)], [false, [], [], true], 'refused: she is still the player\'s');
  y = yardWith(() => Promise.resolve({ ok: true, text: '', gold: 40 }));
  const yes = await y.host.act(YARD, 'sell', 501);
  assert.equal(yes.ok, true);
  assert.deepEqual([y.log.sold, fleetShip(501), y.log.credited.length], [[[501, 17, 40]], null, 1], 'the cabin says what the record paid');
  const e = entityOf({ paid: { [cabinSceneName(501)]: 40 } });
  try {
    setActHome(judgedHome(e), e);
    y = yardWith();
    assert.equal((await y.host.act(YARD, 'sell', 501)).ok, true);
    assert.deepEqual([y.log.sold, e.bankAccounts[E].accountGold, e.sceneDecorPaid ?? {}], [[[501, 17, 40]], 40, {}], 'the record paid it into the account');
  } finally {
    setActHome(null);
  }
});

test('the host: through a home a sale\'s decor half is the record\'s - the page credits none and says what it paid (mutants: credited online; the page\'s own figure said; the ship sale unread; the house\'s half unasked; the paid dropped)', () => {
  const m = src('src/scenes/worldModes.js');
  for (const line of [
    'function decorSold(sceneName, region, paid = null) {',
    'const back = paid ?? decorSaleBack(pieces);',
    'if (paid == null && account && back > 0) account.accountGold += back;',
    'decorSold(cabin, bankRegion(), roomSalePaid(cabin));',
    'const back = owned && slot && !slot.crossed ? roomSaleBack(interiorSceneName(slot.mapId, slot.buildingKey)) : null;',
    'if (back) back.then((r) => (!r.ok ? townTalk?.say?.(r.text) : held ? release(r.gold) : sell(r.gold)))',
    '{ decorSold(interiorSceneName(mapId, k), region, paid); removePermanentScene(',
    'const back = decorSold(name, region, paid);',
  ])
    assert.ok(m.includes(line), line);
  assert.ok(src('src/scenes/world.js').includes('cabinSold: (uid, region, paid) => modes?.cabinSold?.(uid, region, paid),'));
});
