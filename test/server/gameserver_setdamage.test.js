// What a character's sets, weapon sigils and items add to a blow is the same number on the game server as on its own
// page. The server rolled each blow without them: a set's damage tier, a sigil, and every item power that remembers the
// blows before it. Each test rolls one character's blows on both sides, on the same rolls.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { SKILLS } from '../../src/systems/skills.js';
import { buildCustomCareer } from '../../src/systems/customClass.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { installPcaao } from '../../src/combat/pcaao.js';
import { installRoleplayRealismModules } from '../../src/systems/roleplayRealismItems/rriInstall.js';
import { playerArrowDamage } from '../../src/combat/arrowFlight.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';
import { isNight } from '../../src/world/worldClock.js';
import { ETHER_BOX } from '../../src/world/ethericSea.js';
import { PIXEL_UNITS, WORLD_CELL } from '../../src/net/wire.js';
import { STEP_UNITS_PER_M } from '../../src/net/realm/stepLaw.js';
import { skyClassicMinutes } from '../../src/net/skyLaw.js';
import { readGsHit } from '../../src/net/gsWire.js';
import { hurtPlayer } from '../../src/characters/playerEntity.js';
import { setPlayerDoor } from '../../src/systems/playerDoor.js';
import { gildedById, mintGilded, mintHourlock } from '../../src/systems/gilded.js';
import { giveServedStrikeGifts } from '../../src/systems/servedStrikeGifts.js';
import * as LP from '../../src/systems/loot/lootPowers.js';
import * as LR from '../../src/systems/loot/lootRarity.js';
import * as SP from '../../src/systems/sigil/sigilSetPowers.js';
import { WRATH_BELOW } from '../../src/systems/sigil/sigilSets.js';
import { SIGIL_SET_IDS, SIGIL_STAGES, sigilBlow, setSigilOnline, setSigilRenown, _resetSigilForTests } from '../../src/systems/sigil/sigil.js';
import { weaponOf } from '../../game-server/src/foes.js';
import { asSeat, forgetStruck, rollNotedAsSeat } from '../../game-server/src/seatRolls.js';
import { seatAtSea, seatKill } from '../../game-server/src/seatPowers.js';
import { wearRenown } from '../../game-server/src/seatLayer.js';
import { wearLayerAgain } from '../../game-server/src/vitalsCarry.js';
import { page, legendary, ring, character, served, blows } from './servedRecord.mjs';
import { skip, room, caster, castOf, seeded, ROT } from './spellRoom.mjs';

installPcaao();
installRoleplayRealismModules();

const { LongBlade, ShortBlade, Axe, BluntWeapon, Archery, HandToHand, CriticalStrike, Backstabbing } = SKILLS;
const STATS = { strength: 60, intelligence: 50, willpower: 50, agility: 60, endurance: 50, personality: 40, speed: 50, luck: 50 };
const fighter = buildCustomCareer({
  name: 'Fighter', hp: 12, stats: STATS,
  skills: [LongBlade, ShortBlade, Axe, BluntWeapon, Archery, HandToHand, CriticalStrike, Backstabbing, SKILLS.Dodging, SKILLS.Running, SKILLS.Jumping, SKILLS.Climbing],
});
/** The Renown both sides wake their sigils and sets at: every stage is open. */
const RENOWN = 50;
const ASCENDANT = SIGIL_STAGES.at(-1).xp;
const LONGSWORD = 120;
const LONG_BOW = 130;
const SKELETAL_WARRIOR = 15;
const GHOST = 18;
/** The body armour a set is worn on, in the order its pieces are put on. */
const ARMOUR = [107, 106, 105, 102, 103, 104];

let clock = 0;
/** Both sides' memories gone, one clock for both, and the page online at `RENOWN`. */
function fresh(t) {
  clock = 0;
  LP._resetLootPowersForTests();
  SP._resetSetPowersForTests();
  _resetSigilForTests();
  LP._setLootPowersClockForTests(() => clock);
  SP._setSetPowersClockForTests(() => clock);
  LP.setLootPowersVoice({ say: () => {} });
  SP.setSetPowersVoice({ say: () => {}, sound: () => {} });
  setSigilOnline(true);
  setSigilRenown(RENOWN);
  t.after(() => {
    LP._resetLootPowersForTests();
    SP._resetSetPowersForTests();
    _resetSigilForTests();
    setPlayerDoor(null);
  });
}
const piecesOf = (set, count) =>
  ARMOUR.slice(0, count).map((templateIndex) =>
    Object.assign(mintCondition({ group: 'Armor', templateIndex, material: ARMOR_MATERIAL.Ebony, flags: 0 }), { sigil: { set, party: 1, xp: ASCENDANT }, isIdentified: true }));
