// The body's moves in a person's dress (forgeBodyMoves.js): the run, the crouch and the jump drawn held and worn, the climb worn
// alone, each played by a look only where every layer it stacks there is drawn and listed, held and worn apart. A look
// with a move half drawn keeps its whole archive and plays the rest. The indexes here are the tests' own: no game data.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { BODY_MOVES, isBodyMove, bodyMoveHeld, bodyMovePlays, bodyMoveEntries, bodyMoveDrawn } from '../../../src/systems/studioArt/forgeBodyMoves.js';
import { forgeLayerPaths, forgeLayerFile, layerPath } from '../../../src/systems/studioArt/forgeLayers.js';
import { dressedWhole, dressedKey, dressedLook, foeRunLook, _resetDressed } from '../../../src/systems/studioArt/forgeDressed.js';
import { personDressLook, personMove } from '../../../src/systems/studioArt/forgePersonLook.js';
import { personArchive } from '../../../src/systems/studioArt/forgePeople.js';
import { EQUIP_SLOTS } from '../../../src/systems/equip.js';
import { FORGE_MOVES } from '../../../src/systems/studioArt/forgeMoves.js';
import { onTheMove } from '../../../src/systems/studioArt/forgeOnTheMove.js';

const HELD = ['run', 'crouch_idle', 'crouch_walk', 'jump'];
const CLIMB = ['hang', 'shimmy', 'climb', 'mantle', 'vault'];
const FRAMES = { run: 4, crouch_idle: 1, crouch_walk: 4, jump: 3, hang: 1, shimmy: 4, climb: 4, mantle: 4, vault: 4 };
const cell = (frames) => ({ frames, cell: [2, 1], root: [0, 0] });
const IDLE = { anim: 'idle', view: 0, frames: 1, canvas: [2, 1], place: [0, 0] };

/** An index of the test's own: one body drawn in the idle and every body move; `undrawn` takes a layer out of moves. */
function tiny(undrawn = {}) {
  const all = ['idle', ...BODY_MOVES];
  const layers = { body: all, shirt: all, hair_short: all, sword: ['idle', ...HELD], sheath_sword: all, bow: ['idle', ...HELD],
    quiver: all, body_argonian: all, horse: [] };
  for (const [layer, anims] of Object.entries(undrawn)) layers[layer] = layers[layer].filter((anim) => !anims.includes(anim));
  return {
    bodies: { male: { anims: { idle: cell(1), ...Object.fromEntries(BODY_MOVES.map((anim) => [anim, cell(FRAMES[anim])])) }, layers } },
    looks: { 482: { body: 'male', gear: ['shirt'], weapon: 'sword', records: [IDLE], own: [] } },
  };
}
/** A person's look on the test's index: a shirt, a sword held, the sword sheathed with everything put away. */
const PERSON = Object.freeze({ base: 482, body: 'male', person: true, gear: ['shirt'], dyes: {}, weapon: 'sword', records: [IDLE], own: [],
  sheath: { gear: ['shirt', 'sheath_sword'], dyes: {} } });
const listedOf = (looks, drop = []) => new Set(forgeLayerPaths(looks).filter((path) => !drop.includes(path)));
const plays = (entries) => [...new Set(entries.map((rec) => `${rec.anim}${rec.worn ? ':worn' : ''}`))].sort();

test('BM1: the body\'s nine moves; the run, the crouch and the jump are drawn held too, the climb worn alone', () => {
  assert.deepEqual([...BODY_MOVES], [...HELD, ...CLIMB]);
  assert.deepEqual(BODY_MOVES.filter(bodyMoveHeld), HELD);
  assert.ok(BODY_MOVES.every(isBodyMove));
  for (const anim of ['idle', 'walk', 'crouch', 'death', 'breathe', null, undefined]) assert.equal(isBodyMove(anim), false, String(anim));
});

