// @ts-check
// When a foe's death is a kill (src/scenes/foeKill.js). A Troll's body lies a while and gets up again unless a spell
// burns it, so its fall pays nothing: the kill and its Renown are told once, as the body burns. Driven through a real
// street pool, the foes a game server holds with the socket's frames kept, and the bounty host's packs.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ledRig, playerEntity, settle } from './ledPoolRig.mjs';
import { createBountyHost } from '../../src/scenes/bountyHost.js';
import { createCorpsePrefabs, _resetCorpsePrefabs } from '../../src/scenes/corpseMarker.js';
import { foeFelled, foeKilledForGood, foeSlainByMe, goneForGood, killedForGood, standingNow } from '../../src/scenes/foeKill.js';
import { ledNumberOf, LED_REPORT_MS } from '../../src/scenes/gsLedHost.js';
import { createGsMagicHost } from '../../src/scenes/gsMagicHost.js';
import { clearCustomEnemies } from '../../src/characters/enemy/customEnemies.js';
import { readGsCast, spellKey } from '../../src/net/gsWire.js';
import { renownFoeStruck, setRenownKillHandler, RENOWN_ASSIST_MS, _resetRenownKillsForTests } from '../../src/net/renownTracker.js';
import { boardPostings, bountySites } from '../../src/systems/bounty/bountyBoard.js';
import { installEnemyExpansion, DEX_VENDOR, _resetEnemyExpansion } from '../../src/systems/enemyExpansion/dexInstall.js';
import { BURN_ANSWER_S, BURN_HINT_EVERY_MS, restoreTrollSaveData, trollSaveData, _resetDexTroll } from '../../src/systems/enemyExpansion/dexTroll.js';
import { TROLL_CORPSE } from '../../src/systems/enemyExpansion/trollBody.js';
import { setModSetting, _resetModSettings } from '../../src/systems/modSettings.js';
import { registerPlayerKillListener } from '../../src/systems/playerKills.js';

const TROLL = 272;
const HINT = /Destroy its body with a ranged damage spell/;
/** Six points of damage to health, all of it as it lands, by a missile at one target. */
const BOLT = {
  name: 'Bolt', index: -7002, element: 4, rangeType: 2, custom: true,
  effects: [{ type: 4, subType: 0, durationBase: 0, durationMod: 0, durationPerLevel: 1, chanceBase: 100, chanceMod: 0, chancePerLevel: 1, magnitudeBaseLow: 6, magnitudeBaseHigh: 6, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1 }],
};

/** The game with Enemy Expansion on, and each foe whose Renown paid; both let go when test `t` ends. */
function expansionOn(/** @type {any} */ t) {
  const reset = () => {
    _resetDexTroll();
    _resetCorpsePrefabs();
    _resetEnemyExpansion();
    clearCustomEnemies();
    _resetModSettings();
    _resetRenownKillsForTests();
  };
  reset();
  installEnemyExpansion({ on: true, log: () => {} });
  const paid = /** @type {any[]} */ ([]);
  setRenownKillHandler((foe) => paid.push(foe));
  t.after(reset);
  return paid;
}

/** Runs `fn` with the clock `Date.now` reads at `at()`. */
function clockAt(/** @type {any} */ t, /** @type {() => number} */ at) {
  t.mock.method(Date, 'now', at);
}

/** Two seconds of the foes' clock at a time, for `seconds`, in the pool of `rig`. */
async function wait(/** @type {any} */ rig, /** @type {number} */ seconds) {
  for (let s = 0; s < seconds; s += 0.25) rig.pool.update(0.25, [900, 0, 900], [900, 1.6, 900], { candidates: () => [], playerEntity: rig.pe, playerHeight: 1.8, playerCrouching: false, playerInvisible: false, movingLessThanHalfSpeed: true });
  await settle();
}

/** The player's spell meets the body of `troll`; every save is failed. */
function burn(/** @type {any} */ t, /** @type {any} */ troll, /** @type {any} */ caster = { entity: playerEntity() }) {
  const roll = t.mock.method(Math, 'random', () => 0.99);
  troll.corpsePrefab.struck(BOLT, 5, caster);
  roll.mock.restore();
}

/** A pool of the page's own with no game server, and a Troll the player felled in it. */
async function felledTroll(/** @type {any} */ t) {
  const paid = expansionOn(t);
  const lines = /** @type {string[]} */ ([]);
  const rig = ledRig(t, { pool: { say: (/** @type {string} */ line) => lines.push(line) } });
  const fell = async () => {
    const troll = await rig.pool.spawnFoe(TROLL, [110, 0, 210], { feetGiven: true });
    rig.pool.damageFoe(troll, 100_000, [111, 0, 210]);
    await settle();
    assert.equal(troll.dead, true);
    return troll;
  };
  return { rig, paid, lines, fell, troll: await fell() };
}

