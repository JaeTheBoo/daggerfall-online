// A record's own powers on the server: its spells, blows and arrows rolled from its sheet through the seat's door
// (game-server/src/seatRolls.js) as its client rolls them online, with its gear, its paths, their memory and its
// skills past 100, and without the sky, whose tree the account holds. The paths' riders answer a seat's spell here, a
// reflection lands only from a source the server sees, and a carried spell keeps its own path.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { applySpell, isSpellReflectionEffect, rollDuration } from '../../src/systems/effects.js';
import { SKILLS } from '../../src/systems/skills.js';
import { createCharacter } from '../../src/systems/chargen.js';
import { buildCustomCareer } from '../../src/systems/customClass.js';
import { masterSkill } from '../../src/systems/masterSkills.js';
import { choosePath, PATH_BY_ID, PATH_NUMBERS } from '../../src/systems/arcanePaths.js';
import { chooseMartialPath, MARTIAL_NUMBERS } from '../../src/systems/martialPaths.js';
import { pathSpellPower } from '../../src/systems/arcanePowers.js';
import { martialBlowPct, _resetMartialPowersForTests } from '../../src/systems/martialPowers.js';
import { signatureSpell } from '../../src/systems/signatureSpells.js';
import { spellPowerMult, spellPierce } from '../../src/systems/spell/spellPower.js';
import * as LR from '../../src/systems/loot/lootRarity.js';
import * as LP from '../../src/systems/loot/lootPowers.js';
import { equipItem } from '../../src/systems/equip.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { calculateAttackDamage } from '../../src/combat/formulas.js';
import { weaponGearRoll } from '../../src/systems/weaponMastery.js';
import { playerArrowDamage } from '../../src/combat/arrowFlight.js';
import { computeEnchantmentMods, ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { computeEntityMods } from '../../src/systems/entityMods.js';
import { FIRM_NODES } from '../../src/net/firmament/firmamentTree.js';
import { pathTo } from '../../src/net/firmament/firmamentLaw.js';
import { setFirmamentTree, setFirmamentOnline, _resetFirmamentLiveForTests } from '../../src/systems/firmamentLive.js';
import { firmamentAwake, withoutFirmament } from '../../src/systems/firmamentPowers.js';
import { spellKey } from '../../src/net/gsWire.js';
import { recordStats, stockSheet } from '../../game-server/src/character.js';
import { carriedSpell, heldBook } from '../../game-server/src/spellBook.js';
import { ROUND_MS } from '../../game-server/src/spells.js';
import { weaponOf } from '../../game-server/src/foes.js';
import { asSeat, rollAsSeat } from '../../game-server/src/seatRolls.js';
import { ARENA2, skip, seeded, room, caster, castOf, clientRig, fly, fx, ROT } from './spellRoom.mjs';

const { Destruction: D, Mysticism: MY, BluntWeapon: BW, Archery: AR, LongBlade: LB, ShortBlade: SB } = SKILLS;
const STATS = { strength: 60, intelligence: 70, willpower: 60, agility: 60, endurance: 50, personality: 40, speed: 50, luck: 50 };
const minors = [SKILLS.Dodging, SKILLS.Medical, SKILLS.Etiquette, SKILLS.Streetwise, SKILLS.Lockpicking, SKILLS.Swimming];
const spellblade = buildCustomCareer({ name: 'Spellblade', hp: 10, stats: STATS, skills: [D, MY, BW, AR, SKILLS.Restoration, SKILLS.Alteration, ...minors] });
const swordsman = buildCustomCareer({ name: 'Swordsman', hp: 12, stats: STATS, skills: [LB, SB, AR, BW, SKILLS.Axe, SKILLS.Restoration, ...minors] });

/** The page's own switch (onlineLane.js isOnlinePage): the client plays online, the server has no page. */
function page(online, fn) {
  const had = Object.hasOwn(globalThis, 'location') ? globalThis.location : undefined;
  globalThis.location = { search: online ? '?online' : '' };
  try {
    return fn();
  } finally {
    if (had === undefined) delete globalThis.location;
    else globalThis.location = had;
  }
}
const lcg = (seed) => () => ((seed = (seed * 1103515245 + 12345) & 0x7fffffff), (seed >>> 8) / 0x800000);
const wear = (e, it) => (e.items.push(it), equipItem(e, it), it);
const refold = (e) => page(true, () => (computeEnchantmentMods(e), computeEntityMods(e)));
function legendary(id) {
  const rec = LR.legendaryById(id);
  const t = rec.templates[0];
  const base = rec.group === 'Weapons' ? createWeapon(t, 3, () => 0.5) : mintCondition({ group: rec.group, templateIndex: t, name: 'X', flags: 0 });
  return Object.assign(LR.applyRarity(base, 'legendary', lcg(1), [rec]), { isIdentified: true });
}
const ring = (affixes) => Object.assign(mintCondition({ group: 'Jewellery', templateIndex: 135, name: 'Ring', flags: 0 }), { rarity: 'rare', affixes, isIdentified: true });

/** A character at level 20, online, of `career`, its `mastered` skills at 150, its paths chosen and `kit` worn. */
function character(career, mastered, { arcane = null, martial = null } = {}, kit = []) {
  const data = { ...playerEntity };
  delete data.equip;
  const p = structuredClone(data);
  createCharacter(p, career, -1, { rolls: () => 0.5 });
  p._online = true;
  p.level = 20;
  for (const id of mastered) {
    p.skills[id] = 100;
    assert.equal(masterSkill(p, id).ok, true);
    p.skills[id] = 150;
  }
  if (arcane) assert.equal(choosePath(p, arcane).ok, true);
  if (martial) assert.equal(chooseMartialPath(p, martial).ok, true);
  for (const it of kit) wear(p, it);
  refold(p);
  return p;
}
/** A spellblade: Destruction, Mysticism, Blunt Weapon and Archery mastered, the Spellbreaker's path and the Crusader's. */
const hero = (...kit) => character(spellblade, [D, MY, BW, AR], { arcane: 'spellbreaker', martial: 'crusader' }, kit);
/** The client's character as a game server restores its record. */
const served = async (client) => (await recordStats(JSON.stringify(snapshotPlayer(client)), { arena2: ARENA2 })).sheet;
/** The same sheet as a peer's stand-in: no one's own powers. */
const standIn = (sheet) => Object.assign(Object.create(Object.getPrototypeOf(sheet)), sheet, { servedPlayer: false });

/** What `spell` lands on `f` from `who` through the real applySpell, on the same rolls: on the client, or on the
 *  server through the seat's door. */
function dealt(f, who, spell, online) {
  return page(online, () => {
    f.entity.health = f.entity.maxHealth;
    f.entity.activeEffects = [];
    let n = 0;
    const land = () => applySpell(spell, 20, f.entity, { hurt: (d) => (n += d) }, seeded(3), { entity: who, sinks: {} });
    if (online) land();
    else asSeat(who, land);
    return n;
  });
}
/** `count` blows of `weapon` (or arrows from it) from `who` at `f`, each on its own seeded rolls: on the client, or on
 *  the server through the seat's door. Answers each blow. */
function blows(f, who, weapon, online, { arrow = false, count = 40 } = {}) {
  return page(online, () => {
    const each = [];
    for (let k = 1; k <= count; k++) {
      f.entity.health = f.entity.maxHealth;
      f.entity.activeEffects = [];
      const roll = () =>
        arrow
          ? playerArrowDamage({ weapon }, f, { playerEntity: who, swing: { damage: 0, toHit: 0 }, rolls: seeded(k) })
          : calculateAttackDamage(who, f.entity, { weapon, rolls: seeded(k) });
      each.push(online ? roll() : rollAsSeat(who, f.entity, roll));
    }
    return each;
  });
}
const sum = (list) => list.reduce((a, b) => a + b, 0);
const walk = (start, ...to) => {
  const t = { start, keys: [] };
  for (const k of to) t.keys.push(...pathTo(t, k));
  return t;
};
const node = (name) => [...FIRM_NODES.values()].find((n) => n.name === name)?.key;

test('own powers: a record casts as its client does online, with its potency ring, its path\'s pierce and its school past 100', { skip }, async () => {
  const { used: [f], book } = await room([[1.5, 0, 0]]);
  assert.equal(LR.lootRarityOn(), true, 'the server reads the gear\'s lines');
  const client = hero(ring([{ id: 'potency', value: 10 }]));
  const sheet = await served(client);
  assert.equal(page(false, () => LP.lootSpellPower(sheet, f.entity)), 10, 'the ring counts on the server');
  assert.equal(page(false, () => spellPierce(sheet, f.entity)), page(true, () => spellPierce(client, f.entity)));
  assert.ok(page(false, () => spellPierce(sheet, f.entity)) >= PATH_NUMBERS.sunder.points, 'Sunder');
  assert.equal(page(false, () => spellPowerMult(sheet, f.entity)), page(true, () => spellPowerMult(client, f.entity)));
  for (const index of [7, 8, 14]) {
    const spell = book.get(index);
    const mine = dealt(f, client, spell, true);
    assert.equal(dealt(f, sheet, spell, false), mine, `${spell.name}: the server's roll is the client's`);
    assert.ok(dealt(f, standIn(sheet), spell, false) < mine, `${spell.name}: more than a stand-in rolls`);
  }
});

test('own powers: a record\'s blows and arrows are its client\'s - its weapon\'s Legendary, its martial path and its weapon past 100', { skip }, async () => {
  const { used: [f] } = await room([[1.5, 0, 0]]);
  f.entity.careerIndex = 15;
  assert.equal(LP.foeGroup(f.entity), 'undead', 'a Skeletal Warrior');
  const mace = legendary('graveward');
  const client = hero(mace);
  const sheet = await served(client);
  assert.equal(page(true, () => martialBlowPct(client, f.entity)) > 0, true, 'the Crusader\'s Purge');
  assert.equal(page(false, () => martialBlowPct(sheet, f.entity)), page(true, () => martialBlowPct(client, f.entity)));
  const mine = blows(f, client, mace, true);
  assert.deepEqual(blows(f, sheet, weaponOf(sheet), false), mine, 'the server\'s blows are the client\'s');
  assert.ok(sum(blows(f, standIn(sheet), weaponOf(sheet), false)) < sum(mine), 'and more than a stand-in\'s');
  const bow = Object.assign(LR.applyRarity(createWeapon(130, 3, () => 0.5), 'rare', lcg(5)), { isIdentified: true });
  const archer = hero(bow);
  const record = await served(archer);
  assert.deepEqual(weaponOf(record).affixes, bow.affixes, 'the bow\'s lines come with the record');
  const shot = blows(f, archer, bow, true, { arrow: true });
  assert.deepEqual(blows(f, record, weaponOf(record), false, { arrow: true }), shot, 'the server\'s arrows are the client\'s');
  assert.ok(sum(blows(f, standIn(record), weaponOf(record), false, { arrow: true })) < sum(shot), 'and more than a stand-in\'s');
});

test('own powers: a record\'s gear on its weapon skill rolls into its served blows as into its client\'s', { skip }, async () => {
  const { used: [f] } = await room([[1.5, 0, 0]]);
  const sword = createWeapon(120, 3, () => 0.5);
  const gear = () => ring([{ id: 'skill', param: LB, value: 30 }]);
  const client = character(swordsman, [LB], {}, [sword, gear(), gear()]);
  const sheet = await served(client);
  assert.equal(sheet.peer && sheet.servedPlayer, true, 'the record is a peer the server rolls for');
  assert.deepEqual(page(false, () => weaponGearRoll(sheet, weaponOf(sheet))), [6, 12], '60 points of Long Blade gear');
  const mine = blows(f, client, sword, true);
  assert.deepEqual(blows(f, sheet, weaponOf(sheet), false), mine, 'the server\'s blows are the client\'s, the gear\'s roll in them');
  assert.ok(sum(blows(f, standIn(sheet), weaponOf(sheet), false)) < sum(mine), 'and more than a stand-in\'s');
});

test('own powers: a path\'s stacks build on the server as on the client, in each seat\'s own memory', { skip }, async () => {
  const { used: [f] } = await room([[1.5, 0, 0]]);
  _resetMartialPowersForTests();
  const sword = createWeapon(120, 3, () => 0.5);
  const client = character(swordsman, [LB, SB], { martial: 'blademaster' }, [sword]);
  const sheet = await served(client);
  const other = await served(client);
  const mine = blows(f, client, sword, true, { count: 8 });
  assert.deepEqual(blows(f, sheet, weaponOf(sheet), false, { count: 8 }), mine, 'Flowing Steel builds blow by blow alike');
  const stacked = page(true, () => martialBlowPct(client, f.entity));
  assert.ok(stacked >= MARTIAL_NUMBERS.flowingSteel.pct * 2, 'the client\'s stacks');
  assert.equal(page(false, () => asSeat(sheet, () => martialBlowPct(sheet, f.entity))), stacked, 'the seat\'s, the same');
  assert.equal(page(false, () => asSeat(other, () => martialBlowPct(other, f.entity))), 0, 'another seat on the same record has none');
});

test('own powers: the sky is the client\'s alone - a record plays as its client would with no tree', { skip }, async (t) => {
  t.after(() => _resetFirmamentLiveForTests());
  const { used: [f], book } = await room([[1.5, 0, 0]]);
  const mace = legendary('graveward');
  const client = hero(mace);
  const sheet = await served(client);
  setFirmamentOnline(true);
  setFirmamentTree(walk('mg.start', node('Atronach\'s Pact')));
  refold(client);
  assert.equal(page(true, () => firmamentAwake(client)), true);
  assert.equal(page(false, () => firmamentAwake(sheet)), false, 'the tree in force is the local player\'s');
  const bolt = book.get(8);
  const sky = dealt(f, client, bolt, true);
  const bare = withoutFirmament(client, () => dealt(f, client, bolt, true));
  assert.ok(sky > bare, 'the sky adds to the client\'s spell');
  assert.equal(dealt(f, sheet, bolt, false), bare, 'and nothing on the server');
  setFirmamentTree(walk('st.start', 'st.r1', 'st.k1'));
  refold(client);
  // The bare blows first, on each side, so each weapon's carried fraction starts alike.
  const blowsBare = withoutFirmament(client, () => blows(f, client, mace, true));
  assert.deepEqual(blows(f, sheet, weaponOf(sheet), false), blowsBare, 'nothing on the server');
  assert.ok(sum(blows(f, client, mace, true)) > sum(blowsBare), 'where the sky adds to the client\'s blow');
});

test('own powers: a power whose memory has no seat\'s is the client\'s alone - First Blood rides no served blow', { skip }, async () => {
  const { used: [f] } = await room([[1.5, 0, 0]]);
  LP._resetLootPowersForTests();
  const client = hero(legendary('duelists-vambrace'));
  const sheet = await served(client);
  assert.ok(page(true, () => LP.lootBlow(null, 20, client, f.entity, {})) > 20, 'the client\'s first blow');
  assert.equal(page(false, () => asSeat(sheet, () => LP.lootBlow(null, 20, sheet, f.entity, {}))), 20, 'the server\'s: nothing');
});

/** A seat on a record of `path`'s, its two schools mastered, with its signature spell in its book. */
function pathSeat(path, pos = [0, 0, 0], rid = `seat-${path}`) {
  const spell = signatureSpell(path);
  const seat = caster(pos, [spell], rid);
  const [a, b] = PATH_BY_ID[path].schools;
  const skills = new Array(35).fill(50);
  skills[a] = skills[b] = 100;
  Object.assign(seat.sheet, { servedPlayer: true, _online: true, arcanePath: path, masteredSkills: [a, b], skills, maxHealth: 120, health: 120 });
  return { seat, spell };
}
const gains = (seat) => seat.sent.filter((m) => m.t === 'gain');

test('riders: a path\'s rider answers a seat\'s signature spell on the server - a heal, a bundle and an arc - each seat its own', { skip }, async () => {
  const { foes, used: [f, g] } = await room([[1.5, 0, 0], [1.5, 0, 2]]);
  foes.rolls = () => 0.99;
  const necro = pathSeat('necromancer');
  assert.deepEqual(foes.spells.cast(necro.seat, castOf(necro.seat, necro.spell, f), 1000), { flew: true });
  fly(foes);
  assert.ok(f.entity.health < 500, 'Siphon Life landed');
  assert.ok(gains(necro.seat)[0]?.h > 0, 'and half of it comes back to its caster');
  const mage = pathSeat('battlemage', [0, 0, 0], 'seat-b');
  assert.deepEqual(foes.spells.cast(mage.seat, castOf(mage.seat, mage.spell, f), 1000), { flew: true });
  fly(foes);
  const [aegis] = gains(mage.seat);
  assert.equal(aegis?.r, 'battlemage', 'Aegis Bolt\'s Shield goes down to its caster');
  assert.ok(aegis.rn >= 1 && aegis.rn <= Math.round((120 * PATH_NUMBERS.aegisBolt.most) / 100));
  const chain = pathSeat('elementalist', [0, 0, 0], 'seat-c');
  const other = pathSeat('elementalist', [0, 0, 0], 'seat-d');
  const health = g.entity.health;
  assert.deepEqual(foes.spells.cast(chain.seat, castOf(chain.seat, chain.spell, f), 1000), { flew: true });
  fly(foes);
  assert.ok(g.entity.health < health, 'Chain Lightning arcs onto the foe beside');
  const conflux = (sheet) => page(false, () => asSeat(sheet, () => pathSpellPower(sheet, f.entity)));
  assert.equal(conflux(chain.seat.sheet), PATH_NUMBERS.conflux.pct, 'its caster\'s Conflux, in its seat\'s memory');
  assert.equal(conflux(other.seat.sheet), 0, 'and no other seat\'s');
  assert.equal(page(false, () => pathSpellPower(chain.seat.sheet, f.entity)), 0, 'nor the local player\'s');
});

test('riders: the client lands a gain\'s magicka on its player, and a rider\'s bundle as a power', () => {
  const rig = clientRig({ live: () => true });
  try {
    rig.magic.update(0.016, [0, 0, -6]);
    rig.host.gain({ t: 'gain', m: 9 });
    assert.deepEqual(rig.given, [['magicka', 9]]);
    rig.host.gain({ t: 'gain', r: 'battlemage', rn: 24 });
    const shield = rig.player.activeEffects.find((a) => a.kind === 'shield' && !a.ended);
    assert.ok(shield, 'Aegis Bolt\'s Shield on the player');
    rig.host.gain({ t: 'gain', r: 'necromancer' });
    assert.equal(rig.player.activeEffects.filter((a) => !a.ended).length, 1, 'a rider no path sends down lands nothing');
  } finally {
    rig.host.stop();
  }
});

test('reflect: a reflection lands from a self cast the server judged, in its duration, or from an item that casts one while held', { skip }, async () => {
  const { foes, used: [f], book } = await room([[1.2, 0, 0]]);
  // Every roll passes, so each source the server sees reflects.
  foes.rolls = () => 0;
  const mirror = [...book.values()].find((sp) => sp.rangeType === 0 && sp.effects.some((e) => e.type >= 0 && isSpellReflectionEffect(e)));
  assert.ok(mirror, 'a stock Spell Reflection');
  const seat = caster([0, 0, 0], [mirror]);
  Object.assign(seat.sheet, { servedPlayer: true, _online: true });
  const shock = book.get(8);
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, mirror, f), 1000), { landed: 0 });
  const effect = mirror.effects.find((e) => e.type >= 0 && isSpellReflectionEffect(e));
  const until = 1000 + rollDuration(effect, 5) * ROUND_MS;
  foes.nowMs = until - 10;
  foes.spells._harm(seat, f, shock);
  assert.equal(foes.spells.reflect(seat, { i: f.i, sp: 8 }, until - 10), true, 'within its duration');
  foes.nowMs = until + 10;
  foes.spells._harm(seat, f, shock);
  assert.equal(foes.spells.reflect(seat, { i: f.i, sp: 8 }, until + 10), false, 'and not after');
  const held = Object.assign(mintCondition({ group: 'Jewellery', templateIndex: 135, name: 'Ring', flags: 0 }), {
    enchantments: [{ type: ENCHANTMENT_TYPES.CastWhenHeld, param: mirror.index }],
  });
  const holder = caster([0, 0, 0], [], 'seat-ring');
  Object.assign(holder.sheet, { servedPlayer: true, _online: true });
  foes.spells._harm(holder, f, shock);
  assert.equal(foes.spells.reflect(holder, { i: f.i, sp: 8 }, until + 20), false, 'no ring, no reflection');
  wear(holder.sheet, held);
  foes.spells._harm(holder, f, shock);
  assert.equal(foes.spells.reflect(holder, { i: f.i, sp: 8 }, until + 30), true, 'a ring that casts it while held');
});