test('BM2: a look drawn whole in every move plays each, held and worn where drawn so, five views of the index\'s frames', () => {
  const looks = tiny();
  const entries = bodyMoveEntries(PERSON, listedOf(looks), looks);
  assert.deepEqual(plays(entries), [...HELD, ...HELD.map((a) => `${a}:worn`), ...CLIMB.map((a) => `${a}:worn`)].sort());
  for (const anim of BODY_MOVES) {
    for (const worn of bodyMoveHeld(anim) ? [false, true] : [true]) {
      const views = entries.filter((rec) => rec.anim === anim && !!rec.worn === worn);
      assert.deepEqual(views.map((rec) => rec.view), [0, 1, 2, 3, 4], `${anim} ${worn ? 'worn' : 'held'}: five views`);
      assert.ok(views.every((rec) => rec.frames === FRAMES[anim] && (worn ? rec.worn === 'sheath' : !('worn' in rec))), anim);
    }
  }
  assert.equal(bodyMovePlays(PERSON, 'hang', false, listedOf(looks), looks), false, 'the climb is never held');
  const look = { ...PERSON, own: entries };
  assert.equal(dressedWhole(look, listedOf(looks), looks), true, 'whole with every move');
});

test('BM3: a layer undrawn in one move: that move is not played and the look keeps its whole archive', () => {
  const looks = tiny({ shirt: ['hang'] });
  const listed = listedOf(looks);
  const entries = bodyMoveEntries(PERSON, listed, looks);
  assert.equal(entries.some((rec) => rec.anim === 'hang'), false, 'no hang half dressed');
  assert.ok(entries.some((rec) => rec.anim === 'shimmy'), 'the rest plays');
  assert.equal(dressedWhole({ ...PERSON, own: entries }, listed, looks), true, 'the whole archive kept');
  assert.equal(dressedWhole({ ...PERSON, own: [...entries, { anim: 'hang', view: 0, frames: 1, worn: 'sheath' }] }, listed, looks), false,
    'the hang required would cost the whole look: so it never is');
});

test('BM4: held and worn are gated apart - the weapon in hand, and every piece worn on the body, a sheath too', () => {
  const noSword = tiny({ sword: ['crouch_idle'] });
  const a = plays(bodyMoveEntries(PERSON, listedOf(noSword), noSword));
  assert.ok(!a.includes('crouch_idle') && a.includes('crouch_idle:worn'), 'the sword undrawn crouched: put away it crouches');
  const noSheath = tiny({ sheath_sword: ['jump'] });
  const b = plays(bodyMoveEntries(PERSON, listedOf(noSheath), noSheath));
  assert.ok(b.includes('jump') && !b.includes('jump:worn'), 'the sheath undrawn jumping: held it jumps');
  const quivered = { ...PERSON, sheath: { gear: ['shirt', 'quiver'], dyes: {} } };
  const noQuiver = tiny({ quiver: ['climb'] });
  assert.equal(bodyMovePlays(quivered, 'climb', true, listedOf(noQuiver), noQuiver), false, 'a quiver counts as any layer');
  assert.equal(bodyMovePlays(quivered, 'mantle', true, listedOf(noQuiver), noQuiver), true);
});

test('BM5: a move plays only with both its strips listed, the colour and the depth', () => {
  const looks = tiny();
  for (const depth of [false, true]) {
    const listed = listedOf(looks, [layerPath('male', 'shirt', 'vault', depth)]);
    assert.equal(bodyMovePlays(PERSON, 'vault', true, listed, looks), false, depth ? 'the depth missing' : 'the colour missing');
    assert.equal(bodyMovePlays(PERSON, 'mantle', true, listed, looks), true);
  }
  assert.deepEqual(bodyMoveEntries(PERSON, null, looks), [], 'no listing: no moves');
  const unindexed = { bodies: { male: { anims: { idle: cell(1) }, layers: { body: ['idle'], shirt: ['idle'] } } }, looks: {} };
  assert.deepEqual(bodyMoveEntries(PERSON, listedOf(unindexed), unindexed), [], 'no move in the index: nothing changes');
});