const sword = (sigil = null) => Object.assign(createWeapon(LONGSWORD, 3, () => 0.5), sigil ? { sigil } : {});
/** The fighter wearing `kit` on its page, and its record on the server at the same Renown, or at none (`asleep`). */
async function bothSides(kit, { asleep = false } = {}) {
  const client = character(fighter, [], {}, kit);
  const sheet = await served(client);
  wearRenown(sheet, asleep ? null : RENOWN);
  return { client, sheet };
}
/** On the page, foe `f`'s blow takes the player from `from` health to `to` through its damage door, and it heals after. */
const pageHurt = (f) => (who, from, to) => {
  who.health = from;
  SP.setStruck(f.entity, who, from - to);
  hurtPlayer(who, from - to);
  who.health = who.maxHealth;
};
const heldBy = (client) => client.items.find((item) => item.group === 'Weapons') ?? null;
const sum = (list) => list.reduce((total, n) => total + n, 0);

/** Each set's damage tier that needs `pieces`, and what stands before the blows: `kill`s, a `hurt`, a `cast`, the foe's
 *  share of health, its kind, or a foe that has not noticed its striker. */
const DAMAGE_TIERS = [
  { set: 'dagon', pieces: 4, name: 'Bloodfury' },
  { set: 'dagon', pieces: 6, name: 'Rampage', kills: 3 },
  { set: 'nocturnal', pieces: 4, name: 'Nightfall Strike', opts: { unaware: true } },
  { set: 'ruhn', pieces: 2, name: 'the Burning Gate' },
  { set: 'ruhn', pieces: 6, name: 'the Wrath of the Warden', hurt: [60, 20] },
  { set: 'oath', pieces: 4, name: 'Riposte', hurt: [100, 90] },
  { set: 'thieftaker', pieces: 4, name: 'Run Them Down', foeHealth: 0.3 },
  { set: 'orcsbane', pieces: 4, name: 'Blood for Blood', hurt: [100, 90] },
  { set: 'coilscale', pieces: 4, name: 'Constrict' },
  { set: 'panoply', pieces: 4, name: 'Battlemage\'s Discipline', cast: { element: 0 } },
  { set: 'wyrd', pieces: 4, name: 'Tallow-Ward', mobileType: GHOST },
  { set: 'starspun', pieces: 4, name: 'Bound in Silk' },
  { set: 'eltheric', pieces: 4, name: 'Undertow' },
  { set: 'defender', pieces: 4, name: 'the Realm Defender\'s magic' },
  { set: 'defender', pieces: 6, name: 'the Realm Defender\'s fire' },
];

test('set damage: every set\'s damage tier rides a blow the server rolls as it rides the page\'s, and none with no Renown', { skip }, async (t) => {
  const { used: [f, fallen] } = await room([[1.5, 0, 0], [1.5, 0, 2]]);
  const { mobileType } = f.entity;
  for (const tier of DAMAGE_TIERS) {
    fresh(t);
    f.entity.mobileType = tier.mobileType ?? mobileType;
    const { client, sheet } = await bothSides([...piecesOf(tier.set, tier.pieces), sword()]);
    const { sheet: asleep } = await bothSides([...piecesOf(tier.set, tier.pieces), sword()], { asleep: true });
    /** What stood before the blows, as `who`'s own side is told of it. */
    const before = (who, hurt) => {
      for (let n = 0; n < (tier.kills ?? 0); n++) SP.setKillKept(who, fallen.entity);
      if (tier.hurt) hurt(who, ...tier.hurt.map((pct) => (who.maxHealth * pct) / 100));
      if (tier.cast) SP.setCast(who, tier.cast, 10);
    };
    page(true, () => before(client, pageHurt(f)));
    for (const record of [sheet, asleep]) page(false, () => asSeat(record, () => before(record, SP.setHurtKept)));
    const shared = (who, weapon, online) => blows(f, who, weapon, online, { count: 12, foeHealth: tier.foeHealth, opts: tier.opts });
    const mine = shared(client, heldBy(client), true);
    assert.ok(mine.some((d) => d > 0), `${tier.name}: some blow lands`);
    assert.deepEqual(shared(sheet, weaponOf(sheet), false), mine, `${tier.name}: the server's blows are the page's`);
    assert.ok(sum(shared(asleep, weaponOf(asleep), false)) < sum(mine), `${tier.name}: and more than with the set asleep`);
  }
});

