// The players in what they wear (forgePeople.js): the class body a person's right hand picks, their dressed archive,
// and a dressing that stands each look until the next is composed. The player's own sprite (eotbBody.js) and the other
// players' (peerRiders.js walkers, remotePlayers.js class sprites) are drawn from it, and as before with the art off.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { personClassOf, personBase, personArchive, personKey, createDressing } from '../../../src/systems/studioArt/forgePeople.js';
import { layerPath } from '../../../src/systems/studioArt/forgeLayers.js';
import { _resetDressed, holdDressed, wornByPeople, dressedLookOf } from '../../../src/systems/studioArt/forgeDressed.js';
import { isDressedArchive, dressedLookArchive, DRESSED_ARCHIVE } from '../../../src/systems/studioArt/forgeMoves.js';
import { keepHeld } from '../../../src/systems/studioArt/forgeHeld.js';
import { sweepDressed, dressedHeld, wieldForgedWeapon } from '../../../src/characters/enemy/foeWeapon.js';
import { ENEMY_BASICS } from '../../../src/characters/enemy/enemyBasics.js';
import { MOBILE_TYPES } from '../../../src/characters/mobile/mobileTypes.js';
import { EQUIP_SLOTS } from '../../../src/systems/equip.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { _resetModSettings, setModSetting } from '../../../src/systems/modSettings.js';
import { createEotbBody } from '../../../src/player/eyeOfTheBeholder/eotbBody.js';
import { spriteFor } from '../../../src/player/eyeOfTheBeholder/eotbSprite.js';
import { dressedRecord, decodeDressedSprite } from '../../../src/player/eyeOfTheBeholder/eotbDressed.js';
import { LAYERED_ARCHIVE } from '../../../src/player/eyeOfTheBeholder/layeredArmor.js';
import { lycanArchive, ARCHIVE_HORSE } from '../../../src/player/eyeOfTheBeholder/eotbBillboard.js';
import { createPeerWalkers, createEotbArt } from '../../../src/net/peer/peerRiders.js';
import { uprightWeaponPicture } from '../../../src/player/eyeOfTheBeholder/eotbHolster.js';
import { createPeerDressings, peerPerson } from '../../../src/net/peer/peerDress.js';
import { RemotePlayers } from '../../../src/net/remotePlayers.js';

const longbow = { templateIndex: 130, material: 0 }, staff = { templateIndex: 115, material: 1 };
const longsword = { templateIndex: 120, material: 0 }, crossbow = { templateIndex: 564, material: 0 };
const helm = { templateIndex: 107, material: 0x0200 };
const slotsOf = (/** @type {Record<number, any>} */ pieces) => Object.assign([], pieces);
/** Every strip both bodies have, listed: every look the forge draws is whole. */
const everyStrip = (/** @type {string} */ body) => Object.entries(LOOKS.bodies[body].layers)
  .flatMap(([layer, anims]) => anims.flatMap((anim) => [layerPath(body, layer, anim), layerPath(body, layer, anim, true)]));
const STRIPS = { listed: new Set([...everyStrip('male'), ...everyStrip('female')]), strip: async () => null };
const io = { strips: STRIPS, register: (/** @type {any[]} */ entries) => entries.length };
const settle = () => new Promise((done) => setTimeout(done, 5));
/** A promise settled from outside. */
function deferred() {
  let resolve = (/** @type {any} */ value) => value;
  const promise = new Promise((done) => { resolve = done; });
  return { promise, resolve };
}

test('PEOPLE1: the right hand picks the class body - a bow or a crossbow the Archer\'s, a staff the Mage\'s, anything else the Warrior\'s - each its EnemyBasics archive in the person\'s own body', () => {
  assert.equal(personClassOf(longbow), MOBILE_TYPES.Archer);
  assert.equal(personClassOf(crossbow), MOBILE_TYPES.Archer);
  assert.equal(personClassOf(staff), MOBILE_TYPES.Mage);
  assert.equal(personClassOf(longsword), MOBILE_TYPES.Warrior);
  assert.equal(personClassOf(null), MOBILE_TYPES.Warrior, 'a bare hand');
  for (const [item, type] of [[longbow, MOBILE_TYPES.Archer], [staff, MOBILE_TYPES.Mage], [longsword, MOBILE_TYPES.Warrior]]) {
    for (const gender of ['male', 'female']) {
      const base = personBase(gender, item);
      assert.equal(base, ENEMY_BASICS[type][`${gender}Texture`], `${type} ${gender}`);
      assert.equal(LOOKS.looks[base].body, gender, 'drawn in that body');
    }
  }
  assert.deepEqual([personBase('male', longbow), personBase('female', longbow), personBase('male', staff), personBase('female', staff), personBase('male', null), personBase('female', null)],
    [482, 481, 486, 485, 488, 487]);
  assert.equal(personBase('female', null, { looks: { 487: { body: 'male' } } }), null, 'no look in her body: none');
});