test('BM6: a bow has no twin at rest here, so it plays worn alone; a rider plays none; hair and a beast\'s own body count', () => {
  const looks = tiny();
  const listed = listedOf(looks);
  assert.deepEqual(plays(bodyMoveEntries({ ...PERSON, bow: 'bow' }, listed, looks)), [...HELD.map((a) => `${a}:worn`), ...CLIMB.map((a) => `${a}:worn`)].sort());
  assert.deepEqual(bodyMoveEntries({ ...PERSON, mounted: true }, listed, looks), []);
  const haired = { ...PERSON, hair: { layer: 'hair_short', colour: 0 } };
  assert.equal(bodyMovePlays(haired, 'jump', false, listed, looks), true);
  const bald = tiny({ hair_short: ['jump'] });
  assert.equal(bodyMovePlays(haired, 'jump', false, listedOf(bald), bald), false, 'the hair undrawn jumping');
  const lizard = { ...PERSON, race: 'argonian' };
  assert.equal(bodyMovePlays(lizard, 'hang', true, listed, looks), true);
  const scaleless = tiny({ body_argonian: ['hang'] });
  assert.equal(bodyMovePlays(lizard, 'hang', true, listedOf(scaleless), scaleless), false, 'never a man\'s body under a beast\'s head');
});

test('BM6b: held, a gun\'s run is its own sprint and a crossbow\'s its own port arms, played as the run; put away, the run', () => {
  const RUNS = ['gunrun', 'pistolrun', 'bracerun', 'xbowrun'];
  const looks = tiny();
  for (const anim of RUNS) looks.bodies.male.anims[anim] = cell(4);
  Object.assign(looks.bodies.male.layers, { thunderlock: ['idle', 'gunrun'], pistolet: ['idle', 'pistolrun', 'bracerun'],
    pistolet_l: ['bracerun'], crossbow_steel: ['idle', 'xbowrun'], sheath_crossbow_steel: ['idle', ...BODY_MOVES] });
  for (const layer of ['body', 'shirt', 'sheath_sword']) looks.bodies.male.layers[layer].push(...RUNS);
  const listed = listedOf(looks);
  const rifle = { ...PERSON, weapon: 'thunderlock', gun: 'rifle' };
  const pistol = { ...PERSON, weapon: 'pistolet', gun: 'pistol' };
  const brace = { ...PERSON, weapon: 'pistolet', off: 'pistolet_l', gun: 'brace' };
  const crossbow = { ...PERSON, bow: 'crossbow_steel', sheath: { gear: ['shirt', 'sheath_crossbow_steel'], dyes: {} } };
  for (const [look, anim] of [[rifle, 'gunrun'], [pistol, 'pistolrun'], [brace, 'bracerun'], [crossbow, 'xbowrun']]) {
    assert.equal(bodyMoveDrawn(look, 'run', false), anim, `${anim}: held`);
    assert.equal(bodyMoveDrawn(look, 'run', true), 'run', `${anim}: put away, the run`);
    assert.equal(bodyMoveDrawn(look, 'jump', false), 'jump', 'only the run');
    const own = bodyMoveEntries(look, listed, looks);
    const held = own.filter((rec) => rec.as === 'run');
    assert.deepEqual(held.map((rec) => [rec.anim, rec.view, rec.frames, rec.worn]), [0, 1, 2, 3, 4].map((v) => [anim, v, 4, undefined]), `${anim}: five views as the run`);
    const found = personMove({ ...look, own }, 'run', 2, false);
    assert.equal(own[found].anim, anim, `${anim}: the run asked finds the sprint`);
    assert.equal(own[personMove({ ...look, own }, 'run', 2, true)].anim, 'run', `${anim}: put away, the run`);
  }
  const unlisted = tiny();
  for (const anim of RUNS) unlisted.bodies.male.anims[anim] = cell(4);
  Object.assign(unlisted.bodies.male.layers, { thunderlock: ['idle'] });
  assert.equal(bodyMovePlays(rifle, 'run', false, listedOf(unlisted), unlisted), false, 'no sprint drawn: no held run');
  assert.deepEqual(plays(bodyMoveEntries({ ...PERSON, bow: 'bow' }, listed, looks)).filter((p) => p.startsWith('run')), ['run:worn'],
    'a bow still runs put away alone');
});

