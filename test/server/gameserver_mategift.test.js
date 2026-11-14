// A spell given to a party mate wherever the server counts health: a dungeon, a building and a cell of open country
// (src/scenes/gsMagicHost.js, game-server/src/spells.js, seatVitals.js). The healer's page is the real cast engine on
// the real magic host, its frames read by the server's own reader; the mate's page lands the gift by its own roll and
// reports its health through the real vitals host. The server must credit what it heard, and cut nothing.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { openRoom, skip, CELL, SHOP, CEMETERY } from './spellSeats.mjs';
import { createGsMagicHost } from '../../src/scenes/gsMagicHost.js';
import { createGsVitalsHost } from '../../src/scenes/gsVitalsHost.js';
import { createPlayerMagic } from '../../src/scenes/hostMagic.js';
import { setServedCasts, servedCasts } from '../../src/systems/servedCasts.js';
import { setLedHost } from '../../src/systems/ledDoor.js';
import { applySpell, hasActiveEffect } from '../../src/systems/effects.js';
import { allyCastSpell } from '../../src/systems/allyCast.js';
import { maxFatigue } from '../../src/systems/statMods.js';
import { VIT_PVE } from '../../game-server/src/seatVitals.js';

const HEAL = 64;
const SHIELD = 17;
const FREE_ACTION = 10;
const made = (type, subType, o = {}) => ({
  type, subType, durationBase: 4, durationMod: 0, durationPerLevel: 1, chanceBase: 100, chanceMod: 0, chancePerLevel: 1,
  magnitudeBaseLow: 20, magnitudeBaseHigh: 30, magnitudeLevelBase: 1, magnitudeLevelHigh: 1, magnitudePerLevel: 1, ...o,
});
/** Two made gifts: a heal about the caster, and a heal thrown as a missile. */
const RING = { name: 'Ring of Mending', element: 4, rangeType: 3, icon: 1, custom: true, effects: [made(10, 8)] };
const DART = { name: 'Mending Dart', element: 4, rangeType: 2, icon: 1, custom: true, effects: [made(10, 8)] };
const MODE_OF = { [CELL]: 'exterior', [SHOP]: 'interior', [CEMETERY]: 'dungeon' };
const unit = (v) => {
  const l = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / l, v[1] / l, v[2] / l];
};

/** The sinks a page's own landing moves its player through. */
const sinksOf = (e) => ({
  hurt: (n) => (e.health = Math.max(0, e.health - n)), heal: (n) => (e.health = Math.min(e.maxHealth, e.health + n)),
  drainMagicka: (n) => (e.magicka = Math.max(0, e.magicka - n)), restoreMagicka: (n) => (e.magicka = Math.min(e.maxMagicka, e.magicka + n)),
  drainFatigue: (n) => (e.fatigue = Math.max(0, e.fatigue - n)), restoreFatigue: (n) => (e.fatigue = Math.min(maxFatigue(e), e.fatigue + n)), say() {},
});

