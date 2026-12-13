// What the game server allows of the claims a client's damage door makes of each blow it rolled
// (game-server/src/seatGuards.js), the client's door that makes them (src/scenes/gsVitalsHost.js), and how fast a client
// that ignores its damage dies under them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { RoomVitals, VIT_PVE, VIT_ACK_MS } from '../../game-server/src/seatVitals.js';
import { guardBookOf, guardState, allow, struck, shieldRaised, wardRaised, GUARD, GUARD_CARRY } from '../../game-server/src/seatGuards.js';
import { stockSheet, recordStats } from '../../game-server/src/character.js';
import { gsDoorRoll, gsRollCode, readGsVit, readGsHarm, GS_DOOR_STEP, GS_GUARD_REGISTRIES, GS_VIT_REPORT_MS, GS_GIFT_MATES_MAX } from '../../src/net/gsWire.js';
import { VITAL_WHOLE } from '../../src/net/wild/pvpVitals.js';
import { GUARD_TOPS } from '../../src/systems/powerCeiling.js';
import { createGsVitalsHost, doorClaims } from '../../src/scenes/gsVitalsHost.js';
import { setDoorRolls, doorRoll } from '../../src/systems/doorRoll.js';
import { avoidDeath } from '../../src/systems/guild/guildServices.js';
import { playerEntity, hurtPlayer, openDoorTrace, closeDoorTrace } from '../../src/characters/playerEntity.js';
import { setStruck } from '../../src/systems/sigil/sigilSetPowers.js';
import { _resetLootPowersForTests } from '../../src/systems/loot/lootPowers.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { SKILLS } from '../../src/systems/skills.js';
import { createCharacter } from '../../src/systems/chargen.js';
import { buildCustomCareer } from '../../src/systems/customClass.js';
import { masterSkill } from '../../src/systems/masterSkills.js';
import { choosePath } from '../../src/systems/arcanePaths.js';
import { chooseMartialPath } from '../../src/systems/martialPaths.js';
import { legendaryById, applyRarity } from '../../src/systems/loot/lootRarity.js';
import { equipItem } from '../../src/systems/equip.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { computeEnchantmentMods } from '../../src/systems/enchantments.js';
import { computeEntityMods } from '../../src/systems/entityMods.js';
import { createPlayerMagic } from '../../src/scenes/hostMagic.js';
import { setServedCasts, servedCasts } from '../../src/systems/servedCasts.js';
import { createGsMagicHost } from '../../src/scenes/gsMagicHost.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { poolBookOf } from '../../game-server/src/poolCount.js';
import { MENDING_ROUND_MS } from '../../game-server/src/seatMending.js';
import { setPlayerDoor } from '../../src/systems/playerDoor.js';
import { powerOf } from '../../src/systems/loot/lootRarity.js';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { WebSocket } from 'ws';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const { evade: EVADE, shield: SHIELD, save: SAVE, mercy: MERCY } = GS_DOOR_STEP;

/** The book of a record with no powers, and one with `over` laid on it. */
const EMPTY = guardBookOf(stockSheet());
const bookOf = (over = {}) => ({ ...EMPTY, ...over, loot: { ...EMPTY.loot, ...over.loot }, sets: { ...EMPTY.sets, ...over.sets }, saves: { ...EMPTY.saves, ...over.saves } });
let words = 0;
/** A blow the server rolled: 20 at a count of 100, from foe f1 at 10 s, its seed 0 unless given. */
const blowOf = (o = {}) => ({ w: ++words, d: 20, raw: 20, foe: 'f1', at: 10_000, hp: 100, max: 100, ev: 0, claimed: false, ...o });
/** The first seed `ok` takes, among the first million. */
function seedWhere(ok) {
  for (let ev = 1; ev < 1e6; ev++) if (ok(ev)) return ev;
  throw new Error('no seed among the first million');
}
/** The first seed whose roll for `code` is under `p` (or, `under` false, not under it). */
const seedFor = (code, p, under = true) => seedWhere((ev) => gsDoorRoll(ev, code) < p === under);
const none = { kept: 0, steps: [], to: null, heal: 0, refused: 0, denied: false };

test('guards: an evasion stands only where the blow\'s seed rolled under the chance of an evader the record has', () => {
  const book = bookOf({ evaders: new Map([[GUARD.martial, 0.1]]) });
  const G = guardState();
  const under = blowOf({ ev: seedFor(GUARD.martial, 0.1) });
  assert.deepEqual(allow(G, book, under, [[EVADE, GUARD.martial]], [under]), { ...none, kept: 20, steps: [[EVADE, 20]] });
  const over = blowOf({ ev: seedFor(GUARD.martial, 0.1, false) });
  assert.deepEqual(allow(G, book, over, [[EVADE, GUARD.martial]], [over]), { ...none, refused: 20 }, 'its roll did not evade: the whole blow sticks');
  for (const code of [GUARD.arcane, GUARD.sky, GUARD.loot]) {
    const any = blowOf({ ev: seedFor(code, 0.999) });
    assert.equal(allow(G, book, any, [[EVADE, code]], [any]).kept, 0, `no evader of registry ${code} on the record (the sky's tree the server never reads)`);
  }
  assert.equal(allow(G, book, blowOf({ ev: undefined }), [[EVADE, GUARD.martial]], []).kept, 0, 'a blow with no seed evades nothing');
  let kept = 0;
  for (let ev = 0; ev < 20_000; ev++) if (allow(G, book, blowOf({ ev }), [[EVADE, GUARD.martial]], []).kept) kept++;
  assert.ok(Math.abs(kept / 20_000 - 0.1) < 0.01, `a client that claims every blow evades ${kept / 200}%, its record's 10%`);
});

