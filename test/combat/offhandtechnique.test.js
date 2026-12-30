// @ts-check
// A technique on a pair's off hand (combat/techniques.js techniqueInHand): the technique key answers the lead weapon's
// line, else the off weapon's, else a martial path's signature. The off hand's blow is struck by that hand, on its
// terms, on the page and on the game server.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import * as T from '../../src/combat/techniques.js';
import { PlayerWeapon } from '../../src/combat/playerWeapon.js';
import { OFF_HAND_BLOW, offHandToHit } from '../../src/combat/twoHands/handsLaw.js';
import { TECHNIQUES } from '../../src/combat/technique/techniqueRoster.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { createPistolet } from '../../src/systems/pistolet.js';
import { ammoTemplateFor } from '../../src/characters/thunderlockIds.js';
import { ammoCountFor } from '../../src/systems/inventory.js';
import { MARTIAL_BY_ID } from '../../src/systems/martialPaths.js';
import { EQUIP_SLOTS } from '../../src/systems/equip.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { SKILLS } from '../../src/systems/skills.js';
import { setPref, _resetForTests } from '../../src/systems/uiPrefs.js';
import { setSigilDueling } from '../../src/systems/sigil/sigil.js';
import { setPlayerDoor } from '../../src/systems/playerDoor.js';
import { gsSwingTerms } from '../../src/net/gsSwingTerms.js';
import { seatSwing } from '../../game-server/src/seatSwing.js';

const FRAME = 1 / 60;
const STATS = { strength: 60, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 };

/** `item` with the line of `technique`, or as it is with none. @param {any} item @param {string|null} [technique] */
const lined = (item, technique = null) => (technique ? { ...item, rarity: 'rare', isIdentified: true, affixes: [{ id: 'technique', param: technique, value: 20 }] } : item);
/** @param {number} template @param {string|null} [technique] */
const blade = (template, technique = null) => lined(createWeapon(template, 2, () => 0.5), technique);

/** A player who holds `right` and `left`, on the martial path `path` with both its skills mastered. */
function playerWith(/** @type {any} */ right, /** @type {any} */ left, /** @type {{ path?: string|null, items?: any[] }} */ { path = null, items = [] } = {}) {
  const masteries = path ? [...MARTIAL_BY_ID[path].skills] : [];
  const skills = new Array(35).fill(50);
  for (const skill of masteries) skills[skill] = 100;
  return /** @type {any} */ ({
    isPlayer: true, _online: true, level: 20, items: [right, left, ...items].filter(Boolean), stats: { ...STATS }, skills, skillUses: new Array(35).fill(0),
    masteredSkills: masteries, martialPath: path, fatigue: 6400, health: 100, maxHealth: 100, career: {}, activeEffects: [],
    equip: { slots: { [EQUIP_SLOTS.RightHand]: right, [EQUIP_SLOTS.LeftHand]: left } },
  });
}

/** The ground at y = 0, as a host's collider answers it. */
const FLAT_GROUND = {
  raycast: (/** @type {number[]} */ from, /** @type {number[]} */ look, /** @type {number} */ most) => {
    const along = look[1] < 0 ? -from[1] / look[1] : Infinity;
    return along <= most ? along : Infinity;
  },
  surfaceHit: (/** @type {number[]} */ from, /** @type {number[]} */ look, /** @type {number} */ most) => (look[1] < 0 && from[1] >= 0 && from[1] <= most ? { dist: from[1], normal: [0, 1, 0] } : null),
  heightAt: () => 0,
};