test('BM7: the key moves with the moves a look plays; a class look\'s own list never carries one in', () => {
  const looks = tiny();
  const whole = { ...PERSON, own: bodyMoveEntries(PERSON, listedOf(looks), looks) };
  const half = { ...PERSON, own: bodyMoveEntries(PERSON, listedOf(looks, [layerPath('male', 'body', 'hang')]), looks) };
  assert.notEqual(dressedKey(whole), dressedKey(half), 'a move gained is a new look');
  assert.notEqual(dressedKey(whole), dressedKey(PERSON));
  const carried = { ...looks, looks: { 482: { ...looks.looks[482], own: [{ anim: 'breathe', view: 0, frames: 4 }, { anim: 'hang', view: 0, frames: 1 }] } } };
  assert.deepEqual(dressedLook(482, [], { looks: carried }).own.map((rec) => rec.anim), ['breathe'], 'the gate alone adds them');
  // the strip's name is read by the longest move it ends in
  assert.deepEqual(forgeLayerFile('forge/layers/male/body_crouch_idle.png', looks), { path: 'forge/layers/male/body_crouch_idle.png', body: 'male', layer: 'body', anim: 'crouch_idle', depth: false, key: 'forge-layer:male/body_crouch_idle' });
});

/** The game's own index, every layer drawn in the idle drawn in each body move too: the forge's render landed. */
/** The studio's index with the body's moves and the actions on the move taken out, as it stood before they were drawn
 *  (a look gains an action on the move only by the listing, so with them in no look would match its unlisted twin). */
function unlanded() {
  const looks = structuredClone(LOOKS);
  for (const body of ['male', 'female']) {
    const own = looks.bodies[body];
    const moving = (/** @type {string} */ anim) => anim === onTheMove('bow') || (anim !== 'walk' && onTheMove(anim.slice(0, -4)) === anim && !!own.anims[anim.slice(0, -4)]);
    const gone = (/** @type {string} */ anim) => isBodyMove(anim) || moving(anim);
    for (const anim of Object.keys(own.anims).filter(gone)) delete own.anims[anim];
    for (const [layer, anims] of Object.entries(own.layers)) own.layers[layer] = anims.filter((anim) => !gone(anim));
  }
  return looks;
}
function landed(drop = {}) {
  const looks = unlanded();
  for (const body of ['male', 'female']) {
    const own = looks.bodies[body];
    for (const anim of BODY_MOVES) own.anims[anim] = { ...own.anims.idle, frames: FRAMES[anim] };
    for (const [layer, anims] of Object.entries(own.layers)) {
      if (anims.includes('idle') || anims.includes('walk')) anims.push(...BODY_MOVES.filter((anim) => !(drop[layer] ?? []).includes(anim)));
    }
  }
  return looks;
}
const sword = { templateIndex: 120, material: 0 };
const kit = Object.assign([], { [EQUIP_SLOTS.RightHand]: sword });

test('BM8: before the render lands no look changes; after, a person\'s look gains each move drawn whole, by the studio\'s listing', () => {
  const bare = unlanded();
  const before = personDressLook(488, kit, { looks: bare, listed: new Set(forgeLayerPaths(bare)) });
  assert.equal(before.own.some((rec) => isBodyMove(rec.anim)), false, 'the index draws none of them yet');
  assert.equal(dressedKey(before), dressedKey(personDressLook(488, kit, { looks: bare })), 'the same look, the same key');
  const looks = landed();
  const after = personDressLook(488, kit, { looks, listed: new Set(forgeLayerPaths(looks)) });
  for (const anim of BODY_MOVES) {
    assert.ok(personMove(after, anim, 2, true) >= 0, `${anim} worn`);
    assert.equal(personMove(after, anim, 2, false) >= 0, bodyMoveHeld(anim), `${anim} held`);
  }
  const plain = (look) => look.own.filter((rec) => !rec.mirror);   // a mirrored view's twins follow them all (forgeMirror.js)
  assert.deepEqual(plain(after).slice(0, plain(before).length).map((rec) => rec.anim), plain(before).map((rec) => rec.anim), 'the moves last: every other record keeps its place');
  const half = landed({ [after.weapon]: ['crouch_walk'] });
  const cut = personDressLook(488, kit, { looks: half, listed: new Set(forgeLayerPaths(half)) });
  assert.equal(personMove(cut, 'crouch_walk', 0, false), -1, 'its sword undrawn walking crouched: not held');
  assert.ok(personMove(cut, 'crouch_walk', 0, true) >= 0, 'but put away');
  assert.equal(dressedWhole(cut, new Set(forgeLayerPaths(half)), half), true, 'and the look whole');
});

