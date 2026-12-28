// A blow a game server rolled and landed gives its player what the player's powers give for one landed blow
// (systems/servedStrikeGifts.js), at the server's verdict (scenes/gsBlowHost.js). The page rolled no blow on such a
// foe, so the formula's strike listeners never ran: a leech line, the Arcane Conduit, the Realm Defender and a path's
// leech and rider gave nothing in a dungeon the server runs.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { giveServedStrikeGifts } from '../../src/systems/servedStrikeGifts.js';
import { servedSwings, sendServedSwing, sendServedShot, landServedBlow, _resetServedSwings } from '../../src/scenes/gsBlowHost.js';
import { GS_FOE_OWNER } from '../../src/net/gsWire.js';
import { audio } from '../../src/systems/audio.js';
import { setPlayerAttackHook } from '../../src/combat/formulas.js';
import { setPlayerDoor } from '../../src/systems/playerDoor.js';
import { mintHourlock } from '../../src/systems/gilded.js';
import { reportPlayerKill } from '../../src/systems/playerKills.js';
import { _resetPlayerHealForTests } from '../../src/systems/playerHeal.js';
import { setPref } from '../../src/systems/uiPrefs.js';
import { LOOT_RARITY_KEY, legendaryById, applyRarity } from '../../src/systems/loot/lootRarity.js';
import { flowStacks, _resetLootPowersForTests } from '../../src/systems/loot/lootPowers.js';
import { coilStacks, setBlow, setCast, _resetSetPowersForTests, _setSetPowersClockForTests, setSetPowersVoice } from '../../src/systems/sigil/sigilSetPowers.js';
import { _resetSigilSetsForTests } from '../../src/systems/sigil/sigilSets.js';
import { setSigilOnline, setSigilRenown, _resetSigilForTests } from '../../src/systems/sigil/sigil.js';
import * as POW from '../../src/systems/martialPowers.js';
import { chooseMartialPath, MARTIAL_BY_ID, MARTIAL_NUMBERS } from '../../src/systems/martialPaths.js';
import { createCharacter } from '../../src/systems/chargen.js';
import { buildCustomCareer } from '../../src/systems/customClass.js';
import { masterSkill } from '../../src/systems/masterSkills.js';
import { SKILLS } from '../../src/systems/skills.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { makeEnemyEntity } from '../../src/characters/enemy/enemyEntity.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { equipItem } from '../../src/systems/equip.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { OFF_HAND_BLOW } from '../../src/combat/twoHands/handsLaw.js';

const STATS = { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 };
/** A player of the plain sheet the loot tests use, at 100 health of 1000 and 10 magicka of 100. */
const player = () => ({ isPlayer: true, items: [], stats: { ...STATS }, skills: new Array(35).fill(30), level: 5, career: {}, activeEffects: [], health: 100, maxHealth: 1000, magicka: 10, maxMagicka: 100 });
const wear = (entity, item) => {
  entity.items.push(item);
  equipItem(entity, item);
  return item;
};
/** The Direnni Staff, whose Arcane Conduit gives 3 magicka a blow, with a leech line of `leech` per cent. */
function conduitStaff(leech = 10) {
  const record = legendaryById('direnni-staff');
  const staff = applyRarity(createWeapon(record.templates[0], 0, () => 0.5), 'legendary', () => 0.5, [record]);
  staff.isIdentified = true;
  staff.affixes = [...(staff.affixes ?? []), { id: 'leech', value: leech }];
  return staff;
}
/** A Rare sword with a leech line of `leech` per cent. */
const leechSword = (leech = 10) => Object.assign(createWeapon(120, 0, () => 0.5), { rarity: 'rare', affixes: [{ id: 'leech', value: leech }] });
/** A layout foe of the room, at `x`. */
const foeAt = (x) => ({ mobileType: 0, entity: { health: 200, maxHealth: 200 }, ai: { feet: [x, 0, 0], height: 1.8 } });
/** A swing's weapon whose blow reaches `reach`, struck with `blade`. */
const weaponOver = (reach, blade) => ({
  strikingWeapon: blade,
  machine: { state: 2 },
  onAttackResult: () => {},
  resolveHit: (live, _player, _canSee, _rolls, _back, _say, _poison, { served } = {}) =>
    reach.filter((f) => live.includes(f)).map((foe) => (served?.(foe) ? { foe, damage: 0, served: true } : { foe, damage: 5 })),
});
/** Every hook at its rest, the verdict's sounds kept quiet, `me` the player the page plays and `foes` the room's. */
function fresh(t, me, foes = []) {
  _resetPlayerHealForTests(); _resetLootPowersForTests(); _resetServedSwings();
  _resetSigilForTests(); _resetSigilSetsForTests(); _resetSetPowersForTests(); POW._resetMartialPowersForTests();
  setPref(LOOT_RARITY_KEY, true);
  setSetPowersVoice({ say: () => {}, sound: () => {} });
  _setSetPowersClockForTests(() => 0);
  const was = { play3d: audio.play3d, playOneShot: audio.playOneShot };
  audio.play3d = () => {};
  audio.playOneShot = () => {};
  setPlayerAttackHook(() => {});
  const door = { hurts: [] };
  setPlayerDoor({ foes: () => foes, feet: () => [0, 0, 0], hurtFoe: (f, n) => door.hurts.push([f.name, n]), castOnPlayer: () => {}, player: () => me });
  t.after(() => {
    Object.assign(audio, was);
    setPlayerAttackHook(null);
    setPlayerDoor(null);
    _resetServedSwings();
  });
  return door;
}
/** A swing at `foes[0]` the server rolls, sent up, and its verdict for `d`. */
function servedSwing(weapon, foes, q, verdict) {
  [...servedSwings(weapon, [foes, null, null, Math.random, null, null, null], GS_FOE_OWNER, (f) => foes.includes(f), foes, [0, 0, 1], { showBloodSplash: () => {} }, () => {}, 10, q * 100)];
  sendServedSwing({ t: 'hit', i: 0, kind: 'melee' }, () => true);
  return landServedBlow({ i: 0, no: false, pz: false, q, ...verdict }, [], q * 100 + 40);
}