test('PEOPLE2: a person\'s dressed archive is their kit on that body, in their race - none with the art off or no strips', () => {
  _resetDressed();
  try {
    const knight = personArchive({ gender: 'male', race: 'Nord', slots: slotsOf({ [EQUIP_SLOTS.Head]: helm, [EQUIP_SLOTS.RightHand]: longsword }) }, io);
    assert.ok(knight && isDressedArchive(knight.archive));
    assert.deepEqual([knight.base, knight.mobileType, knight.gender], [488, MOBILE_TYPES.Warrior, 'male']);
    assert.equal(personArchive({ gender: 'male', race: 'Nord', slots: slotsOf({ [EQUIP_SLOTS.Head]: helm, [EQUIP_SLOTS.RightHand]: longsword }) }, io).archive, knight.archive, 'the same kit, the same archive');
    assert.notEqual(personArchive({ gender: 'male', race: 3, slots: slotsOf({ [EQUIP_SLOTS.RightHand]: longsword }) }, io).archive, knight.archive, 'no helm: a look of its own');
    const mage = personArchive({ gender: 'female', race: 'Breton', slots: slotsOf({ [EQUIP_SLOTS.RightHand]: staff }) }, io);
    assert.deepEqual([mage.base, mage.mobileType, mage.gender], [485, MOBILE_TYPES.Mage, 'female']);
    assert.equal(personArchive({ gender: 'male', slots: [] }, { ...io, strips: null }), null, 'the studio\'s strips not installed');
    setPref('forgeArt', false);
    assert.equal(personArchive({ gender: 'male', slots: [] }, io), null, 'the forge\'s art off: nobody is dressed');
  } finally {
    setPref('forgeArt', true);
    _resetDressed();
  }
});

test('PEOPLE3: a dressing composes a look before it shows it, stands it while the next composes, and lets it go once the kit has none', async () => {
  const asked = [], held = [];
  const looks = { a: { archive: DRESSED_ARCHIVE, base: 488 }, b: { archive: DRESSED_ARCHIVE + 2, base: 488 } };
  const composing = new Map();
  const dressing = createDressing({
    compose: (/** @type {any} */ got) => { asked.push(got.archive); const wait = deferred(); composing.set(got.archive, wait); return wait.promise; },
    hold: (archives) => held.push(archives),
    archiveOf: (/** @type {any} */ person) => looks[person.kit] ?? null,
  });
  assert.equal(dressing.step({ kit: 'a' }, 'a'), false);
  await settle();
  assert.deepEqual([asked, dressing.shown()], [[DRESSED_ARCHIVE], null], 'composing: nothing shown yet');
  assert.deepEqual(held, [[DRESSED_ARCHIVE]], 'held while it composes');
  composing.get(DRESSED_ARCHIVE).resolve(1);
  await settle();
  assert.equal(dressing.step({ kit: 'a' }, 'a'), true, 'composed: shown from the next frame');
  assert.equal(dressing.step({ kit: 'a' }, 'a'), false, 'once');
  assert.equal(dressing.shown().archive, DRESSED_ARCHIVE);
  dressing.step({ kit: 'b' }, 'b');
  await settle();
  assert.equal(dressing.shown().archive, DRESSED_ARCHIVE, 'the next composing: the last stands');
  assert.deepEqual(held.at(-1), [DRESSED_ARCHIVE, DRESSED_ARCHIVE + 2], 'both held');
  composing.get(DRESSED_ARCHIVE + 2).resolve(1);
  await settle();
  assert.equal(dressing.step({ kit: 'b' }, 'b'), true);
  assert.deepEqual([dressing.shown().archive, held.at(-1)], [DRESSED_ARCHIVE + 2, [DRESSED_ARCHIVE + 2]], 'the last let go once the next is up');
  dressing.step({ kit: 'a' }, 'a');
  await settle();
  composing.get(DRESSED_ARCHIVE).resolve(null);
  await settle();
  assert.equal(dressing.shown().archive, DRESSED_ARCHIVE + 2, 'a compose that failed: the look before stands');
  assert.equal(dressing.step({ kit: 'none' }, 'none'), true, 'a kit with no look: gone at once');
  assert.deepEqual([dressing.shown(), held.at(-1)], [null, []]);
});

