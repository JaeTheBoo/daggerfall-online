// The placed people in the forge's own art, by rule: a person's role is their faction's, their race their place's
// (the Bay's region, or past it one of the place's own people), their clothes their role's by their seed, their pose
// their picture's; a look's picture is taken the first time it is drawn, once the studio holds every strip of it.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { setStandingFactions, standingKind, standingLook, standingArchive, standingDoor, standingHairOf, _resetStanding, POSE_FRAMES }
  from '../../../src/systems/studioArt/forgeStanding.js';
import { FORGE_PEOPLE_ARCHIVE, isForgePeopleArchive, setForgePeopleDoor, standingFactionsReady, _resetFactionsWait }
  from '../../../src/systems/studioArt/forgePeopleIds.js';
import { layerPath, layersOf } from '../../../src/systems/studioArt/forgeLayers.js';
import { drawnFlat } from '../../../src/characters/nudeFlats.js';
import { setFolkPlace, folkOfRegion } from '../../../src/characters/provinceFolk.js';
import { REGION_RACES } from '../../../src/formats/mapsTables.js';
import { FACTION_TYPES, GUILD_GROUPS } from '../../../src/formats/factionFile.js';
import { pseudoArchiveOwner } from '../../../src/world/eliteGates/pseudoArchives.js';
import { setPlayerReplacements } from '../../../src/systems/textureReplacement.js';

const KNIGHTS = 7, TEMPLE = 8, PRINCE = 9;
const FACTIONS = new Map([
  [0, null],
  [KNIGHTS, { id: KNIGHTS, type: FACTION_TYPES.KnightlyGuard, ggroup: GUILD_GROUPS.KnightlyOrder, sgroup: 0, race: -1 }],
  [TEMPLE, { id: TEMPLE, type: FACTION_TYPES.Temple, ggroup: 0, sgroup: 0, race: -1 }],
  [PRINCE, { id: PRINCE, type: FACTION_TYPES.Daedra, ggroup: 0, sgroup: 0, race: -1 }],
]);
/** A placed person: born as `archive` `record`, of `factionID`, a woman by `female`, at a raw place. */
const person = (archive, record, factionID = 0, female = false, x = 100) =>
  ({ textureArchive: archive, textureRecord: record, factionID, flags: female ? 32 : 0, rawX: x, rawY: 0, rawZ: 7 });
/** The world's doors: every place in region `region`. */
const placeIn = (region) => setFolkPlace(() => ({ x: 10, y: 10 }), () => region);

test('FPE1: a person\'s role is their faction\'s, their race their place\'s - the Bay\'s region, past it its own people', () => {
  setStandingFactions(FACTIONS);
  const bay = REGION_RACES.findIndex((r) => r === 1);   // a Redguard region of the Bay
  placeIn(bay);
  const k = standingKind(person(182, 1));
  assert.deepEqual([k.role, k.race, k.female, k.child], ['commoner', 'redguard', false, false]);
  assert.equal(standingKind(person(182, 1, KNIGHTS)).role, 'knight');
  assert.equal(standingKind(person(182, 1, TEMPLE)).role, 'priest');
  assert.equal(standingKind(person(182, 1, PRINCE)), null, 'no mortal: their own picture');
  assert.equal(standingKind(person(175, 1)), null, 'the Princes keep theirs');
  assert.equal(standingKind(person(182, 43)).child, true, 'a child\'s picture is a child');
  const skyrim = [...Array(71).keys()].find((r) => folkOfRegion(r)?.[0][0] === 'Nord');
  placeIn(skyrim);   // past the Bay: Skyrim's own people, most of them Nords
  const races = new Set([...Array(200).keys()].map((i) => standingKind(person(182, 1, 0, false, i)).race));
  assert.ok(races.has('nord') && races.size > 1, `Skyrim's people: ${[...races]}`);
  const elsweyr = [...Array(71).keys()].find((r) => folkOfRegion(r)?.[0][0] === 'Khajiit');
  placeIn(elsweyr);
  assert.ok([...Array(50).keys()].some((i) => standingKind(person(182, 1, 0, true, i)).race === 'khajiit'));
  setFolkPlace(null, null);
  setStandingFactions(null);
  assert.equal(standingKind(person(182, 1)), null, 'none before the faction table');
});