test("served strike gifts: a swing the server landed heals by its blade's leech and gives the Conduit's magicka at the verdict; a miss and a refused blow give nothing (mutants: the swing's gifts not given)", (t) => {
  const me = player();
  fresh(t, me);
  const staff = wear(me, conduitStaff(10));
  const foes = [foeAt(1)];
  const weapon = weaponOver(foes, staff);
  assert.equal(servedSwing(weapon, foes, 1, { d: 30 }), true);
  assert.deepEqual([me.health, me.magicka], [103, 13], 'a tenth of 30 as health, and 3 magicka');
  assert.equal(servedSwing(weapon, foes, 2, { d: 0 }), true);
  assert.deepEqual([me.health, me.magicka], [103, 13], 'a miss gives nothing');
  assert.equal(servedSwing(weapon, foes, 3, { d: 0, no: true }), true);
  assert.deepEqual([me.health, me.magicka], [103, 13], 'nor a blow the server refused');
});

test("served strike gifts: a shaft the server landed heals by its bow's leech at the verdict, and its miss gives nothing (mutants: the shaft's gifts not given)", (t) => {
  const me = player();
  fresh(t, me);
  const bow = wear(me, Object.assign(createWeapon(141, 0, () => 0.5), { rarity: 'rare', affixes: [{ id: 'leech', value: 10 }] }));
  const foes = [foeAt(1)];
  assert.equal(sendServedShot({ weapon: bow }, { t: 'shot', n: 5 }, () => true, 0), true);
  assert.equal(landServedBlow({ i: 0, d: 40, no: false, pz: false, q: null, sh: 5 }, foes, 30), true);
  assert.equal(me.health, 104, 'a tenth of 40');
  assert.equal(landServedBlow({ i: 0, d: 0, no: false, pz: false, q: null, sh: 5 }, foes, 40), true);
  assert.equal(me.health, 104, 'a miss gives nothing');
});

test('served strike gifts: an off-hand blow gives its leech always and its per-blow charge only as often as it counts whole; a peer, a player struck and no damage get nothing (mutants: an off-hand blow always whole)', (t) => {
  const me = player();
  fresh(t, me);
  const staff = wear(me, conduitStaff(10));
  const foe = foeAt(1);
  giveServedStrikeGifts(me, foe, 20, { weapon: staff, offHand: true, rolls: () => OFF_HAND_BLOW.blowWeight + 0.01 });
  assert.deepEqual([me.health, me.magicka], [102, 10], 'the leech, and no Conduit from a blow that counts no whole charge');
  giveServedStrikeGifts(me, foe, 20, { weapon: staff, offHand: true, rolls: () => 0 });
  assert.deepEqual([me.health, me.magicka], [104, 13], 'a blow that counts whole charges it');
  giveServedStrikeGifts(me, foe, 20, { weapon: staff });
  assert.deepEqual([me.health, me.magicka], [106, 16], 'a main hand counts whole');
  const peer = { ...me, peer: true };
  giveServedStrikeGifts(peer, foe, 20, { weapon: staff });
  assert.deepEqual([peer.health, peer.magicka], [106, 16], "another player's copy here is given nothing");
  giveServedStrikeGifts(me, { entity: { isPlayer: true, health: 50 } }, 20, { weapon: staff });
  giveServedStrikeGifts(me, foe, 0, { weapon: staff });
  giveServedStrikeGifts(null, foe, 20, { weapon: staff });
  assert.deepEqual([me.health, me.magicka], [106, 16], 'nor a blow at a player, nor one that did no damage');
});