test('BM9: a person\'s archive asks the studio\'s listing for the moves, and a new listing that draws more is a new archive', () => {
  _resetDressed();
  try {
    const looks = landed();
    const all = new Set(forgeLayerPaths(looks));
    const io = (listed) => ({ on: () => true, strips: { listed, strip: async () => null }, register: () => 0, looks });
    const person = { gender: 'male', race: 'Breton', slots: kit };
    const whole = personArchive(person, io(all));
    const less = personArchive(person, io(new Set([...all].filter((path) => !path.includes('_vault')))));
    assert.ok(whole && less);
    assert.notEqual(whole.archive, less.archive, 'the vault drawn or not: two looks');
    assert.equal(personArchive(person, io(all)).archive, whole.archive, 'the same listing, the same archive');
  } finally {
    _resetDressed();
  }
});

test('BM10: a dressed foe runs while pursuing where every layer it stacks is drawn in the run: five records after its class moves, its weapon held', () => {
  const looks = tiny();
  const FOE = Object.freeze({ base: 482, body: 'male', gear: ['shirt'], dyes: {}, weapon: 'sword', records: [IDLE],
    own: Array.from({ length: FORGE_MOVES.run }, () => ({ anim: 'idle', view: 0, frames: 1 })) });
  const ran = foeRunLook(FOE, listedOf(looks), looks);
  assert.deepEqual(ran.own.slice(FORGE_MOVES.run), [0, 1, 2, 3, 4].map((view) => ({ anim: 'run', view, frames: FRAMES.run })), 'the run, last, every view');
  assert.ok(dressedWhole(ran, listedOf(looks), looks), 'the look whole with it');
  assert.notEqual(dressedKey(ran), dressedKey(FOE), 'a new look');
  assert.equal(foeRunLook(FOE, listedOf(tiny({ sword: ['run'] })), tiny({ sword: ['run'] })), FOE, 'its weapon not drawn in the run: none');
  assert.equal(foeRunLook(FOE, listedOf(looks, [layerPath('male', 'shirt', 'run', true)]), looks), FOE, 'a strip unlisted: none');
  const reload = { ...FOE, own: [...FOE.own, ...[0, 1, 2, 3, 4].map((view) => ({ anim: 'jump', view, frames: 3 }))] };
  assert.equal(foeRunLook(reload, listedOf(looks), looks), reload, 'more own records than the class moves (a gun\'s reload): none');
  assert.equal(foeRunLook({ ...FOE, bow: 'bow' }, listedOf(looks), looks).own.length, FORGE_MOVES.run, 'a bow has no twin at rest: none');
  assert.equal(foeRunLook({ ...FOE, weapon: null }, listedOf(looks), looks).own.length, FORGE_MOVES.run, 'nothing in its fist: none');
  assert.equal(foeRunLook(null, listedOf(looks), looks), null);
});

test('BM11: the cast\'s spark, worn with the weapon put away, never holds a body move back: it is drawn in the cast alone (mutant: the spark weighed as gear in every move)', () => {
  const looks = tiny();
  looks.bodies.male.anims.cast = cell(4);
  looks.bodies.male.layers.spark = ['cast'];
  const sparked = { ...PERSON, sheath: { gear: [...PERSON.sheath.gear, 'spark'], dyes: {} } };
  const listed = listedOf(looks);
  for (const anim of BODY_MOVES) assert.equal(bodyMovePlays(sparked, anim, true, listed, looks), true, `${anim} worn`);
  const unshirted = tiny({ shirt: ['run'] });
  unshirted.bodies.male.layers.spark = ['cast'];
  assert.equal(bodyMovePlays(sparked, 'run', true, listedOf(unshirted), unshirted), false, 'what is worn still weighs');
});