/** A healer and a wounded mate in `key`, each page reporting its health, and the healer's page casting as a page does. */
async function party(t, key, { mateRid = undefined, fight = true } = {}) {
  const R = await openRoom(key);
  const modes = { mode: MODE_OF[key] };
  const ana = await R.enter('Ana', { character: { spells: [HEAL, SHIELD, FREE_ACTION] }, edit: (snap) => snap.spells.push(RING, DART) });
  const bran = await R.enter('Bran', mateRid === undefined ? {} : { rid: mateRid });
  ana.stand(R.spot(0));
  bran.stand(R.spot(2));
  const timers = { setTimeout: () => 1, clearTimeout() {} };
  const lines = [];
  const host = createGsMagicHost(modes, { live: () => true, send: (f) => (ana.say(f), true), entity: ana.page, frameOf: () => ({ at: [0, 0, 0] }) });
  // the mate's page lands a gift as the receiver of the relay's frame does: the beneficial effects, by its own roll
  bran.receive = (frame) => applySpell(allyCastSpell(frame.spell), frame.level, bran.page, sinksOf(bran.page), () => 0.5, null, { allyCast: true });
  let pick = null;
  const none = { hurt() {}, heal() {}, drainMagicka() {}, restoreMagicka() {}, drainFatigue() {}, restoreFatigue() {} };
  const magic = createPlayerMagic({
    renderer: { createBillboardBatch: () => ({}), destroyBillboardBatch() {} },
    audio: { playOneShot() {}, playOneShotId() {}, play3d() {}, play3dId() {} },
    getTexture: async () => ({ getSize: () => [16, 16], getScale: () => [0, 0] }),
    uploadRecord() {}, uploadRecordFrame() {},
    collider: { raycast: () => Infinity, heightAt: () => -1e6 },
    playerEntity: ana.page, playerSinks: { ...sinksOf(ana.page), say: (l) => lines.push(l) }, say: (l) => lines.push(l), surfacePlayer() {},
    foes: () => [], foeSinks: () => none, absorbCtx: () => ({ inside: true, day: false }), rolls: () => 0.5, startCastAnim: null,
    allyTarget: () => pick,
    castAtAlly: (id, frame) => (id === bran.rid || id === 'mate-here' ? (bran.receive(frame), true) : false),
    allyMarks: () => [{ id: bran.rid ?? 'mate-here', name: bran.name, feet: bran.at, height: 1.8 }],
  });
  const pages = [ana, bran].map((me) => ({ me, read: 0, vitals: createGsVitalsHost(modes, { live: () => true, send: (f) => (me.say(f), true), entity: me.page, now: () => R.clock.now, timers, castSeen: () => (me === ana ? host.seen : 0) }) }));
  for (const p of pages) p.vitals.welcome(true);
  t.after(() => {
    for (const p of pages) p.vitals.stop();
    host.stop();
    setServedCasts(null);
    setLedHost(null);
    R.close();
  });
  /** The room's clock moves `ms`, the room steps, and each page hears what came and reports. */
  const tick = (ms = 250) => {
    R.step(ms);
    for (const p of pages) {
      for (const frame of p.me.heard.slice(p.read)) {
        if (frame.t === 'vit') p.vitals.apply(frame);
        else if (frame.t === 'spell' && p.me === ana) host.verdict(frame);
      }
      p.read = p.me.heard.length;
      p.vitals.pump(R.clock.now);
    }
  };
  /** Ana releases `spell` as her page does: at the mate under the crosshair (`aimed`), or down her aim at him. */
  const release = (spell, aimed = true) => {
    const eye = [ana.at[0], ana.at[1] + 1.7, ana.at[2]];
    const far = Math.hypot(bran.at[0] - ana.at[0], bran.at[2] - ana.at[2]);
    const dir = unit([bran.at[0] - eye[0], bran.at[1] + 0.9 - eye[1], bran.at[2] - eye[2]]);
    magic.firePending(eye, dir);
    magic.readySpell(ana.page.spells.find((s) => s.name === spell.name || s.index === spell));
    pick = aimed ? { id: bran.rid ?? 'mate-here', name: bran.name, distance: far } : null;
    magic.castInput(eye, dir);
    magic.firePending(eye, dir);
    for (let s = 0; s < 1.5; s += 1 / 60) magic.update(1 / 60, ana.at, dir, 1.8, ana.at);
    pick = null;
  };
  const cuts = (who) => who.heard.filter((f) => f.t === 'vit' && f.c > 0);
  for (let k = 0; k < 4; k++) tick();
  // a fight: a hostile foe of Ana's page stands near, held by the server, so no rise is paid as a rest
  if (fight) {
    ana.say({ t: 'stand', n: 1, m: 0, p: R.spot(6), y: 0, g: 0, ld: 1, ...(key === CELL ? { wl: 1 } : {}) });
    // the server builds the foe from the game's files, which takes real time
    for (let k = 0; k < 400 && !ana.heard.some((f) => f.t === 'stood'); k++) {
      tick(50);
      await new Promise((r) => setTimeout(r, 10));
    }
    const stood = ana.heard.find((f) => f.t === 'stood');
    assert.ok(stood?.i > 0 && R.foes.rest.get(stood.i)?.ai.isHostile !== false, `a foe stands: ${JSON.stringify(stood)} | ${R.lines.join(' | ')}`);
  }
  return { R, ana, bran, host, magic, tick, release, cuts, lines };
}

/** The mate falls to `left` health by something the server does not roll, and its page says so. */
function wound(P, left) {
  P.bran.page.health = left;
  for (let k = 0; k < 3; k++) P.tick();
  assert.equal(P.bran.seat.vitals.hp, left, 'the server takes the fall');
}

