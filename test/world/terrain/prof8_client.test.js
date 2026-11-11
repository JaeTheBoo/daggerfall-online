// PROF8 (2026-09-30, Mac: "Continue the arc"; "XP follows your rank") - FISHING'S CLIENT: the net's act (the wind and
// its throw, the wait and its clock, the tug, the haul's band and weight, a full net or a plain one, gentle acts, Esc);
// the kind in the gathering host (the cast only with a net in the net's water, its key and its ground, the plan and its
// words, Foraging's refusals, the day's schools on water and a cast landing in one, the species named, a trophy once);
// the meter; the book's day; the page; the host's wiring. bible/06-Systems/Professions-Arc.md 5.2, 30.
import { actBand } from '../../../src/net/professionLaw.js';   // AUDIT GATHER F6: the net's band on its tug
import '../../chargenDom.mjs';
import { test } from 'node:test';
import { itemArtAddress } from '../../../src/systems/itemArt/itemArtTable.js';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { createFishAct, FLY_S, WIND_HOLD_S } from '../../../src/systems/fishAct.js';
import {
  fishKind, fishPlan, haulLine, speciesOfHaul, keyRng, bearingWord, haulId, standSchools, NET_WHERE_WORDS, CAST_AHEAD_M, SCHOOL_PICTURE,
  fishFight, fishDarts,
} from '../../../src/scenes/fishHost.js';
import { parseNodeKey, haulKey, utcDayOfMs, SCHOOL_R } from '../../../src/net/nodeLaw.js';
import { FISH_ACT, tugWindow, PEARL, fishZone } from '../../../src/net/professionLaw.js';
import { setForagingHost } from '../../../src/systems/foraging/foragingInstall.js';
import { PASSIVE_FISH_SPECIES } from '../../../src/world/passiveFish.js';
import { climateToBiome } from '../../../src/world/underwater/underwaterDecorations.js';
import { createProfHud } from '../../../src/ui/professions/profHud.js';
import { accountRefusalText } from '../../../src/net/accountClient.js';
import { WORLD_MAP_TILE_DIM } from '../../../src/world/terrain/terrainTiles.js';
import { HEIGHTMAP_DIMENSION, TERRAIN_SIZE } from '../../../src/world/terrain/terrainSampler.js';
import { hostText } from '../../hostText.mjs';   // PIN MOVED (HOST-SPLIT PROFESSIONS): the world host whole

