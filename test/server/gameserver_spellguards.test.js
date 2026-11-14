// What a player's own guards keep off a foe's spell the server landed (src/characters/playerEntity.js withServedHurt,
// src/systems/servedSpell.js, game-server/src/seatGuards.js). The page is the real cast engine, magic host and vitals
// host over the player's real damage door; the seat is one the server seated on a record. A Shield, a guard that
// answers any hurt and a death save must each be claimed and allowed, so the health the page shows is the server's.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { openRoom, skip, ARENA2, CEMETERY } from './spellSeats.mjs';
import { magicFiles } from '../../game-server/src/magicFiles.js';
import { guardBookOf, guardState, allow, struck, GUARD } from '../../game-server/src/seatGuards.js';
import { stockSheet } from '../../game-server/src/character.js';
import { createGsMagicHost } from '../../src/scenes/gsMagicHost.js';
import { createGsVitalsHost } from '../../src/scenes/gsVitalsHost.js';
import { createPlayerMagic } from '../../src/scenes/hostMagic.js';
import { setServedCasts } from '../../src/systems/servedCasts.js';
import { setPlayerDoor } from '../../src/systems/playerDoor.js';
import { hurtPlayer, openDoorTrace, closeDoorTrace, withServedHurt } from '../../src/characters/playerEntity.js';
import { landServed, roundServed } from '../../src/systems/servedSpell.js';
import { _resetLootPowersForTests } from '../../src/systems/loot/lootPowers.js';
import { GS_DOOR_STEP, gsDoorRoll, readGsHarm } from '../../src/net/gsWire.js';
import { maxFatigue } from '../../src/systems/statMods.js';

const SHOCK = 8;
const SHIELD = 17;
const { evade: EVADE, shield: SHIELD_STEP, save: SAVE } = GS_DOOR_STEP;
/** A made Shield of 80 points, as a player's spell maker makes one. */
const WARD = {
  name: 'Ward', element: 4, rangeType: 0, icon: 1, custom: true,
  effects: [{ type: 35, subType: -1, durationBase: 10, durationMod: 0, durationPerLevel: 1, chanceBase: 100, chanceMod: 0, chancePerLevel: 1, magnitudeBaseLow: 80, magnitudeBaseHigh: 80, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1 }],
};