test('a Troll the player fells is no kill until its body burns, and then it is one, once', async (t) => {
  const { rig, paid, troll } = await felledTroll(t);
  assert.deepEqual([rig.kills, paid], [[], []], 'its fall pays nothing');
  assert.deepEqual([killedForGood(troll), goneForGood(troll)], [false, false]);
  burn(t, troll);
  assert.deepEqual([rig.kills, paid], [['melee'], [troll]], 'the kill, by the blow that felled it, and its Renown');
  assert.deepEqual([killedForGood(troll), goneForGood(troll)], [true, true]);
  foeKilledForGood(troll, true);
  assert.deepEqual([rig.kills.length, paid.length], [1, 1]);
});

test('a Troll that rises paid nothing, and neither does the next until it burns', async (t) => {
  const { rig, paid, troll } = await felledTroll(t);
  await wait(rig, TROLL_CORPSE.respawnTime + 0.5);
  const risen = standingNow(troll);
  assert.ok(risen !== troll && !risen.dead && risen.mobileType === TROLL);
  assert.deepEqual([rig.kills, paid], [[], []]);
  rig.pool.damageFoe(risen, 100_000, [111, 0, 210]);
  await settle();
  assert.deepEqual([rig.kills, paid], [[], []]);
  burn(t, risen);
  assert.deepEqual([rig.kills, paid], [['melee'], [risen]]);
});

test('with the rise turned off a Troll is killed as it falls', async (t) => {
  const { rig, paid, fell } = await felledTroll(t);
  setModSetting(DEX_VENDOR, 'Cheat.DisableTrollRespawn', true);
  const troll = await fell();
  assert.deepEqual([rig.kills, paid], [['melee'], [troll]]);
});

test('the burn pays the player’s Renown for a Troll another foe felled, and not its kill', async (t) => {
  const { rig, paid } = await felledTroll(t);
  const troll = await rig.pool.spawnFoe(TROLL, [110, 0, 210], { feetGiven: true });
  rig.pool.damageFoe(troll, 100_000, null, null, { fromPlayer: false });
  await settle();
  burn(t, troll);
  assert.deepEqual([rig.kills, paid], [[], [troll]]);
  // a burn that is no spell of the player's pays them nothing
  const other = await rig.pool.spawnFoe(TROLL, [110, 0, 210], { feetGiven: true });
  rig.pool.damageFoe(other, 100_000, null, null, { fromPlayer: false });
  await settle();
  burn(t, other, null);
  assert.deepEqual([rig.kills, paid.length], [[], 1]);
});

test('the player is told how to end a Troll, once a while', async (t) => {
  let now = 1_000_000;
  clockAt(t, () => now);
  const { lines, fell } = await felledTroll(t);
  const hints = () => lines.filter((line) => HINT.test(line)).length;
  assert.equal(hints(), 1);
  now += BURN_HINT_EVERY_MS - 1;
  await fell();
  assert.equal(hints(), 1);
  now += 1;
  await fell();
  assert.equal(hints(), 2);
});

test('a save keeps the kill a body still owes', async (t) => {
  const { troll } = await felledTroll(t);
  const key = 'a body';
  assert.equal(troll.corpsePrefab.owed, 'melee');
  assert.ok(trollSaveData().activeCorpses.every((row) => row.respawnBuffer > 0));
  // a load that names a kind for the body laid next under its key, and one that names none
  for (const [owed, kept] of /** @type {[any, any][]} */ ([['arrow', 'arrow'], [undefined, null], [7, null]])) {
    restoreTrollSaveData({ activeCorpses: [{ key, respawnBuffer: 4, owed }] });
    const body = /** @type {any} */ ({ mobileType: TROLL, dead: true, corpse: true, entity: {} });
    const runner = createCorpsePrefabs({ runs: () => true, body: () => null, rise: async () => true, say() {}, key: () => key });
    runner.mint(body, { archive: TROLL_CORPSE.archive, record: TROLL_CORPSE.record });
    assert.equal(body.corpsePrefab.owed, kept, String(owed));
    assert.equal(trollSaveData().activeCorpses.find((row) => row.key === key)?.owed, kept ?? undefined);
    runner.destroy();
  }
});

