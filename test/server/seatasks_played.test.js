// A harbour's bounty, hunt, salvage and survey where the server holds the fleet (systems/naval/seaTasks.js): taken off
// the board by its act at the port that posted it, moved by the fights the server counts (a bounty, a hunt) or by its
// act where the seat stands (a ship studied in the crown's waters, a wreck's cask), and paid once by the home within
// its term. The honest captain works a survey and a hunt through the harbour office and is paid with no coin of the
// page's; the cheats take an offer of another kind or at a forged pay, count a ship ended before the take, a merchant
// or one ended twice, claim a hunt's kill with no fight, study from the wrong waters, haul from far off the wreck and
// work a contract past its term. Played through the real home, vault, account service and judge.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { claimModeNow } from '../../server/src/characterHome.js';
import { standHome } from '../homeHarness.mjs';
import { holdGroups, groupsHeard } from '../../src/net/realm/heldGroups.js';
import { holdAllSkills, FIELD_LAWS } from '../../src/net/realm/saveOwners.js';
import { setActHome, doAct } from '../../src/systems/realmActs.js';
import { seaCraft } from '../../src/scenes/seaHeld.js';
import { createHarbourOffice } from '../../src/scenes/harbourOffice.js';
import { createCaptainLedger } from '../../src/systems/naval/captainLedger.js';
import { boardStream, payOf, TERM_DAYS } from '../../src/systems/naval/harbourBoard.js';
import { SEA_RULES } from '../../src/systems/naval/seaActs.js';
import { seaTasksOf, seaTaskOf, TASK_KINDS, TASK_STATE } from '../../src/systems/naval/seaTasks.js';
import { fightRowOf, FIGHT_STATE } from '../../src/systems/naval/seaFight.js';
import { SHIP_CLASSES } from '../../src/systems/naval/navalShips.js';
import { yardCrownAt } from '../../src/systems/yardActs.js';
import { sharedClassicMinutes, ONLINE_MINUTES_PER_MS, WORLD_CELL } from '../../src/net/wire.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const R = (/** @type {number} */ n) => n.toString(16).padStart(64, '0');
const settle = async () => {
  for (let n = 0; n < 60; n++) await new Promise((r) => setImmediate(r));
};
const until = async (/** @type {() => boolean} */ done) => {
  for (let n = 0; n < 5000 && !done(); n++) await new Promise((r) => setImmediate(r));
};
/** The judge's clock, moved on by hand. */
const realNow = Date.now;
let clock = realNow();
const tick = (/** @type {number} */ ms) => {
  clock += ms;
};
const clockOn = () => {
  Date.now = () => clock;
};
const clockOff = () => {
  Date.now = realNow;
};
const today = () => Math.floor(sharedClassicMinutes(Date.now()) / 1440);
const BASE = structuredClone({ ...playerEntity });
/** A ship of the record: a Small Ship, five long guns a side, her whole crew aboard. */
const SHIP = { u: 5, h: 2, v: 1000 };
const sheetOf = () => Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone(BASE), { goldPieces: 100, items: [], yardShips: [structuredClone(SHIP)] });
const free = () => {
  holdGroups([]);
  holdAllSkills(false);
  setActHome(null);
};
const SLOOP = SHIP_CLASSES.findIndex((c) => c.id === 'pirateSloop');
const COASTER = SHIP_CLASSES.findIndex((c) => c.id === 'merchantCoaster');
/** A port in world cell 6,6 whose board today posts a hunt and a survey among its first three kinds, its seat, and
 *  its board's place of each kind today. */
