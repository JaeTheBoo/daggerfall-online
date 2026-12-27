// Whose kill a held foe's death is, and what a blow the game server rolled takes off the page's copy
// (scenes/gsLedHost.js, scenes/gsLedWord.js, scenes/exteriorFoes.js ledLand and ledSync). The server's number passed
// its own doors, so the page's copy takes it whole: a copy that took less outlived the server's foe and died by the
// record as nobody's kill, which counted for no hunt, no pass and no set power.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ledRig, ownerPool, settle, summonWatch, ME, MATE, ROOM } from './ledPoolRig.mjs';
import { ledMarks, ledNumberOf } from '../../src/scenes/gsLedHost.js';
import { giveBossTraits, bossWardShare, tickBossClock } from '../../src/systems/bossTraits.js';
import { createDungeonLed } from '../../src/scenes/gsDungeonLed.js';
import { LED_VERDICT, ledDeathBlow } from '../../src/systems/ledDoor.js';
import { foeThornsLimit } from '../../src/systems/foeThorns.js';
import { setPlayerDoor } from '../../src/systems/playerDoor.js';

/** `f` stood as an elite with `traits`, as its ask names it. */
const elite = (traits) => (f) => {
  f.entity.eliteFoe = true;
  giveBossTraits(f.entity, traits);
  f._gsMarks = JSON.stringify(ledMarks(f));
};

test('held foes: alone, the verdict that takes a plain foe’s last health is this player’s kill', async (t) => {
  const R = ledRig(t);
  const rat = await R.heldFoe({ health: 30 });
  R.swing(rat, 30);
  assert.equal(rat.dead, true);
  assert.deepEqual(R.kills, ['melee']);
  assert.equal(rat.killedBy, 'player');
});

test('held foes: a warded elite’s copy takes the server’s number whole, so the killing verdict is this player’s kill', async (t) => {
  tickBossClock(1000, false);
  const R = ledRig(t);
  const foe = await R.heldFoe({ health: 30, before: elite(['warded']) });
  assert.ok(foe.entity.bossWard, 'the page’s copy stands a ward of its own');
  R.swing(foe, 12);
  assert.equal(foe.entity.health, 18, 'the ward of the page’s copy took no share of the server’s 12');
  R.swing(foe, 18);
  assert.equal(foe.dead, true, 'the copy fell with the server’s foe');
  assert.deepEqual(R.kills, ['melee']);
  assert.equal(foe.killedBy, 'player');
});

test('held foes: a thorned elite’s thorns hurt the striker once a verdict, at the verdict’s play', async (t) => {
  const R = ledRig(t);
  const foe = await R.heldFoe({ health: 40, before: elite(['thorned']) });
  R.swing(foe, 10);
  assert.equal(R.hurts.length, 1, `the thorns came ${R.hurts.length} times for one blow`);
  assert.equal(foe.entity.health, 30);
});

test('held foes: a thorned elite’s thorns for a great blow are held to the player’s limit, and the foe takes the blow whole', async (t) => {
  const R = ledRig(t);
  setPlayerDoor({ player: () => R.pe });
  t.after(() => setPlayerDoor(null));
  const foe = await R.heldFoe({ health: 9000, before: elite(['thorned']) });
  R.swing(foe, 8000);
  assert.deepEqual(R.hurts, [foeThornsLimit(R.pe)]);
  assert.equal(foe.entity.health, 1000);
});

test('held foes: a Shield on the page’s copy and a mini boss’s share take nothing off the server’s number', async (t) => {
  const R = ledRig(t);
  const shielded = await R.heldFoe({ health: 30 });
  shielded.entity.activeEffects = [{ kind: 'shield', shieldRemaining: 50 }];
  R.swing(shielded, 12);
  assert.deepEqual([shielded.entity.health, shielded.entity.activeEffects[0].shieldRemaining], [18, 50]);
  // a master whose circle stands takes a share of a blow of the page's: never of the server's number
  shielded.circleWard = () => true;
  R.swing(shielded, 10);
  assert.equal(shielded.entity.health, 8);
  R.host.stop();
  const B = ledRig(t);
  const boss = await B.heldFoe({ health: 3000, before: (f) => {
    Object.assign(f.entity, { eliteFoe: true, staffBoss: true, maxHealth: 3000 });
    f._gsMarks = JSON.stringify(ledMarks(f));
  } });
  B.swing(boss, 100);
  assert.equal(boss.entity.health, 2900, 'the server took the boss’s share already');
});