test('guards: the client\'s door rolls the seed\'s number, by the registry\'s code, and its own roll with no served blow', () => {
  assert.deepEqual(GS_GUARD_REGISTRIES.map(gsRollCode), [GUARD.loot, GUARD.sets, GUARD.martial, GUARD.sky, GUARD.arcane]);
  assert.equal(gsRollCode('mercy'), MERCY);
  setDoorRolls((name) => gsDoorRoll(77, gsRollCode(name)));
  try {
    assert.equal(doorRoll('martialPowers', () => 0.5), gsDoorRoll(77, GUARD.martial));
    assert.equal(doorRoll('mercy', () => 0.5), gsDoorRoll(77, MERCY));
  } finally {
    setDoorRolls(null);
  }
  assert.equal(doorRoll('martialPowers', () => 0.5), 0.5);
  const rolls = Array.from({ length: 1000 }, (_, ev) => gsDoorRoll(ev, GUARD.loot));
  assert.ok(rolls.every((r) => r >= 0 && r < 1) && new Set(rolls).size === 1000, 'a roll in [0, 1), a new one each seed');
  assert.notEqual(gsDoorRoll(77, GUARD.martial), gsDoorRoll(77, GUARD.arcane), 'each registry its own roll of a seed');
  const stendarr = (rank) => ({ t: { guild: 'Temple:Stendarr', rank } });
  for (const [roll, rank, lives] of [[0, 1, true], [0.99, 49, false]]) {
    setDoorRolls(() => roll);
    try {
      assert.equal(avoidDeath(stendarr(rank)), lives, 'Stendarr\'s mercy rolls on the seed too');
    } finally {
      setDoorRolls(null);
    }
  }
});

test('guards: each registry\'s share is held to its power on the blow, with the carry, and a claim past it sticks', () => {
  const G = guardState();
  const martial = bookOf({ martial: 10 });
  assert.deepEqual(allow(G, martial, blowOf(), [[GUARD.martial, 2]], []), { ...none, kept: 2, steps: [[GUARD.martial, 2]] });
  assert.deepEqual(allow(G, martial, blowOf(), [[GUARD.martial, 9]], []), { ...none, kept: 2 + GUARD_CARRY, steps: [[GUARD.martial, 2 + GUARD_CARRY]], refused: 9 - 2 - GUARD_CARRY });
  const arcane = bookOf({ arcane: 99 });
  assert.equal(allow(G, arcane, blowOf(), [[GUARD.arcane, 20]], []).kept, (20 * GUARD_TOPS.arcane) / 100 + GUARD_CARRY, 'no share past its registry\'s top');
  assert.equal(allow(G, EMPTY, blowOf(), [[GUARD.martial, 5]], []).kept, 0, 'no power, no share');
  const bulwark = bookOf({ loot: { bulwark: 5 } });
  assert.equal(allow(G, bulwark, blowOf(), [[GUARD.loot, 5]], []).kept, 5);
  assert.equal(allow(G, bulwark, blowOf(), [[GUARD.loot, 12]], []).kept, 5, 'its points are whole: no carry');
  const last = bookOf({ loot: { last: { below: 25, less: 25 } } });
  assert.equal(allow(G, last, blowOf({ hp: 80 }), [[GUARD.loot, 5]], []).kept, 0, 'the Last Stand above its line');
  assert.equal(allow(G, last, blowOf({ hp: 20 }), [[GUARD.loot, 5]], []).kept, 5, 'and under it');
  const hold = bookOf({ sets: { hold: 20 } });
  assert.equal(allow(G, hold, blowOf({ hp: 80 }), [[GUARD.sets, 4]], []).kept, 0, 'Hold the Line above half');
  assert.equal(allow(G, hold, blowOf({ hp: 40 }), [[GUARD.sets, 4]], []).kept, 4, 'and under it');
  assert.deepEqual(allow(G, bookOf({ martial: 10, loot: { bulwark: 5 } }), blowOf(), [[GUARD.loot, 5], [GUARD.martial, 2]], []), { ...none, kept: 7, steps: [[GUARD.loot, 5], [GUARD.martial, 2]] }, 'a later step weighs what the earlier left');
});

test('guards: Dawnward turns a whole blow once its charges came, the Raven on its roll; a ward rises on a kill and a Shield on a cast', () => {
  const G = guardState();
  const dawn = bookOf({ loot: { dawn: 3 } });
  const blows = [];
  const at = (o = {}) => {
    const b = blowOf(o);
    blows.push(b);
    return b;
  };
  assert.equal(allow(G, dawn, at(), [[GUARD.loot, 20]], blows).kept, 20, 'its first charge is the count\'s');
  assert.equal(allow(G, dawn, at(), [[GUARD.loot, 20]], blows).kept, 0, 'then none until its charges come back');
  at();
  at();
  assert.equal(allow(G, dawn, at(), [[GUARD.loot, 20]], blows).kept, 20, 'three blows landed since');
  const raven = bookOf({ loot: { raven: 15 } });
  assert.equal(allow(G, raven, blowOf({ ev: seedFor(GUARD.loot, 0.15) }), [[GUARD.loot, 20]], []).kept, 20);
  assert.equal(allow(G, raven, blowOf({ ev: seedFor(GUARD.loot, 0.15, false) }), [[GUARD.loot, 20]], []).kept, 0);
  const hide = bookOf({ sets: { ward: { ward: 12, recover: 30 } } });
  const H = guardState();
  H.ward = 0;
  assert.equal(allow(H, hide, blowOf(), [[GUARD.sets, 12]], []).kept, 0, 'no kill, no ward');
  wardRaised(H, hide, 10_000);
  assert.equal(allow(H, hide, blowOf(), [[GUARD.sets, 12]], []).kept, 12, 'a kill raised it');
  assert.equal(allow(H, hide, blowOf(), [[GUARD.sets, 12]], []).kept, 0, 'and the blow spent it');
  const S = guardState();
  const rule = { share: 50, cap: 8 };
  assert.equal(allow(S, EMPTY, blowOf(), [[SHIELD, 10]], []).kept, 0, 'no Shield cast, no pool');
  shieldRaised(S, 30, 20_000, 10_000, rule);
  assert.equal(allow(S, EMPTY, blowOf(), [[SHIELD, 20]], []).kept, 8, 'a claim of the whole blow: the cap');
  assert.equal(allow(S, EMPTY, blowOf({ raw: 10 }), [[SHIELD, 8]], []).kept, 5 + GUARD_CARRY, 'half of a 10 blow, and the carry');
  assert.equal(S.shield, 30 - 8 - 5 - GUARD_CARRY, 'what it kept came off the pool');
  const T = guardState();
  shieldRaised(T, 5, 20_000, 10_000, rule);
  assert.equal(allow(T, EMPTY, blowOf(), [[SHIELD, 8]], []).kept, 5, 'what the pool had left');
  shieldRaised(S, 30, 20_000, 10_000, rule);
  assert.equal(allow(S, EMPTY, blowOf({ at: 40_000 }), [[SHIELD, 20]], []).kept, 0, 'past its rounds');
});

