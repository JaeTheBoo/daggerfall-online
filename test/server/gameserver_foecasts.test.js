// What the server lands of a held foe's spell its leading page tells (`fcast`, game-server/src/heldCasts.js), and of a
// rider's charge into a held foe (`charge`, game-server/src/seatCharge.js): each from what the server holds itself.
// The spell is its own copy's, spent off its magicka, paced, landed on each held foe in its sphere; the charge is the
// seat's own sheet's roll, once a foe, where the seat's trail went faster than its feet and passed the foe.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readGsAllyBlow, readGsFoeCast, readGsCharge, GS_FOE_CAST_ON_MAX } from '../../src/net/gsWire.js';
import { loadGameFiles, fieldLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { FieldBody } from '../../game-server/src/fieldBody.js';
import { SeatTrail } from '../../game-server/src/seatLag.js';
import { stockSheet } from '../../game-server/src/character.js';
import { CAST_BANK, CAST_FLOOR_S } from '../../game-server/src/spells.js';
import { CHARGE_SLACK_M, CHARGE_PACE_SLACK } from '../../game-server/src/seatCharge.js';
import { RR_TRAMPLE_REACH } from '../../src/systems/roleplayRealism/rrRidingHost.js';
import { paceOfSheet } from '../../src/systems/sheetPace.js';
import { EXPLOSION_RADIUS } from '../../src/systems/spellcast.js';
import { applySpell } from '../../src/systems/effects.js';
import { SPELL_ABSORPTION, absorbRefund, effectCastingCost } from '../../src/systems/absorption.js';
import { createGsFoeCasts } from '../../src/scenes/gsFoeCasts.js';
import { mostAbsorbed, heldDrink } from '../../game-server/src/heldAbsorb.js';
import { ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { FOE_TURNED_M } from '../../game-server/src/heldCasts.js';
import { GEM_EFFECTS } from '../../src/systems/specialGems/effectNumbers.js';
import { wearGems } from '../specialGemPieces.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CELL = 'world:12,27';
const ORC = 7;
const SHAMAN = 21;
const FIRE_STORM = 25;
const HERE = [40000, 12, 90000];

const seatAt = (pos, account) => {
  const shadow = new FieldBody({});
  shadow.push({ frames: [[0.05, 1.5, 0, 1, 0, 0]], pos: [...pos], water: null, free: false, anchor: false, turn: null, fix: 0, jumps: null, phase: null, sheathed: false });
  shadow.step(0);
  const sent = [];
  return { rid: `rid-${account}`, account, name: account, level: 7, sheet: stockSheet(), shadow, trail: new SeatTrail(), send: (f) => sent.push(f), sent };
};
const ask = (n, t, x, more = {}) => ({ n, t, p: [HERE[0] + x, HERE[1], HERE[2]], y: null, gender: 'unspecified', passive: false, led: true, ...more });
async function room() {
  const foes = new RoomFoes({ level: fieldLevel(files, CELL), log: () => {} });
  await foes.stand(5);
  return foes;
}
const tough = (f, hp = 5000) => {
  f.entity.maxHealth = f.entity.health = hp;
  return f;
};

test('gs wire: a companion’s blow names a shaft or a spell, never both; a foe’s cast names the held foes it met, or that it turned back; a charge names its foe', () => {
  const ally = { t: 'ally', i: 3, xs: 1, n: 1, m: 144, f: [1, 2, 3] };
  assert.equal(readGsAllyBlow({ ...ally, sh: 1 }).sh, true);
  assert.equal(readGsAllyBlow({ ...ally, sp: FIRE_STORM }).sp, FIRE_STORM);
  for (const bad of [{ sh: 1, sp: 1 }, { sh: 0 }, { sp: -1 }, { sp: 1.5 }]) assert.equal(readGsAllyBlow({ ...ally, ...bad }), null, JSON.stringify(bad));
  assert.deepEqual(readGsFoeCast({ t: 'fcast', i: 3, sp: FIRE_STORM, on: [4, 5] }), { i: 3, sp: FIRE_STORM, on: [4, 5] });
  assert.equal(readGsFoeCast({ t: 'fcast', i: 3, sp: FIRE_STORM, on: [], rf: 1 }).rf, 1);
  assert.equal(readGsFoeCast({ t: 'fcast', i: 3, sp: FIRE_STORM, on: [], rf: 2 }).rf, 2, 'by the Reflect gem');
  const many = Array.from({ length: GS_FOE_CAST_ON_MAX + 1 }, (_, k) => k + 10);
  assert.deepEqual(readGsFoeCast({ t: 'fcast', i: 3, sp: FIRE_STORM, ab: 1 }), { i: 3, sp: FIRE_STORM, on: [], ab: true });
  assert.deepEqual(readGsFoeCast({ t: 'fcast', i: 3, sp: FIRE_STORM, on: [4], ab: 1 }).on, [4]);
  for (const bad of [{ on: [3] }, { on: [4, 4] }, { on: [4], rf: 1 }, { on: many }, { on: [0] }, { sp: -1 }, { i: 0 }, { on: 'x' }, { rf: 3, on: [] }, { ab: 2 }, { ab: true }, { on: [], rf: 1, ab: 1 }])
    assert.equal(readGsFoeCast({ t: 'fcast', i: 3, sp: FIRE_STORM, on: [4], ...bad }), null, JSON.stringify(bad));
  assert.deepEqual(readGsCharge({ t: 'charge', i: 9 }), { i: 9 });
  for (const bad of [{ i: 0 }, { i: -1 }, { i: 1.5 }, {}]) assert.equal(readGsCharge({ t: 'charge', ...bad }), null, JSON.stringify(bad));
});

test('gs foe cast: a held ally shaman’s Fire Storm lands from the server’s copy on each held foe in its sphere, its asker’s blow; a far one, another seat’s word, a spell it lacks, an empty pool or a cast too quick land nothing', { skip }, async () => {
  const foes = await room();
  const seat = seatAt(HERE, 'acct-1');
  const other = seatAt(HERE, 'acct-2');
  const shaman = (await foes.askStand(seat, ask(1, SHAMAN, 1, { ally: true }), 1000).stood);
  const near = tough(await foes.askStand(seat, ask(2, ORC, 3), 1000).stood);
  const far = tough(await foes.askStand(seat, ask(3, ORC, 3 + EXPLOSION_RADIUS + 8), 1000).stood);
  assert.ok(shaman.entity.spells?.some((s) => s.index === FIRE_STORM), 'the server’s copy casts Fire Storm');
  const lacks = [14, 20, 29, 0, 1, 2, 3].find((sp) => !shaman.entity.spells.some((s) => s.index === sp));
  shaman.entity.magicka = shaman.entity.maxMagicka = 10_000;
  const cast = { i: shaman.i, sp: FIRE_STORM, on: [near.i, far.i] };
  assert.equal(foes.foeCast(other, cast, 1100), null, 'only the page that leads the caster says what it cast');
  assert.equal(foes.foeCast(seat, { ...cast, sp: lacks }, 1100), null, 'a spell its copy does not cast');
  // a cast may be saved against: a storm a few seconds apart comes through
  let at = 1100;
  for (let k = 0; k < 12 && near.entity.health === 5000; k++, at += 3000) assert.equal(foes.foeCast(seat, cast, at), 1, 'one held foe in its sphere');
  assert.ok(near.entity.health < 5000, 'the near orc took the storm');
  assert.equal(far.entity.health, 5000, 'the far one is outside it');
  assert.ok(shaman.entity.magicka < 10_000, 'spent off the server’s copy');
  // it is paced as a seat's casts are
  let landed = 0;
  for (let k = 0; k < CAST_BANK + 2; k++) if (foes.foeCast(seat, cast, at + 60_000) != null) landed++;
  assert.ok(landed < CAST_BANK + 2, `a bank of casts, not a flood (${landed})`);
  shaman.entity.magicka = 0;
  assert.equal(foes.foeCast(seat, cast, at + 120_000), null, 'no magicka, no cast');
  // the storm that fells a foe on the other side is its asker's kill
  shaman.entity.magicka = 10_000;
  near.entity.health = 1;
  for (let k = 0; k < 12 && !near.dead; k++) foes.foeCast(seat, cast, at + 180_000 + k * 3000);
  assert.deepEqual([near.dead, near.killedBy], [true, seat]);
  assert.ok(foes.seats.get(other).refused >= 1, 'a word refused is counted on its seat');
});

test('gs foe cast: a spell turned back lands on its caster only where the server sees a ward on the seat', { skip }, async () => {
  const foes = await room();
  const seat = seatAt(HERE, 'acct-1');
  const shaman = tough(await foes.askStand(seat, ask(1, SHAMAN, 6), 1000).stood);
  shaman.entity.magicka = 10_000;
  assert.equal(foes.foeCast(seat, { i: shaman.i, sp: FIRE_STORM, on: [], rf: 1 }, 1100), null, 'no Spell Reflection the server sees');
  assert.equal(shaman.entity.health, 5000);
});

test('gs foe cast: the Reflect gem turns a few spells in a row on its page’s word, and past them only as often as its chance', { skip }, async () => {
  const foes = await room();
  const seat = seatAt(HERE, 'acct-1');
  Object.assign(seat.sheet, { isPlayer: true, servedPlayer: true, items: [] });
  const shaman = tough(await foes.askStand(seat, ask(1, SHAMAN, 6), 1000).stood, 1_000_000);
  const turned = { i: shaman.i, sp: FIRE_STORM, on: [], rf: 2 };
  shaman.entity.magicka = shaman.entity.maxMagicka = 1_000_000;
  assert.equal(foes.foeCast(seat, turned, 1100), null, 'no Reflect gem on the seat’s record');
  wearGems(seat.sheet, 'reflect');
  let landed = 0;
  const casts = 100;
  for (let k = 1; k <= casts; k++) if (foes.foeCast(seat, turned, 60_000 + k * CAST_FLOOR_S * 1000) === 1) landed++;
  const most = 3 + Math.ceil((casts * GEM_EFFECTS.reflect.chance) / 100);
  assert.ok(landed >= 3 && landed <= most, `${landed} of ${casts}, at most ${most}`);
  assert.ok(shaman.entity.health < 1_000_000);
});

test('gs charge: a rider’s charge is the seat’s sheet’s roll, once a foe, where its trail outran its feet and passed the foe; on foot or far off it is refused', { skip }, async () => {
  const foes = await room();
  const seat = seatAt(HERE, 'acct-1');
  seat.shadow.anchored = true;
  const orc = tough(await foes.askStand(seat, ask(1, ORC, 1), 1000).stood);
  const off = tough(await foes.askStand(seat, ask(2, ORC, 40), 1000).stood);
  const foot = paceOfSheet(seat.sheet).foot;
  const run = (pace, from = 2000) => {
    for (let k = 0; k <= 8; k++) seat.trail.note(from + k * 100, [HERE[0] - 4 + (pace * k) / 10, HERE[1], HERE[2]]);
    seat.shadow.motor.pos = [HERE[0] - 4 + (pace * 8) / 10, HERE[1], HERE[2]];
  };
  run(foot * 0.9);
  assert.equal(foes.charge(seat, { i: orc.i }, 2800), null, 'no faster than its feet: no mount explains it');
  assert.equal(orc.entity.health, 5000);
  run(foot * CHARGE_PACE_SLACK * 1.4, 4000);
  assert.equal(foes.charge(seat, { i: off.i }, 4800), null, `nowhere near (${RR_TRAMPLE_REACH + CHARGE_SLACK_M} m)`);
  const dealt = foes.charge(seat, { i: orc.i }, 4800);
  assert.ok(orc.entity.health < 5000, `the charge landed (${dealt})`);
  assert.equal(orc.charged, true);
  const after = orc.entity.health;
  assert.equal(foes.charge(seat, { i: orc.i }, 4850), null, 'once a foe');
  assert.equal(orc.entity.health, after);
  assert.equal(foes.seats.get(seat).refused, 3);
});

test('gs foe cast: a held foe’s spell my Spell Absorption drank keeps what it gave back under all; unsaid it is cut; a record that cannot drink, a far seat or another’s word gains nothing', { skip }, async () => {
  const foes = new RoomFoes({ level: fieldLevel(files, CELL), log: () => {}, vitals: 'all' });
  await foes.stand(5);
  const sorcerer = { ...stockSheet().career, spellAbsorptionFlags: SPELL_ABSORPTION.Always };
  const seat = Object.assign(seatAt(HERE, 'acct-1'), { ci: 'r1', sheetFrom: 'record' });
  seat.sheet = Object.assign(stockSheet(), { career: sorcerer, level: 7, maxHealth: 100, maxMagicka: 400 });
  const other = Object.assign(seatAt(HERE, 'acct-2'), { ci: 'r2', sheetFrom: 'record' });
  foes.vitals.join(seat, { vt: true, signed: 7 }, 1000);
  const shaman = tough(await foes.askStand(seat, ask(1, SHAMAN, 6), 1000).stood);
  shaman.entity.magicka = shaman.entity.maxMagicka = 10_000;
  const storm = shaman.entity.spells.find((s) => s.index === FIRE_STORM);
  const most = absorbRefund(storm.effects.filter(Boolean).reduce((n, e) => n + effectCastingCost(e, storm.rangeType ?? 0, seat.sheet), 0));
  assert.ok(most > 0 && mostAbsorbed(storm, seat.sheet) === most, `the most the storm gives back: ${most}`);
  assert.equal(mostAbsorbed(storm, stockSheet()), 0, 'a record with no absorption drinks none');
  // every source the chain rolls, wherever its page stood, and with room for all of it
  const ofCareer = (flags, more = {}) => Object.assign(stockSheet(), { career: { ...sorcerer, spellAbsorptionFlags: flags }, level: 7, maxMagicka: 400, ...more });
  assert.equal(mostAbsorbed(storm, ofCareer(SPELL_ABSORPTION.InLight)), most, 'a career that drinks outdoors by day');
  assert.equal(mostAbsorbed(storm, ofCareer(SPELL_ABSORPTION.InDarkness)), most, 'one that drinks in the dark');
  const ring = { equipSlot: 0, enchantments: [{ type: ENCHANTMENT_TYPES.AbsorbsSpells, param: -1 }] };
  assert.equal(mostAbsorbed(storm, ofCareer(SPELL_ABSORPTION.None, { items: [ring] })), most, 'an AbsorbsSpells piece worn');
  assert.equal(mostAbsorbed(storm, ofCareer(SPELL_ABSORPTION.None, { items: [{ ...ring, equipSlot: null }] })), 0, 'one carried');
  assert.equal(mostAbsorbed(storm, ofCareer(SPELL_ABSORPTION.Always, { magicka: 400 })), most, 'the page’s pool decided what fitted');
  // the page: its player drinks the storm its own held shaman cast, and its reporter tells the server
  const sent = [];
  const later = [];
  const casts = createGsFoeCasts({ send: (f) => sent.push(f) > 0, held: (f) => f._gs != null, inRoom: (p) => p, queue: (fn) => later.push(fn) });
  const me = Object.assign(Object.create(seat.sheet), { isPlayer: true, health: 100, magicka: 20, activeEffects: [] });
  const base = { hm: 100, mm: 400, f: null, fm: null, u: [], g: [], cv: null };
  let n = 0;
  const said = (m, t) => foes.vitals.report(seat, { n: ++n, w: seat.vitals.word, h: 100, m, ...base }, t);
  said(20, 1100);
  // the bank pays none of it
  seat.vitals.m.credit = 0;
  // under the career's absorb roll (absorption.js CAREER_ABSORB_CHANCE)
  const r = applySpell(storm, shaman.entity.level, me, {}, () => 0.49, { entity: shaman.entity, sinks: {} }, { inside: false, day: true });
  assert.ok(r.absorbed > 0 && me.magicka > 20, `the page drank it: ${JSON.stringify({ r, m: me.magicka, mm: me.maxMagicka, most })}`);
  assert.equal(casts.absorbed({ _gs: shaman.i, _gsOwn: true }, storm), true);
  later.splice(0).forEach((fn) => fn());
  assert.equal(foes.foeCast(other, readGsFoeCast(sent[0]), 1150), null, 'only the page that leads the caster says it');
  assert.equal(foes.foeCast(seat, readGsFoeCast(sent[0]), 1150), 0, 'the drink lands on no held foe');
  said(me.magicka, 1200);
  assert.equal(seat.sent.filter((f) => f.t === 'vit' && f.cm).length, 0, 'what it gave back is kept');
  // the same drink unsaid: the rise past the credit is cut
  const L = seat.vitals;
  L.m.credit = 0;
  said(20, 1300);
  said(20 + most, 1400);
  const cut = seat.sent.filter((f) => f.t === 'vit' && f.cm);
  assert.ok(cut.length === 1 && cut[0].cm > 0, `unsaid, the rise is cut: ${JSON.stringify(cut)}`);
  // drunk by an area that met a held foe besides: it lands on the foe, and what it gave back is credited
  const orc = tough(await foes.askStand(seat, ask(2, ORC, 7), 1000).stood);
  L.m.credit = 0;
  assert.equal(foes.foeCast(seat, { i: shaman.i, sp: FIRE_STORM, on: [orc.i], ab: true }, 4000), 1);
  assert.equal(L.m.credit, most, 'the area’s drink credited');
  // a record that cannot drink is refused, and so is a seat beyond the spell's flight
  const credit = L.m.credit;
  seat.sheet = Object.assign(stockSheet(), { level: 7, maxHealth: 100, maxMagicka: 400 });
  assert.equal(foes.foeCast(seat, { i: shaman.i, sp: FIRE_STORM, on: [], ab: true }, 5000), null, 'no source to drink it');
  seat.sheet = Object.assign(stockSheet(), { career: sorcerer, level: 7, maxHealth: 100, maxMagicka: 400 });
  seat.shadow.motor.pos = [HERE[0] + FOE_TURNED_M + 10, HERE[1], HERE[2]];
  assert.equal(foes.foeCast(seat, { i: shaman.i, sp: FIRE_STORM, on: [], ab: true }, 8000), null, 'too far from its caster');
  assert.equal(L.m.credit, credit, 'neither credited a point');
});

test('gs foe cast: a Spell Absorption the seat cast, which the room’s own magic holds, drinks a held foe’s spell', { skip }, async () => {
  const foes = new RoomFoes({ level: fieldLevel(files, CELL), log: () => {}, vitals: 'all', foeSpells: 'server' });
  await foes.stand(5);
  const seat = Object.assign(seatAt(HERE, 'acct-1'), { ci: 'r1', sheetFrom: 'record' });
  seat.sheet = Object.assign(stockSheet(), { level: 7, maxHealth: 100, maxMagicka: 400 });
  const shaman = tough(await foes.askStand(seat, ask(1, SHAMAN, 6), 1000).stood);
  const storm = shaman.entity.spells.find((s) => s.index === FIRE_STORM);
  assert.ok(foes.spells.magic, 'the room keeps its seats’ magic');
  assert.equal(heldDrink(foes, seat, storm, 1100), 0, 'no ward, no drink');
  const ward = { name: 'Absorb', rangeType: 0, effects: [{ type: 20, subType: 255, durationBase: 60, durationMod: 0, durationPerLevel: 1, chanceBase: 30, chanceMod: 0, chancePerLevel: 1, magnitudeBaseLow: 0, magnitudeBaseHigh: 0, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1 }] };
  foes.spells.magic.selfCast(seat, ward, 7, 1200);
  const most = mostAbsorbed(storm, { ...seat.sheet, maxMagicka: 400, career: { spellAbsorptionFlags: SPELL_ABSORPTION.Always } });
  assert.ok(most > 0 && heldDrink(foes, seat, storm, 1300) === most, 'the ward the seat cast drinks it, at its most');
});