test("served strike gifts: the Realm Defender gives Azura's magicka and Meridia's health for a served blow, as for the page's own", (t) => {
  const me = player();
  [me.maxHealth, me.health] = [100, 50];
  fresh(t, me);
  setSigilOnline(true);
  setSigilRenown(1);
  for (const templateIndex of [107, 106, 105, 102, 103, 104]) {
    const piece = mintCondition({ group: 'Armor', templateIndex, material: ARMOR_MATERIAL.Steel, flags: 0 });
    Object.assign(piece, { rarity: 'rare', sigil: { set: 'defender', party: 1, xp: 0 } });
    wear(me, piece);
  }
  giveServedStrikeGifts(me, foeAt(1), 30, { weapon: leechSword(0) });
  assert.deepEqual([me.health, me.magicka], [55, 13], "Meridia's five per cent of 100, Azura's three");
});

// ── a path's gifts ────────────────────────────────────────────────

const { LongBlade: LB, ShortBlade: SB, Axe: AX, BluntWeapon: BL, Archery: AR, HandToHand: HH } = SKILLS;
const career = buildCustomCareer({ name: 'Fighter', hp: 12, stats: { ...STATS, strength: 70, agility: 60, endurance: 60 },
  skills: [LB, SB, AX, BL, AR, HH, SKILLS.Dodging, SKILLS.CriticalStrike, SKILLS.Running, SKILLS.Jumping, SKILLS.Climbing, SKILLS.Swimming] });
/** A chargen'd fighter online at level 20 on martial path `id`, its two skills mastered. */
function pathFighter(id) {
  const p = structuredClone(playerEntity);
  createCharacter(p, career, -1, { rolls: () => 0.5 });
  p._online = true; p.level = 20; p.activeEffects = [];
  p.health = p.maxHealth = 200; p.fatigue = 0;
  for (const s of MARTIAL_BY_ID[id].skills) {
    p.skills[s] = 100;
    assert.equal(masterSkill(p, s).ok, true, `master ${s}`);
    p.skills[s] = 150;
  }
  assert.equal(chooseMartialPath(p, id).ok, true);
  return p;
}
const FOE_CAREER = { hitPointsPerLevel: 8, strength: 50, intelligence: 50, willpower: 0, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 };
const ORC = 7;
/** A real orc as the hosts mint it, its record named `name`. */
const orc = (name, over = {}) => ({ name, entity: Object.assign(makeEnemyEntity(ORC, ENEMY_BASICS[ORC], FOE_CAREER, 21, () => 0.5), { activeEffects: [] }, over), ai: { feet: [0, 0, 1], isHostile: true }, dead: false });

test("served strike gifts: Savage Whirl's leech is of the health the foe had at the swing, never the overkill (mutants: the swing's health unread)", (t) => {
  const me = pathFighter('berserker');
  fresh(t, me);
  POW._setMartialPowersClockForTests(() => 100);
  t.after(() => POW._setMartialPowersClockForTests(null));
  me.health = 100;
  POW.martialUsed({ id: 'savageWhirl', entity: me });
  const foe = orc('o', { health: 0 });
  giveServedStrikeGifts(me, foe, 50, { weapon: leechSword(0), healthBefore: 30 });
  assert.equal(me.health, 103, 'ten per cent of the 30 the foe had, though the verdict left it at none');
  assert.equal(MARTIAL_NUMBERS.savageWhirl.leech, 10);
  // one strike's leeches share its limit, a twentieth of the 200 health (lifeSteal.js)
  me.health = 100;
  giveServedStrikeGifts(me, foe, 500, { weapon: leechSword(10), healthBefore: 500 });
  assert.equal(me.health, 110, 'the blade’s leech and the whirl’s together');
});