test('set damage: a set\'s two-piece stats are on the server\'s sheet as they are on the page\'s, and off it with no Renown', { skip }, async (t) => {
  let raised = 0;
  for (const set of SIGIL_SET_IDS) {
    fresh(t);
    const { client, sheet } = await bothSides(piecesOf(set, 2));
    assert.deepEqual(sheet._mods, client._mods, `${set}: one fold on both sides`);
    assert.equal(sheet.maxHealth, client.maxHealth, `${set}: one maximum`);
    const awake = JSON.stringify(sheet._mods);
    page(false, () => wearRenown(sheet, null));
    if (JSON.stringify(sheet._mods) !== awake) raised++;
  }
  assert.ok(raised >= 10, `most sets give a stat at two pieces (${raised} of ${SIGIL_SET_IDS.length})`);
});

test('set damage: a weapon\'s sigil rides a blow the server rolls as it rides the page\'s, a plain sigil and a set\'s own', { skip }, async (t) => {
  const { used: [f] } = await room([[1.5, 0, 0]]);
  for (const sigil of [{ power: 12, party: 1, xp: ASCENDANT }, { set: 'starspun', power: 12, party: 1, xp: ASCENDANT }]) {
    fresh(t);
    const { client, sheet } = await bothSides([sword(sigil)]);
    const { sheet: asleep } = await bothSides([sword(sigil)], { asleep: true });
    assert.ok(page(false, () => sigilBlow(weaponOf(sheet), 1000, sheet, f.entity)) > 1000, 'the sigil adds to the server\'s blow');
    const mine = blows(f, client, heldBy(client), true);
    assert.deepEqual(blows(f, sheet, weaponOf(sheet), false), mine, 'the server\'s blows are the page\'s');
    assert.ok(sum(blows(f, asleep, weaponOf(asleep), false)) < sum(mine), 'and more than with the sigil asleep');
    // another player's duel or session on this process says nothing of a record's sigil
    setSigilRenown(null);
    assert.ok(page(false, () => sigilBlow(weaponOf(sheet), 1000, sheet, f.entity)) > 1000, 'it wakes at the record\'s own Renown');
  }
});

test('set damage: an item\'s power that remembers the blows before it builds on the server as on the page', { skip }, async (t) => {
  const { used: [f] } = await room([[1.5, 0, 0]]);
  const kits = {
    'Way of the Sword\'s Flow': () => [legendary('anseis-edge')],
    'First Blood': () => [legendary('duelists-vambrace'), sword()],
    'the Sunken Sovereign\'s Undertow': () => [mintGilded(gildedById('the-sunken-sovereign'))],
    'the Hourlock\'s third shot': () => [mintHourlock()],
  };
  for (const [name, kit] of Object.entries(kits)) {
    fresh(t);
    const { client, sheet } = await bothSides(kit());
    const arrow = heldBy(client).templateIndex === heldBy({ items: [mintHourlock()] }).templateIndex;
    const mine = blows(f, client, heldBy(client), true, { arrow, count: 16 });
    assert.deepEqual(blows(f, sheet, weaponOf(sheet), false, { arrow, count: 16 }), mine, `${name}: the server's blows are the page's`);
    const plain = Object.assign(Object.create(sheet), { servedPlayer: false });
    assert.ok(sum(blows(f, plain, weaponOf(sheet), false, { arrow, count: 16 })) < sum(mine), `${name}: and more than a stand-in's`);
  }
});

test('set damage: the pistol\'s Broadside marks a foe for the other hand\'s next blow on the server, once', { skip }, async (t) => {
  const { used: [f] } = await room([[1.5, 0, 0]]);
  fresh(t);
  const record = gildedById('the-ketchmasters-word');
  const { sheet } = await bothSides([mintGilded(record)]);
  const other = createWeapon(LONGSWORD, 3, () => 0.5);
  const blow = (weapon) => page(false, () => asSeat(sheet, () => LP.lootBlow(weapon, 1000, sheet, f.entity, {})));
  const pistol = blow(weaponOf(sheet));
  assert.equal(blow(other), 1000, 'no mark yet');
  page(false, () => asSeat(sheet, () => LP.lootStrikeKept(sheet, f.entity, 50, weaponOf(sheet), {})));
  assert.equal(blow(weaponOf(sheet)), pistol, 'the pistol does not answer its own mark');
  assert.equal(blow(other), 1000 + record.power.pct * 10, 'the other hand\'s blow does');
  assert.equal(blow(other), 1000, 'and spends it');
});