test('PEOPLE3: the switch decides - with the forge\'s art off a dressing shows nothing, and on again it shows the look (mutant: the gate unread)', async () => {
  _resetDressed();
  const person = { gender: 'male', race: 'Redguard', slots: slotsOf({ [EQUIP_SLOTS.RightHand]: longsword }) };
  const dressing = createDressing({ compose: async () => 1, archiveOf: (/** @type {any} */ who) => personArchive(who, io) });
  try {
    dressing.step(person);
    await settle();
    assert.equal(dressing.step(person), true);
    assert.equal(dressing.shown()?.base, 488);
    setPref('forgeArt', false);
    assert.equal(dressing.step(person), true, 'turned off: the look goes at once');
    assert.equal(dressing.shown(), null);
    setPref('forgeArt', true);
    dressing.step(person);
    await settle();
    assert.equal(dressing.step(person), true);
    assert.ok(isDressedArchive(dressing.shown()?.archive), 'on again: dressed');
  } finally {
    setPref('forgeArt', true);
    dressing.drop();
    _resetDressed();
  }
});

test('PEOPLE4: a person\'s look is held - the foes\' sweep never frees it while worn, and letting it go frees it once nothing holds it', async () => {
  _resetDressed();
  const knight = personArchive({ gender: 'male', race: 'Nord', slots: slotsOf({ [EQUIP_SLOTS.RightHand]: longsword }) }, io);
  const at = knight.archive, forgot = [], released = [];
  holdDressed('player', [at]);
  assert.equal(wornByPeople(at), true);
  assert.equal(dressedHeld(at), true);
  const batch = { archive: 488, _dead: false };
  wieldForgedWeapon(batch, {}, async () => ({}), () => true, () => at);
  await settle();
  batch._dead = true;
  sweepDressed((archive) => forgot.push(archive));
  assert.deepEqual(forgot, [], 'its foe gone, its person still wears it: kept');
  holdDressed('peer', [at]);
  holdDressed('player', [], (archive) => { released.push(archive); return 0; });
  assert.deepEqual(released, [], 'another person still wears it');
  holdDressed('peer', [], (archive) => { released.push(archive); return 0; });
  assert.deepEqual(released, [at, at + 1], 'nobody holds it: its records and its own moves let go');
  assert.equal(dressedHeld(at), false);
  _resetDressed();
});

test('PEOPLE5: on Beholder\'s tables a dressed look reads its class records as a class skin does - a cast its spell where it has one, else its swing; the bow its bow; the saddle and the beast their own', () => {
  assert.equal(dressedRecord('Move', 2, 488), 2);
  assert.equal(dressedRecord('AttackMelee', 1, 488), 6);
  assert.equal(dressedRecord('Death', 0, 488), 10, 'the hurt pose, as a class skin');
  assert.equal(dressedRecord('IdleSpell', 4, 486), 19);
  assert.equal(dressedRecord('AttackSpell', 3, 486), 23, 'the mage\'s spell');
  assert.equal(dressedRecord('AttackSpell', 3, 488), 8, 'no spell: its swing (DaggerfallMobileUnit.GetStateAnims)');
  assert.equal(dressedRecord('AttackRanged', 0, 482), 20, 'the archer\'s bow');
  assert.equal(dressedRecord('AttackRanged', 0, 486), 5, 'no bow: its swing');
  assert.equal(dressedRecord('IdleHorse', 0, 488), null);
  const look = { dressed: DRESSED_ARCHIVE, dressedBase: 487, wornArmour: true, gender: 'female', onFoot: 20 };
  const walk = spriteFor('Move', 2, 3, look);
  assert.deepEqual([walk.archive, walk.record, walk.frame, walk.mirror, walk.key, walk.rec], [DRESSED_ARCHIVE, 2, 3, true, `FD:${DRESSED_ARCHIVE}:2:3`, '2-3m'], 'over the worn armour and the skin');
  assert.equal(spriteFor('AttackMelee', 0, 5, look).frame, 5, 'the six-frame swing');
  assert.equal(spriteFor('IdleHorse', 0, 0, look).archive, ARCHIVE_HORSE, 'the saddle its own');
  assert.equal(spriteFor('IdleLycan', 0, 0, { ...look, lycanthropyType: 1 }).archive, lycanArchive(1), 'and the beast');
  assert.equal(spriteFor('Move', 0, 0, { ...look, dressed: undefined }).archive, LAYERED_ARCHIVE.female, 'undressed: the worn armour as before');
});