test('held foes: a watchman the record says this player felled is this player’s deed, another’s a peer’s', async (t) => {
  for (const [v, by] of [[ME, 'player'], [MATE, 'peer'], [undefined, 'other']]) {
    const R = ledRig(t, { watch: true });
    const at = [110, 0, 210];
    R.host.welcome(true, ROOM);
    R.step(0, at);
    await summonWatch(R.pool, [110, 0, 211], at);
    const g = R.pool.guards[0];
    const stand = R.last('stand');
    R.host.stood({ t: 'stood', n: stand.n, i: 4 });
    R.host.foes({ x: [{ i: 4, ld: 1, an: stand.n, ao: ME, h: 40, k: 40, d: 0 }] });
    R.host.foes({ x: [{ i: 4, h: 0, d: 1, ...(v ? { v } : {}) }] });
    assert.deepEqual([g.dead, g.killedBy], [true, by], `v ${v}`);
    R.host.stop();
  }
});

test('held foes: the server’s record sets a held elite’s ward and turns its wrath on the page’s copy', async (t) => {
  tickBossClock(1000, false);
  const R = ledRig(t);
  const foe = await R.heldFoe({ health: 30, before: elite(['warded']) });
  R.host.foes({ x: [{ i: 1, h: 30, d: 0, bv: 40 }] });
  assert.equal(bossWardShare(foe.entity), 40, 'the ward shows the share the server holds');
  const wrath = ledRig(t);
  const angry = await wrath.heldFoe({ health: 30, before: elite(['wrathful']) });
  const scale = angry.entity.damageScale ?? 1;
  wrath.host.foes({ x: [{ i: 1, h: 30, d: 0, bw: 1 }] });
  assert.equal(angry.entity.bossWrath, true);
  const turned = angry.entity.damageScale;
  assert.ok(turned > scale, 'its blows weigh as the server’s wrath weighs them');
  wrath.host.foes({ x: [{ i: 1, h: 29, d: 0, bw: 1 }] });
  assert.equal(angry.entity.damageScale, turned, 'a second record turns it no further');
});

test('held foes: a mate’s blow first, then mine: the copy takes the mate’s from the server’s record, never from the relay, and the kill is mine', async (t) => {
  const R = ledRig(t);
  const rat = await R.heldFoe({ health: 30 });
  const sent = R.sent.length;
  assert.equal(R.pool.applyHit(MATE, { k: ROOM, i: rat.seq, dmg: 4, kind: 'melee' }), true);
  assert.deepEqual([rat.entity.health, R.sent.length], [30, sent], 'the mate’s own seat tells the server: this page lands and tells nothing');
  R.host.foes({ x: [{ i: 1, h: 26, d: 0 }] });
  assert.equal(rat.entity.health, 26, 'two fighters weigh nothing off a blow the server holds the health of');
  R.swing(rat, 26);
  assert.equal(rat.dead, true);
  assert.deepEqual(R.kills, ['melee']);
});

test('held foes: a mate’s killing blow fells my copy by the server’s record, which names the mate', async (t) => {
  const R = ledRig(t);
  const rat = await R.heldFoe({ health: 30 });
  R.swing(rat, 4);
  R.pool.applyHit(MATE, { k: ROOM, i: rat.seq, dmg: 26, kind: 'melee' });
  assert.equal(rat.dead, false, 'the relayed number lands nothing on a held foe');
  R.host.foes({ x: [{ i: 1, h: 0, d: 1, v: MATE }] });
  assert.equal(rat.dead, true);
  assert.equal(rat.killedBy, 'peer');
  assert.deepEqual(R.kills, []);
});