test('set damage: the Hunter\'s Moon rises for a record by the shared sky, not by a clock the server does not run', { skip }, async (t) => {
  const { used: [f] } = await room([[1.5, 0, 0]]);
  fresh(t);
  const GLENMORIL_BOW = 'glenmoril-bow';
  const { sheet } = await bothSides([legendary(GLENMORIL_BOW)]);
  const HOUR_MS = 3_600_000;
  const start = Date.now();
  const at = (night) => {
    for (let k = 0; k < 96; k++) if (isNight(skyClassicMinutes(start + (k * HOUR_MS) / 4)) === night) return start + (k * HOUR_MS) / 4;
    return assert.fail(`no ${night ? 'night' : 'day'} in a day`);
  };
  const blowAt = (nowMs) => {
    t.mock.timers.enable({ apis: ['Date'], now: nowMs });
    try {
      return page(false, () => asSeat(sheet, () => LP.lootBlow(weaponOf(sheet), 1000, sheet, { ...f.entity, careerIndex: SKELETAL_WARRIOR }, {})));
    } finally {
      t.mock.timers.reset();
    }
  };
  assert.equal(blowAt(at(true)) - blowAt(at(false)), LR.LEGENDARY_POWERS[GLENMORIL_BOW].pct * 10, 'its share at night alone');
});

test('set damage: the Hourlock\'s third landed shot is twice the whole hit, its critical strike and backstab with it, on the page and on the server', { skip }, async (t) => {
  const { used: [f] } = await room([[1.5, 0, 0]]);
  fresh(t);
  const keen = () => ring([{ id: 'skill', param: CriticalStrike, value: 30 }]);
  const { client, sheet } = await bothSides([mintHourlock(), keen(), keen()]);
  /** One hit from behind three times over, each on the very same rolls, so the third is held to the two before it. */
  const threeHits = (who, weapon, online, seed) =>
    page(online, () =>
      [1, 2, 3].map(() => {
        f.entity.health = f.entity.maxHealth;
        f.entity.activeEffects = [];
        weapon.currentCondition = weapon.maxCondition;
        const roll = () => playerArrowDamage({ weapon }, f, { playerEntity: who, swing: { damage: 0, toHit: 0 }, back: true, rolls: seeded(seed) });
        return online ? { dmg: roll() } : rollNotedAsSeat(who, f.entity, roll);
      }),
    );
  const held = { plain: 0, critical: 0 };
  for (let seed = 1; seed <= 400; seed++) {
    const own = threeHits(client, heldBy(client), true, seed * 7919).map((hit) => hit.dmg);
    const hits = threeHits(sheet, weaponOf(sheet), false, seed * 7919);
    assert.deepEqual(hits.map((hit) => hit.dmg), own, `seed ${seed}: the server's shots are the page's`);
    assert.deepEqual(own, [own[0], own[0], 2 * own[0]], `seed ${seed}: the third is twice the first`);
    if (!(own[0] > 0)) continue;
    assert.equal(hits[0].backstab, true, `seed ${seed}: from behind`);
    held[hits[0].critical ? 'critical' : 'plain']++;
  }
  assert.ok(held.plain > 20 && held.critical > 20, `both kinds of hit were held: ${JSON.stringify(held)}`);
});

test('set damage: each seat\'s stacks are its own, stay through a save read again, and never reach the page\'s player', { skip }, async (t) => {
  const { used: [f] } = await room([[1.5, 0, 0]]);
  fresh(t);
  const kit = () => [...piecesOf('coilscale', 4), legendary('anseis-edge')];
  const { client, sheet } = await bothSides(kit());
  const { sheet: neighbour } = await bothSides(kit());
  const seatOf = (record, fn) => page(false, () => asSeat(record, fn));
  const stacks = (record) => seatOf(record, () => [SP.coilStacksAt(f.entity, 0), LP.flowStacks(0)]);
  const land = (record) => blows(f, record, weaponOf(record), false, { count: 6 });
  land(sheet);
  const built = stacks(sheet);
  assert.ok(built[0] > 0 && built[1] > 0, `Constrict and Flow built: ${built}`);
  assert.deepEqual(stacks(neighbour), [0, 0], 'none on another seat');
  assert.deepEqual([SP.coilStacksAt(f.entity, 0), LP.flowStacks(0)], [0, 0], 'none on the page\'s player');

  const seat = { sheet, sheetFrom: 'record', renown: RENOWN };
  wearLayerAgain(seat, null, await served(client));
  assert.notEqual(seat.sheet, sheet, 'the record is read again');
  assert.deepEqual(stacks(seat.sheet), built, 'and its new sheet goes on with them');
});