test("served strike gifts: Judgement's heal answers a served technique blow; Thousand Cuts' second cut and Flowing Steel's stack do not, as the server rolls the blow (mutants: the gifts-only guard)", (t) => {
  let me = pathFighter('vanguard');
  let door = fresh(t, me);
  POW._setMartialPowersClockForTests(() => 100);
  t.after(() => POW._setMartialPowersClockForTests(null));
  me.health = 100;
  const use = {};
  for (const name of ['a', 'b', 'c', 'd']) giveServedStrikeGifts(me, orc(name), 10, { weapon: leechSword(0), technique: { id: 'judgement', use } });
  const heal = (me.maxHealth * MARTIAL_NUMBERS.judgement.heal) / 100;
  assert.equal(me.health, 100 + MARTIAL_NUMBERS.judgement.foes * heal, 'a heal for each foe, three foes at most');
  me = pathFighter('windrunner');
  fresh(t, me);
  giveServedStrikeGifts(me, orc('a'), 10, { technique: { id: 'windKick', use: {} } });
  assert.ok(me.fatigue > 0, `Wind Kick's Windstrike gives fatigue: ${me.fatigue}`);
  me = pathFighter('blademaster');
  const foe = orc('o');
  door = fresh(t, me, [foe]);
  giveServedStrikeGifts(me, foe, 8, { weapon: leechSword(0), technique: { id: 'thousandCuts', use: {} } });
  assert.deepEqual(door.hurts, [], 'no second cut: the server rolled the blow');
  assert.equal(POW.martialBlowPct(me, orc('p').entity), 0, 'and no stack of Flowing Steel');
});

test("served strike gifts: a served blow keeps no mark the page's own rolls read, so Opening Strike still waits on the foe (mutants: the foe marked struck)", (t) => {
  const me = pathFighter('assassin');
  fresh(t, me);
  const foe = orc('o');
  assert.equal(POW.martialBlowPct(me, foe.entity), MARTIAL_NUMBERS.openingStrike.pct);
  giveServedStrikeGifts(me, foe, 10, { weapon: leechSword(0) });
  assert.equal(POW.martialBlowPct(me, foe.entity), MARTIAL_NUMBERS.openingStrike.pct, 'the server rolled the blow, and its first-blow bonus');
});

test("served strike gifts: the page keeps the stacks a served blow built, as the server keeps the seat's: Flow for its chip, the Undertow's for its heal, a tolling shot for the round its kill gives back", (t) => {
  const me = player();
  const foe = foeAt(1);
  fresh(t, me, [foe]);
  wear(me, Object.assign(applyRarity(createWeapon(legendaryById('anseis-edge').templates[0], 3, () => 0.5), 'legendary', () => 0.5, [legendaryById('anseis-edge')]), { isIdentified: true }));
  giveServedStrikeGifts(me, foe, 20, { weapon: me.items[0] });
  giveServedStrikeGifts(me, foe, 20, { weapon: me.items[0] });
  assert.equal(flowStacks(), 2, 'a stack a blow the server landed');
  giveServedStrikeGifts(me, foe, 0, { weapon: me.items[0] });
  assert.equal(flowStacks(), 2, 'none for a miss');

  const archer = player();
  const other = foeAt(2);
  fresh(t, archer, [foe, other]);
  const bow = wear(archer, mintHourlock());
  const arrows = () => archer.items.filter((item) => item !== bow).reduce((n, item) => n + (item.stackCount ?? 1), 0);
  giveServedStrikeGifts(archer, foe, 40, { weapon: bow });
  reportPlayerKill(other.entity);
  assert.equal(arrows(), 0, 'a foe it did not strike gives none');
  reportPlayerKill(foe.entity);
  assert.equal(arrows(), 1, 'the felling shot is back in the pack');
});

test("served strike gifts: a blow the server landed spends Riposte and the Discipline's element on the page too, and coils its foe", (t) => {
  const me = player();
  const foe = foeAt(1);
  fresh(t, me, [foe]);
  const pieces = (set, templates) => templates.map((templateIndex) => Object.assign(mintCondition({ group: 'Armor', templateIndex, material: ARMOR_MATERIAL.Ebony, flags: 0 }), { sigil: { set, party: 1, xp: 0 }, isIdentified: true }));
  setSigilOnline(true);
  setSigilRenown(1);
  for (const piece of pieces('panoply', [107, 106, 105, 102])) wear(me, piece);
  const sword = wear(me, createWeapon(120, 0, () => 0.5));
  const share = () => setBlow(sword, 1000, me, foe.entity, { estimate: true }) - 1000;
  setCast(me, { element: 0 }, 10);
  assert.ok(share() > 0, 'armed by a cast');
  giveServedStrikeGifts(me, foe, 20, { weapon: sword });
  assert.equal(share(), 0, 'the server\'s blow took it');

  const coiler = player();
  fresh(t, coiler, [foe]);
  setSigilOnline(true);
  setSigilRenown(1);
  for (const piece of pieces('coilscale', [107, 106, 105, 102])) wear(coiler, piece);
  giveServedStrikeGifts(coiler, foe, 20, { weapon: wear(coiler, createWeapon(120, 0, () => 0.5)) });
  assert.equal(coilStacks(), 1, 'Constrict\'s coil, for its chip');
});