/** The rig's part of a frame (combat/weapon/weaponRig.js) over a real PlayerWeapon: both hands drawn, the right the lead. */
function rigOf(/** @type {any} */ entity) {
  _resetForTests();
  setPref('lootRarity', true);
  T._resetTechniquesForTests();
  setSigilDueling(false);
  setPlayerDoor(null);
  const slots = entity.equip.slots;
  const pw = /** @type {any} */ (new PlayerWeapon({ liveSpeed: 50 }));
  pw.updateHands(slots[EQUIP_SLOTS.RightHand], slots[EQUIP_SLOTS.LeftHand]);
  pw.applyWeapon();
  pw.sheathed = false;
  pw.animCtx = (/** @type {any} */ hand = null) => pw.swingCtx(entity, hand);
  const motor = { grounded: true, techniqueLaunch() { this.grounded = false; return true; } };
  const said = /** @type {string[]} */ ([]), shafts = /** @type {any[]} */ ([]);
  const rig = {
    pw, motor, said, shafts,
    /** One frame with the keys held as told. */
    step(held = false, held2 = false) {
      const ctx = {
        rig, entity, pw, held, held2, ready: true, cancel: false, collider: FLAT_GROUND,
        cam: { pos: [0, 1.7, 0], yaw: 0, pitch: 0, feet: [0, 0, 0] },
        startSwing: (/** @type {string} */ strike, /** @type {any} */ side) => pw.techniqueStrike(strike, side),
        door: { motor: () => motor, drainFatigue: () => {}, fireArrow: (/** @type {any} */ _from, /** @type {any} */ _look, /** @type {any} */ shaft) => shafts.push(shaft) },
        say: (/** @type {string} */ line) => said.push(line), noteShot: () => {},
      };
      T.stepTechnique(FRAME, ctx);
      T.claimShot(pw.update(FRAME), ctx);
    },
    /** A tap of the key: 1 the Weapon technique's, 2 the Martial technique's. */
    tap(key = 1) {
      rig.step(key === 1, key === 2);
      rig.step();
    },
    /** Frames until a blow is in flight, two seconds at most. */
    untilStruck() {
      for (let i = 0; i < 120 && !pw.strikeInFlight; i++) rig.step();
      return pw.strikeInFlight;
    },
  };
  return rig;
}
/** The id of the technique a key answers. */
const answers = (/** @type {any} */ entity, /** @type {any} */ pw, key = 1) => T.handOfKey(key, entity, pw)?.id ?? null;

test('the technique key answers the lead weapon\'s line, then the off weapon\'s, then the path\'s signature; the Martial key always the path\'s', () => {
  const cases = /** @type {const} */ ([
    // lead line, off line, path, the key's answer, its hand
    ['whirlwind', 'lunge', 'blademaster', 'whirlwind', null],
    ['whirlwind', null, 'blademaster', 'whirlwind', null],
    [null, 'lunge', 'blademaster', 'lunge', 'L'],
    [null, 'lunge', null, 'lunge', 'L'],
    [null, null, 'blademaster', 'thousandCuts', null],
    [null, null, null, undefined, undefined],
  ]);
  for (const [leadLine, offLine, path, id, side] of cases) {
    const entity = playerWith(blade(WEAPONS.Longsword, leadLine), blade(WEAPONS.Dagger, offLine), { path });
    const { pw } = rigOf(entity);
    const hand = T.techniqueInHand(entity, pw);
    assert.deepEqual([hand?.id, hand?.side], [id, side], `${leadLine} / ${offLine} / ${path}`);
    assert.equal(answers(entity, pw, 2), path ? 'thousandCuts' : null, 'the Martial key');
  }
  const both = playerWith(blade(WEAPONS.Longsword), blade(WEAPONS.Dagger, 'lunge'), { path: 'blademaster' });
  assert.deepEqual(T.techniqueHudChips(both, rigOf(both).pw).map((chip) => chip.name), ['Lunge', 'Thousand Cuts'], 'the HUD shows each key\'s');
});