test('set damage: a foe forgotten is one the seat has struck no blow yet, for First Blood', { skip }, async (t) => {
  const { used: [f] } = await room([[1.5, 0, 0]]);
  fresh(t);
  const { sheet } = await bothSides([legendary('duelists-vambrace'), sword()]);
  const blow = () => page(false, () => asSeat(sheet, () => LP.lootBlow(weaponOf(sheet), 1000, sheet, f.entity, {})));
  const first = blow();
  assert.ok(first > 1000, 'the first blow of a fight');
  page(false, () => asSeat(sheet, () => LP.lootStrikeKept(sheet, f.entity, 50, weaponOf(sheet), {})));
  assert.equal(blow(), 1000, 'and no other');
  forgetStruck(sheet, f.entity);
  assert.equal(blow(), first, 'until the fight is over');
});

/** A seat on `sheet` at the room's middle, every frame it is sent kept in `sent`. */
const seatOn = (sheet) => Object.assign(caster([0, 0, 0], []), { sheet, renown: RENOWN });
/** What the sets add to 1000 of the seat's next weapon blow at `f`, spending nothing. */
const setShare = (sheet, f) => page(false, () => asSeat(sheet, () => SP.setBlow(weaponOf(sheet), 1000, sheet, f.entity, { estimate: true }))) - 1000;
/** Foe `f` strikes the seat for `dmg`, as the room rolls its blow. */
function struckBy(foes, f, seat, dmg) {
  Object.assign(f.ai, { _dist: 0.2, inSight: true, _blowVerdict: null, _blowMult: undefined });
  registerFormulaOverride('calculateAttackDamage', () => dmg);
  try {
    return page(false, () => foes.blow(f, seat, 1000));
  } finally {
    installPcaao();
  }
}

test('set damage: a foe\'s blow the server counts opens Riposte and stacks Blood for Blood, a miss opens neither', { skip }, async (t) => {
  const { foes, used: [f] } = await room([[0.2, 0, 0]]);
  for (const set of ['oath', 'orcsbane']) {
    fresh(t);
    const { sheet } = await bothSides([...piecesOf(set, 4), sword()]);
    const seat = seatOn(sheet);
    struckBy(foes, f, seat, 0);
    assert.equal(setShare(sheet, f), 0, `${set}: a miss leaves nothing`);
    struckBy(foes, f, seat, 5);
    assert.ok(setShare(sheet, f) > 0, `${set}: the blow the count took answers`);
  }
});

test('set damage: the Wrath wakes on the server as a blow takes the seat under its line, its Nova on the room\'s own foes and no foe its page leads', { skip }, async (t) => {
  const { foes, used: [f, near, led] } = await room([[0.2, 0, 0], [0, 0, 1], [0, 0, -1]]);
  fresh(t);
  led.led = true;
  const { sheet } = await bothSides([...piecesOf('ruhn', 6), sword()]);
  const seat = seatOn(sheet);
  const calm = setShare(sheet, f);
  const line = sheet.maxHealth * WRATH_BELOW;
  foes.vitals.ledger(seat, 1000).hp = line + 2;
  struckBy(foes, f, seat, 5);
  assert.ok(setShare(sheet, f) > calm, 'the fury is on the next blow');
  assert.ok(near.entity.health < near.entity.maxHealth, 'the Nova struck the room\'s foe beside');
  assert.equal(led.entity.health, led.entity.maxHealth, 'a foe the page leads took the page\'s own Nova');
});

