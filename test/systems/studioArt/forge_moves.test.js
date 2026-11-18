// The sprite forge's own animations of a class archive (tools/sprite-forge/poses.py `OWN`) - a death, the
// body fallen, a parry, a war cry and a breathing idle - as an archive of their own, 39000 plus the class archive's.
//
//   - the number: the forge's own archives are a registered block past TEXTURE.511; a view for each orientation
//   - the body: a forged foe drawn alive a moment ago falls, once, from the view it was seen in; one laid down later
//     lies fallen; any other lies as its classic corpse
//   - the fall: a corpse of the forge's plays once and holds its last frame
//   - the size: the forge's own pictures stand by the class records' scale, through the texture door
//   - the drive: MobileUnit stamps when it was last drawn alive
//   - the keys: each animation's captured frames, every joint turned, from a clip free to pass on
//   - the blows: three strokes a hold, nine frames each, on the swing's own clock, each stroke Quaternius's captured clip; a look's
//     own hold's, the thrust standing in until drawn
//   - (ARENA2) every forged class archive's records carry that scale
//
// The pictures the tests make are their own (tools/pngIO.mjs): no game data.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { writePng, readPng } from '../../../tools/pngIO.mjs';
import {
  FORGE_MOVES_ARCHIVE, FORGE_MOVES, FORGE_DEATH_FPS, FORGE_MOVES_SCALE, forgeMovesArchive, forgeMovesScale,
  hasForgeMove, forgeMoveView, wornHas, BLOW_STROKES, BLOW_HOLDS, FORGE_BLOW, CLASS_HOLD, blowFrameAt, blowRecords, blowDrawn,
  blowMove, blowSlot, holdOf, strokeOfState,
} from '../../../src/systems/studioArt/forgeMoves.js';
import { pseudoArchiveOwner } from '../../../src/world/eliteGates/pseudoArchives.js';
import { corpseFlatOf, corpseTextureOf, mintCorpseMarker, FRESH_FALL_MS } from '../../../src/scenes/corpseMarker.js';
import { WEAPON_HANDS } from '../../../src/characters/equipRules.js';
import { setValue } from '../../../src/systems/settings/settings.js';
import {
  clearVendorTextures, clearTextureReplacements, preloadTextureArchive, setBundleTextures, setTextureDeriveContext,
  vendorTextureStandIn,
} from '../../../src/systems/textureReplacement.js';
import { installStudioArt, studioUrl, _resetStudioArt, STUDIO_INDEX, studioWorn, studioPaints } from '../../../src/systems/studioArt/studioArt.js';
import { MobileUnit } from '../../../src/characters/mobile/mobileUnit.js';
import { ENEMY_BASICS } from '../../../src/characters/enemy/enemyBasics.js';
import { TextureFile } from '../../../src/formats/textureFile.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const SPECS = join(root, 'tools/sprite-forge/specs');
const specs = readdirSync(SPECS).filter((f) => /^\d+\.json$/.test(f)).sort()
  .map((f) => JSON.parse(readFileSync(join(SPECS, f), 'utf8')));
const ARENA2 = process.env.ARENA2_PATH;
/** poses.py's `OWN`, read from the forge: each animation's frames, in order. */
const OWN = [...readFileSync(join(root, 'tools/sprite-forge/poses.py'), 'utf8').match(/^OWN = \{([^}]*)\}/m)[1]
  .matchAll(/'(\w+)': (\d+)/g)].map((m) => [m[1], Number(m[2])]);
/** A listing's entries for `archive`'s own records (studioWorn's shape). */
const wornFor = (archive, records) => records.map((record) => ({ archive: FORGE_MOVES_ARCHIVE + archive, record, frame: 0 }));
/** A forged foe of class archive 482: its MobileUnit last drawn `ago` ms before `now`, turned to `orientation`. */
const foe = (ago, orientation = 0, now = 10_000) => ({
  mobileArchive: 482, mobileType: 141,
  mobile: { drivenAt: now - ago, orientation, basics: { corpseTexture: { archive: 380, record: 1 } } },
});