test('H swaps whose line comes first, and a weapon alone in the hands has no off hand to ask', () => {
  const sword = blade(WEAPONS.Longsword, 'whirlwind'), dagger = blade(WEAPONS.Dagger, 'lunge');
  const entity = playerWith(sword, dagger);
  const { pw } = rigOf(entity);
  assert.equal(answers(entity, pw), 'whirlwind');
  pw.usingRightHand = false;
  pw.applyWeapon();
  assert.deepEqual([answers(entity, pw), T.techniqueInHand(entity, pw)?.side], ['lunge', null], 'the left leads: its own line, at its own strength');
  // the same piece is read again as the hand that holds it changes
  const one = playerWith(blade(WEAPONS.Longsword), dagger);
  const { pw: swapped } = rigOf(one);
  assert.equal(T.techniqueInHand(one, swapped)?.side, 'L');
  swapped.usingRightHand = false;
  swapped.applyWeapon();
  assert.equal(T.techniqueInHand(one, swapped)?.side, null);
  const alone = playerWith(blade(WEAPONS.Longsword), null, { path: 'blademaster' });
  assert.equal(answers(alone, rigOf(alone).pw), 'thousandCuts');
});

test('with the loot ladder off an off hand\'s line sleeps: the path\'s signature answers, and with no path the key says why', () => {
  const entity = playerWith(blade(WEAPONS.Longsword), blade(WEAPONS.Dagger, 'lunge'), { path: 'blademaster' });
  const { pw } = rigOf(entity);
  setPref('lootRarity', false);
  assert.equal(answers(entity, pw), 'thousandCuts');
  const pathless = playerWith(blade(WEAPONS.Longsword), blade(WEAPONS.Dagger, 'lunge'));
  const rig = rigOf(pathless);
  setPref('lootRarity', false);
  rig.tap();
  assert.deepEqual(rig.said, [T.LADDER_OFF_TEXT]);
});

test('an off hand\'s technique is struck by that hand on the off hand\'s terms, and the page names the hand to the server', () => {
  const entity = playerWith(blade(WEAPONS.Longsword), blade(WEAPONS.Broadsword, 'whirlwind'), { path: 'blademaster' });
  const { pw, tap } = rigOf(entity);
  tap();
  assert.deepEqual(pw.strikeInFlight, { hand: 'L', flurry: false, off: true });
  assert.equal(pw.weapon, entity.equip.slots[EQUIP_SLOTS.LeftHand], 'the weapon that carries it');
  assert.equal(pw.techniqueBlow.id, 'whirlwind');
  assert.equal(pw.blowWeight, OFF_HAND_BLOW.blowWeight);
  const terms = gsSwingTerms(pw);
  assert.deepEqual([terms.tc, terms.oh], ['whirlwind', 1]);
});

test('a dash strikes with the hand its technique is on: an off hand\'s Lunge, a Thousand Cuts beside it, and a Lunge whose hand H made the lead, or the off hand, in the air', () => {
  const pair = () => playerWith(blade(WEAPONS.Longsword), blade(WEAPONS.Dagger, 'lunge'), { path: 'blademaster' });
  const lunge = rigOf(pair());
  lunge.tap();
  assert.equal(T.techniqueState().act, 'flight');
  assert.deepEqual(lunge.untilStruck(), { hand: 'L', flurry: false, off: true });
  assert.equal(lunge.pw.techniqueBlow.id, 'lunge');

  const cuts = rigOf(pair());
  cuts.tap(2);
  assert.equal(T.techniqueState().act, 'flight');
  assert.deepEqual(cuts.untilStruck(), { hand: 'R', flurry: false, off: false }, 'the path\'s is the lead\'s, and still lands');
  assert.equal(cuts.pw.techniqueBlow.id, 'thousandCuts');

  const swapped = rigOf(pair());
  swapped.tap();
  swapped.pw.usingRightHand = false;
  swapped.pw.applyWeapon();
  assert.deepEqual(swapped.untilStruck(), { hand: 'L', flurry: false, off: false }, 'the same weapon, now the lead');

  const demoted = rigOf(playerWith(blade(WEAPONS.Dagger, 'lunge'), blade(WEAPONS.Longsword)));
  demoted.tap();
  demoted.pw.usingRightHand = false;
  demoted.pw.applyWeapon();
  assert.deepEqual(demoted.untilStruck(), { hand: 'R', flurry: false, off: true }, 'the same weapon, now the off hand\'s');
});