test('held foes: a death the record calls on a standing copy is mine where it names me, a peer’s where it names another, nobody’s where it names none', async (t) => {
  for (const [v, kills, by] of [[ME, ['melee'], 'player'], [MATE, [], 'peer'], [undefined, [], 'other'], ['', [], 'other']]) {
    const R = ledRig(t);
    const rat = await R.heldFoe({ health: 30 });
    R.host.foes({ x: [{ i: 1, h: 0, d: 1, ...(v === undefined ? {} : { v }) }] });
    assert.equal(rat.dead, true, `v ${v}`);
    assert.deepEqual(R.kills, kills, `v ${v}`);
    assert.equal(rat.killedBy, by, `v ${v}`);
    R.host.stop();
  }
});

test('held foes: a page the server names nobody takes no record’s death as its own, and its own killing verdict is still its kill', async (t) => {
  const R = ledRig(t, { self: null });
  const rat = await R.heldFoe({ health: 30 });
  R.host.foes({ x: [{ i: 1, h: 0, d: 1 }] });
  assert.equal(rat.dead, true);
  assert.deepEqual(R.kills, []);
  R.host.stop();
  const alone = ledRig(t, { self: null });
  const mine = await alone.heldFoe({ health: 30 });
  alone.swing(mine, 30);
  assert.deepEqual(alone.kills, ['melee']);
});

test('held foes: my blow fells a mate’s foe: the record that names me counts my kill once on my puppet of it', async (t) => {
  const theirs = ownerPool(ME);
  const foe = await theirs.spawnFoe(0, [110, 0, 210], { feetGiven: true, yaw: 0 });
  const R = ledRig(t, { self: MATE });
  R.host.welcome(true, ROOM);
  R.step();
  R.pool.applyFoes(ME, theirs.foesFrame(true));
  await settle();
  R.pool.applyFoes(ME, theirs.foesFrame(true));
  await settle();
  R.step();
  const puppet = R.pool.foes.find((f) => f.puppet === ME);
  assert.ok(puppet, 'the mate’s foe stands here as a puppet');
  R.host.foes({ x: [{ i: 7, ld: 1, an: ledNumberOf(foe), ao: ME, h: 30, k: 30, d: 0 }] });
  assert.equal(puppet._gs, 7, 'the puppet is bound to the server’s number');
  R.host.foes({ x: [{ i: 7, h: 0, d: 1, v: ME }] });
  assert.deepEqual(R.kills, [], 'its owner’s kill is none of mine');
  R.host.foes({ x: [{ i: 7, h: 0, d: 1, v: MATE }] });
  R.host.foes({ x: [{ i: 7, h: 0, d: 1, v: MATE }] });
  assert.deepEqual(R.kills, ['remote']);
});

test('held foes: a dungeon’s loose stand lands a record’s death by whose blow it names', () => {
  const landed = [];
  const foe = { _loose: 1, entity: { health: 9, maxHealth: 9 } };
  const led = createDungeonLed([foe], () => 1, (f, d, _feet, _dir, how) => landed.push([d, how]), () => {});
  led.pool.sync(foe, { h: 0, d: 1 }, false, true);
  led.pool.sync(foe, { h: 0, d: 1 }, true, false);
  led.pool.sync(foe, { h: 0, d: 1 });
  assert.deepEqual(landed.map(([, how]) => [how.fromPlayer, how.peer === true, how.bypassShield]), [[true, false, true], [true, true, true], [false, false, true]]);
});

test('held foes: the terms a pool lands the server’s numbers by', () => {
  assert.deepEqual(LED_VERDICT, { whole: true, bypassShield: true });
  assert.deepEqual(ledDeathBlow(false, true), { bypassShield: true, fromPlayer: true, peer: false });
  assert.deepEqual(ledDeathBlow(true, false), { bypassShield: true, fromPlayer: true, peer: true });
  assert.deepEqual(ledDeathBlow(), { bypassShield: true, fromPlayer: false, peer: false });
});