for (const key of [CELL, SHOP, CEMETERY]) {
  const where = key === CELL ? 'a cell' : key === SHOP ? 'a building' : 'a dungeon';

  test(`${where}: a healer’s Heal on the mate under the crosshair is credited to the mate, and nothing is cut`, { skip }, async (t) => {
    const P = await party(t, key);
    const { ana, bran } = P;
    const full = bran.page.maxHealth;
    wound(P, 60);
    const bank = full * VIT_PVE.bank;
    let casts = 0;
    while (bran.page.health - 60 <= bank + 30 && casts < 12) {
      P.release(HEAL);
      casts++;
      for (let k = 0; k < 6; k++) P.tick();
    }
    const up = ana.heard.filter((f) => f.t === 'spell');
    assert.ok(bran.page.health - 60 > bank + 30, `the heals gave more than the count’s bank could pay: ${bran.page.health - 60} over ${bank}`);
    assert.equal(up.length, casts, `the server answered each cast: ${JSON.stringify(up)} | ${P.R.lines.join(' | ')}`);
    assert.ok(up.every((f) => !f.no && f.c > 0), 'none refused, each at the server’s cost');
    assert.deepEqual(P.cuts(bran), [], `the mate’s health stands: ${P.R.lines.join(' | ')}`);
    assert.equal(bran.seat.vitals.hp, Math.floor(bran.page.health), 'and the server counts what the mate holds');
    assert.equal(P.R.lines.some((l) => /past what the server can account for/.test(l)), false, P.R.lines.join(' | '));
    assert.equal(ana.page.magicka, ana.seat.vitals.m.v, 'the healer’s magicka is the server’s count');
  });

  test(`${where}: a mate’s Shield raises the pool the server holds a claim to, and a mate’s Free Action stands where a foe’s spell lands`, { skip }, async (t) => {
    const P = await party(t, key);
    const { bran } = P;
    const magic = P.R.foes.spells.magic;
    assert.equal(bran.seat.vitals.g.shield, 0);
    P.release(SHIELD);
    for (let k = 0; k < 6; k++) P.tick();
    assert.ok(bran.seat.vitals.g.shield > 0, `the mate’s Shield: ${bran.seat.vitals.g.shield}`);
    assert.equal(hasActiveEffect(bran.page, 'shield'), true, 'as its own page holds one');
    P.release(FREE_ACTION);
    for (let k = 0; k < 6; k++) P.tick();
    const held = magic.of(bran.seat, P.R.clock.now).target.activeEffects.map((a) => a.kind);
    assert.ok(held.includes('freeAction'), `the mate’s ward on the server: ${held}`);
    assert.equal(hasActiveEffect(bran.page, 'freeAction'), true);
  });

  test(`${where}: a heal about the caster and a heal thrown at the mate are credited to the mate they reached`, { skip }, async (t) => {
    const P = await party(t, key);
    const { ana, bran } = P;
    for (const [spell, word] of [[RING, 'about the caster'], [DART, 'thrown']]) {
      wound(P, 40);
      const credit = bran.seat.vitals.credit;
      const before = ana.heard.length;
      P.release(spell, false);
      for (let k = 0; k < 6; k++) P.tick();
      const said = ana.heard.slice(before).filter((f) => f.t === 'spell');
      assert.deepEqual(said.map((f) => [f.no ?? 0, f.c > 0]), [[0, true]], `${word}: told once and not refused`);
      assert.ok(bran.page.health > 40, `${word}: it reached the mate (${bran.page.health})`);
      assert.ok(bran.seat.vitals.credit + (bran.page.health - 40) - credit >= 21 - 1e-6, `${word}: the server credited the heal (${credit} to ${bran.seat.vitals.credit})`);
      assert.equal(P.R.foes.shots.flights.live.length, 0, `${word}: no missile of the server’s is left in the air`);
    }
    assert.deepEqual(P.cuts(bran), []);
  });
}

for (const key of [CELL, SHOP]) {
  test(`${key === CELL ? 'a cell' : 'a building'} with no foe in it: the server still finds the mate a gift names, by where each seat stands`, { skip }, async (t) => {
    const P = await party(t, key, { fight: false });
    assert.equal(P.R.foes.rest.size + P.R.foes.foes.length, 0, 'no foe stands here');
    P.release(SHIELD);
    for (let k = 0; k < 6; k++) P.tick();
    assert.ok(P.bran.seat.vitals.g.shield > 0, `the mate’s Shield: ${P.bran.seat.vitals.g.shield}`);
    assert.deepEqual(P.ana.heard.filter((f) => f.t === 'spell').map((f) => f.no ?? 0), [0]);
  });
}