/** A player in the cemetery beside one foe that stands still, the page built over the player's own damage door. */
async function fight(t, { character = {}, gear = [] } = {}) {
  await magicFiles({ arena2: ARENA2 });
  _resetLootPowersForTests();
  const R = await openRoom(CEMETERY);
  const ana = await R.enter('Ana', { character: { spells: [SHIELD], ...character }, gear, edit: (snap) => snap.spells.push(WARD) });
  ana.stand(R.spot(0));
  const page = ana.page;
  // one foe is left, and it does nothing of its own: each spell of the test is one the room is told to land
  const f = R.foes.foes.find((x) => !x.dead);
  for (const x of R.foes.foes) if (x !== f) x.dead = true;
  f.ai.isHostile = false;
  // a novice of its kind, so a Shield outlasts more than one of its spells
  f.entity.level = 1;
  const lines = [];
  const sinks = {
    hurt: (n) => hurtPlayer(page, n), heal: (n) => (page.health = Math.min(page.maxHealth, page.health + n)),
    drainMagicka: (n) => (page.magicka = Math.max(0, page.magicka - n)), restoreMagicka: (n) => (page.magicka = Math.min(page.maxMagicka, page.magicka + n)),
    drainFatigue: (n) => (page.fatigue = Math.max(0, page.fatigue - n)), restoreFatigue: (n) => (page.fatigue = Math.min(maxFatigue(page), page.fatigue + n)),
    say: (l) => lines.push(l),
  };
  const none = { hurt() {}, heal() {}, drainMagicka() {}, restoreMagicka() {}, drainFatigue() {}, restoreFatigue() {} };
  const puppet = { dead: false, ai: { feet: [ana.at[0] + 1.5, ana.at[1], ana.at[2]], height: 1.8 }, entity: { level: f.entity.level, health: 40, maxHealth: 40, skills: new Array(40).fill(30), stats: { willpower: 30 }, career: {}, activeEffects: [] } };
  const host = createGsMagicHost({ mode: 'dungeon' }, { live: () => true, send: (frame) => (ana.say(frame), true), entity: page });
  const magic = createPlayerMagic({
    renderer: { createBillboardBatch: () => ({}), destroyBillboardBatch() {} },
    audio: { playOneShot() {}, playOneShotId() {}, play3d() {}, play3dId() {} },
    getTexture: async () => ({ getSize: () => [16, 16], getScale: () => [0, 0] }),
    uploadRecord() {}, uploadRecordFrame() {},
    collider: { raycast: () => Infinity, heightAt: () => -1e6 },
    playerEntity: page, playerSinks: sinks, say: (l) => lines.push(l), surfacePlayer() {},
    foes: () => [puppet], isPuppet: (x) => x === puppet, foeSinks: () => none, absorbCtx: () => ({ inside: true, day: false }), rolls: () => 0.5, startCastAnim: null,
  });
  const vitals = createGsVitalsHost({ mode: 'dungeon' }, { live: () => true, send: (frame) => (ana.say(frame), true), entity: page, now: () => R.clock.now, timers: { setTimeout: () => 1, clearTimeout() {} }, castSeen: () => host.seen });
  vitals.welcome(true);
  t.after(() => {
    vitals.stop();
    host.stop();
    setServedCasts(null);
    setPlayerDoor(null);
    R.close();
  });
  let read = 0;
  /** The room's clock moves, the room steps, and the page hears what came as its socket hands it on, then reports. */
  const tick = (ms = 250) => {
    R.step(ms);
    for (const frame of ana.heard.slice(read)) {
      if (frame.t === 'harm') vitals.saw(frame, () => host.landing(readGsHarm(frame))?.(puppet, magic));
      else if (frame.t === 'fx') vitals.saw(frame, () => host.rounds(frame));
      else if (frame.t === 'vit') vitals.apply(frame);
      else if (frame.t === 'spell') host.verdict(frame);
    }
    read = ana.heard.length;
    vitals.pump(R.clock.now);
  };
  /** The foe's spell `index` meets the player: the save fails, and the server lands it. Answers its `harm` frame. */
  const struckBy = (index) => {
    const dice = R.foes.rolls;
    R.foes.rolls = () => 0.99;
    try {
      R.foes.spells._harm(ana.seat, f, R.foes.spells.book.get(index));
    } finally {
      R.foes.rolls = dice;
    }
    const frame = ana.heard.findLast((x) => x.t === 'harm');
    for (let k = 0; k < 3; k++) tick();
    return frame;
  };
  /** The player casts `index` of its book on itself, as its page does. */
  const selfCast = (index) => {
    const eye = [ana.at[0], ana.at[1] + 1.7, ana.at[2]];
    magic.firePending(eye, [0, 0, 1]);
    magic.readySpell(page.spells.find((s) => s.index === index || s.name === index));
    magic.castInput(eye, [0, 0, 1]);
    magic.firePending(eye, [0, 0, 1]);
    for (let s = 0; s < 1; s += 1 / 60) magic.update(1 / 60, ana.at, [0, 0, 1], 1.8, ana.at);
    for (let k = 0; k < 3; k++) tick();
  };
  const cuts = () => ana.heard.filter((x) => x.t === 'vit' && (x.c > 0 || x.d === 1));
  for (let k = 0; k < 4; k++) tick();
  return { R, ana, page, f, lines, tick, struckBy, selfCast, cuts, L: ana.seat.vitals };
}

test('a Shield the player cast takes a foe’s Shocks, and the health the page shows is the health the server counts', { skip }, async (t) => {
  const P = await fight(t);
  const { page, L } = P;
  P.selfCast(WARD.name);
  const pool = page.activeEffects.find((a) => a.kind === 'shield')?.shieldRemaining ?? 0;
  assert.equal(pool, 80, `the Ward stands: ${JSON.stringify(P.ana.heard.filter((x) => x.t === 'spell'))}`);
  assert.ok(pool > 0 && L.g.shield >= pool, `the page’s pool (${pool}) is within the one the server saw raised (${L.g.shield})`);
  const full = page.health;
  let total = 0;
  let shocks = 0;
  // Shocks until the pool is spent, and one more
  while (shocks < 12 && total <= pool + 1) {
    const hit = P.struckBy(SHOCK);
    assert.ok(hit.dmg > 0 && Number.isInteger(hit.w), `a Shock that took health on the server: ${JSON.stringify(hit)}`);
    assert.equal(L.blows.at(-1).spell, true, 'the count knows the blow for a spell’s');
    total += hit.dmg;
    shocks++;
    assert.equal(L.hp, Math.floor(page.health), `after Shock ${shocks} the two agree (${JSON.stringify(P.ana.heard.slice(-3))})`);
  }
  assert.ok(shocks >= 2, `the Shield took more than one Shock (${shocks}, ${pool} against ${total})`);
  assert.equal(page.health, full - (total - pool), 'the player lost only what the Shield let through');
  assert.deepEqual(P.cuts(), [], `nothing cut, and no death called: ${P.R.lines.join(' | ')}`);
  assert.deepEqual([L.claimsPastN, L.pastN], [0, 0], P.R.lines.join(' | '));
  // a foe's own blow is no spell's
  P.R.foes.vitals.harm(P.ana.seat, P.f, 1, P.R.clock.now);
  assert.equal(L.blows.at(-1).spell, false);
});