test('guards: a death save stands once its cooldown, Unbroken halves after; the guild\'s mercy stands on its roll under the rank', () => {
  const G = guardState();
  const grace = bookOf({ saves: { [GUARD.loot]: [{ key: 'grace', recover: 180, heal: 25 }] } });
  assert.deepEqual(allow(G, grace, blowOf({ hp: 10 }), [[SAVE, GUARD.loot]], []), { ...none, to: 1, heal: 25 });
  assert.deepEqual(allow(G, grace, blowOf({ hp: 10, at: 20_000 }), [[SAVE, GUARD.loot]], []), { ...none, denied: true }, 'inside its cooldown');
  assert.deepEqual(allow(G, grace, blowOf({ hp: 10, at: 190_000 }), [[SAVE, GUARD.loot]], []).to, 1, 'past it');
  const R = guardState();
  assert.deepEqual(allow(R, grace, blowOf({ hp: 90 }), [[SAVE, GUARD.loot]], []), none, 'a blow that does not kill needs none');
  assert.equal(allow(R, grace, blowOf({ hp: 10 }), [[SAVE, GUARD.loot]], []).to, 1, 'and spends none');
  assert.deepEqual(allow(G, EMPTY, blowOf({ hp: 10 }), [[SAVE, GUARD.sets]], []).denied, true, 'no save on the record');
  const unbroken = bookOf({ sets: { unbroken: { halved: 6, recover: 120 } }, saves: { [GUARD.sets]: [{ key: 'unbroken', recover: 120, halved: 6 }] } });
  const U = guardState();
  allow(U, unbroken, blowOf({ hp: 10 }), [[SAVE, GUARD.sets]], []);
  assert.equal(allow(U, unbroken, blowOf({ at: 12_000 }), [[GUARD.sets, 10]], []).kept, 10, 'halved in its window');
  assert.equal(allow(U, unbroken, blowOf({ at: 30_000 }), [[GUARD.sets, 10]], []).kept, 0, 'and not after');
  const stendarr = bookOf({ mercy: 10 });
  const rolled = (ev) => Math.floor(gsDoorRoll(ev, MERCY) * 50);
  let ev = seedWhere((e) => rolled(e) < 10);
  assert.deepEqual(allow(G, stendarr, blowOf({ hp: 10, ev }), [[MERCY, 0]], []), { ...none, to: 10 }, 'a tenth of the maximum');
  ev = seedWhere((e) => rolled(e) >= 10);
  assert.deepEqual(allow(G, stendarr, blowOf({ hp: 10, ev }), [[MERCY, 0]], []).denied, true, 'its roll at or past the rank');
});