test('FPE2: the look by rule - a knight in the knights\' plate, a mage with a staff, a picture\'s pose and props', () => {
  setStandingFactions(FACTIONS);
  const knight = standingLook(standingKind(person(334, 15, KNIGHTS)), LOOKS.people[334]?.[15], LOOKS);
  for (const piece of ['helm_knights', 'cuirass_knights', 'gauntlets_knights', 'greaves_knights', 'boots_knights'])
    assert.ok(knight.gear.includes(piece), `the knight wears ${piece}`);
  assert.ok(Object.keys(knight.dyes).every((l) => !l.endsWith('_knights')), 'the knights\' set in its own colours');
  assert.equal(knight.anim, 'idle');
  assert.equal(knight.weapon, 'sword_steel');
  const smith = standingLook(standingKind(person(182, 59)), LOOKS.people[182][59], LOOKS);
  assert.equal(smith.anim, 'smith');
  assert.ok(smith.gear.includes('prop_anvil') && smith.gear.includes('prop_hammer'));
  assert.equal(smith.weapon, null);
  const lutist = standingLook(standingKind(person(182, 51)), LOOKS.people[182][51], LOOKS);
  assert.deepEqual([lutist.anim, lutist.weapon], ['play_lute', 'lute']);
  const [frames] = LOOKS.people[182][51];
  assert.equal(lutist.frames, frames);
  const child = standingLook(standingKind(person(182, 43)), LOOKS.people[182][43], LOOKS);
  assert.equal(child.body, 'boy');
  const seeds = new Set([...Array(40).keys()].map((i) => JSON.stringify(standingLook(standingKind(person(182, 1, 0, false, i)),
    LOOKS.people[182][1], LOOKS).gear)));
  assert.ok(seeds.size > 1, 'the street\'s people do not all dress alike');
  for (const position of [-1, 0x7fffffff, -0x80000000])   // any seed, its sign too, picks an outfit
    assert.ok(standingLook(standingKind({ ...person(182, 1, 0, true, -5), position }), LOOKS.people[182][1], LOOKS).gear.length);
  setStandingFactions(null);
});

test('FPE3: a look\'s picture is taken when first drawn and the studio holds it whole; drawnFlat stands the person in it', () => {
  setStandingFactions(FACTIONS);
  placeIn(REGION_RACES.findIndex((r) => r === 0));
  _resetStanding();
  const who = person(182, 1);
  const look = standingLook(standingKind(who), LOOKS.people[182][1], LOOKS);
  const listed = new Set(layersOf(look, look.anim, LOOKS).flatMap((l) => [layerPath(look.body, l, look.anim), layerPath(look.body, l, look.anim, true)]));
  /** @type {any[]} */
  const got = [];
  const io = { strips: { listed, strip: async () => null }, register: (e) => got.push(...e) };
  assert.equal(standingArchive(look, { strips: { listed: new Set(), strip: async () => null }, register: () => 0 }), null, 'not whole');
  const at = standingArchive(look, io);
  assert.equal(at, FORGE_PEOPLE_ARCHIVE);
  assert.equal(standingArchive(look, io), at, 'the same look, the same picture');
  assert.deepEqual(got.map((e) => [e.archive, e.record, e.frame]), [[at, 0, 0]]);
  assert.ok(got.every((e) => e.standIn && e.studio && typeof e.build === 'function'));
  assert.ok(isForgePeopleArchive(at) && pseudoArchiveOwner(at)?.name === 'FORGE_PEOPLE_ARCHIVE');
  setForgePeopleDoor(standingDoor(io, LOOKS));
  assert.deepEqual(drawnFlat(182, 1, null, who), [at, 0]);
  assert.deepEqual(drawnFlat(182, 1), [182, 1], 'no person: the picture as born');
  setForgePeopleDoor(null);
  assert.deepEqual(drawnFlat(182, 1, null, who), [182, 1], 'no studio: Daggerfall\'s picture');
  setFolkPlace(null, null);
  setStandingFactions(null);
  _resetStanding();
});