const PORT = (() => {
  for (let x = 98; x < 104; x++)
    for (let y = 98; y < 104; y++) {
      const first = boardStream({ key: `${x},${y}` }, today()).kinds.slice(0, 3);
      if (first.includes('hunt') && first.includes('survey')) return { key: `${x},${y}`, name: 'Testport', px: x, py: y, region: 17 };
    }
  throw new Error('no port posts a hunt and a survey today');
})();
const SEAT = 'world:6,6';
const FAR = 'world:20,6';
const placeOf = (/** @type {string} */ kind, day = today()) => boardStream({ key: PORT.key }, day).kinds.indexOf(kind);
const idOf = (/** @type {string} */ kind, day = today()) => `${PORT.key}:${day}:${placeOf(kind, day)}`;
/** A bounty's and a wreck's site, five pixels east of the port. */
const SITE = { x: PORT.px + 5, y: PORT.py };
/** A meeting at map pixel `at`, a pirate sloop unless `c`. */
const meetAt = (/** @type {number} */ s, at = SITE, c = SLOOP) => ({ s, c, x: at.x, y: at.y, w: 0 });
const broadside = (/** @type {number} */ s, /** @type {number} */ v) => ({ s, u: SHIP.u, d: 0, l: 0, v, z: [0, 0, 0, 0, 0], p: [1, 0, 0, 0] });
/** The rules' own run: ship `s` sunk by broadsides at the reload. @param {any} e @param {number} s */
function sinkRules(e, s, v0 = 1) {
  let v = v0;
  for (; fightRowOf(e, s)[5] < FIGHT_STATE.sunk; v++) {
    tick(10_000);
    assert.equal(SEA_RULES.seaShot(e, { r: R(v), ...broadside(s, v) }).ok, true);
  }
  return v;
}
/** The take's arguments of kind `kind` at the board's pay at the first rank. @param {string} kind @param {number} level */
function takeOf(kind, level, o = {}) {
  const need = kind === 'bounty' ? 1 : 3;
  const px = Math.max(Math.abs(SITE.x - PORT.px), Math.abs(SITE.y - PORT.py));
  const pay =
    kind === 'bounty' ? payOf('bounty', { level, size: SHIP_CLASSES[SLOOP].cargo, px }) : kind === 'salvage' ? payOf('salvage', { level, need, px }) : payOf(kind, { level, need });
  return { o: idOf(kind), k: TASK_KINDS.indexOf(kind), p: pay, d: need, x: SITE.x, y: SITE.y, c: kind === 'bounty' ? SLOOP : -1, ...o };
}