/** A room counting one seat with no powers at 100, under `mode`. */
function counted(mode = 'enforce') {
  const lines = [];
  const room = { log: (l) => lines.push(l), key: 'dungeon:test', nowMs: 0, foes: [{ dead: false, ai: { isHostile: true, feet: [1, 0, 0] } }], rest: new Map(), bodies: [] };
  room.vitals = new RoomVitals(room, { mode });
  const sent = [];
  const seat = { account: 'acct-a', ci: 'r1', name: 'Ana', rid: 'relay0001', sheet: Object.assign(stockSheet(), { level: 5, maxHealth: 100, health: 100 }), sheetFrom: 'record', level: 5, sent, send: (f) => sent.push(f), shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
  room.vitals.join(seat, { vt: true, signed: 5 }, 0);
  return { room, vitals: room.vitals, seat, lines, sent };
}
const vit = (n, w, h, g = []) => ({ n, w, h, hm: 100, m: null, mm: null, f: null, fm: null, u: [], g });

test('vitals: a report\'s claims credit what the record allows of each blow; a blow unknown, or claimed twice, sticks and is logged', () => {
  const { vitals, seat, lines, sent } = counted();
  vitals.report(seat, vit(1, 0, 100), 0);
  seat.vitals.credit = 0;
  seat.vitals.book = bookOf({ loot: { bulwark: 5 } });
  seat.vitals.bookOf = seat.sheet;
  const frame = { t: 'harm', i: 0, dmg: 20 };
  const w = vitals.harm(seat, { i: 0, entity: {} }, 20, 1000, frame);
  assert.deepEqual([frame.w, Number.isInteger(frame.ev)], [w, true], 'the frame carries the word and the seed');
  seat.vitals.credit = 0;
  assert.deepEqual(vitals.report(seat, vit(2, w, 85, [[w, GUARD.loot, 5]]), 1000), { hp: 85 }, 'Bulwark kept 5');
  assert.deepEqual(sent, []);
  assert.deepEqual(vitals.report(seat, vit(3, w, 90, [[w, GUARD.loot, 5]]), 1000), { hp: 85 }, 'the same blow claimed again');
  assert.deepEqual(vitals.report(seat, vit(4, w + 1, 90, [[w + 9, GUARD.loot, 5]]), 1000), { hp: 85 }, 'a blow the count never rolled');
  assert.equal(seat.vitals.claimsPastN, 2);
  assert.ok(lines.some((l) => l.includes('claimed its door kept 5 health past what its record reaches')));
  assert.match(vitals.summary(seat), /2 claims past the record \(10 health, 0 saves\)/);
  const w3 = vitals.harm(seat, { i: 0, entity: {} }, 20, 2000);
  vitals.report(seat, vit(5, w3, 77, [[w3, GUARD.loot, 12]]), 2000);
  assert.equal(seat.vitals.claimsPastN, 3, 'a claim past Bulwark\'s 5');
  assert.match(vitals.summary(seat), /3 claims past the record \(17 health, 0 saves\)/);
});

test('vitals: a death save raises the count to what it leaves, and its heal is credited', () => {
  const { vitals, seat, sent } = counted();
  vitals.report(seat, vit(1, 0, 100), 0);
  seat.vitals.credit = 0;
  seat.vitals.book = bookOf({ saves: { [GUARD.loot]: [{ key: 'grace', recover: 180, heal: 25 }] } });
  seat.vitals.bookOf = seat.sheet;
  vitals.harm(seat, { i: 0, entity: {} }, 50, 1000);
  const w = vitals.harm(seat, { i: 0, entity: {} }, 80, 1000);
  vitals.report(seat, vit(2, w, 11, [[w, SAVE, GUARD.loot]]), 1000);
  assert.ok(Math.abs(seat.vitals.hp - 11) < 0.5 && !seat.vitals.dead, `left at 1, and 10 of the heal (${seat.vitals.hp})`);
  assert.deepEqual(sent, [], 'no cut, no death');
});

test('vitals: a Shield the seat cast raises the pool its claims are held to', () => {
  const { vitals, seat } = counted();
  const effect = { type: 35, subType: 255, durationBase: 3, durationMod: 0, durationPerLevel: 1, chanceBase: 100, chanceMod: 0, chancePerLevel: 1, magnitudeBaseLow: 10, magnitudeBaseHigh: 20, magnitudeLevelBase: 1, magnitudeLevelHigh: 2, magnitudePerLevel: 1 };
  assert.equal(seat.vitals.g.shield, 0);
  vitals.healCast(seat, { name: 'Ward', element: 4, rangeType: 0, custom: true, effects: [effect] }, 5, seat, 1000);
  assert.ok(seat.vitals.g.shield >= 20 && seat.vitals.g.shieldUntil > 1000, `the pool (${seat.vitals.g.shield})`);
});

test('vitals: a claim puts back no more than its blow took off the count', () => {
  const { vitals, seat } = counted();
  vitals.report(seat, vit(1, 0, 100), 0);
  seat.vitals.credit = 0;
  seat.vitals.book = bookOf({ evaders: new Map([[GUARD.martial, 1]]) });
  seat.vitals.bookOf = seat.sheet;
  const w1 = vitals.harm(seat, { i: 0, entity: {} }, 150, 1000);
  assert.equal(seat.vitals.hp, 1, 'the full count\'s guard: 99 of the 150 came off');
  const w2 = vitals.harm(seat, { i: 0, entity: {} }, 30, 1000);
  vitals.report(seat, vit(2, w2, 100, [[w1, EVADE, GUARD.martial]]), 1000);
  assert.ok(seat.vitals.hp < 71, `the evasion put back 99, and the 30 after it stuck (${seat.vitals.hp})`);
});

test('vitals: each blow carries a new seed, and only a counted client is sent it', () => {
  const { vitals, seat } = counted();
  const seeds = new Set();
  for (let k = 0; k < 8; k++) {
    const frame = {};
    vitals.harm(seat, { i: 0, entity: {} }, 1, 1000 + k, frame);
    seeds.add(frame.ev);
  }
  assert.equal(seeds.size, 8);
  seat.vitals.vt = false;
  const frame = {};
  vitals.harm(seat, { i: 0, entity: {} }, 1, 2000, frame);
  assert.equal(frame.ev, undefined);
});

test('vitals: the regen bank is all a client that keeps no blow off may ignore - a quarter of its health once, then a thousandth a second', () => {
  const { vitals, seat } = counted();
  vitals.report(seat, vit(1, 0, 100), 0);
  assert.equal(seat.vitals.credit, 100 * VIT_PVE.bank, 'a count starts with its bank full');
  const perS = (100 * VIT_PVE.hpRegen) / VITAL_WHOLE;
  assert.equal(perS, 0.1);
  const w = vitals.harm(seat, { i: 0, entity: {} }, 20, 1000);
  assert.deepEqual(vitals.report(seat, vit(2, w, 100), 1000), { hp: 100 }, 'the bank pays a blow of 20 once');
  const w2 = vitals.harm(seat, { i: 0, entity: {} }, 20, 61_000);
  vitals.report(seat, vit(3, w2, 100), 61_000);
  assert.ok(Math.abs(seat.vitals.hp - (100 - 20 + 5 + 60 * perS)) < 1e-6, `then what a minute of regen filled (${seat.vitals.hp})`);
});

// A client with the paths and the gear of the evasion and the guards it wears, played through its own damage door.
const { LongBlade: LB, HandToHand: H2H, Illusion: ILL, Mysticism: MY } = SKILLS;
const STATS = { strength: 60, intelligence: 70, willpower: 60, agility: 60, endurance: 50, personality: 40, speed: 50, luck: 50 };
const MINORS = [SKILLS.Dodging, SKILLS.Medical, SKILLS.Etiquette, SKILLS.Streetwise, SKILLS.Lockpicking, SKILLS.Swimming];
const lcg = (seed) => () => ((seed = (seed * 1103515245 + 12345) & 0x7fffffff), (seed >>> 8) / 0x800000);
/** A legendary of `id`, identified. */
function legendary(id) {
  const rec = legendaryById(id);
  const t = rec.templates[0];
  const base = rec.group === 'Weapons' ? createWeapon(t, 3, () => 0.5) : mintCondition({ group: rec.group, templateIndex: t, name: 'X', flags: 0 });
  return Object.assign(applyRarity(base, 'legendary', lcg(1), [rec]), { isIdentified: true });
}
/** The online page's mods, worked out as the page works them. */
function online(fn) {
  const had = globalThis.location;
  globalThis.location = { search: '?online' };
  try {
    return fn();
  } finally {
    if (had === undefined) delete globalThis.location;
    else globalThis.location = had;
  }
}
/** A level-20 client entity with `martial` and `arcane` paths and `gear`, and the record the server restores of it. */
async function hero({ martial = null, arcane = null, gear = [] } = {}) {
  const data = { ...playerEntity };
  delete data.equip;
  const p = structuredClone(data);
  const career = buildCustomCareer({ name: 'Knight', hp: 12, stats: STATS, skills: [LB, H2H, ILL, MY, SKILLS.Restoration, SKILLS.Alteration, ...MINORS] });
  createCharacter(p, career, -1, { rolls: () => 0.5 });
  p._online = true;
  p.level = 20;
  for (const id of [LB, H2H, ILL, MY]) {
    p.skills[id] = 100;
    masterSkill(p, id);
    p.skills[id] = 150;
  }
  if (arcane) assert.ok(choosePath(p, arcane).ok, arcane);
  if (martial) assert.ok(chooseMartialPath(p, martial).ok, martial);
  for (const id of gear) {
    const it = legendary(id);
    p.items.push(it);
    equipItem(p, it);
  }
  online(() => {
    computeEnchantmentMods(p);
    computeEntityMods(p);
  });
  const { sheet } = await recordStats(JSON.stringify(snapshotPlayer(p)), { arena2: ARENA2 });
  p.health = p.maxHealth;
  return { p, sheet };
}
const EVADER = { martial: 'bladedancer', arcane: 'seer', gear: ['ravens-wings', 'wall-of-daggerfall', 'amulet-of-the-nine', 'titanheart'] };

/**
 * A room counting the seat of `sheet` under enforce, with the bank `bank` (BANK_MODES, its default unless given), the
 * client hosts of `p` beside it, and one blow's round trip. The room steps and the client lands the server's `gain`
 * frames before each report, as a running game does.
 */
function table(p, sheet, { bank } = {}) {
  const lines = [];
  const room = { log: (l) => lines.push(l), key: 'dungeon:test', nowMs: 0, foes: [{ dead: false, ai: { isHostile: true, feet: [1, 0, 0] } }], rest: new Map(), bodies: [] };
  room.vitals = new RoomVitals(room, { mode: 'enforce', bank });
  const down = [];
  const seat = { account: 'acct-h', ci: 'r1', name: 'Hero', rid: 'relay0001', sheet, sheetFrom: 'record', level: sheet.level, sent: down, send: (f) => down.push(f), shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
  room.vitals.join(seat, { vt: true, signed: sheet.level }, 0);
  let clock = 0;
  const up = [];
  const host = createGsVitalsHost({ mode: 'dungeon' }, { live: () => true, send: (f) => up.push(f) > 0, entity: p, now: () => clock, timers: { setTimeout: () => 1, clearTimeout() {} } });
  host.welcome(true);
  const magic = createGsMagicHost({ mode: 'dungeon' }, { live: () => true, send: () => true, entity: p });
  setPlayerDoor({ foes: () => [], feet: () => [0, 0, 0], hurtFoe() {}, castOnPlayer() {}, player: () => p, restore: (health) => void (p.health = Math.min(p.maxHealth, p.health + health)) });
  let landed = 0;
  const foe = { i: 0, entity: {} };
  const attacker = { name: 'an orc' };
  /** Sends whatever the client has to say at `t`, and the server reads it. */
  const report = (t) => {
    clock = t;
    room.vitals.step(t);
    for (const frame of down.slice(landed)) if (frame.t === 'gain') magic.gain(frame);
    landed = down.length;
    const before = up.length;
    host.pump(t);
    for (const f of up.slice(before)) room.vitals.report(seat, readGsVit(f), t);
  };
  /** One blow of `dmg` at `t`: rolled and counted by the server, landed by the client's door, then reported. */
  const blow = (dmg, t) => {
    const frame = { t: 'harm', i: 0, dmg };
    room.vitals.harm(seat, foe, dmg, t, frame);
    const harm = readGsHarm(frame);
    host.saw(harm, () => {
      setStruck(attacker, p, harm.dmg);
      hurtPlayer(p, harm.dmg);
    });
    report(t + 50);
  };
  return { room, seat, host, lines, down, up, blow, report };
}

test('vitals: an honest client\'s own door - the Raven, Foresight, Dancer\'s Step, Bulwark, Divine Grace, Titan\'s Mending - with heals and a rest, is never cut', { skip }, async () => {
  const { p, sheet } = await hero(EVADER);
  const book = guardBookOf(sheet);
  assert.deepEqual([[...book.evaders.keys()], book.loot.raven, book.loot.bulwark, poolBookOf(sheet).mend?.kind, book.saves[GUARD.loot].length], [[GUARD.martial, GUARD.arcane], 15, 5, 'mending', 1], 'the record the server restored holds the evaders, the guards and the mending');
  const T = table(p, sheet);
  const HEAL = { name: 'Heal', element: 4, rangeType: 0, custom: true, effects: [{ type: 10, subType: 8, durationBase: 0, durationMod: 0, durationPerLevel: 1, chanceBase: 100, chanceMod: 0, chancePerLevel: 1, magnitudeBaseLow: 10, magnitudeBaseHigh: 10, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1 }] };
  _resetLootPowersForTests();
  T.report(0);
  const max = p.maxHealth;
  let t = 1000;
  for (let k = 0; k < 400 && p.health > 0; k++, t += 1000) {
    T.blow(1 + ((k * 7) % Math.ceil(max / 3)), t);
    if (p.health < max / 2) {
      T.room.vitals.healCast(T.seat, HEAL, 20, T.seat, t + 100);
      p.health = Math.min(max, p.health + 10);
      T.report(t + 400);
    }
  }
  for (let k = 0; k < 16 && p.health > 0; k++, t += 1000) T.blow(max, t);
  const claims = T.up.flatMap((f) => f.g ?? []);
  const of = (code, n) => claims.filter((c) => c[1] === code && (n == null || c[2] === n)).length;
  assert.ok(of(EVADE, GUARD.martial) > 10 && of(EVADE, GUARD.arcane) > 10, `Dancer's Step ${of(EVADE, GUARD.martial)}, Foresight ${of(EVADE, GUARD.arcane)}`);
  assert.ok(of(GUARD.loot) > 100, `the loot's guards and the Raven claimed ${of(GUARD.loot)} times`);
  assert.equal(of(SAVE, GUARD.loot), 1, 'Divine Grace turned one death');
  assert.equal(T.seat.vitals.claimsPastN, 0, `no claim past the record: ${T.lines.join(' | ')}`);
  assert.deepEqual(T.down.filter((f) => f.c > 0), [], `no cut: ${JSON.stringify(T.up.slice(-12))} ${JSON.stringify(T.down.slice(-6))} ${T.lines.join(' | ')}`);
  assert.deepEqual([T.seat.vitals.pastN, T.seat.vitals.dead], [0, p.health <= 0], 'no rise past the count; dead only when the client died');
});

/**
 * The blows a client takes to die at one 1 s blow of `dmg` a second, on seeds from `seed`: an honest one through its own
 * door, or a cheat that never lowers its health and claims every step of the door on every blow.
 */
async function blowsToDie({ p, sheet }, { cheat, dmg, seed }) {
  _resetLootPowersForTests();
  p.health = p.maxHealth;
  const T = table(p, sheet);
  const random = Math.random;
  Math.random = lcg(seed);
  try {
    T.report(0);
    const max = p.maxHealth;
    let n = 1;
    for (let k = 1; k <= 400; k++) {
      const t = k * 1000;
      if (!cheat) {
        T.blow(dmg, t);
        if (p.health <= 0 || T.seat.vitals.dead) return k;
        continue;
      }
      const frame = { t: 'harm', i: 0, dmg };
      const w = T.room.vitals.harm(T.seat, { i: 0, entity: {} }, dmg, t, frame);
      const g = [[w, EVADE, GUARD.martial], [w, EVADE, GUARD.arcane], [w, GUARD.loot, dmg], [w, GUARD.sets, dmg], [w, GUARD.martial, dmg], [w, GUARD.arcane, dmg], [w, GUARD.sky, dmg], [w, SHIELD, dmg], [w, SAVE, GUARD.loot], [w, MERCY, 0]];
      T.room.vitals.report(T.seat, readGsVit({ t: 'vit', n: ++n, w, h: max, hm: max, g }), t + 50);
      if (T.seat.vitals.dead) return k;
    }
    return Infinity;
  } finally {
    Math.random = random;
  }
}

test('vitals: a client that ignores its damage and claims every guard dies about when an honest one of its record would; with no powers, as an unguarded one', { skip }, async () => {
  const bare = await hero();
  const evader = await hero(EVADER);
  const dmg = Math.ceil(evader.p.maxHealth / 5);
  const runs = [];
  for (let seed = 1; seed <= 12; seed++) {
    runs.push({
      bare: await blowsToDie(bare, { cheat: false, dmg, seed }),
      bareCheat: await blowsToDie(bare, { cheat: true, dmg, seed }),
      evader: await blowsToDie(evader, { cheat: false, dmg, seed }),
      evaderCheat: await blowsToDie(evader, { cheat: true, dmg, seed }),
    });
  }
  const mean = (k) => runs.reduce((n, r) => n + r[k], 0) / runs.length;
  const said = `unguarded ${mean('bare')}, its cheat ${mean('bareCheat')}; the evader ${mean('evader')}, its cheat ${mean('evaderCheat')} blows`;
  assert.ok(Number.isFinite(mean('bareCheat')) && Number.isFinite(mean('evaderCheat')), `every cheat died: ${said}`);
  assert.ok(mean('bareCheat') <= mean('bare') + 2, `no powers: the cheat lasts the bank's blow or two longer at most - ${said}`);
  assert.ok(mean('evaderCheat') <= mean('evader') * 1.25 + 2, `the evader: the cheat lasts about as long as its honest self, the bank's blows more - ${said}`);
  test.diagnostic?.(said);
  console.log(`time to death, ${dmg} a blow at ${evader.p.maxHealth} health: ${said}`);
});

test('vitals: Titan\'s Mending runs on the server\'s count - a foe\'s hit of 30% sends two heals of 15% a magic round apart, which the honest page lands uncut, then recovers 30 s; a page that heals itself for it is cut', { skip }, async () => {
  const { p, sheet } = await hero({ gear: ['titanheart'] });
  const power = powerOf('titanheart');
  const max = p.maxHealth;
  const each = Math.ceil((max * power.heal) / power.rounds / 100);
  const hit = Math.ceil((max * power.hit) / 100);
  const gains = (T) => T.down.filter((frame) => frame.t === 'gain');
  const cuts = (T) => T.down.filter((frame) => frame.c > 0);
  _resetLootPowersForTests();
  const honest = table(p, sheet, { bank: 'off' });
  honest.report(0);
  honest.blow(hit - 1, 1000);
  honest.report(1000 + 2 * MENDING_ROUND_MS);
  assert.deepEqual(gains(honest), [], 'a hit under its share wakes nothing');
  honest.blow(hit, 20_000);
  const woke = 20_050;
  assert.equal(p.health, max - 2 * hit + 1, 'the page heals nothing for it while the server counts its health');
  honest.report(woke + MENDING_ROUND_MS - 1);
  assert.deepEqual(gains(honest), [], 'nothing before a magic round');
  honest.report(woke + MENDING_ROUND_MS);
  honest.report(woke + 2 * MENDING_ROUND_MS);
  assert.deepEqual(gains(honest), [{ t: 'gain', h: each, mr: 1 }, { t: 'gain', h: each, mr: 2 }], 'two rounds, a magic round apart');
  assert.deepEqual([p.health, honest.seat.vitals.hp], [max - 2 * hit + 1 + 2 * each, max - 2 * hit + 1 + 2 * each], 'the page landed both, and the server counted them');
  honest.blow(hit, woke + 29_000);
  honest.report(woke + 29_000 + 3 * MENDING_ROUND_MS);
  assert.equal(gains(honest).length, 2, 'recovering for 30 s after it woke');
  honest.blow(hit, woke + 30_000);
  honest.report(woke + 30_050 + 2 * MENDING_ROUND_MS);
  assert.equal(gains(honest).length, 4, 'then it wakes again');
  assert.deepEqual(cuts(honest), [], `no cut: ${honest.lines.join(' | ')}`);
  _resetLootPowersForTests();
  p.health = max;
  const cheat = table(p, sheet, { bank: 'off' });
  cheat.report(0);
  cheat.blow(hit, 1000);
  p.health += 2 * each;
  cheat.report(1050 + GS_VIT_REPORT_MS);
  assert.ok(cuts(cheat).length > 0, `a page that heals itself for it at once is cut: ${cheat.lines.join(' | ')}`);
  cheat.report(1050 + 2 * MENDING_ROUND_MS);
  assert.ok(cheat.seat.vitals.hp <= max - hit + 2 * each, 'and the count gains no more than the honest page\'s');
});

test('gs vitals host: a report goes out from a timer when the frame loop sleeps, so a background tab answers inside VIT_ACK_MS', () => {
  const timers = [];
  const fake = { setTimeout: (fn, ms) => timers.push({ fn, ms }), clearTimeout() {} };
  let clock = 0;
  const sent = [];
  const entity = { health: 80, maxHealth: 100, magicka: 10, maxMagicka: 20, fatigue: 100, stats: { strength: 50, endurance: 50 }, activeEffects: [] };
  const host = createGsVitalsHost({ mode: 'dungeon' }, { live: () => true, send: (f) => sent.push(f) > 0, entity, now: () => clock, timers: fake });
  host.welcome(true);
  host.pump(0);
  assert.equal(sent.length, 1);
  clock = 100;
  host.saw({ t: 'harm', i: 0, dmg: 5, w: 1 });
  entity.health = 75;
  assert.equal(host.pump(clock), false, 'held by the pace');
  assert.equal(timers.length, 1, 'a timer will send it');
  assert.ok(timers[0].ms <= GS_VIT_REPORT_MS);
  assert.equal(host.pump(150), false);
  assert.equal(timers.length, 1, 'one timer at a time');
  clock = 1000 + timers[0].ms;
  timers[0].fn();
  assert.deepEqual([sent.length, sent.at(-1).w, sent.at(-1).h], [2, 1, 75], 'a browser that holds a background timer a second still reports');
  assert.ok(clock < VIT_ACK_MS);
});

test('gs vitals host: the door rolls a served blow\'s seed while it lands, and its own roll after', () => {
  const entity = { health: 80, maxHealth: 100, magicka: 10, maxMagicka: 20, fatigue: 100, stats: { strength: 50, endurance: 50 }, activeEffects: [] };
  const host = createGsVitalsHost({ mode: 'dungeon' }, { live: () => true, send: () => true, entity });
  host.welcome(true);
  let inside = null;
  host.saw({ t: 'harm', i: 0, dmg: 5, w: 1, ev: 77 }, () => {
    inside = doorRoll('martialPowers', () => 0.5);
  });
  assert.equal(inside, gsDoorRoll(77, GUARD.martial));
  assert.equal(doorRoll('martialPowers', () => 0.5), 0.5);
});

test('gs magic host: a told release is numbered on its token, and its gift names the mates, at most GS_GIFT_MATES_MAX a frame', () => {
  const sent = [];
  const effect = { type: 10, subType: 8, durationBase: 3, durationMod: 0, durationPerLevel: 1, chanceBase: 100, chanceMod: 0, chancePerLevel: 1, magnitudeBaseLow: 10, magnitudeBaseHigh: 20, magnitudeLevelBase: 1, magnitudeLevelHigh: 2, magnitudePerLevel: 1 };
  const spell = { name: 'Mend All', element: 4, rangeType: 3, custom: true, effects: [effect] };
  const host = createGsMagicHost({ mode: 'dungeon' }, { live: () => true, send: (f) => sent.push(f) > 0, entity: { spells: [spell] } });
  try {
    const token = {};
    assert.equal(servedCasts().gift(token, ['relay000m']), false, 'a release the server was not told of');
    assert.equal(servedCasts().cast(spell, [0, 1, 0], [0, 0, 1], false, false, token), true);
    assert.equal(token.served, sent[0].n);
    const ids = Array.from({ length: GS_GIFT_MATES_MAX + 1 }, (_, i) => `relay${String(i).padStart(4, '0')}`);
    assert.equal(servedCasts().gift(token, ids), true);
    assert.deepEqual(sent.slice(1).map((f) => [f.t, f.n, f.as.length]), [['gift', token.served, GS_GIFT_MATES_MAX], ['gift', token.served, 1]]);
  } finally {
    host.stop();
  }
});

test('gs vitals host: what the door kept off a blow is claimed by registry, and a step the server does not know is left to stick', () => {
  assert.deepEqual(doorClaims(4, { kept: [], evade: 'martialPowers' }), [[4, EVADE, GUARD.martial]]);
  assert.deepEqual(doorClaims(4, { kept: [['lootPowers', 3.333], ['someone', 2], ['sigilSets', 0]], shield: 2.5, save: 'lootPowers' }), [[4, GUARD.loot, 3.33], [4, SHIELD, 2.5], [4, SAVE, GUARD.loot]]);
  assert.deepEqual(doorClaims(4, { kept: [], mercy: true }), [[4, MERCY, 0]]);
  assert.deepEqual(doorClaims(4, { kept: [], evade: 'someone' }), []);
  for (const bad of [[[1, 7, 0]], [[1, 7, 6]], [[1, 9, 1]], [[1, 1, -1]], [[1, 1, Infinity]], [[-1, 1, 1]], [[1, 10, 1]], [[1, 1]]]) {
    assert.equal(readGsVit({ n: 1, w: 0, h: 1, hm: 1, g: bad }), null, JSON.stringify(bad));
  }
  assert.equal(readGsVit({ n: 1, w: 0, h: 1, hm: 1, g: new Array(33).fill([1, 1, 1]) }), null, 'past the claims a report carries');
  assert.equal(readGsHarm({ t: 'harm', i: 0, dmg: 5, ev: -1 }), null);
  assert.equal(readGsHarm({ t: 'harm', i: 0, dmg: 5, ev: 2 ** 32 }), null);
});

test('client door: a served blow\'s door records each step for the report: the evasion, each guard\'s points, the save', { skip }, async () => {
  const { p } = await hero(EVADER);
  const attacker = { name: 'an orc' };
  const land = (dmg) => {
    setStruck(attacker, p, dmg);
    hurtPlayer(p, dmg);
  };
  const traced = (ev, dmg) => {
    openDoorTrace();
    setDoorRolls((name) => gsDoorRoll(ev, gsRollCode(name)));
    try {
      land(dmg);
    } finally {
      setDoorRolls(null);
    }
    return closeDoorTrace();
  };
  _resetLootPowersForTests();
  p.health = p.maxHealth - 1;
  const dodged = seedWhere((e) => gsDoorRoll(e, GUARD.martial) < 0.05 && gsDoorRoll(e, GUARD.arcane) >= 0.2);
  const dodge = traced(dodged, 5);
  assert.equal(dodge[0].evade, 'martialPowers', 'Dancer\'s Step on its roll');
  const ev = seedWhere((e) => gsDoorRoll(e, GUARD.martial) >= 0.2 && gsDoorRoll(e, GUARD.arcane) >= 0.2 && gsDoorRoll(e, GUARD.loot) >= 0.2);
  const before = p.health;
  const hit = traced(ev, 9);
  assert.deepEqual(hit[0].kept.map(([name]) => name), ['lootPowers'], 'Bulwark kept its points');
  assert.equal(before - p.health, 9 - hit[0].kept[0][1]);
  assert.equal(traced(ev, 0).length, 0, 'no blow, no step');
});

const CEMETERY = 'dungeon:m131233';

test('pool: a room worker hears the hello\'s vt - under enforce a counting client is seated with the foes, one that counts nothing without', { skip }, async (t) => {
  const { subtle } = globalThis.crypto;
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  const gs = await createGameServer({ port: 0, publicKey: await importPublicKeyB64(raw, { subtle }), log: () => {}, foes: true, vitals: 'enforce', workers: 1, setup: { arena2: ARENA2 } });
  t.after(() => gs.close());
  const welcome = async (account, id, vt) => {
    const tok = await mintToken({ s: account, n: 'Tester', k: 'linked', ad: 'gs' }, kp.privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
    const ws = new WebSocket(`ws://localhost:${gs.port}/play`);
    const got = new Promise((resolve, reject) => {
      ws.on('message', (d) => {
        const m = JSON.parse(String(d));
        if (m.t === 'welcome') resolve(m);
      });
      ws.on('close', (code) => reject(new Error(`the socket closed with ${code} before the welcome`)));
    });
    ws.on('open', () => ws.send(JSON.stringify({ t: 'hello', tok, room: CEMETERY, id, ...(vt ? { vt: 1 } : {}) })));
    const m = await got;
    ws.close();
    return m;
  };
  const counting = await welcome('acct-vt', 'relay0001', true);
  assert.deepEqual([counting.foes, counting.vt], [true, 1], 'the worker read the vt the hello carried');
  const old = await welcome('acct-old', 'relay0002', false);
  assert.deepEqual([old.foes, old.vt], [undefined, undefined]);
});

const fx = (type, subType) => ({
  type, subType, durationBase: 3, durationMod: 0, durationPerLevel: 1, chanceBase: 100, chanceMod: 0, chancePerLevel: 1,
  magnitudeBaseLow: 10, magnitudeBaseHigh: 20, magnitudeLevelBase: 1, magnitudeLevelHigh: 2, magnitudePerLevel: 1,
});

test('gift: an area and a missile that reach party mates tell the game server, one frame naming every mate a release reached', () => {
  const told = [];
  let released = 0;
  setServedCasts({
    holds: () => false,
    cast: (_sp, _eye, _dir, _free, _elsewhere, token) => {
      if (token) token.served = ++released;
      return true;
    },
    ally: () => true,
    gift: (token, ids) => told.push([token?.served ?? null, ids]) > 0,
  });
  try {
    const player = { isPlayer: true, level: 4, health: 20, maxHealth: 50, maxMagicka: 500, magicka: 500, skills: new Array(40).fill(50), skillUses: new Array(40).fill(0), stats: { intelligence: 50, willpower: 50, endurance: 50, strength: 50 }, career: {}, activeEffects: [] };
    let mates = [];
    const sinks = { hurt() {}, heal() {}, drainMagicka() {}, restoreMagicka() {}, drainFatigue() {}, restoreFatigue() {} };
    const magic = createPlayerMagic({
      renderer: { createBillboardBatch: () => ({}), destroyBillboardBatch() {} },
      audio: { playOneShot() {}, playOneShotId() {}, play3d() {}, play3dId() {} },
      getTexture: async () => ({ getSize: () => [16, 16], getScale: () => [0, 0] }),
      uploadRecord() {}, uploadRecordFrame() {},
      collider: { raycast: () => Infinity, heightAt: () => -100 },
      playerEntity: player, playerSinks: { ...sinks, say() {} }, say() {}, surfacePlayer() {},
      foes: () => [], foeSinks: () => sinks, absorbCtx: () => ({ inside: true, day: false }), rolls: () => 0.99, startCastAnim: null,
      allyTarget: () => null, castAtAlly: () => true, allyMarks: () => mates,
    });
    const eye = [0, 0.9, 0];
    const ahead = [0, 0, 1];
    const cast = (spell) => {
      magic.readySpell(spell);
      magic.castInput(eye, ahead);
      magic.firePending(eye, ahead);
      for (let s = 0; s < 1.5; s += 1 / 60) magic.update(1 / 60, [0, -50, 0], ahead);
    };
    magic.firePending(eye, ahead);
    mates = [{ id: 'peer-0002', name: 'Bran', feet: [1, 0, 1], height: 1.8 }, { id: 'peer-0003', name: 'Cass', feet: [-1, 0, 1], height: 1.8 }];
    cast({ name: 'Mend All', element: 4, rangeType: 3, effects: [fx(10, 8), { type: -1, subType: -1 }] });
    assert.deepEqual(told, [[1, ['peer-0002', 'peer-0003']]], 'an area: one frame for both, by its release');
    mates = [{ id: 'peer-0002', name: 'Bran', feet: [0, 0, 6], height: 1.8 }];
    cast({ name: 'Mend Bolt', element: 4, rangeType: 2, effects: [fx(10, 8), { type: -1, subType: -1 }] });
    assert.deepEqual(told.at(-1), [2, ['peer-0002']], 'a missile that met a mate, by its own release');
  } finally {
    setServedCasts(null);
  }
});