test('FM2: the forge\'s own archives are a registered block past TEXTURE.511; each orientation is drawn from the nearest of five views', () => {
  assert.equal(forgeMovesArchive(482), 39482);
  assert.equal(pseudoArchiveOwner(39482)?.name, 'FORGE_MOVES_ARCHIVE');
  assert.equal(pseudoArchiveOwner(FORGE_MOVES_ARCHIVE + 511)?.name, 'FORGE_MOVES_ARCHIVE', 'room for every classic archive');
  for (const bad of [0, 512, 482.5, null, '482']) assert.equal(forgeMovesArchive(bad), null, `${bad}`);
  assert.equal(forgeMovesScale(39482), FORGE_MOVES_SCALE);
  assert.equal(forgeMovesScale(482), null, 'a class archive\'s own pictures keep their records\'');
  assert.equal(forgeMovesScale(FORGE_MOVES_ARCHIVE), null);
  assert.deepEqual(forgeMovesScale(39264, (b) => b === 264), { width: 0, height: 0 },
    'a monster\'s own stand by its records\' scale 0, as the beast forge draws them');
  assert.equal(forgeMovesScale(39482, (b) => b === 264), FORGE_MOVES_SCALE, 'a class archive\'s keep the class records\'');
  const views = [0, 1, 2, 3, 4, 5, 6, 7].map((o) => forgeMoveView('death', o));
  assert.deepEqual(views.map((v) => v.record), [0, 1, 2, 3, 4, 3, 2, 1]);
  assert.deepEqual(views.map((v) => v.flip), [false, false, false, false, false, true, true, true]);
  assert.equal(forgeMoveView('parry', 2).record, 12);
  assert.equal(forgeMoveView('fallen', -1).record, 6, 'an orientation wraps');
  assert.equal(hasForgeMove(482, 'death', wornFor(482, [0])), true);
  assert.equal(hasForgeMove(482, 'death', wornFor(482, [1])), false, 'its front view\'s record is what says it');
  assert.equal(hasForgeMove(482, 'death', wornFor(488, [0])), false, 'another archive\'s');
  assert.equal(hasForgeMove(482, 'dance', wornFor(482, [0])), false, 'no such animation');
});

test('FM2b: a list of pictures is asked by archive and record, read once; a list grown in place is read again', () => {
  const worn = wornFor(482, [0]);
  assert.equal(hasForgeMove(482, 'death', worn), true);
  assert.equal(hasForgeMove(482, 'parry', worn), false);
  worn.push(...wornFor(482, [FORGE_MOVES.parry]));
  assert.equal(hasForgeMove(482, 'parry', worn), true, 'grown: read again');
  assert.equal(wornHas(worn, FORGE_MOVES_ARCHIVE + 482, 0), true);
  assert.equal(wornHas(worn, 482, 0), false, 'the class archive is not its own moves');
  assert.equal(wornHas(null, 482, 0), false);
  assert.equal(hasForgeMove(482, 'death', undefined), false);
});

test('FM3: a forged foe drawn alive a moment ago falls from the view it was seen in; one laid down later lies fallen; any other lies as its classic corpse', () => {
  const worn = wornFor(482, [0, 5]);
  const now = 10_000;
  const fresh = corpseFlatOf(foe(16, 2, now), now, worn);
  assert.deepEqual(fresh, { archive: 39482, record: FORGE_MOVES.death + 2, oneShot: true, fps: FORGE_DEATH_FPS });
  const mirrored = corpseFlatOf(foe(16, 6, now), now, worn);
  assert.equal(mirrored.record, FORGE_MOVES.death + 2, 'a mirrored side: the nearest view');
  assert.equal(mirrored.flip, true, 'drawn mirrored, as it stood');
  const late = corpseFlatOf(foe(FRESH_FALL_MS + 1, 1, now), now, worn);
  assert.deepEqual([late.archive, late.record], [39482, FORGE_MOVES.fallen + 1], 'a save\'s body lies fallen');
  const never = { ...foe(0, 0, now), mobile: { ...foe(0).mobile, drivenAt: undefined } };
  assert.equal(corpseFlatOf(never, now, worn).record, FORGE_MOVES.fallen, 'a unit never drawn lies fallen');
  assert.deepEqual(corpseFlatOf(foe(16, 0, now), now, []), { archive: 380, record: 1 }, 'no forged death: the classic corpse');
  assert.deepEqual(corpseFlatOf(foe(FRESH_FALL_MS + 1, 0, now), now, wornFor(482, [0])), { archive: 380, record: 1 }, 'no fallen picture: the classic corpse');
  const street = { archive: 482, mobileType: 141, mobile: foe(16, 0, now).mobile };
  assert.equal(corpseFlatOf(street, now, worn).archive, 39482, 'a street foe names its archive `archive`');
  const row = ENEMY_BASICS[141];
  assert.deepEqual(corpseFlatOf({ mobileArchive: 482, mobileType: 141 }, now, []), corpseTextureOf({ mobileType: 141 }));
  assert.ok(row?.corpseTexture, 'the class row names a corpse');
});