test('book: a copy of a signature spell is the caster\'s own path\'s, never another path\'s alike, and no frame carries one', { skip }, async () => {
  const { book } = await room([]);
  const parts = (sp) => ({ m: { rangeType: sp.rangeType, element: sp.element, effects: sp.effects.filter((e) => e.type >= 0) } });
  const aegis = signatureSpell('battlemage');
  const chain = signatureSpell('elementalist');
  const sheet = (arcanePath) => Object.assign(stockSheet(), { arcanePath });
  const held = (sp, path) => heldBook([JSON.parse(JSON.stringify(sp))], book, sheet(path)).book[0];
  assert.equal(spellKey(aegis), spellKey(chain), 'the two do the same');
  assert.equal(held(aegis, 'elementalist')?.path, 'elementalist');
  assert.equal(held(chain, 'battlemage')?.path, 'battlemage');
  const plain = held(aegis, 'necromancer');
  assert.ok(plain && !plain.path, 'another path\'s caster casts the plain bundle');
  assert.equal(held(signatureSpell('shadowcaster'), 'necromancer')?.path, 'necromancer', 'Shadow Bolt\'s shape is Siphon Life for a Necromancer');
  assert.equal(carriedSpell(parts(aegis), spellKey(aegis), book), null, 'a seat casts a signature spell from its book alone');
});

test('puppet: a foe\'s spell the player reflects lands nothing on the puppet of a foe the server runs', { skip }, async () => {
  const rig = clientRig({ live: () => true });
  try {
    rig.magic.update(0.016, [0, 0, -6]);
    rig.player.activeEffects.push({ kind: 'spellReflection', chance: 100, ended: false });
    const rot = { ...ROT, rangeType: 2, effects: [fx(1, 0, { durationBase: 5 })] };
    const by = (served) => ({ entity: rig.puppet.entity, sinks: {}, foe: rig.puppet, ...(served ? { served: true } : {}) });
    assert.ok(rig.magic.applySpellToPlayer(rot, 3, by(true))?.reflected, 'reflected');
    assert.deepEqual(rig.puppet.entity.activeEffects, [], 'nothing lingers on the puppet');
    assert.equal(rig.puppet.entity.health, 40);
    rig.magic.applySpellToPlayer(rot, 3, by(false));
    assert.ok(rig.puppet.entity.activeEffects.length > 0, 'a foe the client runs takes it');
  } finally {
    rig.host.stop();
  }
});
