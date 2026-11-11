import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { forgePeopleEntries, personWhole } from '../../../src/systems/studioArt/forgePeople.js';
import { FORGE_PEOPLE_ARCHIVE, clearForgedPeople, forgedPerson, isForgePeopleArchive } from '../../../src/systems/studioArt/forgePeopleIds.js';
import { layerPath } from '../../../src/systems/studioArt/forgeLayers.js';
import { drawnFlat } from '../../../src/characters/nudeFlats.js';
import { pseudoArchiveOwner } from '../../../src/world/eliteGates/pseudoArchives.js';

/** An index of the test's own: one body drawing a shirt in the idle, and two placed people of archive 182. */
const TINY = {
  bodies: { male: { anims: { idle: { frames: 1, cell: [2, 1], root: [0, 0] } }, layers: { body: ['idle'], shirt: ['idle'] } } },
  looks: {},
  people: { 182: {
    0: { body: 'male', gear: ['shirt'], dyes: { shirt: 2 }, anim: 'idle', frames: 3, keys: [0, 0, 0] },
    1: { body: 'male', gear: ['robe'], anim: 'idle', frames: 1 },   // a robe the body never draws: never bare
  } },
};
const listed = new Set(['body', 'shirt'].flatMap((l) => [layerPath('male', l, 'idle'), layerPath('male', l, 'idle', true)]));

test('FPE1: a placed person is drawn in the forge\'s art only once the studio holds every strip it stacks', () => {
  assert.equal(personWhole(TINY.people[182][0], listed, TINY), true);
  assert.equal(personWhole(TINY.people[182][1], listed, TINY), false, 'a garment the body draws nowhere');
  assert.equal(personWhole(TINY.people[182][0], new Set(), TINY), false, 'no strips yet');
});

test('FPE2: each whole person\'s every frame stands in its stand-in archive, at its own record, at the forge\'s scale', () => {
  const entries = forgePeopleEntries({ listed, strip: async () => null }, TINY);
  assert.deepEqual(entries.map((e) => [e.archive, e.record, e.frame]), [[FORGE_PEOPLE_ARCHIVE + 182, 0, 0],
    [FORGE_PEOPLE_ARCHIVE + 182, 0, 1], [FORGE_PEOPLE_ARCHIVE + 182, 0, 2]]);
  assert.ok(entries.every((e) => e.standIn && e.studio && typeof e.build === 'function'));
  assert.ok(isForgePeopleArchive(FORGE_PEOPLE_ARCHIVE + 182) && !isForgePeopleArchive(182));
  assert.equal(pseudoArchiveOwner(FORGE_PEOPLE_ARCHIVE + 182)?.name, 'FORGE_PEOPLE_ARCHIVE');
});

test('FPE3: drawnFlat points a placed person at its forged picture where the studio draws it, else its own', () => {
  clearForgedPeople();
  assert.deepEqual(drawnFlat(182, 0), [182, 0]);
  forgePeopleEntries({ listed, strip: async () => null }, TINY);
  assert.deepEqual(forgedPerson(182, 0), [FORGE_PEOPLE_ARCHIVE + 182, 0]);
  assert.deepEqual(drawnFlat(182, 0), [FORGE_PEOPLE_ARCHIVE + 182, 0]);
  assert.deepEqual(drawnFlat(182, 1), [182, 1], 'not whole: Daggerfall\'s picture');
  clearForgedPeople();
  assert.deepEqual(drawnFlat(182, 0), [182, 0]);
});
