// The forge's people stand in only for the art the game ships (systems/studioArt/forgeYields.js): a picture the player
// chose on the Replacements pane, a loose pack's and an attached mod's outrank them. Where one draws a class archive its
// foes keep it - no dress, no bow, no own moves, no forged fall, none of the class look's composed records - and a
// player drawn as that class keeps it too; where one draws a body's corpse, the body falls as it; and an Eye of the
// Beholder body picture the player replaced outranks the dress.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ownArtCovers, ownArtDraws, _resetForgeYields } from '../../../src/systems/studioArt/forgeYields.js';
import { setPlayerReplacements, clearTextureReplacements } from '../../../src/systems/textureReplacement.js';
import { setShippedDfmods, _resetDfmodForTests } from '../../../src/systems/dfmodTextures.js';
import { setValue } from '../../../src/systems/settings/settings.js';
import { standingTexture, wieldForgedWeapon } from '../../../src/characters/enemy/foeWeapon.js';
import { ownMoveFrame } from '../../../src/characters/enemy/foeOwnMoves.js';
import { FORGE_MOVES, FORGE_MOVES_ARCHIVE, DRESSED_ARCHIVE } from '../../../src/systems/studioArt/forgeMoves.js';
import { corpseFlatOf, corpseSize } from '../../../src/scenes/corpseMarker.js';
import { corpseTextureFor, dressedCorpseOf, classBodyOf } from '../../../src/net/remotePlayers.js';
import { spriteFor } from '../../../src/player/eyeOfTheBeholder/eotbSprite.js';
import { forgeLookEntries } from '../../../src/systems/studioArt/forgeLayers.js';

/** A Warrior (mobile type 143): its class archive 488, its body TEXTURE.380 record 1. */
const WARRIOR = 143, CLASS = 488;
const own = (archive, record, frame = 0) => ({ archive, record, frame, stamp: 1, load: async () => new Uint8Array(1) });
function fresh() {
  _resetDfmodForTests();
  clearTextureReplacements();
  setPlayerReplacements([]);
  _resetForgeYields();
}
/** A mod the player attached (through the shipped door, which registers its names as an attached copy's), carrying
 *  `names`, with Replace Game Artwork on. */
function attachMod(names) {
  setValue('Enhancements', 'AssetInjection', 'True');
  const client = { rgba: async () => ({ width: 1, height: 1, data: new Uint8Array(4) }), close() {} };
  setShippedDfmods([{ key: 'dfmod/people.dfmod', index: { title: 'People', textures: names.map((n) => [n, 1, 1]), arrays: [], xml: {} }, open: () => client, on: true }]);
}

test('FORGE-YIELDS: a class archive is covered where the player chose a picture of any of its records and frames, or a mod carries one; a flat where its own picture is the player\'s or a mod\'s; the forge\'s own archives never are; a change of the door is read again (mutants: the player\'s pictures unread; the mods unread; the answer kept past a change)', () => {
  fresh();
  try {
    assert.equal(ownArtCovers(CLASS), false, 'nothing chosen: the forge draws');
    setPlayerReplacements([own(CLASS, 7, 3)]);
    assert.equal(ownArtCovers(CLASS), true, 'one frame of one record chosen: covered');
    assert.equal(ownArtCovers(CLASS - 1), false, 'another archive is not');
    assert.equal(ownArtCovers(DRESSED_ARCHIVE), false, 'a dressed look\'s archive is the forge\'s own');
    assert.equal(ownArtCovers(null), false);
    setPlayerReplacements([]);
    assert.equal(ownArtCovers(CLASS), false, 'let go: read again');
    attachMod([`${CLASS}_12-0`]);
    assert.equal(ownArtCovers(CLASS), true, 'a mod carries a record of it');
    setValue('Enhancements', 'AssetInjection', 'False');
    assert.equal(ownArtCovers(CLASS), false, 'Replace Game Artwork off: the mod draws nothing, so neither does it cover');
    setPlayerReplacements([own(182, 11)]);
    assert.equal(ownArtDraws(182, 11), true, 'a flat the player chose');
    assert.equal(ownArtDraws(182, 12), false);
  } finally { setValue('Enhancements', 'AssetInjection', 'False'); fresh(); }
});