test('FM4: a corpse of the forge\'s plays its fall once and holds its last frame; a classic corpse loops as it did', async () => {
  const t = { recordCount: 25, getFrameCount: () => 5, getSize: () => ({ width: 64, height: 32 }), getScale: () => ({ width: 0, height: 0 }) };
  const renderer = { createBillboardBatch: () => ({ frame: 0 }) };
  const uploaded = [];
  const mint = (corpseTexture) => mintCorpseMarker({
    renderer, getTexture: async () => t, uploadRecordFrame: (a, r, f) => uploaded.push(`${a}_${r}-${f}`), corpseTexture, feet: [0, 0, 0],
  });
  const fall = await mint({ archive: 39482, record: 2, oneShot: true, fps: FORGE_DEATH_FPS });
  assert.deepEqual(uploaded.sort(), [0, 1, 2, 3, 4].map((f) => `39482_2-${f}`), 'every frame up');
  assert.equal(fall.anim.fps, FORGE_DEATH_FPS);
  const seen = [fall.anim.frame];
  for (let i = 0; i < 12; i++) seen.push(fall.anim.tick(1 / FORGE_DEATH_FPS));
  assert.deepEqual(seen.slice(0, 5), [0, 1, 2, 3, 4]);
  assert.ok(seen.slice(4).every((f) => f === 4), `the body stays down: ${seen}`);
  const classic = await mint({ archive: 380, record: 1 });
  const loop = [classic.anim.frame];
  for (let i = 0; i < 6; i++) loop.push(classic.anim.tick(1 / 5));
  assert.deepEqual(loop, [0, 1, 2, 3, 4, 0, 1], 'a classic corpse of five frames loops');
  const mirrored = await mint({ archive: 39482, record: 2, oneShot: true, fps: FORGE_DEATH_FPS, flip: true });
  assert.ok(mirrored.size.w < 0 && fall.size.w > 0, 'a mirrored fall\'s billboard turned over, its width kept');
  assert.equal(-mirrored.size.w, fall.size.w);
});