test('a death save turns a foe’s spell that would kill, on the page and on the server’s count', { skip }, async (t) => {
  const P = await fight(t, { gear: ['amulet-of-the-nine'] });
  const { page, L } = P;
  assert.equal(guardBookOf(P.ana.seat.sheet).saves[GUARD.loot].length, 1, 'the record the server restored wears Divine Grace');
  page.health = 3;
  for (let k = 0; k < 3; k++) P.tick();
  assert.equal(L.hp, 3);
  const hit = P.struckBy(SHOCK);
  assert.ok(hit.dmg >= 3, `a Shock that kills: ${hit.dmg}`);
  assert.ok(page.health > 1, `Divine Grace left the player standing and healed (${page.health}): ${P.lines.join(' | ')}`);
  assert.deepEqual([L.dead, L.hp, P.cuts()], [false, Math.floor(page.health), []], P.R.lines.join(' | '));
  // inside its cooldown the next one kills, as it does on the page
  page.health = 2;
  for (let k = 0; k < 3; k++) P.tick();
  P.struckBy(SHOCK);
  assert.deepEqual([page.health, L.dead], [0, true]);
  assert.equal(L.savesDenied, 0, 'and the page claimed no save it did not have');
});

test('a guard that answers any hurt lightens a foe’s spell, and its claim is allowed', { skip }, async (t) => {
  const P = await fight(t, { character: { health: 60 }, gear: ['titanheart'] });
  const { page, L } = P;
  const cap = guardBookOf(P.ana.seat.sheet).loot.cap;
  assert.ok(cap > 0, 'the record wears Unyielding');
  const most = Math.max(1, Math.ceil((page.maxHealth * cap) / 100));
  let lightened = 0;
  for (let k = 0; k < 6 && page.health > most; k++) {
    const before = page.health;
    const hit = P.struckBy(SHOCK);
    if (hit.dmg > most) lightened++;
    assert.equal(before - page.health, Math.min(hit.dmg, most), `no hurt past Unyielding’s share (${hit.dmg})`);
    assert.equal(L.hp, Math.floor(page.health));
  }
  assert.ok(lightened > 0, 'a Shock heavier than the share came');
  assert.deepEqual([P.cuts(), L.claimsPastN, L.pastN], [[], 0, 0], P.R.lines.join(' | '));
});

test('the door traces a hurt the server counted that is no blow, and no other', () => {
  const me = { isPlayer: true, health: 50, maxHealth: 100, stats: {}, skills: [], items: [], activeEffects: [{ kind: 'shield', shieldRemaining: 8, roundsRemaining: 5 }] };
  const hurt = (n) => hurtPlayer(me, n);
  const traced = (run) => {
    openDoorTrace();
    run();
    return closeDoorTrace();
  };
  assert.deepEqual(traced(() => hurt(5)), [], 'a fall or a poison is no claim');
  assert.deepEqual(traced(() => withServedHurt(() => hurt(5))), [{ kept: [], shield: 3 }], 'what the Shield kept off a served spell');
  assert.deepEqual(traced(() => hurt(5)), [], 'and the mark is off once the landing is done');
  me.activeEffects = [{ kind: 'shield', shieldRemaining: 4, roundsRemaining: 5 }];
  const sinks = { hurt, drainMagicka() {}, drainFatigue() {} };
  assert.deepEqual(traced(() => landServed({ dmg: 6, o: 0, fx: [] }, { element: 3 }, me, sinks)), [{ kept: [], shield: 4 }], 'a landing');
  me.activeEffects = [{ kind: 'shield', shieldRemaining: 2, roundsRemaining: 5 }];
  assert.deepEqual(traced(() => roundServed({ l: [], dmg: 3 }, me, sinks)), [{ kept: [], shield: 2 }], 'a round');
  assert.equal(me.health, 50 - 2 - 5 - 2 - 1, 'and what no Shield kept reached the health');
  // a landing that throws leaves the mark off
  assert.throws(() => withServedHurt(() => { throw new Error('x'); }));
  assert.deepEqual(traced(() => hurt(1)), []);
});