test('FPE3b: a placed person keeps the flat it is drawn as where the player\'s own picture or a mod draws that flat - the clothed stand-in\'s while Show Nudity is off - and wears the forge\'s look anywhere else (mutants: the door never asks; the flat born asked in place of the flat drawn)', () => {
  setStandingFactions(FACTIONS);
  placeIn(REGION_RACES.findIndex((r) => r === 0));
  _resetStanding();
  try {
    const who = person(182, 1);
    const look = standingLook(standingKind(who), LOOKS.people[182][1], LOOKS);
    const listed = new Set(layersOf(look, look.anim, LOOKS).flatMap((l) => [layerPath(look.body, l, look.anim), layerPath(look.body, l, look.anim, true)]));
    setForgePeopleDoor(standingDoor({ strips: { listed, strip: async () => null }, register: () => 0 }, LOOKS));
    assert.deepEqual(drawnFlat(182, 1, null, who), [FORGE_PEOPLE_ARCHIVE, 0], 'the forge\'s look');
    setPlayerReplacements([{ archive: 182, record: 1, frame: 0, stamp: 1, load: async () => new Uint8Array(1) }]);
    assert.deepEqual(drawnFlat(182, 1, null, who), [182, 1], 'the player\'s own picture of the flat: kept');
    setPlayerReplacements([]);
    // the flat drawn, not the flat born: a nude figure stands as its clothed stand-in while Show Nudity is off
    /** @type {any[]} */
    const asked = [];
    setForgePeopleDoor((_who, archive, record, drawn) => { asked.push([archive, record, drawn]); return null; });
    assert.deepEqual(drawnFlat(184, 11, false, who), [184, 29]);
    assert.deepEqual(drawnFlat(184, 11, true, who), [184, 11]);
    assert.deepEqual(asked, [[184, 11, [184, 29]], [184, 11, [184, 11]]], 'the door is handed the flat born and the flat drawn');
  } finally {
    setPlayerReplacements([]);
    setForgePeopleDoor(null);
    setFolkPlace(null, null);
    setStandingFactions(null);
    _resetStanding();
  }
});

test('FPE4: forgeLooks.json `people` and the worn list are what the rules make (peopleLooks.mjs)', async () => {
  const { peopleLooks, withPeople, wornJson } = await import('../../../tools/sprite-forge/peopleLooks.mjs');
  const raw = readFileSync(new URL('../../../src/systems/studioArt/forgeLooks.json', import.meta.url), 'utf8');
  const { people, worn } = peopleLooks(JSON.parse(raw));
  // the content, not the text: Python's index writers sort the records' keys as strings, JSON.stringify as numbers
  assert.deepEqual(JSON.parse(withPeople(raw, people)), JSON.parse(raw), 'run node tools/sprite-forge/peopleLooks.mjs');
  const wornAt = new URL('../../../tools/sprite-forge/specs/people-worn.json', import.meta.url);
  assert.equal(wornJson(worn), readFileSync(wornAt, 'utf8'), 'run node tools/sprite-forge/peopleLooks.mjs');
  for (const [body, w] of Object.entries(worn)) assert.deepEqual(w.layers.body, w.anims, `${body}: the body in every pose`);
  assert.ok(worn.male.layers.cuirass_knights?.includes('idle'), 'the knights\' plate is drawn standing');
});

test('FPE5: a placed person wears their race\'s hair for the face their seed picks, hung for what they wear', () => {
  const plain = { gear: ['tunic'], plated: false, pauldrons: false };
  const seen = new Set();
  for (let seed = 0; seed < 64; seed++) {
    const hair = standingHairOf('female', 'breton', seed, plain);
    assert.ok(hair && /^hair_(long|short|braid|tails)$/.test(hair.layer), `seed ${seed}: one of her styles, hung free`);
    assert.deepEqual(standingHairOf('female', 'breton', seed, plain), hair, 'the same seed, the same hair');
    seen.add(`${hair.layer} ${hair.colour}`);
  }
  assert.ok(seen.size > 1, 'seeds pick among the faces');
  assert.match(standingHairOf('male', 'nord', 3, { gear: ['cuirass_iron'], plated: true })?.layer ?? 'hair_crop', /^hair_(crop|\w+_plated)$/,
    'hung clear of the armour');
  assert.match(standingHairOf('female', 'breton', 1, { gear: ['casual_cloak_drape'] }).layer, /_cloaked$/, 'over a cloak\'s back');
  assert.equal(standingHairOf('female', 'breton', 1, { gear: ['casual_cloak_hooded_drape'] }), null, 'none under a hood');
  assert.equal(standingHairOf('male', 'breton', 1, { gear: ['helm_iron'] }), null, 'none under a helm');
  assert.equal(standingHairOf('boy', 'breton', 1, plain), null, 'a child: the table names none');
  assert.equal(standingHairOf('male', 'argonian', 1, plain), null, 'an Argonian: none');
});