test('FM5: the studio gives the forge\'s own pictures the class records\' scale, and the texture door answers it', async () => {
  const reset = () => {
    _resetStudioArt(); clearVendorTextures(); clearTextureReplacements(); setBundleTextures([]);
    setValue('Enhancements', 'AssetInjection', 'True');
    setTextureDeriveContext({ classicRgba: async () => null });
  };
  reset();
  try {
    const png = writePng({ width: 9, height: 4, data: Uint8Array.from({ length: 9 * 4 * 4 }, (_, i) => (i % 4 === 3 ? 255 : 90)) });
    const files = ['forge/482/39482_0-0.png', 'forge/482/39482_0-1.png', 'forge/482/39482_5-0.png'];
    const fetch = async (url) => {
      if (url === studioUrl(STUDIO_INDEX)) return new Response(JSON.stringify({ studio: 1, files }), { status: 200 });
      if (files.some((p) => url === studioUrl(p))) return new Response(Uint8Array.from(png), { status: 200 });
      return new Response('not here', { status: 404 });
    };
    const before = studioPaints();
    assert.equal(before.length, 0, 'nothing listed yet');
    assert.equal(await installStudioArt({ fetch, decode: async (b) => readPng(b) }), 3);
    assert.equal(hasForgeMove(482, 'death', studioWorn()), true);
    assert.equal(hasForgeMove(482, 'fallen', studioWorn()), true);
    // every forged foe asks it every frame: one list until the studio's pictures change, never written
    const paints = studioPaints();
    assert.notEqual(paints, before, 'the install made it again');
    assert.equal(studioPaints(), paints, 'the same list each ask');
    assert.ok(Object.isFrozen(paints));
    assert.equal(hasForgeMove(482, 'death', paints), true);
    await preloadTextureArchive(39482, { decode: async (b) => readPng(b) });
    const t = vendorTextureStandIn(39482);
    assert.equal(t.recordCount, 6);
    assert.equal(t.getFrameCount(0), 2);
    assert.deepEqual(t.getSize(0), { width: 9, height: 4 });
    assert.deepEqual(t.getScale(0), FORGE_MOVES_SCALE, 'as big as the class records stand');
    assert.deepEqual(t.getScale(5), FORGE_MOVES_SCALE);
  } finally {
    reset();
  }
});

test('FM6: MobileUnit stamps when it was last drawn alive', () => {
  const unit = new MobileUnit(141, ENEMY_BASICS[141], () => 4, () => 0.5, 'male');
  assert.equal(unit.drivenAt, undefined, 'never drawn');
  const before = globalThis.performance.now();
  unit.update(0.016, {}, 0, [0, 0, 0], [0, 0, 5]);
  assert.ok(unit.drivenAt >= before && unit.drivenAt <= globalThis.performance.now(), `${unit.drivenAt}`);
});

test('FM8: each of the forge\'s own animations plays captured keys: a key a frame, every joint a turn, the body\'s travel, and the clip it came from, free to pass on', () => {
  const moves = JSON.parse(readFileSync(join(root, 'tools/sprite-forge/specs/moves.json'), 'utf8'));
  const joints = ['pelvis', 'spine', 'chest', 'neck', 'head', ...['clav', 'uarm', 'farm', 'hand', 'thigh', 'shin', 'foot']
    .flatMap((j) => [`${j}_L`, `${j}_R`])];
  for (const [anim, frames] of OWN) {
    if (anim === 'fallen') { assert.ok(!moves.fallen, 'the body fallen is the death\'s last frame'); continue; }
    const m = moves[anim];
    assert.ok(m, `${anim} has keys`);
    assert.equal(m.keys.length, frames, `${anim}: a key a frame`);
    assert.equal(m.picked.length, frames, `${anim}: the frames picked`);
    assert.match(m.source, /CC0/, `${anim}: ${m.source}`);
    assert.ok(m.clip, anim);
    for (const [k, key] of m.keys.entries()) {
      for (const j of joints) {
        const q = key[j];
        assert.ok(Array.isArray(q) && q.length === 4, `${anim} ${k} ${j}`);
        assert.ok(Math.abs(Math.hypot(...q) - 1) < 1e-3, `${anim} ${k} ${j}: a turn, |q| ${Math.hypot(...q)}`);
      }
      assert.ok(key.travel.length === 2 && key.travel.every(Number.isFinite), `${anim} ${k} travel`);
      assert.ok(Math.hypot(...key.travel) < 1.5, `${anim} ${k}: the body stays near where it stood`);
    }
  }
});

test('FM7 (ARENA2): every forged class archive\'s records carry the scale the forge\'s own stand by', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, () => {
  for (const spec of specs) {
    const t = new TextureFile();
    t.load(new Uint8Array(readFileSync(join(ARENA2, `TEXTURE.${spec.archive}`))), `TEXTURE.${spec.archive}`, null);
    for (let r = 0; r < t.recordCount; r++) {
      if (!t.getSize(r).width) continue;   // the City Watch's empty records
      assert.deepEqual(t.getScale(r), { ...FORGE_MOVES_SCALE }, `${spec.archive} record ${r}`);
    }
  }
});