test('the server holds a spell’s claims to what the door asks of any hurt: no evasion, and no guard of a foe’s blow alone', () => {
  const EMPTY = guardBookOf(stockSheet());
  const bookOf = (over = {}) => ({ ...EMPTY, ...over, loot: { ...EMPTY.loot, ...over.loot }, sets: { ...EMPTY.sets, ...over.sets }, saves: { ...EMPTY.saves, ...over.saves } });
  let words = 0;
  const blowOf = (o = {}) => ({ w: ++words, d: 20, raw: 20, foe: 'f1', at: 10_000, hp: 100, max: 100, ev: 0, claimed: false, ...o });
  const spellOf = (o = {}) => blowOf({ spell: true, ...o });
  // an evasion: a blow's stands on its roll, a spell's never
  let ev = 1;
  while (!(gsDoorRoll(ev, GUARD.martial) < 0.5)) ev++;
  const evader = bookOf({ evaders: new Map([[GUARD.martial, 0.5]]) });
  assert.equal(allow(guardState(), evader, blowOf({ ev }), [[EVADE, GUARD.martial]], []).kept, 20);
  assert.deepEqual(allow(guardState(), evader, spellOf({ ev }), [[EVADE, GUARD.martial]], []), { kept: 0, to: null, heal: 0, refused: 20, denied: false });
  // the paths' lighter blows
  const paths = bookOf({ martial: 30, arcane: 30 });
  for (const code of [GUARD.martial, GUARD.arcane]) {
    assert.ok(allow(guardState(), paths, blowOf(), [[code, 6]], []).kept > 0);
    assert.deepEqual(allow(guardState(), paths, spellOf(), [[code, 6]], []), { kept: 0, to: null, heal: 0, refused: 6, denied: false });
  }
  // the loot: Bulwark, Dawnward and the Raven answer a blow; the Last Stand and Unyielding answer any hurt
  const loot = (o) => bookOf({ loot: o });
  assert.equal(allow(guardState(), loot({ bulwark: 5 }), blowOf(), [[GUARD.loot, 5]], []).kept, 5);
  assert.equal(allow(guardState(), loot({ bulwark: 5 }), spellOf(), [[GUARD.loot, 5]], []).kept, 0);
  assert.equal(allow(guardState(), loot({ dawn: 5 }), blowOf(), [[GUARD.loot, 20]], []).kept, 20);
  assert.equal(allow(guardState(), loot({ dawn: 5 }), spellOf(), [[GUARD.loot, 20]], []).kept, 0);
  assert.equal(allow(guardState(), loot({ raven: 100 }), spellOf(), [[GUARD.loot, 20]], []).kept, 0);
  // Hex and Bedrock read the foe's blows that came before: a spell is lightened by neither
  const before = [blowOf({ at: 8000 }), blowOf({ at: 9000 })];
  for (const o of [{ hex: { less: 20, seconds: 10 } }, { bedrock: { less: 10, max: 3, seconds: 10 } }]) {
    assert.ok(allow(guardState(), loot(o), blowOf(), [[GUARD.loot, 3]], before).kept >= 3, JSON.stringify(o));
    assert.equal(allow(guardState(), loot(o), spellOf(), [[GUARD.loot, 3]], before).kept, 0, JSON.stringify(o));
  }
  assert.equal(allow(guardState(), loot({ cap: 10 }), spellOf(), [[GUARD.loot, 10]], []).kept, 10, 'Unyielding’s cap');
  assert.ok(allow(guardState(), loot({ last: { below: 25, less: 25 } }), spellOf({ hp: 20 }), [[GUARD.loot, 5]], []).kept >= 5, 'the Last Stand');
  // the sets: Gearward answers a blow; Hold the Line answers any hurt
  const gear = bookOf({ sets: { gear: { lighter: 50, recover: 10 } } });
  assert.ok(allow(guardState(), gear, blowOf(), [[GUARD.sets, 10]], []).kept >= 10);
  assert.equal(allow(guardState(), gear, spellOf(), [[GUARD.sets, 10]], []).kept, 0);
  assert.ok(allow(guardState(), bookOf({ sets: { hold: 20 } }), spellOf({ hp: 30 }), [[GUARD.sets, 4]], []).kept >= 4);
  // a Shield and a death save stand for a spell as for a blow
  const G = Object.assign(guardState(), { shield: 15, shieldTop: 15, shieldUntil: 99_000 });
  assert.equal(allow(G, EMPTY, spellOf(), [[SHIELD_STEP, 12]], []).kept, 12);
  const grace = bookOf({ saves: { [GUARD.loot]: [{ key: 'grace', recover: 180, heal: 25 }] } });
  assert.deepEqual(allow(guardState(), grace, spellOf({ hp: 10 }), [[SAVE, GUARD.loot]], []), { kept: 0, to: 1, heal: 25, refused: 0, denied: false });
  // the Reprieve rises on a blow that crosses its line, never on a spell
  const rep = bookOf({ sets: { reprieve: { shield: 20, recover: 60 } } });
  const up = guardState();
  struck(up, rep, spellOf({ hp: 40, d: 30 }));
  assert.equal(up.reprieve, 0);
  struck(up, rep, blowOf({ hp: 40, d: 30 }));
  assert.ok(up.reprieve > 0);
});