test("a harbour contract's rules: taken once off a board that posts its kind at the board's pay; a bounty and a hunt done by ships the fights ended after the take, each ship one contract's deed; a survey by ships studied once each, a salvage by its casks; paid once, and nothing past its term (mutants: the kind unread; the pay unread; a ship met before the take counted; a merchant counted; one ship two contracts' deed; the term unread; paid twice)", { skip }, (t) => {
  t.after(clockOff);
  clockOn();
  const e = sheetOf();
  const lv = e.level ?? 1;
  assert.equal(SEA_RULES.taskTake(e, takeOf('survey', lv, { o: idOf('hunt') })).ok, false, 'an offer of another kind');
  assert.equal(SEA_RULES.taskTake(e, takeOf('hunt', lv, { p: takeOf('hunt', lv).p + 5 })).ok, false, 'a forged pay');
  assert.equal(SEA_RULES.taskTake(e, takeOf('hunt', lv, { d: 5, p: payOf('hunt', { level: lv, need: 5 }) })).ok, false, 'more than a hunt needs');
  const size = SHIP_CLASSES[SLOOP].cargo;
  assert.equal(SEA_RULES.taskTake(e, takeOf('bounty', lv, { x: PORT.px + 20, p: payOf('bounty', { level: lv, size, px: 20 }) })).ok, false, "a site past the board's ring");
  const flagship = SHIP_CLASSES.findIndex((c) => c.id === 'pirateFlagship');
  assert.equal(SEA_RULES.taskTake(e, takeOf('bounty', lv, { c: flagship, p: payOf('bounty', { level: lv, size: SHIP_CLASSES[flagship].cargo, px: SITE.x - PORT.px }) })).ok, false, 'a quarry the board never posts at this level');
  // a pirate ended before the hunt was taken counts nothing for it, nor one met before it and ended after
  assert.equal(SEA_RULES.seaMeet(e, meetAt(1)).ok, true);
  assert.ok(sinkRules(e, 1, 1) < 50);
  assert.equal(SEA_RULES.seaMeet(e, meetAt(7)).ok, true);
  assert.equal(SEA_RULES.taskTake(e, takeOf('hunt', lv)).ok, true);
  assert.equal(SEA_RULES.taskTake(e, takeOf('hunt', lv)).ok, false, 'taken twice');
  assert.equal(SEA_RULES.taskTake(e, takeOf('bounty', lv)).ok, true);
  assert.ok(sinkRules(e, 7, 50) < 100);
  assert.equal(seaTaskOf(e, idOf('hunt'))[4], 0, 'a ship ended before the take, and one met before it');
  assert.equal(seaTaskOf(e, idOf('bounty'))[4], 0, 'nor the bounty');
  // the bounty's quarry: her class in her waters, the bounty's deed before the hunt's
  const gold = e.goldPieces;
  assert.equal(SEA_RULES.seaMeet(e, meetAt(2)).ok, true);
  sinkRules(e, 2, 100);
  assert.equal(seaTaskOf(e, idOf('bounty'))[5], TASK_STATE.paid, 'the bounty paid');
  assert.equal(e.goldPieces - gold >= takeOf('bounty', lv).p, true);
  assert.equal(seaTaskOf(e, idOf('hunt'))[4], 0, "one ship one contract's deed");
  // a merchant is no pirate; pirates ended after the take, sunk or taken, are the hunt's
  assert.equal(SEA_RULES.seaMeet(e, meetAt(3, SITE, COASTER)).ok, true);
  sinkRules(e, 3, 200);
  assert.equal(seaTaskOf(e, idOf('hunt'))[4], 0, 'a merchant');
  for (const s of [4, 5]) {
    assert.equal(SEA_RULES.seaMeet(e, meetAt(s)).ok, true);
    sinkRules(e, s, s * 100);
  }
  assert.equal(seaTaskOf(e, idOf('hunt'))[4], 2);
  assert.equal(SEA_RULES.seaMeet(e, meetAt(6)).ok, true);
  for (let v = 600; fightRowOf(e, 6)[5] === FIGHT_STATE.afloat; v++) {
    tick(10_000);
    assert.equal(SEA_RULES.seaShot(e, { r: R(v), ...broadside(6, v), z: [0] }).ok, true);
  }
  if (fightRowOf(e, 6)[5] === FIGHT_STATE.struck) assert.equal(SEA_RULES.seaTake(e, { r: R(9), s: 6 }).ok, true);
  const hunt = seaTaskOf(e, idOf('hunt'));
  assert.equal(hunt[5], TASK_STATE.paid, 'the hunt paid at its need');
  assert.deepEqual(hunt[12], [4, 5, 6]);
  assert.equal(FIELD_LAWS.seaFights(e.seaFights), true);
  // a survey: each ship once; a salvage: its casks
  assert.equal(SEA_RULES.taskTake(e, takeOf('survey', lv)).ok, true);
  assert.equal(SEA_RULES.taskStudy(e, { o: idOf('survey'), s: 11 }).ok, true);
  assert.equal(SEA_RULES.taskStudy(e, { o: idOf('survey'), s: 11 }).ok, true);
  assert.equal(seaTaskOf(e, idOf('survey'))[4], 1, 'a ship studied twice counts once');
  const before = e.goldPieces;
  assert.equal(SEA_RULES.taskStudy(e, { o: idOf('survey'), s: 12 }).ok, true);
  assert.equal(SEA_RULES.taskStudy(e, { o: idOf('survey'), s: 13 }).ok, true);
  assert.equal(e.goldPieces, before + takeOf('survey', lv).p, 'the survey paid');
  assert.equal(SEA_RULES.taskStudy(e, { o: idOf('survey'), s: 14 }).ok, false, 'paid twice');
  assert.equal(SEA_RULES.taskTake(e, takeOf('salvage', lv)).ok, true);
  for (let n = 0; n < 3; n++) assert.equal(SEA_RULES.taskHaul(e, { o: idOf('salvage') }).ok, true);
  assert.equal(seaTaskOf(e, idOf('salvage'))[5], TASK_STATE.paid);
  assert.equal(SEA_RULES.taskHaul(e, { o: idOf('salvage') }).ok, false, 'a cask past its need');
  assert.equal(FIELD_LAWS.seaFights(e.seaFights), true);
  // a hunt past its term counts and pays nothing
  const f = sheetOf();
  assert.equal(SEA_RULES.taskTake(f, takeOf('hunt', lv)).ok, true);
  tick(Math.ceil(((TERM_DAYS.hunt + 1) * 1440) / ONLINE_MINUTES_PER_MS));
  for (const s of [21, 22, 23]) {
    assert.equal(SEA_RULES.seaMeet(f, meetAt(s)).ok, true);
    sinkRules(f, s, s * 100);
  }
  assert.equal(seaTasksOf(f).length, 1);
  assert.equal(seaTasksOf(f).every((r) => r[4] === 0), true, 'past its term');
  assert.equal(SEA_RULES.taskDrop(f, { o: seaTasksOf(f)[0][0] }).ok, true);
  assert.equal(seaTasksOf(f).length, 0);
});