test('a cell: a mate the room knows by no relay id is found by no gift, and its heal is cut as a rise with no cause', { skip }, async (t) => {
  const P = await party(t, CELL, { mateRid: null });
  const { bran } = P;
  wound(P, 60);
  for (let k = 0; k < 8 && P.cuts(bran).length === 0; k++) {
    P.release(HEAL);
    for (let j = 0; j < 6; j++) P.tick();
  }
  assert.ok(P.cuts(bran).length > 0, 'the id is what the server finds the mate by');
});

test('the page: a gift is told wherever the server counts health, and only there', async () => {
  const entity = { health: 40, maxHealth: 100, magicka: 50, maxMagicka: 50, spells: [RING, DART], items: [] };
  const went = (mode, run, live = true, frameOf = undefined) => {
    const sent = [];
    const magic = createGsMagicHost({ mode }, { live: () => live, send: (f) => sent.push(f) > 0, entity, ...(frameOf ? { frameOf } : {}) });
    try {
      return [run(servedCasts()), sent];
    } finally {
      magic.stop();
    }
  };
  const eye = [5, 1.7, 5];
  const aim = [0, 0, 1];
  for (const mode of ['dungeon', 'interior', 'exterior']) {
    const [ok, sent] = went(mode, (door) => door.ally(RING, eye, aim, 'mate0002'));
    assert.deepEqual([ok, sent.map((f) => [f.t, f.a, f.k])], [true, [['cast', 'mate0002', 0]]], mode);
    // a release of gifts is told, and the mates it reached name it
    const [given, frames] = went(mode, (door) => {
      const token = { cost: 9 };
      return [door.cast(DART, eye, aim, false, false, token), door.gift(token, ['mate0002', 'mate0003'])];
    });
    assert.deepEqual([given, frames.map((f) => f.t), frames[1].n === frames[0].n, frames[1].as], [[true, true], ['cast', 'gift'], true, ['mate0002', 'mate0003']], mode);
  }
  assert.deepEqual(went('exterior', (door) => door.ally(RING, eye, aim, 'mate0002'), false), [false, []], 'a room the server does not count');
  assert.deepEqual(went('naval', (door) => door.ally(RING, eye, aim, 'mate0002')), [false, []], 'no room of the server’s');
  assert.deepEqual(went('exterior', (door) => door.gift({ served: 3 }, ['mate0002']), false), [false, []]);
  assert.deepEqual(went('exterior', (door) => door.gift({}, ['mate0002'])), [false, []], 'a release the server was not told of names nobody');
  // the eye goes in the room's frame, and with no frame yet the gift still goes, with no eye
  const framed = went('exterior', (door) => door.ally(RING, eye, aim, 'mate0002'), true, () => ({ at: [1, 0, 2] }));
  assert.deepEqual(framed[1][0].e, [4, 1.7, 3]);
  const unframed = went('exterior', (door) => door.ally(RING, eye, aim, 'mate0002'), true, () => null);
  assert.deepEqual([unframed[0], 'e' in unframed[1][0]], [true, false]);
  assert.deepEqual(went('dungeon', (door) => door.ally(RING, eye, aim, 'mate0002'), true, () => ({ at: [1, 0, 2] }))[1][0].e, eye, 'a dungeon’s frame is the page’s own');
  // a missile of gifts the server was told of is not told again for a held foe it met: nothing lands there
  setLedHost({ doorOf: () => ({ held: () => true }) });
  try {
    const foe = { _gs: 4, dead: false };
    const [out, sent] = went('exterior', (door) => {
      const token = { cost: 9 };
      door.cast(DART, eye, aim, false, false, token);
      return door.land(DART, foe, token);
    });
    // a frame naming the foe would go on the next turn of the page: none does
    await new Promise((r) => setImmediate(r));
    assert.deepEqual([out, sent.map((f) => f.t)], [true, ['cast']]);
    // a missile no release told of names the foe it met, as it did
    const [, alone] = went('exterior', (door) => door.land(DART, foe, { cost: 9 }));
    await new Promise((r) => setImmediate(r));
    assert.deepEqual(alone.map((f) => [f.t, f.on]), [['cast', [4]]]);
  } finally {
    setLedHost(null);
  }
});