test('what a fall owes is counted as of the fall', () => {
  _resetRenownKillsForTests();
  const told = /** @type {any[]} */ ([]);
  const paid = /** @type {any[]} */ ([]);
  registerPlayerKillListener('foekill', (entity, info) => told.push([entity.name, info]));
  setRenownKillHandler((foe) => paid.push(foe.entity.name));
  try {
    const foe = (/** @type {string} */ name, more = {}) => /** @type {any} */ ({ entity: { name, health: 0 }, dead: true, corpse: true, ...more });
    // a blow half a minute old at the burn, but fresh at the fall, pays; one too old at the fall never does
    const [fresh, stale] = [foe('fresh'), foe('stale')];
    renownFoeStruck(fresh, 1000);
    renownFoeStruck(stale, 1000);
    foeFelled(fresh, null, true, 1000 + RENOWN_ASSIST_MS);
    foeFelled(stale, null, true, 1001 + RENOWN_ASSIST_MS);
    foeKilledForGood(fresh);
    foeKilledForGood(stale);
    assert.deepEqual([paid, told], [['fresh'], []]);
    // the picture a kill effect would play over went as the foe fell
    const shown = foe('shown');
    foeFelled(shown, { kind: 'arrow', fx: { at: [1, 2, 3], batch: {} } }, true, 5);
    foeKilledForGood(shown);
    assert.deepEqual(told, [['shown', { kind: 'arrow', fx: { at: [1, 2, 3], batch: null }, foe: shown }]]);
    // another machine's word of my blow, before the body is laid here and after
    const [early, late, plain] = [foe('early'), foe('late'), foe('plain')];
    foeSlainByMe(early, { kind: 'remote' }, true, 5);
    foeFelled(early, null, true, 6);
    foeFelled(late, null, true, 6);
    foeSlainByMe(late, { kind: 'remote' }, true, 7);
    foeSlainByMe(plain, { kind: 'remote' }, false, 7);
    assert.deepEqual(told.slice(1).map(([name]) => name), ['plain']);
    foeKilledForGood(early);
    foeKilledForGood(late);
    assert.deepEqual(told.slice(2).map(([name]) => name), ['early', 'late']);
    // a quest's foe and a world event's count for them as they fall
    for (const mark of [{ isQuestFoe: true }, { _pupQuest: 'q1' }]) foeFelled(foe('quest', mark), { kind: 'melee' }, true, 5);
    assert.deepEqual(told.slice(4).map(([name]) => name), ['quest', 'quest']);
  } finally {
    registerPlayerKillListener('foekill', null);
    _resetRenownKillsForTests();
  }
});

/** A Troll of the page's own that the game server holds as number 1 and calls dead, by the player's blow. */
async function servedTroll(/** @type {any} */ t) {
  const paid = expansionOn(t);
  const lines = /** @type {string[]} */ ([]);
  const rig = ledRig(t, { pool: { say: (/** @type {string} */ line) => lines.push(line) } });
  rig.pe.spells = [BOLT];
  const magic = createGsMagicHost(rig.modes, { live: () => true, send: (/** @type {any} */ f) => rig.sent.push(f) > 0, entity: rig.pe, frameOf: () => ({ at: [100, 0, 200], turn: null }) });
  t.after(() => magic.stop());
  const troll = await rig.heldFoe({ type: TROLL });
  rig.host.foes({ x: [{ i: 1, h: 0, d: 1, v: 'mac-0001' }] });
  await settle();
  assert.equal(troll.dead, true);
  const casts = () => rig.sent.filter((/** @type {any} */ f) => f.t === 'cast');
  const gone = () => rig.sent.filter((/** @type {any} */ f) => f.t === 'gone').length;
  return { rig, paid, lines, troll, casts, gone };
}

test('a body the game server holds is told the spell that met it, and burns by the server’s word alone', async (t) => {
  const { rig, paid, troll, casts, gone } = await servedTroll(t);
  rig.step(LED_REPORT_MS * 2);
  assert.deepEqual([gone(), rig.host.door.held(troll)], [0, true], 'held while it lies');
  burn(t, troll);
  await settle();
  assert.equal(casts().length, 1);
  assert.deepEqual([readGsCast(casts()[0])?.on, casts()[0].h], [[1], spellKey(BOLT)]);
  assert.ok(troll.corpsePrefab?.down, 'the page rolls nothing of its own');
  assert.deepEqual([rig.kills, paid], [[], []]);
  rig.host.foes({ x: [{ i: 1, h: 0, d: 1, bu: 1 }] });
  assert.deepEqual([troll.corpseDestroyed, troll.corpsePrefab], [2, null], 'the server burnt it');
  assert.deepEqual([rig.kills.length, paid], [1, [troll]]);
  rig.step(LED_REPORT_MS * 4);
  assert.deepEqual([gone(), rig.host.door.held(troll)], [1, false], 'and then the server forgets it');
});