/** A home with claims on, the stock's whole law and the fleet held, seated at `room`, the real judge behind it. */
async function homeIn(room = SEAT) {
  const A = await standHome('on', snapshotPlayer(sheetOf()));
  A.env.OWN_MODE = 'fleet:server';
  A.env.STOCK_LAW = 'all';
  claimModeNow(A.env);
  A.env.GS_JUDGE_KEY = 'k'.repeat(40);
  A.env.JUDGE = { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), /** @type {any} */ (judgeCtx)).body) };
  await A.home._seat(room, true);
  let n = 0;
  const ask = async (/** @type {string} */ k, /** @type {any} */ a) => {
    n += 1;
    await A.send({ t: 'do', n, k, a: { i: U(1000 + n), ...a } });
    await settle();
    return A.ws.all('did').find((f) => f.n === n);
  };
  const saved = () => JSON.parse(A.home.held.save);
  const move = async (/** @type {string} */ from, /** @type {string} */ to) => {
    await A.home._seat(from, false);
    await A.home._seat(to, true);
    await settle();
  };
  return { ...A, ask, saved, move, level: () => saved().level ?? 1 };
}
/** A world cell none of whose corners lie in crown `name`'s waters. @param {string} name */
function otherWaters(name) {
  for (let cx = 0; cx < 60; cx++)
    for (const cy of [6, 10, 20]) {
      const corners = [[0, 0], [1, 0], [0, 1], [1, 1], [0.5, 0.5]].map(([u, v]) => yardCrownAt((cx + u) * WORLD_CELL, (cy + v) * WORLD_CELL));
      if (corners.every((c) => c !== name)) return `world:${cx},${cy}`;
    }
  throw new Error('no other waters');
}

test("the cheats through the real home: a contract taken far from its port, a hunt's kill claimed with no fight, a survey from the wrong waters, a salvage hauled far off the wreck are refused, and nothing is paid (mutants: the port's seat unread; the survey's waters unread; the wreck's seat unread)", { skip }, async (t) => {
  t.after(clockOff);
  clockOn();
  const X = await homeIn(FAR);
  const lv = X.level();
  assert.equal((await X.ask('taskTake', takeOf('survey', lv)))?.ok, false, 'taken far from its port');
  await X.move(FAR, SEAT);
  for (const kind of ['survey', 'salvage', 'hunt']) assert.equal((await X.ask('taskTake', takeOf(kind, lv)))?.ok, true, kind);
  const gold = X.saved().goldPieces;
  // the page has no act that counts a kill: a ship it never fought moves nothing
  assert.equal((await X.ask('taskStudy', { o: idOf('hunt'), s: 1 }))?.ok, false, "a hunt's kill as a study");
  assert.equal((await X.ask('taskHaul', { o: idOf('hunt') }))?.ok, false, "a hunt's kill as a cask");
  assert.equal(seaTaskOf(X.saved(), idOf('hunt'))[4], 0);
  const crown = seaTaskOf(X.saved(), idOf('survey'))[10];
  const away = otherWaters(/** @type {any} */ (['Daggerfall', 'Sentinel', 'Wayrest'])[crown] ?? 'Daggerfall');
  await X.move(SEAT, away);
  assert.equal((await X.ask('taskStudy', { o: idOf('survey'), s: 1 }))?.ok, false, 'a survey from the wrong waters');
  assert.equal((await X.ask('taskHaul', { o: idOf('salvage') }))?.ok, false, 'a cask hauled far off the wreck');
  await X.move(away, SEAT);
  for (const s of [1, 2, 3]) assert.equal((await X.ask('taskStudy', { o: idOf('survey'), s }))?.ok, true);
  for (let n = 0; n < 3; n++) assert.equal((await X.ask('taskHaul', { o: idOf('salvage') }))?.ok, true);
  assert.equal(X.saved().goldPieces, gold + takeOf('survey', lv).p + takeOf('salvage', lv).p, 'the honest work paid, the cheats nothing');
  assert.equal((await X.ask('taskHaul', { o: idOf('salvage') }))?.ok, false, 'paid twice');
});