test('the time to a dash\'s hit is asked of the hand that will strike', () => {
  const entity = playerWith(blade(WEAPONS.Longsword), blade(WEAPONS.Dagger, 'lunge'));
  const rig = rigOf(entity);
  const asked = /** @type {any[]} */ ([]);
  const swingCtx = rig.pw.animCtx;
  rig.pw.animCtx = (/** @type {any} */ hand) => { asked.push(hand); return swingCtx(hand); };
  rig.tap();
  rig.untilStruck();
  assert.ok(asked.includes('L'));
  assert.equal(rig.pw.swingCtx(entity, 'L').usingRightHand, false);
  assert.notEqual(rig.pw.swingCtx(entity, 'L').weaponType, rig.pw.swingCtx(entity, 'R').weaponType, 'each hand\'s own weapon');
});

test('an off hand\'s Pistolet looses its Piercing Shot: its own Pellets counted and spent, its own gun fired', () => {
  const gun = lined(createPistolet(), 'pierce');
  const pellets = { group: 'Weapons', templateIndex: ammoTemplateFor(gun), stackCount: 2 };
  const entity = playerWith(blade(WEAPONS.Longsword), gun, { path: 'blademaster', items: [pellets] });
  const rig = rigOf(entity);
  assert.equal(ammoCountFor(entity.items, gun), 2);
  rig.tap();
  assert.equal(rig.pw.pistols.L.state, 'Firing');
  for (let i = 0; i < 60 && !rig.shafts.length; i++) rig.step();
  assert.deepEqual([rig.shafts.length, rig.shafts[0]?.weapon === gun, rig.shafts[0]?.technique.id], [1, true, 'pierce']);
  assert.equal(ammoCountFor(entity.items, gun), 1);
  assert.equal(entity.skillUses[SKILLS.Archery], 0, 'a share of a use, kept for the next: a lead hand\'s shot trains a whole one');

  const empty = playerWith(blade(WEAPONS.Longsword), lined(createPistolet(), 'pierce'));
  const dry = rigOf(empty);
  dry.tap();
  assert.deepEqual([dry.said, dry.pw.strikeInFlight], [[T.NO_AMMO_TEXT], null]);
});

test('the game server rolls an off hand\'s technique with that hand\'s share, to-hit and piece, and a hand the record lacks as the lead\'s', () => {
  const off = blade(WEAPONS.Broadsword, 'whirlwind');
  const entity = playerWith(blade(WEAPONS.Longsword), off);
  const roomOf = () => {
    const clocks = { ready: new Map() };
    return { key: 'world:12,27', log: () => {}, sees: () => true, shots: { _seat: () => clocks }, vitals: { spent: () => {} } };
  };
  const foe = { i: 1, entity: { health: 100, maxHealth: 100 }, ai: { feet: [0, 0, 1.6], yaw: Math.PI, height: 1.8, detected: true }, trailN: 0, trail: new Float32Array(30) };
  const swing = (/** @type {any} */ sheet, /** @type {any} */ hit) => seatSwing(roomOf(), { name: 'Sylvane', sheet, shadow: { anchored: true, motor: { pos: [0, 0, 0] } } }, foe, hit, off, 1000);
  const lead = swing(entity, { tc: 'whirlwind', tu: 1 });
  const offHand = swing(entity, { tc: 'whirlwind', tu: 1, oh: 1 });
  assert.deepEqual([lead.technique, offHand.technique], ['whirlwind', 'whirlwind']);
  assert.deepEqual([lead.opts.blowShare, offHand.opts.blowShare], [undefined, OFF_HAND_BLOW.blowShare]);
  assert.equal(offHand.opts.toHitMod - lead.opts.toHitMod, offHandToHit(STATS.agility));
  assert.equal(offHand.weigh(100), Math.round(100 * TECHNIQUES.whirlwind.base * 1.2), 'the technique\'s own multiplier with it');
  assert.equal(swing(playerWith(off, null), { tc: 'whirlwind', tu: 1, oh: 1 }).opts.blowShare, undefined);
});