test('PEOPLE5: a dressed picture is the texture door\'s, turned to a Uint32 a pixel, with the weapon the forge kept', async () => {
  const colors = new Uint8ClampedArray(2 * 3 * 4).fill(7);
  const asked = [];
  const read = async (/** @type {number[]} */ ...at) => { asked.push(at); return { width: 2, height: 3, colors }; };
  keepHeld(DRESSED_ARCHIVE + 40, 5, 1, new Uint8Array(6).fill(1), 2, 3);
  const pic = await decodeDressedSprite(`FD:${DRESSED_ARCHIVE + 40}:5:1`, /** @type {any} */ (read));
  assert.deepEqual(asked, [[DRESSED_ARCHIVE + 40, 5, 1]]);
  assert.deepEqual([pic.width, pic.height, pic.colors.length, pic.colors instanceof Uint32Array, pic.held?.length], [2, 3, 6, true, 6]);
  await assert.rejects(decodeDressedSprite('FD:1:2:3', async () => null), /not composed/);
});

/** The player's body over a fake renderer, its art landing at once: what it uploads, and the archive it draws. */
async function playerBody(dressing, state = () => ({})) {
  const renderer = {
    uploads: /** @type {any[]} */ ([]),
    uploadTexture(/** @type {number} */ archive, /** @type {string} */ rec) { this.uploads.push({ archive, rec }); },
    batch: /** @type {any} */ (null),
    createBillboardBatch(/** @type {number} */ archive, /** @type {string} */ rec, /** @type {any} */ size) { this.batch = { archive, rec, size, origin: [0, 0, 0] }; return this.batch; },
    destroyBillboardBatch() {},
    drawBillboards() {},
  };
  const body = createEotbBody({ count: () => 3035, urlFor: (key) => `/art/${key}.png`, decode: async () => ({ width: 4, height: 6, colors: new Uint32Array(24) }), ...(dressing ? { dressing } : {}) });
  body.attach(renderer, state);
  await settle();
  body.toggle(true, false);
  const frame = async () => {
    // the mod's delayed repaint lands a few frames after the first
    for (let tick = 0; tick < 5; tick++) body.tick(1 / 60, { ...state(), motion: { forward: 0, standing: true, speed: 0, grounded: true, height: 1.8 }, feet: [0, 0, 0], yaw: 0, cameraPos: [0, 1.5, -2] });
    body.draw(null, { eye: [0, 1.5, -2], feet: [0, 0, 0], yaw: 0 });
    await settle();
    body.draw(null, { eye: [0, 1.5, -2], feet: [0, 0, 0], yaw: 0 });
  };
  return { body, renderer, frame, drawn: () => renderer.batch?.archive };
}

test('PEOPLE6: my own sprite is my kit in the forge\'s dress once it is composed - the layered body until then, and with no look', async () => {
  _resetModSettings();
  setModSetting('eye-of-the-beholder', 'Enabled', true);
  try {
    const plain = await playerBody(null);
    await plain.frame();
    assert.equal(plain.drawn(), LAYERED_ARCHIVE.male, 'no strips in this process: the layered body, as before');
    const at = DRESSED_ARCHIVE + 10, composed = deferred();
    const dressed = await playerBody(createDressing({ compose: () => composed.promise, archiveOf: () => ({ archive: at, base: 488, mobileType: MOBILE_TYPES.Warrior, gender: 'male' }) }));
    await dressed.frame();
    assert.equal(dressed.drawn(), LAYERED_ARCHIVE.male, 'composing: the sprite before stands');
    composed.resolve(1);
    await settle();
    await dressed.frame();
    await dressed.frame();
    assert.ok(dressed.renderer.uploads.some((up) => up.archive === at), 'its pictures go up');
    assert.ok(dressed.renderer.uploads.filter((up) => up.archive === at).length > 40, 'fetched whole once composed');
    assert.equal(dressed.drawn(), at);
  } finally {
    _resetModSettings();
  }
});