test('FORGE-YIELDS: a class foe the player\'s own art or a mod draws keeps its class archive - it stands on it, is never moved to a dressed look or a bow, and plays no own move (mutants: the stand dressed; the billboard moved; the breath played)', async () => {
  fresh();
  try {
    const asked = [];
    const getTexture = async (archive) => { asked.push(archive); return { archive }; };
    const dress = () => DRESSED_ARCHIVE;
    const entity = { weapon: null };
    assert.deepEqual(await standingTexture(CLASS, entity, getTexture, () => true, dress), { archive: CLASS }, 'stands on its class archive whatever the forge holds');
    setPlayerReplacements([own(CLASS, 0, 0)]);
    _resetForgeYields();
    asked.length = 0;
    const tex = await standingTexture(CLASS, { weapon: null }, getTexture, () => true, () => { throw new Error('dressed'); });
    assert.deepEqual([tex, asked], [{ archive: CLASS }, [CLASS]], 'covered: its class archive alone, never dressed');
    const batch = { archive: CLASS };
    wieldForgedWeapon(batch, { weapon: null }, getTexture, () => true, () => { throw new Error('dressed'); });
    await new Promise((r) => setTimeout(r, 5));
    assert.equal(batch.archive, CLASS, 'its billboard keeps the class archive');
    // its own moves: the breath stands in for the idle only where the archive is the forge's
    const worn = [{ archive: FORGE_MOVES_ARCHIVE + CLASS, record: FORGE_MOVES.breathe }];
    const texOf = () => ({ recordCount: 50, getSize: () => ({ width: 10, height: 10 }) });
    const foe = { mobile: { state: 'idle', orientation: 0 }, batch: { archive: CLASS } };
    const out = { record: 3, frame: 0 };
    assert.equal(ownMoveFrame(foe, out, worn, 1000, texOf), out, 'covered: the class records\' frame');
    assert.equal(foe.batch.archive, CLASS);
    setPlayerReplacements([]);
    const breath = ownMoveFrame(foe, out, worn, 1000, texOf);
    assert.notEqual(breath, out, 'the forge\'s again: it breathes');
    assert.equal(foe.batch.archive, FORGE_MOVES_ARCHIVE + CLASS);
  } finally { fresh(); }
});

test('FORGE-YIELDS: a body falls as its classic corpse where the player\'s own art or a mod draws its class archive or that corpse; else as the forge\'s fall, mirrored for a side drawn mirrored (mutants: the class archive unread; the corpse unread)', () => {
  fresh();
  try {
    const now = 5000;
    const worn = [{ archive: FORGE_MOVES_ARCHIVE + CLASS, record: FORGE_MOVES.death }];
    const foe = { mobileArchive: CLASS, mobileType: WARRIOR, mobile: { drivenAt: now, orientation: 6 }, batch: { archive: CLASS } };
    const fall = corpseFlatOf(foe, now, worn);
    assert.equal(fall.archive, FORGE_MOVES_ARCHIVE + CLASS, 'the forge\'s fall');
    assert.equal(fall.flip, true, 'seen from its left: mirrored');
    setPlayerReplacements([own(CLASS, 2, 1)]);
    assert.deepEqual(corpseFlatOf(foe, now, worn), { archive: 380, record: 1 }, 'its class archive covered: the classic corpse');
    setPlayerReplacements([own(380, 1)]);
    assert.deepEqual(corpseFlatOf(foe, now, worn), { archive: 380, record: 1 }, 'its corpse the player\'s: that corpse');
  } finally { fresh(); }
});