const src = (p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');
const WOODS = 231, OCEAN = 223;
/** Run an act to its end: `input(st)` the frame's keys. */
function run(act, input, max = 4000) {
  let n = 0;
  while (!act.state.done && !act.state.cancelled && n++ < max) act.tick(0.05, input(act.state));
  return act;
}
/** Wind for `s` seconds and let go. */
function throwFor(act, s) {
  for (let t = 0; t < s - 1e-9; t += 0.05) act.tick(0.05, { held: true });
  act.tick(0.05, { held: false });
}
const waitOut = (act) => { for (let n = 0; n < 4000 && !act.state.done && (act.state.phase === 'fly' || act.state.phase === 'wait'); n++) act.tick(0.05, { held: false }); };
/** An angler who follows the fish with the look and reels while the line is easy, letting go as it strains. */
const follow = (st) => ({ held: st.phase === 'haul' ? st.tension < 0.6 : false, view: { yaw: st.castYaw + (st.fishDeg ?? 0), pitch: 0 } });

// ─── THE ACT ─────────────────────────────────────────────────────────

test('PROF8 act: the wind - held, the net winds (3 m at 0.3 s to 12 m at 1.5 s); let go, it flies; a wind forgotten down is thrown at its longest; the wait its clock\'s (5-30 s, halved at the day\'s first hour, doubled in a storm)', () => {
  const a = createFishAct({ rng: () => 0.5 });
  assert.equal(a.state.phase, 'wind');
  throwFor(a, 0.9);
  assert.equal(a.state.phase, 'fly');
  assert.ok(Math.abs(a.state.throwM - 7.5) < 0.6, `about 7.5 m (${a.state.throwM})`);
  const short = createFishAct({});
  short.tick(0.05, { held: false });
  assert.deepEqual([short.state.phase, short.state.throwM], ['fly', FISH_ACT.throwMinM], 'let go at once: the shortest throw');
  const held = createFishAct({});
  for (let i = 0; i < (WIND_HOLD_S + 1) / 0.05; i++) held.tick(0.05, { held: true });
  assert.deepEqual([held.state.phase === 'wind', held.state.throwM], [false, FISH_ACT.throwMaxM], 'thrown at its longest');
  // the wait: its range, and its clock
  const waitOf = (o) => { const x = createFishAct({ rng: () => 0.5, ...o }); x.tick(0.05, { held: false }); for (let t = 0; t <= FLY_S + 0.05; t += 0.05) x.tick(0.05, {}); return x.state.waitS; };
  assert.equal(waitOf({}), 17.5);
  assert.equal(waitOf({ hour: 7 }), 8.75);
  assert.equal(waitOf({ hour: 17, storm: true }), 17.5);
  assert.equal(waitOf({ storm: true }), 35);
  assert.equal(waitOf({ rng: () => 0 }), 5);
});

test('PROF8 act: the tug - E (a new press) or attack inside 600 ms (an Angler\'s 840) hauls; missed, a plain net ("missed"); a key held down from the wind is no press', () => {
  const tug = (o, press) => {
    const a = createFishAct({ rng: () => 0.5, ...o });
    throwFor(a, 0.3);
    waitOut(a);
    assert.equal(a.state.phase, 'tug');
    let t = 0;
    while (a.state.phase === 'tug' && t < press) { a.tick(0.05, {}); t += 0.05; }
    if (a.state.phase === 'tug') a.tick(0.05, { attack: true });
    return a;
  };
  assert.equal(tug({}, 0.5).state.phase, 'haul');
  const late = tug({}, 0.7);
  assert.deepEqual([late.state.done, late.report().clean, late.report().why, late.report().tugged], [true, false, 'missed', false]);
  assert.equal(tug({ angler: true }, 0.75).state.phase, 'haul', 'an Angler\'s window is wider');
  assert.ok(Math.abs(tugWindow(true) - 0.84) < 1e-9);
  // the floats dip: the host told once (its buzz, TI2's pulse)
  let buzzed = 0;
  const b = createFishAct({ rng: () => 0.5, onTug: () => { buzzed++; } });
  throwFor(b, 0.3);
  waitOut(b);
  b.tick(0.05, {});
  assert.deepEqual([b.state.phase, buzzed], ['tug', 1]);
  assert.match(hostText('src/scenes/world.js'), /tug: \(\) => \{ if \(!getPref\('touchHaptics'\)\) return; try \{ navigator\.vibrate\?\.\(120\); \}/);
  // a press of E: the level going down, not a key held since the wind
  const e = createFishAct({ rng: () => 0.5 });
  throwFor(e, 0.3);
  for (let n = 0; n < 4000 && (e.state.phase === 'fly' || e.state.phase === 'wait'); n++) e.tick(0.05, { held: true });
  e.tick(0.05, { held: true });
  assert.equal(e.state.phase, 'tug', 'held all along: no press');
  e.tick(0.05, { held: false });
  e.tick(0.05, { held: true });
  assert.equal(e.state.phase, 'haul', 'let go and pressed again: the tug taken');
});

test('PROF8 act: the fight - a fish followed with the look and reeled while the line is easy tires and comes in clean; one never reeled fights past its time ("slow"); one reeled off its line strains it till the hook slips ("slipped"); a small fish comes straight in; a school\'s fish fights the harder; the catch zone the rank\'s', () => {
  const hooked = (o = {}) => {
    const a = createFishAct({ rng: () => 0.5, fight: 0.6, ...o });
    throwFor(a, 0.3);
    waitOut(a);
    a.tick(0.05, { attack: true, view: { yaw: 0, pitch: 0 } });
    assert.equal(a.state.phase, 'haul');
    return a;
  };
  const good = run(hooked(), follow);
  assert.deepEqual([good.report().clean, good.report().tugged, good.report().why], [true, true, null]);
  assert.ok(good.state.haulS <= FISH_ACT.haulS && good.state.stamina === 0);
  assert.ok(good.state.lineM < good.state.throwM, 'drawn in as it tired');
  const idle = run(hooked(), () => ({ held: false, view: { yaw: 0, pitch: 0 } }));
  assert.deepEqual([idle.report().clean, idle.report().why], [false, 'slow'], 'never reeled: it fights past its time');
  const away = run(hooked(), () => ({ held: true, view: { yaw: 90, pitch: 0 } }));
  assert.deepEqual([away.report().clean, away.report().why, away.report().slipped], [false, 'slipped', true], 'reeled hard off its line: the hook slips');
  assert.ok(away.state.haulS < 5, 'quickly');
  const small = hooked({ fight: 0.1 });
  assert.equal(small.state.fighting, false, 'a small fish never runs');
  run(small, () => ({ held: false }));
  assert.deepEqual([small.report().clean, small.state.haulS <= FISH_ACT.reelS + 0.1], [true, true], 'it comes straight in, the clean catch');
  const school = createFishAct({ rng: () => 0.5, fight: 0.4, schoolAt: () => 0 });
  throwFor(school, 0.3); waitOut(school); school.tick(0.05, { attack: true });
  assert.ok(Math.abs(school.state.fight - (0.4 + FISH_ACT.schoolFight)) < 1e-9, 'a school\'s fish fights the harder');
  // a jerk of the reel: a press just after letting go gives the fish its strength back
  const jerky = hooked();
  jerky.tick(0.05, { held: true, view: { yaw: jerky.state.castYaw } });
  jerky.tick(0.05, { held: false, view: { yaw: jerky.state.castYaw } });
  const before = jerky.state.stamina;
  jerky.tick(0.05, { held: true, view: { yaw: jerky.state.castYaw + 90 } });
  assert.ok(jerky.state.stamina > before && jerky.state.jerks === 1, 'snatched: the fish recovers');
  assert.equal(fishZone(0), FISH_ACT.zoneDeg);
  assert.equal(fishZone(100), FISH_ACT.zoneMaster);
  assert.ok(Math.abs(createFishAct({ rank: 100, band: 1.3 }).state.zone - FISH_ACT.zoneMaster * 1.3) < 1e-9, 'an attribute band\'s widening on top');
});

test('PROF8 act: the wait - the float nibbled now and then; a strike before the bite scares the fish off, and the wait runs spookS longer, never shorter', () => {
  let seen = 0;
  const a = createFishAct({ rng: () => 0.9 });
  throwFor(a, 0.3);
  for (let n = 0; n < 2000 && a.state.phase !== 'tug'; n++) { a.tick(0.05, { held: false }); if (a.state.nibble > 0.5) seen++; }
  assert.ok(seen > 0, 'a nibble dipped the float');
  const b = createFishAct({ rng: () => 0.5 });
  throwFor(b, 0.3);
  for (let n = 0; n < 30; n++) b.tick(0.05, { held: false });
  assert.equal(b.state.phase, 'wait');
  b.tick(0.05, { attack: true });
  assert.deepEqual([b.state.phase, b.state.spooks], ['wait', 1], 'struck at nothing: still waiting');
  assert.ok(b.state.waitS >= FISH_ACT.spookS + FISH_ACT.waitMinS, 'the wait over again, the longer');
  for (const roll of [0.05, 0.5, 0.95]) {
    let r = roll;
    const c = createFishAct({ rng: () => ((r = (r + 0.37) % 1)) });
    throwFor(c, 0.3);
    for (let n = 0; n < 100 && c.state.phase !== 'wait'; n++) c.tick(0.05, { held: false });
    c.tick(0.05, { held: false });
    const left = c.state.waitLeft;
    c.tick(0.05, { attack: true });
    assert.ok(Math.abs(c.state.waitLeft - (left - 0.05 + FISH_ACT.spookS)) < 1e-9, `a strike lengthens what is left by spookS (${left} -> ${c.state.waitLeft})`);
    assert.equal(c.state.nibble, 0, 'and the nibble it struck at is gone');
  }
});

test('PROF8 act: a tired fish comes in from where it tired, never jumping back out; the wind\'s let-go is no snatch of the reel', () => {
  const a = createFishAct({ rng: () => 0.2, fight: 0.5 });
  throwFor(a, 1.5);
  for (let n = 0; n < 4000 && a.state.phase !== 'tug'; n++) a.tick(0.05, {});
  a.tick(0.02, { attack: true });
  assert.equal(a.state.fighting, true);
  let lineM = a.state.lineM, deg = Math.abs(a.state.fishDeg);
  let reeled = false, from = null;
  for (let n = 0; n < 2000 && !a.state.done; n++) {
    const wasFighting = a.state.fighting;
    a.tick(1 / 60, { held: true, view: { yaw: a.state.castYaw + a.state.fishDeg, pitch: 0 } });
    assert.ok(a.state.lineM <= lineM + 1e-9, `the line only ever comes in (${lineM} -> ${a.state.lineM})`);
    if (!wasFighting) {
      reeled = true;
      from ??= deg;   // where its bearing was as the reel-in began
      assert.ok(Math.abs(a.state.fishDeg) <= deg + 1e-9, 'its bearing eases onto the line');
      const most = (from * (1 / 60)) / a.state.reelOf + 1e-6;   // an even ease over the reel-in, never a snap
      if (!a.state.done) assert.ok(deg - Math.abs(a.state.fishDeg) <= most, `never snapping onto it (${deg} -> ${a.state.fishDeg})`);
    }
    lineM = a.state.lineM;
    deg = Math.abs(a.state.fishDeg);
  }
  assert.equal(reeled, true, 'it tired and was reeled in');
  assert.deepEqual([a.state.done, a.state.clean, a.state.jerks], [true, true, 0], 'clean, and no reel snatched by the wind');
});

test('PROF8 act: gentle acts - no moment, a plain net after the wait; Esc - nothing, no report; the school the cast landed in, in the report', () => {
  const g = createFishAct({ gentle: true, rng: () => 0 });
  throwFor(g, 0.3);
  waitOut(g);
  assert.deepEqual([g.state.done, g.report().clean], [true, false]);
  const c = createFishAct({});
  throwFor(c, 0.3);
  c.cancel();
  assert.equal(c.report(), null);
  const s = createFishAct({ rng: () => 0.5, schoolAt: (m) => (m > 10 ? 1 : null) });
  throwFor(s, 2);
  const near = createFishAct({ rng: () => 0.5, schoolAt: (m) => (m > 10 ? 1 : null) });
  throwFor(near, 0.3);
  assert.deepEqual([s.state.school, near.state.school], [1, null]);
  waitOut(s); s.tick(0.05, { attack: true }); run(s, follow);
  assert.equal(s.report().school, 1);
  waitOut(near); near.tick(0.05, { attack: true }); run(near, follow);
  assert.equal('school' in near.report(), false);
});

// ─── THE KIND ────────────────────────────────────────────────────────

test('PROF8 plan and words: cast the net, or what it needs - the ground\'s refusal, the Stores\' room (CAP-OFF: never the account\'s forty); a school near said; the goods\' line names the species, as Raw Fish, with a Pearl and the scales; the refusal\'s words', () => {
  const base = { taken: false, counting: false, hauls: 3, rank: 12, storesFull: false };
  assert.deepEqual(fishPlan(base), { harvest: 'fish', verb: 'Cast the line', rest: 'Fishing 12', ready: true });
  assert.equal(fishPlan({ ...base, school: 'a school rises 14 m north' }).rest, 'Fishing 12 - a school rises 14 m north');
  // PIN MOVED (ANY-HOUR, 2026-10-01, Mac: "Remove the time limit for professions. Should be available at any time"): the
  // ground's words were the daylight's too ("the fish bite by daylight (07:00-17:59)"); now a settlement's
  assert.deepEqual(fishPlan({ ...base, where: NET_WHERE_WORDS.town }), { harvest: 'fish', verb: 'Cast the line', rest: 'not in a settlement', ready: false });
  assert.equal(NET_WHERE_WORDS.daylight, undefined, 'no hour has words');
  // PIN MOVED (CAP-OFF, 2026-10-07 - Mac: "Remove the cap on life skills"): forty hauls said 'Fishing 12 - 40 of 40 hauls today'
  assert.deepEqual(fishPlan({ ...base, hauls: 400, cap: 40 }), fishPlan(base), 'a day past the old forty: the cast as ready');
  assert.equal(fishPlan({ ...base, storesFull: true }).ready, false);
  assert.equal(fishPlan({ ...base, counting: true }).rest, 'being counted');
  const bass = PASSIVE_FISH_SPECIES.find((s) => s.templateIndex === 9002);
  assert.equal(haulLine({ qty: 2, gem: PEARL.key, extra: 'hide:slaughterfish', extraQty: 1 }, bass), '+2 Largemouth Bass, as Raw Fish, a Pearl and Slaughterfish Scales to your Stores', '5.2\'s toast: "+2 Largemouth Bass, as Raw Fish"');
  assert.equal(haulLine({ qty: 1 }, bass), '+1 Largemouth Bass, as Raw Fish to your Stores');
  assert.equal(haulLine({ qty: 2 }, null), '+2 Raw Fish to your Stores');
  // PIN MOVED (CAP-OFF, 2026-10-07 - Mac: "Remove the cap on life skills"): the service says it no more - kept, without its forty, for one not yet redeployed
  assert.match(accountRefusalText('prof-fish-cap'), /^Your account has hauled all the nets a day allows, across your characters\./);
  assert.equal(bearingWord(0, 10), 'north');
  assert.equal(bearingWord(10, 0), 'east');
  assert.equal(bearingWord(-7, -7), 'south-west');
  assert.match(haulId(() => 0.99), /^f{12}$/);
});

test('PROF8 species: Deep Waters\' own for the pixel\'s water - drawn from the haul\'s key, so every answer names the same fish; the sea\'s fish at sea, a lake\'s in the Woodlands', () => {
  const k = haulKey({ x: 300, y: 200, day: 20724, id: '0123456789ab' });
  assert.equal(speciesOfHaul(k, WOODS), speciesOfHaul(k, WOODS), 'the same key, the same fish');
  const r = keyRng('abc');
  assert.equal(keyRng('abc')(), r());
  const drawn = (climate) => new Set(Array.from({ length: 300 }, (_, i) => speciesOfHaul(haulKey({ x: 1, y: 1, day: 1, id: i.toString(16).padStart(12, '0') }), climate).templateIndex));
  const woods = drawn(WOODS), sea = drawn(OCEAN);
  const lives = (climate) => (t) => (PASSIVE_FISH_SPECIES.find((s) => s.templateIndex === t).biomes & climateToBiome(climate)) !== 0;
  assert.ok([...woods].every(lives(WOODS)), `a Woodlands haul: its waters' fish (${[...woods]})`);
  assert.ok([...sea].every(lives(OCEAN)), `a sea haul: the sea's (${[...sea]})`);
  assert.ok(woods.has(9002) || woods.has(9004), 'the bass or the carp');
  assert.ok(!sea.has(9002), 'no bass at sea');
});

/** A fake book: the day, the taken, the Stores. */
function fakeBook(o = {}) {
  const taken = new Set();
  return {
    state: { open: true, hauls: 0, caps: { stores: 5000 }, ...o },
    taken: (k) => taken.has(k), counting: () => false, held: () => 0, _take: (k) => taken.add(k),
  };
}
/** Foraging's world as the net reads it. */
const world = (o = {}) => ({
  inside: false, insideDungeon: false, insideCastle: false, locationType: 0xffff, inLocationRect: false, hour: 12, climate: WOODS,
  region: 17, enemiesNear: false, carriedWeight: 0, maxEncumbrance: 100, swimming: true, exteriorWater: 'Swimming', ...o,
});
const NET = { templateIndex: 1603, currentCondition: 50 };

test('PROF8 kind: the cast stands ahead of the look only with a Fishing-Net in the pack and the player in the net\'s water, never underground; its key the pixel\'s and the day\'s, a new one once its haul is asked', () => {
  let w = world();
  const prev = setForagingHost({ world: () => w, entity: () => null });
  try {
    const book = fakeBook();
    let r = 0;
    const host = { pixel: () => ({ x: 300, y: 200 }), ground: () => ({ climate: WOODS, region: 17 }), eye: () => ({ pos: [0, 1.6, 0], dir: [0, 0, 1] }), feet: () => [0, 0, 0], hour: () => 12, storm: () => false, climateAt: () => WOODS, trophy: () => true, day: () => 20724, rand: () => ((r++ % 13) + 0.5) / 16 };
    const k = fishKind({ book, host });
    const entity = { items: [NET] };
    const [cast] = k.looseNodesOf({ entity, dungeon: false });
    assert.ok(cast, 'a net, in water: a cast');
    assert.deepEqual(parseNodeKey(cast.key), { kind: 'haul', x: 300, y: 200, day: 20724, id: '0123456789ab' });
    assert.deepEqual(cast.at(), [0, 1.6, CAST_AHEAD_M], 'just ahead of the look, where it crosses there (PIN MOVED, CAST-LOOK: it stood 0.6 m under the eye whatever the look)');
    assert.equal(k.looseNodesOf({ entity, dungeon: false })[0].key, cast.key, 'the same cast until its haul');
    book._take(cast.key);
    assert.notEqual(k.looseNodesOf({ entity, dungeon: false })[0].key, cast.key, 'asked: a new one');
    assert.equal(k.gone(cast), true);
    assert.deepEqual(k.looseNodesOf({ entity: { items: [] }, dungeon: false }), [], 'no net');
    assert.deepEqual(k.looseNodesOf({ entity: { items: [{ ...NET, currentCondition: 0 }] }, dungeon: false }), [], 'a broken net');
    assert.deepEqual(k.looseNodesOf({ entity, dungeon: true }), [], 'never underground');
    w = world({ swimming: false, exteriorWater: 'None' });
    assert.deepEqual(k.looseNodesOf({ entity, dungeon: false }), [], 'on dry land');
    w = world({ swimming: false, exteriorWater: 'None', climate: OCEAN });
    assert.equal(k.looseNodesOf({ entity, dungeon: false }).length, 1, 'at sea (a boat, a pier - the Ocean\'s climate), as the net reads it');
  } finally { setForagingHost(prev); }
});

test('PROF8 kind: the plan (the page\'s rank, the ground\'s words - CAP-OFF: no account\'s day), the start (Foraging\'s own refusal first; the act, its ground asked with it), the chip, the notes', () => {
  let w = world();
  const prev = setForagingHost({ world: () => w, entity: () => null });
  try {
    const book = fakeBook({ hauls: 5 });
    const host = { pixel: () => ({ x: 300, y: 200 }), ground: () => ({ climate: WOODS, region: 17 }), eye: () => ({ pos: [0, 1.6, 0], dir: [0, 0, 1] }), feet: () => [0, 0, 0], hour: () => 12, storm: () => false, climateAt: () => WOODS, trophy: () => true, day: () => 20724 };
    const k = fishKind({ book, host });
    const entity = { items: [NET], stats: {} };
    const [cast] = k.looseNodesOf({ entity, dungeon: false });
    const rank = () => 7;
    const specs = () => ({ 50: 'angler', 100: null });
    const plan = k.plan(cast, { rank, keyLabel: () => 'E' });
    assert.deepEqual([plan.verb, plan.rest, plan.ready, plan.profession], ['Cast the line', 'Fishing 7', true, 'fishing']);
    // PIN MOVED (ANY-HOUR): 21:00 put the daylight's words on the prompt; now the net is cast by night
    w = world({ hour: 21 });
    assert.deepEqual([k.plan(cast, { rank, keyLabel: () => 'E' }).rest, k.plan(cast, { rank, keyLabel: () => 'E' }).ready], ['Fishing 7', true], 'by night as by day');
    assert.equal(k.start(cast, plan, { entity, rank, specs, keyLabel: () => 'E' }).act?.state.kind, 'fish', 'and started');
    w = world({ enemiesNear: true });
    assert.deepEqual(k.start(cast, plan, { entity, rank, specs, keyLabel: () => 'E' }), { refused: 'You cannot fish with enemies nearby!' }, 'Foraging\'s own line');
    w = world();
    const a = k.start(cast, plan, { entity, rank, specs, keyLabel: () => 'E' });
    assert.equal(a.act.state.kind, 'fish');
    assert.ok(Math.abs(a.act.state.tugS - tugWindow(true) * actBand(0)) < 1e-9, 'an Angler\'s tug - PIN MOVED (AUDIT GATHER F6): at the net\'s attribute band, FORAGE0 14.5\'s "600 ms x the band" (a character of no stats the lowest, x0.85)');
    assert.deepEqual([a.harvest, a.profession, a.label, a.ask], ['fish', 'fishing', 'E', { climate: WOODS, region: 17 }]);
    const species = speciesOfHaul(cast.key, WOODS);
    assert.ok(species, 'the haul names its fish');
    assert.equal(a.act.state.fight, fishFight(species), 'the fish that bites fights as its kind does');
    assert.equal(a.tool, NET);
    assert.deepEqual(k.tally(), { n: 5 });   // PIN MOVED (CAP-OFF): the account's day against no cap - it was { n: 5, cap: 40 }
    assert.equal(k.actNote({ clean: true }), ' (a fine catch)');
    assert.equal(k.actNote({ clean: false, why: 'missed' }), ' (the bite was missed: a plain haul)');
    assert.equal(k.actNote({ clean: false, why: 'slipped' }), ' (it threw the hook: a plain haul)');
    assert.equal(k.title(), 'Angler');
  } finally { setForagingHost(prev); }
});

test('PROF8 schools: the day\'s two stood on water (none on dry ground), their flats the fish\'s own and never a target; the prompt says one near; a cast that lands within SCHOOL_R of one is its haul', () => {
  const samples = new Float32Array(HEIGHTMAP_DIMENSION * HEIGHTMAP_DIMENSION);
  const water = new Uint8Array(WORLD_MAP_TILE_DIM * WORLD_MAP_TILE_DIM);   // tile 0: water
  const land = new Uint8Array(WORLD_MAP_TILE_DIM * WORLD_MAP_TILE_DIM).fill(2);
  const stood = standSchools({ px: 300, py: 200, day: 20724, samples, tilemap: water });
  assert.deepEqual(stood.map((s) => s.k), [0, 1]);
  assert.ok(stood.every((s) => s.school && s.local[0] >= 0 && s.local[0] <= TERRAIN_SIZE && s.local[2] >= 0 && s.local[2] <= TERRAIN_SIZE));
  assert.deepEqual(standSchools({ px: 300, py: 200, day: 20724, samples, tilemap: land }), [], 'no water, no school');
  let w = world();
  const prev = setForagingHost({ world: () => w, entity: () => null });
  try {
    const s0 = stood[0];
    let eye = { pos: [s0.local[0] - 8, 1.6, s0.local[2]], dir: [1, 0, 0] };
    const host = { pixel: () => ({ x: 300, y: 200 }), ground: () => ({ climate: WOODS, region: 17 }), eye: () => eye, feet: () => eye.pos, hour: () => 12, storm: () => false, climateAt: () => WOODS, trophy: () => true, day: () => 20724 };
    const book = fakeBook();
    const k = fishKind({ book, host });
    const entry = { px: 300, py: 200, samples, tilemap: water };
    const nodes = k.nodesOf({ entry, px: 300, py: 200, day: 20724 });
    k.stood(entry, nodes);
    k.frame(0, { feet: eye.pos, translation: (e) => (e === entry ? [0, 0, 0] : null) });
    assert.ok(nodes.every((n) => k.gone(n)), 'never a target');
    const [flat] = k.goneFlatsOf(nodes[0], entry);
    assert.deepEqual([flat.archive, flat.record, flat.centers.length], [...Object.values(itemArtAddress(1605)), 3], 'the Fish item\'s own picture, three on the water');
    const fish = JSON.parse(src('vendor/foraging/ItemTemplates.json')).find((t) => t.index === 1605);
    assert.deepEqual([fish.worldTextureArchive, fish.worldTextureRecord], [...SCHOOL_PICTURE], 'Foraging\'s Fish, DFU\'s own picture');
    const [cast] = k.looseNodesOf({ entity: { items: [NET] }, dungeon: false });
    assert.match(k.plan(cast, { rank: () => 0, keyLabel: () => 'E' }).rest, /^Fishing 0 - a school rises 8 m east$/);
    const start = () => k.start(cast, { harvest: 'fish' }, { entity: { items: [NET] }, rank: () => 0, specs: () => ({ 50: null, 100: null }), keyLabel: () => 'E' });
    const on = start().act;
    throwFor(on, 0.9);   // about 7.5 m: onto it
    assert.equal(on.state.school, s0.k);
    eye = { pos: [s0.local[0] - 8, 1.6, s0.local[2]], dir: [-1, 0, 0] };
    const away = start().act;
    throwFor(away, 0.9);
    assert.equal(away.state.school, null, 'thrown the other way');
    assert.ok(SCHOOL_R >= 10);
  } finally { setForagingHost(prev); }
});

test('PROF8 answers: the goods\' line the kind\'s (the species named), and a trophy - the species\' own item into the pack ONCE, however many answers say it', () => {
  const minted = [];
  const book = fakeBook();
  const host = { pixel: () => ({ x: 300, y: 200 }), ground: () => ({ climate: WOODS, region: 17 }), eye: () => ({ pos: [0, 0, 0], dir: [0, 0, 1] }), feet: () => [0, 0, 0], hour: () => 12, storm: () => false, climateAt: () => WOODS, trophy: (s) => { minted.push(s.templateIndex); return true; }, day: () => 20724 };
  const k = fishKind({ book, host });
  const node = haulKey({ x: 300, y: 200, day: 20724, id: 'abcdefabcdef' });
  const species = speciesOfHaul(node, WOODS);
  assert.equal(k.storesLine({ node, qty: 2 }), haulLine({ qty: 2 }, species));
  const said = [];
  k.answered({ node, qty: 1, trophy: true }, (t) => said.push(t));
  k.answered({ node, qty: 1, trophy: true, repeat: true }, (t) => said.push(t));
  k.answered({ node: haulKey({ x: 300, y: 200, day: 20724, id: '000000000001' }), qty: 1 }, (t) => said.push(t));
  assert.deepEqual(minted, [species.templateIndex]);
  assert.deepEqual(said, [`A trophy ${species.itemName}. It is in your pack.`]);
  // the host hooks read them
  const gh = src('src/scenes/gatherHost.js');
  assert.match(gh, /hud\.toast\(k\?\.storesLine \? k\.storesLine\(d\) : storesLine\(d\), \{ keep: true \}\);/);
  assert.match(gh, /try \{ k\?\.answered\?\.\(d, \(t\) => hud\.toast\(t\), \{ hauled, entity: deps\.entity\?\.\(\) \?\? null \}\); \}/);   // HAUL-CARDS (PIN MOVED): whether its card said the goods; PIN MOVED (HUNTERS-MARK): and whose pack a trophy goes to
  assert.match(gh, /if \(!n \|\| n\.kind === 'body' \|\| n\.kind === 'haul'\) return;/);
});

// ─── THE METER, THE BOOK, THE PAGE, THE HOST ─────────────────────────

test('PROF8 meter: each phase its words - the wind (the cast it makes), the wait (over a school), the bite flashed, the fight\'s zone, fish and strain', () => {
  const hud = createProfHud();
  const meter = () => document.body.querySelector('.prof-meter');
  const a = createFishAct({ rng: () => 0.5, schoolAt: () => 0, fight: 0.7 });
  hud.setMeter(a, 'E');
  assert.match(meter().textContent, /hold E to draw the rod back, let go to cast \(3 m\)/);
  throwFor(a, 0.3);
  for (let i = 0; i < 13; i++) a.tick(0.05, {});
  hud.setMeter(a, 'E');
  assert.match(meter().textContent, /waiting for a bite, over a school/);
  waitOut(a);
  hud.setMeter(a, 'E');
  assert.match(meter().textContent, /a bite! Strike now \(E\)/);
  assert.ok(meter().className.split(' ').includes('fish-tug'), 'the bite flashed, on the panel whole');
  a.tick(0.05, { attack: true, view: { yaw: 0, pitch: 0 } });
  a.tick(0.05, { held: true, view: { yaw: 0, pitch: 0 } });
  hud.setMeter(a, 'E');
  assert.match(meter().textContent, /keep the fish in your sights and hold E to reel/);
  assert.ok(meter().querySelector('.prof-fishzone') && meter().querySelector('.prof-fish') && meter().querySelector('.prof-strain'));
  hud.setMeter(null);
});

test('PROF8 book, page, words and wiring: the book keeps the account\'s hauls (the state\'s, an answer\'s - CAP-OFF: no refusal\'s forty); the page practises Fishing and says its day and how; the host builds the kind over its world', () => {
  const pb = src('src/net/profBook.js');
  assert.match(pb, /applyHauls\(data\?\.hauls\);/);
  assert.match(pb, /applyHauls\(r\.data\?\.hauls\);/);
  assert.doesNotMatch(pb, /'prof-fish-cap'/, 'no forty to learn');   // PIN MOVED (CAP-OFF, 2026-10-07 - Mac: "Remove the cap on life skills")
  const pp = src('src/ui/professions/profPages.js');
  assert.match(pp, /const PRACTISED = Object\.freeze\(\['herbalism', 'mining', 'hunting', 'fishing',/);
  assert.match(pp, /t\('prof\.page\.today\.hauls', 'Today: \{hauls, plural, one \{# haul\} other \{# hauls\}\} \(shared by all your characters\)', \{ hauls \}\)/);   // PIN MOVED (CAP-OFF, 2026-10-07 - Mac: "Remove the cap on life skills"): 'of forty'; PIN MOVED (L10N4): the line through t(), its plural ICU's
  const w = hostText('src/scenes/world.js');
  assert.match(w, /fishKind\(\{ book: profBook, host: \{/);
  assert.match(w, /storm: \(\) => currentWeather\(\) === 'thunder',/);
  assert.match(w, /const item = createFishItem\(species\);\n\s+if \(!item\) return false;\n\s+addItem\(\(playerEntity\.items \?\?= \[\]\), item\);/);
  assert.doesNotMatch(src('server-account/src/index.js'), /'prof-fish-cap':/);   // PIN MOVED (CAP-OFF, 2026-10-07 - Mac: "Remove the cap on life skills"): a status for a refusal said no more
  assert.equal(utcDayOfMs(86_400_000 * 3 + 5), 3);
});

const near = (a, b, eps = 1e-9) => Math.abs(a - b) <= eps;

test('PROF8 act: the fight\'s own rules - let go, the line eases and the fish gets its strength back; it darts across the water and rests; a dart strains even a line held on the fish; the look\'s bearing wraps at the back of the turn', () => {
  const hooked = (o = {}) => {
    const a = createFishAct({ rng: () => 0.2, fight: 0.8, ...o });
    throwFor(a, 0.6);
    for (let n = 0; n < 4000 && a.state.phase !== 'tug'; n++) a.tick(0.05, {});
    a.tick(0.02, { attack: true });
    assert.equal(a.state.fighting, true);
    return a;
  };
  const a = hooked();
  for (let n = 0; n < 20; n++) a.tick(0.05, { held: true, view: { yaw: a.state.castYaw + 60, pitch: 0 } });   // off the fish: strained
  const strained = a.state.tension, weak = a.state.stamina;
  a.state.stamina = 0.5;
  a.tick(0.25, { held: false });
  assert.ok(a.state.tension < strained, 'let go: the line eases');
  assert.ok(near(a.state.stamina, 0.5 + FISH_ACT.recover * 0.25), 'and the fish gets its strength back');
  assert.ok(weak <= 1);
  // it darts and rests, by its kind: its bearing moves away from where it was hooked
  const b = hooked();
  const seen = new Set();
  let run = 0;
  for (let n = 0; n < 200 && !b.state.done; n++) {
    const was = b.state.fishDeg;
    b.tick(0.05, { held: false });
    seen.add(b.state.darting);
    run = Math.max(run, Math.abs(b.state.fishDeg - was));
  }
  assert.deepEqual([...seen].sort(), [false, true], 'darting and resting');
  assert.ok(run > 0.5, `a dart crosses the water far faster than a rest drifts (${run} degrees a frame at most)`);
  assert.ok(Math.abs(b.state.fishDeg) > 1, `it ran across the water (${b.state.fishDeg})`);
  assert.ok(Math.abs(b.state.fishDeg) <= FISH_ACT.spreadDeg);
  // a dart strains a held line even with the fish in the zone; a rest eases it
  const c = hooked();
  c.state.darting = true; c.state.fishTo = c.state.fishDeg + 20; c.state.tension = 0.2;
  c.tick(0.1, { held: true, view: { yaw: c.state.castYaw + c.state.fishDeg, pitch: 0 } });
  assert.equal(c.state.onFish, true);
  assert.ok(c.state.tension > 0.2, 'a dart strains it');
  c.state.darting = false; c.state.rest = 99;
  const was = c.state.tension;
  c.tick(0.1, { held: true, view: { yaw: c.state.castYaw + c.state.fishDeg, pitch: 0 } });
  assert.ok(c.state.tension < was, 'a rest on the fish eases it');
  // cast facing behind the turn's seam: the look at -179 is two degrees from a cast at 179, never 358
  const d = createFishAct({ rng: () => 0.2, fight: 0.8 });
  for (let n = 0; n < 12; n++) d.tick(0.05, { held: true, view: { yaw: 179, pitch: 0 } });
  d.tick(0.05, { held: false, view: { yaw: 179, pitch: 0 } });
  for (let n = 0; n < 4000 && d.state.phase !== 'tug'; n++) d.tick(0.05, {});
  d.tick(0.02, { attack: true });
  d.state.fishDeg = 2; d.state.darting = false; d.state.rest = 99;
  d.tick(0.01, { held: true, view: { yaw: -179, pitch: 0 } });
  assert.ok(near(d.state.look, 2, 1e-6), `the look ${d.state.look} degrees off the cast`);
  assert.equal(d.state.onFish, true, 'on the fish across the seam');
});

test('PROF8 the fish\'s fight: a small common fish next to nothing, a big or a rare one the hardest; never past 0 to 1; with no species, a middling fight; its darts its kind\'s rests and speed', () => {
  const fry = { billboardHeight: 0.4, minHeightMultiplier: 1, maxHeightMultiplier: 1, spawnWeight: 10 };
  const bass = { billboardHeight: 1, minHeightMultiplier: 0.9, maxHeightMultiplier: 1.3, spawnWeight: 6 };
  const pike = { billboardHeight: 2, minHeightMultiplier: 1, maxHeightMultiplier: 1.4, spawnWeight: 2 };
  assert.ok(fishFight(fry) < FISH_ACT.smallFight, 'small fry come straight in');
  assert.ok(fishFight(fry) < fishFight(bass) && fishFight(bass) < fishFight(pike), 'bigger and rarer, harder');
  assert.ok(fishFight(pike) <= 1 && fishFight({ billboardHeight: 9, minHeightMultiplier: 3, maxHeightMultiplier: 3, spawnWeight: -5 }) === 1);
  assert.equal(fishFight(null), 0.5);
  assert.deepEqual(fishDarts({ fleeDartHoldMin: 0.5, fleeDartHoldMax: 1, fleeSpeedMultiplier: 1.6 }), { hold: [0.5, 1], speed: 1.6 });
  assert.deepEqual(fishDarts(null), { hold: [1.4, 2.6], speed: 1 }, 'a kind that names none: its own pace');
  for (const s of PASSIVE_FISH_SPECIES) {
    const f = fishFight(s);
    assert.ok(f >= 0 && f <= 1, `${s.name ?? '?'}: ${f}`);
  }
});

test('PROF8 act: the wind\'s let-go is on the cast\'s old clock - a short dawn wait and the reel\'s first press in the fight is never a snatch that hands the fish its strength', () => {
  const a = createFishAct({ rng: () => 0, hour: 7, fight: 0.8 });
  for (let t = 0; t < 3 - 1e-9; t += 0.05) a.tick(0.05, { held: true });
  a.tick(0.05, { held: false });   // let go at the wind's three seconds
  for (let n = 0; n < 400 && a.state.phase !== 'tug'; n++) a.tick(0.05, {});
  a.tick(0.01, { attack: true });
  assert.equal(a.state.fighting, true);
  assert.ok(a.state.t < 3.3, `the fight begun inside the old let-go's reach (${a.state.t})`);
  a.tick(0.01, { held: true, view: { yaw: a.state.castYaw + a.state.fishDeg, pitch: 0 } });
  assert.equal(a.state.jerks, 0, 'the reel taken up: no snatch');
});