test('a spell told to the server holds the rise for its word, and no longer', async (t) => {
  const { rig, troll, gone } = await servedTroll(t);
  await wait(rig, TROLL_CORPSE.respawnTime - 0.5);
  burn(t, troll);
  await wait(rig, BURN_ANSWER_S - 0.5);
  assert.ok(troll.corpsePrefab?.down);
  await wait(rig, 1);
  assert.notEqual(standingNow(troll), troll, 'no word came: it rose');
  assert.deepEqual(rig.kills, []);
  rig.step(LED_REPORT_MS * 4);
  assert.equal(gone(), 1);
});

test('a body that may yet get up is asked for in the next room, and one that burnt is not', async (t) => {
  const { rig, troll } = await servedTroll(t);
  const carried = () => rig.sent.filter((/** @type {any} */ f) => f.t === 'stand' && f.cy === 1);
  rig.host.welcome(true, 'interior:m1.2');
  rig.step(LED_REPORT_MS * 4);
  assert.deepEqual(carried().map((/** @type {any} */ f) => f.n), [ledNumberOf(troll)]);
  rig.host.stood({ t: 'stood', n: ledNumberOf(troll), i: 5 });
  assert.equal(troll._gs, 5);
  rig.host.foes({ x: [{ i: 5, h: 0, d: 1, bu: 1 }] });
  assert.equal(troll.corpseDestroyed, 2);
  rig.step(LED_REPORT_MS * 6);
  rig.host.welcome(true, 'interior:m1.2');
  rig.step(LED_REPORT_MS * 8);
  assert.equal(carried().length, 1);
});

/** A bounty host at a posting of one pack, whose pack stands as `foes`. */
function bountyOf(/** @type {any[]} */ foes) {
  const town = { px: 300, py: 200, name: 'Daggerfall' };
  const land = () => true;
  const sites = bountySites(town.px, town.py, land);
  for (let day = 900; day < 1000; day++) {
    const posting = boardPostings({ day, ...town, level: 5, sites }).find((row) => row.count < 6 && row.kind !== 'dungeon');
    if (!posting) continue;
    const stood = /** @type {number[]} */ ([]);
    const host = createBountyHost(/** @type {any} */ ({
      now: () => day * 1440 + 60, level: () => 5, entity: () => ({ goldPieces: 0, items: [] }), townName: () => town.name, siteOk: land,
      playerPixel: () => ({ x: posting.target.px, y: posting.target.py }), canStand: () => true, foePool: () => foes,
      standPack: () => { stood.push(1); return { foes: Promise.resolve([...foes]), dx: 0, dz: 80 }; },
      say: () => {}, showNotice: () => true, openBoardWindow: () => {}, rolls: () => 0.3,
    }));
    assert.equal(host.take(posting.id).ok, true);
    return { host, stood, killed: () => host._ledger().held[0]?.killed ?? null };
  }
  throw new Error('no small posting');
}

test('a bounty’s pack keeps a Troll that got up, and counts it when it is killed for good', async () => {
  const beast = (more = {}) => /** @type {any} */ ({ dead: false, corpse: false, entity: { health: 10 }, ...more });
  const [troll, risen, other] = [beast(), beast(), beast()];
  const pool = [troll, other];
  const { host, stood, killed } = bountyOf(pool);
  host.tick(1);
  await settle();
  const fall = (/** @type {any} */ foe) => {
    Object.assign(foe, { dead: true, corpse: true, corpsePrefab: { down: true } });
    foeFelled(foe, null, true);
  };
  fall(troll);
  host.tick(1);
  assert.equal(killed(), 0, 'a body that may yet get up is no kill');
  // it rose as another foe, which the pack follows
  Object.assign(troll, { corpse: false, corpsePrefab: null, _roseAs: risen });
  pool.splice(0, 1, risen);
  host.tick(1);
  assert.equal(killed(), 0);
  fall(risen);
  risen.corpsePrefab = null;
  foeKilledForGood(risen);
  host.tick(1);
  assert.deepEqual([killed(), stood.length], [1, 1], 'burnt: counted, and the pack is still the one that stood');
});