test('PEOPLE6: with the forge\'s art off my sprite is the layered body as before, and on it is my kit (mutant: the gate unread)', async () => {
  _resetModSettings();
  setModSetting('eye-of-the-beholder', 'Enabled', true);
  _resetDressed();
  const dressing = createDressing({ compose: async () => 1, archiveOf: (/** @type {any} */ who) => personArchive(who, io) });
  try {
    setPref('forgeArt', false);
    const off = await playerBody(dressing);
    await off.frame();
    await off.frame();
    assert.equal(off.drawn(), LAYERED_ARCHIVE.male, 'off: the layered body');
    assert.equal(off.renderer.uploads.some((up) => isDressedArchive(up.archive)), false, 'and no dressed picture at all');
    setPref('forgeArt', true);
    await off.frame();
    await off.frame();
    assert.ok(dressedLookArchive(off.drawn()) != null, 'on: dressed (its records, or its own moves beside them: sheathed, the idle worn)');
  } finally {
    setPref('forgeArt', true);
    dressing.drop();
    _resetDressed();
    _resetModSettings();
  }
});

const toScene = (/** @type {any} */ p) => [p.x, p.y, p.z];
const pose = (o = {}) => ({ x: 4, y: 0, z: 9, yaw: 0, pitch: 0, mv: 0, wd: 0, an: 0, sr: 0, cn: 0, ar: 0, ...o });
/** A blade's picture, upright: the back weapon's art. */
function blade() {
  const colors = new Uint8Array(40 * 64 * 4);
  for (let y = 0; y <= 60; y++) for (let x = 19; x <= 21; x++) colors.fill(200, (y * 40 + x) * 4, (y * 40 + x) * 4 + 4);
  return uprightWeaponPicture({ width: 40, height: 64, colors });
}
const walkerArt = () => createEotbArt({
  renderer: { uploadTexture() {}, createBillboardBatch: (/** @type {number} */ archive, /** @type {string} */ record, /** @type {any} */ size) => ({ archive, record, size, origin: [0, 0, 0] }), destroyBillboardBatch() {} },
  urlFor: (key) => `u:${key}`, decode: async () => ({ width: 50, height: 110, colors: new Uint32Array(50 * 110) }), loadHolster: async () => blade(),
});
async function walked(/** @type {any} */ walkers, /** @type {any[]} */ peers) {
  walkers.sync(peers, toScene, { eye: [4, 1, 20], dt: 0.01 });
  await settle();
  walkers.sync(peers, toScene, { eye: [4, 1, 20], dt: 0.01 });
  return Object.fromEntries(peers.map((peer) => [peer.id, walkers.walkers.get(peer.id)?.batch?.archive ?? null]));
}