test('FPE6: a placed person\'s look wears the hair only where the studio draws it in their pose', () => {
  for (const [kind, rec] of [[{ role: 'commoner', race: 'breton', female: true, child: false, seed: 5 }, [1, 'beg']],
    [{ role: 'commoner', race: 'nord', female: false, child: false, seed: 9 }, undefined]]) {
    const look = standingLook(kind, rec);
    const drawn = LOOKS.bodies[look.body].layers;
    if (look.hair) assert.ok(drawn[look.hair.layer]?.includes(look.anim), `${look.hair.layer} drawn in ${look.anim}`);
    const empty = { ...LOOKS, bodies: { ...LOOKS.bodies, [look.body]: { ...LOOKS.bodies[look.body], layers: Object.fromEntries(Object.entries(drawn).filter(([l]) => !l.startsWith('hair_'))) } } };
    assert.equal(standingLook(kind, rec, empty).hair, undefined, 'no hair before its strips are drawn');
  }
});

test('FPE7: each pose\'s frames are its strip\'s, so a record spread over them never reads past it: the mounted idle is one', () => {
  for (const [anim, frames] of Object.entries(POSE_FRAMES)) {
    for (const body of ['male', 'female']) {
      const drawn = LOOKS.bodies[body].anims[anim]?.frames;
      if (drawn != null) assert.equal(frames, drawn, `${body} ${anim}: ${frames} against its strip's ${drawn}`);
    }
  }
  const rider = standingLook({ role: 'commoner', female: false, race: 'breton', seed: 1 }, [4, 'ride']);
  assert.equal(rider.anim, 'horseidle');
  assert.deepEqual(rider.keys, [0, 0, 0, 0], 'four frames of the record, each the one picture');
});

test('FPE8: a place\'s people wait for the faction table while the studio dresses them - until it is read, or a bounded while the first time only - so the first place built is not Daggerfall\'s flats for good', async () => {
  _resetFactionsWait();
  setStandingFactions(null);
  try {
    assert.equal(standingFactionsReady(), null, 'no studio door: nothing to wait for');
    setForgePeopleDoor(() => null);
    const waiting = standingFactionsReady(60_000);
    assert.ok(waiting instanceof Promise, 'the table not read: wait');
    assert.equal(standingFactionsReady(60_000), waiting, 'one wait for every place');
    setStandingFactions(FACTIONS);
    await waiting;
    assert.equal(standingFactionsReady(), null, 'read: nothing to wait for');
    _resetFactionsWait();
    setStandingFactions(null);
    const t0 = Date.now();
    await standingFactionsReady(20);
    assert.ok(Date.now() - t0 < 5000, 'a table that never comes costs a bounded while');
    assert.equal(standingFactionsReady(20), null, 'and only the first time');
    for (const host of ['../../../src/scenes/pixelBuild.js', '../../../src/scenes/interiorContext.js']) {
      const text = readFileSync(new URL(host, import.meta.url), 'utf8');
      const wait = text.indexOf('await standingFactionsReady();'), dressed = text.indexOf('drawnFlat(', wait);
      assert.ok(wait > 0 && dressed > wait && text.slice(wait, dressed).split('\n').length < 25, `${host}: the wait right before its people are dressed`);
    }
  } finally {
    setForgePeopleDoor(null);
    setStandingFactions(null);
    _resetFactionsWait();
  }
});