/** blows.py's tables, read from the forge: a tuple of names, a number, a dict of names to names. */
const BLOWS_PY = readFileSync(join(root, 'tools/sprite-forge/blows.py'), 'utf8');
const pyTuple = (name) => [...BLOWS_PY.match(new RegExp(`^${name} = \\(([^)]*)\\)`, 'm'))[1].matchAll(/'(\w+)'/g)].map((m) => m[1]);
const pyNumber = (name) => Number(BLOWS_PY.match(new RegExp(`^${name} = (\\d+)`, 'm'))[1]);
const pyNames = (name) => Object.fromEntries([...BLOWS_PY.match(new RegExp(`^${name} = \\{([^}]*)\\}`, 'm'))[1]
  .matchAll(/'(\w+)': '(\w+)'/g)].map((m) => [m[1], m[2]]));

test('FM9: the blows, three strokes for each hold, nine frames each landing on the fifth, alike in the forge and the game; the run stays last', () => {
  assert.deepEqual(pyTuple('STROKES'), [...BLOW_STROKES], 'blows.py STROKES, in the game\'s order');
  assert.deepEqual(pyTuple('HOLDS'), [...BLOW_HOLDS], 'blows.py HOLDS');
  assert.deepEqual({ frames: pyNumber('FRAMES'), at: pyNumber('AT') }, { ...FORGE_BLOW });
  assert.deepEqual(pyNames('CLASS_HOLD'), { ...CLASS_HOLD }, 'a class look\'s hold, alike in the forge and the game');
  for (const [i, stroke] of BLOW_STROKES.entries()) {
    assert.equal(blowSlot(stroke), `blow${stroke}`);
    assert.equal(FORGE_MOVES[blowSlot(stroke)], FORGE_MOVES.swing2h + 5 * (1 + i), `${stroke}: after the attacks, five views each`);
  }
  assert.equal(blowMove('side', 'pair'), 'sidepair', 'a blow\'s move is its stroke and its hold, as the forge names it');
  assert.deepEqual(Object.entries(FORGE_MOVES).at(-1), ['run', 55], 'the run last: a look\'s records before it keep their places');
  const moves = JSON.parse(readFileSync(join(root, 'tools/sprite-forge/specs/moves.json'), 'utf8'));
  assert.match(BLOWS_PY, /^CAPTURED = \{f'\{stroke\}\{hold\}': f'\{stroke\}1h' for stroke in STROKES for hold in HOLDS\}/m,
    'blows.py CAPTURED: each stroke\'s clip in every hold');
  for (const stroke of BLOW_STROKES) {
    const key = `${stroke}1h`;
    assert.equal(moves[key]?.keys.length, FORGE_BLOW.frames, `${stroke}: its captured keys, a frame each`);
    assert.match(moves[key].source, /Quaternius.*CC0/, `${stroke}: Quaternius's, CC0`);
  }
});

test('FM10: a blow\'s frame on its swing\'s clock: up to the landing frame by the hit, the landing frame on it, the rest after, the last held', () => {
  const { frames, at } = FORGE_BLOW;
  const seen = Array.from({ length: 41 }, (_, i) => blowFrameAt(i * 0.025, 0.4, 0.3));
  assert.equal(seen[0], 0, 'from its guard');
  assert.equal(blowFrameAt(0.4, 0.4, 0.3), at, 'the landing frame on the hit');
  assert.ok(seen.slice(0, 16).every((f) => f < at), 'never the blow before the hit');
  assert.deepEqual([...new Set(seen)], Array.from({ length: frames }, (_, i) => i), 'every frame, in order');
  assert.equal(blowFrameAt(5, 0.4, 0.3), frames - 1, 'the guard held');
  assert.equal(blowFrameAt(0, 0, 0.3), at, 'a blow at once lands at once');
  assert.equal(blowFrameAt(0.4 + 0.3 * 0.74, 0.4), 7, 'its recovery three-quarters of the time to the hit by default');
});