test('PEOPLE7: another player on foot is a walker in their kit\'s dress once it is composed, and lets it go when they go', async () => {
  const at = DRESSED_ARCHIVE + 12, composed = deferred(), held = [];
  const dressings = createPeerDressings({ lane: 'walker', compose: () => composed.promise, hold: (holder, archives) => held.push([holder, [...archives]]),
    archiveOf: (/** @type {any} */ person) => (person?.gender === 'female' ? { archive: at, base: 487, mobileType: MOBILE_TYPES.Warrior, gender: 'female' } : null) });
  const walkers = createPeerWalkers({ art: walkerArt(), layeredAll: () => true, dressings });
  const sword = { templateIndex: 120, group: 'Weapons', material: 1, equipSlot: EQUIP_SLOTS.RightHand };
  const peers = [
    { id: 'her', look: { gender: 'female', items: [sword] }, shown: pose() },
    { id: 'him', look: { gender: 'male', items: [] }, shown: pose({ x: 6 }) },
  ];
  assert.deepEqual(await walked(walkers, peers), { her: LAYERED_ARCHIVE.female, him: LAYERED_ARCHIVE.male }, 'composing: the layered walker stands');
  await walked(walkers, peers);
  assert.ok(walkers.walkers.get('her').holster, 'layered and sheathed: her sword on her back');
  composed.resolve(1);
  await settle();
  assert.deepEqual(await walked(walkers, peers), { her: at, him: LAYERED_ARCHIVE.male }, 'composed: her kit\'s dress; his has no look');
  assert.deepEqual(held.at(-1), ['walker:her', [at]]);
  assert.equal(walkers.walkers.get('her').holster, null, 'the weapon is in the dressed look\'s hand, not on its back');
  await walked(walkers, peers.slice(1));
  assert.deepEqual(held.at(-1), ['walker:her', []], 'gone from sight: let go');
  const quiet = createPeerWalkers({ art: walkerArt(), layeredAll: () => true });
  assert.deepEqual(await walked(quiet, peers), { her: LAYERED_ARCHIVE.female, him: LAYERED_ARCHIVE.male }, 'the default dressing in a process with no strips: as before');
});

test('PEOPLE7: a peer\'s person is their look\'s body, race, face and kit as equip slots, read once a look', () => {
  const look = { gender: 'female', race: 'Khajiit', faceIndex: 4, items: [{ templateIndex: 115, group: 'Weapons', material: 2, equipSlot: EQUIP_SLOTS.RightHand }] };
  const person = peerPerson(look);
  assert.deepEqual([person.gender, person.race, person.face, person.slots[EQUIP_SLOTS.RightHand].templateIndex], ['female', 'Khajiit', 4, 115]);
  assert.notEqual(personKey({ ...person, face: 5 }), personKey(person), 'another face, another look: its hair');
  const gun = (rarity) => ({ ...person, slots: Object.assign([], person.slots, { [EQUIP_SLOTS.RightHand]: { templateIndex: 289, material: 4, ...(rarity ? { rarity } : {}) } }) });
  assert.notEqual(personKey(gun('gilded')), personKey(gun()), 'a Gilded gun is drawn apart: another look');
  const plate = (set) => ({ ...person, slots: Object.assign([], person.slots, { [EQUIP_SLOTS.ChestArmor]: { templateIndex: 102, material: 0x0200, ...(set ? { set } : {}) } }) });
  assert.notEqual(personKey(plate('Knights')), personKey(plate()), 'a guild\'s set is drawn apart: another look');
  assert.equal(personKey(gun()), personKey({ ...gun() }), 'a plain item keeps its key');
  assert.equal(peerPerson(look), person, 'once a look');
  assert.equal(person.kit, personKey(person));
  assert.equal(peerPerson(null), null);
});

test('PEOPLE8: a class-sprite peer is drawn in its dressed archive once loaded, on the bundle of the class it plays, and a beast or a rider as ever', async () => {
  const file = { archive: 488, recordCount: 25, getFrameCount: () => 4, getSize: () => ({ width: 40, height: 80 }), getScale: () => ({ width: 0, height: 0 }) };
  const at = DRESSED_ARCHIVE + 14;
  const renderer = { textures: { has: () => true }, createBillboardBatch: (/** @type {number} */ archive, /** @type {string} */ record, /** @type {any} */ size) => ({ archive, record, size, origin: [0, 0, 0] }), destroyBillboardBatch() {} };
  const rp = new RemotePlayers({ renderer: /** @type {any} */ (renderer), deps: { fetchBytes: async () => null, palette: null, getTexture: async (/** @type {number} */ archive) => (archive === at ? { vendor: true } : file), uploadRecordFrame: () => {} }, compose: async () => null });
  const made = await rp._dressedBundle({ archive: at, base: 488, mobileType: MOBILE_TYPES.Warrior, gender: 'male' });
  assert.deepEqual([made.archive, made.playsAs, made.tex, made.mobileType], [at, 488, file, MOBILE_TYPES.Warrior], 'its pictures, its class\'s file and records');
  const asked = [];
  rp._dress = { shownFor: (/** @type {any} */ peer) => { asked.push(peer.id); return peer.id === 'dressed' ? { made } : null; }, keep() {}, destroy() {} };
  const peers = [
    { id: 'dressed', look: { gender: 'male', class: 'Warrior', items: [] }, shown: pose() },
    { id: 'wolf', look: { gender: 'male', class: 'Warrior', items: [] }, shown: pose({ wb: 1 }) },
    { id: 'rider', look: { gender: 'male', class: 'Warrior', items: [] }, shown: pose({ rd: 1 }) },
  ];
  rp.sync(peers, toScene, { eye: [0, 1.6, 0] });
  await settle();
  rp.sync(peers, toScene, { eye: [0, 1.6, 0] });
  assert.equal(rp._batches.get('dressed').batch.archive, at, 'its dressed archive');
  assert.equal(rp._batches.get('dressed').archive, at, 'the forge layer reads it there (peerForge.js)');
  assert.ok(!asked.includes('wolf') && !asked.includes('rider'), 'a beast and a rider are never dressed');
});