test('FORGE-YIELDS: a peer drawn as a class falls in its dress or the forge\'s fall only where neither the player\'s own art nor a mod draws its class body (mutants: the fallen dress kept; the forged fall kept)', () => {
  fresh();
  try {
    const look = { class: 'Warrior', gender: 'male' };
    const { archive } = classBodyOf(look);
    assert.equal(archive, CLASS);
    const worn = [{ archive: FORGE_MOVES_ARCHIVE + CLASS, record: FORGE_MOVES.fallen }];
    assert.equal(corpseTextureFor(look, worn).archive, FORGE_MOVES_ARCHIVE + CLASS, 'the forge\'s fall');
    let asked = 0;
    const archiveOf = () => { asked++; return null; };
    dressedCorpseOf(look, true, {}, archiveOf);
    assert.equal(asked, 1, 'its dress is asked');
    setPlayerReplacements([own(CLASS, 0, 0)]);
    assert.deepEqual(corpseTextureFor(look, worn), { archive: 380, record: 1 }, 'covered: the classic corpse');
    assert.equal(dressedCorpseOf(look, true, {}, archiveOf), null);
    assert.equal(asked, 1, 'and its dress never asked');
  } finally { fresh(); }
});

test('FORGE-YIELDS: an Eye of the Beholder body picture the player replaced outranks the dress, on foot and in the saddle; any other picture is the dress\'s (mutants: the dress first; the saddle\'s picture unread)', () => {
  fresh();
  try {
    const look = { dressed: DRESSED_ARCHIVE, dressedBase: 487, dressedRide: DRESSED_ARCHIVE, dressedRideBase: 487, onFoot: 0 };
    const plain = spriteFor('Move', 2, 3, { onFoot: 0 });
    assert.equal(spriteFor('Move', 2, 3, look).archive, DRESSED_ARCHIVE, 'nothing replaced: the dress');
    setPlayerReplacements([own(plain.archive, plain.record, plain.frame)]);
    const drawn = spriteFor('Move', 2, 3, look);
    assert.deepEqual([drawn.archive, drawn.record, drawn.frame, drawn.key], [plain.archive, plain.record, plain.frame, plain.key], 'replaced: the player\'s picture');
    assert.equal(spriteFor('Move', 2, 2, look).archive, DRESSED_ARCHIVE, 'a frame not replaced: the dress');
    const rider = spriteFor('MoveHorse', 4, 1, { onFoot: 0 });
    setPlayerReplacements([own(rider.archive, rider.record, rider.frame)]);
    assert.equal(spriteFor('MoveHorse', 4, 1, look).archive, rider.archive, 'in the saddle too');
  } finally { fresh(); }
});

test('FORGE-YIELDS: the class look\'s own composed records yield, each to a mod\'s picture of it, and all of them where the player\'s own art or a mod draws any picture of the archive (mutants: never gated; never yielding)', () => {
  fresh();
  try {
    const all = { has: () => true };
    const entries = forgeLookEntries([], { bytes: async () => null, decode: async () => null }, undefined, { listed: all, strip: async () => null });
    const mine = entries.filter((e) => e.archive === CLASS);
    assert.ok(mine.length > 0, 'the class look composes its records');
    assert.ok(mine.every((e) => e.yields === true && typeof e.gate === 'function'), 'each yields and is gated');
    assert.equal(mine[0].gate(), true, 'nothing of the player\'s or a mod\'s: worn');
    setPlayerReplacements([own(CLASS, 9, 0)]);
    assert.equal(mine[0].gate(), false, 'the archive covered: none worn');
    const own2 = entries.filter((e) => e.archive === FORGE_MOVES_ARCHIVE + CLASS);
    assert.ok(own2.length > 0 && own2.every((e) => e.gate == null), 'its own moves\' archive is the forge\'s alone, asked by the foe');
  } finally { fresh(); }
});

test('FORGE-YIELDS: a body seen from its left lies mirrored in every host - its width turned over (mutant: the dungeon\'s never mirrored)', async () => {
  assert.deepEqual(corpseSize({ flip: true }, { w: 1.2, h: 0.5 }), { w: -1.2, h: 0.5 });
  assert.deepEqual(corpseSize({}, { w: 1.2, h: 0.5 }), { w: 1.2, h: 0.5 });
  assert.equal(corpseSize({ flip: true }, null), null);
  const { readFileSync } = await import('node:fs');
  const src = readFileSync(new URL('../../../src/scenes/dungeonContext.js', import.meta.url), 'utf8');
  assert.match(src, /const size = corpseSize\(flat, eliteCorpseSize\(billboardSize\(t, flat\.record\), f\.entity\)\);/, 'the dungeon lays it as outside');
});