test('FM11: a look\'s strokes hold its hold\'s blows, the thrust standing in for one not drawn, every other record in its place; the swing picks the stroke', () => {
  const own = [...Object.entries(FORGE_MOVES)].flatMap(([anim, at]) => [0, 1, 2, 3, 4].map((view) => ({ anim, view, frames: 6, at })))
    .sort((a, b) => a.at - b.at).map(({ anim, view, frames }) => ({ anim, view, frames }));
  const laid = blowRecords(own, 'haft', (stroke) => stroke !== 'side');
  assert.equal(laid.length, own.length);
  assert.deepEqual(laid[FORGE_MOVES.blowover + 3], { anim: 'overhaft', view: 3, frames: 9 });
  assert.deepEqual(laid[FORGE_MOVES.blowthrust], { anim: 'thrusthaft', view: 0, frames: 9 });
  assert.deepEqual(laid[FORGE_MOVES.blowside + 1], { anim: 'thrust', view: 1, frames: 6, stands: 'blowside' }, 'a stroke not drawn: the thrust stands in');
  const look = { own: laid, hold: 'haft' };
  assert.ok(blowDrawn(look, 'over') && blowDrawn(look, 'thrust') && !blowDrawn(look, 'side') && !blowDrawn(look, null));
  assert.ok(!blowDrawn({ own: laid, hold: '1h' }, 'over'), 'another hold\'s blow is not drawn');
  assert.deepEqual(laid.slice(0, FORGE_MOVES.blowover), own.slice(0, FORGE_MOVES.blowover));
  assert.deepEqual(laid.slice(FORGE_MOVES.run), own.slice(FORGE_MOVES.run), 'the run where it was');
  assert.ok(blowRecords(own, null).slice(FORGE_MOVES.blowover, FORGE_MOVES.run).every((rec) => rec.stands), 'no hold: every stroke stood in for');
  assert.deepEqual(blowRecords(own.slice(0, 40), '1h'), own.slice(0, 40), 'a list without the strokes as it was');
  assert.deepEqual([113, 116, 120, 122, 123, 124, 125, 126, 127, 128, 115, 129].map((templateIndex) => holdOf({ templateIndex })),
    ['1h', '1h', '1h', 'hilt', 'hilt', '1h', 'haft', 'haft', '1h', 'haft', 'staff', null],
    'a dagger, a sword, a mace and a battle axe in one hand; a claymore and a dai-katana on the hilt; a flail, a warhammer and a war axe on the haft; a staff in both hands; a bow none');
  for (const [t, hands] of Object.entries(WEAPON_HANDS)) {   // the hold follows the hands the game holds a weapon in
    const hold = holdOf({ templateIndex: Number(t) });
    if (hold) assert.equal(hold !== '1h', hands === 'Both', `template ${t} (${hands}) strikes in ${hold}`);
  }
  assert.equal(holdOf(null), null);
  // the swing's stroke, as the owner's designs name it: down the overhead, up the thrust, left, right or a diagonal the side cut
  assert.deepEqual(['StrikeDown', 'StrikeUp', 'StrikeLeft', 'StrikeRight', 'StrikeDownLeft', 'StrikeDownRight', 'Idle', null].map(strokeOfState),
    ['over', 'thrust', 'side', 'side', 'side', 'side', null, null]);
});

test('FM12: the class looks hold the strokes, the thrust standing in until their hold\'s blow is drawn, the run last', () => {
  const looks = JSON.parse(readFileSync(join(root, 'src/systems/studioArt/forgeLooks.json'), 'utf8')).looks;
  for (const [archive, look] of Object.entries(looks)) {
    for (const stroke of BLOW_STROKES) {
      for (let view = 0; view < 5; view++) {
        const rec = look.own[FORGE_MOVES[blowSlot(stroke)] + view];
        assert.equal(rec.view, view, `${archive} ${stroke}`);
        assert.ok(rec.stands ? rec.stands === blowSlot(stroke) : rec.anim === blowMove(stroke, CLASS_HOLD[look.weapon]), `${archive} ${stroke} ${view}: ${JSON.stringify(rec)}`);
      }
    }
    if (look.own.length > FORGE_MOVES.run) assert.equal(look.own[FORGE_MOVES.run].anim, 'run', `${archive}: the run at its record`);
  }
});