test('PEOPLE9: my dress wears its weapon while it is put away, draws it out with the weapon, flinches when struck and falls in its dress', async () => {
  _resetModSettings();
  setModSetting('eye-of-the-beholder', 'Enabled', true);
  _resetDressed();
  const person = { gender: 'male', race: 'Redguard', slots: slotsOf({ [EQUIP_SLOTS.RightHand]: longsword }) };
  let state = /** @type {any} */ ({ health: 50 });
  const dressing = createDressing({ compose: async () => 1, archiveOf: () => personArchive(person, io) });
  try {
    const p = await playerBody(dressing, () => state);
    await p.frame();
    await p.frame();
    const at = /** @type {any} */ (personArchive(person, io)).archive;
    const look = dressedLookOf(at);
    const rec = () => Number(String(p.renderer.batch?.rec).split(/[-#]/)[0]);
    assert.equal(p.drawn(), at + 1, 'put away: its own moves beside the records');
    assert.equal(look.own[rec()].worn, 'sheath', 'the idle with the weapon worn');
    state = { health: 50, weaponReady: true, sheathed: false };
    await p.frame();
    assert.equal(p.drawn(), at, 'drawn: the class records, the blade in hand');
    state = { health: 40, weaponReady: true, sheathed: false };
    await p.frame();
    assert.equal(p.drawn(), at, 'struck with the blade drawn: the class hurt');
    assert.ok(rec() >= 10 && rec() <= 14, 'the hurt record (Daggerfall\'s Death group)');
    state = { health: 0, died: true, weaponReady: true, sheathed: false };
    for (let i = 0; i < 4; i++) await p.frame();
    assert.equal(p.drawn(), at + 1);
    assert.equal(look.own[rec()].anim, 'death', 'dead: its own death, in its dress');
  } finally {
    dressing.drop();
    _resetDressed();
    _resetModSettings();
  }
});

test('PEOPLE8: a torch lit in the hand rides into the person - mine off my light, another\'s off their pose - and into the look\'s key', async () => {
  const { peerDressHow } = await import('../../../src/net/peer/peerBodies.js');
  const { peerPerson: peerOf } = await import('../../../src/net/peer/peerDress.js');
  const { playerDressPerson } = await import('../../../src/player/eyeOfTheBeholder/eotbDressState.js');
  assert.equal(peerDressHow({}, { lt: 9 }).torch, true, 'a lit light in the hand');
  assert.equal(peerDressHow({}, { lt: 9, hl: 1 }).torch, undefined, 'a lantern at the waist: none');
  assert.equal(peerDressHow({}, {}).torch, undefined, 'nothing lit');
  const look = { gender: 'male', race: 'Breton', faceIndex: 1, items: [] };
  const lit = peerOf(look, { torch: true }), dark = peerOf(look, {});
  assert.equal(lit.torch, true);
  assert.notEqual(lit.kit, dark.kit, 'another dressing');
  const entity = { gender: 'male', race: 'Breton', faceIndex: 1, _torch: { range: 4 }, lightSource: { templateIndex: 247, currentCondition: 100 } };
  assert.equal(playerDressPerson(entity, [], {}, 0).torch, true, 'mine, a torch lit');
  assert.equal(playerDressPerson(entity, [], { riding: true }, 0).torch, undefined, 'in the saddle: none');
  assert.equal(playerDressPerson({ ...entity, _torch: null }, [], {}, 0).torch, undefined, 'unlit: none');
});