test('set damage: a kill the server counts raises the Rampage and gives the Hourlock its shot back, an ally\'s fall neither', { skip }, async (t) => {
  const { foes, used: [f, prey, ally] } = await room([[1.5, 0, 0], [1.5, 0, 1], [1.5, 0, -1]]);
  fresh(t);
  const { sheet } = await bothSides([...piecesOf('dagon', 6), mintHourlock()]);
  const seat = seatOn(sheet);
  const calm = setShare(sheet, f);
  const kept = () => foes.shots._seat(seat, 1000).kept;
  const shoot = (foe) => page(false, () => asSeat(sheet, () => LP.lootStrikeKept(sheet, foe.entity, 50, weaponOf(sheet), {})));
  ally.entity.team = 'PlayerAlly';
  page(false, () => seatKill(foes, seat, ally, 1000));
  assert.equal(setShare(sheet, f), calm, 'an ally\'s fall is no kill');
  shoot(f);
  page(false, () => seatKill(foes, seat, prey, 1000));
  assert.ok(setShare(sheet, f) > calm, 'a kill raises the Rampage');
  assert.equal(kept(), 0, 'a foe the last shot did not strike gives no round');
  page(false, () => seatKill(foes, seat, f, 1000));
  assert.equal(kept(), 1, 'the felling shot is a round of the seat\'s again');
  page(false, () => seatKill(foes, seat, f, 1000));
  assert.equal(kept(), 1, 'once');
  // and by a blow the room lands, which pays its kill
  prey.entity.health = 1;
  registerFormulaOverride('calculateAttackDamage', () => 20);
  t.after(() => installPcaao());
  page(false, () => foes.hit(seat, readGsHit({ t: 'hit', i: prey.i, kind: 'melee', q: 1 }), 1000));
  assert.deepEqual([prey.dead, kept()], [true, 2]);
});

test('set damage: a spell the seat casts arms the Discipline\'s next weapon blow, which spends it', { skip }, async (t) => {
  const { foes, used: [f] } = await room([[1.5, 0, 0]]);
  fresh(t);
  const { sheet } = await bothSides([...piecesOf('panoply', 4), sword()]);
  const seat = seatOn(sheet);
  Object.assign(sheet, { spells: [ROT], magicka: 300, maxMagicka: 300 });
  assert.equal(setShare(sheet, f), 0, 'no cast yet');
  page(false, () => foes.spells.cast(seat, castOf(seat, ROT, f), 1000));
  assert.ok(setShare(sheet, f) > 0, 'armed by the cast');
  page(false, () => asSeat(sheet, () => SP.setBlow(weaponOf(sheet), 1000, sheet, f.entity, {})));
  assert.equal(setShare(sheet, f), 0, 'spent by the blow');
});

test('set damage: the Tidemail\'s Undertow is whole on the open sea\'s ground and half anywhere else', { skip }, async (t) => {
  const { foes, used: [f] } = await room([[1.5, 0, 0]]);
  fresh(t);
  const { sheet } = await bothSides([...piecesOf('eltheric', 4), sword()]);
  const seat = seatOn(sheet);
  const share = (level) => page(false, () => asSeat(sheet, () => SP.setBlow(weaponOf(sheet), 1000, sheet, f.entity, { estimate: true }), seatAtSea({ level }, seat))) - 1000;
  const ashore = share(foes.level);
  assert.ok(ashore > 0);
  const [x, y] = [Math.floor((ETHER_BOX.x0 + ETHER_BOX.x1) / 2), Math.floor((ETHER_BOX.y0 + ETHER_BOX.y1) / 2)];
  const metres = (/** @type {number} */ pixel) => ((pixel + 0.5) * PIXEL_UNITS) / STEP_UNITS_PER_M;
  seat.shadow.motor.pos = [metres(x), 0, metres(499 - y)];
  const sea = { field: true, roomKey: `world:${Math.floor(x / WORLD_CELL)},${Math.floor(y / WORLD_CELL)}` };
  assert.equal(share(sea), 2 * ashore);
  // and a swing the room lands there reads the ground its seat stands on
  f.ai.feet.splice(0, 3, metres(x) + 1, 0, metres(499 - y));
  registerFormulaOverride('calculateAttackDamage', (attacker, target, { weapon }) => SP.setBlow(weapon, 100, attacker, target, { estimate: true }));
  t.after(() => installPcaao());
  const swing = (level, q) => {
    foes.level = { ...foes.level, ...level };
    return page(false, () => foes.hit(seat, readGsHit({ t: 'hit', i: 0, kind: 'melee', q }), q * 5000));
  };
  const ashoreSwing = swing({}, 1);
  assert.ok(ashoreSwing > 100);
  assert.equal(swing(sea, 2) - 100, 2 * (ashoreSwing - 100));
});
