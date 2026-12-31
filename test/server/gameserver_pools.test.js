// The game server's own count of a seat's magicka and fatigue (game-server/src/poolCount.js, seatVitals.js): the gifts
// a record's powers give each pool, read from what the server holds of it, credited where the server sees the act;
// and GS_VITALS=all, where a rise past what the server can account for is cut and the page applies the cut.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { RoomVitals, VIT_PVE, VIT_CUT_MIN } from '../../game-server/src/seatVitals.js';
import { guardBookOf, GUARD } from '../../game-server/src/seatGuards.js';
import { poolBookOf, roundGift, crossHeal, shareOf, poolMaxOf, ROUND_S } from '../../game-server/src/poolCount.js';
import { NEEDS_TOP } from '../../game-server/src/seatBuffs.js';
import { willpowerRegenPct } from '../../src/systems/attributeVitals.js';
import { spellPoints, spellPointMultiplier } from '../../src/systems/chargen.js';

/** The magicka Well rested is worth to a sheet: the most the server counts past its record's (poolCount.js). */
const restedOf = (sheet) => {
  const by = spellPointMultiplier(sheet.career?.abilityFlagsAndSpellPointsBitfield ?? 0x1000);
  const wit = liveStat(sheet, 'intelligence', 'survival');
  return spellPoints(wit + NEEDS_TOP.intelligence, by) - spellPoints(wit, by);
};
import { stockSheet, recordStats } from '../../game-server/src/character.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { seatSwing } from '../../game-server/src/seatSwing.js';
import { readGsVit, readGsVitDown } from '../../src/net/gsWire.js';
import { createGsVitalsHost } from '../../src/scenes/gsVitalsHost.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { SKILLS } from '../../src/systems/skills.js';
import { createCharacter } from '../../src/systems/chargen.js';
import { buildCustomCareer } from '../../src/systems/customClass.js';
import { choosePath, PATH_NUMBERS } from '../../src/systems/arcanePaths.js';
import { chooseMartialPath, MARTIAL_NUMBERS } from '../../src/systems/martialPaths.js';
import { legendaryById, applyRarity, GARMENT_RECORD_GROUP } from '../../src/systems/loot/lootRarity.js';
import { lootRound, wellspringOf } from '../../src/systems/loot/lootPowers.js';
import { equipItem, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { computeEnchantmentMods } from '../../src/systems/enchantments.js';
import { computeEntityMods } from '../../src/systems/entityMods.js';
import { masterSkill } from '../../src/systems/masterSkills.js';
import { maxFatigue, liveStat } from '../../src/systems/statMods.js';
import { kindEntity } from '../../tools/lib/playKinds.mjs';
import { createRestItem, useTonic, useCandle, meditate, TONIC_FATIGUE, CANDLE_MAGICKA } from '../../src/systems/rest/restItems.js';
import { REST_ITEM } from '../../src/systems/rest/restItemRows.js';
import { itemUsesHeld, itemGift } from '../../game-server/src/poolCount.js';
import { GS_VIT_ITEMS } from '../../src/net/gsItemUses.js';
import { FT, FOODS } from '../../src/systems/foraging/foragingLaw.js';
import { createForagingItem, eatForagingFood } from '../../src/systems/foraging/foragingInstall.js';
import { welkyndStone, WELKYND_STONE_TEMPLATE } from '../../src/systems/ayleidStones.js';
import { useItem } from '../../src/systems/useItem.js';
import { WEAR_WAIT_MS } from '../../game-server/src/seatWear.js';
import { VITAL_WHOLE } from '../../src/net/wild/pvpVitals.js';
import { FATIGUE_MULTIPLIER, FATIGUE_LOSS, FATIGUE_DRAIN_SCALE } from '../../src/systems/statMods.js';
import { stepDue, exertion, exerted, poolRooms } from '../../game-server/src/poolDue.js';
import { WARDROBE_FATIGUE_MOST } from '../../game-server/src/poolCount.js';
import { WARDROBE_FATIGUE_MOST as PAGE_WARDROBE_MOST } from '../../src/scenes/shared.js';
import { DISH_STAMINA_DIVISOR } from '../../src/systems/cookItems.js';
import { SPECIAL_ABILITY, fatigueRecoveryRate, healthRecoveryRate } from '../../src/systems/rest/rest.js';
import { REST_WAIT_PER_HOUR } from '../../src/systems/rest/restSession.js';
import { tallyMotion } from '../../game-server/src/seatEvents.js';
import { VIT_DUE_MS } from '../../game-server/src/seatVitals.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { ARTIFACTS } from '../../src/systems/artifactEffects.js';
import { ENCHANTMENT_TYPES } from '../../src/formats/magicDef.js';
import { RoomTable } from '../../game-server/src/rooms.js';
import { seatPlayer, seatFrame } from '../../game-server/src/seats.js';
import { fieldLevel } from '../../game-server/src/levels.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const ROUND_MS = ROUND_S * 1000;

const STATS = { strength: 60, intelligence: 70, willpower: 60, agility: 60, endurance: 50, personality: 40, speed: 50, luck: 50 };
const MAJORS = [SKILLS.BluntWeapon, SKILLS.HandToHand, SKILLS.Mysticism, SKILLS.Thaumaturgy, SKILLS.Restoration, SKILLS.Axe, SKILLS.Archery];
const MINORS = [SKILLS.Dodging, SKILLS.Medical, SKILLS.Etiquette, SKILLS.Streetwise, SKILLS.Lockpicking, SKILLS.Swimming];
const lcg = (seed) => () => ((seed = (seed * 1103515245 + 12345) & 0x7fffffff), (seed >>> 8) / 0x800000);
/** A legendary of `id`, identified. */
function legendary(id) {
  const rec = legendaryById(id);
  const t = rec.templates[0];
  // a garment's record names no one group: a man's piece is the men's clothing's
  const group = rec.group === GARMENT_RECORD_GROUP ? 'MensClothing' : rec.group;
  const base = rec.group === 'Weapons' ? createWeapon(t, 3, () => 0.5) : mintCondition({ group, templateIndex: t, name: 'X', flags: 0 });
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
/** A level-20 page entity with its paths, the skills they ask mastered, and `gear`, and the record the server restores of it. */
async function hero({ martial = null, arcane = null, master = [], gear = [], majors = MAJORS } = {}) {
  const data = { ...playerEntity };
  delete data.equip;
  const p = structuredClone(data);
  createCharacter(p, buildCustomCareer({ name: 'Knight', hp: 12, stats: STATS, skills: [...majors, ...MINORS] }), -1, { rolls: () => 0.5 });
  p._online = true;
  p.level = 20;
  for (const id of master) {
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
  [p.health, p.magicka, p.fatigue] = [p.maxHealth, p.maxMagicka, maxFatigue(p)];
  return { p, sheet };
}

/** A hostile foe beside the seat: the room is no place to rest, so a rise its credit cannot pay is no rest's. */
const near = () => ({ dead: false, ai: { isHostile: true, feet: [1, 0, 1] } });
/** A room counting `sheet`'s seat under `mode`, with no foe near, the page host of `p` beside it. */
function table(p, sheet, mode = 'all') {
  const lines = [];
  const room = { log: (l) => lines.push(l), key: 'dungeon:test', nowMs: 0, foes: [], rest: new Map(), bodies: [] };
  room.vitals = new RoomVitals(room, { mode });
  const down = [];
  const seat = { account: 'acct-p', ci: 'r1', name: 'Hero', rid: 'relay0001', sheet, sheetFrom: 'record', level: sheet.level, sent: down, send: (f) => down.push(f), shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
  room.vitals.join(seat, { vt: true, signed: sheet.level }, 0);
  let clock = 0;
  const up = [];
  const host = createGsVitalsHost({ mode: 'dungeon' }, { live: () => true, send: (f) => up.push(f) > 0, entity: p, now: () => clock, timers: { setTimeout: () => 1, clearTimeout() {} } });
  host.welcome(true);
  let seen = 0;
  /** Sends what the page has to say at `t`, the server reads it, and the page applies what the server answers. */
  const report = (t) => {
    clock = t;
    const before = up.length;
    host.pump(t);
    for (const f of up.slice(before)) room.vitals.report(seat, readGsVit(f), t);
    for (const f of down.slice(seen)) if (f.t === 'vit') host.apply(f);
    seen = down.length;
  };
  const cuts = () => down.filter((f) => f.t === 'vit' && (f.cm || f.cf));
  return { room, seat, host, lines, down, report, cuts };
}

/** `sheet` as its record reads in beast form. */
const beast = (/** @type {any} */ sheet) => Object.assign(Object.create(sheet), { isInBeastForm: true });

test('in beast form the server allows all a path gives: the same guards and the same gifts as in human form', { skip }, async () => {
  const { LongBlade, ShortBlade, Axe, BluntWeapon, HandToHand } = SKILLS;
  const M = MARTIAL_NUMBERS;
  /** The server's guards and gifts for a beast of path `martial`, which must be its human form's. */
  const beastBooks = async (/** @type {string} */ martial, /** @type {number[]} */ skills) => {
    const { sheet } = await hero({ martial, master: skills, majors: [...skills, ...MAJORS.filter((id) => !skills.includes(id))].slice(0, MAJORS.length) });
    const guards = guardBookOf(beast(sheet)), gifts = poolBookOf(beast(sheet));
    assert.deepEqual([guards, gifts], [guardBookOf(sheet), poolBookOf(sheet)], martial);
    return { guards, gifts };
  };
  const skirmisher = await beastBooks('bladedancer', [LongBlade, HandToHand]);
  assert.equal(skirmisher.guards.evaders.get(GUARD.martial), 1 / M.dancersStep.oneIn, 'Dancer\'s Step');
  const vanguard = await beastBooks('vanguard', [LongBlade, BluntWeapon]);
  assert.equal(vanguard.guards.martial, M.ironDiscipline.lighter, 'Iron Discipline');
  const shadow = await beastBooks('shadowdancer', [ShortBlade, HandToHand]);
  assert.equal(shadow.guards.evaders.get(GUARD.martial), 1 / M.phantomStrike.oneIn, 'Phantom Strike\'s window');
  const berserker = await beastBooks('berserker', [Axe, HandToHand]);
  assert.equal(berserker.guards.leech, M.savageWhirl.leech, 'Savage Whirl\'s leech');
  const brawler = await beastBooks('brawler', [BluntWeapon, HandToHand]);
  assert.deepEqual([brawler.gifts.round.h.pct, brawler.gifts.round.f.pct], [M.grit.health, M.grit.fatigue], 'Grit');
});

test('pools: the book reads each gift from what the server holds of the record: its sky, its worn pieces and its paths', { skip }, async () => {
  const { BluntWeapon, HandToHand, Mysticism, Thaumaturgy, Axe, Archery, Restoration } = SKILLS;
  const { sheet } = await hero({ martial: 'brawler', arcane: 'soulbinder', master: [BluntWeapon, HandToHand, Mysticism, Thaumaturgy], gear: ['ring-of-artaeum', 'worms-tooth'] });
  sheet.servedSky = Object.freeze({ mpRegen: 20, killMana: 5 });
  const book = poolBookOf(sheet);
  const M = MARTIAL_NUMBERS;
  const A = PATH_NUMBERS;
  const will = willpowerRegenPct(sheet);
  assert.ok(will > 0, "Willpower's own share a round");
  assert.deepEqual(book.round.m, { pct: 2 + will + 1, low: 2 + will + 2 }, "the sky's two per cent a round, Willpower's, and the Wellspring's one, two under half");
  assert.deepEqual(book.round.f, { pct: M.grit.fatigue, low: M.grit.fatigue }, "Grit's fatigue");
  assert.deepEqual(book.round.h, { pct: M.grit.health, low: M.grit.health }, "and Grit's health");
  assert.equal(book.kill.m, 5 + 15 + A.soulWell.trapped + wellspringOf(sheet), "the sky's killMana, Soul Siphon's, Soul Well's at its most and the wellspring its gear rolled");
  assert.deepEqual([book.kill.f, book.blow.m, book.press.foes, book.cross.length], [0, 0, 0, 0]);
  const stock = stockSheet();
  const plain = poolBookOf(stock);
  assert.equal(plain.round.m.pct, willpowerRegenPct(stock), 'a record with no powers: Willpower\'s magicka alone');
  assert.deepEqual([plain.round.f.pct, plain.kill.m, plain.kill.f, plain.blow.m, plain.blow.refund], [0, 0, 0, 0, 0], 'and nothing else');
  const other = await hero({ martial: 'woodsman', arcane: 'hierophant', master: [Axe, Archery, Restoration, Thaumaturgy], majors: [Restoration, Thaumaturgy, Axe, Archery, BluntWeapon, HandToHand, Mysticism], gear: ['direnni-staff', 'mark-of-the-hist'] });
  const b2 = poolBookOf(other.sheet);
  assert.deepEqual([b2.kill.f, b2.blow.m, b2.round.h.pct, b2.round.h.low], [M.tireless.fatigue, 3, 1, 2], "Tireless, the Arcane Conduit's three magicka a blow, Hist-Sap's regeneration");
  assert.deepEqual(b2.cross, [{ below: A.absolution.below, heal: A.absolution.heal }], "and Absolution's heal under its line");
  // Windstrike's fatigue a foe struck, and the least the band charges: the Long Road's quarter off, Athleticism's fifth
  const wind = await hero({ martial: 'windrunner', master: [Archery, HandToHand], gear: ['pilgrims-sandals'] });
  const b3 = poolBookOf(wind.sheet);
  assert.deepEqual([b3.press.path, b3.press.foes, b3.press.f], ['windrunner', M.windstrike.foes, M.windstrike.fatigue], 'Windstrike’s fatigue a foe, to its count');
  assert.equal(b3.loss, (1 / DISH_STAMINA_DIVISOR) * (1 - 25 / 100), 'the Long Road tires a quarter slower');
  assert.deepEqual(poolBookOf(beast(wind.sheet)).press, b3.press, 'a beast\'s Windstrike pays the same');
  const career = { ...wind.sheet.career, abilityFlagsAndSpellPointsBitfield: (wind.sheet.career?.abilityFlagsAndSpellPointsBitfield ?? 0) | SPECIAL_ABILITY.Athleticism };
  assert.ok(Math.abs(poolBookOf({ ...wind.sheet, career }).loss - (0.8 / DISH_STAMINA_DIVISOR) * 0.75) < 1e-12, 'and Athleticism a fifth slower again');
});

test('pools: a round gives its share a second, more under half; a line crossed gives its heal once; a share rounds up', () => {
  const r = { pct: 1, low: 2 };
  assert.equal(roundGift(r, 80, 100, ROUND_S), 1, 'one round at 80 of 100');
  assert.equal(roundGift(r, 40, 100, ROUND_S * 3), 6, 'three rounds under half');
  assert.deepEqual([roundGift(null, 0, 100, 5), roundGift(r, 0, 0, 5), roundGift(r, 0, 100, 0)], [0, 0, 0]);
  const cross = [{ below: 0.3, heal: 25 }];
  assert.deepEqual([crossHeal(cross, 40, 20, 100), crossHeal(cross, 25, 20, 100), crossHeal(cross, 40, 0, 100)], [25, 0, 0], 'only a blow that takes the count under the line, and leaves it standing');
  assert.equal(shareOf(201, 1), 3);
  // the record's most counts the needs at their best: Well rested's Intelligence, Well fed's Strength and Endurance
  const seat = { sheetFrom: 'record', sheet: Object.assign(stockSheet(), { maxMagicka: 120 }) };
  assert.equal(poolMaxOf(seat, 'm'), 120 + restedOf(seat.sheet));
  assert.equal(poolMaxOf(seat, 'f'), maxFatigue(seat.sheet) + (NEEDS_TOP.strength + NEEDS_TOP.endurance) * FATIGUE_MULTIPLIER);
  assert.equal(poolMaxOf({ ...seat, sheetFrom: 'stock' }, 'm'), null, 'no record, no maximum the server holds');
});

test('pools: under GS_VITALS=all the Wellspring\'s rounds the page gives itself are the server\'s too, and a rise past them is cut and applied', { skip }, async () => {
  const { p, sheet } = await hero({ gear: ['ring-of-artaeum'] });
  const { room, seat, report, cuts, lines } = table(p, sheet);
  const max = p.maxMagicka;
  assert.ok(max > 0 && poolMaxOf(seat, 'm') === max + restedOf(seat.sheet), `the record holds the page's ${max} magicka, and a night's rest more`);
  // a foe beside it throughout, so no rest pays any of it
  room.foes.push(near());
  p.magicka = 0;
  report(10);
  // the page's own round: two per cent under half, one above, until full: far more than the server's bank
  let t = 10;
  for (let k = 0; k < 90 && p.magicka < max; k++) {
    t += ROUND_MS;
    online(() => lootRound(p));
    report(t);
  }
  assert.equal(p.magicka, max, 'the page filled its magicka by its own rounds');
  assert.deepEqual(cuts(), [], `and nothing was cut: ${lines.join(' | ')}`);
  assert.equal(seat.vitals.m.v, max, 'the server counts it full');
  // a page that fills itself by more than any round gives
  p.magicka = 0;
  report(t + 1000);
  p.magicka = max;
  report(t + 2000);
  const cut = cuts().at(-1);
  assert.ok(cut?.cm > 0, 'the rise past the credit is cut');
  assert.ok(p.magicka < max && Math.abs(p.magicka - seat.vitals.m.v) < 1, `and the page shows the server's count: ${p.magicka} and ${seat.vitals.m.v}`);
  assert.ok(lines.some((l) => l.includes('magicka past what the server can account for: cut')));
  const n = cuts().length;
  report(t + 3000);
  assert.equal(cuts().length, n, 'the next report, which applied the cut, is cut nothing more');
});

test('pools: GS_VITALS=enforce only logs a rise of magicka or fatigue, as before; all cuts one of fatigue too', () => {
  for (const mode of ['enforce', 'all']) {
    const lines = [];
    const room = { log: (l) => lines.push(l), key: 'dungeon:test', nowMs: 0, foes: [], rest: new Map(), bodies: [] };
    const vitals = new RoomVitals(room, { mode });
    const sent = [];
    const seat = { account: 'a', ci: 'r1', name: 'A', sheet: Object.assign(stockSheet(), { level: 5, maxHealth: 100 }), sheetFrom: 'record', level: 5, sent, send: (f) => sent.push(f), shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
    vitals.join(seat, { vt: true, signed: 5 }, 0);
    room.foes.push(near());
    const fm = /** @type {number} */ (poolMaxOf(seat, 'f'));
    const base = { hm: 100, m: null, mm: null, fm, u: [], g: [], cv: null };
    vitals.report(seat, { n: 1, w: 0, h: 100, f: 0, ...base }, 100);
    vitals.report(seat, { n: 2, w: 0, h: 100, f: fm, ...base }, 200);
    const cut = sent.find((f) => f.t === 'vit' && f.cf);
    if (mode === 'enforce') {
      assert.equal(cut, undefined, 'enforce cuts no fatigue');
      assert.equal(seat.vitals.f.v, fm, 'and takes the page\'s word');
    } else {
      assert.ok(Math.abs(cut.cf - fm * (1 - VIT_PVE.bank)) < 1, `all cuts the rise past the bank: ${cut.cf}`);
      assert.deepEqual(readGsVitDown(cut), { w: cut.w, c: 0, d: false, cm: 0, cf: cut.cf }, 'the page reads a cut of fatigue alone');
      // a report from before the page applied the cut is counted with the cut off it, never cut twice
      vitals.report(seat, { n: 3, w: cut.w - 1, h: 100, f: fm, ...base }, 300);
      assert.equal(sent.filter((f) => f.t === 'vit' && f.cf).length, 1);
      vitals.report(seat, { n: 4, w: cut.w, h: 100, f: fm - cut.cf, ...base }, 400);
      assert.equal(sent.filter((f) => f.t === 'vit' && f.cf).length, 1, 'nor once it applied it');
      assert.match(vitals.summary(seat), /1 pool cuts \(0 magicka, \d+ fatigue\)/);
    }
    assert.ok(lines.some((l) => l.includes(`rose ${Math.round(fm * (1 - VIT_PVE.bank))} fatigue past what the server can account for`)), lines.join(' | '));
  }
  assert.equal(readGsVitDown({ w: 3, cm: -1 }), null, 'a cut of nothing or less is no cut');
  assert.equal(readGsVitDown({ w: 3, cm: 2, c: 0 }), null, 'nor a health cut of nothing beside it');
});

test('pools: under all a page\'s shown maximum passes the record\'s by the slack at most, said once; a cut smaller than the least waits', () => {
  const lines = [];
  const room = { log: (l) => lines.push(l), key: 'dungeon:test', nowMs: 0, foes: [], rest: new Map(), bodies: [] };
  const vitals = new RoomVitals(room, { mode: 'all' });
  const sent = [];
  const seat = { account: 'a', ci: 'r1', name: 'A', sheet: Object.assign(stockSheet(), { level: 5, maxHealth: 100, maxMagicka: 100 }), sheetFrom: 'record', level: 5, sent, send: (f) => sent.push(f), shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  room.foes.push(near());
  const base = { hm: 100, f: null, fm: null, u: [], g: [], cv: null };
  const most = /** @type {number} */ (poolMaxOf(seat, 'm'));
  vitals.report(seat, { n: 1, w: 0, h: 100, m: 900, mm: 1000, ...base }, 100);
  assert.equal(seat.vitals.m.max, most * VIT_PVE.maxSlack);
  assert.equal(seat.vitals.m.v, most * VIT_PVE.maxSlack, 'the first word held to that');
  vitals.report(seat, { n: 2, w: 0, h: 100, m: 900, mm: 1000, ...base }, 200);
  assert.equal(lines.filter((l) => l.includes(`shows 1000 magicka at most, past the ${most} its record holds`)).length, 1);
  const over = sent.find((f) => f.cm);
  assert.equal(over?.cm, 900 - most * VIT_PVE.maxSlack, 'what the page shows past that most is cut');
  seat.vitals.m.v = 50;
  seat.vitals.m.credit = 0;
  // more than half the least: owed twice, it would be one
  vitals.report(seat, { n: 3, w: over.w, h: 100, m: 50 + VIT_CUT_MIN * 0.7, mm: 100, ...base }, 300);
  assert.equal(sent.filter((f) => f.cm).length, 1, 'a cut under the least waits');
  vitals.report(seat, { n: 4, w: over.w, h: 100, m: 50 + VIT_CUT_MIN * 0.7, mm: 100, ...base }, 350);
  assert.equal(sent.filter((f) => f.cm).length, 1, 'and the same word again owes it once, not twice');
  vitals.report(seat, { n: 5, w: over.w, h: 100, m: 50 + VIT_CUT_MIN * 2, mm: 100, ...base }, 400);
  const late = sent.filter((f) => f.cm).slice(1);
  assert.ok(late.length === 1 && late[0].cm >= VIT_CUT_MIN, `and goes with the next: ${JSON.stringify(late)}`);
});

test('pools: a kill, a weapon blow, a press and a magicka spell credit what the record gives, once each', () => {
  const room = { log: () => {}, key: 'dungeon:test', nowMs: 0, foes: [], rest: new Map(), bodies: [] };
  const vitals = new RoomVitals(room, { mode: 'all' });
  const seat = { account: 'a', ci: 'r1', name: 'A', sheet: Object.assign(stockSheet(), { level: 5, maxHealth: 100, maxMagicka: 200 }), sheetFrom: 'record', level: 5, sent: [], send() {}, shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  const L = seat.vitals;
  L.pbook = { ...poolBookOf(seat.sheet), kill: { m: 10, f: 15 }, blow: { m: 3, refund: 10 }, press: { path: 'windrunner', foes: 3, f: 5, h: 4 } };
  L.pbookOf = seat.sheet;
  for (const P of [L.m, L.f]) [P.heard, P.max, P.v, P.credit, P.at] = [true, 200, 0, 0, 0];
  vitals.killed(seat, 0);
  assert.deepEqual([L.m.credit, L.f.credit], [20, 30], 'a kill: ten per cent of the magicka and fifteen of the fatigue');
  L.m.credit = 0;
  vitals.spent(seat, 'm', 40, 0);
  L.m.credit = 0;
  vitals.weaponLanded(seat, 0);
  assert.equal(L.m.credit, 3 + 4, "the Conduit's three, and a tenth of the last cast's forty");
  [L.f.credit, L.credit] = [0, 0];
  for (const n of [1, 2, 3, 4]) vitals.pressed(seat, { path: 'windrunner' }, n, 0);
  assert.equal(L.f.credit, 3 * 10, 'five per cent a foe, three foes at most');
  assert.ok(Math.abs(L.credit - 3 * 4) < 1e-9, 'and its health');
  L.f.credit = 0;
  vitals.pressed(seat, { path: 'vanguard' }, 1, 0);
  vitals.pressed(seat, {}, 1, 0);
  assert.equal(L.f.credit, 0, "another path's press, or a line's, gives nothing");
  L.m.credit = 0;
  const heal = { effects: [{ key: 'Heal-SpellPoints', magnitudeBaseLow: 10, magnitudeBaseHigh: 10, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1 }] };
  vitals.healCast(seat, heal, 1, seat, 0);
  assert.ok(L.m.credit >= 10, `a spell that restores magicka is credited at its most: ${L.m.credit}`);
  // a round's heal while the count lacks it, and a path's heal as a blow takes the count under its line
  L.pbook = { ...L.pbook, round: { ...L.pbook.round, h: { pct: 2, low: 2 } }, cross: [{ below: 0.3, heal: 25 }] };
  [L.hp, L.credit, L.at] = [50, 0, 0];
  vitals._accrue(L, ROUND_MS);
  const bank = (ROUND_S * VIT_PVE.hpRegen * 100) / VITAL_WHOLE;
  assert.ok(Math.abs(L.credit - 2 - bank) < 1e-9, `a round of two per cent of 100, beside the bank's refill: ${L.credit}`);
  L.credit = 0;
  vitals.harm(seat, { i: 0, entity: {} }, 30, ROUND_MS);
  assert.ok(Math.abs(L.credit - 25) < 1e-9, `the blow took 50 to 20, under the line: ${L.credit}`);
  // a round gives no more than the count or the pool lacks, as the page's rounds stop at full
  [L.hp, L.credit, L.at, L.creditAt] = [99, 100 * VIT_PVE.bank, 0, 0];
  vitals._accrue(L, ROUND_MS);
  assert.equal(L.credit, 100 * VIT_PVE.bank, 'health a point short: the round adds nothing past the credit held');
  L.m.round = { pct: 50, low: 50 };
  [L.m.v, L.m.credit, L.m.at, L.m.creditAt] = [199, 200 * VIT_PVE.bank, 0, 0];
  vitals._poolAccrue(L.m, 'm', ROUND_MS);
  assert.equal(L.m.credit, 200 * VIT_PVE.bank, 'nor magicka');
});

/** A sheet that wears `pieces` of the Realm Defender's body armour, each a Rare piece of the set. */
function defenderSheet(pieces) {
  const sheet = Object.assign(stockSheet(), { level: 5, maxHealth: 100, maxMagicka: 200 });
  sheet.items = [];
  for (const templateIndex of [107, 106, 105, 102, 103, 104].slice(0, pieces)) {
    const piece = mintCondition({ group: 'Armor', templateIndex, material: 0, flags: 0 });
    Object.assign(piece, { rarity: 'rare', sigil: { set: 'defender', party: 1, xp: 0 } });
    sheet.items.push(piece);
    equipItem(sheet, piece);
  }
  return sheet;
}

test("pools: the Realm Defender's tiers credit a weapon blow Azura's magicka and Meridia's share of health (mutants: the set's mana, its heal)", () => {
  assert.deepEqual(poolBookOf(defenderSheet(3), 1).blow, { m: 0, refund: 0, h: 0 }, 'three pieces wake no tier');
  assert.deepEqual(poolBookOf(defenderSheet(4), 1).blow, { m: 3, refund: 0, h: 0 }, "four pieces: Azura's Prophecy");
  assert.deepEqual(poolBookOf(defenderSheet(6), 1).blow, { m: 3, refund: 0, h: 5 }, "six: and Meridia's Preservation");
  assert.deepEqual(poolBookOf(defenderSheet(6)).blow, { m: 0, refund: 0, h: 0 }, 'no Renown known: no tier is awake');
  const room = { log: () => {}, key: 'dungeon:test', nowMs: 0, foes: [], rest: new Map(), bodies: [] };
  const vitals = new RoomVitals(room, { mode: 'all' });
  const seat = { account: 'a', ci: 'r1', name: 'A', sheet: defenderSheet(6), sheetFrom: 'record', level: 5, renown: 1, sent: [], send() {}, shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  const L = seat.vitals;
  for (const P of [L.m, L.f]) [P.heard, P.max, P.v, P.credit, P.at] = [true, 200, 0, 0, 0];
  [L.credit, L.max] = [0, 100];
  vitals.weaponLanded(seat, 0);
  assert.equal(L.m.credit, 3, "Azura's three magicka");
  assert.ok(Math.abs(L.credit - shareOf(100, 5)) < 1e-9, `Meridia's five per cent of the health: ${L.credit}`);
});

test('pools: a press credits each foe it strikes by its count, through the swing\'s own judgement', () => {
  const e = kindEntity({ spellsByIndex: new Map() }, 'ranger', { name: 'Sylvane' });
  const blade = createWeapon(WEAPONS.Mace, 2, () => 0.5);
  Object.assign(blade, { rarity: 'rare', affixes: [{ id: 'technique', param: 'slam', value: 1 }] });
  e.items.push(blade);
  equipItem(e, blade, EQUIP_SLOTS.RightHand);
  const clocks = { ready: new Map() };
  const pressed = [];
  const room = { key: 'world:12,27', log: () => {}, sees: () => true, shots: { _seat: () => clocks }, vitals: { spent() {}, pressed: (_s, rule, n) => pressed.push([rule.mech, n]) } };
  const seat = { name: 'Sylvane', sheet: e, shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
  const foe = (i) => ({ i, entity: { health: 100, maxHealth: 100 }, ai: { feet: [0, 0, 1.6], yaw: Math.PI, height: 1.8, detected: true }, trailN: 0, trail: new Float32Array(30) });
  seatSwing(room, seat, foe(1), { tc: 'slam', tu: 1 }, blade, 1000);
  seatSwing(room, seat, foe(2), { tc: 'slam', tu: 1 }, blade, 1010);
  assert.deepEqual(pressed.map(([, n]) => n), [1, 2], 'the press opened on its first foe, and its second');
});

test('pools: the room\'s landing of a weapon blow credits the record\'s blow gifts, a spell\'s none', { skip }, async () => {
  const files = loadGameFiles(ARENA2);
  const foes = new RoomFoes({ level: dungeonLevel(files, 'dungeon:m131233'), rolls: () => 0.5, vitals: 'all' });
  await foes.stand(5);
  const f = foes.foes.find((x) => !x.dead);
  const seat = { account: 'a', ci: 'r1', name: 'A', sheet: Object.assign(stockSheet(), { level: 5, maxHealth: 100, maxMagicka: 200 }), sheetFrom: 'record', level: 5, sent: [], send(frame) { this.sent.push(frame); }, roomKey: 'dungeon:m131233', close() {}, shadow: { anchored: true, motor: { pos: [f.ai.feet[0] + 1, f.ai.feet[1], f.ai.feet[2]], height: 1.8, eye: [0, 0, 0] } } };
  const gains = () => seat.sent.filter((frame) => frame.t === 'gain');
  foes.vitals.join(seat, { vt: true, signed: 5 }, 0);
  const L = seat.vitals;
  L.pbook = { ...poolBookOf(seat.sheet), blow: { m: 3, refund: 0 } };
  L.pbookOf = seat.sheet;
  [L.m.heard, L.m.max, L.m.v, L.m.credit, L.m.at] = [true, 200, 0, 0, 0];
  f.entity.health = 1000;
  foes._land(f, seat, 3, 0, { kind: 'melee' });
  foes._land(f, seat, 3, 0, { kind: 'arrow' });
  foes._land(f, seat, 3, 0, { kind: 'spell' });
  assert.equal(L.m.credit, 6, 'a blow and a shaft, never a spell');
  // the Mace of Molag Bal's strike: the foe's magicka up to the blow's damage, a shaft's none
  const mace = Object.assign(createWeapon(WEAPONS.Mace, 3, () => 0.5), { enchantments: [{ type: ENCHANTMENT_TYPES.SpecialArtifactEffect, param: ARTIFACTS.MaceOfMolagBal }] });
  [L.m.credit, f.entity.magicka, L.pbook] = [0, 40, { ...L.pbook, blow: { m: 0, refund: 0 } }];
  foes._land(f, seat, 25, 0, { kind: 'melee', weapon: mace });
  assert.equal(L.m.credit, 25, 'its damage’s worth');
  foes._land(f, seat, 60, 0, { kind: 'melee', weapon: mace });
  assert.equal(L.m.credit, 25 + 40, 'the foe’s magicka at most');
  // worn: a shaft drains nothing, and a blow that names no piece drains by the worn one
  seat.sheet.equip = { slots: { right: mace } };
  foes._land(f, seat, 25, 0, { kind: 'arrow', weapon: null });
  assert.equal(L.m.credit, 65, 'a shaft drains nothing');
  foes._land(f, seat, 5, 0, { kind: 'melee' });
  assert.equal(L.m.credit, 70, 'the worn mace drains');
  delete seat.sheet.equip;
  foes._land(f, seat, 25, 0, { kind: 'melee', weapon: createWeapon(WEAPONS.Mace, 3, () => 0.5) });
  assert.equal(L.m.credit, 70, 'nor another mace’s');
  // a vampiric blade's strike heals the damage it dealt, and the page is sent the heal to land: it rolled no blow of
  // its own on the server's foe; a shaft and a plain blade heal none
  const leech = Object.assign(createWeapon(WEAPONS.Mace, 3, () => 0.5), { enchantments: [{ type: ENCHANTMENT_TYPES.VampiricEffect, param: 1 }] });
  const ranged = Object.assign(createWeapon(WEAPONS.Mace, 3, () => 0.5), { enchantments: [{ type: ENCHANTMENT_TYPES.VampiricEffect, param: 0 }] });
  [L.credit, L.max] = [0, 1000];   // life steal's limit is 50 a strike
  seat.sent.length = 0;
  foes._land(f, seat, 30, 0, { kind: 'melee', weapon: leech });
  assert.equal(L.credit, 30, 'the strike’s damage healed');
  assert.deepEqual(gains(), [{ t: 'gain', h: 30 }], 'the page is sent the heal');
  foes._land(f, seat, 30, 0, { kind: 'arrow', weapon: leech });
  foes._land(f, seat, 30, 0, { kind: 'melee', weapon: ranged });
  foes._land(f, seat, 30, 0, { kind: 'melee', weapon: mace });
  assert.equal(L.credit, 30, 'a shaft, the drain at range and another blade heal nothing');
  assert.equal(gains().length, 1, 'and send nothing');
  seat.sheet.items = [Object.assign(leech, { equipSlot: 0 })];
  foes._land(f, seat, 12, 0, { kind: 'melee', weapon: null });
  assert.equal(L.credit, 42, 'a blow that names no piece heals by the worn one');
  assert.deepEqual(gains().at(-1), { t: 'gain', h: 12 }, 'and the page is sent it');
  // each strike heals at once, up to a twentieth of the most health, less what the blow's own leech gives on its page
  [seat.sent.length, f.entity.health] = [0, 100_000];
  for (let blow = 0; blow < 3; blow++) foes._land(f, seat, 900, 0, { kind: 'melee', weapon: leech });
  assert.deepEqual(gains(), Array(3).fill({ t: 'gain', h: 50 }), 'three blows in one moment heal three times');
  Object.assign(leech, { rarity: 'legendary', affixes: [{ id: 'leech', value: 10 }] });
  foes._land(f, seat, 300, 0, { kind: 'melee', weapon: leech });
  assert.deepEqual(gains().at(-1), { t: 'gain', h: 20 }, 'the leech’s 30 leaves 20 of the 50');
  foes._land(f, seat, 900, 0, { kind: 'melee', weapon: leech });
  assert.equal(gains().length, 4, 'a leech that takes the whole of it leaves none');
  // and the room's tick runs out an item use's wait for its record read again
  L.usedWait = [{ ti: REST_ITEM.Tonic, at: 0 }];
  foes.vitals.waiting.add(L);
  foes.step(WEAR_WAIT_MS + 100, new Map());
  assert.deepEqual([foes.vitals.waiting.size, L.usedWait.length], [0, 0]);
});

test('pools: a tonic and a candle’s kneel the page uses by its own rule are named in its report and credited while the record holds them; one it does not hold is cut', { skip }, async () => {
  const { p, sheet } = await hero();
  const tonic = createRestItem(REST_ITEM.Tonic);
  const candle = createRestItem(REST_ITEM.Candle);
  p.items.push(tonic, candle);
  // the record the server holds has the tonic and the candle the page carries
  sheet.items.push(structuredClone(tonic), structuredClone(candle));
  const { room, seat, report, cuts, lines, host } = table(p, sheet);
  const maxF = maxFatigue(p);
  p.fatigue = 0;
  p.magicka = 0;
  report(10);
  useTonic(tonic, p.items, p);
  assert.equal(p.fatigue, Math.round(maxF * TONIC_FATIGUE), 'the tonic gave its share, past the server’s bank');
  assert.ok(Math.round(maxF * TONIC_FATIGUE) > maxF * VIT_PVE.bank, 'which the bank alone would not pay');
  report(1000);
  useCandle(candle, p.items, p);
  meditate(p);
  assert.equal(p.magicka, Math.round(p.maxMagicka * CANDLE_MAGICKA), 'the kneel gave its share');
  // a food foraged and eaten: the report names it for the record's piece to pay
  const food = createForagingItem(FT.Mushroom);
  p.items.push(food);
  sheet.items.push(structuredClone(food));
  eatForagingFood(food, p.items, { entity: p });
  report(2000);
  assert.equal(seat.vitals.used?.get(FT.Mushroom), 1, 'the meal is heard');
  assert.deepEqual(cuts(), [], `nothing cut: ${lines.join(' | ')}`);
  assert.deepEqual([seat.vitals.f.v, seat.vitals.m.v], [p.fatigue, p.magicka], 'the server counts both');
  // a second tonic the record never held, a foe beside it: the page's word alone
  room.foes.push(near());
  const more = createRestItem(REST_ITEM.Tonic);
  p.items.push(more);
  useTonic(more, p.items, p);
  report(3000);
  assert.ok(cuts().some((f) => f.cf > 0), 'its fatigue is cut');
  assert.ok(lines.some((l) => l.includes(`used an item of template ${REST_ITEM.Tonic} its record does not hold`)));
  assert.ok(Math.abs(p.fatigue - seat.vitals.f.v) < 1, 'and the page shows the server’s count');
  host.stop();
});

test('pools: an item use counts each piece’s stack and each candle’s charges, and gives what the page’s rule gives', () => {
  const sheet = { items: [createRestItem(REST_ITEM.Tonic, { stackCount: 2 }), createRestItem(REST_ITEM.Candle), { group: 'UselessItems2', templateIndex: FT.Mushroom }, { group: 'Weapons', templateIndex: FT.Apple }] };
  assert.deepEqual([itemUsesHeld(sheet, REST_ITEM.Tonic), itemUsesHeld(sheet, REST_ITEM.Candle), itemUsesHeld(sheet, FT.Mushroom), itemUsesHeld(sheet, FT.Apple)], [2, 3, 1, 0]);
  assert.deepEqual(itemGift(FT.Mushroom, 100, 6400), { h: FOODS[FT.Mushroom].health, m: 10, f: FOODS[FT.Mushroom].fatigue * FATIGUE_MULTIPLIER });
  assert.deepEqual(itemGift(REST_ITEM.Tonic, 100, 1000), { h: 0, m: 0, f: 400 });
  assert.deepEqual(itemGift(REST_ITEM.Candle, 100, 1000), { h: 0, m: 50, f: 0 });
  assert.deepEqual(GS_VIT_ITEMS.slice(0, 2), [REST_ITEM.Tonic, REST_ITEM.Candle]);
  const base = { n: 1, w: 0, h: 1, hm: 1, cv: 0 };
  assert.deepEqual(readGsVit({ ...base, it: [FT.Egg] }).it, [FT.Egg], 'the wire carries a food');
  assert.equal(readGsVit({ ...base, it: [REST_ITEM.Bedroll] }), null, 'never an item that gives no pool at once');
  assert.equal(readGsVit({ ...base, it: 'x' }), null);
  assert.equal(readGsVit(base).it, undefined, 'and a report that names none says none');
});

/** A motor's flags as the band reads them: running, walking, standing. */
const RUN = Object.freeze({ isRunning: true, standing: false });
const WALK = Object.freeze({ isRunning: false, standing: false });
const STAND = Object.freeze({ isRunning: false, standing: true });
/** `s` seconds of `m` in sixtieths, as the replay steps a body: what they owe. */
const owe = (x, m, s, mult = 1) => {
  let n = 0;
  for (let k = 0; k < Math.round(s * 60); k++) n += stepDue(x, m, 1 / 60, mult);
  return n;
};

test('pools: a replayed body owes the band’s least: a walk’s for each minute of unbroken motion, a run’s more for each of unbroken running, a jump’s, none standing', () => {
  const at = (loss, mult = 1) => Math.trunc(loss * mult * FATIGUE_DRAIN_SCALE);
  assert.equal(owe(exertion(), STAND, 30), 0, 'standing on the ground owes nothing');
  assert.equal(owe(exertion(), { ...STAND, swimming: true }, ROUND_S + 0.1), at(FATIGUE_LOSS.Default), 'treading water owes a walk’s');
  assert.equal(owe(exertion(), WALK, ROUND_S * 2 + 0.1), 2 * at(FATIGUE_LOSS.Default));
  assert.equal(owe(exertion(), RUN, ROUND_S * 3 + 0.1), 3 * at(FATIGUE_LOSS.Running), 'a run owes the run’s loss a minute');
  assert.equal(owe(exertion(), { ...RUN, climb: { isClimbing: true } }, ROUND_S + 0.1), at(FATIGUE_LOSS.Default), 'a climb owes a walk’s, the least the page charges it');
  const x = exertion();
  assert.equal(owe(x, RUN, ROUND_S * 0.9) + owe(x, STAND, 1) + owe(x, RUN, ROUND_S * 0.9), 0, 'a stop breaks the stretch: no minute surely ended inside either');
  assert.equal(stepDue(exertion(), { ...STAND, jumped: true }, 1 / 60, 0.5), at(FATIGUE_LOSS.Jumping, 0.5), 'a jump’s at the multiplier');
  assert.equal(stepDue(exertion(), RUN, 0, 1), 0);
  assert.equal(WARDROBE_FATIGUE_MOST, PAGE_WARDROBE_MOST, 'the Long Road’s most is the page’s');
  assert.equal(poolBookOf(stockSheet()).loss, 1 / DISH_STAMINA_DIVISOR, 'a plain record’s least multiplier: a Tart’s that may be in force');
});

test('pools: under all the band’s dues are paid by the page’s own falls, early or late; one no fall paid comes off the credit, then is cut', () => {
  for (const mode of ['enforce', 'all']) {
    const lines = [];
    const room = { log: (l) => lines.push(l), key: 'dungeon:test', nowMs: 0, foes: [], rest: new Map(), bodies: [] };
    const vitals = new RoomVitals(room, { mode });
    const sent = [];
    const seat = { account: 'a', ci: 'r1', name: 'A', sheet: Object.assign(stockSheet(), { level: 5, maxHealth: 100 }), sheetFrom: 'record', level: 5, sent, send: (f) => sent.push(f), shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
    vitals.join(seat, { vt: true, signed: 5 }, 0);
    assert.equal(poolRooms.get(seat), vitals, 'the room that counts the seat hears its steps');
    const fm = /** @type {number} */ (poolMaxOf(seat, 'f'));
    const base = { hm: 100, m: null, mm: null, fm, u: [], g: [], cv: null };
    let n = 0;
    const said = (f, t) => vitals.report(seat, { n: ++n, w: seat.vitals.word, h: 100, f, ...base }, t);
    said(fm, 0);
    const L = seat.vitals;
    const due = Math.trunc(FATIGUE_LOSS.Running * poolBookOf(seat.sheet).loss * FATIGUE_DRAIN_SCALE);
    const run = (from, s) => {
      for (let k = 0; k < Math.round(s * 60); k++) {
        room.nowMs = from + (k * 1000) / 60;
        // through the replay's own hook, as a step of the seat's shadow tells it (seatEvents.js)
        tallyMotion(seat, RUN, 1 / 60);
      }
    };
    run(0, ROUND_S + 0.1);
    if (mode === 'enforce') {
      assert.equal(L.f.dues.length, 0, 'enforce owes nothing');
      continue;
    }
    assert.deepEqual(L.f.dues.filter((_, i) => i % 2), [due], 'a minute of running owes its loss');
    said(fm - 70, 5200);
    assert.equal(L.f.dues.length, 0, 'the page’s fall paid it');
    said(fm - 140, 6000);
    run(6000, ROUND_S + 0.1);
    assert.equal(L.f.dues.length, 0, 'a fall before the due pays it too');
    L.f.credit = 30;
    run(20_000, ROUND_S + 0.1);
    exerted(seat, STAND, 1 / 60);
    room.nowMs = 20_000 + ROUND_S * 1000 + VIT_DUE_MS + 200;
    exerted(seat, STAND, 1 / 60);
    const cut = sent.filter((f) => f.cf);
    assert.deepEqual(cut.map((f) => f.cf), [due - 30], 'a due no fall paid: off the credit, and the rest cut');
    assert.equal(L.f.v, fm - 140 - (due - 30), 'off the server’s count');
    assert.ok(lines.some((l) => l.includes('moved and lost none of the')));
    assert.match(vitals.summary(seat), /fatigue \d+ the band charged and the page did not lose/);
    said(fm - 140, 30_000);
    assert.equal(sent.filter((f) => f.cf).length, 1, 'a report from before the page applied the cut is not cut again');
  }
});

test('pools: under all a rest the room sees pays magicka and fatigue with health standing full, and the record’s rounds of its minutes', () => {
  const lines = [];
  const room = { log: (l) => lines.push(l), key: 'dungeon:test', nowMs: 0, foes: [], rest: new Map(), bodies: [] };
  const vitals = new RoomVitals(room, { mode: 'all' });
  const sent = [];
  const seat = { account: 'a', ci: 'r1', name: 'A', sheet: Object.assign(stockSheet(), { level: 5, maxHealth: 100, maxMagicka: 200 }), sheetFrom: 'record', level: 5, sent, send: (f) => sent.push(f), shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  const L = seat.vitals;
  // a Wellspring's two per cent a round under half, one above, and a Hist-Sap's one per cent of health
  L.pbook = { ...poolBookOf(seat.sheet), round: { m: { pct: 1, low: 2 }, f: { pct: 0, low: 0 }, h: { pct: 1, low: 1 } } };
  L.pbookOf = seat.sheet;
  const fm = maxFatigue(seat.sheet);
  const base = { hm: 100, mm: 200, fm, u: [], g: [], cv: null };
  vitals.report(seat, { n: 1, w: 0, h: 30, m: 0, f: 0, ...base }, 1000);
  // an hour's rest: its page's rest law and its sixty rounds fill the magicka and the health, and the rest's fatigue
  // comes back; the rest's own health is far less than the rounds'
  const hour = REST_WAIT_PER_HOUR * 1000;
  assert.ok(healthRecoveryRate(seat.sheet, { inside: true }) * VIT_PVE.restSlack < 30);
  vitals.report(seat, { n: 2, w: 0, h: 100, m: 200, f: fatigueRecoveryRate(fm), ...base }, 1000 + hour);
  assert.deepEqual(sent.filter((f) => f.t === 'vit'), [], `nothing cut: ${lines.join(' | ')}`);
  assert.deepEqual([L.hp, L.m.v, L.f.v], [100, 200, fatigueRecoveryRate(fm)]);
  // a foe beside it: no rest, and the same rise is the page's word
  room.foes.push({ dead: false, ai: { isHostile: true, feet: [1, 0, 1] } });
  vitals.report(seat, { n: 3, w: 0, h: 100, m: 0, f: 0, ...base }, 2000 + hour);
  vitals.report(seat, { n: 4, w: 0, h: 100, m: 200, f: 0, ...base }, 2000 + 2 * hour);
  assert.ok(sent.some((f) => f.cm > 0), 'cut');
  // one rest a report, however many of its checks ask
  room.foes.length = 0;
  L.credit = 0;
  vitals._rested(L, seat, 9000 - hour / 4, 9000);
  const once = L.credit;
  vitals._rested(L, seat, 9000 - hour / 4, 9000);
  assert.ok(once > 0 && L.credit === once, `credited once: ${once} then ${L.credit}`);
});

test('pools: a Welkynd Stone the page spends fills the magicka the server counts; a stone at full magicka is no use', { skip }, async () => {
  const { p, sheet } = await hero();
  const stone = welkyndStone();
  p.items.push(stone);
  sheet.items.push(structuredClone(stone));
  const { seat, report, cuts, lines, room, host } = table(p, sheet);
  room.foes.push(near());
  p.magicka = 0;
  report(10);
  useItem(stone, p.items, { entity: p });
  assert.equal(p.magicka, p.maxMagicka, 'the stone filled it');
  report(1000);
  assert.deepEqual(cuts(), [], `nothing cut: ${lines.join(' | ')}`);
  assert.equal(seat.vitals.m.v, p.maxMagicka, 'the server counts it full');
  assert.equal(itemGift(WELKYND_STONE_TEMPLATE, 80, 900).m, 80);
  host.stop();
});

test('pools: a use of a piece the room’s sheet does not hold yet is credited while the record is read again, and taken back if the read never holds it', { skip }, async () => {
  const { p, sheet } = await hero();
  const { seat, report, cuts, lines, room, host } = table(p, sheet);
  room.foes.push(near());
  const maxF = maxFatigue(p);
  // the record gains the tonic after the room read its sheet: the read again holds it
  const tonic = createRestItem(REST_ITEM.Tonic);
  p.items.push(tonic);
  const asked = [];
  seat.wear = { reread: () => asked.push(1) };
  p.fatigue = 0;
  report(10);
  useTonic(tonic, p.items, p);
  report(1000);
  assert.equal(asked.length, 1, 'the record is asked again');
  seat.sheet = { ...sheet, items: [...sheet.items, structuredClone(tonic)] };
  report(2000);
  report(20_000);
  assert.deepEqual(cuts(), [], `nothing cut: ${lines.join(' | ')}`);
  assert.equal(seat.vitals.f.v, Math.round(maxF * TONIC_FATIGUE));
  // one the read never holds gives its credit back once the wait is out
  const ghost = createRestItem(REST_ITEM.Tonic);
  p.items.push(ghost);
  useTonic(ghost, p.items, p);
  report(21_000);
  assert.deepEqual(cuts(), [], 'credited while the read is out');
  // the room's tick runs the wait out though the page says nothing new
  room.vitals.stepWaits(21_000 + WEAR_WAIT_MS + 1000);
  assert.equal(room.vitals.waiting.size, 0);
  report(21_000 + WEAR_WAIT_MS + 1500);
  assert.ok(cuts().some((f) => f.cf > 0), 'then cut');
  assert.ok(lines.some((l) => l.includes(`used an item of template ${REST_ITEM.Tonic} its record does not hold`)));
  assert.ok(Math.abs(p.fatigue - seat.vitals.f.v) < 1, 'and the page shows the server’s count');
  // a report past the wait runs it out itself, where no tick came between
  p.fatigue = 0;
  const t0 = 21_000 + WEAR_WAIT_MS + 2000;
  report(t0);
  const late = createRestItem(REST_ITEM.Tonic);
  p.items.push(late);
  useTonic(late, p.items, p);
  report(t0 + 500);
  const n = cuts().length;
  // the page has a fall to say, so it reports
  p.fatigue -= 10;
  report(t0 + 1000 + WEAR_WAIT_MS);
  assert.ok(cuts().length > n && cuts().at(-1).cf > 0, 'a report past the wait cuts it at once');
  host.stop();
});

test('pools: in a cell under all a body walked and run on the page’s own feet owes the band’s fatigue; a free or a placed batch owes none', { skip }, async () => {
  const files = loadGameFiles(ARENA2);
  const CELL = 'world:12,27';
  const HERE = [40000, 12, 90000];
  const rooms = new RoomTable({ placeOf: (key) => fieldLevel(files, key), log: () => {} });
  const sent = [];
  let now = 1000;
  const conn = { send: (f) => sent.push(f), close() {}, open: () => true };
  const seat = seatPlayer({ rooms, conn, roomKey: CELL, who: { s: 'acct', n: 'Walker' }, hello: { tok: 't', vt: 1 }, log: () => {}, clock: () => now, foes: true, vitals: 'all' });
  await seat.welcomed;
  const room = rooms.get(CELL);
  await room.foes.ready;
  const say = (frame) => seatFrame(rooms, seat, JSON.stringify(frame));
  const L = seat.vitals;
  const fm = maxFatigue(seat.sheet);
  let n = 0;
  const report = (f) => room.foes.vitals.report(seat, { n: ++n, w: L.word, h: seat.sheet.maxHealth, hm: seat.sheet.maxHealth, m: null, mm: null, f, fm, u: [], g: [], cv: null }, now);
  say({ t: 'in', f: [[0.05, 0, 0, 0, 0, 0]], p: HERE });
  room.step((now += 50));
  report(fm);
  const loss = poolBookOf(seat.sheet).loss;
  const at = (k) => Math.trunc(k * loss * FATIGUE_DRAIN_SCALE);
  /** `s` seconds of batches, each 50 ms of frames moving `fwd` with `bits`, the body going `mps` along x. */
  const go = (s, { fwd = 1, bits = 0, more = {}, mps = 3 } = {}) => {
    for (let k = 0; k < s * 20; k++) {
      const p = [seat.shadow.motor.pos[0] + mps * 0.05, HERE[1], HERE[2]];
      say({ t: 'in', f: [[0.05, 0, 0, fwd, 0, bits]], p, ...more });
      room.step((now += 50));
    }
  };
  go(ROUND_S + 0.5);
  assert.deepEqual(L.f.dues.filter((_, i) => i % 2), [at(FATIGUE_LOSS.Default)], 'a minute’s walk owes the walk’s loss');
  report(fm - at(FATIGUE_LOSS.Default));
  assert.equal(L.f.dues.length, 0, 'the page’s fall paid it');
  go(ROUND_S + 0.5, { bits: 1 });
  const owed = () => L.f.dues.filter((_, i) => i % 2).reduce((x, y) => x + y, 0);
  assert.equal(owed(), at(FATIGUE_LOSS.Running), 'a minute’s run owes the run’s');
  report(fm - at(FATIGUE_LOSS.Default) - at(FATIGUE_LOSS.Running));
  // each read inside VIT_DUE_MS of the minute it would owe, before the credit could pay it
  go(ROUND_S + 0.5, { more: { free: true } });
  assert.equal(L.f.dues.length, 0, 'a free batch owes nothing');
  go(2 * ROUND_S, { fwd: 0, mps: 0 });
  assert.equal(L.f.dues.length, 0, 'nor a body standing');
  go(ROUND_S + 0.5, { more: { anchor: true } });
  assert.equal(L.f.dues.length, 0, 'nor a placed one');
  // a walk the page never pays: past the wait, off the credit and cut
  L.f.credit = 0;
  go(ROUND_S + 0.5);
  now += VIT_DUE_MS + 500;
  room.step(now);
  go(0.05, { fwd: 0, mps: 0 });
  const cut = sent.filter((f) => f.t === 'vit' && f.cf);
  assert.ok(cut.length === 1 && cut[0].cf >= at(FATIGUE_LOSS.Default) - 1, `the unpaid walk is cut: ${JSON.stringify(cut)}`);
});