test('the honest captain through the harbour office: a survey and a hunt taken by their acts, studied by the glass and hunted by the fights the server counts, ended on the ledger when the record pays, with no coin of the page\'s (mutants: the contract the page\'s own; the record\'s pay unread)', { skip }, async (t) => {
  t.after(() => {
    free();
    clockOff();
  });
  clockOn();
  const X = await homeIn(SEAT);
  const entity = sheetOf();
  let n = 500;
  setActHome({
    act: async (/** @type {string} */ k, /** @type {any} */ a, /** @type {any} */ settled) => {
      n += 1;
      const mine = n;
      await X.send({ t: 'do', n: mine, k, a });
      await until(() => X.ws.all('did').some((f) => f.n === mine));
      return settled(X.ws.all('did').find((f) => f.n === mine), false);
    },
  }, entity);
  groupsHeard({ hg: ['fleet'] });
  const L = createCaptainLedger();
  const said = /** @type {string[]} */ ([]);
  const credited = /** @type {any[]} */ ([]);
  const here = { ...PORT, crown: 'Daggerfall' };
  const office = createHarbourOffice({
    ledger: L,
    now: () => 0,
    day: () => today(),
    level: () => X.level(),
    gold: () => entity.goldPieces,
    credit: (/** @type {number} */ g, /** @type {any} */ kind) => credited.push([g, kind]),
    mid: (/** @type {string} */ text) => said.push(text),
    port: () => here,
    ports: () => [here],
    seaAt: () => true,
  });
  const offers = office.board();
  const survey = offers.find((/** @type {any} */ o) => o.kind === 'survey');
  const hunt = offers.find((/** @type {any} */ o) => o.kind === 'hunt');
  assert.ok(survey && hunt, offers.map((/** @type {any} */ o) => o.kind).join());
  for (const o of [survey, hunt]) {
    const took = await office.take(o.id);
    assert.equal(took.ok, true, took.text);
  }
  assert.equal(seaTasksOf(X.saved()).length, 2);
  const gold = X.saved().goldPieces;
  for (let s = 1; s <= survey.need; s++) office.event({ type: 'study', crown: 'Daggerfall', seed: 900 + s });
  await until(() => seaTaskOf(X.saved(), survey.id)?.[5] === TASK_STATE.paid);
  assert.equal(seaTaskOf(X.saved(), survey.id)[5], TASK_STATE.paid);
  // pirates the fights sink are the hunt's; the page's own word of their end moves nothing of it
  for (let s = 1; s <= hunt.need; s++) {
    office.event({ type: 'end', act: 'sink', faction: 'pirate', crown: 'Daggerfall', bounty: null });
    assert.equal((await doAct(entity, 'seaMeet', meetAt(40 + s), { half: () => null })).ok, true);
    for (let v = s * 100; (fightRowOf(X.saved(), 40 + s)?.[5] ?? 0) < FIGHT_STATE.sunk; v++) {
      tick(10_000);
      assert.equal((await seaCraft('seaShot', broadside(40 + s, v))).ok, true);
    }
  }
  assert.equal(seaTaskOf(X.saved(), hunt.id)[5], TASK_STATE.paid);
  await until(() => entity.seaFights?.c?.every((/** @type {any[]} */ r) => r[5] === TASK_STATE.paid) === true);
  office.tick();
  await until(() => said.filter((s) => s.startsWith('Contract done')).length >= 2);
  assert.equal(said.filter((s) => s.startsWith('Contract done')).length, 2, said.join(' | '));
  assert.deepEqual(L.contracts(), [], 'off the ledger');
  assert.equal(X.saved().goldPieces, gold + survey.pay + hunt.pay, "the home paid the board's purses");
  assert.deepEqual(credited, [], 'the page paid nothing of its own');
});
